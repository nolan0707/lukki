use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::model::{Decision, Phase};
use crate::store::{read_state, read_state_any_workflow_version, topic_dir};

#[derive(Debug, Deserialize)]
struct HookInput {
    hook_event_name: String,
    tool_name: String,
    tool_input: Value,
}

pub fn handle(root: &Path, input: &str) -> Option<Value> {
    let Ok(parsed) = serde_json::from_str::<HookInput>(input) else {
        return Some(failure("PreToolUse", "Hook 输入无效".to_owned()));
    };
    if parsed.hook_event_name != "PreToolUse" {
        return None;
    }
    match parsed.tool_name.as_str() {
        "Write" | "Edit" | "NotebookEdit" => {
            let path = parsed
                .tool_input
                .get("file_path")
                .or_else(|| parsed.tool_input.get("notebook_path"))
                .and_then(Value::as_str)
                .map(PathBuf::from);
            let Some(path) = path else {
                return Some(failure("PreToolUse", "缺少目标文件路径".to_owned()));
            };
            check_write(root, &path)
                .err()
                .map(|reason| failure("PreToolUse", reason))
        }
        "Agent" => check_agent(root, &parsed.tool_input)
            .err()
            .map(|reason| failure("PreToolUse", reason)),
        _ => None,
    }
}

pub fn failure(event: &str, message: String) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": event,
            "permissionDecision": "deny",
            "permissionDecisionReason": message,
        }
    })
}

fn relative_to_root(root: &Path, path: &Path) -> Option<String> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let relative = path.strip_prefix(root).ok()?;
    Some(relative.to_string_lossy().replace('\\', "/"))
}

fn topic_from_relative(relative: &str) -> Option<(&str, &str)> {
    let rest = relative.strip_prefix("docs/topics/")?;
    let (topic, tail) = rest.split_once('/')?;
    Some((topic, tail))
}

fn check_write(root: &Path, path: &Path) -> Result<(), String> {
    let Some(relative) = relative_to_root(root, path) else {
        return Ok(());
    };
    if let Some((topic, tail)) = topic_from_relative(&relative) {
        if tail.starts_with("state/") {
            return Err("专题 state/ 目录由 research-workflow 工具维护，不能直接写入".to_owned());
        }
        // 写入保护不依赖规范版本：尚未迁移的专题仍然受保护。
        if let Ok(state) = read_state_any_workflow_version(root, topic) {
            if let Some(artifact) = state
                .artifacts
                .iter()
                .rev()
                .find(|artifact| artifact.path == relative && !artifact.stale)
            {
                return Err(format!(
                    "产物 {} 已在阶段 {} 冻结；修改前请先回溯到该阶段或更早阶段",
                    artifact.path, artifact.stage
                ));
            }
            if matches!(tail, "validation.md" | "delivery.md")
                && state.phase < Phase::Validating
                && state.active_confirmation(Decision::Design).is_none()
            {
                return Err("设计确认前不能创建验证或交付记录".to_owned());
            }
        }
    }
    if (relative.starts_with("crates/") || relative.starts_with("experiments/"))
        && is_code_file(&relative)
        && let Some(blocker) = code_write_blocker(root, &relative)
    {
        return Err(blocker);
    }
    Ok(())
}

fn is_code_file(relative: &str) -> bool {
    relative.ends_with(".rs") || relative.ends_with("Cargo.toml")
}

fn code_write_blocker(root: &Path, relative: &str) -> Option<String> {
    let topics_root = root.join("docs/topics");
    let entries = std::fs::read_dir(&topics_root).ok()?;
    let mut unconfirmed = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !entry.path().is_dir() || name.starts_with('_') {
            continue;
        }
        let Ok(state) = read_state_any_workflow_version(root, &name) else {
            continue;
        };
        if state.phase.is_terminal() {
            continue;
        }
        if state.active_confirmation(Decision::Design).is_none() {
            unconfirmed.push(name);
        }
    }
    if unconfirmed.is_empty() {
        return None;
    }
    Some(format!(
        "写入 {relative} 前需要设计确认；以下专题尚无有效设计确认：{}。设计阶段验证方案设计和对外契约的端到端测试代码（含契约骨架、桩与最简实现）放在 contract-verification/<专题>/，该路径暂不受本规则检查；一次性实验请放 experiments/ 并确认不冒充验证结论",
        unconfirmed.join("、")
    ))
}

fn check_agent(root: &Path, tool_input: &Value) -> Result<(), String> {
    let prompt = tool_input
        .get("prompt")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(rest) = prompt
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("Research-Topic:"))
    else {
        return Ok(());
    };
    let topic = rest.trim();
    if topic.is_empty() {
        return Err("Research-Topic 行缺少专题标识".to_owned());
    }
    read_state(root, topic)?;
    let expected_dir = topic_dir(root, topic);
    if !expected_dir.exists() {
        return Err(format!("专题目录不存在：{}", expected_dir.display()));
    }
    Ok(())
}
