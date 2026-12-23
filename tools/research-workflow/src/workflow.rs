use std::fs;
use std::path::{Path, PathBuf};

use crate::check::{check_state, phase_artifact_ready, upsert_artifact};
use crate::model::{
    CliOutput, Confirmation, Decision, Diagnostic, Phase, Record, ReviewState, SCHEMA_VERSION,
    State, WORKFLOW_VERSION,
};
use crate::projection;
use crate::store::{
    now_iso, read_state, read_state_any_workflow_version, relative, save_state, sha256_file,
    state_path, status_path, topic_dir, validate_topic_id,
};

#[derive(Debug, Clone)]
pub enum Request {
    Init {
        topic: String,
    },
    Freeze {
        topic: String,
        event_id: String,
        expected_revision: u64,
        path: String,
    },
    Advance {
        topic: String,
        event_id: String,
        expected_revision: u64,
        to: Phase,
    },
    Return {
        topic: String,
        event_id: String,
        expected_revision: u64,
        to: Phase,
        reason: String,
        impact: Vec<String>,
    },
    Confirm {
        topic: String,
        event_id: String,
        expected_revision: u64,
        decision: Decision,
        summary: String,
    },
    RecordReview {
        topic: String,
        event_id: String,
        expected_revision: u64,
        blocking: u32,
        resolved: u32,
    },
    Checkpoint {
        topic: String,
        event_id: String,
        expected_revision: u64,
        summary: String,
        next_step: String,
        pending: Vec<String>,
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
    Abandon {
        topic: String,
        event_id: String,
        expected_revision: u64,
        reason: String,
    },
    Migrate {
        topic: String,
        event_id: String,
        expected_revision: u64,
    },
}

impl Request {
    pub fn command(&self) -> &'static str {
        match self {
            Self::Init { .. } => "init",
            Self::Freeze { .. } => "freeze",
            Self::Advance { .. } => "advance",
            Self::Return { .. } => "return",
            Self::Confirm { .. } => "confirm",
            Self::RecordReview { .. } => "record-review",
            Self::Checkpoint { .. } => "checkpoint",
            Self::Pause { .. } => "pause",
            Self::Resume { .. } => "resume",
            Self::Abandon { .. } => "abandon",
            Self::Migrate { .. } => "migrate",
        }
    }

    pub fn topic(&self) -> &str {
        match self {
            Self::Init { topic }
            | Self::Freeze { topic, .. }
            | Self::Advance { topic, .. }
            | Self::Return { topic, .. }
            | Self::Confirm { topic, .. }
            | Self::RecordReview { topic, .. }
            | Self::Checkpoint { topic, .. }
            | Self::Pause { topic, .. }
            | Self::Resume { topic, .. }
            | Self::Abandon { topic, .. }
            | Self::Migrate { topic, .. } => topic,
        }
    }
}

fn reject(command: &str, topic: &str, code: &str, message: String, remediation: &str) -> CliOutput {
    CliOutput::rejected(
        command,
        Some(topic),
        vec![Diagnostic::blocking(
            code,
            Some(topic),
            None,
            None,
            message,
            remediation,
        )],
    )
}

fn check_gate(command: &str, topic: &str, diagnostics: Vec<Diagnostic>) -> Option<CliOutput> {
    if diagnostics
        .iter()
        .any(|item| item.severity == crate::model::Severity::Blocking)
    {
        return Some(CliOutput::rejected(command, Some(topic), diagnostics));
    }
    None
}

