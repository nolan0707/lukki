use std::fs;
use std::path::Path;

use research_workflow::host::handle;
use research_workflow::model::{Decision, WORKFLOW_VERSION};
use research_workflow::store::read_state;
use research_workflow::workflow::{self, Request};
use serde_json::json;
use tempfile::TempDir;

const TOPIC: &str = "TEST-001";

fn setup() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("docs/topics")).unwrap();
    fs::write(dir.path().join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/WORKFLOW.md"), "规范版本：3\n").unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Init {
            topic: TOPIC.to_owned(),
        },
    );
    assert_eq!(output.result, "accepted");
    dir
}

fn hook(root: &Path, tool: &str, path: &str) -> serde_json::Value {
    let input = json!({
        "hook_event_name": "PreToolUse",
        "tool_name": tool,
        "tool_input": { "file_path": root.join(path).to_string_lossy() }
    })
    .to_string();
    handle(root, &input).unwrap_or(serde_json::Value::Null)
}

#[test]
fn blocks_direct_writes_to_state_directory() {
    let dir = setup();
    let result = hook(dir.path(), "Write", "docs/topics/TEST-001/state/state.json");
    assert_eq!(result["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn allows_writing_unfrozen_topic_artifact() {
    let dir = setup();
    let result = hook(dir.path(), "Write", "docs/topics/TEST-001/direction.md");
    assert!(result.is_null());
}

#[test]
fn unmigrated_topic_keeps_write_protection() {
    let dir = setup();
    fs::write(
        dir.path().join("docs/topics/TEST-001/direction.md"),
        "# 方向\n",
    )
    .unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Freeze {
            topic: TOPIC.to_owned(),
            event_id: "f1".to_owned(),
            expected_revision: 1,
            path: "docs/topics/TEST-001/direction.md".to_owned(),
        },
    );
    assert_eq!(output.result, "accepted");
    let path = dir.path().join("docs/topics/TEST-001/state/state.json");
    let current = format!("\"workflow_version\": {WORKFLOW_VERSION}");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(&current));
    fs::write(
        &path,
        text.replace(
            &current,
            &format!("\"workflow_version\": {}", WORKFLOW_VERSION - 1),
        ),
    )
    .unwrap();
    assert!(read_state(dir.path(), TOPIC).is_err());

    let frozen = hook(dir.path(), "Edit", "docs/topics/TEST-001/direction.md");
    assert_eq!(frozen["hookSpecificOutput"]["permissionDecision"], "deny");
    let code = hook(dir.path(), "Write", "crates/agent-tools/src/lib.rs");
    assert_eq!(code["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn blocks_writing_frozen_artifact() {
    let dir = setup();
    fs::write(
        dir.path().join("docs/topics/TEST-001/direction.md"),
        "# 方向\n",
    )
    .unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Freeze {
            topic: TOPIC.to_owned(),
            event_id: "f1".to_owned(),
            expected_revision: 1,
            path: "docs/topics/TEST-001/direction.md".to_owned(),
        },
    );
    assert_eq!(output.result, "accepted");
    let result = hook(dir.path(), "Edit", "docs/topics/TEST-001/direction.md");
    assert_eq!(result["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn blocks_code_writes_without_design_confirmation() {
    let dir = setup();
    let result = hook(dir.path(), "Write", "crates/agent-core/src/lib.rs");
    assert_eq!(result["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn allows_code_writes_after_design_confirmation() {
    let dir = setup();
    let state = read_state(dir.path(), TOPIC).unwrap();
    let mut state = state;
    state.phase = research_workflow::model::Phase::Designing;
    state
        .confirmations
        .push(research_workflow::model::Confirmation {
            decision: Decision::Design,
            summary: "确认".to_owned(),
            active: true,
            recorded_at: "0".to_owned(),
            reopened_reason: None,
        });
    research_workflow::store::save_state(dir.path(), &state).unwrap();
    let result = hook(dir.path(), "Write", "crates/agent-core/src/lib.rs");
    assert!(result.is_null());
}

#[test]
fn does_not_check_contract_verification_path() {
    // 设计阶段的契约验证代码单独放在 contract-verification/，规则暂不检查该路径。
    let dir = setup();
    for path in [
        "contract-verification/TEST-001/Cargo.toml",
        "contract-verification/TEST-001/src/lib.rs",
        "contract-verification/TEST-001/tests/call_flow.rs",
    ] {
        let result = hook(dir.path(), "Write", path);
        assert!(result.is_null(), "{path} 不应被拦截");
    }
}
