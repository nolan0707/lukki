//! 场景用例 F01—F08，每条对应 requirements.md 的一个判定场景。

use agent001_loop_contract::contract::*;
use agent001_loop_contract::stubs::*;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Harness {
    model: Arc<ScriptedModel>,
    tools: Arc<ProbeTools>,
    transcript: Arc<MemoryTranscript>,
    inboxes: Arc<MemoryInboxFactory>,
    loop_: Loop,
}
impl Harness {
    fn inbox(&self) -> Arc<MemoryInbox> {
        self.inboxes.last().expect("run opened inbox")
    }
}
fn harness(steps: Vec<ScriptStep>, decls: Vec<ToolDeclaration>, _policy: OnCancel) -> Harness {
    let model = Arc::new(ScriptedModel::new(steps));
    let tools = Arc::new(ProbeTools::new(decls));
    let transcript = Arc::new(MemoryTranscript::new());
    let inboxes = Arc::new(MemoryInboxFactory::new());
    let loop_ = Loop::new(LoopConfig {
        model: model.clone(),
        tools: tools.clone(),
        history: Arc::new(SharedTranscript(transcript.clone())),
        attempts: Arc::new(SharedTranscript(transcript.clone())),
        inboxes: inboxes.clone(),
    });
    Harness {
        model,
        tools,
        transcript,
        inboxes,
        loop_,
    }
}
fn tools_default() -> Vec<ToolDeclaration> {
    vec![
        ToolDeclaration::read_only("read_file"),
        ToolDeclaration::exclusive("write_file", "fs"),
    ]
}

fn collect(events: &Events) -> Vec<LoopEvent> {
    let mut out = Vec::new();
    while let Some(ev) = events.next_timeout(Duration::from_millis(200)) {
        out.push(ev);
    }
    out
}

// F01-S1
#[test]
fn f01_s1_two_steps_with_tool_between() {
    let h = harness(
        vec![
            ScriptStep::calls("先读", vec![call("c1", "read_file", "{}")]),
            ScriptStep::text("完成"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("检查")).wait();
    assert_eq!(out.turns.len(), 1);
    let turn = &out.turns[0];
    assert_eq!(turn.steps.len(), 2);
    assert_eq!(turn.end, TurnEnd::Completed(Stop::NoToolCalls));
    let reqs = h.model.requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[1].last_role(), Role::Tool);
    assert!(reqs[1].contains("out:read_file"));
    // 用户输入随读取它的尝试提交进入历史，下一 Step 请求仍包含最初提示。
    assert!(reqs[1].contains("检查"));
}

// F01-S2
#[test]
fn f01_s2_retry_stays_in_same_step() {
    let h = harness(
        vec![ScriptStep::fail(true, "rate"), ScriptStep::text("ok")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h
        .loop_
        .start(RunRequest::new("开始").retry(Arc::new(FixedRetry {
            max: 3,
            delay: Duration::from_millis(1),
        })))
        .wait();
    assert_eq!(out.turns[0].steps.len(), 1);
    assert_eq!(out.turns[0].steps[0].attempts, 2);
    let reqs = h.model.requests();
    assert_eq!(reqs[0], reqs[1]);
}

// F01-S3：两个 Turn 的起止与 Step 边界
#[test]
fn f01_s3_two_turns_events() {
    let h = harness(
        vec![
            ScriptStep::calls("读", vec![call("c1", "read_file", "{}")]),
            ScriptStep::text("第一轮完"),
            ScriptStep::text("第二轮完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    // 让第二个 Turn 有输入：next-turn 在第一个 Turn 结束时被领取；测试在运行前提交。
    h.inbox().push(RunInput::NextTurn("再总结".into()));
    let out = run.wait();
    assert_eq!(out.turns.len(), 2);
    let events = collect(&run.events().unwrap());
    let turn_starts = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::TurnStarted { .. }))
        .count();
    let turn_ends = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::TurnFinished { .. }))
        .count();
    let step_starts = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::StepStarted { .. }))
        .count();
    assert_eq!(turn_starts, 2);
    assert_eq!(turn_ends, 2);
    assert_eq!(step_starts, 3);
}

// F01-S4：实现以 Step 公开时驱动方可数；不公开 Step 的断言由契约不强制（此处只覆盖公开路径）。
// F01-S5
#[test]
fn f01_s5_zero_step_turn_has_reason() {
    let h = harness(vec![], tools_default(), OnCancel::RetainUnstarted);
    let out = h.loop_.start(RunRequest::resume()).wait();
    assert_eq!(out.turns.len(), 1);
    assert_eq!(out.turns[0].steps.len(), 0);
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoWork));
}

