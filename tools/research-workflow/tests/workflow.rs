mod common;

use std::fs;

use common::{CASE_PATH, Fixture, TOPIC, codes, valid_research};
use research_workflow::model::Phase;
use research_workflow::snapshot::{plan_path, state_path, status_path};
use research_workflow::store::read_state;
use research_workflow::workflow::{self, Request};

#[test]
fn complete_chain_binds_current_research_and_enters_design() {
    let fixture = Fixture::new();
    let init = fixture.init();
    assert_eq!(init.revision, Some(1));
    assert!(fixture.root().join(status_path(TOPIC)).is_file());

    let pending_check = workflow::check(fixture.root(), TOPIC);
    assert_eq!(pending_check.result, "passed", "{pending_check:?}");
    assert!(!codes(&pending_check).contains(&"REQ-001"));

    let repeated = fixture.init();
    assert_eq!(repeated.result, "accepted");
    assert_eq!(repeated.revision, Some(1));
    assert_eq!(read_state(fixture.root(), TOPIC).unwrap().records.len(), 1);

    let wrong = workflow::execute(
        fixture.root(),
        &Request::ConfirmPlan {
            topic: TOPIC.to_owned(),
            event_id: "wrong-plan".to_owned(),
            expected_revision: 1,
            expected_plan_sha256: "0".repeat(64),
        },
    );
    assert_eq!(wrong.result, "rejected");
    assert!(codes(&wrong).contains(&"OBJECT_HASH_MISMATCH"));
    assert_eq!(wrong.revision, Some(1));

    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    let checked = workflow::check(fixture.root(), TOPIC);
    assert_eq!(checked.result, "passed", "{checked:?}");
    let review = fixture.submit_review("review-1");
    assert_eq!(review.result, "accepted", "{review:?}");

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &(valid_research().to_owned() + "\n补充一段不改变需求结构的说明。\n"),
    );
    let status = workflow::status(fixture.root(), TOPIC);
    let stale = workflow::execute(
        fixture.root(),
        &Request::ConfirmResearch {
            topic: TOPIC.to_owned(),
            event_id: "research-old".to_owned(),
            expected_revision: status.revision.unwrap(),
            expected_research_sha256: review
                .object_versions
                .get("research_sha256")
                .unwrap()
                .to_owned(),
        },
    );
    assert_eq!(stale.result, "rejected");
    assert!(codes(&stale).contains(&"OBJECT_HASH_MISMATCH"));
    assert_eq!(stale.phase, Some(Phase::ResearchReview));

    let accepted = workflow::execute(
        fixture.root(),
        &Request::ConfirmResearch {
            topic: TOPIC.to_owned(),
            event_id: "research-current".to_owned(),
            expected_revision: stale.revision.unwrap(),
            expected_research_sha256: fixture.current_research_hash(),
        },
    );
    assert_eq!(accepted.result, "accepted", "{accepted:?}");
    assert_eq!(accepted.phase, Some(Phase::Designing));
    assert_eq!(workflow::verify(fixture.root(), TOPIC).result, "passed");
}

#[test]
fn revised_plan_requires_a_new_confirmation_before_review() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    fixture.write(
        &plan_path(TOPIC),
        "# 测试计划\n\n补充计划边界。\n\n| 来源 | 类型 | 理由 | 范围 | 问题 | 状态 |\n| --- | --- | --- | --- | --- | --- |\n| source-one | 源码 | 测试固定版本 | loop | Q1 | 已选择 |\n",
    );
    let rejected = fixture.submit_review("review-stale-plan");
    assert_eq!(rejected.result, "rejected");
    assert!(codes(&rejected).contains(&"PLAN_CONFIRMATION_STALE"));

    fixture.confirm_plan("plan-2");
    let repeated = workflow::execute(
        fixture.root(),
        &Request::ConfirmPlan {
            topic: TOPIC.to_owned(),
            event_id: "plan-not-revised".to_owned(),
            expected_revision: workflow::status(fixture.root(), TOPIC).revision.unwrap(),
            expected_plan_sha256: workflow::status(fixture.root(), TOPIC)
                .object_versions
                .get("plan_sha256")
                .unwrap()
                .to_owned(),
        },
    );
    assert!(codes(&repeated).contains(&"PLAN_NOT_REVISED"));
    let accepted = fixture.submit_review("review-current-plan");
    assert_eq!(accepted.result, "accepted", "{accepted:?}");
}