pub fn execute(root: &Path, request: &Request) -> CliOutput {
    let command = request.command();
    let topic = request.topic();
    if !validate_topic_id(topic) {
        return reject(
            command,
            topic,
            "TOPIC_ID_INVALID",
            format!("专题标识 {topic} 只能包含大写字母、数字和连字符"),
            "使用形如 AGENT-001-SHORT-NAME 的标识",
        );
    }
    match request {
        Request::Init { topic } => init(root, topic),
        Request::Migrate {
            topic,
            event_id,
            expected_revision,
        } => migrate(root, topic, event_id, *expected_revision),
        _ => {
            let state = match read_state(root, topic) {
                Ok(state) => state,
                Err(message) => {
                    return reject(
                        command,
                        topic,
                        "STATE_NOT_FOUND",
                        message,
                        "先运行 init 或检查专题状态文件",
                    );
                }
            };
            let (event_id, expected) = mutation_ids(request);
            if let Some(previous) = state
                .records
                .iter()
                .find(|record| record.event_id == event_id)
            {
                let _ = previous;
                return CliOutput::accepted(command, state);
            }
            if state.revision != expected {
                return reject(
                    command,
                    topic,
                    "REVISION_MISMATCH",
                    format!(
                        "期望版本 {expected} 与当前状态版本 {} 不一致",
                        state.revision
                    ),
                    "重新读取状态后使用当前版本重试",
                );
            }
            match request {
                Request::Init { .. } | Request::Migrate { .. } => unreachable!(),
                Request::Freeze { path, .. } => freeze(root, state, event_id, path),
                Request::Advance { to, .. } => advance(root, state, event_id, *to),
                Request::Return {
                    to, reason, impact, ..
                } => back(root, state, event_id, *to, reason, impact),
                Request::Confirm {
                    decision, summary, ..
                } => confirm(root, state, event_id, *decision, summary),
                Request::RecordReview {
                    blocking, resolved, ..
                } => record_review(root, state, event_id, *blocking, *resolved),
                Request::Checkpoint {
                    summary,
                    next_step,
                    pending,
                    ..
                } => checkpoint(root, state, event_id, summary, next_step, pending),
                Request::Pause { reason, .. } => pause(root, state, event_id, reason),
                Request::Resume { .. } => resume(root, state, event_id),
                Request::Abandon { reason, .. } => abandon(root, state, event_id, reason),
            }
        }
    }
}

fn mutation_ids(request: &Request) -> (&str, u64) {
    match request {
        Request::Init { .. } => ("", 0),
        Request::Freeze {
            event_id,
            expected_revision,
            ..
        }
        | Request::Advance {
            event_id,
            expected_revision,
            ..
        }
        | Request::Return {
            event_id,
            expected_revision,
            ..
        }
        | Request::Confirm {
            event_id,
            expected_revision,
            ..
        }
        | Request::RecordReview {
            event_id,
            expected_revision,
            ..
        }
        | Request::Checkpoint {
            event_id,
            expected_revision,
            ..
        }
        | Request::Pause {
            event_id,
            expected_revision,
            ..
        }
        | Request::Resume {
            event_id,
            expected_revision,
            ..
        }
        | Request::Abandon {
            event_id,
            expected_revision,
            ..
        }
        | Request::Migrate {
            event_id,
            expected_revision,
            ..
        } => (event_id, *expected_revision),
    }
}

fn init(root: &Path, topic: &str) -> CliOutput {
    if state_path(root, topic).exists() {
        return reject(
            "init",
            topic,
            "TOPIC_EXISTS",
            format!("专题 {topic} 已有状态"),
            "使用 status 读取现有状态",
        );
    }
    let state = State {
        schema_version: SCHEMA_VERSION,
        workflow_version: WORKFLOW_VERSION,
        topic: topic.to_owned(),
        phase: Phase::Direction,
        revision: 1,
        resume_phase: None,
        artifacts: Vec::new(),
        confirmations: Vec::new(),
        checkpoints: Vec::new(),
        review: ReviewState::default(),
        records: vec![Record {
            event_id: format!("init:{topic}"),
            event_type: "initialize".to_owned(),
            actor: "claude-code".to_owned(),
            from_phase: None,
            to_phase: Some(Phase::Direction),
            reason: None,
            impact: Vec::new(),
            revision: 1,
            recorded_at: now_iso(),
        }],
    };
    let dir = topic_dir(root, topic);
    if let Err(message) = fs::create_dir_all(&dir) {
        return reject(
            "init",
            topic,
            "TOPIC_DIR_UNWRITABLE",
            format!("无法创建专题目录：{message}"),
            "检查目录权限",
        );
    }
    if let Err(message) =
        save_state(root, &state).and_then(|()| projection::write(root, &state).map(|_| ()))
    {
        return reject(
            "init",
            topic,
            "STATE_WRITE_FAILED",
            message,
            "检查磁盘与权限",
        );
    }
    CliOutput::accepted("init", state)
}