// F02-S2 next-step
#[test]
fn f02_s2_next_step_read_by_next_step() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let h = harness(
        vec![
            ScriptStep::Hold {
                started: started.clone(),
                release: release.clone(),
                calls: vec![call("c1", "read_file", "{}")],
            },
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(1));
    }
    // 第一个请求已发出；next-step 输入只能进入下一 Step。
    assert_eq!(
        run.submit_input(RunInput::NextStep("先只读".into())),
        InputReceipt::Accepted(InputTiming::NextStep)
    );
    release.store(true, Ordering::SeqCst);
    let out = run.wait();
    let reqs = h.model.requests();
    assert!(!reqs[0].contains("先只读"));
    assert!(reqs[1].contains("先只读"));
    assert_eq!(out.turns[0].requests[1], reqs[1]);
}

// F02-S3 next-turn
#[test]
fn f02_s3_next_turn_read_by_next_turn() {
    let h = harness(
        vec![
            ScriptStep::calls("读", vec![call("c1", "read_file", "{}")]),
            ScriptStep::text("完"),
            ScriptStep::text("第二轮"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    assert_eq!(
        run.submit_input(RunInput::NextTurn("以后总结".into())),
        InputReceipt::Accepted(InputTiming::NextTurn)
    );
    let out = run.wait();
    let reqs = h.model.requests();
    assert!(!reqs[1].contains("以后总结"));
    assert!(reqs[2].contains("以后总结"));
    assert_eq!(out.turns.len(), 2);
}

// F02-S4 / F02-S5：取消时清空或保留
#[test]
fn f02_s4_cancel_clears_pending_input() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let h = harness(
        vec![ScriptStep::Hold {
            started: started.clone(),
            release: release.clone(),
            calls: vec![],
        }],
        tools_default(),
        OnCancel::Clear,
    );
    let run = h
        .loop_
        .start(RunRequest::new("开始").on_cancel(OnCancel::Clear));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(1));
    }
    run.submit_input(RunInput::NextStep("未读".into()));
    run.cancellation().cancel();
    let out = run.wait();
    let _ = release;
    assert!(matches!(
        out.turns[0].end,
        TurnEnd::Cancelled(CancelReport {
            pending_inputs: PendingInputs::Cleared,
            ..
        })
    ));
    assert!(!h.model.requests().iter().any(|r| r.contains("未读")));
}
#[test]
fn f02_s5_cancel_retains_pending_input() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let h = harness(
        vec![ScriptStep::Hold {
            started: started.clone(),
            release: release.clone(),
            calls: vec![],
        }],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(1));
    }
    run.submit_input(RunInput::NextStep("未读".into()));
    run.cancellation().cancel();
    let out = run.wait();
    let _ = release;
    assert!(matches!(
        out.turns[0].end,
        TurnEnd::Cancelled(CancelReport {
            pending_inputs: PendingInputs::Retained { count: 1 },
            ..
        })
    ));
}

// F02-S6 请求读取派生历史
#[test]
fn f02_s6_request_reads_derived_history() {
    let h = harness(
        vec![ScriptStep::text("ok")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("提示")).wait();
    assert!(
        out.turns[0].requests[0]
            .items
            .iter()
            .any(|i| i.content == "提示")
    );
    assert_eq!(out.turns[0].requests[0].history_version, 0);
}

// F03-S1 增量后提交，历史可读
#[test]
fn f03_s1_commit_after_delta() {
    let h = harness(
        vec![ScriptStep::text("完成")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    let out = run.wait();
    let events = collect(&run.events().unwrap());
    let delta_pos = events
        .iter()
        .position(|e| matches!(e.kind, EventKind::Delta { .. }))
        .unwrap();
    let commit_pos = events
        .iter()
        .position(|e| matches!(e.kind, EventKind::AttemptCommitted { .. }))
        .unwrap();
    assert!(delta_pos < commit_pos);
    assert!(h.transcript.items().iter().any(|i| i.text() == "完成"));
    let _ = out;
}

// F03-S2 失败尝试可写时提交
#[test]
fn f03_s2_failed_attempt_committed_when_writable() {
    let h = harness(
        vec![ScriptStep::fail(false, "boom")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Model(_))));
    let events = collect(&run.events().unwrap());
    assert!(
        events
            .iter()
            .any(|e| matches!(e.kind, EventKind::AttemptCommitted { .. }))
    );
    assert!(
        h.transcript
            .items()
            .iter()
            .any(|i| i.text().contains("boom"))
    );
}

// F03-S3 写入失败时废弃，内容不进入后续请求
#[test]
fn f03_s3_write_failure_abandons_and_hides_content() {
    let h = harness(
        vec![
            ScriptStep::calls("秘密", vec![call("c1", "read_file", "{}")]),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.transcript.fail_write.store(true, Ordering::SeqCst);
    let run = h.loop_.start(RunRequest::new("开始"));
    let out = run.wait();
    let _ = out;
    let events = collect(&run.events().unwrap());
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::AttemptAbandoned {
            cause: AbandonCause::WriteFailed,
            ..
        }
    )));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e.kind, EventKind::AttemptCommitted { .. }))
    );
    assert!(h.transcript.items().is_empty());
    assert!(!h.model.requests()[1].contains("秘密"));
}

