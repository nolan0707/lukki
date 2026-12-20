//! 探针用例：检查设计契约中容易被实现细节破坏的性质，不替代场景用例。

mod common;

use common::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[test]
fn probe_cancel_after_settle_is_noop() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_fact(&setup.tools, &id, |f| f.terminal().is_some());
    handle.cancel();
    let outcome = block_on(handle.outcome());
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(
        setup.tools.fact(&id).unwrap().unwrap().terminal(),
        Some(Terminal::Succeeded)
    );
}

#[test]
fn probe_rewriter_panic_keeps_raw_result() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema())
                .execute(|_, _| Ok(RawResult::text("原文").with_structured(json!({"a": 1})))),
        )
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| panic!("改写方故障"));
    let setup = assemble(source, |b| b.result_rewriter(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "原文");
    assert_eq!(outcome.model_visible().structured(), Some(&json!({"a": 1})));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.original_result().unwrap().text_content(), "原文");
    assert_eq!(fact.diagnostics().len(), 1);
}

#[test]
fn probe_no_subscriber_same_visible_result() {
    let (source, _counts) = standard_tools();
    let with_events = assemble(source.clone(), |b| b);
    let without_events = {
        let store = Arc::new(MemoryStore::new());
        Tools::builder()
            .source(source)
            .facts(store)
            .timer(Arc::new(ManualTimer::new()))
            .build()
            .unwrap()
    };
    let a = block_on(with_events.tools.offer().call("read", json!({"path": "x"})));
    let b = block_on(without_events.offer().call("read", json!({"path": "x"})));
    assert_eq!(a.model_visible(), b.model_visible());
}

#[test]
fn probe_reader_distinguishes_missing_and_error() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let other = reopen(source, Arc::new(MemoryStore::new()));
    assert_eq!(other.fact(&id).unwrap(), None);
    setup.store.set_fail_reads(true);
    assert!(setup.tools.fact(&id).is_err());
    setup.store.set_fail_reads(false);
    assert!(setup.tools.fact(&id).unwrap().is_some());
}

#[test]
fn probe_recover_does_not_reexecute() {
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
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
    blocking.gate.open();
    let _ = block_on(handle);
}

#[test]
fn probe_truncation_keeps_raw_result() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| {
            Ok(RawResult::text("0123456789abcdef")
                .with_partials(vec![Partial::text("0123456789abcdef")]))
        }))
        .unwrap();
    let setup = assemble(source, |b| b.output_limit(4));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    assert_eq!(outcome.model_visible().text(), "0123");
    assert!(outcome.model_visible().truncated());
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    let raw = fact.original_result().unwrap();
    assert_eq!(raw.text_content(), "0123456789abcdef");
    assert_eq!(raw.partials()[0].as_str(), "0123456789abcdef");
}

#[test]
fn probe_sink_panic_does_not_starve_other_sinks() {
    let (source, _counts) = standard_tools();
    let log = Arc::new(EventLog::new());
    let first = Arc::new(AtomicUsize::new(0));
    let f = first.clone();
    let panicking = FnEventSink(move |_e: &CallEvent| {
        f.fetch_add(1, Ordering::SeqCst);
        panic!("故障");
    });
    let log_for_builder = log.clone();
    let setup = assemble(source, move |b| b.events(panicking).events(log_for_builder));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    assert_eq!(first.load(Ordering::SeqCst), 1);
    assert!(
        log.kinds_for(&id)
            .iter()
            .any(|k| matches!(k, EventKind::Settled(Terminal::Succeeded)))
    );
}

#[test]
fn probe_exclusive_waiters_fifo() {
    let source = LocalTools::new();
    let order: Arc<std::sync::Mutex<Vec<String>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    for name in ["w1", "w2", "w3"] {
        let o = order.clone();
        let tool_name = name.to_string();
        source
            .register(
                Tool::new(name, write_schema())
                    .exclusive_group("file-write")
                    .execute(move |_, _| {
                        o.lock().unwrap().push(tool_name.clone());
                        Ok(RawResult::text("ok"))
                    }),
            )
            .unwrap();
    }
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let a = offer.call("w1", json!({"path": "a"}));
    let b = offer.call("w2", json!({"path": "b"}));
    let c = offer.call("w3", json!({"path": "c"}));
    let _ = block_on(a);
    let _ = block_on(b);
    let _ = block_on(c);
    assert_eq!(*order.lock().unwrap(), vec!["w1", "w2", "w3"]);
}

