use std::fs;
use std::path::Path;

use research_workflow::model::{Decision, Phase, Severity, WORKFLOW_VERSION};
use research_workflow::store::read_state;
use research_workflow::workflow::{self, Request};
use tempfile::TempDir;

const TOPIC: &str = "TEST-001";

fn setup() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("docs/topics")).unwrap();
    dir
}

fn event(n: u64) -> (String, u64) {
    (format!("event-{n}"), n)
}

fn write_artifact(root: &Path, name: &str, content: &str) {
    let path = root.join("docs/topics").join(TOPIC).join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn freeze_current(root: &Path) {
    let state = read_state(root, TOPIC).unwrap();
    let file = state.phase.artifact_file().unwrap();
    let (event_id, revision) = event(state.revision);
    let output = workflow::execute(
        root,
        &Request::Freeze {
            topic: TOPIC.to_owned(),
            event_id,
            expected_revision: revision,
            path: format!("docs/topics/{TOPIC}/{file}"),
        },
    );
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);
}

fn confirm(root: &Path, decision: Decision, summary: &str) {
    let state = read_state(root, TOPIC).unwrap();
    let (event_id, revision) = event(state.revision);
    let output = workflow::execute(
        root,
        &Request::Confirm {
            topic: TOPIC.to_owned(),
            event_id,
            expected_revision: revision,
            decision,
            summary: summary.to_owned(),
        },
    );
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);
}

fn advance(root: &Path) {
    let state = read_state(root, TOPIC).unwrap();
    let to = state.phase.next().unwrap();
    let (event_id, revision) = event(state.revision);
    let output = workflow::execute(
        root,
        &Request::Advance {
            topic: TOPIC.to_owned(),
            event_id,
            expected_revision: revision,
            to,
        },
    );
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);
}

fn init(root: &Path) {
    let output = workflow::execute(
        root,
        &Request::Init {
            topic: TOPIC.to_owned(),
        },
    );
    assert_eq!(output.result, "accepted");
}

fn valid_questions() -> &'static str {
    "# 问题校准\n\n### P01\n\n- 问题：需要哪些能力\n- 服务的决策：选择范围\n- 改变决策的答案：有证据\n- 失效条件：无调用方\n- 证据依据：docs/research/x.md\n"
}

fn valid_design() -> &'static str {
    "# 方案设计\n\n## 目标与非目标\n\n目标：返回请求结果。\n\n## 使用方代码\n\n```rust\nlet x = submit();\n```\n\n## 设计要求与设计问题\n\n- DQ1 如何返回结果\n\n## 决策记录\n\n### DQ1 如何返回结果\n\n- 候选：\n  a. 返回空\n  b. 返回结果\n- 来源对照：来源无对应\n- 候选比较（使用方代码）：\n  - a：调用方拿不到结果\n  - b：直接拿到结果\n- 选择：b\n- 拒绝理由：a 不满足 F01\n- 后果与风险：无\n- 推翻条件：需求改为不返回结果\n\n## 领域模型与对外契约\n\n| 对象 | 存在理由 | 必要性 | 身份与生命周期 | 与其他对象的关系 | 名称依据 |\n| --- | --- | --- | --- | --- | --- |\n| 结果 | 承载返回值 | 去掉则无法判定 | 值类型 | 由调用产生 | 内容名称 |\n\n## 契约走查\n\n### 对外操作\n\n- 提交请求：调用方提交。\n\n### 返回值、错误与枚举变体\n\n- 结果：提交返回。\n\n### 公开类型\n\n- 结果：调用方读取。\n\n### 调用方义务\n\n- 无。\n\n## 总体图与设计总图\n\n![系统总体图](system.svg)\n\n![设计总图](overview.svg)\n\n## 契约验证\n\n场景用例、探针用例、变异检查、契约评审：通过。目录 contract-verification/TEST-001/。\n\n## 需求覆盖与追踪\n\n| 需求 | 契约 |\n| --- | --- |\n| F01 | 结果 |\n| C01 | 结果 |\n\n## 约束遵守\n\n遵守架构红线。\n\n## 外部依赖\n\n无。\n\n## 未解决限制\n\n无。\n\n## 后续待办\n\n无。\n"
}

