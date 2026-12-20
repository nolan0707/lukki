//! 场景用例 F08—F13：使用方代码按设计第 2 节原样写成，场景编号对应需求基线第 12 版。

mod common;

use common::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

// ---------------------------------------------------------------- F08

#[test]
fn f08_s1_parallel_calls_overlap_and_keep_order() {
    let source = LocalTools::new();
    for name in ["a", "b", "c"] {
        source
            .register(Tool::new(name, read_schema()).execute(|_, _| {
                std::thread::sleep(Duration::from_millis(60));
                Ok(RawResult::text("done"))
            }))
            .unwrap();
    }
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let batch = offer.call_many(vec![
        ("a".to_string(), json!({"path": "1"})),
        ("b".to_string(), json!({"path": "2"})),
        ("c".to_string(), json!({"path": "3"})),
    ]);
    let outcomes = block_on(batch.outcomes());
    let ids: Vec<CallId> = outcomes.iter().map(|o| o.call_id().clone()).collect();
    assert_eq!(ids.len(), 3);
    let names: Vec<String> = ids
        .iter()
        .map(|id| {
            setup
                .tools
                .fact(id)
                .unwrap()
                .unwrap()
                .tool_name()
                .to_string()
        })
        .collect();
    assert_eq!(names, vec!["a", "b", "c"]);
    let windows: Vec<ExecutionWindow> = ids
        .iter()
        .map(|id| {
            setup
                .tools
                .fact(id)
                .unwrap()
                .unwrap()
                .execution()
                .unwrap()
                .clone()
        })
        .collect();
    let latest_start = windows.iter().map(|w| w.started_at()).max().unwrap();
    let earliest_end = windows.iter().map(|w| w.ended_at()).min().unwrap();
    assert!(latest_start < earliest_end, "三次执行应有重叠");
}

#[test]
fn f08_s2_exclusive_calls_do_not_overlap() {
    let source = LocalTools::new();
    for name in ["w1", "w2"] {
        source
            .register(
                Tool::new(name, write_schema())
                    .exclusive_group("file-write")
                    .execute(|_, _| {
                        std::thread::sleep(Duration::from_millis(20));
                        Ok(RawResult::text("ok"))
                    }),
            )
            .unwrap();
    }
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let a = offer.call("w1", json!({"path": "a"}));
    let b = offer.call("w2", json!({"path": "b"}));
    let out_a = block_on(a);
    let out_b = block_on(b);
    let fact_a = setup.tools.fact(out_a.call_id()).unwrap().unwrap();
    let fact_b = setup.tools.fact(out_b.call_id()).unwrap().unwrap();
    let end_a = fact_a.execution().unwrap().ended_at();
    let start_b = fact_b.execution().unwrap().started_at();
    assert!(
        start_b >= end_a,
        "第二个互斥调用不得早于第一个结算开始：start_b={start_b:?} end_a={end_a:?}"
    );
}

#[test]
fn f08_s3_waiting_only_second_keeps_first_running() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", Some("file-write"));
    source.register(tool).unwrap();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let a = offer.call("write_file", json!({"path": "a"}));
    let a_id = a.call_id().clone();
    wait_phase(&setup.tools, &a_id, Phase::Executing);
    let b = offer.call("write_file", json!({"path": "b"}));
    let b_id = b.call_id().clone();
    wait_phase(&setup.tools, &b_id, Phase::AwaitingExclusive);
    let gate = blocking.gate.clone();
    let opener = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        gate.open();
    });
    let out_b = block_on(b);
    let out_a = block_on(a);
    opener.join().unwrap();
    assert!(matches!(out_b.state(), State::Succeeded { .. }));
    assert!(matches!(out_a.state(), State::Succeeded { .. }));
    assert_eq!(
        setup.tools.fact(&a_id).unwrap().unwrap().terminal(),
        Some(Terminal::Succeeded)
    );
}