#[test]
fn incomplete_coverage_empty_examples_and_unknown_references_block_review() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    let mut sources: serde_json::Value = serde_json::from_str(&common::valid_sources()).unwrap();
    sources["sources"][0]["outcome"] = serde_json::Value::String("incomplete".to_owned());
    fixture.write(
        "docs/topics/TEST-001/control/sources.json",
        &serde_json::to_string_pretty(&sources).unwrap(),
    );
    let incomplete = fixture.submit_review("review-incomplete");
    assert_eq!(incomplete.result, "rejected");
    assert!(incomplete.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "SRC-001" && diagnostic.message.contains("尚未完成")
    }));

    let mut sources: serde_json::Value = serde_json::from_str(&common::valid_sources()).unwrap();
    sources["sources"][0]["outcome"] = serde_json::Value::String("complete".to_owned());
    sources["sources"][0]["candidates"][0]["disposition"] =
        serde_json::Value::String("pending".to_owned());
    fixture.write(
        "docs/topics/TEST-001/control/sources.json",
        &serde_json::to_string_pretty(&sources).unwrap(),
    );
    let pending = fixture.submit_review("review-pending");
    assert!(pending.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "SRC-001" && diagnostic.message.contains("pending")
    }));

    fixture.write(
        "docs/topics/TEST-001/control/sources.json",
        &common::valid_sources(),
    );
    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research().replace("输入当前哈希和状态版本，执行确认后可观察到调研阶段。", "…"),
    );
    let empty = fixture.submit_review("review-empty-example");
    assert!(empty.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "REQ-001" && diagnostic.message.contains("示例")
    }));

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &(valid_research().to_owned() + "\n引用 F99。\n"),
    );
    let unknown = fixture.submit_review("review-unknown-reference");
    assert!(
        unknown.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "REQ-001" && diagnostic.message.contains("F99")
        })
    );
}

#[test]
fn requirement_tables_require_seven_named_columns_and_nonempty_limitations() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    let prefix = valid_research().split("## 需求\n\n").next().unwrap();
    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &(prefix.to_owned()
            + "## 需求\n\n| 编号 | 需求名称 | 初步分类 | 候选需求 | 实例化示例 | 主要依据与限定 |\n| --- | --- | --- | --- | --- | --- |\n| F01 | 核对当前计划版本后接受确认 | 最小必需 | 当用户确认计划时，工具核对当前计划哈希并记录结果。 | 输入当前哈希和状态版本，执行确认后可观察到调研阶段。 | [案例](../../research/implementations/example/README.md#实际阅读记录) |\n"),
    );
    let legacy = fixture.submit_review("review-legacy-requirements");
    assert!(legacy.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "REQ-001" && diagnostic.message.contains("需求表头不是标准的七列")
    }));
    assert!(legacy.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "REQ-001" && diagnostic.message.contains("不是七列")
    }));

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research().replace(
            "| --- | --- | --- | --- | --- | --- | --- |\n| F01",
            "| --- | --- | --- | --- | --- | --- --- |\n| F01",
        ),
    );
    let separator = fixture.submit_review("review-six-cell-separator");
    assert!(separator.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "REQ-001" && diagnostic.message.contains("需求表分隔行不是七列")
    }));

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research().replace(" | 无补充限定 |\n", " |  |\n"),
    );
    let empty = fixture.submit_review("review-empty-limitation");
    assert!(empty.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "REQ-001" && diagnostic.message.contains("需求限定为空")
    }));

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research()
            .replace(
                "[案例](../../research/implementations/example/README.md#实际阅读记录) | 无补充限定",
                "没有证据分类标记的依据 | [案例](../../research/implementations/example/README.md#实际阅读记录)",
            ),
    );
    let misplaced = fixture.submit_review("review-evidence-in-limitations");
    assert!(misplaced.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "EVD-001" && diagnostic.message.contains("必须链接到当前 Topic 的案例")
    }));

    fixture.write("docs/topics/TEST-001/01-research.md", valid_research());
    let accepted = fixture.submit_review("review-seven-columns");
    assert_eq!(accepted.result, "accepted", "{accepted:?}");
}

