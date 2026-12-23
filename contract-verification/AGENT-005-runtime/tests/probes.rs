//! 探针用例：按各角色最自然的写法和容易犯的错调用契约，记录结果是否符合角色预期。

mod common;

use agent005_runtime_contract::contract::*;
use common::*;
use std::sync::Arc;
use std::sync::Mutex;

#[test]
fn probe_repeated_interrupt_on_same_run() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let first = h.runtime.send(Command::Interrupt { run });
    let second = h.runtime.send(Command::Interrupt { run });
    assert_eq!(
        first.disposition(),
        Some(&Disposition::InterruptRequested { run })
    );
    // 角色预期：重复中断不会产生第二组信号；第二次得到明确的拒绝。
    assert_eq!(second.rejection(), Some(&Rejection::AlreadyStopping));
    assert_eq!(
        h.worker.signals(run),
        vec![
            WorkerSignal::Graceful,
            WorkerSignal::ForceStop,
            WorkerSignal::Cleanup
        ]
    );
}

#[test]
fn probe_cleanup_reported_before_terminal_is_ignored() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    control.report_cleanup_complete(run);
    assert_eq!(h.runtime.run(run).unwrap().cleanup, CleanupState::Pending);
    control.report_terminal(run, TerminalState::Succeeded);
    assert_eq!(h.runtime.run(run).unwrap().cleanup, CleanupState::Pending);
    control.report_cleanup_complete(run);
    assert_eq!(h.runtime.run(run).unwrap().cleanup, CleanupState::Complete);
}

#[test]
fn probe_reusing_old_replay_cursor_is_stable() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    let first = h.runtime.replay(None, 2);
    let cursor = first.next.clone().expect("还有事件");
    let a: Vec<_> = h.runtime.replay(Some(cursor.clone()), 100).events;
    let b: Vec<_> = h.runtime.replay(Some(cursor), 100).events;
    assert_eq!(a, b);
    assert_eq!(
        a.len() + first.events.len(),
        h.runtime.replay(None, 100).events.len()
    );
}

