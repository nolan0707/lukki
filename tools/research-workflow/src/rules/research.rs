use std::collections::BTreeSet;

use super::markdown::{identifiers, is_placeholder, source_id, tables};
use super::{Evaluation, RuleContext};
use crate::model::{
    Confirmation, Diagnostic, Phase, SUPPORTED_WORKFLOW_VERSIONS, SourceRecord, SourcesFile, State,
};
use crate::snapshot::{
    global_source_index_path, plan_path, research_path, resolve_topic_relative, sources_path,
};

pub fn check_gate(context: &RuleContext<'_>) -> Evaluation<Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    if !SUPPORTED_WORKFLOW_VERSIONS.contains(&context.state.workflow_version) {
        diagnostics.push(gate_diagnostic(
            context,
            "WORKFLOW_VERSION_UNSUPPORTED",
            "Topic 绑定的规范版本不受当前工具支持",
        ));
    }
    if context.state.workflow_version != context.spec.version {
        diagnostics.push(gate_diagnostic(
            context,
            "WORKFLOW_VERSION_MISMATCH",
            "当前规范版本与 Topic 绑定版本不同",
        ));
    }
    let Some(event) = context.event else {
        return Err(Box::new(gate_diagnostic(
            context,
            "GATE-001",
            "检查缺少具体迁移事件",
        )));
    };
    if event.expected_revision != context.state.revision {
        diagnostics.push(gate_diagnostic(
            context,
            "STALE_REVISION",
            "预期状态版本已经过期",
        ));
    }
    match event.event_type.as_str() {
        "confirm-plan" => {
            if !matches!(
                context.state.phase,
                Phase::PendingConfirmation | Phase::Researching
            ) {
                diagnostics.push(gate_diagnostic(
                    context,
                    "INVALID_TRANSITION",
                    "当前阶段不能确认计划",
                ));
            }
            check_confirmation(
                context,
                event.confirmation.as_ref(),
                "plan",
                "plan_sha256",
                &event.expected_plan_sha256,
                &mut diagnostics,
            );
            if context.state.phase == Phase::Researching
                && latest_confirmation_hash(context.state, "plan")
                    == context.objects.get("plan_sha256")
            {
                diagnostics.push(gate_diagnostic(
                    context,
                    "PLAN_NOT_REVISED",
                    "调研中的计划确认必须绑定修订后的计划",
                ));
            }
        }
        "confirm-research" => {
            if context.state.phase != Phase::ResearchReview {
                diagnostics.push(gate_diagnostic(
                    context,
                    "INVALID_TRANSITION",
                    "只有调研审查可以确认调研并进入设计",
                ));
            }
            if !plan_confirmation_valid(context.state, context.objects.get("plan_sha256")) {
                diagnostics.push(gate_diagnostic(
                    context,
                    "PLAN_CONFIRMATION_STALE",
                    "当前计划没有有效确认",
                ));
            }
            check_confirmation(
                context,
                event.confirmation.as_ref(),
                "research",
                "research_sha256",
                &event.expected_research_sha256,
                &mut diagnostics,
            );
        }
        "submit-review" => {
            if context.state.phase != Phase::Researching {
                diagnostics.push(gate_diagnostic(
                    context,
                    "INVALID_TRANSITION",
                    "只有调研中可以提交调研审查",
                ));
            }
            if !plan_confirmation_valid(context.state, context.objects.get("plan_sha256")) {
                diagnostics.push(gate_diagnostic(
                    context,
                    "PLAN_CONFIRMATION_STALE",
                    "当前计划没有有效确认",
                ));
            }
        }
        "return-for-evidence" => {
            if context.state.phase != Phase::ResearchReview {
                diagnostics.push(gate_diagnostic(
                    context,
                    "INVALID_TRANSITION",
                    "只有调研审查可以退回补证",
                ));
            }
        }
        "pause" => {
            if !matches!(
                context.state.phase,
                Phase::PendingConfirmation | Phase::Researching | Phase::ResearchReview
            ) {
                diagnostics.push(gate_diagnostic(
                    context,
                    "INVALID_TRANSITION",
                    "第一阶段不允许从当前阶段暂停",
                ));
            }
        }
        "resume" => {
            if context.state.phase != Phase::Paused
                || !matches!(
                    context.state.resume_phase,
                    Some(Phase::PendingConfirmation | Phase::Researching | Phase::ResearchReview)
                )
            {
                diagnostics.push(gate_diagnostic(
                    context,
                    "INVALID_TRANSITION",
                    "当前没有第一阶段支持的暂停状态",
                ));
            }
            if matches!(
                context.state.resume_phase,
                Some(Phase::Researching | Phase::ResearchReview)
            ) && !plan_confirmation_valid(context.state, context.objects.get("plan_sha256"))
            {
                diagnostics.push(gate_diagnostic(
                    context,
                    "PLAN_CONFIRMATION_STALE",
                    "暂停期间计划发生变化，必须先重新确认",
                ));
            }
        }
        other => diagnostics.push(gate_diagnostic(
            context,
            "COMMAND_NOT_ENABLED",
            &format!("迁移事件 {other} 尚未开放"),
        )),
    }
    Ok(diagnostics)
}