fn record(
    state: &mut State,
    event_id: &str,
    event_type: &str,
    reason: Option<String>,
    impact: Vec<String>,
) {
    let from = state.phase;
    state.revision += 1;
    state.records.push(Record {
        event_id: event_id.to_owned(),
        event_type: event_type.to_owned(),
        actor: "claude-code".to_owned(),
        from_phase: Some(from),
        to_phase: Some(state.phase),
        reason,
        impact,
        revision: state.revision,
        recorded_at: now_iso(),
    });
}

/// 最近一次独立审查的阻断项没有全部闭环时，不能前进，也不能记录用户确认。
fn review_gate(command: &str, state: &State) -> Option<CliOutput> {
    (state.review.resolved < state.review.blocking).then(|| {
        reject(
            command,
            &state.topic,
            "REVIEW_BLOCKING_UNRESOLVED",
            format!(
                "审查阻断项未闭环：{} 项，已解决 {} 项",
                state.review.blocking, state.review.resolved
            ),
            "逐条回应阻断项并用 record-review 更新",
        )
    })
}

/// 交接类命令（freeze、advance、confirm）的提交：内容检查有阻断项时拒绝。
fn commit(root: &Path, command: &str, state: State) -> CliOutput {
    let mut diagnostics = check_state(root, &state);
    if state.phase == Phase::Designing {
        crate::design::check_design_diagrams(root, &state, &mut diagnostics);
    }
    if let Some(output) = check_gate(command, &state.topic, diagnostics) {
        return output;
    }
    persist(root, command, state)
}

/// 记录类命令（return、record-review、checkpoint、pause、resume、abandon）的提交。
/// 这些命令不声明产物合格，产物有阻断问题时仍须可用，否则无法回溯修正。
fn persist(root: &Path, command: &str, state: State) -> CliOutput {
    if let Err(message) =
        save_state(root, &state).and_then(|()| projection::write(root, &state).map(|_| ()))
    {
        return reject(
            command,
            &state.topic,
            "STATE_WRITE_FAILED",
            message,
            "检查磁盘与权限",
        );
    }
    CliOutput::accepted(command, state)
}

fn freeze(root: &Path, mut state: State, event_id: &str, path: &str) -> CliOutput {
    let Some(stage) = state.phase.artifact_file() else {
        return reject(
            "freeze",
            &state.topic,
            "PHASE_NOT_FREEZABLE",
            format!("当前阶段 {} 没有可冻结产物", state.phase),
            "在需要产物的阶段冻结对应文件",
        );
    };
    let relative = path.replace('\\', "/");
    let expected_suffix = format!("docs/topics/{}/{stage}", state.topic);
    if relative != expected_suffix {
        return reject(
            "freeze",
            &state.topic,
            "ARTIFACT_PATH_INVALID",
            format!("当前阶段 {stage} 的产物应为 {expected_suffix}，收到 {relative}"),
            "冻结当前阶段的阶段产物文件",
        );
    }
    let full: PathBuf = root.join(&relative);
    if !full.exists() {
        return reject(
            "freeze",
            &state.topic,
            "ARTIFACT_NOT_FOUND",
            format!("产物文件 {relative} 不存在"),
            "先创建阶段产物",
        );
    }
    let digest = match sha256_file(&full) {
        Ok(digest) => digest,
        Err(message) => {
            return reject(
                "freeze",
                &state.topic,
                "ARTIFACT_UNREADABLE",
                message,
                "检查文件",
            );
        }
    };
    upsert_artifact(&mut state.artifacts, state.phase, relative, digest);
    record(&mut state, event_id, "freeze", None, Vec::new());
    commit(root, "freeze", state)
}

fn gate_for_phase(phase: Phase) -> Option<Decision> {
    match phase {
        Phase::Direction => Some(Decision::Direction),
        Phase::Requirements => Some(Decision::Requirements),
        Phase::Designing => Some(Decision::Design),
        Phase::Acceptance => Some(Decision::Delivery),
        _ => None,
    }
}