fn write_design_support(root: &Path) {
    let topic = root.join("docs/topics").join(TOPIC);
    fs::write(topic.join("system.svg"), "<svg/>").unwrap();
    fs::write(topic.join("overview.svg"), "<svg/>").unwrap();
    let verification = root.join("contract-verification").join(TOPIC);
    fs::create_dir_all(&verification).unwrap();
    fs::write(verification.join("cases.rs"), "// F01-S1\n").unwrap();
}

fn valid_requirements() -> &'static str {
    "# 需求基线\n\n### F01 返回请求结果\n\n- 适用对象：调用方\n- 触发条件：提交请求\n- 可观察结果：调用方从返回值看到结果\n- 前提：无\n- 判定场景：\n  - F01-S1：给定服务可用；调用方提交请求；返回值是结果。\n- 边界：不含存储\n- 依据：P01\n- 限定：无补充限定\n\n### C01\n\n- 设计约束：只依赖核心类型\n- 关联问题：P01\n- 主要依据：项目约束\n- 限定：无补充限定\n"
}

fn reach(root: &Path, target: Phase) {
    init(root);
    write_artifact(root, "direction.md", "# 方向\n");
    freeze_current(root);
    confirm(root, Decision::Direction, "按此方向取证");
    advance(root); // 取证中
    write_artifact(root, "evidence.md", "# 取证索引\n");
    freeze_current(root);
    advance(root); // 问题校准
    if target == Phase::Questions {
        return;
    }
    write_artifact(root, "questions.md", valid_questions());
    freeze_current(root);
    advance(root); // 综合中
    if target == Phase::Synthesis {
        return;
    }
    write_artifact(root, "synthesis.md", "# 综合\n");
    freeze_current(root);
    advance(root); // 证伪审查
    if target == Phase::Review {
        return;
    }
    write_artifact(root, "review.md", "# 证伪审查\n");
    freeze_current(root);
    let state = read_state(root, TOPIC).unwrap();
    let (event_id, revision) = event(state.revision);
    let output = workflow::execute(
        root,
        &Request::RecordReview {
            topic: TOPIC.to_owned(),
            event_id,
            expected_revision: revision,
            blocking: 1,
            resolved: 1,
        },
    );
    assert_eq!(output.result, "accepted");
    advance(root); // 需求基线
    if target == Phase::Requirements {
        return;
    }
    write_artifact(root, "requirements.md", valid_requirements());
    freeze_current(root);
    confirm(root, Decision::Requirements, "接受需求基线");
    advance(root); // 方案设计中
    if target == Phase::Designing {
        return;
    }
    write_design_support(root);
    write_artifact(root, "design.md", valid_design());
    freeze_current(root);
    confirm(root, Decision::Design, "接受设计与风险");
    advance(root); // 验证中
    if target == Phase::Validating {
        return;
    }
    write_artifact(root, "validation.md", "# 验证\n");
    freeze_current(root);
    advance(root); // 实现中
    if target == Phase::Implementing {
        return;
    }
    advance(root); // 交付验收
    if target == Phase::Acceptance {
        return;
    }
    write_artifact(root, "delivery.md", "# 交付记录\n");
    freeze_current(root);
    confirm(root, Decision::Delivery, "验收通过");
    advance(root); // 已稳定
}

#[test]
fn init_creates_direction_state_and_projection() {
    let dir = setup();
    init(dir.path());
    let state = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(state.phase, Phase::Direction);
    assert_eq!(state.revision, 1);
    assert_eq!(state.workflow_version, WORKFLOW_VERSION);
    let projection =
        fs::read_to_string(dir.path().join("docs/topics/TEST-001/state/STATUS.md")).unwrap();
    assert!(projection.contains("当前阶段：方向中"));
}

#[test]
fn full_path_reaches_stable() {
    let dir = setup();
    reach(dir.path(), Phase::Stable);
    let state = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(state.phase, Phase::Stable);
    assert!(state.active_confirmation(Decision::Delivery).is_some());
}