#[test]
fn probe_nested_child_cancel_visible_in_parent() {
    let source = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let started = Arc::new(Gate::new());
    let st = started.clone();
    source
        .register(Tool::new("slow", read_schema()).execute(move |_, _| {
            st.open();
            g.wait();
            Ok(RawResult::text("late"))
        }))
        .unwrap();
    let child_state: Arc<std::sync::Mutex<Option<State>>> = Arc::new(std::sync::Mutex::new(None));
    let cs = child_state.clone();
    source
        .register(Tool::new("outer", read_schema()).execute(move |_, ctx| {
            let child = ctx.start_call("slow", json!({"path": "slow"}));
            started.wait();
            child.cancel();
            let out = child.wait();
            *cs.lock().unwrap() = Some(out.state().clone());
            Ok(RawResult::text("parent"))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("outer", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert!(matches!(
        child_state.lock().unwrap().clone(),
        Some(State::Cancelled { .. } | State::Aborted { .. })
    ));
    gate.open();
}

#[test]
fn probe_outcome_future_drivable() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let handle = offer.call("read", json!({"path": "x"}));
    let outcome = block_on(handle.outcome());
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let batch = offer.call_many(vec![("read".to_string(), json!({"path": "y"}))]);
    let outcomes = block_on(batch.outcomes());
    assert_eq!(outcomes.len(), 1);
}

#[test]
fn probe_fact_state_matches_outcome() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    for (name, args) in [
        ("read", json!({"path": "x"})),
        ("read", json!({})),
        ("missing", json!({})),
    ] {
        let outcome = block_on(offer.call(name, args));
        let fact = setup.tools.fact(outcome.call_id()).unwrap().unwrap();
        assert_eq!(fact.state(), Some(outcome.state()));
        assert_eq!(fact.call_id(), outcome.call_id());
    }
}

#[test]
fn probe_build_errors() {
    let (source, _counts) = standard_tools();
    let no_source = Tools::builder().facts(Arc::new(MemoryStore::new())).build();
    assert!(matches!(no_source, Err(BuildError::NoSource)));
    let no_facts = Tools::builder().source(source.clone()).build();
    assert!(matches!(no_facts, Err(BuildError::NoFacts)));
    let zero_timeout = Tools::builder()
        .source(source.clone())
        .facts(Arc::new(MemoryStore::new()))
        .call_timeout(Duration::ZERO)
        .build();
    assert!(matches!(zero_timeout, Err(BuildError::ZeroCallTimeout)));
    let zero_limit = Tools::builder()
        .source(source)
        .facts(Arc::new(MemoryStore::new()))
        .output_limit(0)
        .build();
    assert!(matches!(zero_limit, Err(BuildError::ZeroOutputLimit)));
}

// ---------------------------------------------------------------- 审查补充的探针

use std::time::Instant;

#[test]
fn probe_revision_limit_rejects_second_different_rewrite() {
    let (source, _counts) = standard_tools();
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let adjudicator = TestAdjudicator::new(
        move |_, _| {
            let n = c.fetch_add(1, Ordering::SeqCst);
            match n {
                0 => Decision::allow().with_args(json!({"path": "a"})),
                _ => Decision::allow().with_args(json!({"path": "b"})),
            }
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, move |b| b.adjudicator(adjudicator));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::RevisionLimit));
}

#[test]
fn probe_same_value_rewrite_is_ignored() {
    let (source, _counts) = standard_tools();
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let adjudicator = TestAdjudicator::new(
        move |_, _| {
            c.fetch_add(1, Ordering::SeqCst);
            Decision::allow().with_args(json!({"path": "x"}))
        },
        |_, _| Approval::approve(),
    );
    let setup = assemble(source, move |b| b.adjudicator(adjudicator));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

struct PanicAdjudicator {
    mode: u8,
}

impl Adjudicator for PanicAdjudicator {
    fn policy_version(&self) -> PolicyVersion {
        if self.mode == 2 {
            panic!("版本故障");
        }
        PolicyVersion::new(1)
    }
    fn decide(&self, _call: &CallView) -> Decision {
        if self.mode == 0 {
            panic!("裁决故障");
        }
        Decision::require_approval()
    }
    fn approve(&self, _request: &ApprovalRequest) -> Approval {
        if self.mode == 1 {
            panic!("审批故障");
        }
        Approval::approve()
    }
}

#[test]
fn probe_adjudicator_panics_settle_failed_with_diagnostic() {
    for mode in 0..3u8 {
        let (source, counts) = standard_tools();
        let setup = assemble(source, move |b| b.adjudicator(PanicAdjudicator { mode }));
        let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
        assert!(
            matches!(outcome.state(), State::Failed { .. }),
            "mode {mode}"
        );
        let fact = setup.tools.fact(outcome.call_id()).unwrap().unwrap();
        assert_eq!(fact.terminal(), Some(Terminal::Failed));
        assert!(!fact.diagnostics().is_empty(), "mode {mode}");
        assert_eq!(counts.get("read"), 0);
    }
}

#[test]
fn probe_executor_panic_is_unknown() {
    let source = LocalTools::new();
    source
        .register(Tool::new("boom", read_schema()).execute(|_, _| panic!("执行故障")))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("boom", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Unknown { .. }));
    let fact = setup.tools.fact(outcome.call_id()).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Unknown));
}