fn check_confirmation(
    context: &RuleContext<'_>,
    confirmation: Option<&Confirmation>,
    expected_kind: &str,
    object_name: &str,
    expected_hash: &Option<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(confirmation) = confirmation else {
        diagnostics.push(gate_diagnostic(
            context,
            "CONFIRMATION_REQUIRED",
            "确认事件缺少确认记录",
        ));
        return;
    };
    if confirmation.kind != expected_kind || confirmation.submitted_by != "claude-code" {
        diagnostics.push(gate_diagnostic(
            context,
            "CONFIRMATION_INVALID",
            "确认类型或提交者不符合协议",
        ));
    }
    let actual = context.objects.get(object_name);
    if expected_hash.as_deref() != actual || confirmation.object_sha256.as_deref() != actual {
        diagnostics.push(gate_diagnostic(
            context,
            "OBJECT_HASH_MISMATCH",
            &format!("{object_name} 与当前对象不一致"),
        ));
    }
}

pub fn plan_confirmation_valid(state: &State, current_plan_hash: Option<&str>) -> bool {
    latest_confirmation_hash(state, "plan") == current_plan_hash && current_plan_hash.is_some()
}

fn latest_confirmation_hash<'a>(state: &'a State, kind: &str) -> Option<&'a str> {
    state
        .records
        .iter()
        .rev()
        .filter(|record| record.decision == "accepted")
        .filter_map(|record| record.confirmation.as_ref())
        .find(|confirmation| confirmation.kind == kind)
        .and_then(|confirmation| confirmation.object_sha256.as_deref())
}