#[test]
fn advance_requires_frozen_artifact() {
    let dir = setup();
    init(dir.path());
    let output = workflow::execute(
        dir.path(),
        &Request::Advance {
            topic: TOPIC.to_owned(),
            event_id: "e1".to_owned(),
            expected_revision: 1,
            to: Phase::Evidence,
        },
    );
    assert_eq!(output.result, "rejected");
    assert_eq!(output.diagnostics[0].code, "ARTIFACT_NOT_FROZEN");
}

#[test]
fn advance_requires_user_confirmation_at_gate() {
    let dir = setup();
    init(dir.path());
    write_artifact(dir.path(), "direction.md", "# 方向\n");
    freeze_current(dir.path());
    let output = workflow::execute(
        dir.path(),
        &Request::Advance {
            topic: TOPIC.to_owned(),
            event_id: "e2".to_owned(),
            expected_revision: 2,
            to: Phase::Evidence,
        },
    );
    assert_eq!(output.diagnostics[0].code, "CONFIRMATION_REQUIRED");
}

#[test]
fn modifying_frozen_artifact_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Evidence);
    let path = dir.path().join("docs/topics/TEST-001/direction.md");
    fs::write(&path, "# 方向\n改动\n").unwrap();
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "FROZEN_ARTIFACT_MODIFIED")
    );
}

#[test]
fn refreezing_same_content_keeps_revision() {
    let dir = setup();
    init(dir.path());
    write_artifact(dir.path(), "direction.md", "# 方向\n");
    freeze_current(dir.path());
    let first = read_state(dir.path(), TOPIC).unwrap();
    let artifact = first.artifacts.last().unwrap().clone();
    assert_eq!(artifact.revision, 1);
    freeze_current(dir.path());
    let second = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(second.artifacts.last().unwrap().revision, 1);
}

#[test]
fn return_marks_downstream_stale_and_reopens_confirmations() {
    let dir = setup();
    reach(dir.path(), Phase::Synthesis);
    let state = read_state(dir.path(), TOPIC).unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Return {
            topic: TOPIC.to_owned(),
            event_id: "ret1".to_owned(),
            expected_revision: state.revision,
            to: Phase::Direction,
            reason: "缺少关键证据".to_owned(),
            impact: vec!["P01".to_owned()],
        },
    );
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);
    let after = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(after.phase, Phase::Direction);
    assert!(after.artifacts.iter().filter(|item| item.stale).count() >= 1);
    assert!(after.active_confirmation(Decision::Direction).is_none());
    let check = workflow::check(dir.path(), TOPIC);
    assert!(
        check
            .diagnostics
            .iter()
            .any(|item| item.code == "ARTIFACT_STALE")
    );
}

#[test]
fn return_to_current_phase_unfreezes_its_artifact() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(dir.path(), "requirements.md", valid_requirements());

    // 本阶段没有冻结产物时无需回溯。
    let state = read_state(dir.path(), TOPIC).unwrap();
    let request = |event_id: &str, expected_revision: u64| Request::Return {
        topic: TOPIC.to_owned(),
        event_id: event_id.to_owned(),
        expected_revision,
        to: Phase::Requirements,
        reason: "用户在确认关卡要求调整".to_owned(),
        impact: vec!["F01".to_owned()],
    };
    let rejected = workflow::execute(dir.path(), &request("ret-same-0", state.revision));
    assert_eq!(rejected.result, "rejected");
    assert_eq!(rejected.diagnostics[0].code, "RETURN_TARGET_INVALID");

    freeze_current(dir.path());
    let frozen = read_state(dir.path(), TOPIC).unwrap();
    let accepted = workflow::execute(dir.path(), &request("ret-same-1", frozen.revision));
    assert_eq!(accepted.result, "accepted", "{:?}", accepted.diagnostics);

    let after = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(after.phase, Phase::Requirements);
    let stale: Vec<_> = after.artifacts.iter().filter(|item| item.stale).collect();
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].stage, Phase::Requirements);
    // 上游确认不受影响。
    assert!(after.active_confirmation(Decision::Direction).is_some());

    // 修订后重新冻结生成新修订版本。
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements().replace("返回请求结果", "返回可见结果"),
    );
    freeze_current(dir.path());
    let refrozen = read_state(dir.path(), TOPIC).unwrap();
    let artifact = refrozen
        .artifacts
        .iter()
        .find(|item| item.stage == Phase::Requirements)
        .unwrap();
    assert!(!artifact.stale);
    assert_eq!(artifact.revision, 2);
}

