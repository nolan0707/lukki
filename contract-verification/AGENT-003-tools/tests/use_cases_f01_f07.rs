//! 场景用例 F01—F07：使用设计第 2 节的同一组对外操作与类型写成，场景编号对应需求基线第 12 版。

mod common;

use common::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

// ---------------------------------------------------------------- F01

#[test]
fn f01_s1_success_fact_matches_declaration() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let handle = offer.call("read", json!({"path": "README.md"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(outcome.model_visible().text(), "content of README.md");
    let fact = setup.tools.fact(&id).unwrap().expect("已提交的调用有记录");
    assert_eq!(fact.declaration(), offer.declaration("read").as_ref());
}

#[test]
fn f01_s2_unknown_name_rejected_without_execution() {
    let (source, counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("raed", json!({"path": "x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::NotInGroup));
    assert!(outcome.model_visible().is_error());
    assert!(outcome.model_visible().text().contains("不在"));
    assert_eq!(counts.get("read"), 0);
    let fact = setup.tools.fact(outcome.call_id()).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Rejected));
}

#[test]
fn f01_s3_invalid_args_rejected_without_execution() {
    let (source, counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("read", json!({})));
    match outcome.state() {
        State::Rejected(r) => {
            assert_eq!(r.kind(), RejectionKind::InvalidArguments);
            assert_eq!(r.errors()[0].path(), "path");
        }
        other => panic!("应为参数拒绝：{other:?}"),
    }
    assert!(outcome.model_visible().is_error());
    assert!(outcome.model_visible().text().contains("path"));
    assert_eq!(counts.get("read"), 0);
}

#[test]
fn f01_s4_unavailable_source_rejected() {
    let provider = Arc::new(OtherProvider::new());
    provider
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("ok"))))
        .unwrap();
    provider.set_unavailable("read", true);
    let setup = assemble(provider, |b| b);
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::Unavailable));
    assert!(outcome.model_visible().is_error());
    assert!(outcome.model_visible().text().contains("不可用"));
}

#[test]
fn f01_s5_declaration_changed_before_execution() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("old"))))
        .unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = TestAdjudicator::new(
        move |_, _| {
            g.wait();
            Decision::allow()
        },
        |_, _| Approval::approve(),
    );
    let adjudicator = Arc::new(adjudicator);
    let adj = adjudicator.clone();
    let setup = assemble(source.clone(), move |b| b.adjudicator(adj));
    let offer = setup.tools.offer();
    let handle = offer.call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while adjudicator.seen().is_empty() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(2));
    }
    // 声明被替换
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    source
        .register(
            Tool::new("read", read_schema())
                .description("替换后的声明")
                .execute(move |_, _| {
                    c.fetch_add(1, Ordering::SeqCst);
                    Ok(RawResult::text("new"))
                }),
        )
        .unwrap();
    gate.open();
    let outcome = block_on(handle);
    assert_eq!(
        rejected_kind(&outcome),
        Some(RejectionKind::DeclarationChanged)
    );
    assert!(outcome.model_visible().is_error());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Rejected));
}

#[test]
fn f01_s6_change_to_other_tool_does_not_affect_call() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    source
        .register(Tool::new("other", read_schema()).execute(|_, _| Ok(RawResult::text("o"))))
        .unwrap();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    // 执行期间替换组外工具的声明
    source
        .register(Tool::new("other", write_schema()).execute(|_, _| Ok(RawResult::text("changed"))))
        .unwrap();
    blocking.gate.open();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(outcome.model_visible().text(), "done");
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
    assert_eq!(fact.declaration().unwrap().name(), "read");
}

