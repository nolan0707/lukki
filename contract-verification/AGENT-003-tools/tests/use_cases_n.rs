//! 场景用例 N01—N03：使用方代码按设计第 2 节原样写成，场景编号对应需求基线第 12 版。

mod common;

use common::*;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

// ---------------------------------------------------------------- N01

#[test]
fn n01_s1_add_source_echo_without_caller_change() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    let new_source = OtherProvider::new();
    new_source
        .register(Tool::new("echo", read_schema()).execute(|args, _| {
            Ok(RawResult::text(format!(
                "echo {}",
                args["path"].as_str().unwrap_or("")
            )))
        }))
        .unwrap();
    setup.tools.add_source(new_source);
    let offer = setup.tools.offer();
    let outcome = block_on(offer.call("echo", json!({"path": "hi"})));
    assert_eq!(outcome.model_visible().text(), "echo hi");
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
}

#[test]
fn n01_s2_new_source_same_name_front_wins() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("old"))))
        .unwrap();
    let setup = assemble(source, |b| b);
    let old_offer = setup.tools.offer();
    let new_source = OtherProvider::new();
    let new_schema = json!({
        "type": "object",
        "properties": {"q": {"type": "string"}},
        "required": ["q"]
    });
    new_source
        .register(
            Tool::new("read", new_schema.clone())
                .execute(|args, _| Ok(RawResult::text(format!("new {}", args["q"])))),
        )
        .unwrap();
    setup.tools.add_source(new_source);
    let new_offer = setup.tools.offer();
    assert_eq!(
        new_offer.declaration("read").unwrap().input_schema(),
        &new_schema
    );
    // 从旧工具组提交：声明已变化
    let old_out = block_on(old_offer.call("read", json!({"path": "x"})));
    assert_eq!(
        rejected_kind(&old_out),
        Some(RejectionKind::DeclarationChanged)
    );
    // 从新工具组提交：按新声明执行
    let new_out = block_on(new_offer.call("read", json!({"q": "x"})));
    assert_eq!(new_out.model_visible().text(), "new \"x\"");
    assert!(matches!(new_out.state(), State::Succeeded { .. }));
}

fn scenario_facts(
    source: impl ToolSource + Clone + 'static,
) -> Vec<(String, String, String, String)> {
    let setup = assemble(source, |b| b);
    let offer = setup.tools.offer();
    let mut out = Vec::new();
    let outcomes = vec![
        block_on(offer.call("read", json!({"path": "x"}))),
        block_on(offer.call("read", json!({"path": 42}))),
        block_on(offer.call("missing", json!({}))),
        block_on(offer.call("flaky", json!({"path": "x"}))),
        block_on(offer.call("slow", json!({"path": "x"}))),
    ];
    for o in outcomes {
        let fact = setup.tools.fact(o.call_id()).unwrap().unwrap();
        out.push((
            fact.tool_name().to_string(),
            format!("{:?}", fact.terminal()),
            format!("{:?}", rejected_kind(&o)),
            o.model_visible().text().to_string(),
        ));
    }
    out
}

fn scenario_source() -> (LocalTools, Arc<OtherProvider>) {
    let local = LocalTools::new();
    let other = Arc::new(OtherProvider::new());
    for (register, is_other) in [(true, false), (false, false)] {
        let _ = (register, is_other);
    }
    let read = || {
        Tool::new("read", read_schema()).execute(|args, _| {
            Ok(RawResult::text(format!(
                "content of {}",
                args["path"].as_str().unwrap_or("")
            )))
        })
    };
    local.register(read()).unwrap();
    other.register(read()).unwrap();
    let flaky =
        || Tool::new("flaky", read_schema()).execute(|_, _| Err(ToolFailure::unknown("断线")));
    local.register(flaky()).unwrap();
    other.register(flaky()).unwrap();
    let slow = || Tool::new("slow", read_schema()).execute(|_, _| Ok(RawResult::text("late")));
    local.register(slow()).unwrap();
    other.register(slow()).unwrap();
    (local, other)
}