#[test]
fn return_is_accepted_while_content_check_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(dir.path(), "requirements.md", valid_requirements());
    freeze_current(dir.path());
    // 冻结后产物被改成不合格内容：check 阻断，但回溯必须仍然可用。
    write_artifact(
        dir.path(),
        "requirements.md",
        "# 需求基线\n\n### F01\n\n- 适用对象：调用方\n",
    );
    assert_eq!(workflow::check(dir.path(), TOPIC).result, "rejected");
    let state = read_state(dir.path(), TOPIC).unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Return {
            topic: TOPIC.to_owned(),
            event_id: "ret-blocked".to_owned(),
            expected_revision: state.revision,
            to: Phase::Requirements,
            reason: "需求基线不合格，解冻修正".to_owned(),
            impact: vec!["F01".to_owned()],
        },
    );
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);
    // 不合格内容仍不能重新冻结。
    let state = read_state(dir.path(), TOPIC).unwrap();
    let refreeze = workflow::execute(
        dir.path(),
        &Request::Freeze {
            topic: TOPIC.to_owned(),
            event_id: "refreeze-blocked".to_owned(),
            expected_revision: state.revision,
            path: format!("docs/topics/{TOPIC}/requirements.md"),
        },
    );
    assert_eq!(refreeze.result, "rejected");
}

#[test]
fn requirement_without_name_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements().replace("### F01 返回请求结果", "### F01"),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "REQUIREMENT_NAME_MISSING")
    );
}

#[test]
fn requirements_missing_field_blocks_check() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        "# 需求基线\n\n### F01\n\n- 适用对象：调用方\n",
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "REQUIREMENT_FIELD_MISSING")
    );
}

#[test]
fn requirement_without_scenario_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements().replace("F01-S1：", "场景："),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    let codes: Vec<&str> = output
        .diagnostics
        .iter()
        .map(|item| item.code.as_str())
        .collect();
    assert_eq!(codes, ["REQUIREMENT_SCENARIO_MISSING"]);
}

#[test]
fn requirement_field_may_be_a_nested_list() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements().replace(
            "- 可观察结果：调用方从返回值看到结果\n",
            "- 可观察结果：\n  - 调用方从返回值看到结果\n  - 失败时返回值说明原因\n",
        ),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "ok", "{:?}", output.diagnostics);
}

#[test]
fn requirement_describing_internal_behaviour_field_is_not_enough() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements().replace("- 前提：无\n", "- 处理行为：返回结果\n"),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(output.diagnostics.iter().any(|item| {
        item.code == "REQUIREMENT_FIELD_MISSING" && item.message.contains("前提")
    }));
}

#[test]
fn migrate_moves_old_state_to_current_workflow_version() {
    let dir = setup();
    init(dir.path());
    let path = dir
        .path()
        .join("docs/topics")
        .join(TOPIC)
        .join("state/state.json");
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

    let status = workflow::status(dir.path(), TOPIC);
    assert_eq!(status.result, "rejected");
    assert!(status.diagnostics[0].message.contains("migrate"));

    let request = Request::Migrate {
        topic: TOPIC.to_owned(),
        event_id: "migrate-1".to_owned(),
        expected_revision: 1,
    };
    let output = workflow::execute(dir.path(), &request);
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);
    let state = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(state.workflow_version, WORKFLOW_VERSION);
    assert_eq!(state.revision, 2);
    let last = state.records.last().unwrap();
    assert_eq!(last.event_type, "migrate");
    assert_eq!(state.phase, Phase::Direction);

    let repeated = workflow::execute(dir.path(), &request);
    assert_eq!(repeated.result, "accepted");
    assert_eq!(read_state(dir.path(), TOPIC).unwrap().revision, 2);

    let again = workflow::execute(
        dir.path(),
        &Request::Migrate {
            topic: TOPIC.to_owned(),
            event_id: "migrate-2".to_owned(),
            expected_revision: 2,
        },
    );
    assert_eq!(again.result, "rejected");
    assert_eq!(again.diagnostics[0].code, "WORKFLOW_VERSION_NOT_OLDER");
}

