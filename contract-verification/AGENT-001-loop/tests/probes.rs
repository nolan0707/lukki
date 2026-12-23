//! 探针用例：契约边界的异常与组合路径。

use agent001_loop_contract::contract::*;
use agent001_loop_contract::stubs::*;
use std::sync::Arc;
use std::time::Duration;

fn collect(events: &Events) -> Vec<LoopEvent> {
    let mut out = Vec::new();
    while let Some(e) = events.next_timeout(Duration::from_millis(50)) {
        out.push(e);
    }
    out
}

fn loop_with(
    model: Arc<ScriptedModel>,
    tools: Arc<ProbeTools>,
    transcript: Arc<MemoryTranscript>,
) -> Loop {
    Loop::new(LoopConfig {
        model,
        tools,
        history: Arc::new(SharedTranscript(transcript.clone())),
        attempts: Arc::new(SharedTranscript(transcript)),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    })
}

#[test]
fn probe_settlement_mismatch_becomes_tool_failure() {
    struct ShortTools;
    impl ToolGateway for ShortTools {
        fn check(&self, _call: &ToolCall) -> Result<(), RejectReason> {
            Ok(())
        }
        fn execute(&self, batch: CallBatch, _cancel: &Cancellation) -> BatchSettlement {
            // 只返回第一个结果，缺项。
            BatchSettlement {
                outcomes: vec![CallOutcome::Completed {
                    call: batch.calls[0].id.clone(),
                    output: "x".into(),
                    terminate: false,
                }],
            }
        }
    }
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::calls(
        "",
        vec![call("a", "a", "{}"), call("b", "b", "{}")],
    )]));
    let loop_ = Loop::new(LoopConfig {
        model,
        tools: Arc::new(ShortTools),
        history: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        attempts: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let out = loop_.start(RunRequest::new("x")).wait();
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Tool(_))));
}

#[test]
fn probe_cancel_after_finish_returns_already_finished() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("完")]));
    let loop_ = loop_with(
        model,
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let run = loop_.start(RunRequest::new("x"));
    run.wait();
    assert_eq!(run.cancellation().cancel(), CancelReceipt::AlreadyFinished);
}

#[test]
fn probe_submit_after_finish_is_closed() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("完")]));
    let loop_ = loop_with(
        model,
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let run = loop_.start(RunRequest::new("x"));
    run.wait();
    assert_eq!(
        run.submit_input(RunInput::NextStep("晚".into())),
        InputReceipt::Closed
    );
}

#[test]
fn probe_cancel_before_turn_ends_cancelled_without_request() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::BlockUntilCancel]));
    let loop_ = loop_with(
        model.clone(),
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let run = loop_.start(RunRequest::new("x"));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(out.end, RunEnd::Cancelled(_)));
    assert!(model.requests().len() <= 1);
}

#[test]
fn probe_wait_cleanup_times_out_when_not_converged() {
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::Hold {
        started,
        release,
        calls: vec![],
    }]));
    let loop_ = loop_with(
        model,
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let run = loop_.start(RunRequest::new("x"));
    assert_eq!(
        run.wait_cleanup(Duration::from_millis(10)),
        Cleanup::TimedOut
    );
    run.cancellation().cancel();
    let _ = run.wait();
}

#[test]
fn probe_failed_attempt_maps_to_assistant_in_next_request() {
    let model = Arc::new(ScriptedModel::new(vec![
        ScriptStep::fail(false, "boom"),
        ScriptStep::text("ok"),
    ]));
    let loop_ = loop_with(
        model.clone(),
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let first = loop_.start(RunRequest::new("第一轮"));
    assert!(matches!(first.wait().end, RunEnd::Failed(_)));
    let second = loop_.start(RunRequest::new("第二轮"));
    assert!(matches!(second.wait().end, RunEnd::Completed(_)));
    let reqs = model.requests();
    assert!(
        reqs[1]
            .items
            .iter()
            .any(|i| i.role == Role::Assistant && i.content == "boom")
    );
}

#[test]
fn probe_empty_text_finish_commits_input_and_not_cancelled() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("")]));
    let transcript = Arc::new(MemoryTranscript::new());
    let loop_ = loop_with(model, Arc::new(ProbeTools::new(vec![])), transcript.clone());
    let run = loop_.start(RunRequest::new("空响应"));
    let out = run.wait();
    assert_eq!(out.end, RunEnd::Completed(Stop::NoToolCalls));
    let events = collect(&run.events().unwrap());
    assert!(
        events
            .iter()
            .any(|e| matches!(e.kind, EventKind::AttemptCommitted { .. }))
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e.kind, EventKind::AttemptAbandoned { .. }))
    );
    assert!(transcript.items().iter().any(|i| i.text() == "空响应"));
}