pub fn check_source_coverage(context: &RuleContext<'_>) -> Evaluation<Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let Some(sources) = load_sources(context, &mut diagnostics)? else {
        return Ok(diagnostics);
    };
    if sources.schema_version != 1 || sources.topic != context.topic {
        diagnostics.push(research_diagnostic(
            context,
            "SRC-001",
            &sources_path(context.topic),
            None,
            "来源文件 schema_version 或 topic 不匹配",
            "使用 schema_version 1 和当前 Topic",
        ));
    }
    let mut seen = BTreeSet::new();
    for source in &sources.sources {
        let path = sources_path(context.topic);
        if source.source_id.trim().is_empty() || !seen.insert(source.source_id.clone()) {
            diagnostics.push(research_diagnostic(
                context,
                "SRC-001",
                &path,
                None,
                "来源标识为空或重复",
                "为每个来源设置唯一 source_id",
            ));
            continue;
        }
        if source.material_types.is_empty() {
            source_diagnostic(context, source, "资料类型不能为空", &mut diagnostics);
        }
        match source.coverage.as_str() {
            "fixed_version_tree" => {
                if !source.commit.as_deref().is_some_and(is_commit) || source.tree_paths.is_empty()
                {
                    source_diagnostic(
                        context,
                        source,
                        "固定版本路径核对需要 40 位 commit 和非空 tree_paths",
                        &mut diagnostics,
                    );
                }
            }
            "official_catalog" => {
                if is_optional_blank(&source.catalog_url)
                    || is_optional_blank(&source.catalog_read_at)
                {
                    source_diagnostic(
                        context,
                        source,
                        "官方目录筛查需要 catalog_url 和 catalog_read_at",
                        &mut diagnostics,
                    );
                }
            }
            "targeted_selection" => {
                if is_optional_blank(&source.selection_reason) {
                    source_diagnostic(
                        context,
                        source,
                        "定向选读需要 selection_reason",
                        &mut diagnostics,
                    );
                }
            }
            _ => source_diagnostic(context, source, "未知覆盖方式", &mut diagnostics),
        }
        if is_optional_blank(&source.case_path) {
            source_diagnostic(context, source, "来源缺少 case_path", &mut diagnostics);
        }
        for candidate in &source.candidates {
            match candidate.disposition.as_str() {
                "adopted" if is_optional_blank(&candidate.reading_ref) => {
                    source_diagnostic(
                        context,
                        source,
                        &format!("采用候选 {} 缺少 reading_ref", candidate.locator),
                        &mut diagnostics,
                    );
                }
                "excluded" if is_optional_blank(&candidate.reason) => {
                    source_diagnostic(
                        context,
                        source,
                        &format!("排除候选 {} 缺少 reason", candidate.locator),
                        &mut diagnostics,
                    );
                }
                "adopted" | "excluded" => {}
                "pending" => {}
                _ => source_diagnostic(
                    context,
                    source,
                    &format!("候选 {} 的 disposition 无效", candidate.locator),
                    &mut diagnostics,
                ),
            }
            if candidate.disposition == "adopted"
                && let Some(reference) = &candidate.reading_ref
            {
                check_reading_reference(context, source, reference, &mut diagnostics);
            }
        }
        match source.outcome.as_str() {
            "complete" => {
                if source
                    .candidates
                    .iter()
                    .any(|candidate| candidate.disposition == "pending")
                {
                    source_diagnostic(
                        context,
                        source,
                        "存在 pending 候选时不能声明 complete",
                        &mut diagnostics,
                    );
                }
                if !source.gaps.is_empty() {
                    source_diagnostic(
                        context,
                        source,
                        "complete 来源不能同时保留 gaps",
                        &mut diagnostics,
                    );
                }
            }
            "explicit_gap" => {
                if source.gaps.is_empty() {
                    source_diagnostic(
                        context,
                        source,
                        "explicit_gap 至少需要一项缺口",
                        &mut diagnostics,
                    );
                }
            }
            "incomplete" => {
                source_diagnostic(context, source, "来源覆盖尚未完成", &mut diagnostics)
            }
            _ => source_diagnostic(context, source, "未知来源 outcome", &mut diagnostics),
        }
        for gap in &source.gaps {
            if gap.evidence.trim().is_empty()
                || gap.questions.is_empty()
                || gap
                    .questions
                    .iter()
                    .any(|question| question.trim().is_empty())
                || gap.required_condition.trim().is_empty()
            {
                source_diagnostic(
                    context,
                    source,
                    "缺口必须包含 evidence、非空 questions 和 required_condition",
                    &mut diagnostics,
                );
            }
        }
    }
    Ok(diagnostics)
}

fn check_reading_reference(
    context: &RuleContext<'_>,
    source: &SourceRecord,
    reference: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (path, anchor) = reference
        .split_once('#')
        .map_or((reference, None), |(p, a)| (p, Some(a)));
    match resolve_topic_relative(context.topic, path) {
        Ok(path) if context.snapshot.contains(&path) => {
            if let Some(anchor) = anchor {
                let valid = context
                    .snapshot
                    .text(&path)
                    .and_then(|text| text.ok())
                    .is_some_and(|text| {
                        super::markdown::heading_anchors(text)
                            .iter()
                            .any(|item| item == anchor)
                    });
                if !valid {
                    source_diagnostic(
                        context,
                        source,
                        &format!("阅读记录锚点无效：{reference}"),
                        diagnostics,
                    );
                }
            }
        }
        _ => source_diagnostic(
            context,
            source,
            &format!("阅读记录路径无效：{reference}"),
            diagnostics,
        ),
    }
}