#[test]
fn requirement_referencing_constraint_or_design_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements().replace("依据：P01", "依据：C01"),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "REQUIREMENT_MIXES_DESIGN")
    );
}

#[test]
fn question_missing_field_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Questions);
    write_artifact(dir.path(), "questions.md", "### P01\n\n- 问题：x\n");
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "QUESTION_FIELD_MISSING")
    );
}

#[test]
fn review_blocking_items_must_be_resolved() {
    let dir = setup();
    reach(dir.path(), Phase::Review);
    write_artifact(dir.path(), "review.md", "# 证伪审查\n");
    freeze_current(dir.path());
    let state = read_state(dir.path(), TOPIC).unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::RecordReview {
            topic: TOPIC.to_owned(),
            event_id: "rev".to_owned(),
            expected_revision: state.revision,
            blocking: 2,
            resolved: 1,
        },
    );
    assert_eq!(output.result, "accepted");
    let state = read_state(dir.path(), TOPIC).unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Advance {
            topic: TOPIC.to_owned(),
            event_id: "adv".to_owned(),
            expected_revision: state.revision,
            to: Phase::Requirements,
        },
    );
    assert_eq!(output.result, "rejected");
    assert_eq!(output.diagnostics[0].code, "REVIEW_BLOCKING_UNRESOLVED");
}

#[test]
fn unresolved_review_blocks_confirmation_in_later_phases() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(dir.path(), "requirements.md", valid_requirements());
    freeze_current(dir.path());
    let record = |blocking, resolved, event_id: &str| {
        let state = read_state(dir.path(), TOPIC).unwrap();
        workflow::execute(
            dir.path(),
            &Request::RecordReview {
                topic: TOPIC.to_owned(),
                event_id: event_id.to_owned(),
                expected_revision: state.revision,
                blocking,
                resolved,
            },
        )
    };
    let confirm_requirements = |event_id: &str| {
        let state = read_state(dir.path(), TOPIC).unwrap();
        workflow::execute(
            dir.path(),
            &Request::Confirm {
                topic: TOPIC.to_owned(),
                event_id: event_id.to_owned(),
                expected_revision: state.revision,
                decision: Decision::Requirements,
                summary: "接受需求基线".to_owned(),
            },
        )
    };

    assert_eq!(record(1, 0, "rev-open").result, "accepted");
    let rejected = confirm_requirements("confirm-early");
    assert_eq!(rejected.result, "rejected");
    assert_eq!(rejected.diagnostics[0].code, "REVIEW_BLOCKING_UNRESOLVED");

    assert_eq!(record(1, 1, "rev-closed").result, "accepted");
    let accepted = confirm_requirements("confirm-after-review");
    assert_eq!(accepted.result, "accepted", "{:?}", accepted.diagnostics);
}

#[test]
fn pause_and_resume_restore_phase() {
    let dir = setup();
    reach(dir.path(), Phase::Questions);
    let state = read_state(dir.path(), TOPIC).unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Pause {
            topic: TOPIC.to_owned(),
            event_id: "p".to_owned(),
            expected_revision: state.revision,
            reason: "等待资料".to_owned(),
        },
    );
    assert_eq!(output.result, "accepted");
    let state = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(state.phase, Phase::Paused);
    let output = workflow::execute(
        dir.path(),
        &Request::Resume {
            topic: TOPIC.to_owned(),
            event_id: "r".to_owned(),
            expected_revision: state.revision,
        },
    );
    assert_eq!(output.result, "accepted");
    assert_eq!(
        read_state(dir.path(), TOPIC).unwrap().phase,
        Phase::Questions
    );
}