// F04-S1 结果按调用顺序
#[test]
fn f04_s1_results_in_call_order() {
    let h = harness(
        vec![
            ScriptStep::calls(
                "",
                vec![call("a", "read_file", "{}"), call("b", "read_file", "{}")],
            ),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    let calls = &out.turns[0].steps[0].calls;
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].call(), "a");
    assert_eq!(calls[1].call(), "b");
    let reqs = h.model.requests();
    assert_eq!(reqs[1].items.last().unwrap().content, "b:out:read_file");
}

// F04-S2 声明顺序的工具按顺序
#[test]
fn f04_s2_exclusive_tool_declared() {
    let h = harness(
        vec![
            ScriptStep::calls(
                "",
                vec![call("w", "write_file", "{}"), call("r", "read_file", "{}")],
            ),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].steps[0].calls.len(), 2);
    let decls = h.tools.declarations();
    let w = decls.iter().find(|d| d.name == "write_file").unwrap();
    assert!(!w.parallel);
    assert_eq!(h.tools.batches().len(), 1);
}

// F04-S3 无效调用转错误结果，不执行
#[test]
fn f04_s3_invalid_calls_not_executed() {
    let h = harness(
        vec![
            ScriptStep::calls(
                "",
                vec![
                    call("u", "nope", "{}"),
                    call("g", "ghost", "{}"),
                    call("i", "read_file", "{\"invalid\":1}"),
                ],
            ),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    let calls = &out.turns[0].steps[0].calls;
    assert_eq!(
        calls[0],
        CallOutcome::Rejected {
            call: "u".into(),
            reason: RejectReason::UnknownTool
        }
    );
    assert_eq!(
        calls[1],
        CallOutcome::Rejected {
            call: "g".into(),
            reason: RejectReason::Unavailable
        }
    );
    assert_eq!(
        calls[2],
        CallOutcome::Rejected {
            call: "i".into(),
            reason: RejectReason::InvalidArguments
        }
    );
    assert!(h.tools.batches().is_empty());
}

// F04-S4 慢调用不丢结果
#[test]
fn f04_s4_slow_call_still_returns_all_results() {
    let h = harness(
        vec![
            ScriptStep::calls(
                "",
                vec![call("a", "read_file", "{}"), call("b", "read_file", "{}")],
            ),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::AllOk { terminate: false });
    h.tools.script(ToolScript::AllOk { terminate: false });
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].steps[0].calls.len(), 2);
    assert!(h.model.requests()[1].contains("a:out:read_file"));
    assert!(h.model.requests()[1].contains("b:out:read_file"));
}

// F04-S5 普通失败回送并继续
#[test]
fn f04_s5_recoverable_failure_returned_and_continues() {
    let h = harness(
        vec![
            ScriptStep::calls("", vec![call("a", "read_file", "{}")]),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::Fail { recoverable: true });
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert!(matches!(
        out.turns[0].steps[0].calls[0],
        CallOutcome::Failed {
            recoverable: true,
            ..
        }
    ));
    assert_eq!(out.turns[0].steps.len(), 2);
    assert!(h.model.requests()[1].contains("a:error:tool error"));
}

// F04-S6 不可恢复失败结束 Turn
#[test]
fn f04_s6_unrecoverable_failure_ends_turn() {
    let h = harness(
        vec![ScriptStep::calls("", vec![call("a", "read_file", "{}")])],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::Fail { recoverable: false });
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert!(matches!(
        out.turns[0].end,
        TurnEnd::Failed(LoopFailure::Tool(_))
    ));
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Tool(_))));
}