#[test]
fn research_source_links_use_role_marker_instead_of_display_headers() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research().replace("<!-- research-workflow: research-sources -->\n", ""),
    );
    let unrecognized = fixture.submit_review("review-unmarked-source-table");
    assert!(unrecognized.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "SRC-002" && diagnostic.message.contains("调研资料表没有来源标识")
    }));

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research().replace(
            "<!-- research-workflow: research-sources -->\n",
            "<!-- research-workflow: research-sources -->\n\n这里还有一段说明。\n\n",
        ),
    );
    let separated = fixture.submit_review("review-separated-source-table");
    assert!(separated.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "SRC-002" && diagnostic.message.contains("调研资料表没有来源标识")
    }));

    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research()
            .replace("固定源码版本", "版本说明")
            .replace("覆盖方式", "阅读方法"),
    );
    let accepted = fixture.submit_review("review-custom-source-headers");
    assert_eq!(accepted.result, "accepted", "{accepted:?}");
}

#[test]
fn research_source_marker_allows_blank_lines_before_table() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &valid_research().replace(
            "<!-- research-workflow: research-sources -->\n",
            "<!-- research-workflow: research-sources -->\n\n\n",
        ),
    );

    let accepted = fixture.submit_review("review-blank-lines-after-source-marker");
    assert_eq!(accepted.result, "accepted", "{accepted:?}");
}

#[test]
fn coverage_modes_validate_their_own_required_fields() {
    for (coverage, outcome) in [
        ("official_catalog", "complete"),
        ("targeted_selection", "explicit_gap"),
    ] {
        let fixture = Fixture::new();
        fixture.init();
        fixture.confirm_plan("plan-1");
        fixture.add_valid_research();
        let mut sources: serde_json::Value =
            serde_json::from_str(&common::valid_sources()).unwrap();
        let source = &mut sources["sources"][0];
        source["coverage"] = coverage.into();
        source["commit"] = serde_json::Value::Null;
        source["tree_paths"] = serde_json::json!([]);
        source["catalog_url"] = if coverage == "official_catalog" {
            "https://example.com/docs".into()
        } else {
            serde_json::Value::Null
        };
        source["catalog_read_at"] = if coverage == "official_catalog" {
            "2026-12-06".into()
        } else {
            serde_json::Value::Null
        };
        source["selection_reason"] = if coverage == "targeted_selection" {
            "只回答当前研究问题".into()
        } else {
            serde_json::Value::Null
        };
        source["candidates"] = serde_json::json!([{
            "locator": "guide",
            "disposition": "excluded",
            "reason": "与研究问题无关"
        }]);
        source["outcome"] = outcome.into();
        source["gaps"] = if outcome == "explicit_gap" {
            serde_json::json!([{
                "evidence": "官方资料未说明该边界",
                "questions": ["Q1"],
                "required_condition": "出现直接资料后再补充"
            }])
        } else {
            serde_json::json!([])
        };
        fixture.write(
            "docs/topics/TEST-001/control/sources.json",
            &serde_json::to_string_pretty(&sources).unwrap(),
        );
        fixture.write(
            CASE_PATH,
            &common::valid_case().replace("源码事实", "文档事实"),
        );
        let output = fixture.submit_review("review-1");
        assert_eq!(output.result, "accepted", "{coverage}: {output:?}");
    }
}