#[test]
fn n01_s3_other_provider_same_behavior_as_local() {
    let (local, other) = scenario_source();
    let a = scenario_facts(local);
    let b = scenario_facts(other);
    assert_eq!(a, b);
    // 具体语义：成功、参数拒绝、不在组内、未知
    assert!(a[0].1.contains("Succeeded"));
    assert!(a[1].2.contains("InvalidArguments"));
    assert!(a[2].2.contains("NotInGroup"));
    assert!(a[3].1.contains("Unknown"));
}

#[test]
fn n01_s4_recover_other_provider_legacy_call() {
    let provider = Arc::new(OtherProvider::new());
    let (tool, blocking) = blocking_tool("read", None);
    provider.register(tool).unwrap();
    let setup = assemble(provider.clone(), |b| b);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    let tools2 = reopen(provider, setup.store.clone());
    let report = tools2.recover();
    assert_eq!(report.terminalized().len(), 1);
    assert_eq!(report.terminalized()[0].terminal(), Terminal::Unknown);
    assert_eq!(
        tools2.fact(&id).unwrap().unwrap().terminal(),
        Some(Terminal::Unknown)
    );
    blocking.gate.open();
    let _ = block_on(handle);
}

// ---------------------------------------------------------------- N02

fn timeout_setup(
    source: impl ToolSource + 'static,
    adjudicator: Option<Arc<TestAdjudicator>>,
    rewriter: Option<Arc<TestRewriter>>,
) -> Setup {
    assemble(source, move |b| {
        let mut b = b.call_timeout(Duration::from_millis(100));
        if let Some(a) = adjudicator {
            b = b.adjudicator(a);
        }
        if let Some(r) = rewriter {
            b = b.result_rewriter(r);
        }
        b
    })
}

fn assert_timed_out(outcome: &Outcome) {
    match outcome.state() {
        State::Failed { reason } => assert!(reason.contains("超时"), "原因应说明超时：{reason}"),
        other => panic!("应为超时失败：{other:?}"),
    }
}

#[test]
fn n02_s1_timeout_during_execution() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("bash", None);
    source.register(tool).unwrap();
    let setup = timeout_setup(source, None, None);
    let handle = setup.tools.offer().call("bash", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::Executing);
    setup.timer.fire_all();
    let outcome = block_on(handle);
    assert_timed_out(&outcome);
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Failed));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
    blocking.gate.open();
}

#[test]
fn n02_s2_timeout_while_awaiting_approval() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", None);
    source.register(tool).unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = Arc::new(TestAdjudicator::new(
        |_, _| Decision::require_approval(),
        move |_, _| {
            g.wait();
            Approval::approve()
        },
    ));
    let setup = timeout_setup(source, Some(adjudicator), None);
    let handle = setup.tools.offer().call("write_file", json!({"path": "a"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingApproval);
    setup.timer.fire_all();
    let outcome = block_on(handle);
    assert_timed_out(&outcome);
    gate.open();
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 0);
}

#[test]
fn n02_s3_timeout_while_awaiting_admission() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("read", None);
    source.register(tool).unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let adjudicator = Arc::new(TestAdjudicator::new(
        move |_, _| {
            g.wait();
            Decision::allow()
        },
        |_, _| Approval::approve(),
    ));
    let setup = timeout_setup(source, Some(adjudicator), None);
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingAdmission);
    setup.timer.fire_all();
    let outcome = block_on(handle);
    assert_timed_out(&outcome);
    gate.open();
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 0);
}