#[test]
fn f08_s4_nested_call_same_exclusive_group_rejected() {
    let source = LocalTools::new();
    let child_out: Arc<Mutex<Option<State>>> = Arc::new(Mutex::new(None));
    let co = child_out.clone();
    source
        .register(
            Tool::new("write_file", write_schema())
                .exclusive_group("file-write")
                .execute(move |_args, ctx| {
                    let child = ctx.call("write_file", json!({"path": "nested"}));
                    *co.lock().unwrap() = Some(child.state().clone());
                    Ok(RawResult::text("parent done"))
                }),
        )
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("write_file", json!({"path": "a"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let child = child_out.lock().unwrap().clone().expect("子调用已发生");
    match child {
        State::Rejected(r) => assert_eq!(r.kind(), RejectionKind::NotAdmitted),
        other => panic!("子调用应因互斥冲突被拒绝：{other:?}"),
    }
}

// ---------------------------------------------------------------- F09

#[test]
fn f09_s1_cancel_never_returning_tool() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("bash", None);
    source.register(tool).unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("bash", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    handle.cancel();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Cancelled { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Cancelled));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
    blocking.gate.open();
}

#[test]
fn f09_s2_cancel_while_awaiting_approval() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", None);
    source.register(tool).unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = TestAdjudicator::new(
        |_, _| Decision::require_approval(),
        move |_, _| {
            g.wait();
            Approval::approve()
        },
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let handle = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingApproval);
    handle.cancel();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Aborted { .. }));
    gate.open();
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 0);
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Aborted));
}

#[test]
fn f09_s3_cancel_while_awaiting_exclusive() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", Some("file-write"));
    source.register(tool).unwrap();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let a = offer.call("write_file", json!({"path": "a"}));
    wait_phase(&setup.tools, a.call_id(), Phase::Executing);
    let b = offer.call("write_file", json!({"path": "b"}));
    let b_id = b.call_id().clone();
    wait_phase(&setup.tools, &b_id, Phase::AwaitingExclusive);
    b.cancel();
    let out_b = block_on(b);
    assert!(matches!(out_b.state(), State::Aborted { .. }));
    blocking.gate.open();
    let _ = block_on(a);
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
}

#[test]
fn f09_s4_cancel_while_awaiting_admission() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = TestAdjudicator::new(
        move |_, _| {
            g.wait();
            Decision::allow()
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingAdmission);
    handle.cancel();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Aborted { .. }));
    gate.open();
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 0);
}

#[test]
fn f09_s5_cancel_while_awaiting_rewrite() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("原文"))))
        .unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let rewriter = TestRewriter::new(move |_, _| {
        g.wait();
        Rewrite::replace(ModelContent::new("改写"))
    });
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingRewrite);
    handle.cancel();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Cancelled { .. }));
    gate.open();
    std::thread::sleep(Duration::from_millis(20));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Cancelled));
    // 改写方之后返回也不改变结果
    let again = block_on(setup.tools.offer().call("read", json!({"path": "y"})));
    assert!(matches!(again.state(), State::Succeeded { .. }));
}

#[test]
fn f09_s6_partials_then_cancel() {
    let source = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let partial_sent = Arc::new(Gate::new());
    let p = partial_sent.clone();
    source
        .register(Tool::new("read", read_schema()).execute(move |_, ctx| {
            ctx.report_partial(Partial::text("部分1"));
            p.open();
            g.wait();
            Ok(RawResult::text("done"))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    partial_sent.wait();
    handle.cancel();
    let outcome = block_on(handle);
    assert_eq!(outcome.partials().len(), 1);
    assert_eq!(outcome.partials()[0].as_str(), "部分1");
    assert!(matches!(outcome.state(), State::Cancelled { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Cancelled));
    gate.open();
}

#[test]
fn f09_s7_cancel_after_settled_keeps_terminal() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_fact(&setup.tools, &id, |f| f.terminal().is_some());
    handle.cancel();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
}

// ---------------------------------------------------------------- F10

#[test]
fn f10_s1_events_in_order_and_visible_unchanged() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    let kinds = setup.log.kinds_for(&id);
    assert_eq!(kinds.first(), Some(&EventKind::Created));
    assert!(kinds.contains(&EventKind::PhaseChanged(Phase::Executing)));
    assert_eq!(kinds.last(), Some(&EventKind::Settled(Terminal::Succeeded)));
    assert_eq!(outcome.model_visible().text(), "content of x");
    // 没有订阅者时模型可见结果相同
    let (source2, _) = standard_tools();
    let setup2 = assemble(source2, |b| b);
    let outcome2 = block_on(setup2.tools.offer().call("read", json!({"path": "x"})));
    assert_eq!(outcome.model_visible(), outcome2.model_visible());
}

#[test]
fn f10_s2_store_read_error_distinct_from_missing() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    setup.store.set_fail_reads(true);
    let err = setup.tools.fact(&id);
    assert!(err.is_err(), "读取失败应为错误");
    setup.store.set_fail_reads(false);
}

#[test]
fn f10_s3_panicking_sink_isolated() {
    let (source, _counts) = standard_tools();
    let log = Arc::new(EventLog::new());
    let seen_first = Arc::new(AtomicUsize::new(0));
    let sf = seen_first.clone();
    let panicking = FnEventSink(move |_e: &CallEvent| {
        sf.fetch_add(1, Ordering::SeqCst);
        panic!("观察方故障");
    });
    let log_for_builder = log.clone();
    let setup = assemble(source, move |b| b.events(panicking).events(log_for_builder));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let kinds = log.kinds_for(&id);
    assert_eq!(kinds.last(), Some(&EventKind::Settled(Terminal::Succeeded)));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
    assert_eq!(seen_first.load(Ordering::SeqCst), 1);
}

#[test]
fn f10_s4_progress_partial_diagnostic_events() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, ctx| {
            ctx.report_progress("扫描中");
            ctx.report_partial(Partial::text("半成品"));
            ctx.report_diagnostic("诊断信息");
            Ok(RawResult::text("ok"))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let events = setup.log.events();
    let mine: Vec<&CallEvent> = events.iter().filter(|e| e.call_id() == &id).collect();
    assert!(
        mine.iter()
            .any(|e| matches!(e.kind(), EventKind::Progress(m) if m == "扫描中"))
    );
    assert!(
        mine.iter()
            .any(|e| matches!(e.kind(), EventKind::Partial(p) if p.as_str() == "半成品"))
    );
    assert!(
        mine.iter()
            .any(|e| matches!(e.kind(), EventKind::Diagnostic(d) if d.message() == "诊断信息"))
    );
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.diagnostics()[0].message(), "诊断信息");
}