#[test]
fn probe_empty_batch_returns_empty() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let outcomes = block_on(setup.tools.offer().call_many(Vec::new()).outcomes());
    assert!(outcomes.is_empty());
}

#[test]
fn probe_approval_deny_is_rejected() {
    let (source, counts) = standard_tools();
    let adjudicator = TestAdjudicator::new(
        |_, _| Decision::require_approval(),
        |_, _| Approval::deny("不批准"),
    );
    let setup = assemble(source, move |b| b.adjudicator(adjudicator));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::NotAdmitted));
    assert_eq!(counts.get("read"), 0);
}

#[test]
fn probe_failed_reason_not_truncated() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema())
                .execute(|_, _| Err(ToolFailure::failed("0123456789abcdef"))),
        )
        .unwrap();
    let setup = assemble(source, |b| b.output_limit(4));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    match outcome.state() {
        State::Failed { reason } => assert_eq!(reason, "0123456789abcdef"),
        other => panic!("期望失败，得到 {other:?}"),
    }
    assert_eq!(outcome.model_visible().text(), "0123456789abcdef");
}

#[test]
fn probe_recover_read_failure_reports_diagnostic() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    setup.store.set_fail_reads(true);
    let report = setup.tools.recover();
    assert!(report.terminalized().is_empty());
    assert_eq!(report.diagnostics().len(), 1);
}

#[test]
fn probe_defaults_keep_original_and_system_timer() {
    let (source, counts) = standard_tools();
    let store = Arc::new(MemoryStore::new());
    let tools = Tools::builder()
        .source(source)
        .facts(store)
        .build()
        .unwrap();
    let outcome = block_on(tools.offer().call("read", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let fact = tools.fact(outcome.call_id()).unwrap().unwrap();
    assert_eq!(fact.rewrite(), Some(&RewriteRecord::Kept));
    assert_eq!(counts.get("read"), 1);

    let source2 = LocalTools::new();
    let (tool, _blocking) = blocking_tool("read", None);
    source2.register(tool).unwrap();
    let store2 = Arc::new(MemoryStore::new());
    let tools2 = Tools::builder()
        .source(source2)
        .facts(store2)
        .call_timeout(Duration::from_millis(50))
        .build()
        .unwrap();
    let started = Instant::now();
    let outcome2 = block_on(tools2.offer().call("read", json!({"path": "x"})));
    assert!(matches!(outcome2.state(), State::Failed { .. }));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn probe_failed_result_rewritten_to_reject_keeps_failed_terminal() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema()).execute(|_, _| Err(ToolFailure::failed("原始失败"))),
        )
        .unwrap();
    let rewriter = TestRewriter::new(|_, _| Rewrite::reject("改写拒绝"));
    let setup = assemble(source, move |b| b.result_rewriter(rewriter));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    assert_eq!(
        rejected_kind(&outcome),
        Some(RejectionKind::RewriterRejected)
    );
    let fact = setup.tools.fact(outcome.call_id()).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Failed));
}