pub fn check_source_links(context: &RuleContext<'_>) -> Evaluation<Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let Some(sources) = load_sources(context, &mut diagnostics)? else {
        return Ok(diagnostics);
    };
    let plan_path = plan_path(context.topic);
    let plan_text =
        required_text(context, &plan_path, "SRC-002", &mut diagnostics).unwrap_or_default();
    let research_path = research_path(context.topic);
    let research_ids = required_text(context, &research_path, "SRC-002", &mut diagnostics)
        .map(|text| {
            research_ids_from_text(text)
                .into_iter()
                .collect::<BTreeSet<_>>()
        })
        .unwrap_or_default();
    if research_ids.is_empty() {
        diagnostics.push(research_diagnostic(
            context,
            "SRC-002",
            &research_path,
            None,
            "调研资料表没有来源标识",
            "在带 research-sources 标识的资料表首列登记 source_id",
        ));
    }
    let index_path = global_source_index_path();
    let index =
        required_text(context, &index_path, "SRC-002", &mut diagnostics).unwrap_or_default();
    let structured_ids = sources
        .sources
        .iter()
        .map(|source| source.source_id.clone())
        .collect::<BTreeSet<_>>();
    for id in &structured_ids {
        if !contains_source_id(plan_text, id) {
            diagnostics.push(research_diagnostic(
                context,
                "SRC-002",
                &plan_path,
                None,
                &format!("结构化来源 {id} 未登记在当前计划"),
                "在计划中登记该 source_id，或移除未获计划批准的来源",
            ));
        }
        if !research_ids.contains(id) {
            diagnostics.push(research_diagnostic(
                context,
                "SRC-002",
                &research_path,
                None,
                &format!("结构化来源 {id} 在调研资料表中缺失"),
                "在带 research-sources 标识的资料表中登记同一 source_id",
            ));
        }
        if !index.contains(id) {
            diagnostics.push(research_diagnostic(
                context,
                "SRC-002",
                &index_path,
                None,
                &format!("全局来源索引缺少 {id}"),
                "在 sources.md 中使用相同 source_id",
            ));
        }
    }
    for id in research_ids.difference(&structured_ids) {
        diagnostics.push(research_diagnostic(
            context,
            "SRC-002",
            &research_path,
            None,
            &format!("调研资料表来源 {id} 没有结构化覆盖记录"),
            "在 sources.json 中登记该来源，或移除孤立关联",
        ));
    }
    for source in &sources.sources {
        let Some(case_path) = &source.case_path else {
            continue;
        };
        let Ok(case_path) = resolve_topic_relative(context.topic, case_path) else {
            source_diagnostic_with_rule(
                context,
                "SRC-002",
                source,
                "案例路径越过仓库边界",
                &mut diagnostics,
            );
            continue;
        };
        match context.snapshot.text(&case_path) {
            Some(Ok(case_text)) => {
                if !case_has_source_id(case_text, &source.source_id) {
                    diagnostics.push(research_diagnostic(
                        context,
                        "SRC-002",
                        &case_path,
                        None,
                        "案例基本信息缺少匹配的 source_id",
                        "在案例基本信息中登记 source_id",
                    ));
                }
            }
            _ => diagnostics.push(research_diagnostic(
                context,
                "SRC-002",
                &case_path,
                None,
                "案例文件不存在或不是有效 UTF-8",
                "修复 case_path 和案例文件",
            )),
        }
    }
    Ok(diagnostics)
}

pub fn check_requirements(context: &RuleContext<'_>) -> Evaluation<Vec<Diagnostic>> {
    requirements(context).map(|(_, diagnostics)| diagnostics)
}

#[derive(Debug)]
pub struct Requirement {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub examples: String,
    pub basis: String,
    pub limitations: String,
    pub line: usize,
}

