//! 设计文档“使用方代码”一节：按角色编译并运行。

use agent001_loop_contract::contract::*;
use agent001_loop_contract::stubs::*;
use std::sync::Arc;
use std::time::Duration;

fn driver() {
    let model = Arc::new(ScriptedModel::new(vec![
        ScriptStep::calls("先读文件", vec![call("c1", "read_file", "{}")]),
        ScriptStep::text("完成"),
    ]));
    let tools = Arc::new(ProbeTools::new(vec![
        ToolDeclaration::read_only("read_file"),
        ToolDeclaration::exclusive("write_file", "fs"),
    ]));
    let transcript = Arc::new(MemoryTranscript::new());
    let loop_ = Loop::new(LoopConfig {
        model: model.clone(),
        tools,
        history: Arc::new(SharedTranscript(transcript.clone())),
        attempts: Arc::new(SharedTranscript(transcript)),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let run = loop_.start(RunRequest::new("检查 a.rs").max_turns(4));
    let out = run.wait();
    assert_eq!(out.turns.len(), 1);
    assert_eq!(out.turns[0].steps.len(), 2);
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoToolCalls));
    assert_eq!(model.requests()[1].last_role(), Role::Tool);
}

fn observer(run: &Run) {
    let events = run.events().unwrap();
    let mut saw_terminal = false;
    while let Some(ev) = events.next_timeout(Duration::from_millis(100)) {
        match ev.kind {
            EventKind::Delta { .. } => {
                let _ = ev.seq;
            }
            EventKind::RunFinished { .. } => saw_terminal = true,
            _ => {}
        }
        let _ = (ev.turn, ev.step, ev.source);
    }
    assert!(saw_terminal);
}

fn canceller() {
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::Hold {
        started: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        release: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        calls: vec![],
    }]));
    let loop_ = Loop::new(LoopConfig {
        model,
        tools: Arc::new(ProbeTools::new(vec![])),
        history: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        attempts: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let run = loop_.start(RunRequest::new("开始"));
    std::thread::sleep(Duration::from_millis(15));
    assert_eq!(run.cancellation().cancel(), CancelReceipt::Accepted);
    match run.wait_cleanup(Duration::from_secs(1)) {
        Cleanup::Cleaned | Cleanup::NotReported | Cleanup::TimedOut => {}
    }
    assert!(matches!(run.wait().end, RunEnd::Cancelled(_)));
    observer(&run);
}

fn retry_driver() {
    let model = Arc::new(ScriptedModel::new(vec![
        ScriptStep::fail(true, "rate_limit"),
        ScriptStep::text("ok"),
    ]));
    let loop_ = Loop::new(LoopConfig {
        model: model.clone(),
        tools: Arc::new(ProbeTools::new(vec![])),
        history: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        attempts: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let out = loop_
        .start(RunRequest::new("继续").retry(Arc::new(FixedRetry {
            max: 3,
            delay: Duration::from_millis(1),
        })))
        .wait();
    assert_eq!(out.turns[0].steps.len(), 1);
    assert_eq!(out.turns[0].steps[0].attempts, 2);
    assert_eq!(model.requests()[0], model.requests()[1]);
}

#[test]
fn caller_roles_all_compile_and_run() {
    driver();
    let model = Arc::new(ScriptedModel::new(vec![ScriptStep::text("完成")]));
    let loop_ = Loop::new(LoopConfig {
        model,
        tools: Arc::new(ProbeTools::new(vec![])),
        history: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        attempts: Arc::new(SharedTranscript(Arc::new(MemoryTranscript::new()))),
        inboxes: Arc::new(MemoryInboxFactory::new()),
    });
    let run = loop_.start(RunRequest::new("开始"));
    run.wait();
    observer(&run);
    canceller();
    retry_driver();
}
