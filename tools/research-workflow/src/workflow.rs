use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::model::{
    CliOutput, Confirmation, Diagnostic, ObjectVersions, Phase, Record, SCHEMA_VERSION,
    SUPPORTED_WORKFLOW_VERSIONS, Spec, State, ToolError,
};
use crate::projection::{allowed_next, projection_matches, write_projection};
use crate::rules::{self, GateEvent, RuleContext, RuleId};
use crate::snapshot::{
    Snapshot, capture_for_topic, ensure_supported_spec, plan_path, read_spec, research_path,
    sources_path,
};
use crate::store::{TopicLock, now_rfc3339, read_state, request_hash, write_state};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "command", rename_all = "kebab-case")]
pub enum Request {
    Init {
        topic: String,
    },
    ConfirmPlan {
        topic: String,
        event_id: String,
        expected_revision: u64,
        expected_plan_sha256: String,
    },
    ConfirmResearch {
        topic: String,
        event_id: String,
        expected_revision: u64,
        expected_research_sha256: String,
    },
    SubmitReview {
        topic: String,
        event_id: String,
        expected_revision: u64,
    },
    ReturnForEvidence {
        topic: String,
        event_id: String,
        expected_revision: u64,
        reason: String,
        source: Vec<String>,
        scope_impact: String,
    },
    Pause {
        topic: String,
        event_id: String,
        expected_revision: u64,
        reason: String,
    },
    Resume {
        topic: String,
        event_id: String,
        expected_revision: u64,
    },
}

impl Request {
    pub fn topic(&self) -> &str {
        match self {
            Self::Init { topic }
            | Self::ConfirmPlan { topic, .. }
            | Self::ConfirmResearch { topic, .. }
            | Self::SubmitReview { topic, .. }
            | Self::ReturnForEvidence { topic, .. }
            | Self::Pause { topic, .. }
            | Self::Resume { topic, .. } => topic,
        }
    }

    pub fn command(&self) -> &str {
        match self {
            Self::Init { .. } => "init",
            Self::ConfirmPlan { .. } => "confirm-plan",
            Self::ConfirmResearch { .. } => "confirm-research",
            Self::SubmitReview { .. } => "submit-review",
            Self::ReturnForEvidence { .. } => "return-for-evidence",
            Self::Pause { .. } => "pause",
            Self::Resume { .. } => "resume",
        }
    }

    fn event_id(&self) -> String {
        match self {
            Self::Init { topic } => format!("init:{topic}"),
            Self::ConfirmPlan { event_id, .. }
            | Self::ConfirmResearch { event_id, .. }
            | Self::SubmitReview { event_id, .. }
            | Self::ReturnForEvidence { event_id, .. }
            | Self::Pause { event_id, .. }
            | Self::Resume { event_id, .. } => event_id.clone(),
        }
    }

    fn expected_revision(&self) -> u64 {
        match self {
            Self::Init { .. } => 0,
            Self::ConfirmPlan {
                expected_revision, ..
            }
            | Self::ConfirmResearch {
                expected_revision, ..
            }
            | Self::SubmitReview {
                expected_revision, ..
            }
            | Self::ReturnForEvidence {
                expected_revision, ..
            }
            | Self::Pause {
                expected_revision, ..
            }
            | Self::Resume {
                expected_revision, ..
            } => *expected_revision,
        }
    }

    fn details(&self) -> BTreeMap<String, serde_json::Value> {
        let mut details = BTreeMap::new();
        if let Self::ReturnForEvidence {
            reason,
            source,
            scope_impact,
            ..
        } = self
        {
            details.insert("reason".to_owned(), reason.clone().into());
            details.insert("source".to_owned(), source.clone().into());
            details.insert("scope_impact".to_owned(), scope_impact.clone().into());
        }
        if let Self::Pause { reason, .. } = self {
            details.insert("reason".to_owned(), reason.clone().into());
        }
        details
    }