#[test]
fn probe_respond_from_two_threads_settles_once() {
    let h = Arc::new(harness());
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let view = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::Approval {
                    tool_call: ToolCallId("t".into()),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    let results = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let runtime = h.runtime.clone();
        let results = results.clone();
        handles.push(std::thread::spawn(move || {
            let outcome = runtime.respond(view.id, Reply::Approve);
            results.lock().unwrap().push(outcome);
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let results = results.lock().unwrap();
    let settled = results
        .iter()
        .filter(|outcome| matches!(outcome, ReplyOutcome::Closed(_)))
        .count();
    assert_eq!(settled, 1);
    assert!(results.iter().any(|outcome| matches!(
        outcome,
        ReplyOutcome::NotEffective(ReplyRejection::AlreadyClosed)
    )));
}

#[test]
fn probe_interrupt_queued_input_then_finish() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let queued = h.runtime.send(Command::Continue {
        session: session("s1"),
        writer: writer("w1"),
        text: "下一轮".into(),
    });
    let Some(&Disposition::Queued { input }) = queued.disposition() else {
        panic!();
    };
    let _ = h.runtime.send(Command::Withdraw { input });
    let again = h.runtime.send(Command::Withdraw { input });
    assert_eq!(again.rejection(), Some(&Rejection::UnknownInput));
    let _ = run;
}

#[test]
fn probe_close_twice_reports_same_outcome() {
    let h = harness();
    let first = h.runtime.close();
    let second = h.runtime.close();
    assert_eq!(first, second);
    assert_eq!(first.resources, CleanupOutcome::Complete);
    assert_eq!(first.persistence, PersistenceClose::Closed);
}

#[test]
fn probe_continue_without_previous_run_is_rejected() {
    let h = harness();
    let receipt = h.runtime.send(Command::Continue {
        session: session("fresh"),
        writer: writer("w1"),
        text: "继续".into(),
    });
    assert_eq!(receipt.rejection(), Some(&Rejection::NoPreviousRun));
    let run = start(&h, "fresh", "w1");
    let again = h.runtime.send(Command::Continue {
        session: session("fresh"),
        writer: writer("w1"),
        text: "下一轮".into(),
    });
    let Some(&Disposition::Queued { .. }) = again.disposition() else {
        panic!("已有运行后 Continue 与 Start 处置相同");
    };
    let _ = run;
}

#[test]
fn probe_store_record_failure_is_visible() {
    let h = harness();
    h.store.fail_record();
    let run = start(&h, "s1", "w1");
    let events = h.runtime.replay(None, 100).events;
    let started = events
        .iter()
        .find(|event| event.kind == EventKind::RunStarted)
        .expect("内存日志仍有 RunStarted");
    assert!(h.runtime.snapshot().undurable.contains(&started.seq));
    assert!(h.store.records().is_empty());
    let _ = run;
}

#[test]
fn probe_observer_command_inside_on_item_is_delivered_nested() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let h = harness();
    let run = start(&h, "s1", "w1");
    let receipt: Arc<Mutex<Option<CommandReceipt>>> = Arc::new(Mutex::new(None));
    let runtime = h.runtime.clone();
    struct Interrupting {
        runtime: Arc<dyn Runtime>,
        run: RunId,
        receipt: Arc<Mutex<Option<CommandReceipt>>>,
        once: AtomicBool,
    }
    impl LiveObserver for Interrupting {
        fn on_item(&self, item: &LiveItem) {
            if let LiveItem::Event(RuntimeEvent {
                kind: EventKind::RunStarted,
                ..
            }) = item
                && !self.once.swap(true, Ordering::SeqCst)
            {
                let receipt = self.runtime.send(Command::Interrupt { run: self.run });
                *self.receipt.lock().unwrap() = Some(receipt);
            }
        }
    }
    h.runtime.subscribe(Arc::new(Interrupting {
        runtime,
        run,
        receipt: receipt.clone(),
        once: AtomicBool::new(false),
    }));
    let trigger = h.runtime.send(Command::Start {
        session: session("s2"),
        writer: writer("w2"),
        text: "开始".into(),
    });
    assert!(trigger.disposition().is_some());
    let receipt = receipt.lock().unwrap().clone().expect("观察者提交了中断");
    assert_eq!(
        receipt.disposition(),
        Some(&Disposition::InterruptRequested { run })
    );
    assert_eq!(h.runtime.run(run).unwrap().state, RunState::Cancelling);
}

#[test]
fn probe_supplemental_reply_after_run_ended_is_queued() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let question = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::SupplementalInput {
                    wait_point: WaitPointId(1),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    finish(&h, run, TerminalState::Succeeded);
    let outcome = h.runtime.respond(question.id, Reply::Input("补充".into()));
    let ReplyOutcome::Closed(InteractionOutcome::Input { input }) = outcome else {
        panic!("等待点尚未取消，回复仍有效");
    };
    assert_eq!(h.runtime.input_origin(input), Some(WaitPointId(1)));
    let next = h
        .runtime
        .run_for_input(input)
        .expect("运行已结束时补充输入排到下一轮");
    let view = h.runtime.run(next).unwrap();
    assert_eq!(view.state, RunState::Running);
    assert!(view.command.is_none(), "回复触发的运行没有原命令");
    let started = h
        .runtime
        .replay(None, 100)
        .events
        .into_iter()
        .find(|event| event.run == Some(next) && event.kind == EventKind::RunStarted)
        .expect("RunStarted 事件");
    assert_eq!(started.command, None);
    // 已终态运行不能再发起交互请求。
    assert!(
        control
            .request_interaction(
                run,
                InteractionProposal {
                    kind: InteractionKind::Approval {
                        tool_call: ToolCallId("late".into()),
                    },
                    origin: InteractionOrigin::InProcess,
                },
            )
            .is_none()
    );
}

#[test]
fn probe_interrupt_unknown_and_ended_run_is_rejected() {
    let h = harness();
    let unknown = h.runtime.send(Command::Interrupt { run: RunId(999) });
    assert_eq!(unknown.rejection(), Some(&Rejection::UnknownRun));
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    let ended = h.runtime.send(Command::Interrupt { run });
    assert_eq!(ended.rejection(), Some(&Rejection::RunEnded));
}

#[test]
fn probe_close_reentrant_from_observer_reports_in_progress() {
    let h = harness();
    let runtime = h.runtime.clone();
    let nested: Arc<Mutex<Option<CloseReport>>> = Arc::new(Mutex::new(None));
    struct Reclose {
        runtime: Arc<dyn Runtime>,
        nested: Arc<Mutex<Option<CloseReport>>>,
    }
    impl LiveObserver for Reclose {
        fn on_item(&self, item: &LiveItem) {
            if matches!(
                item,
                LiveItem::Event(RuntimeEvent {
                    kind: EventKind::RuntimeClosed,
                    ..
                })
            ) {
                *self.nested.lock().unwrap() = Some(self.runtime.close());
            }
        }
    }
    h.runtime.subscribe(Arc::new(Reclose {
        runtime,
        nested: nested.clone(),
    }));
    let outer = h.runtime.close();
    assert_eq!(outer.persistence, PersistenceClose::Closed);
    let nested = nested.lock().unwrap().clone().expect("关闭回调中重入关闭");
    assert_eq!(nested.persistence, PersistenceClose::InProgress);
}

#[test]
fn probe_wrong_reply_kind_keeps_request_pending() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let approval = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::Approval {
                    tool_call: ToolCallId("t".into()),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    let wrong = h
        .runtime
        .respond(approval.id, Reply::Input("不是审批".into()));
    assert_eq!(
        wrong,
        ReplyOutcome::NotEffective(ReplyRejection::KindMismatch)
    );
    assert_eq!(
        h.runtime.interaction(approval.id).unwrap().status,
        InteractionStatus::Pending
    );
}

#[test]
fn probe_observer_reentering_runtime_sees_consistent_state() {
    let h = harness();
    let seen: Arc<Mutex<Vec<RuntimeState>>> = Arc::new(Mutex::new(Vec::new()));
    let runtime = h.runtime.clone();
    let slot = seen.clone();
    struct Peek {
        runtime: Arc<dyn Runtime>,
        slot: Arc<Mutex<Vec<RuntimeState>>>,
    }
    impl LiveObserver for Peek {
        fn on_item(&self, item: &LiveItem) {
            if matches!(
                item,
                LiveItem::Event(RuntimeEvent {
                    kind: EventKind::RuntimeClosing,
                    ..
                })
            ) {
                self.slot
                    .lock()
                    .unwrap()
                    .push(self.runtime.snapshot().state);
            }
        }
    }
    h.runtime.subscribe(Arc::new(Peek {
        runtime: runtime.clone(),
        slot,
    }));
    h.runtime.close();
    let states = seen.lock().unwrap().clone();
    assert_eq!(states, vec![RuntimeState::Closing]);
}