#[test]
fn n02_s4_timeout_while_awaiting_exclusive() {
    let source = LocalTools::new();
    let (tool, blocking) = blocking_tool("write_file", Some("file-write"));
    source.register(tool).unwrap();
    let setup = timeout_setup(source, None, None);
    let offer = setup.tools.offer();
    let first = offer.call("write_file", json!({"path": "a"}));
    let first_id = first.call_id().clone();
    wait_phase(&setup.tools, &first_id, Phase::Executing);
    let second = offer.call("write_file", json!({"path": "b"}));
    let second_id = second.call_id().clone();
    wait_phase(&setup.tools, &second_id, Phase::AwaitingExclusive);
    setup.timer.fire_last();
    let out_second = block_on(second);
    assert_timed_out(&out_second);
    blocking.gate.open();
    let out_first = block_on(first);
    assert!(matches!(out_first.state(), State::Succeeded { .. }));
    assert_eq!(blocking.entered.load(Ordering::SeqCst), 1);
}

#[test]
fn n02_s5_timeout_while_awaiting_rewrite() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| Ok(RawResult::text("原文"))))
        .unwrap();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    let rewriter = Arc::new(TestRewriter::new(move |_, _| {
        g.wait();
        Rewrite::replace(ModelContent::new("改写"))
    }));
    let setup = timeout_setup(source, None, Some(rewriter));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    wait_phase(&setup.tools, &id, Phase::AwaitingRewrite);
    setup.timer.fire_all();
    let outcome = block_on(handle);
    assert_timed_out(&outcome);
    gate.open();
    std::thread::sleep(Duration::from_millis(20));
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(fact.terminal(), Some(Terminal::Failed));
}

#[test]
fn n02_s6_output_limit_text() {
    let source = LocalTools::new();
    source
        .register(
            Tool::new("read", read_schema())
                .execute(|_, _| Ok(RawResult::text("0123456789abcdef"))),
        )
        .unwrap();
    let setup = assemble(source.clone(), |b| b.output_limit(10));
    let handle = setup.tools.offer().call("read", json!({"path": "x"}));
    let id = handle.call_id().clone();
    let outcome = block_on(handle);
    let visible = outcome.model_visible();
    assert_eq!(visible.text(), "0123456789");
    assert!(visible.truncated());
    match outcome.state() {
        State::Succeeded { content } => assert!(content.truncated()),
        other => panic!("应为成功：{other:?}"),
    }
    let fact = setup.tools.fact(&id).unwrap().unwrap();
    assert_eq!(
        fact.original_result().unwrap().text_content(),
        "0123456789abcdef"
    );
    // 上限之内的调用不截断
    let setup2 = assemble(source, |b| b.output_limit(64));
    let outcome2 = block_on(setup2.tools.offer().call("read", json!({"path": "x"})));
    assert_eq!(outcome2.model_visible().text(), "0123456789abcdef");
    assert!(!outcome2.model_visible().truncated());
}

#[test]
fn n02_s7_output_limit_structured_and_partials() {
    let source = LocalTools::new();
    source
        .register(Tool::new("read", read_schema()).execute(|_, _| {
            Ok(RawResult::text("ok")
                .with_structured(json!({"key": "一个很长的结构化值"}))
                .with_partials(vec![Partial::text("0123456789abcdef")]))
        }))
        .unwrap();
    let setup = assemble(source, |b| b.output_limit(8));
    let outcome = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    let visible = outcome.model_visible();
    assert!(visible.truncated());
    let structured = visible.structured().expect("结构化数据存在");
    let s = structured.as_str().expect("截断后的结构化数据为字符串");
    assert!(s.len() <= 8);
    assert!(visible.partials()[0].as_str().len() <= 8);
}

// ---------------------------------------------------------------- N03

#[test]
fn n03_s1_same_caller_code_two_providers() {
    let (local, other) = scenario_source();
    let a = scenario_facts(local);
    let b = scenario_facts(other);
    assert_eq!(a, b);
}