    fn confirmation(&self, objects: &ObjectVersions) -> Option<Confirmation> {
        let (kind, object) = match self {
            Self::ConfirmPlan { .. } => ("plan", objects.get("plan_sha256")),
            Self::ConfirmResearch { .. } => ("research", objects.get("research_sha256")),
            _ => return None,
        };
        Some(Confirmation {
            kind: kind.to_owned(),
            submitted_by: "claude-code".to_owned(),
            object_sha256: object.map(str::to_owned),
        })
    }

    fn gate_event(&self, objects: &ObjectVersions) -> Option<GateEvent> {
        let (expected_plan_sha256, expected_research_sha256) = match self {
            Self::ConfirmPlan {
                expected_plan_sha256,
                ..
            } => (Some(expected_plan_sha256.clone()), None),
            Self::ConfirmResearch {
                expected_research_sha256,
                ..
            } => (None, Some(expected_research_sha256.clone())),
            _ => (None, None),
        };
        (!matches!(self, Self::Init { .. })).then(|| GateEvent {
            event_type: self.command().to_owned(),
            expected_revision: self.expected_revision(),
            expected_plan_sha256,
            expected_research_sha256,
            confirmation: self.confirmation(objects),
        })
    }
}

pub fn execute(root: &Path, request: &Request) -> CliOutput {
    execute_inner(root, request)
        .unwrap_or_else(|error| failure_from_error(request.command(), request.topic(), error))
}

fn execute_inner(root: &Path, request: &Request) -> Result<CliOutput, ToolError> {
    validate_topic(request.topic())?;
    let _lock = TopicLock::acquire(root, request.topic())?;
    if matches!(request, Request::Init { .. }) {
        return initialize(root, request.topic());
    }
    let mut state = read_state(root, request.topic())?;
    let request_sha256 = request_hash(request)?;
    if let Some(record) = state
        .records
        .iter()
        .find(|record| record.event_id == request.event_id())
    {
        if record.request_sha256 == request_sha256 {
            return Ok(output_from_record(&state, record));
        }
        return Ok(rejected_without_record(
            &state,
            request,
            "EVENT_ID_REUSE",
            "相同 event_id 携带了不同请求",
        ));
    }
    let spec = read_spec(root)?;
    let snapshot = capture_for_topic(root, request.topic())?;
    let include_research = snapshot.contains(&research_path(request.topic()))
        || snapshot.contains(&sources_path(request.topic()));
    let objects = snapshot.object_versions(request.topic(), include_research);
    let event = request.gate_event(&objects);
    let rule_ids = migration_rules(&state, request);
    let context = RuleContext {
        topic: request.topic(),
        state: &state,
        spec: &spec,
        snapshot: &snapshot,
        objects: &objects,
        event: event.as_ref(),
    };
    let mut rule_results = rules::run(&context, &rule_ids);
    let mut extra_diagnostics = request_diagnostics(request);
    if !snapshot.unchanged()? {
        extra_diagnostics.push(Diagnostic::new(
            "INPUT_CHANGED",
            Some(request.topic()),
            None,
            None,
            "检查期间输入发生变化",
            "重新读取当前状态并使用新事件重试",
        ));
    }
    let accepted = extra_diagnostics.is_empty() && rules::all_passed(&rule_results);
    if !extra_diagnostics.is_empty() {
        let manifest = crate::snapshot::hash_manifest(&snapshot.all_manifest());
        rule_results.push(crate::model::RuleResult {
            rule_id: "GATE-001".to_owned(),
            rule_version: 1,
            manifest_sha256: manifest,
            status: "violations".to_owned(),
            diagnostics: extra_diagnostics,
        });
    }
    let from_phase = state.phase;
    let requested_phase = if accepted {
        transition(&state, request)?
    } else {
        from_phase
    };
    if accepted {
        state.phase = requested_phase;
        state.revision += 1;
        state.resume_phase = if request.command() == "pause" {
            Some(from_phase)
        } else {
            None
        };
    }
    let diagnostics = rules::diagnostics(&rule_results);
    let reason_codes = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let record = Record {
        sequence: state.records.len() as u64 + 1,
        event_id: request.event_id(),
        event_type: request.command().to_owned(),
        workflow_version: state.workflow_version,
        workflow_sha256: spec.sha256.clone(),
        previous_workflow_version: None,
        actor: "claude-code".to_owned(),
        expected_revision: request.expected_revision(),
        result_revision: state.revision,
        from_phase: Some(from_phase),
        requested_phase: Some(requested_phase),
        object_versions: objects.clone(),
        input_manifest: snapshot.all_manifest(),
        rule_results,
        confirmation: request.confirmation(&objects),
        decision: if accepted { "accepted" } else { "rejected" }.to_owned(),
        reason_codes,
        details: request.details(),
        request_sha256,
        projection_stale: false,
        recorded_at: now_rfc3339()?,
    };
    state.records.push(record);
    write_state(root, &state)?;
    finish_migration(root, state, spec, objects, request.command().to_owned())
}

