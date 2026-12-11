mod common;

use std::fs;

use common::{Fixture, TOPIC};
use research_workflow::host;
use research_workflow::snapshot::{plan_path, state_path, status_path};
use research_workflow::workflow::{self, Request};
use serde_json::{Value, json};

fn call(
    fixture: &Fixture,
    event: &str,
    tool: &str,
    tool_input: Value,
    response: Option<Value>,
) -> Option<Value> {
    let mut input = json!({
        "session_id": "test-session",
        "cwd": fixture.root(),
        "hook_event_name": event,
        "tool_name": tool,
        "tool_input": tool_input,
        "tool_use_id": "tool-test"
    });
    if let Some(response) = response {
        input["tool_response"] = response;
    }
    host::handle(fixture.root(), &input.to_string())
}

fn pre(fixture: &Fixture, tool: &str, input: Value) -> Option<Value> {
    call(fixture, "PreToolUse", tool, input, None)
}

fn denied(output: Option<Value>) -> String {
    let output = output.expect("expected a deny decision");
    assert_eq!(output["hookSpecificOutput"]["permissionDecision"], "deny");
    output["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn absolute(fixture: &Fixture, path: &str) -> String {
    fixture.root().join(path).to_string_lossy().into_owned()
}

#[test]
fn pending_topic_allows_only_planning_and_blocks_unconfirmed_research() {
    let fixture = Fixture::new();
    fixture.init();
    assert!(
        pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, &plan_path(TOPIC)), "content": "plan"})
        )
        .is_none()
    );
    assert!(
        pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/00-research-plan.tmp.md"), "content": "temporary plan for Obsidian rename"})
        )
        .is_none()
    );
    assert!(
        denied(pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/00-research-plan.other.md"), "content": "not a supported temporary plan"})
        ))
        .contains("不属于当前阶段允许修改")
    );
    assert!(
        denied(pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/01-research.md"), "content": "research"})
        ))
        .contains("不能写入调研正文")
    );
    assert!(
        denied(pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/02-design.md"), "content": "design"})
        ))
        .contains("不能创建或修改设计")
    );
    assert!(
        denied(pre(
            &fixture,
            "Edit",
            json!({"file_path": absolute(&fixture, &state_path(TOPIC)), "old_string": "a", "new_string": "b"})
        ))
        .contains("只能由")
    );
    assert!(
        denied(pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, &status_path(TOPIC)), "content": "fake"})
        ))
        .contains("只能由")
    );
    assert!(
        denied(pre(
            &fixture,
            "Read",
            json!({"file_path": absolute(&fixture, "external/repo/README.md")})
        ))
        .contains("RESEARCH_TOPIC")
    );
    assert!(
        denied(pre(
            &fixture,
            "Grep",
            json!({"path": absolute(&fixture, "external/repo"), "pattern": "loop"})
        ))
        .contains("RESEARCH_TOPIC")
    );
    assert!(
        pre(
            &fixture,
            "Read",
            json!({"file_path": absolute(&fixture, &plan_path(TOPIC))})
        )
        .is_none()
    );
    assert!(
        denied(pre(&fixture, "Agent", json!({"prompt": "研究循环"}))).contains("Research-Topic")
    );
    assert!(
        denied(pre(
            &fixture,
            "Agent",
            json!({"prompt": "Research-Topic: TEST-001\n研究循环"})
        ))
        .contains("不能启动研究或设计子代理")
    );
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": "cat external/repo/README.md"})
        ))
        .contains("RESEARCH_TOPIC")
    );
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": format!("{}/target/debug/research-workflow host-hook", fixture.root().display())})
        ))
        .contains("只能由项目 Hook")
    );
}

#[test]
fn historical_adoption_allows_only_registered_existing_case_repairs() {
    let historical = Fixture::new();
    historical.add_valid_research();
    historical.init();
    assert!(
        pre(
            &historical,
            "Edit",
            json!({"file_path": absolute(&historical, "docs/topics/TEST-001/01-research.md"), "old_string": "old-link", "new_string": "new-link"})
        )
        .is_none()
    );
    assert!(
        pre(
            &historical,
            "Edit",
            json!({"file_path": absolute(&historical, common::CASE_PATH), "old_string": "old-link", "new_string": "new-link"})
        )
        .is_none()
    );

    let new_topic = Fixture::new();
    new_topic.init();
    new_topic.add_valid_research();
    assert!(
        denied(pre(
            &new_topic,
            "Edit",
            json!({"file_path": absolute(&new_topic, common::CASE_PATH), "old_string": "old-link", "new_string": "new-link"})
        ))
        .contains("不能修改研究案例或索引")
    );
}