#[test]
fn f10_s5_missing_id_returns_none() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let empty = reopen(source.clone(), Arc::new(MemoryStore::new()));
    assert_eq!(empty.fact(&id).unwrap(), None);
    let failed = reopen(source, setup.store.clone());
    setup.store.set_fail_reads(true);
    assert!(failed.fact(&id).is_err());
    setup.store.set_fail_reads(false);
}

// ---------------------------------------------------------------- F11

#[test]
fn f11_s1_recover_executing_as_unknown() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    let tools2 = reopen(source, setup.store.clone());
    let report = tools2.recover();
    assert_eq!(report.terminalized().len(), 1);
    assert_eq!(report.terminalized()[0].call_id(), &id);
    assert_eq!(report.terminalized()[0].terminal(), Terminal::Unknown);
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
    blocking.gate.open();
    let _ = block_on(handle);
}

#[test]
fn f11_s2_recover_not_started_as_aborted() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("ok"))))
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
    assert_eq!(report.terminalized()[0].terminal(), Terminal::Aborted);
    gate.open();
}

#[test]
fn f11_s3_settled_call_unchanged_and_new_call_works() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let before = setup.tools.fact(&id).unwrap().unwrap();
    let tools2 = reopen(source, setup.store.clone());
    let report = tools2.recover();
    assert!(report.terminalized().is_empty());
    let after = tools2.fact(&id).unwrap().unwrap();
    assert_eq!(before.terminal(), after.terminal());
    assert_eq!(before.state(), after.state());
    let outcome = block_on(tools2.offer().call("read", json!({"path": "y"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
}

#[test]
fn f11_s4_two_processes_ids_do_not_collide() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id1 = handle.call_id().clone();
    let _ = block_on(handle);
    let tools2 = reopen(source, setup.store.clone());
    let _ = tools2.recover();
    let out2 = block_on(tools2.offer().call("read", json!({"path": "y"})));
    assert_ne!(out2.call_id(), &id1);
}

// ---------------------------------------------------------------- F12

#[test]
fn f12_s1_rewrite_success_to_summary() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("完整内容"))))
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| Rewrite::replace(ModelContent::new("摘要")));
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "摘要");
    assert!(!outcome.model_visible().is_error());
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.original_result().unwrap().text_content(), "完整内容");
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
    assert_eq!(fact.rewrite(), Some(&RewriteRecord::Replaced));
}

#[test]
fn f12_s2_rewrite_success_to_reject() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("完整内容"))))
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| Rewrite::reject("内容不允许展示"));
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Rejected(_)));
    assert!(outcome.model_visible().is_error());
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.original_result().unwrap().text_content(), "完整内容");
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
}

#[test]
fn f12_s3_rewrite_success_to_fail() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("完整内容"))))
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| Rewrite::fail("处理失败"));
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "处理失败");
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.original_result().unwrap().text_content(), "完整内容");
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
}