fn initialize(root: &Path, topic: &str) -> Result<CliOutput, ToolError> {
    let spec = read_spec(root)?;
    ensure_supported_spec(&spec)?;
    let directory = root.join(format!("docs/topics/{topic}"));
    if !directory.is_dir() || !directory.join("00-research-plan.md").is_file() {
        return Err(ToolError::new(format!(
            "INIT_INPUT_INVALID：Topic 目录和 00-research-plan.md 必须已经存在：{topic}"
        )));
    }
    if directory.join("control/state.json").exists() {
        let state = read_state(root, topic)?;
        if let Some(record) = state
            .records
            .iter()
            .find(|record| record.event_id == format!("init:{topic}"))
        {
            return Ok(output_from_record(&state, record));
        }
        return Err(ToolError::new("STATE_ALREADY_EXISTS：Topic 已有权威状态"));
    }
    let snapshot = capture_for_topic(root, topic)?;
    if !snapshot.unchanged()? {
        return Err(ToolError::new(
            "INPUT_CHANGED：初始化期间输入发生变化，未建立状态",
        ));
    }
    let objects = snapshot.object_versions(topic, false);
    let mut state = State {
        schema_version: SCHEMA_VERSION,
        workflow_version: spec.version,
        topic: topic.to_owned(),
        phase: Phase::PendingConfirmation,
        revision: 1,
        resume_phase: None,
        records: Vec::new(),
    };
    let request = Request::Init {
        topic: topic.to_owned(),
    };
    let record = Record {
        sequence: 1,
        event_id: format!("init:{topic}"),
        event_type: "initialize".to_owned(),
        workflow_version: spec.version,
        workflow_sha256: spec.sha256.clone(),
        previous_workflow_version: None,
        actor: "claude-code".to_owned(),
        expected_revision: 0,
        result_revision: 1,
        from_phase: None,
        requested_phase: Some(Phase::PendingConfirmation),
        object_versions: objects.clone(),
        input_manifest: snapshot.all_manifest(),
        rule_results: Vec::new(),
        confirmation: None,
        decision: "accepted".to_owned(),
        reason_codes: Vec::new(),
        details: BTreeMap::new(),
        request_sha256: request_hash(&request)?,
        projection_stale: false,
        recorded_at: now_rfc3339()?,
    };
    state.records.push(record);
    write_state(root, &state)?;
    finish_migration(root, state, spec, objects, "init".to_owned())
}