#[test]
fn duplicate_event_is_idempotent_and_wrong_revision_rejected() {
    let dir = setup();
    init(dir.path());
    let request = Request::Checkpoint {
        topic: TOPIC.to_owned(),
        event_id: "cp1".to_owned(),
        expected_revision: 1,
        summary: "小结".to_owned(),
        next_step: "下一步".to_owned(),
        pending: vec!["P01".to_owned()],
    };
    let first = workflow::execute(dir.path(), &request);
    assert_eq!(first.result, "accepted");
    let revision = read_state(dir.path(), TOPIC).unwrap().revision;
    let duplicate = workflow::execute(dir.path(), &request);
    assert_eq!(duplicate.result, "accepted");
    assert_eq!(read_state(dir.path(), TOPIC).unwrap().revision, revision);
    let stale = workflow::execute(
        dir.path(),
        &Request::Checkpoint {
            topic: TOPIC.to_owned(),
            event_id: "cp2".to_owned(),
            expected_revision: 1,
            summary: "小结".to_owned(),
            next_step: "下一步".to_owned(),
            pending: Vec::new(),
        },
    );
    assert_eq!(stale.diagnostics[0].code, "REVISION_MISMATCH");
}

#[test]
fn verify_detects_stale_projection_and_project_repairs_it() {
    let dir = setup();
    init(dir.path());
    let projection = dir.path().join("docs/topics/TEST-001/state/STATUS.md");
    fs::write(&projection, "过期的投影\n").unwrap();
    let output = workflow::verify(dir.path(), TOPIC);
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "PROJECTION_STALE")
    );
    let output = workflow::project(dir.path(), TOPIC);
    assert_eq!(output.result, "accepted");
    let output = workflow::verify(dir.path(), TOPIC);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|item| item.code != "PROJECTION_STALE")
    );
}

fn design_check_errors(root: &Path) -> Vec<String> {
    let state = read_state(root, TOPIC).unwrap();
    research_workflow::check::check_state(root, &state)
        .into_iter()
        .filter(|diagnostic| diagnostic.code.starts_with("DESIGN_"))
        .map(|diagnostic| diagnostic.code)
        .collect()
}

fn design_with(replace_from: &str, replace_to: &str) -> String {
    let text = valid_design();
    assert!(text.contains(replace_from), "anchor: {replace_from}");
    text.replace(replace_from, replace_to)
}

#[test]
fn design_missing_section_and_question_are_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    write_artifact(
        dir.path(),
        "design.md",
        &design_with("## 后续待办", "## 其他"),
    );
    assert!(design_check_errors(dir.path()).contains(&"DESIGN_SECTION_MISSING".to_owned()));

    write_artifact(dir.path(), "design.md", "# 方案设计\n");
    let errors = design_check_errors(dir.path());
    assert!(errors.contains(&"DESIGN_QUESTION_MISSING".to_owned()));
    assert!(errors.contains(&"DESIGN_SECTION_MISSING".to_owned()));
}

#[test]
fn design_question_fields_and_candidate_count_are_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    write_artifact(
        dir.path(),
        "design.md",
        &design_with("- 来源对照：来源无对应\n", ""),
    );
    let errors = design_check_errors(dir.path());
    assert!(errors.contains(&"DESIGN_QUESTION_FIELD_MISSING".to_owned()));

    write_artifact(dir.path(), "design.md", &design_with("  a. 返回空\n", ""));
    assert!(design_check_errors(dir.path()).contains(&"DESIGN_CANDIDATES_TOO_FEW".to_owned()));

    write_artifact(
        dir.path(),
        "design.md",
        &design_with("- 候选：\n", "- 唯一候选理由：约束只允许这一种\n- 候选：\n"),
    );
    assert!(!design_check_errors(dir.path()).contains(&"DESIGN_CANDIDATES_TOO_FEW".to_owned()));
}

#[test]
fn design_object_fields_coverage_and_walkthrough_are_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    let no_object_table = valid_design().replace(
        "| 对象 | 存在理由 | 必要性 | 身份与生命周期 | 与其他对象的关系 | 名称依据 |",
        "| 对象 | 说明 |",
    );
    write_artifact(dir.path(), "design.md", &no_object_table);
    assert!(design_check_errors(dir.path()).contains(&"DESIGN_OBJECT_FIELD_MISSING".to_owned()));

    write_artifact(
        dir.path(),
        "design.md",
        &design_with("| C01 | 结果 |\n", ""),
    );
    assert!(design_check_errors(dir.path()).contains(&"DESIGN_REQUIREMENT_UNCOVERED".to_owned()));

    write_artifact(
        dir.path(),
        "design.md",
        &design_with("### 调用方义务\n", "### 其他\n"),
    );
    assert!(design_check_errors(dir.path()).contains(&"DESIGN_WALKTHROUGH_INCOMPLETE".to_owned()));
}