fn advance(root: &Path, mut state: State, event_id: &str, to: Phase) -> CliOutput {
    let Some(expected_next) = state.phase.next() else {
        return reject(
            "advance",
            &state.topic,
            "PHASE_NOT_ADVANCEABLE",
            format!("阶段 {} 不能继续前进", state.phase),
            "检查当前阶段；必要时使用 return 回溯或 resume 恢复",
        );
    };
    if to != expected_next {
        return reject(
            "advance",
            &state.topic,
            "TRANSITION_INVALID",
            format!(
                "不能从 {} 直接到 {to}，下一阶段应为 {expected_next}",
                state.phase
            ),
            "按阶段顺序前进，或使用 return 回溯",
        );
    }
    if let Err(diagnostic) = phase_artifact_ready(root, &state, state.phase) {
        return CliOutput::rejected("advance", Some(&state.topic), vec![diagnostic]);
    }
    if let Some(decision) = gate_for_phase(state.phase)
        && state.active_confirmation(decision).is_none()
    {
        return reject(
            "advance",
            &state.topic,
            "CONFIRMATION_REQUIRED",
            format!(
                "离开 {} 前需要有效的用户确认：{}",
                state.phase,
                decision.as_str()
            ),
            "由用户确认后运行 confirm",
        );
    }
    if let Some(output) = review_gate("advance", &state) {
        return output;
    }
    if state.phase == Phase::Synthesis || state.phase == Phase::Requirements {
        let diagnostics = check_state(root, &state);
        if let Some(output) = check_gate("advance", &state.topic, diagnostics) {
            return output;
        }
    }
    state.phase = to;
    if to == Phase::Stable {
        state.resume_phase = None;
    }
    record(&mut state, event_id, "advance", None, Vec::new());
    commit(root, "advance", state)
}

fn back(
    root: &Path,
    mut state: State,
    event_id: &str,
    to: Phase,
    reason: &str,
    impact: &[String],
) -> CliOutput {
    let current_index = Phase::FULL.iter().position(|phase| *phase == state.phase);
    let target_index = Phase::FULL.iter().position(|phase| *phase == to);
    let (Some(current_index), Some(target_index)) = (current_index, target_index) else {
        return reject(
            "return",
            &state.topic,
            "RETURN_TARGET_INVALID",
            format!("不能从 {} 回溯到 {to}", state.phase),
            "回溯目标必须是完整流程中的上游阶段",
        );
    };
    if target_index > current_index {
        return reject(
            "return",
            &state.topic,
            "RETURN_TARGET_INVALID",
            format!("回溯目标 {to} 在当前阶段 {} 的下游", state.phase),
            "选择当前阶段或它之前的阶段",
        );
    }
    // 目标为当前阶段时只用于解冻本阶段已冻结的产物（例如确认关卡上用户要求调整）。
    if target_index == current_index
        && !state
            .artifacts
            .iter()
            .any(|artifact| artifact.stage == to && !artifact.stale)
    {
        return reject(
            "return",
            &state.topic,
            "RETURN_TARGET_INVALID",
            format!("当前阶段 {to} 没有已冻结的产物，无需回溯"),
            "直接修改本阶段产物后用 freeze 记录",
        );
    }
    if reason.trim().is_empty() {
        return reject(
            "return",
            &state.topic,
            "RETURN_REASON_REQUIRED",
            "回溯必须写明原因".to_owned(),
            "用 reason 说明信息不足、前提不成立或结论矛盾",
        );
    }
    for artifact in &mut state.artifacts {
        if let Some(index) = Phase::FULL
            .iter()
            .position(|phase| *phase == artifact.stage)
            && index >= target_index
        {
            artifact.stale = true;
        }
    }
    for confirmation in &mut state.confirmations {
        if confirmation.active {
            let stage = match confirmation.decision {
                Decision::Direction => Phase::Direction,
                Decision::Requirements => Phase::Requirements,
                Decision::Design => Phase::Designing,
                Decision::Delivery => Phase::Acceptance,
            };
            if let Some(index) = Phase::FULL.iter().position(|phase| *phase == stage)
                && index >= target_index
            {
                confirmation.active = false;
                confirmation.reopened_reason = Some(reason.to_owned());
            }
        }
    }
    state.phase = to;
    record(
        &mut state,
        event_id,
        "return",
        Some(reason.to_owned()),
        impact.to_vec(),
    );
    persist(root, "return", state)
}