fn finish_migration(
    root: &Path,
    mut state: State,
    spec: Spec,
    objects: ObjectVersions,
    command: String,
) -> Result<CliOutput, ToolError> {
    let plan_valid = rules::plan_confirmation_valid(&state, objects.get("plan_sha256"));
    let spec_compatible = SUPPORTED_WORKFLOW_VERSIONS.contains(&state.workflow_version)
        && state.workflow_version == spec.version;
    let next = allowed_next(&state, plan_valid, spec_compatible);
    let projection_result = write_projection(root, &state, &objects, &next);
    let projection_stale = projection_result.is_err();
    if projection_stale {
        if let Some(record) = state.records.last_mut() {
            record.projection_stale = true;
        }
        let _ = write_state(root, &state);
    }
    let latest = state
        .records
        .last()
        .expect("migration always appends a record");
    let accepted = latest.decision == "accepted";
    Ok(CliOutput {
        schema_version: SCHEMA_VERSION,
        workflow_version: Some(state.workflow_version),
        workflow_sha256: Some(spec.sha256),
        supported_workflow_versions: SUPPORTED_WORKFLOW_VERSIONS.to_vec(),
        topic: Some(state.topic.clone()),
        command,
        result: if projection_stale {
            "projection_stale"
        } else if accepted {
            "accepted"
        } else {
            "rejected"
        }
        .to_owned(),
        phase: Some(state.phase),
        revision: Some(state.revision),
        object_versions: objects,
        diagnostics: rules::diagnostics(&latest.rule_results),
        allowed_next: next,
        projection_stale,
    })
}

pub fn status(root: &Path, topic: &str) -> CliOutput {
    read_only(root, topic, "status", |state, spec, _snapshot, objects| {
        let mut diagnostics = spec_diagnostics(state, spec);
        let spec_compatible = diagnostics.is_empty();
        let next = allowed_next(
            state,
            rules::plan_confirmation_valid(state, objects.get("plan_sha256")),
            spec_compatible,
        );
        let stale = !projection_matches(root, state, objects, &next);
        if stale {
            diagnostics.push(Diagnostic::new(
                "PROJECTION_STALE",
                Some(topic),
                Some(&crate::snapshot::status_path(topic)),
                None,
                "状态投影缺失或与权威状态不同",
                "执行 research-workflow project 重新生成",
            ));
        }
        Ok(output_for_read(
            state,
            spec,
            objects.clone(),
            "status",
            if diagnostics.is_empty() {
                "passed"
            } else {
                "violations"
            },
            diagnostics,
            next,
        ))
    })
}

pub fn check(root: &Path, topic: &str) -> CliOutput {
    read_only(root, topic, "check", |state, spec, snapshot, objects| {
        let ids = check_rules(state);
        let context = RuleContext {
            topic,
            state,
            spec,
            snapshot,
            objects,
            event: None,
        };
        let results = rules::run(&context, &ids);
        let mut diagnostics = spec_diagnostics(state, spec);
        diagnostics.extend(rules::diagnostics(&results));
        let next = allowed_next(
            state,
            rules::plan_confirmation_valid(state, objects.get("plan_sha256")),
            spec_diagnostics(state, spec).is_empty(),
        );
        Ok(output_for_read(
            state,
            spec,
            objects.clone(),
            "check",
            if diagnostics.is_empty() {
                "passed"
            } else {
                "violations"
            },
            diagnostics,
            next,
        ))
    })
}

pub fn project(root: &Path, topic: &str) -> CliOutput {
    read_only(root, topic, "project", |state, spec, _snapshot, objects| {
        let diagnostics = spec_diagnostics(state, spec);
        let next = allowed_next(
            state,
            rules::plan_confirmation_valid(state, objects.get("plan_sha256")),
            diagnostics.is_empty(),
        );
        write_projection(root, state, objects, &next)?;
        Ok(output_for_read(
            state,
            spec,
            objects.clone(),
            "project",
            if diagnostics.is_empty() {
                "passed"
            } else {
                "violations"
            },
            diagnostics,
            next,
        ))
    })
}

