use std::path::Path;

use crate::model::State;
use crate::store::{status_path, write_atomic};

pub fn render(state: &State) -> String {
    let mut output = String::new();
    output.push_str(&format!("# {} 状态\n\n", state.topic));
    output.push_str(&format!("- 当前阶段：{}\n", state.phase));
    output.push_str(&format!("- 状态版本：{}\n", state.revision));
    output.push_str(&format!("- 规范版本：{}\n", state.workflow_version));
    if let Some(resume) = state.resume_phase {
        output.push_str(&format!("- 恢复阶段：{resume}\n"));
    }
    output.push_str("\n## 冻结产物\n\n");
    if state.artifacts.is_empty() {
        output.push_str("暂无。\n");
    } else {
        output.push_str("| 阶段 | 路径 | 修订 | 状态 | 摘要 |\n| --- | --- | --- | --- | --- |\n");
        for artifact in &state.artifacts {
            let status = if artifact.stale {
                "待复核"
            } else {
                "冻结"
            };
            let short = artifact.sha256.chars().take(12).collect::<String>();
            output.push_str(&format!(
                "| {} | {} | {} | {status} | {short} |\n",
                artifact.stage, artifact.path, artifact.revision
            ));
        }
    }
    output.push_str("\n## 确认记录\n\n");
    let active = state
        .confirmations
        .iter()
        .filter(|item| item.active)
        .collect::<Vec<_>>();
    if active.is_empty() {
        output.push_str("暂无有效确认。\n");
    } else {
        for confirmation in active {
            output.push_str(&format!(
                "- {}：{}（{}）\n",
                confirmation.decision.as_str(),
                confirmation.summary,
                confirmation.recorded_at
            ));
        }
    }
    output.push_str("\n## 最近检查点\n\n");
    match state.checkpoints.last() {
        Some(checkpoint) => {
            output.push_str(&format!("- 阶段：{}\n", checkpoint.phase));
            output.push_str(&format!("- 小结：{}\n", checkpoint.summary));
            output.push_str(&format!("- 下一步：{}\n", checkpoint.next_step));
            if !checkpoint.pending.is_empty() {
                output.push_str(&format!("- 待核验：{}\n", checkpoint.pending.join("；")));
            }
        }
        None => output.push_str("暂无。\n"),
    }
    output
}

pub fn write(root: &Path, state: &State) -> Result<String, String> {
    let rendered = render(state);
    let path = status_path(root, &state.topic);
    write_atomic(&path, &rendered)?;
    Ok(rendered)
}