#[test]
fn design_diagrams_verification_and_scenarios_are_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    fs::remove_file(
        dir.path()
            .join("docs/topics")
            .join(TOPIC)
            .join("overview.svg"),
    )
    .unwrap();
    write_artifact(dir.path(), "design.md", valid_design());
    let errors = design_check_errors(dir.path());
    assert!(errors.contains(&"DESIGN_DIAGRAM_MISSING".to_owned()));

    fs::write(
        dir.path()
            .join("docs/topics")
            .join(TOPIC)
            .join("overview.svg"),
        "<svg/>",
    )
    .unwrap();
    write_artifact(
        dir.path(),
        "design.md",
        &design_with("场景用例、探针用例、变异检查、契约评审：通过。", "通过。"),
    );
    assert!(
        design_check_errors(dir.path())
            .contains(&"DESIGN_VERIFICATION_RECORD_INCOMPLETE".to_owned())
    );

    write_artifact(dir.path(), "design.md", valid_design());
    fs::remove_dir_all(dir.path().join("contract-verification").join(TOPIC)).unwrap();
    assert!(
        design_check_errors(dir.path()).contains(&"DESIGN_VERIFICATION_DIR_MISSING".to_owned())
    );

    fs::create_dir_all(dir.path().join("contract-verification").join(TOPIC)).unwrap();
    fs::write(
        dir.path()
            .join("contract-verification")
            .join(TOPIC)
            .join("cases.rs"),
        "// none\n",
    )
    .unwrap();
    assert!(design_check_errors(dir.path()).contains(&"DESIGN_SCENARIO_WITHOUT_CASE".to_owned()));
}

#[test]
fn missing_diagram_is_advisory_in_check_and_blocking_at_freeze() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    fs::remove_file(
        dir.path()
            .join("docs/topics")
            .join(TOPIC)
            .join("overview.svg"),
    )
    .unwrap();
    write_artifact(dir.path(), "design.md", valid_design());
    let state = read_state(dir.path(), TOPIC).unwrap();
    let diagram_diagnostic = research_workflow::check::check_state(dir.path(), &state)
        .into_iter()
        .find(|diagnostic| diagnostic.code == "DESIGN_DIAGRAM_MISSING")
        .expect("缺图诊断");
    assert_eq!(diagram_diagnostic.severity, Severity::Advisory);

    let (event_id, revision) = event(state.revision);
    let output = workflow::execute(
        dir.path(),
        &Request::Freeze {
            topic: TOPIC.to_owned(),
            event_id,
            expected_revision: revision,
            path: format!("docs/topics/{TOPIC}/design.md"),
        },
    );
    assert_eq!(output.result, "rejected");
    assert!(output.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "DESIGN_DIAGRAM_MISSING" && diagnostic.severity == Severity::Blocking
    }));
}

fn evidence_index_fixture() -> &'static str {
    "# 取证索引\n\n| 编号 | 事实 | 类型 | 来源与证据定位 |\n| --- | --- | --- | --- |\n| E1 | Claude Code 的事实 | 来源事实 | [claude-code 笔记](x.md)“1” |\n| E2 | Codex 的事实 | 来源事实 | [codex 笔记](x.md)“1” |\n"
}

#[test]
fn design_evidence_references_are_checked_against_index() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    write_artifact(dir.path(), "evidence.md", evidence_index_fixture());
    let design = valid_design().replace(
        "- 来源对照：来源无对应",
        "- 来源对照：Claude Code 的取消分阶段（E2、E9）；Codex 的命令入队（E2）",
    );
    write_artifact(dir.path(), "design.md", &design);
    let diagnostics =
        research_workflow::check::check_state(dir.path(), &read_state(dir.path(), TOPIC).unwrap());
    assert!(diagnostics.iter().any(|item| {
        item.code == "DESIGN_EVIDENCE_SOURCE_MISMATCH" && item.message.contains("E2")
    }));
    assert!(
        diagnostics
            .iter()
            .any(|item| { item.code == "DESIGN_EVIDENCE_UNKNOWN" && item.message.contains("E9") })
    );
}