#[test]
fn n03_s2_nested_child_independent_fact_and_result() {
    let source = LocalTools::new();
    let child_id: Arc<std::sync::Mutex<Option<CallId>>> = Arc::new(std::sync::Mutex::new(None));
    let cid = child_id.clone();
    source
        .register(Tool::new("read", read_schema()).execute(|args, _| {
            Ok(RawResult::text(format!(
                "content of {}",
                args["path"].as_str().unwrap_or("")
            )))
        }))
        .unwrap();
    source
        .register(Tool::new("outer", read_schema()).execute(move |args, ctx| {
            let child = ctx.call("read", json!({"path": args["path"]}));
            *cid.lock().unwrap() = Some(child.call_id().clone());
            match child.state() {
                State::Succeeded { content } => Ok(RawResult::text(content.text())),
                _ => Err(ToolFailure::failed("子调用未成功")),
            }
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(
        setup
            .tools
            .offer()
            .call("outer", json!({"path": "README.md"})),
    );
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    assert_eq!(outcome.model_visible().text(), "content of README.md");
    let child = child_id.lock().unwrap().clone().expect("子调用已发生");
    assert_ne!(&child, outcome.call_id());
    let parent_fact = setup.tools.fact(outcome.call_id()).unwrap().unwrap();
    let child_fact = setup.tools.fact(&child).unwrap().unwrap();
    assert_eq!(parent_fact.tool_name(), "outer");
    assert_eq!(child_fact.tool_name(), "read");
    assert_eq!(child_fact.terminal(), Some(Terminal::Succeeded));
}

#[test]
fn n03_s3_programmatic_and_model_caller_same_results_and_cancel() {
    let (source, _counts) = standard_tools();
    let setup = assemble(source, |b| b);
    // 程序化调用发起方：直接等待
    let programmatic = block_on(setup.tools.offer().call("read", json!({"path": "x"})));
    // 模型编排调用发起方：经 call_many 批量提交后按序取结果
    let batch = setup
        .tools
        .offer()
        .call_many(vec![("read".to_string(), json!({"path": "x"}))]);
    let model = block_on(batch.outcomes()).remove(0);
    assert_eq!(programmatic.state(), model.state());
    assert_eq!(programmatic.model_visible(), model.model_visible());
    // 取消语义相同
    let source2 = LocalTools::new();
    let gate = Arc::new(Gate::new());
    let g = gate.clone();
    source2
        .register(Tool::new("slow", read_schema()).execute(move |_, _| {
            g.wait();
            Ok(RawResult::text("late"))
        }))
        .unwrap();
    let setup2 = assemble(source2, |b| b);
    let h1 = setup2.tools.offer().call("slow", json!({"path": "x"}));
    let h2 = setup2.tools.offer().call("slow", json!({"path": "x"}));
    wait_phase(&setup2.tools, h1.call_id(), Phase::Executing);
    wait_phase(&setup2.tools, h2.call_id(), Phase::Executing);
    h1.cancel();
    h2.cancel();
    let o1 = block_on(h1);
    let o2 = block_on(h2);
    assert!(is_cancel_or_abort(&o1));
    assert!(is_cancel_or_abort(&o2));
    assert_eq!(
        setup2.tools.fact(o1.call_id()).unwrap().unwrap().terminal(),
        setup2.tools.fact(o2.call_id()).unwrap().unwrap().terminal()
    );
    gate.open();
}

#[test]
fn n03_s4_cancel_child_from_parent_context() {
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
            let child_outcome = child.wait();
            *cs.lock().unwrap() = Some(child_outcome.state().clone());
            Ok(RawResult::text(format!("{:?}", child_outcome.state())))
        }))
        .unwrap();
    let setup = assemble(source, |b| b);
    let outcome = block_on(setup.tools.offer().call("outer", json!({"path": "x"})));
    assert!(matches!(outcome.state(), State::Succeeded { .. }));
    let state = child_state.lock().unwrap().clone().expect("子调用有终态");
    assert!(matches!(
        state,
        State::Cancelled { .. } | State::Aborted { .. }
    ));
    gate.open();
}