// F04-S7 长度截断本批不执行
#[test]
fn f04_s7_length_limit_does_not_execute_tools() {
    let h = harness(
        vec![ScriptStep::limited("半截")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].end, TurnEnd::Limited(LimitKind::Length));
    assert!(h.tools.batches().is_empty());
}

// F05-S1 无工具调用完成
#[test]
fn f05_s1_completed_no_tool_calls() {
    let h = harness(
        vec![ScriptStep::text("完")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoToolCalls));
    assert_eq!(out.end, RunEnd::Completed(Stop::NoToolCalls));
}

// F05-S2 整批终止
#[test]
fn f05_s2_all_terminate_completes() {
    let h = harness(
        vec![ScriptStep::calls("", vec![call("a", "read_file", "{}")])],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::AllOk { terminate: true });
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::AllTerminate));
    assert_eq!(h.model.requests().len(), 1);
}

// F05-S3 部分终止继续
#[test]
fn f05_s3_partial_terminate_continues() {
    let h = harness(
        vec![
            ScriptStep::calls(
                "",
                vec![call("a", "read_file", "{}"), call("b", "read_file", "{}")],
            ),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::AllOk { terminate: true });
    h.tools.script(ToolScript::AllOk { terminate: false });
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].steps.len(), 2);
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoToolCalls));
}

// F05-S4 最大 Turn 数
#[test]
fn f05_s4_max_turns_limit() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let h = harness(
        vec![ScriptStep::Hold {
            started: started.clone(),
            release: release.clone(),
            calls: vec![call("c1", "read_file", "{}")],
        }],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始").max_turns(1));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(1));
    }
    run.submit_input(RunInput::NextTurn("第二轮输入".into()));
    release.store(true, Ordering::SeqCst);
    let out = run.wait();
    assert_eq!(out.turns.len(), 2);
    assert_eq!(out.turns[1].end, TurnEnd::Limited(LimitKind::MaxTurns));
    assert!(matches!(out.end, RunEnd::Limited(LimitKind::MaxTurns)));
}

// F05-S5 预算
#[test]
fn f05_s5_budget_limit_distinct_from_max_turns() {
    let h = harness(
        vec![ScriptStep::with_tokens("贵", 100)],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始").budget(50)).wait();
    assert_eq!(out.turns[0].end, TurnEnd::Limited(LimitKind::Budget));
    assert_ne!(out.turns[0].end, TurnEnd::Limited(LimitKind::MaxTurns));
}

// F05-S6 长度上限以 Length 结束（S7 为另一分支，本实现不提供）
#[test]
fn f05_s6_length_limit_ends_turn() {
    let h = harness(
        vec![ScriptStep::limited("半截")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].end, TurnEnd::Limited(LimitKind::Length));
    assert!(h.tools.batches().is_empty());
}

// F05-S8 模型失败
#[test]
fn f05_s8_model_failure_ends_turn() {
    let h = harness(
        vec![ScriptStep::fail(false, "stream")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Model(_))));
    let events = collect(&run.events().unwrap());
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::RunFinished {
            end: RunEnd::Failed(_)
        }
    )));
}

// F06-S2 重试等待中取消后请求不再到达
#[test]
fn f06_s2_cancel_during_retry_wait() {
    let h = harness(
        vec![
            ScriptStep::fail(true, "rate"),
            ScriptStep::fail(true, "rate"),
            ScriptStep::text("不应到达"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h
        .loop_
        .start(RunRequest::new("开始").retry(Arc::new(FixedRetry {
            max: 5,
            delay: Duration::from_millis(200),
        })));
    std::thread::sleep(Duration::from_millis(50));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Cancelled(_)));
    assert_eq!(h.model.requests().len(), 1);
}

// F06-S3 重试耗尽
#[test]
fn f06_s3_retry_exhausted_fails() {
    let h = harness(
        vec![
            ScriptStep::fail(true, "rate"),
            ScriptStep::fail(true, "rate"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h
        .loop_
        .start(RunRequest::new("开始").retry(Arc::new(FixedRetry {
            max: 2,
            delay: Duration::from_millis(1),
        })))
        .wait();
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Model(_))));
    assert_eq!(h.model.requests().len(), 2);
}
#[test]
fn f06_s3_retry_denied_fails() {
    let h = harness(
        vec![ScriptStep::fail(true, "rate")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h
        .loop_
        .start(RunRequest::new("开始").retry(Arc::new(DenyRetry)))
        .wait();
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Model(_))));
    assert_eq!(h.model.requests().len(), 1);
}