pub fn requirements(context: &RuleContext<'_>) -> Evaluation<(Vec<Requirement>, Vec<Diagnostic>)> {
    let path = research_path(context.topic);
    let Some(text) = required_text(context, &path, "REQ-001", &mut Vec::new()) else {
        return Ok((
            Vec::new(),
            vec![research_diagnostic(
                context,
                "REQ-001",
                &path,
                None,
                "调研正文不存在或不是有效 UTF-8",
                "创建并完善 01-research.md",
            )],
        ));
    };
    let mut diagnostics = Vec::new();
    let mut requirements = Vec::new();
    const REQUIREMENT_HEADER: [&str; 7] = [
        "编号",
        "需求名称",
        "初步分类",
        "候选需求",
        "实例化示例",
        "主要依据",
        "限定",
    ];
    for table in tables(text) {
        let is_requirement_table = table.rows.iter().any(|row| {
            let id = row.cells.first().map(String::as_str).unwrap_or_default();
            is_prefixed_id(id, 'F') || is_prefixed_id(id, 'N')
        }) || (table.header.first().map(String::as_str) == Some("编号")
            && table.header.iter().any(|cell| cell == "需求名称"));
        if is_requirement_table
            && !table
                .header
                .iter()
                .map(String::as_str)
                .eq(REQUIREMENT_HEADER)
        {
            diagnostics.push(research_diagnostic(
                context,
                "REQ-001",
                &path,
                Some(table.line),
                &format!("需求表头不是标准的七列：{}", table.header.join("、")),
                "使用编号、需求名称、初步分类、候选需求、实例化示例、主要依据、限定七个独立表头",
            ));
        }
        if is_requirement_table && table.separator.len() != 7 {
            diagnostics.push(research_diagnostic(
                context,
                "REQ-001",
                &path,
                Some(table.line + 1),
                &format!("需求表分隔行不是七列，实际为 {} 列", table.separator.len()),
                "为七个表头分别提供独立的 --- 分隔单元格",
            ));
        }
        for row in table.rows {
            let id = row.cells.first().map(String::as_str).unwrap_or_default();
            if !is_prefixed_id(id, 'F') && !is_prefixed_id(id, 'N') {
                continue;
            }
            if row.cells.len() != 7 {
                diagnostics.push(research_diagnostic(
                    context,
                    "REQ-001",
                    &path,
                    Some(row.line),
                    &format!("需求 {id} 不是七列"),
                    "使用编号、需求名称、初步分类、候选需求、实例化示例、主要依据和限定七列",
                ));
                continue;
            }
            requirements.push(Requirement {
                id: id.to_owned(),
                name: row.cells[1].clone(),
                category: row.cells[2].clone(),
                description: row.cells[3].clone(),
                examples: row.cells[4].clone(),
                basis: row.cells[5].clone(),
                limitations: row.cells[6].clone(),
                line: row.line,
            });
        }
    }
    if requirements.is_empty() {
        diagnostics.push(research_diagnostic(
            context,
            "REQ-001",
            &path,
            None,
            "没有功能或非功能需求",
            "按七列表格登记 F/N 需求",
        ));
    }
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    for requirement in &requirements {
        if !ids.insert(requirement.id.clone()) {
            requirement_diagnostic(context, requirement, "需求编号重复", &mut diagnostics);
        }
        if is_placeholder(&requirement.name) || !names.insert(requirement.name.clone()) {
            requirement_diagnostic(context, requirement, "需求名称为空或重复", &mut diagnostics);
        }
        if !matches!(
            requirement.category.as_str(),
            "最小必需" | "条件可选" | "不纳入"
        ) {
            requirement_diagnostic(context, requirement, "需求初步分类无效", &mut diagnostics);
        }
        if is_placeholder(&requirement.description) {
            requirement_diagnostic(
                context,
                requirement,
                "需求正文为空或仍是占位符",
                &mut diagnostics,
            );
        }
        if is_placeholder(&requirement.examples) {
            requirement_diagnostic(
                context,
                requirement,
                "需求示例为空或仍是占位符",
                &mut diagnostics,
            );
        }
        if is_placeholder(&requirement.basis) {
            requirement_diagnostic(
                context,
                requirement,
                "需求主要依据为空或仍是占位符",
                &mut diagnostics,
            );
        }
        if is_placeholder(&requirement.limitations) {
            requirement_diagnostic(
                context,
                requirement,
                "需求限定为空或仍是占位符；无额外限定时填写“无补充限定”",
                &mut diagnostics,
            );
        }
    }
    let definitions = definitions(text, &requirements);
    for reference in identifiers(text) {
        if !definitions.contains(&reference) {
            diagnostics.push(research_diagnostic(
                context,
                "REQ-001",
                &path,
                None,
                &format!("引用 {reference} 没有对应定义"),
                "补充定义或修正 P/I/F/N 引用",
            ));
        }
    }
    Ok((requirements, diagnostics))
}