#[test]
fn researching_requires_current_plan_and_design_requires_research_confirmation() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    assert!(
        pre(
            &fixture,
            "Bash",
            json!({"command": "RESEARCH_TOPIC=TEST-001 sed -n '1,20p' external/repo/src/lib.rs"})
        )
        .is_none()
    );
    assert!(
        pre(
            &fixture,
            "Agent",
            json!({"prompt": "Research-Topic: TEST-001\n只读取计划内来源", "description": "研究", "subagent_type": "Explore"})
        )
        .is_none()
    );
    assert!(
        pre(
            &fixture,
            "Edit",
            json!({"file_path": absolute(&fixture, common::CASE_PATH), "old_string": "a", "new_string": "b"})
        )
        .is_none()
    );
    assert!(
        denied(pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/02-design.md"), "content": "design"})
        ))
        .contains("不能创建或修改设计")
    );

    fixture.write(&plan_path(TOPIC), "# 已修订计划\n");
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": "RESEARCH_TOPIC=TEST-001 cat external/repo/src/lib.rs"})
        ))
        .contains("计划确认已失效")
    );
    assert!(
        denied(pre(
            &fixture,
            "Edit",
            json!({"file_path": absolute(&fixture, common::CASE_PATH), "old_string": "a", "new_string": "b"})
        ))
        .contains("计划确认已失效")
    );

    let fixture = Fixture::new();
    fixture.enter_review();
    assert_eq!(
        workflow::status(fixture.root(), TOPIC).phase,
        Some(research_workflow::Phase::ResearchReview)
    );
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": "RESEARCH_TOPIC=TEST-001 cat external/repo/src/lib.rs"})
        ))
        .contains("不能访问 external")
    );
    assert!(
        pre(
            &fixture,
            "Edit",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/01-research.md"), "old_string": "a", "new_string": "b"})
        )
        .is_none()
    );
    let status = workflow::status(fixture.root(), TOPIC);
    let accepted = workflow::execute(
        fixture.root(),
        &Request::ConfirmResearch {
            topic: TOPIC.to_owned(),
            event_id: "research-1".to_owned(),
            expected_revision: status.revision.unwrap(),
            expected_research_sha256: fixture.current_research_hash(),
        },
    );
    assert_eq!(accepted.result, "accepted", "{accepted:?}");
    assert!(
        pre(
            &fixture,
            "Agent",
            json!({"prompt": "Research-Topic: TEST-001\n设计服务契约", "description": "设计", "subagent_type": "Plan"})
        )
        .is_none()
    );
    assert!(
        pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, "docs/topics/TEST-001/02-design.md"), "content": "design"})
        )
        .is_none()
    );
}

#[test]
fn bash_writes_and_hook_only_entry_cannot_bypass_file_controls() {
    let fixture = Fixture::new();
    fixture.init();
    let state = absolute(&fixture, &state_path(TOPIC));
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": format!("printf bad > {state}")})
        ))
        .contains("只能由")
    );
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": format!("obsidian create path=docs/topics/{TOPIC}/01-research.md content=x")})
        ))
        .contains("不能写入调研正文")
    );
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": format!("python3 -c 'write()' docs/topics/{TOPIC}/01-research.md")})
        ))
        .contains("无法可靠分类")
    );
    assert!(
        pre(
            &fixture,
            "Bash",
            json!({"command": format!("cat docs/topics/{TOPIC}/00-research-plan.md")})
        )
        .is_none()
    );

    fixture.confirm_plan("plan-1");
    let submit = pre(
        &fixture,
        "Bash",
        json!({"command": "target/debug/research-workflow submit-review --topic TEST-001 --event-id review-hook --expected-revision 2"}),
    );
    assert!(
        submit.is_none(),
        "PreToolUse only admits the request: {submit:?}"
    );
    let actual = fixture.submit_review("review-hook");
    assert_eq!(actual.result, "rejected", "migration still runs all rules");
}

#[test]
fn ordinary_commands_and_outside_files_are_not_mistaken_for_control_operations() {
    let fixture = Fixture::new();
    for command in [
        "cargo test -p research-workflow --locked",
        "ls -l target/debug/research-workflow",
        "git status --short",
        "obsidian create path=.claude/skills/example/SKILL.md content='external/ 只是正文'",
    ] {
        let result = pre(&fixture, "Bash", json!({"command": command}));
        assert!(result.is_none(), "{command}: {result:?}");
    }
    assert!(
        pre(
            &fixture,
            "Read",
            json!({"file_path": "/tmp/research-workflow-outside.md"})
        )
        .is_none()
    );
    assert!(
        pre(
            &fixture,
            "Write",
            json!({"file_path": "/tmp/research-workflow-outside.md", "content": "unrelated"})
        )
        .is_none()
    );
    assert!(
        call(
            &fixture,
            "PostToolUse",
            "Write",
            json!({"file_path": "/tmp/research-workflow-outside.md", "content": "unrelated"}),
            Some(json!({"success": true})),
        )
        .is_none()
    );
    assert!(
        denied(pre(
            &fixture,
            "Bash",
            json!({"command": "bash -c 'research-workflow host-hook'"})
        ))
        .contains("包装调用")
    );
}