#[test]
fn return_pause_and_resume_recheck_inputs() {
    let fixture = Fixture::new();
    fixture.init();
    let paused = workflow::execute(
        fixture.root(),
        &Request::Pause {
            topic: TOPIC.to_owned(),
            event_id: "pause-pending".to_owned(),
            expected_revision: 1,
            reason: "等待用户审查".to_owned(),
        },
    );
    assert_eq!(paused.phase, Some(Phase::Paused));
    let resumed = workflow::execute(
        fixture.root(),
        &Request::Resume {
            topic: TOPIC.to_owned(),
            event_id: "resume-pending".to_owned(),
            expected_revision: 2,
        },
    );
    assert_eq!(resumed.result, "accepted", "{resumed:?}");
    assert_eq!(resumed.phase, Some(Phase::PendingConfirmation));

    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    let before_pause = workflow::status(fixture.root(), TOPIC);
    let paused = workflow::execute(
        fixture.root(),
        &Request::Pause {
            topic: TOPIC.to_owned(),
            event_id: "pause-research".to_owned(),
            expected_revision: before_pause.revision.unwrap(),
            reason: "暂停取证".to_owned(),
        },
    );
    assert_eq!(paused.result, "accepted");
    fixture.write(&plan_path(TOPIC), "# 暂停期间修改\n");
    let invalid_resume = workflow::execute(
        fixture.root(),
        &Request::Resume {
            topic: TOPIC.to_owned(),
            event_id: "resume-changed-plan".to_owned(),
            expected_revision: paused.revision.unwrap(),
        },
    );
    assert_eq!(invalid_resume.result, "rejected");
    assert!(codes(&invalid_resume).contains(&"PLAN_CONFIRMATION_STALE"));

    let cannot_confirm = workflow::execute(
        fixture.root(),
        &Request::ConfirmPlan {
            topic: TOPIC.to_owned(),
            event_id: "cannot-confirm-while-paused".to_owned(),
            expected_revision: paused.revision.unwrap(),
            expected_plan_sha256: workflow::status(fixture.root(), TOPIC)
                .object_versions
                .get("plan_sha256")
                .unwrap()
                .to_owned(),
        },
    );
    assert!(codes(&cannot_confirm).contains(&"INVALID_TRANSITION"));
    fixture.write(
        &plan_path(TOPIC),
        "# 测试计划\n\n| 来源 | 类型 | 理由 | 范围 | 问题 | 状态 |\n| --- | --- | --- | --- | --- | --- |\n| source-one | 源码 | 测试固定版本 | loop | Q1 | 已选择 |\n",
    );
    let restored = workflow::execute(
        fixture.root(),
        &Request::Resume {
            topic: TOPIC.to_owned(),
            event_id: "resume-restored-plan".to_owned(),
            expected_revision: workflow::status(fixture.root(), TOPIC).revision.unwrap(),
        },
    );
    assert_eq!(restored.result, "accepted", "{restored:?}");
    assert_eq!(restored.phase, Some(Phase::Researching));
}

#[test]
fn review_can_return_for_evidence_and_submit_again() {
    let fixture = Fixture::new();
    fixture.enter_review();
    let status = workflow::status(fixture.root(), TOPIC);
    let returned = workflow::execute(
        fixture.root(),
        &Request::ReturnForEvidence {
            topic: TOPIC.to_owned(),
            event_id: "return-1".to_owned(),
            expected_revision: status.revision.unwrap(),
            reason: "需要补充失效路径".to_owned(),
            source: vec!["source-one".to_owned()],
            scope_impact: "只补充当前问题，不增加来源".to_owned(),
        },
    );
    assert_eq!(returned.result, "accepted", "{returned:?}");
    assert_eq!(returned.phase, Some(Phase::Researching));
    let state = read_state(fixture.root(), TOPIC).unwrap();
    let details = &state.records.last().unwrap().details;
    assert_eq!(details["source"], serde_json::json!(["source-one"]));
    assert!(fixture.submit_review("review-2").result == "accepted");
}