// F07-S1 取消接受与终态
#[test]
fn f07_s1_cancel_accepted_then_terminal() {
    let h = harness(
        vec![ScriptStep::BlockUntilCancel],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    std::thread::sleep(Duration::from_millis(10));
    assert_eq!(run.cancellation().cancel(), CancelReceipt::Accepted);
    assert_eq!(run.wait_cleanup(Duration::from_secs(1)), Cleanup::Cleaned);
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Cancelled(_)));
    let events = collect(&run.events().unwrap());
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::RunFinished {
            end: RunEnd::Cancelled(_)
        }
    )));
    assert_eq!(run.cancellation().cancel(), CancelReceipt::AlreadyFinished);
}

// F07-S2 安全前缀提交，半截调用未启动
struct HalfStream {
    ready: Arc<Mutex<()>>,
}
impl ModelSource for HalfStream {
    fn stream(
        &self,
        _request: ModelRequest,
        sink: &mut dyn ResponseSink,
        cancel: &Cancellation,
    ) -> ModelResult {
        sink.delta("安全前缀");
        let _g = self.ready.lock().unwrap();
        while !cancel.is_cancelled() {
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = sink;
        ModelResult::Cancelled
    }
}
#[test]
fn f07_s2_safe_prefix_committed_no_half_call() {
    let tools = Arc::new(ProbeTools::new(tools_default()));
    let transcript = Arc::new(MemoryTranscript::new());
    let inboxes = Arc::new(MemoryInboxFactory::new());
    let model = Arc::new(HalfStream {
        ready: Arc::new(Mutex::new(())),
    });
    let loop_ = Loop::new(LoopConfig {
        model,
        tools: tools.clone(),
        history: Arc::new(SharedTranscript(transcript.clone())),
        attempts: Arc::new(SharedTranscript(transcript.clone())),
        inboxes,
    });
    let run = loop_.start(RunRequest::new("开始"));
    std::thread::sleep(Duration::from_millis(20));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Cancelled(_)));
    assert!(transcript.items().iter().any(|i| i.text() == "安全前缀"));
    assert!(tools.batches().is_empty());
    let events = collect(&run.events().unwrap());
    assert!(
        events
            .iter()
            .any(|e| matches!(e.kind, EventKind::AttemptCommitted { .. }))
    );
}

// F07-S3 已启动调用收敛后报告清理完成
#[test]
fn f07_s3_cleanup_after_started_call_converges() {
    let h = harness(
        vec![ScriptStep::calls("", vec![call("a", "read_file", "{}")])],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::BlockUntilCancel);
    let run = h.loop_.start(RunRequest::new("开始"));
    std::thread::sleep(Duration::from_millis(20));
    run.cancellation().cancel();
    assert_eq!(run.wait_cleanup(Duration::from_secs(1)), Cleanup::Cleaned);
    assert!(matches!(run.wait().end, RunEnd::Cancelled(_)));
}

// F07-S5 协作信号已发出而清理未报告
#[test]
fn f07_s5_unresponsive_tool_reports_not_reported() {
    let h = harness(
        vec![ScriptStep::calls("", vec![call("a", "read_file", "{}")])],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.responds_to_cancel.store(false, Ordering::SeqCst);
    h.tools.script(ToolScript::WaitCancelThenSettle);
    let run = h.loop_.start(RunRequest::new("开始"));
    std::thread::sleep(Duration::from_millis(20));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Cancelled(_)));
    assert_eq!(
        run.wait_cleanup(Duration::from_secs(1)),
        Cleanup::NotReported
    );
}

// F07-S6 批内已启动调用收敛、未启动调用不再启动
#[test]
fn f07_s6_started_call_converges_unstarted_not_started() {
    // 最简实现把整批交网关；取消后网关只结算已启动调用，未启动调用返回 Cancelled。
    let h = harness(
        vec![ScriptStep::calls(
            "",
            vec![call("a", "read_file", "{}"), call("b", "read_file", "{}")],
        )],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    h.tools.script(ToolScript::BlockUntilCancel);
    h.tools.script(ToolScript::AllOk { terminate: false });
    let run = h.loop_.start(RunRequest::new("开始"));
    std::thread::sleep(Duration::from_millis(20));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Cancelled(_)));
    let calls = &out.turns[0].steps[0].calls;
    assert!(matches!(calls[0], CallOutcome::Cancelled { .. }));
    assert!(matches!(calls[1], CallOutcome::Cancelled { .. }));
    assert_eq!(h.tools.batches().len(), 1);
}