#[test]
fn git_index_operations_are_distinct_from_worktree_writes() {
    let fixture = Fixture::new();
    fixture.init();
    let research = format!("docs/topics/{TOPIC}/01-research.md");
    for command in [
        format!("git add -- {research}"),
        format!("git restore --staged -- {research}"),
        format!("git reset --mixed -- {research}"),
        format!("git rm --cached -- {research}"),
        format!("git add -- {}", state_path(TOPIC)),
    ] {
        let result = pre(&fixture, "Bash", json!({"command": command}));
        assert!(result.is_none(), "{command}: {result:?}");
    }
    for command in [
        format!("git restore -- {research}"),
        format!("git restore --staged --worktree -- {research}"),
        format!("git reset --hard -- {research}"),
        format!("git rm -- {research}"),
    ] {
        let reason = denied(pre(&fixture, "Bash", json!({"command": command})));
        assert!(reason.contains("不能写入调研正文"), "{command}: {reason}");
    }
    let compound = format!("git add -- {research} && git restore -- {research}");
    let reason = denied(pre(&fixture, "Bash", json!({"command": compound})));
    assert!(reason.contains("无法可靠分类"), "{reason}");
    assert!(
        call(
            &fixture,
            "PostToolUse",
            "Bash",
            json!({"command": format!("git add -- {research}")}),
            Some(json!({"success": true})),
        )
        .is_none()
    );
}

#[test]
fn shared_guides_and_pending_source_preparation_have_distinct_controls() {
    let fixture = Fixture::new();
    fixture.init();
    for path in [
        "docs/topics/README.md",
        "docs/topics/_template/00-research-plan.md",
        "docs/topics/_template/01-research.md",
        "docs/research/README.md",
        "docs/research/_template/case-study.md",
        "docs/research/sources.md",
    ] {
        let result = pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, path), "content": "updated"}),
        );
        assert!(result.is_none(), "{path}: {result:?}");
    }
    assert!(
        denied(pre(
            &fixture,
            "Write",
            json!({"file_path": absolute(&fixture, common::CASE_PATH), "content": "unrelated"})
        ))
        .contains("无法唯一关联")
    );
    assert!(
        call(
            &fixture,
            "PostToolUse",
            "Write",
            json!({"file_path": absolute(&fixture, "docs/research/_template/case-study.md")}),
            Some(json!({"success": true})),
        )
        .is_none()
    );
}

#[test]
fn post_hook_returns_local_diagnostics_without_writing_state() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.write(
        "docs/WORKFLOW.md",
        "# 工作流\n\n规范版本：1\n\n[当前状态](../CURRENT_STATUS.md)\n",
    );
    fixture.write("CURRENT_STATUS.md", "# 当前状态\n");
    let before = fs::read(fixture.root().join(state_path(TOPIC))).unwrap();
    let output = call(
        &fixture,
        "PostToolUse",
        "Write",
        json!({"file_path": absolute(&fixture, &plan_path(TOPIC)), "content": "bad"}),
        Some(json!({"success": true})),
    )
    .expect("post summary");
    let context = output["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(context.contains("局部即时检查通过"), "{context}");
    assert!(context.contains("未写状态"));
    assert_eq!(
        fs::read(fixture.root().join(state_path(TOPIC))).unwrap(),
        before
    );

    fixture.write(&plan_path(TOPIC), "# 测试计划  \n");
    let output = call(
        &fixture,
        "PostToolUse",
        "Edit",
        json!({"file_path": absolute(&fixture, &plan_path(TOPIC)), "old_string": "a", "new_string": "b"}),
        Some(json!({"success": true})),
    )
    .expect("diagnostics");
    let context = output["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(context.contains("DOC-001"), "{context}");
    assert!(context.contains("行尾"), "{context}");
    assert_eq!(
        fs::read(fixture.root().join(state_path(TOPIC))).unwrap(),
        before
    );

    let failed_write = call(
        &fixture,
        "PostToolUse",
        "Write",
        json!({"file_path": absolute(&fixture, &plan_path(TOPIC)), "content": "bad"}),
        Some(json!({"success": false})),
    );
    assert!(failed_write.is_none());
}

#[test]
fn invalid_hook_input_fails_closed_in_both_directions() {
    let fixture = Fixture::new();
    let pre = host::handle(fixture.root(), "not json").unwrap();
    assert_eq!(pre["hookSpecificOutput"]["permissionDecision"], "deny");
    let post = host::handle(
        fixture.root(),
        r#"{"hook_event_name":"PostToolUse","tool_name":"Write"}"#,
    )
    .unwrap();
    assert!(
        post["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains("POST_CHECK_FAILED")
    );
    assert!(
        post["hookSpecificOutput"]
            .get("permissionDecision")
            .is_none()
    );
}