#[test]
fn f01_s7_add_source_and_update_declaration() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema())
                .description("旧描述")
                .execute(|_, _| Ok(RawResult::text("old"))),
        )
        .unwrap();
    let setup = assemble(source, |b| b);
    let before = setup.tools.offer();
    assert_eq!(before.declaration("read").unwrap().description(), "旧描述");
    let new_source = OtherProvider::new();
    new_source
        .register(Tool::new("grep", read_schema()).execute(|_, _| Ok(RawResult::text("grep"))))
        .unwrap();
    let new_read_schema = json!({
        "type": "object",
        "properties": {"q": {"type": "string"}},
        "required": ["q"]
    });
    new_source
        .register(
            Tool::new("read", new_read_schema.clone())
                .description("新描述")
                .execute(|args, _| Ok(RawResult::text(format!("new {}", args["q"])))),
        )
        .unwrap();
    setup.tools.add_source(new_source);
    let offer = setup.tools.offer();
    let names: Vec<String> = offer
        .declarations()
        .iter()
        .map(|d| d.name().to_string())
        .collect();
    assert!(names.contains(&"grep".to_string()));
    assert_eq!(offer.declaration("read").unwrap().description(), "新描述");
    // 调用发起方重新取得的工具组同样包含更新后的声明
    let again = setup.tools.offer();
    assert_eq!(again.declaration("read").unwrap().description(), "新描述");
    let handle = offer.call("read", json!({"q": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(outcome.model_visible().text(), "new \"x\"");
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.declaration().unwrap().input_schema(), &new_read_schema);
}

#[test]
fn f01_s8_visibility_removal() {
    let (source, counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let old_offer = setup.tools.offer();
    setup.tools.set_visible("read", false);
    let new_offer = setup.tools.offer();
    assert!(new_offer.declaration("read").is_none());
    assert!(old_offer.declaration("read").is_some());
    let outcome = block_on(old_offer.call("read", json!({"path": "x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::NotInGroup));
    assert_eq!(counts.get("read"), 0);
}

// ---------------------------------------------------------------- F02

#[test]
fn f02_s1_same_tool_twice_distinct_ids() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let a = offer.call("read", json!({"path": "x"}));
    let b = offer.call("read", json!({"path": "x"}));
    let (id_a, id_b) = (a.call_id().clone(), b.call_id().clone());
    assert_ne!(id_a, id_b);
    let out_a = block_on(a);
    let out_b = block_on(b);
    assert_eq!(out_a.call_id(), &id_a);
    assert_eq!(out_b.call_id(), &id_b);
    assert_eq!(
        setup.tools.fact(&id_a).unwrap().unwrap().terminal(),
        Some(Terminal::Succeeded)
    );
    assert_eq!(
        setup.tools.fact(&id_b).unwrap().unwrap().terminal(),
        Some(Terminal::Succeeded)
    );
}

#[test]
fn f02_s2_three_concurrent_results_match_ids() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let batch = offer.call_many(vec![
        ("read".to_string(), json!({"path": "a"})),
        ("read".to_string(), json!({"path": "b"})),
        ("read".to_string(), json!({"path": "c"})),
    ]);
    let outcomes = block_on(batch.outcomes());
    assert_eq!(outcomes.len(), 3);
    for (i, name) in ["a", "b", "c"].iter().enumerate() {
        let out = &outcomes[i];
        assert_eq!(out.model_visible().text(), format!("content of {name}"));
        let fact = setup.tools.fact(out.call_id()).unwrap().unwrap();
        assert_eq!(fact.state(), Some(out.state()));
        assert_eq!(fact.tool_name(), "read");
    }
    assert_ne!(outcomes[0].call_id(), outcomes[1].call_id());
    assert_ne!(outcomes[1].call_id(), outcomes[2].call_id());
}

#[test]
fn f02_s3_nested_call_has_own_id() {
    let source = LocalTools::new();
    let child_id: Arc<Mutex<Option<CallId>>> = Arc::new(Mutex::new(None));
    let cid = child_id.clone();
    source
        .register(
            Tool::new("grep", read_schema())
                .execute(|args, _| Ok(RawResult::text(format!("hit {}", args["path"])))),
        )
        .unwrap();
    source
        .register(Tool::new("outer", read_schema()).execute(move |args, ctx| {
            let child = ctx.call("grep", json!({"path": args["path"]}));
            *cid.lock().unwrap() = Some(child.call_id().clone());
            match child.state() {
                State::Succeeded { content } => Ok(RawResult::text(content.text())),
                _ => Err(ToolFailure::failed("子调用未成功")),
            }
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("outer", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let child = child_id.lock().unwrap().clone().expect("子调用已发生");
    assert_ne!(&child, outcome.call_id());
    let child_fact = setup.tools.fact(&child).unwrap().unwrap();
    assert_eq!(child_fact.terminal(), Some(Terminal::Succeeded));
    assert_eq!(child_fact.tool_name(), "grep");
}

#[test]
fn f02_s4_recovered_call_keeps_id_and_new_call_differs() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let old_id = handle.call_id().clone();
    block_on(handle);
    let tools2 = reopen(source, setup.store.clone());
    let report = tools2.recover();
    assert!(report.terminalized().is_empty());
    assert_eq!(
        tools2.fact(&old_id).unwrap().unwrap().terminal(),
        Some(Terminal::Succeeded)
    );
    let new_out = block_on(tools2.offer().call("read", json!({"path": "y"})));
    assert_ne!(new_out.call_id(), &old_id);
}

// ---------------------------------------------------------------- F03

#[test]
fn f03_s1_wrong_type_reports_path() {
    let (source, counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": 42})));
    match outcome.state() {
        State::Rejected(r) => {
            assert_eq!(r.kind(), RejectionKind::InvalidArguments);
            assert!(r.errors().iter().any(|e| e.path() == "path"));
        }
        other => panic!("应为参数拒绝：{other:?}"),
    }
    assert!(outcome.model_visible().text().contains("path"));
    assert_eq!(counts.get("read"), 0);
}

#[test]
fn f03_s2_nested_missing_required_path() {
    let schema = json!({
        "type": "object",
        "properties": {
            "config": {
                "type": "object",
                "properties": {"port": {"type": "integer"}},
                "required": ["port"]
            }
        },
        "required": ["config"]
    });
    let source = LocalTools::new();
    source
        .register(Tool::new("configure", schema).execute(|_, _| Ok(RawResult::text("ok"))))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("configure", json!({"config": {}})));
    match outcome.state() {
        State::Rejected(r) => {
            assert_eq!(r.kind(), RejectionKind::InvalidArguments);
            assert!(
                r.errors().iter().any(|e| e.path() == "config.port"),
                "{:?}",
                r.errors()
            );
        }
        other => panic!("应为参数拒绝：{other:?}"),
    }
}

#[test]
fn f03_s3_unsupported_schema_keyword_rejected_at_registration() {
    let source = LocalTools::new();
    let schema = json!({
        "type": "object",
        "properties": {"path": {"type": "string", "pattern": "^/.*"}},
        "required": ["path"]
    });
    let err = source
        .register(Tool::new("read", schema).execute(|_, _| Ok(RawResult::text("ok"))))
        .unwrap_err();
    match &err {
        RegistrationError::UnsupportedSchema {
            tool,
            keyword,
            path,
        } => {
            assert_eq!(tool, "read");
            assert_eq!(keyword, "pattern");
            assert_eq!(path, "properties.path");
        }
        other => panic!("应为不支持的 schema 关键字：{other:?}"),
    }
    let setup = assemble(source, |b| b);
    assert!(setup.tools.offer().declaration("read").is_none());
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "/x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::NotInGroup));
}

// ---------------------------------------------------------------- F04

#[test]
fn f04_s1_policy_reject_observable() {
    let (source, counts) = standard_tools();
    let adjudicator = TestAdjudicator::new(
        |call, _| {
            if call.tool_name() == "write_file" {
                Decision::reject("策略禁止写入")
            } else {
                Decision::allow()
            }
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let handle = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    match outcome.state() {
        State::Rejected(r) => {
            assert_eq!(r.kind(), RejectionKind::NotAdmitted);
            assert!(r.reason().contains("禁止写入"));
        }
        other => panic!("应为拒绝：{other:?}"),
    }
    assert_eq!(counts.get("write_file"), 0);
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert!(matches!(fact.state(), Some(State::Rejected(_))));
}

#[test]
fn f04_s2_approval_flow_and_record() {
    let (source, counts) = standard_tools();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = Arc::new(TestAdjudicator::new(
        |call, _| {
            if call.tool_name() == "write_file" {
                Decision::require_approval()
            } else {
                Decision::allow()
            }
        },
        move |_, _| {
            g.wait();
            Approval::approve()
        },
    ));
    let _ = &gate;
    let adj = adjudicator.clone();
    let setup = assemble(source, move |b| b.adjudicator(adj));
    let handle = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let id = handle.call_id().clone();
    let fact = wait_phase(&setup.tools, &id, Phase::AwaitingApproval);
    assert_eq!(fact.phase(), Phase::AwaitingApproval);
    // 裁决方看到待裁决的调用（工具名、参数、调用标识）
    let seen = adjudicator.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].0, id);
    assert_eq!(seen[0].1, "write_file");
    assert_eq!(seen[0].2, json!({"path": "a"}));
    gate.open();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
    let approval = fact.approval().expect("应有审批记录");
    assert_eq!(approval.decision(), &ApprovalVerdict::Approve);
    assert_eq!(approval.policy_version(), PolicyVersion::new(1));
    assert!(
        fact.phases()
            .iter()
            .any(|p| p.phase() == Phase::AwaitingApproval)
    );
    assert!(fact.phases().iter().any(|p| p.phase() == Phase::Approved));
    assert_eq!(counts.get("write_file"), 1);
}

#[test]
fn f04_s3_policy_version_change_to_reject_while_waiting_exclusive() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", Some("file-write"));
    source.register(tool).unwrap();
    let adjudicator = Arc::new(TestAdjudicator::new(
        |call, version| {
            if version.get() >= 2 {
                Decision::reject("新策略禁止")
            } else if call.tool_name() == "write_file" {
                Decision::require_approval()
            } else {
                Decision::allow()
            }
        },
        |_, _| Approval::approve(),
    ));
    let adj = adjudicator.clone();
    let setup = assemble(source, move |b| b.adjudicator(adj));
    // 第一个互斥调用：批准后进入执行并被门闩挡住
    let first = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let first_id = first.call_id().clone();
    wait_fact(&setup.tools, &first_id, |f| {
        f.phase() == Phase::Executing && f.approval().is_some()
    });
    // 第二个互斥调用：批准后等待互斥组
    let second = setup.tools.offer().call("write_file", json!({"path": "b"}));
    let second_id = second.call_id().clone();
    wait_phase(&setup.tools, &second_id, Phase::AwaitingExclusive);
    adjudicator.set_version(2);
    blocking.gate.open();
    let out_first = block_on(first);
    assert!(matches!(out_first.state(), State::Succeeded { .. }));
    let out_second = block_on(second);
    assert_eq!(rejected_kind(&out_second), Some(RejectionKind::NotAdmitted));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
}

#[test]
fn f04_s4_same_revised_args_do_not_loop() {
    let (source, counts) = standard_tools();
    let adjudicator = Arc::new(TestAdjudicator::new(
        |call, _| {
            if call.tool_name() == "read" {
                Decision::allow().with_args(json!({"path": "fixed"}))
            } else {
                Decision::allow()
            }
        },
        |_, _| Approval::approve(),
    ));
    let adj = adjudicator.clone();
    let setup = assemble(source, move |b| b.adjudicator(adj));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "a"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(outcome.model_visible().text(), "content of fixed");
    assert_eq!(counts.get("read"), 1);
    let seen = adjudicator.seen();
    assert!(!seen.is_empty());
    assert_eq!(seen[0].1, "read");
    assert_eq!(seen[0].2, json!({"path": "a"}));
    assert_eq!(seen[0].0, *outcome.call_id());
}

#[test]
fn f04_s5_policy_version_change_to_allow_while_waiting_exclusive() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", Some("file-write"));
    source.register(tool).unwrap();
    let adjudicator = Arc::new(TestAdjudicator::new(
        |call, version| {
            if call.tool_name() == "write_file" && version.get() < 2 {
                Decision::require_approval()
            } else {
                Decision::allow()
            }
        },
        |_, _| Approval::approve(),
    ));
    let adj = adjudicator.clone();
    let setup = assemble(source, move |b| b.adjudicator(adj));
    let first = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let first_id = first.call_id().clone();
    wait_fact(&setup.tools, &first_id, |f| {
        f.phase() == Phase::Executing && f.approval().is_some()
    });
    let second = setup.tools.offer().call("write_file", json!({"path": "b"}));
    let second_id = second.call_id().clone();
    wait_phase(&setup.tools, &second_id, Phase::AwaitingExclusive);
    adjudicator.set_version(2);
    blocking.gate.open();
    let _ = block_on(first);
    let out_second = block_on(second);
    assert!(matches!(out_second.state(), State::Succeeded { .. }));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 2);
}

// ---------------------------------------------------------------- F05

#[test]
fn f05_s1_rejected_call_has_phase_log_and_state() {
    let (source, _counts) = standard_tools();
    let adjudicator = TestAdjudicator::new(
        |_, _| Decision::reject("不允许"),
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert!(!fact.phases().is_empty());
    assert_eq!(
        fact.phases().last().unwrap().phase(),
        Phase::Settled(Terminal::Rejected)
    );
    assert_eq!(fact.state(), Some(outcome.state()));
    assert_eq!(fact.terminal(), Some(Terminal::Rejected));
}

#[test]
fn f05_s2_not_in_group_fact_readable() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("nope", json!({}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let fact = setup
        .tools
        .fact(&id)
        .unwrap()
        .expect("未执行的调用也有记录");
    match fact.state() {
        Some(State::Rejected(r)) => assert_eq!(r.kind(), RejectionKind::NotInGroup),
        other => panic!("应为未执行：{other:?}"),
    }
}

#[test]
fn f05_s3_invalid_args_fact_readable() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    match fact.state() {
        Some(State::Rejected(r)) => assert_eq!(r.kind(), RejectionKind::InvalidArguments),
        other => panic!("应为未执行：{other:?}"),
    }
}

#[test]
fn f05_s4_cancelled_call_fact_readable() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    handle.cancel();
    let outcome = block_on(handle);
    assert!(is_cancel_or_abort(&outcome));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert!(matches!(
        fact.terminal(),
        Some(Terminal::Cancelled | Terminal::Aborted)
    ));
    blocking.gate.open();
}

#[test]
fn f05_s5_phase_moves_from_executing_to_settled() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let fact = wait_phase(&setup.tools, &id, Phase::Executing);
    assert_eq!(fact.phase(), Phase::Executing);
    blocking.gate.open();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.phase(), Phase::Settled(Terminal::Succeeded));
}

// ---------------------------------------------------------------- F06

#[test]
fn f06_s1_failure_reason_rewritten() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema())
                .execute(|_, _| Err(ToolFailure::failed("权限不足：/etc/shadow"))),
        )
        .unwrap();
    let rewriter = TestRewriter::new(|_, original| {
        assert_eq!(original.failure(), Some("权限不足：/etc/shadow"));
        Rewrite::replace(ModelContent::new("无权访问该文件"))
    });
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup
        .tools
        .offer()
        .call("read", json!({"path": "/etc/shadow"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "无权访问该文件");
    assert!(outcome.model_visible().is_error());
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(
        fact.original_result().unwrap().failure(),
        Some("权限不足：/etc/shadow")
    );
    assert_eq!(fact.terminal(), Some(Terminal::Failed));
}

#[test]
fn f06_s2_model_visible_stable_across_subscription_and_diagnostics() {
    fn run(subscribe: bool, diagnostic: bool) -> ModelVisible {
        let source = LocalTools::new();
        source
            .register(Tool::new("read", read_schema()).execute(move |_, ctx| {
                if diagnostic {
                    ctx.report_diagnostic("诊断信息");
                }
                Ok(RawResult::text("结果"))
            }))
            .unwrap();
        let setup = assemble(source, |b| b);
        let _sub = if subscribe {
            Some(setup.tools.subscribe(|_e: &CallEvent| {}))
        } else {
            None
        };
        let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
        outcome.model_visible().clone()
    }
    let a = run(false, false);
    let b = run(true, false);
    let c = run(false, true);
    let d = run(true, true);
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_eq!(a, d);
    assert_eq!(a.text(), "结果");
    assert!(!a.is_error());
}

#[test]
fn f06_s3_success_content_and_structured() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema())
                .execute(|_, _| Ok(RawResult::text("正文").with_structured(json!({"lines": 3})))),
        )
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    match outcome.state() {
        State::Succeeded { content } => {
            assert_eq!(content.text(), "正文");
            assert_eq!(content.structured(), Some(&json!({"lines": 3})));
        }
        other => panic!("应为成功：{other:?}"),
    }
    assert_eq!(
        outcome.model_visible().structured(),
        Some(&json!({"lines": 3}))
    );
}