pub fn check_evidence(context: &RuleContext<'_>) -> Evaluation<Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let Some(sources) = load_sources(context, &mut diagnostics)? else {
        return Ok(diagnostics);
    };
    let (requirements, _) = requirements(context)?;
    let research = research_path(context.topic);
    let definitions = required_text(context, &research, "EVD-001", &mut diagnostics)
        .map(|text| definitions(text, &requirements))
        .unwrap_or_default();
    let case_paths = sources
        .sources
        .iter()
        .filter_map(|source| source.case_path.as_ref())
        .filter_map(|path| resolve_topic_relative(context.topic, path).ok())
        .collect::<BTreeSet<_>>();
    for requirement in &requirements {
        let basis = &requirement.basis;
        if basis.contains("本质推导") {
            let references = identifiers(basis);
            if !references
                .iter()
                .any(|id| (id.starts_with('P') || id.starts_with('I')) && definitions.contains(id))
            {
                requirement_diagnostic_with_rule(
                    context,
                    "EVD-001",
                    requirement,
                    "本质推导必须引用已定义的 P 或 I 编号",
                    &mut diagnostics,
                );
            }
        }
        if basis.contains("运行事实") && !basis.contains("](") {
            requirement_diagnostic_with_rule(
                context,
                "EVD-001",
                requirement,
                "运行事实必须链接到运行结果",
                &mut diagnostics,
            );
        }
        if !basis.contains("本质推导")
            && !basis.contains("项目约束")
            && !basis.contains("推断")
            && !basis.contains("假设")
        {
            let linked = markdown_link_targets(basis).into_iter().any(|target| {
                let path = target.split('#').next().unwrap_or_default();
                resolve_topic_relative(context.topic, path)
                    .is_ok_and(|path| case_paths.contains(&path))
            });
            if !linked {
                requirement_diagnostic_with_rule(
                    context,
                    "EVD-001",
                    requirement,
                    "来源行为依据必须链接到当前 Topic 的案例",
                    &mut diagnostics,
                );
            }
        }
    }
    for source in &sources.sources {
        let Some(case_path) = source.case_path.as_ref() else {
            continue;
        };
        let Ok(case_path) = resolve_topic_relative(context.topic, case_path) else {
            continue;
        };
        let Some(Ok(case_text)) = context.snapshot.text(&case_path) else {
            diagnostics.push(research_diagnostic(
                context,
                "EVD-001",
                &case_path,
                None,
                "案例不存在或编码无效",
                "修复案例文件",
            ));
            continue;
        };
        let mut reading_table_found = false;
        for table in tables(case_text) {
            if table.header.first().map(String::as_str) != Some("文件或文档") {
                continue;
            }
            reading_table_found = true;
            for row in table.rows {
                if row.cells.len() != 4 {
                    diagnostics.push(research_diagnostic(
                        context,
                        "EVD-001",
                        &case_path,
                        Some(row.line),
                        "实际阅读记录不是四列",
                        "保留资料、范围、证据类型和事实四列",
                    ));
                    continue;
                }
                let evidence_type = row.cells[2].as_str();
                if !matches!(
                    evidence_type,
                    "文档事实" | "源码事实" | "运行事实" | "推断" | "假设"
                ) {
                    diagnostics.push(research_diagnostic(
                        context,
                        "EVD-001",
                        &case_path,
                        Some(row.line),
                        "实际阅读记录的证据类型无效",
                        "使用规定的证据类型",
                    ));
                }
                if evidence_type == "源码事实" && !source.commit.as_deref().is_some_and(is_commit)
                {
                    diagnostics.push(research_diagnostic(
                        context,
                        "EVD-001",
                        &case_path,
                        Some(row.line),
                        "源码事实缺少固定 commit",
                        "在来源记录中填写 40 位 commit",
                    ));
                }
                if evidence_type == "运行事实"
                    && !row.cells[3].contains("](")
                    && !row.cells[0].contains("](")
                {
                    diagnostics.push(research_diagnostic(
                        context,
                        "EVD-001",
                        &case_path,
                        Some(row.line),
                        "运行事实缺少原始输出链接",
                        "链接到实际运行结果",
                    ));
                }
            }
        }
        if !reading_table_found {
            diagnostics.push(research_diagnostic(
                context,
                "EVD-001",
                &case_path,
                None,
                "案例缺少实际阅读记录表",
                "按模板记录实际阅读范围和证据类型",
            ));
        }
        if case_text.lines().any(|line| line.contains("文档事实"))
            && !case_text.contains("调研日期：")
        {
            diagnostics.push(research_diagnostic(
                context,
                "EVD-001",
                &case_path,
                None,
                "文档事实缺少调研日期",
                "在案例基本信息中记录实际读取日期",
            ));
        }
    }
    Ok(diagnostics)
}