#[test]
fn stale_design_does_not_block_advancing_into_designing() {
    let dir = setup();
    reach(dir.path(), Phase::Validating);
    let state = read_state(dir.path(), TOPIC).unwrap();
    let output = workflow::execute(
        dir.path(),
        &Request::Return {
            topic: TOPIC.to_owned(),
            event_id: "ret-req".to_owned(),
            expected_revision: state.revision,
            to: Phase::Requirements,
            reason: "需求基线修订".to_owned(),
            impact: vec!["F01".to_owned()],
        },
    );
    assert_eq!(output.result, "accepted", "{:?}", output.diagnostics);

    let revised = valid_requirements().replace(
        "  - F01-S1：给定服务可用；调用方提交请求；返回值是结果。\n",
        "  - F01-S1：给定服务可用；调用方提交请求；返回值是结果。\n  - F01-S2：给定服务不可用；调用方提交请求；看到错误。\n",
    );
    write_artifact(dir.path(), "requirements.md", &revised);
    freeze_current(dir.path());
    confirm(dir.path(), Decision::Requirements, "接受修订后的需求基线");

    let state = read_state(dir.path(), TOPIC).unwrap();
    let design = state
        .artifacts
        .iter()
        .find(|item| item.stage == Phase::Designing)
        .unwrap();
    assert!(design.stale);

    advance(dir.path());
    let after = read_state(dir.path(), TOPIC).unwrap();
    assert_eq!(after.phase, Phase::Designing);
}

#[test]
fn valid_design_passes_design_checks() {
    let dir = setup();
    reach(dir.path(), Phase::Designing);
    write_design_support(dir.path());
    write_artifact(dir.path(), "design.md", valid_design());
    assert!(design_check_errors(dir.path()).is_empty());
}

fn valid_requirements_with_relations() -> &'static str {
    "# 需求基线\n\n## 适用对象与 SDK 的关系\n\n| 角色 | 在边界上能做的操作 | 能看到的状态 | 适用的需求 |\n| --- | --- | --- | --- |\n| 调用方 | 提交请求 | 结果 | F01 |\n| 观察者 | 读取事件 | 事件 | F01 |\n\n## 需求清单\n\n### F01 返回请求结果\n\n- 适用对象：调用方、观察者\n- 触发条件：提交请求\n- 可观察结果：调用方从返回值看到结果\n- 前提：无\n- 判定场景：\n  - F01-S1：给定服务可用；调用方提交请求；返回值是结果。\n- 边界：不含存储\n- 依据：P01\n- 限定：无补充限定\n\n### C01\n\n- 设计约束：只依赖核心类型\n- 关联问题：P01\n- 主要依据：项目约束\n- 限定：无补充限定\n\n## 问题—需求追踪\n\n| 问题 | 覆盖的需求 | 覆盖的设计约束 |\n| --- | --- | --- |\n| P01 | F01 | C01 |\n"
}

#[test]
fn requirement_relations_consistent_pass() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        valid_requirements_with_relations(),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "ok", "{:?}", output.diagnostics);
}

#[test]
fn scenario_cross_reference_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements_with_relations()
            .replace("返回值是结果。", "返回值是结果；读取事件按 F02-S1 判定。"),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "REQUIREMENT_SCENARIO_CROSS_REF")
    );
}

#[test]
fn role_table_mismatch_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements_with_relations().replace(
            "| 观察者 | 读取事件 | 事件 | F01 |",
            "| 观察者 | 读取事件 | 事件 | — |",
        ),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "REQUIREMENT_ROLE_TABLE_MISMATCH")
    );
}

#[test]
fn trace_table_mismatch_is_blocking() {
    let dir = setup();
    reach(dir.path(), Phase::Requirements);
    write_artifact(
        dir.path(),
        "requirements.md",
        &valid_requirements_with_relations()
            .replace("- 依据：P01", "- 依据：P02")
            .replace("| P01 | F01 | C01 |", "| P01 | — | C01 |"),
    );
    let output = workflow::check(dir.path(), TOPIC);
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|item| item.code == "REQUIREMENT_TRACE_MISMATCH")
    );
}