pub fn verify(root: &Path, topic: &str) -> CliOutput {
    read_only(root, topic, "verify", |state, spec, _snapshot, objects| {
        let mut diagnostics = verify_records(state);
        diagnostics.extend(spec_diagnostics(state, spec));
        let next = allowed_next(
            state,
            rules::plan_confirmation_valid(state, objects.get("plan_sha256")),
            spec_diagnostics(state, spec).is_empty(),
        );
        if !projection_matches(root, state, objects, &next) {
            diagnostics.push(Diagnostic::new(
                "PROJECTION_STALE",
                Some(topic),
                Some(&crate::snapshot::status_path(topic)),
                None,
                "状态投影缺失或内容不同",
                "执行 project 修复投影",
            ));
        }
        if let Some(previous) = state
            .records
            .iter()
            .rev()
            .find(|record| record.decision == "accepted")
        {
            let names = previous
                .object_versions
                .values
                .keys()
                .chain(objects.values.keys())
                .collect::<BTreeSet<_>>();
            for name in names {
                if previous.object_versions.get(name) != objects.get(name) {
                    diagnostics.push(Diagnostic::new(
                        "INPUT_CHANGED",
                        Some(topic),
                        None,
                        None,
                        format!("当前 {name} 与最近接受记录不同"),
                        "需要迁移时重新检查并取得新确认",
                    ));
                }
            }
        }
        Ok(output_for_read(
            state,
            spec,
            objects.clone(),
            "verify",
            if diagnostics.is_empty() {
                "passed"
            } else {
                "violations"
            },
            diagnostics,
            next,
        ))
    })
}

fn read_only<F>(root: &Path, topic: &str, command: &str, operation: F) -> CliOutput
where
    F: FnOnce(&State, &Spec, &Snapshot, &ObjectVersions) -> Result<CliOutput, ToolError>,
{
    let result = (|| {
        validate_topic(topic)?;
        let state = read_state(root, topic)?;
        let spec = read_spec(root)?;
        let snapshot = capture_for_topic(root, topic)?;
        let include_research =
            snapshot.contains(&research_path(topic)) || snapshot.contains(&sources_path(topic));
        let objects = snapshot.object_versions(topic, include_research);
        operation(&state, &spec, &snapshot, &objects)
    })();
    result.unwrap_or_else(|error| failure_from_error(command, topic, error))
}

fn verify_records(state: &State) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut revision = 0;
    let mut phase = None;
    let mut event_ids = BTreeSet::new();
    for (index, record) in state.records.iter().enumerate() {
        if record.sequence != index as u64 + 1 || !event_ids.insert(&record.event_id) {
            diagnostics.push(verify_diagnostic(
                state,
                "RECORD_CHAIN_INVALID",
                "记录序号不连续或 event_id 重复",
            ));
        }
        if record.workflow_version != state.workflow_version {
            diagnostics.push(verify_diagnostic(
                state,
                "WORKFLOW_VERSION_CHAIN_INVALID",
                "记录规范版本与当前绑定不一致",
            ));
        }
        if record.from_phase != phase {
            diagnostics.push(verify_diagnostic(
                state,
                "PHASE_CHAIN_INVALID",
                "记录原阶段与前一条记录不一致",
            ));
        }
        if record.decision == "accepted" {
            if record.expected_revision != revision {
                diagnostics.push(verify_diagnostic(
                    state,
                    "REVISION_CHAIN_INVALID",
                    "接受记录的预期版本不连续",
                ));
            }
            revision += 1;
            phase = record.requested_phase;
        } else if record.decision != "rejected" {
            diagnostics.push(verify_diagnostic(
                state,
                "DECISION_INVALID",
                "记录 decision 无效",
            ));
        }
        if record.result_revision != revision {
            diagnostics.push(verify_diagnostic(
                state,
                "REVISION_CHAIN_INVALID",
                "记录结果版本与接受迁移链不一致",
            ));
        }
    }
    if revision != state.revision || phase != Some(state.phase) {
        diagnostics.push(verify_diagnostic(
            state,
            "STATE_CHAIN_INVALID",
            "当前阶段或 revision 与接受记录不一致",
        ));
    }
    diagnostics
}

fn verify_diagnostic(state: &State, code: &str, message: &str) -> Diagnostic {
    Diagnostic::new(
        code,
        Some(&state.topic),
        Some(&crate::snapshot::state_path(&state.topic)),
        None,
        message,
        "停止迁移并修复权威状态；不要从投影猜写历史",
    )
}