#[test]
fn probe_parent_settle_cancels_unsettled_child() {
    let source = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    source
        .register(Tool::new("slow", read_schema()).execute(move |_, _| {
            g.wait();
            Ok(RawResult::text("late"))
        }))
        .unwrap();
    let child_handle: Arc<std::sync::Mutex<Option<CallHandle>>> =
        Arc::new(std::sync::Mutex::new(None));
    let ch = child_handle.clone();
    source
        .register(Tool::new("outer", read_schema()).execute(move |_, ctx| {
            let child = ctx.start_call("slow", json!({"path": "slow"}));
            *ch.lock().unwrap() = Some(child);
            Ok(RawResult::text("parent"))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("outer", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let child = child_handle.lock().unwrap().take().unwrap();
    let child_id = child.call_id().clone();
    let child_outcome = child.wait();
    assert!(
        matches!(
            child_outcome.state(),
            State::Cancelled { .. } | State::Aborted { .. }
        ),
        "{:?}",
        child_outcome.state()
    );
    let fact = setup.tools.fact(&child_id).unwrap().unwrap();
    let expected = match child_outcome.state() {
        State::Cancelled { .. } => Terminal::Cancelled,
        State::Aborted { .. } => Terminal::Aborted,
        other => panic!("期望取消或中止，得到 {other:?}"),
    };
    assert_eq!(fact.terminal(), Some(expected));
    gate.open();
}

struct DeletableSource {
    inner: LocalTools,
    gone: Arc<std::sync::atomic::AtomicBool>,
}

impl ToolSource for DeletableSource {
    fn declarations(&self) -> Vec<Declaration> {
        if self.gone.load(Ordering::SeqCst) {
            Vec::new()
        } else {
            self.inner.declarations()
        }
    }
    fn lookup(&self, name: &str) -> ToolLookup {
        if self.gone.load(Ordering::SeqCst) {
            ToolLookup::NotFound
        } else {
            self.inner.lookup(name)
        }
    }
}

#[test]
fn probe_source_deleted_after_offer_is_not_in_group() {
    let inner = LocalTools::new();
    inner
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("x"))))
        .unwrap();
    let gone = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let source = DeletableSource {
        inner,
        gone: gone.clone(),
    };
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    gone.store(true, Ordering::SeqCst);
    let outcome = block_on(offer.call("read", json!({"path": "x"})));
    assert_eq!(rejected_kind(&outcome), Some(RejectionKind::NotInGroup));
}

#[test]
fn probe_recover_avoids_read_ids() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let _ = block_on(handle);
    let tools2 = reopen(source, setup.store.clone());
    let report = tools2.recover();
    assert!(report.terminalized().is_empty());
    let again = tools2.offer().call("read", json!({"path": "y"}));
    assert_ne!(again.call_id(), &id);
}

#[test]
fn probe_child_started_after_parent_settled_is_aborted() {
    let (source, counts) = standard_tools();
    let saved: Arc<std::sync::Mutex<Option<ExecutionContext>>> =
        Arc::new(std::sync::Mutex::new(None));
    let sv = saved.clone();
    source
        .register(Tool::new("outer", read_schema()).execute(move |_, ctx| {
            *sv.lock().unwrap() = Some(ctx.clone());
            Ok(RawResult::text("parent"))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("outer", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let ctx = saved.lock().unwrap().take().unwrap();
    let child = ctx.call("read", json!({"path": "late"}));
    assert!(
        matches!(child.state(), State::Aborted { .. }),
        "{:?}",
        child.state()
    );
    assert_eq!(counts.get("read"), 0);
}
