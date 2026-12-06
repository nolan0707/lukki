use std::path::Path;

use crate::model::{ObjectVersions, Phase, State, ToolError};
use crate::snapshot::status_path;
use crate::store::atomic_write;

pub fn allowed_next(
    state: &State,
    plan_confirmation_valid: bool,
    spec_compatible: bool,
) -> Vec<String> {
    if !spec_compatible {
        return vec!["resolve-workflow-version".to_owned()];
    }
    match state.phase {
        Phase::PendingConfirmation => vec!["confirm-plan", "pause", "check"],
        Phase::Researching if !plan_confirmation_valid => vec!["confirm-plan", "pause", "check"],
        Phase::Researching => vec!["confirm-plan", "submit-review", "pause", "check"],
        Phase::ResearchReview => vec!["confirm-research", "return-for-evidence", "pause", "check"],
        Phase::Designing => vec!["edit:02-design.md", "check"],
        Phase::Paused => vec!["resume"],
        Phase::DesignConfirmed
        | Phase::Validating
        | Phase::Implementing
        | Phase::Stable
        | Phase::Abandoned => vec!["check"],
    }
    .into_iter()
    .map(str::to_owned)
    .collect()
}

pub fn render(
    state: &State,
    objects: &ObjectVersions,
    next: &[String],
    projection_stale: bool,
) -> String {
    let latest = state.records.last();
    let result = latest
        .map(|record| {
            if record.projection_stale {
                "projection_stale"
            } else {
                record.decision.as_str()
            }
        })
        .unwrap_or("none");
    let diagnostics = latest
        .map(|record| {
            let items = record
                .rule_results
                .iter()
                .flat_map(|rule| rule.diagnostics.iter())
                .take(5)
                .map(|diagnostic| {
                    format!(
                        "{} {}：{}",
                        diagnostic.code,
                        diagnostic.path.as_deref().unwrap_or("<unknown>"),
                        diagnostic.message
                    )
                })
                .collect::<Vec<_>>();
            if items.is_empty() {
                "无".to_owned()
            } else {
                items.join("；")
            }
        })
        .unwrap_or_else(|| "无".to_owned());
    format!(
        "# {} 研究状态\n\n- 规范版本：{}\n- 阶段：{}\n- 状态版本：{}\n- 计划哈希：{}\n- 调研哈希：{}\n- 最近结果：{}\n- 诊断摘要：{}\n- 投影过期：{}\n- 允许的下一步：{}\n",
        state.topic,
        state.workflow_version,
        state.phase,
        state.revision,
        objects.get("plan_sha256").unwrap_or("未生成"),
        objects.get("research_sha256").unwrap_or("未生成"),
        result,
        diagnostics,
        if projection_stale { "是" } else { "否" },
        if next.is_empty() {
            "无".to_owned()
        } else {
            next.join("、")
        },
    )
}

pub fn write_projection(
    root: &Path,
    state: &State,
    objects: &ObjectVersions,
    next: &[String],
) -> Result<(), ToolError> {
    let content = render(state, objects, next, false);
    atomic_write(root, &status_path(&state.topic), content.as_bytes())
}

pub fn projection_matches(
    root: &Path,
    state: &State,
    objects: &ObjectVersions,
    next: &[String],
) -> bool {
    let current = render(state, objects, next, false);
    std::fs::read(root.join(status_path(&state.topic)))
        .is_ok_and(|bytes| bytes == current.as_bytes())
}