fn output_from_record(state: &State, record: &Record) -> CliOutput {
    let accepted = record.decision == "accepted";
    CliOutput {
        schema_version: SCHEMA_VERSION,
        workflow_version: Some(record.workflow_version),
        workflow_sha256: Some(record.workflow_sha256.clone()),
        supported_workflow_versions: SUPPORTED_WORKFLOW_VERSIONS.to_vec(),
        topic: Some(state.topic.clone()),
        command: record.event_type.clone(),
        result: if record.projection_stale {
            "projection_stale"
        } else if accepted {
            "accepted"
        } else {
            "rejected"
        }
        .to_owned(),
        phase: if accepted {
            record.requested_phase
        } else {
            record.from_phase
        },
        revision: Some(record.result_revision),
        object_versions: record.object_versions.clone(),
        diagnostics: rules::diagnostics(&record.rule_results),
        allowed_next: Vec::new(),
        projection_stale: record.projection_stale,
    }
}

fn rejected_without_record(
    state: &State,
    request: &Request,
    code: &str,
    message: &str,
) -> CliOutput {
    CliOutput {
        schema_version: SCHEMA_VERSION,
        workflow_version: Some(state.workflow_version),
        workflow_sha256: None,
        supported_workflow_versions: SUPPORTED_WORKFLOW_VERSIONS.to_vec(),
        topic: Some(state.topic.clone()),
        command: request.command().to_owned(),
        result: "rejected".to_owned(),
        phase: Some(state.phase),
        revision: Some(state.revision),
        object_versions: ObjectVersions::default(),
        diagnostics: vec![Diagnostic::new(
            code,
            Some(&state.topic),
            None,
            None,
            message,
            "使用新的 event_id 和当前参数",
        )],
        allowed_next: Vec::new(),
        projection_stale: false,
    }
}

fn output_for_read(
    state: &State,
    spec: &Spec,
    objects: ObjectVersions,
    command: &str,
    result: &str,
    diagnostics: Vec<Diagnostic>,
    next: Vec<String>,
) -> CliOutput {
    let projection_stale = diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "PROJECTION_STALE");
    CliOutput {
        schema_version: SCHEMA_VERSION,
        workflow_version: Some(state.workflow_version),
        workflow_sha256: Some(spec.sha256.clone()),
        supported_workflow_versions: SUPPORTED_WORKFLOW_VERSIONS.to_vec(),
        topic: Some(state.topic.clone()),
        command: command.to_owned(),
        result: result.to_owned(),
        phase: Some(state.phase),
        revision: Some(state.revision),
        object_versions: objects,
        diagnostics,
        allowed_next: next,
        projection_stale,
    }
}

fn spec_diagnostics(state: &State, spec: &Spec) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !SUPPORTED_WORKFLOW_VERSIONS.contains(&state.workflow_version) {
        diagnostics.push(Diagnostic::new(
            "WORKFLOW_VERSION_UNSUPPORTED",
            Some(&state.topic),
            Some(&spec.path),
            None,
            "Topic 绑定的规范版本不受工具支持",
            "不要继续普通迁移",
        ));
    }
    if state.workflow_version != spec.version {
        diagnostics.push(Diagnostic::new(
            "WORKFLOW_VERSION_MISMATCH",
            Some(&state.topic),
            Some(&spec.path),
            None,
            format!(
                "当前规范版本 {} 与 Topic 绑定 {} 不同",
                spec.version, state.workflow_version
            ),
            "按规范流程处理版本差异，不混用规则",
        ));
    }
    diagnostics
}

fn migration_rules(state: &State, request: &Request) -> Vec<RuleId> {
    match request {
        Request::ConfirmPlan { .. } => vec![RuleId::Doc, RuleId::Gate],
        Request::ConfirmResearch { .. } | Request::SubmitReview { .. } => rules::ALL_RULES.to_vec(),
        Request::ReturnForEvidence { .. } | Request::Pause { .. } => vec![RuleId::Gate],
        Request::Resume { .. } => match state.resume_phase {
            Some(Phase::PendingConfirmation) => vec![RuleId::Doc, RuleId::Gate],
            Some(Phase::Researching) => vec![
                RuleId::Doc,
                RuleId::Gate,
                RuleId::Evidence,
                RuleId::SourceLinks,
            ],
            Some(Phase::ResearchReview) => rules::ALL_RULES.to_vec(),
            _ => vec![RuleId::Gate],
        },
        Request::Init { .. } => Vec::new(),
    }
}