#[test]
fn duplicate_events_stale_revisions_and_concurrency_are_deterministic() {
    let fixture = Fixture::new();
    fixture.init();
    let request = Request::ConfirmPlan {
        topic: TOPIC.to_owned(),
        event_id: "same-event".to_owned(),
        expected_revision: 1,
        expected_plan_sha256: workflow::status(fixture.root(), TOPIC)
            .object_versions
            .get("plan_sha256")
            .unwrap()
            .to_owned(),
    };
    let first = workflow::execute(fixture.root(), &request);
    assert_eq!(first.result, "accepted");
    let record_count = read_state(fixture.root(), TOPIC).unwrap().records.len();
    let repeated = workflow::execute(fixture.root(), &request);
    assert_eq!(repeated.result, "accepted");
    assert_eq!(repeated.revision, Some(2));
    assert_eq!(
        read_state(fixture.root(), TOPIC).unwrap().records.len(),
        record_count
    );

    let mut changed = request.clone();
    let Request::ConfirmPlan {
        expected_plan_sha256,
        ..
    } = &mut changed
    else {
        unreachable!()
    };
    *expected_plan_sha256 = "f".repeat(64);
    let reused = workflow::execute(fixture.root(), &changed);
    assert_eq!(reused.result, "rejected");
    assert!(codes(&reused).contains(&"EVENT_ID_REUSE"));
    assert_eq!(
        read_state(fixture.root(), TOPIC).unwrap().records.len(),
        record_count
    );

    let stale_request = Request::Pause {
        topic: TOPIC.to_owned(),
        event_id: "stale-pause".to_owned(),
        expected_revision: 1,
        reason: "旧状态请求".to_owned(),
    };
    let stale = workflow::execute(fixture.root(), &stale_request);
    assert!(codes(&stale).contains(&"STALE_REVISION"));
    assert_eq!(stale.revision, Some(2));
    let stale_repeated = workflow::execute(fixture.root(), &stale_request);
    assert_eq!(stale_repeated.revision, Some(2));
    assert_eq!(stale_repeated.phase, Some(Phase::Researching));

    let concurrent = Fixture::new();
    concurrent.init();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| {
            workflow::execute(
                concurrent.root(),
                &Request::Pause {
                    topic: TOPIC.to_owned(),
                    event_id: "concurrent-a".to_owned(),
                    expected_revision: 1,
                    reason: "A".to_owned(),
                },
            )
        });
        let second = scope.spawn(|| {
            workflow::execute(
                concurrent.root(),
                &Request::Pause {
                    topic: TOPIC.to_owned(),
                    event_id: "concurrent-b".to_owned(),
                    expected_revision: 1,
                    reason: "B".to_owned(),
                },
            )
        });
        let outputs = [first.join().unwrap(), second.join().unwrap()];
        assert_eq!(
            outputs
                .iter()
                .filter(|output| output.result == "accepted")
                .count(),
            1,
            "{outputs:?}"
        );
        let rejected = outputs
            .iter()
            .find(|output| output.result == "rejected")
            .unwrap();
        assert!(codes(rejected).contains(&"STALE_REVISION"));
        assert_eq!(rejected.revision, Some(2));
    });
    assert_eq!(workflow::verify(concurrent.root(), TOPIC).result, "passed");
}