fn confirm(
    root: &Path,
    mut state: State,
    event_id: &str,
    decision: Decision,
    summary: &str,
) -> CliOutput {
    if summary.trim().is_empty() {
        return reject(
            "confirm",
            &state.topic,
            "CONFIRMATION_SUMMARY_REQUIRED",
            "确认记录必须写明确认的决策摘要".to_owned(),
            "用 summary 写明确认的决策、结论或风险",
        );
    }
    let stage = match decision {
        Decision::Direction => Phase::Direction,
        Decision::Requirements => Phase::Requirements,
        Decision::Design => Phase::Designing,
        Decision::Delivery => Phase::Acceptance,
    };
    if let Err(diagnostic) = phase_artifact_ready(root, &state, stage) {
        return CliOutput::rejected("confirm", Some(&state.topic), vec![diagnostic]);
    }
    if let Some(output) = review_gate("confirm", &state) {
        return output;
    }
    for confirmation in &mut state.confirmations {
        if confirmation.decision == decision && confirmation.active {
            confirmation.active = false;
            confirmation.reopened_reason = Some("被新的确认取代".to_owned());
        }
    }
    state.confirmations.push(Confirmation {
        decision,
        summary: summary.to_owned(),
        active: true,
        recorded_at: now_iso(),
        reopened_reason: None,
    });
    record(
        &mut state,
        event_id,
        "confirm",
        Some(format!("{}：{summary}", decision.as_str())),
        Vec::new(),
    );
    commit(root, "confirm", state)
}

fn record_review(
    root: &Path,
    mut state: State,
    event_id: &str,
    blocking: u32,
    resolved: u32,
) -> CliOutput {
    if resolved > blocking {
        return reject(
            "record-review",
            &state.topic,
            "REVIEW_COUNT_INVALID",
            format!("已解决数 {resolved} 大于阻断项数 {blocking}"),
            "检查审查记录中的阻断项与解决数量",
        );
    }
    state.review.blocking = blocking;
    state.review.resolved = resolved;
    record(&mut state, event_id, "record-review", None, Vec::new());
    persist(root, "record-review", state)
}

fn checkpoint(
    root: &Path,
    mut state: State,
    event_id: &str,
    summary: &str,
    next_step: &str,
    pending: &[String],
) -> CliOutput {
    if summary.trim().is_empty() || next_step.trim().is_empty() {
        return reject(
            "checkpoint",
            &state.topic,
            "CHECKPOINT_FIELD_REQUIRED",
            "检查点必须写明小结与下一步".to_owned(),
            "补齐 summary 与 next-step",
        );
    }
    state.checkpoints.push(crate::model::Checkpoint {
        phase: state.phase,
        summary: summary.to_owned(),
        next_step: next_step.to_owned(),
        pending: pending.to_vec(),
        recorded_at: now_iso(),
    });
    record(&mut state, event_id, "checkpoint", None, Vec::new());
    persist(root, "checkpoint", state)
}

fn pause(root: &Path, mut state: State, event_id: &str, reason: &str) -> CliOutput {
    if state.phase.is_terminal() || state.phase == Phase::Paused {
        return reject(
            "pause",
            &state.topic,
            "PHASE_NOT_PAUSABLE",
            format!("阶段 {} 不能暂停", state.phase),
            "只有进行中的专题可以暂停",
        );
    }
    state.resume_phase = Some(state.phase);
    state.phase = Phase::Paused;
    record(
        &mut state,
        event_id,
        "pause",
        Some(reason.to_owned()),
        Vec::new(),
    );
    persist(root, "pause", state)
}

fn resume(root: &Path, mut state: State, event_id: &str) -> CliOutput {
    if state.phase != Phase::Paused {
        return reject(
            "resume",
            &state.topic,
            "PHASE_NOT_PAUSED",
            format!("当前阶段 {} 不是暂停", state.phase),
            "只有暂停的专题可以恢复",
        );
    }
    let Some(resume) = state.resume_phase.take() else {
        return reject(
            "resume",
            &state.topic,
            "RESUME_PHASE_MISSING",
            "暂停状态缺少恢复阶段".to_owned(),
            "检查状态文件",
        );
    };
    state.phase = resume;
    record(&mut state, event_id, "resume", None, Vec::new());
    persist(root, "resume", state)
}

fn abandon(root: &Path, mut state: State, event_id: &str, reason: &str) -> CliOutput {
    if state.phase.is_terminal() {
        return reject(
            "abandon",
            &state.topic,
            "PHASE_NOT_ABANDONABLE",
            format!("阶段 {} 不能标记为不采用", state.phase),
            "终态专题不能再放弃",
        );
    }
    state.phase = Phase::Abandoned;
    state.resume_phase = None;
    record(
        &mut state,
        event_id,
        "abandon",
        Some(reason.to_owned()),
        Vec::new(),
    );
    persist(root, "abandon", state)
}