fn load_sources(
    context: &RuleContext<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Evaluation<Option<SourcesFile>> {
    let path = sources_path(context.topic);
    if !context.snapshot.contains(&path) {
        diagnostics.push(research_diagnostic(
            context,
            "SRC-001",
            &path,
            None,
            "来源覆盖文件不存在",
            "创建 control/sources.json",
        ));
        return Ok(None);
    }
    crate::snapshot::parse_sources(context.snapshot, context.topic)
        .map(Some)
        .map_err(|error| {
            Box::new(research_diagnostic(
                context,
                "SRC-001",
                &path,
                None,
                &format!("来源覆盖 JSON 无效：{error}"),
                "修正 JSON 和字段类型",
            ))
        })
}

fn research_ids_from_text(text: &str) -> Vec<String> {
    const RESEARCH_SOURCE_MARKER: &str = "<!-- research-workflow: research-sources -->";
    tables(text)
        .into_iter()
        .find(|table| table_has_marker(text, table.line, RESEARCH_SOURCE_MARKER))
        .into_iter()
        .flat_map(|table| table.rows)
        .filter_map(|row| row.cells.first().map(|cell| source_id(cell)))
        .filter(|id| !is_placeholder(id))
        .collect()
}

fn table_has_marker(text: &str, table_line: usize, marker: &str) -> bool {
    text.lines()
        .take(table_line.saturating_sub(1))
        .filter(|line| !line.trim().is_empty())
        .last()
        .is_some_and(|line| line.trim() == marker)
}

fn contains_source_id(text: &str, source_id: &str) -> bool {
    !source_id.is_empty()
        && text.match_indices(source_id).any(|(start, matched)| {
            let before = text[..start].chars().next_back();
            let after = text[start + matched.len()..].chars().next();
            !before.is_some_and(is_source_id_character)
                && !after.is_some_and(is_source_id_character)
        })
}

fn is_source_id_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '-' | '_')
}

fn case_has_source_id(text: &str, expected: &str) -> bool {
    text.lines().any(|line| {
        line.contains("source_id")
            && line
                .split(['：', ':'])
                .nth(1)
                .is_some_and(|value| value.trim().trim_matches('`') == expected)
    })
}

fn definitions(text: &str, requirements: &[Requirement]) -> BTreeSet<String> {
    let mut definitions = requirements
        .iter()
        .map(|requirement| requirement.id.clone())
        .collect::<BTreeSet<_>>();
    for table in tables(text) {
        for row in table.rows {
            if let Some(id) = row.cells.first()
                && (is_prefixed_id(id, 'P') || is_prefixed_id(id, 'I'))
                && row.cells.len() > 1
                && !is_placeholder(&row.cells[1])
            {
                definitions.insert(id.clone());
            }
        }
    }
    definitions
}

fn markdown_link_targets(text: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut remainder = text;
    while let Some(start) = remainder.find("](") {
        let Some(end) = remainder[start + 2..].find(')') else {
            break;
        };
        targets.push(remainder[start + 2..start + 2 + end].to_owned());
        remainder = &remainder[start + 2 + end + 1..];
    }
    targets
}

fn required_text<'a>(
    context: &RuleContext<'a>,
    path: &str,
    rule: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<&'a str> {
    match context.snapshot.text(path) {
        Some(Ok(text)) => Some(text),
        _ => {
            diagnostics.push(research_diagnostic(
                context,
                rule,
                path,
                None,
                "文件不存在或不是有效 UTF-8",
                "创建或修复该输入文件",
            ));
            None
        }
    }
}

fn is_prefixed_id(id: &str, prefix: char) -> bool {
    id.len() == 3
        && id.starts_with(prefix)
        && id[1..].chars().all(|character| character.is_ascii_digit())
}