#[test]
fn f06_s4_five_states_distinguishable() {
    let source = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    source
        .register(Tool::new("ok", read_schema()).execute(|_, _| Ok(RawResult::text("ok"))))
        .unwrap();
    source
        .register(Tool::new("fail", read_schema()).execute(|_, _| Err(ToolFailure::failed("坏"))))
        .unwrap();
    source
        .register(
            Tool::new("unknown", read_schema()).execute(|_, _| Err(ToolFailure::unknown("断线"))),
        )
        .unwrap();
    source
        .register(Tool::new("slow", read_schema()).execute(move |_, _| {
            g.wait();
            Ok(RawResult::text("late"))
        }))
        .unwrap();
    let adjudicator = TestAdjudicator::new(
        |call, _| {
            if call.tool_name() == "fail" {
                Decision::reject("拒绝")
            } else {
                Decision::allow()
            }
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let offer = setup.tools.offer();
    let ok = block_on(offer.call("ok", json!({"path": "x"})));
    let rejected = block_on(offer.call("fail", json!({"path": "x"})));
    let slow = offer.call("slow", json!({"path": "x"}));
    wait_phase(&setup.tools, slow.call_id(), Phase::Executing);
    slow.cancel();
    let cancelled = block_on(slow);
    let unknown = block_on(offer.call("unknown", json!({"path": "x"})));
    // 用另一个名称验证失败状态
    let failed_src = LocalTools::new();
    failed_src
        .register(Tool::new("f", read_schema()).execute(|_, _| Err(ToolFailure::failed("失败"))))
        .unwrap();
    let setup2 = assemble(failed_src, |b| b);
    let failed = block_on(setup2.tools.offer().call("f", json!({"path": "x"})));
    assert!(matches!(ok.state(), State::Succeeded { .. }));
    assert!(matches!(failed.state(), State::Failed { .. }));
    assert!(matches!(rejected.state(), State::Rejected(_)));
    assert!(matches!(
        cancelled.state(),
        State::Cancelled { .. } | State::Aborted { .. }
    ));
    assert!(matches!(unknown.state(), State::Unknown { .. }));
    gate.open();
}

#[test]
fn f06_s5_cancel_and_unknown_distinguishable() {
    let source = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let started = Arc::new(Gate::new());
    let s = started.clone();
    source
        .register(Tool::new("work", read_schema()).execute(move |_, _| {
            s.open();
            g.wait();
            Err(ToolFailure::unknown("连接中断"))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let cancelled = offer.call("work", json!({"path": "x"}));
    wait_phase(&setup.tools, cancelled.call_id(), Phase::Executing);
    cancelled.cancel();
    let out_cancelled = block_on(cancelled);
    // 第二次调用：执行后失败
    let source2 = LocalTools::new();
    source2
        .register(
            Tool::new("work", read_schema()).execute(|_, _| Err(ToolFailure::unknown("连接中断"))),
        )
        .unwrap();
    let setup2 = assemble(source2, |b| b);
    let out_unknown = block_on(setup2.tools.offer().call("work", json!({"path": "x"})));
    assert!(matches!(
        out_cancelled.state(),
        State::Cancelled { .. } | State::Aborted { .. }
    ));
    assert!(matches!(out_unknown.state(), State::Unknown { .. }));
    gate.open();
}

// ---------------------------------------------------------------- F07

#[test]
fn f07_s1_unknown_not_reexecuted() {
    let source = LocalTools::new();
    let count = Arc::new(AtomicUsize::new(0));
    let c = count.clone();
    source
        .register(
            Tool::new("write_file", write_schema()).execute(move |_, _| {
                c.fetch_add(1, Ordering::SeqCst);
                Err(ToolFailure::unknown("写入后连接中断"))
            }),
        )
        .unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Unknown { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Unknown));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn f07_s2_side_effect_and_retry_declarations_readable() {
    let (source, counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let decl = offer.declaration("write_file").expect("声明可读");
    assert!(decl.may_have_side_effects());
    assert!(!decl.safe_to_retry());
    // 结果为未知后，调用发起方据此决定不重新提交
    let outcome = block_on(offer.call("write_file", json!({"path": "a"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let _ = &counts;
}

#[test]
fn f07_s3_definite_failure_not_retried() {
    let source = LocalTools::new();
    let count = Arc::new(AtomicUsize::new(0));
    let c = count.clone();
    source
        .register(
            Tool::new("read", read_schema())
                .safe_to_retry(true)
                .execute(move |_, _| {
                    c.fetch_add(1, Ordering::SeqCst);
                    Err(ToolFailure::failed("文件不存在"))
                }),
        )
        .unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "nope"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Failed { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Failed));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn f07_s4_cancelled_and_unknown_facts_distinguishable() {
    let source = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    source
        .register(Tool::new("slow", read_schema()).execute(move |_, _| {
            g.wait();
            Ok(RawResult::text("late"))
        }))
        .unwrap();
    source
        .register(
            Tool::new("flaky", read_schema()).execute(|_, _| Err(ToolFailure::unknown("断线"))),
        )
        .unwrap();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let slow = offer.call("slow", json!({"path": "x"}));
    let slow_id = slow.call_id().clone();
    wait_phase(&setup.tools, &slow_id, Phase::Executing);
    slow.cancel();
    let _ = block_on(slow);
    let flaky = block_on(offer.call("flaky", json!({"path": "x"})));
    let fact_slow = setup.tools.fact(&slow_id).unwrap().unwrap();
    let fact_flaky = setup.tools.fact(flaky.call_id()).unwrap().unwrap();
    assert_eq!(fact_slow.terminal(), Some(Terminal::Cancelled));
    assert_eq!(fact_flaky.terminal(), Some(Terminal::Unknown));
    gate.open();
}

#[test]
fn f07_s5_recover_aborted_not_started() {
    let source = LocalTools::new();
    let entered = Arc::new(AtomicUsize::new(0));
    let e = entered.clone();
    source
        .register(Tool::new("read", read_schema()).execute(move |_, _| {
            e.fetch_add(1, Ordering::SeqCst);
            Ok(RawResult::text("ok"))
        }))
        .unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = TestAdjudicator::new(
        move |_, _| {
            g.wait();
            Decision::allow()
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source.clone(), |b| b.adjudicator(adjudicator));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingAdmission);
    let tools2 = reopen(source, setup.store.clone());
    let report = tools2.recover();
    assert_eq!(report.terminalized().len(), 1);
    assert_eq!(report.terminalized()[0].call_id(), &id);
    assert_eq!(report.terminalized()[0].terminal(), Terminal::Aborted);
    assert_eq!(entered.load(Ordering::SeqCst), 0);
    assert_eq!(
        tools2.fact(&id).unwrap().unwrap().terminal(),
        Some(Terminal::Aborted)
    );
    gate.open();
}