#[test]
fn projection_loss_and_failure_do_not_change_authority() {
    let fixture = Fixture::new();
    fixture.init();
    fs::remove_file(fixture.root().join(status_path(TOPIC))).unwrap();
    let stale = workflow::verify(fixture.root(), TOPIC);
    assert!(codes(&stale).contains(&"PROJECTION_STALE"));
    assert_eq!(workflow::project(fixture.root(), TOPIC).result, "passed");
    assert_eq!(workflow::verify(fixture.root(), TOPIC).result, "passed");

    fs::remove_file(fixture.root().join(status_path(TOPIC))).unwrap();
    fs::create_dir(fixture.root().join(status_path(TOPIC))).unwrap();
    let status = workflow::status(fixture.root(), TOPIC);
    let output = workflow::execute(
        fixture.root(),
        &Request::ConfirmPlan {
            topic: TOPIC.to_owned(),
            event_id: "projection-failure".to_owned(),
            expected_revision: status.revision.unwrap(),
            expected_plan_sha256: status
                .object_versions
                .get("plan_sha256")
                .unwrap()
                .to_owned(),
        },
    );
    assert_eq!(output.result, "projection_stale", "{output:?}");
    assert_eq!(output.phase, Some(Phase::Researching));
    assert_eq!(read_state(fixture.root(), TOPIC).unwrap().revision, 2);
    assert!(codes(&workflow::verify(fixture.root(), TOPIC)).contains(&"PROJECTION_STALE"));
    fs::remove_dir(fixture.root().join(status_path(TOPIC))).unwrap();
    assert_eq!(workflow::project(fixture.root(), TOPIC).result, "passed");
    assert_eq!(workflow::verify(fixture.root(), TOPIC).result, "passed");

    fixture.write(
        "docs/topics/TEST-001/control/.state.json.crashed.tmp",
        "partial",
    );
    assert_eq!(read_state(fixture.root(), TOPIC).unwrap().revision, 2);
}

#[test]
fn workflow_version_failures_close_migrations() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.write("docs/WORKFLOW.md", "# 工作流\n\n规范版本：2\n");
    let mismatch = workflow::execute(
        fixture.root(),
        &Request::ConfirmPlan {
            topic: TOPIC.to_owned(),
            event_id: "version-mismatch".to_owned(),
            expected_revision: 1,
            expected_plan_sha256: workflow::status(fixture.root(), TOPIC)
                .object_versions
                .get("plan_sha256")
                .unwrap()
                .to_owned(),
        },
    );
    assert!(codes(&mismatch).contains(&"WORKFLOW_VERSION_MISMATCH"));
    assert_eq!(mismatch.phase, Some(Phase::PendingConfirmation));

    fixture.write("docs/WORKFLOW.md", "# 工作流\n\n没有版本字段\n");
    let invalid = workflow::execute(
        fixture.root(),
        &Request::Pause {
            topic: TOPIC.to_owned(),
            event_id: "invalid-spec".to_owned(),
            expected_revision: 1,
            reason: "测试".to_owned(),
        },
    );
    assert_eq!(invalid.result, "check_failed");
    assert!(codes(&invalid).contains(&"WORKFLOW_SPEC_INVALID"));

    fixture.write(
        "docs/WORKFLOW.md",
        "# 工作流\n\n规范版本：1\n\n仅澄清文字。\n",
    );
    let clarified = fixture.confirm_plan("clarified-spec");
    assert_eq!(clarified.result, "accepted", "{clarified:?}");
    assert_eq!(
        clarified.workflow_sha256.as_deref(),
        Some(fixture.spec_hash().as_str())
    );

    let state_path = fixture.root().join(state_path(TOPIC));
    let mut state: serde_json::Value =
        serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
    state["workflow_version"] = 99.into();
    fs::write(&state_path, serde_json::to_vec_pretty(&state).unwrap()).unwrap();
    let unsupported = workflow::status(fixture.root(), TOPIC);
    assert!(codes(&unsupported).contains(&"WORKFLOW_VERSION_UNSUPPORTED"));
}

#[test]
fn verify_detects_record_and_current_input_changes() {
    let fixture = Fixture::new();
    fixture.enter_review();
    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &(valid_research().to_owned() + "\n新的当前输入。\n"),
    );
    assert!(codes(&workflow::verify(fixture.root(), TOPIC)).contains(&"INPUT_CHANGED"));

    let path = fixture.root().join(state_path(TOPIC));
    let mut state: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    state["records"][1]["result_revision"] = 99.into();
    fs::write(&path, serde_json::to_vec_pretty(&state).unwrap()).unwrap();
    assert!(codes(&workflow::verify(fixture.root(), TOPIC)).contains(&"REVISION_CHAIN_INVALID"));
}