fn is_commit(value: &str) -> bool {
    value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn is_optional_blank(value: &Option<String>) -> bool {
    value.as_deref().is_none_or(|value| value.trim().is_empty())
}

fn gate_diagnostic(context: &RuleContext<'_>, code: &str, message: &str) -> Diagnostic {
    Diagnostic::new(
        code,
        Some(context.topic),
        Some(&plan_path(context.topic)),
        None,
        message,
        "读取当前状态和规范，修复后使用新事件重试",
    )
}

fn source_diagnostic(
    context: &RuleContext<'_>,
    source: &SourceRecord,
    message: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    source_diagnostic_with_rule(context, "SRC-001", source, message, diagnostics);
}

fn source_diagnostic_with_rule(
    context: &RuleContext<'_>,
    rule: &str,
    source: &SourceRecord,
    message: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    diagnostics.push(research_diagnostic(
        context,
        rule,
        &sources_path(context.topic),
        None,
        &format!("来源 {}：{message}", source.source_id),
        "补齐来源覆盖记录后重新检查",
    ));
}

fn requirement_diagnostic(
    context: &RuleContext<'_>,
    requirement: &Requirement,
    message: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    requirement_diagnostic_with_rule(context, "REQ-001", requirement, message, diagnostics);
}

fn requirement_diagnostic_with_rule(
    context: &RuleContext<'_>,
    rule: &str,
    requirement: &Requirement,
    message: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    diagnostics.push(research_diagnostic(
        context,
        rule,
        &research_path(context.topic),
        Some(requirement.line),
        &format!("{}：{message}", requirement.id),
        "修复需求行及关联引用",
    ));
}

fn research_diagnostic(
    context: &RuleContext<'_>,
    rule: &str,
    path: &str,
    line: Option<usize>,
    message: &str,
    remediation: &str,
) -> Diagnostic {
    Diagnostic::new(
        rule,
        Some(context.topic),
        Some(path),
        line,
        message,
        remediation,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_commit_and_ids() {
        assert!(is_commit(&"a".repeat(40)));
        assert!(!is_commit("main"));
        assert!(is_prefixed_id("F01", 'F'));
        assert!(!is_prefixed_id("F1", 'F'));
    }

    #[test]
    fn reads_only_marked_research_source_tables_without_requiring_display_headers() {
        let marked = "<!-- research-workflow: research-sources -->\n| 项目 | 证据摘要 |\n| --- | --- |\n| source-one | 阅读记录链接 |\n";
        let unmarked = "| 来源 | 固定源码版本 | 动态资料读取日期 | 覆盖方式 | 覆盖结论 | 覆盖缺口 | 实际阅读范围 | 证据类型 | 支持的结论 |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |\n| source-two | v1 | 不适用 | 定向选读 | 明确缺口 | 未读 | src/ | 源码 | Loop |\n";
        assert_eq!(research_ids_from_text(marked), ["source-one"]);
        assert!(research_ids_from_text(unmarked).is_empty());
    }

    #[test]
    fn reads_marked_research_source_table_after_blank_lines() {
        let marked = "<!-- research-workflow: research-sources -->\n\n\n| 项目 | 证据摘要 |\n| --- | --- |\n| source-one | 阅读记录链接 |\n";
        assert_eq!(research_ids_from_text(marked), ["source-one"]);
    }

    #[test]
    fn does_not_cross_non_empty_content_to_find_research_source_marker() {
        let separated = "<!-- research-workflow: research-sources -->\n\n这里还有一段说明。\n\n| 项目 | 证据摘要 |\n| --- | --- |\n| source-one | 阅读记录链接 |\n";
        assert!(research_ids_from_text(separated).is_empty());
    }

    #[test]
    fn matches_whole_source_ids_in_plan_text() {
        let plan = "| source-one |\n| prefixed-source-one-suffix |\n| source_one |\n";
        assert!(contains_source_id(plan, "source-one"));
        assert!(contains_source_id(plan, "source_one"));
        assert!(!contains_source_id(plan, "source"));
        assert!(!contains_source_id(plan, "source-two"));
    }

    #[test]
    fn reads_structured_case_source_id() {
        assert!(case_has_source_id(
            "- source_id：example-project",
            "example-project"
        ));
        assert!(!case_has_source_id("- source_id：other", "example-project"));
    }
}