fn check_rules(state: &State) -> Vec<RuleId> {
    let phase = if state.phase == Phase::Paused {
        state.resume_phase.unwrap_or(Phase::PendingConfirmation)
    } else {
        state.phase
    };
    if phase == Phase::PendingConfirmation {
        vec![RuleId::Doc]
    } else {
        vec![
            RuleId::Doc,
            RuleId::SourceCoverage,
            RuleId::SourceLinks,
            RuleId::Evidence,
            RuleId::Requirements,
        ]
    }
}

fn transition(state: &State, request: &Request) -> Result<Phase, ToolError> {
    match request {
        Request::ConfirmPlan { .. } => Ok(Phase::Researching),
        Request::ConfirmResearch { .. } => Ok(Phase::Designing),
        Request::SubmitReview { .. } => Ok(Phase::ResearchReview),
        Request::ReturnForEvidence { .. } => Ok(Phase::Researching),
        Request::Pause { .. } => Ok(Phase::Paused),
        Request::Resume { .. } => state
            .resume_phase
            .ok_or_else(|| ToolError::new("暂停记录缺少 resume_phase")),
        Request::Init { .. } => Ok(Phase::PendingConfirmation),
    }
}

fn request_diagnostics(request: &Request) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut require = |condition: bool, message: &str| {
        if !condition {
            diagnostics.push(Diagnostic::new(
                "GATE-001",
                Some(request.topic()),
                Some(&plan_path(request.topic())),
                None,
                message,
                "补齐事件参数后使用新 event_id 重试",
            ));
        }
    };
    if !matches!(request, Request::Init { .. }) {
        require(!request.event_id().trim().is_empty(), "event_id 不能为空");
    }
    match request {
        Request::ReturnForEvidence {
            reason,
            source,
            scope_impact,
            ..
        } => {
            require(!reason.trim().is_empty(), "补证原因不能为空");
            require(
                !source.is_empty() && source.iter().all(|id| !id.trim().is_empty()),
                "补证来源不能为空",
            );
            require(!scope_impact.trim().is_empty(), "范围影响不能为空");
        }
        Request::Pause { reason, .. } => require(!reason.trim().is_empty(), "暂停原因不能为空"),
        Request::ConfirmPlan { .. }
        | Request::ConfirmResearch { .. }
        | Request::SubmitReview { .. }
        | Request::Resume { .. }
        | Request::Init { .. } => {}
    }
    diagnostics
}

fn validate_topic(topic: &str) -> Result<(), ToolError> {
    if topic.is_empty()
        || !topic.chars().all(|character| {
            character.is_ascii_uppercase() || character.is_ascii_digit() || character == '-'
        })
    {
        return Err(ToolError::new(
            "TOPIC_INVALID：Topic 只能包含大写字母、数字和连字符",
        ));
    }
    Ok(())
}

fn failure_from_error(command: &str, topic: &str, error: ToolError) -> CliOutput {
    let code = error
        .message
        .split('：')
        .next()
        .filter(|prefix| {
            !prefix.is_empty()
                && prefix.chars().all(|character| {
                    character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
                })
        })
        .unwrap_or("CHECK_FAILED")
        .to_owned();
    let mut output = CliOutput::failure(
        command,
        Diagnostic::new(
            code,
            Some(topic),
            None,
            None,
            error.message,
            "修复输入或运行环境后重试",
        ),
    );
    output.topic = Some(topic.to_owned());
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topic_ids_cannot_escape_paths() {
        assert!(validate_topic("TEST-001").is_ok());
        assert!(validate_topic("../TEST").is_err());
        assert!(validate_topic("agent-001").is_err());
    }
}