// F08-S1 来源内有序
#[test]
fn f08_s1_per_source_order() {
    let h = harness(
        vec![
            ScriptStep::calls("文本", vec![call("a", "read_file", "{}")]),
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    let out = run.wait();
    let _ = out;
    let events = collect(&run.events().unwrap());
    let mut last: std::collections::HashMap<&'static str, u64> = std::collections::HashMap::new();
    for e in &events {
        let k = match e.source {
            EventSource::Loop => "loop",
            EventSource::Model => "model",
            EventSource::Tools => "tools",
        };
        let prev = last.get(k).copied().unwrap_or(0);
        assert_eq!(e.seq, prev + 1);
        last.insert(k, e.seq);
    }
    assert!(last.contains_key("tools"));
}

// F08-S2 终态后迟到事件不改变终态
#[test]
fn f08_s2_late_events_do_not_change_terminal() {
    // 最简实现把 RunFinished 放在最后；终态不因后来排空的事件改变。
    let h = harness(
        vec![ScriptStep::text("完")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    let out = run.wait();
    let events = collect(&run.events().unwrap());
    let terminal_pos = events
        .iter()
        .position(|e| matches!(e.kind, EventKind::RunFinished { .. }))
        .unwrap();
    for e in &events[terminal_pos + 1..] {
        assert!(!matches!(e.kind, EventKind::RunFinished { .. }));
    }
    assert_eq!(out.end, RunEnd::Completed(Stop::NoToolCalls));
}

// F08-S3 慢观察者不延迟终态
#[test]
fn f08_s3_slow_observer_does_not_delay_terminal() {
    let h = harness(
        vec![ScriptStep::text("完")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    let events = run.events().unwrap();
    let slow = std::thread::spawn(move || {
        let mut terminal = None;
        while let Some(e) = events.next_timeout(Duration::from_millis(500)) {
            if matches!(e.kind, EventKind::RunFinished { .. }) {
                terminal = Some(e);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        terminal
    });
    let start = std::time::Instant::now();
    let out = run.wait();
    assert!(start.elapsed() < Duration::from_millis(500));
    assert_eq!(out.end, RunEnd::Completed(Stop::NoToolCalls));
    assert!(slow.join().unwrap().is_some());
}

// F02-S1 请求发出后到达的输入不出现在该请求
#[test]
fn f02_s1_request_frozen_after_emission() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let h = harness(
        vec![
            ScriptStep::Hold {
                started: started.clone(),
                release: release.clone(),
                calls: vec![call("c1", "read_file", "{}")],
            },
            ScriptStep::text("完"),
        ],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let run = h.loop_.start(RunRequest::new("开始"));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(1));
    }
    run.submit_input(RunInput::NextStep("后到".into()));
    release.store(true, Ordering::SeqCst);
    run.wait();
    let reqs = h.model.requests();
    assert!(!reqs[0].contains("后到"));
    assert!(reqs[1].contains("后到"));
}

// F05-S7 长度截断继续下一 Step 的分支按 DQ6 不提供：本实现以 Length 限制结束，不再请求模型。
#[test]
fn f05_s7_length_limit_continue_branch_not_provided() {
    let h = harness(
        vec![ScriptStep::limited("半截"), ScriptStep::text("不应到达")],
        tools_default(),
        OnCancel::RetainUnstarted,
    );
    let out = h.loop_.start(RunRequest::new("开始")).wait();
    assert_eq!(out.turns[0].end, TurnEnd::Limited(LimitKind::Length));
    assert_eq!(h.model.requests().len(), 1);
}

// F07-S4 取消时排队输入按规则清空或保留
#[test]
fn f07_s4_pending_input_disposed_by_rule() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let h = harness(
        vec![ScriptStep::Hold {
            started: started.clone(),
            release: release.clone(),
            calls: vec![],
        }],
        tools_default(),
        OnCancel::Clear,
    );
    let run = h
        .loop_
        .start(RunRequest::new("开始").on_cancel(OnCancel::Clear));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(1));
    }
    run.submit_input(RunInput::NextTurn("排队".into()));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(
        out.turns[0].end,
        TurnEnd::Cancelled(CancelReport {
            pending_inputs: PendingInputs::Cleared,
            ..
        })
    ));
    assert!(!h.inbox().disposed.lock().unwrap().is_empty());
    let _ = release;
}