#[test]
fn document_source_and_evidence_rules_return_specific_diagnostics() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    fixture.write(
        "docs/topics/TEST-001/01-research.md",
        &(valid_research().to_owned() + "\n[失效链接](missing.md#不存在)\n"),
    );
    let output = fixture.submit_review("bad-link");
    assert!(output.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "DOC-001" && diagnostic.line.is_some() && diagnostic.column.is_some()
    }));
    let state = read_state(fixture.root(), TOPIC).unwrap();
    assert_eq!(state.records.last().unwrap().rule_results.len(), 6);

    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    fixture.write("docs/research/sources.md", "# 来源索引\n\n没有对应来源。\n");
    let output = fixture.submit_review("missing-index");
    assert!(output.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "SRC-002" && diagnostic.message.contains("source-one")
    }));

    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    let mut sources: serde_json::Value = serde_json::from_str(&common::valid_sources()).unwrap();
    sources["sources"][0]["coverage"] = "targeted_selection".into();
    sources["sources"][0]["selection_reason"] = "当前问题定向阅读".into();
    sources["sources"][0]["commit"] = "main".into();
    fixture.write(
        "docs/topics/TEST-001/control/sources.json",
        &serde_json::to_string_pretty(&sources).unwrap(),
    );
    let output = fixture.submit_review("invalid-commit");
    assert!(output.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "EVD-001" && diagnostic.message.contains("commit")
    }));

    let fixture = Fixture::new();
    fixture.init();
    fixture.confirm_plan("plan-1");
    fixture.add_valid_research();
    fixture.write("docs/topics/TEST-001/control/sources.json", "{not json}\n");
    let output = fixture.submit_review("invalid-source-json");
    assert_eq!(output.result, "rejected");
    let state = read_state(fixture.root(), TOPIC).unwrap();
    assert!(
        state
            .records
            .last()
            .unwrap()
            .rule_results
            .iter()
            .any(|rule| { rule.rule_id == "SRC-001" && rule.status == "check_failed" })
    );
}

#[test]
fn empty_event_ids_and_design_pause_are_rejected() {
    let fixture = Fixture::new();
    fixture.init();
    let output = workflow::execute(
        fixture.root(),
        &Request::Pause {
            topic: TOPIC.to_owned(),
            event_id: " ".to_owned(),
            expected_revision: 1,
            reason: "暂停".to_owned(),
        },
    );
    assert_eq!(output.result, "rejected");
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("event_id"))
    );

    let fixture = Fixture::new();
    fixture.enter_review();
    let status = workflow::status(fixture.root(), TOPIC);
    let output = workflow::execute(
        fixture.root(),
        &Request::ReturnForEvidence {
            topic: TOPIC.to_owned(),
            event_id: String::new(),
            expected_revision: status.revision.unwrap(),
            reason: "补证".to_owned(),
            source: vec!["source-one".to_owned()],
            scope_impact: "不变".to_owned(),
        },
    );
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("event_id"))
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
    let output = workflow::execute(
        fixture.root(),
        &Request::Pause {
            topic: TOPIC.to_owned(),
            event_id: "pause-design".to_owned(),
            expected_revision: accepted.revision.unwrap(),
            reason: "第一阶段不应允许".to_owned(),
        },
    );
    assert!(codes(&output).contains(&"INVALID_TRANSITION"));
    assert_eq!(output.phase, Some(Phase::Designing));
}

#[test]
fn failed_init_does_not_create_authority() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.root().join(plan_path(TOPIC))).unwrap();
    let output = workflow::execute(
        fixture.root(),
        &Request::Init {
            topic: TOPIC.to_owned(),
        },
    );
    assert_eq!(output.result, "check_failed");
    assert!(codes(&output).contains(&"INIT_INPUT_INVALID"));
    assert!(!fixture.root().join(state_path(TOPIC)).exists());
}

#[test]
fn case_fixture_has_no_real_topic_writes() {
    let fixture = Fixture::new();
    assert!(!fixture.root().join(CASE_PATH).exists());
    assert!(!fixture.root().join("docs/topics/AGENT-001").exists());
}