/// 把旧规范版本下建立的专题状态迁移到当前规范版本。
/// 只更新版本并留下记录；不符合新内容契约的产物由后续的冻结、前进或确认拦下。
fn migrate(root: &Path, topic: &str, event_id: &str, expected_revision: u64) -> CliOutput {
    let mut state = match read_state_any_workflow_version(root, topic) {
        Ok(state) => state,
        Err(message) => {
            return reject(
                "migrate",
                topic,
                "STATE_NOT_FOUND",
                message,
                "检查专题标识或运行 init",
            );
        }
    };
    if state
        .records
        .iter()
        .any(|record| record.event_id == event_id)
    {
        return CliOutput::accepted("migrate", state);
    }
    if state.revision != expected_revision {
        return reject(
            "migrate",
            topic,
            "REVISION_MISMATCH",
            format!(
                "期望版本 {expected_revision} 与当前状态版本 {} 不一致",
                state.revision
            ),
            "重新读取状态后使用当前版本重试",
        );
    }
    let from = state.workflow_version;
    if from >= WORKFLOW_VERSION {
        return reject(
            "migrate",
            topic,
            "WORKFLOW_VERSION_NOT_OLDER",
            format!("状态的规范版本为 {from}，当前规范版本为 {WORKFLOW_VERSION}，无需迁移"),
            "只有旧规范版本下建立的专题需要迁移",
        );
    }
    state.workflow_version = WORKFLOW_VERSION;
    record(
        &mut state,
        event_id,
        "migrate",
        Some(format!("规范版本 {from} → {WORKFLOW_VERSION}")),
        Vec::new(),
    );
    persist(root, "migrate", state)
}

pub fn status(root: &Path, topic: &str) -> CliOutput {
    match read_state(root, topic) {
        Ok(state) => {
            let diagnostics = check_state(root, &state);
            CliOutput::status("status", state, diagnostics)
        }
        Err(message) => reject(
            "status",
            topic,
            "STATE_NOT_FOUND",
            message,
            "检查专题标识或运行 init",
        ),
    }
}

pub fn check(root: &Path, topic: &str) -> CliOutput {
    match read_state(root, topic) {
        Ok(state) => {
            let diagnostics = check_state(root, &state);
            let blocking = diagnostics
                .iter()
                .any(|item| item.severity == crate::model::Severity::Blocking);
            let mut output = CliOutput::status("check", state, diagnostics);
            if blocking {
                output.result = "rejected".to_owned();
            }
            output
        }
        Err(message) => reject(
            "check",
            topic,
            "STATE_NOT_FOUND",
            message,
            "检查专题标识或运行 init",
        ),
    }
}

pub fn verify(root: &Path, topic: &str) -> CliOutput {
    let state = match read_state(root, topic) {
        Ok(state) => state,
        Err(message) => return reject("verify", topic, "STATE_NOT_FOUND", message, "检查专题标识"),
    };
    let mut diagnostics = check_state(root, &state);
    let expected = projection::render(&state);
    let actual = fs::read_to_string(status_path(root, topic)).unwrap_or_default();
    if actual != expected {
        diagnostics.push(Diagnostic::blocking(
            "PROJECTION_STALE",
            Some(topic),
            Some(&relative(root, &status_path(root, topic))),
            None,
            "状态投影与权威状态不一致",
            "运行 project 重新生成投影",
        ));
    }
    let blocking = diagnostics
        .iter()
        .any(|item| item.severity == crate::model::Severity::Blocking);
    let mut output = CliOutput::status("verify", state, diagnostics);
    if blocking {
        output.result = "rejected".to_owned();
    }
    output
}

pub fn project(root: &Path, topic: &str) -> CliOutput {
    let state = match read_state(root, topic) {
        Ok(state) => state,
        Err(message) => {
            return reject("project", topic, "STATE_NOT_FOUND", message, "检查专题标识");
        }
    };
    match projection::write(root, &state) {
        Ok(_) => CliOutput::accepted("project", state),
        Err(message) => reject(
            "project",
            topic,
            "STATE_WRITE_FAILED",
            message,
            "检查磁盘与权限",
        ),
    }
}