#[test]
fn f12_s4_failure_reason_replaced() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema()).execute(|_, _| Err(ToolFailure::failed("原始失败"))),
        )
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| Rewrite::replace(ModelContent::new("改写后的失败")));
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "改写后的失败");
    assert!(outcome.model_visible().is_error());
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.original_result().unwrap().failure(), Some("原始失败"));
    assert_eq!(fact.terminal(), Some(Terminal::Failed));
}

#[test]
fn f12_s5_rewriter_panic_falls_back_to_original() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("原文"))))
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| panic!("改写方故障"));
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "原文");
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.diagnostics().len(), 1);
    assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
    assert_eq!(fact.rewrite(), Some(&RewriteRecord::RewriterFailed));
}

#[test]
fn f12_s6_structured_and_partials_replaced() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| {
            Ok(RawResult::text("旧文本")
                .with_structured(json!({"old": 1}))
                .with_partials(vec![Partial::text("旧部分")]))
        }))
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| {
        Rewrite::replace(
            ModelContent::new("新文本")
                .with_structured(json!({"new": 2}))
                .with_partials(vec![Partial::text("新部分")]),
        )
    });
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    let visible = outcome.model_visible();
    assert_eq!(visible.text(), "新文本");
    assert_eq!(visible.structured(), Some(&json!({"new": 2})));
    assert_eq!(visible.partials().len(), 1);
    assert_eq!(visible.partials()[0].as_str(), "新部分");
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    let raw = fact.original_result().unwrap();
    assert_eq!(raw.structured(), Some(&json!({"old": 1})));
    assert_eq!(raw.partials()[0].as_str(), "旧部分");
}

// ---------------------------------------------------------------- F13

#[test]
fn f13_s1_revised_args_recorded_and_executed() {
    let source = LocalTools::new();
    let seen_args: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let sa = seen_args.clone();
    source
        .register(Tool::new("read", read_schema()).execute(move |args, _| {
            sa.lock().unwrap().push(args.clone());
            Ok(RawResult::text("ok"))
        }))
        .unwrap();
    let adjudicator = Arc::new(TestAdjudicator::new(
        |call, _| {
            if call.tool_name() == "read" {
                Decision::allow().with_args(json!({"path": "b"}))
            } else {
                Decision::allow()
            }
        },
        |_, _| Approval::approve(),
    ));
    let adj = adjudicator.clone();
    let setup = assemble(source, move |b| b.adjudicator(adj));
    let handle = setup.tools.offer().call("read", json!({"path": "a"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(seen_args.lock().unwrap()[0], json!({"path": "b"}));
    let seen = adjudicator.seen();
    assert_eq!(
        seen[0],
        (id.clone(), "read".to_string(), json!({"path": "a"}))
    );
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.original_args(), &json!({"path": "a"}));
    assert_eq!(fact.final_args(), Some(&json!({"path": "b"})));
}

#[test]
fn f13_s2_revised_args_invalid_rejected() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let adjudicator = TestAdjudicator::new(
        |_, _| Decision::allow().with_args(json!({"path": 123})),
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "a"})));
    match outcome.state() {
        State::Rejected(r) => {
            assert_eq!(r.kind(), RejectionKind::InvalidArguments);
            assert!(r.errors().iter().any(|e| e.path() == "path"));
        }
        other => panic!("应为参数拒绝：{other:?}"),
    }
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 0);
    blocking.gate.open();
}

#[test]
fn f13_s3_revised_args_then_policy_rejects() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let adjudicator = TestAdjudicator::new(
        |call, _| {
            if call.args() == &json!({"path": "a"}) {
                Decision::allow().with_args(json!({"path": "b"}))
            } else {
                Decision::reject("b 不允许")
            }
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "a"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::NotAdmitted));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 0);
    blocking.gate.open();
}

#[test]
fn f13_s4_same_revision_ignored() {
    let source = LocalTools::new();
    let seen_args: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let sa = seen_args.clone();
    source
        .register(Tool::new("read", read_schema()).execute(move |args, _| {
            sa.lock().unwrap().push(args.clone());
            Ok(RawResult::text("ok"))
        }))
        .unwrap();
    let adjudicator = TestAdjudicator::new(
        |_, _| Decision::allow().with_args(json!({"path": "a"})),
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, |b| b.adjudicator(adjudicator));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "a"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(seen_args.lock().unwrap()[0], json!({"path": "a"}));
}