#[test]
fn probe_duplicate_settlement_becomes_tool_failure() {
    struct DupTools;
    impl ToolGateway for DupTools {
        fn check(&self, _call: &ToolCall) -> Result<(), RejectReason> {
            Ok(())
        }
        fn execute(&self, batch: CallBatch, _cancel: &Cancellation) -> BatchSettlement {
            // 数量一致但重复第一个调用的结果。
            let dup = CallOutcome::Completed {
                call: batch.calls[0].id.clone(),
                output: "x".into(),
                terminate: false,
            };
            BatchSettlement {
                outcomes: vec![dup.clone(), dup],
            }
        }
    }
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::calls(
        "",
        vec![call("a", "a", "{}"), call("b", "b", "{}")],
    )]));
    let loop_ = Loop::new(LoopConfig {
        model,
        tools: Arc::new(DupTools),
        history: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        attempts: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let out = loop_.start(RunRequest::new("x")).wait();
    assert!(matches!(out.end, RunEnd::Failed(LoopFailure::Tool(_))));
}

#[test]
fn probe_blocking_next_reads_all_events() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("完")]));
    let loop_ = loop_with(
        model,
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let run = loop_.start(RunRequest::new("x"));
    let events = run.events().unwrap();
    run.wait();
    let mut seen = Vec::new();
    while let Some(ev) = events.next() {
        seen.push(ev);
    }
    assert!(
        seen.iter()
            .any(|e| matches!(e.kind, EventKind::RunFinished { .. }))
    );
}

#[test]
fn probe_max_turns_zero_with_input_limits_immediately() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("不应到达")]));
    let transcript = Arc::new(MemoryTranscript::new());
    let loop_ = loop_with(model, Arc::new(ProbeTools::new(vec![])), transcript);
    let out = loop_.start(RunRequest::new("x").max_turns(0)).wait();
    assert_eq!(out.turns.len(), 1);
    assert_eq!(out.turns[0].steps.len(), 0);
    assert_eq!(out.turns[0].end, TurnEnd::Limited(LimitKind::MaxTurns));
    assert_eq!(out.end, RunEnd::Limited(LimitKind::MaxTurns));
}

#[test]
fn probe_resume_with_max_turns_zero_still_no_work() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("不应到达")]));
    let loop_ = loop_with(
        model,
        Arc::new(ProbeTools::new(vec![])),
        Arc::new(MemoryTranscript::new()),
    );
    let out = loop_.start(RunRequest::resume().max_turns(0)).wait();
    assert_eq!(out.turns.len(), 1);
    assert_eq!(out.turns[0].steps.len(), 0);
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoWork));
    assert_eq!(out.end, RunEnd::Completed(Stop::NoWork));
}

#[test]
fn probe_derive_failure_ends_run_internal() {
    struct FailingRead;
    impl TranscriptRead for FailingRead {
        fn derive(&self) -> Result<DerivedHistory, HistoryError> {
            Err(HistoryError {
                message: "boom".into(),
            })
        }
    }
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("x")]));
    let loop_ = Loop::new(LoopConfig {
        model,
        tools: Arc::new(ProbeTools::new(vec![])),
        history: Arc::new(FailingRead),
        attempts: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let out = loop_.start(RunRequest::new("x")).wait();
    assert!(matches!(
        out.end,
        RunEnd::Failed(LoopFailure::Internal("derive failed"))
    ));
}
