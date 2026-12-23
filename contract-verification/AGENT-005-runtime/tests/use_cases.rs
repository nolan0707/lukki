//! 场景用例：每条判定场景至少一个，用例名带场景编号；按使用方代码的写法调用。

mod common;

use agent005_runtime_contract::contract::*;
use common::*;
use std::sync::Arc;
use std::sync::Mutex;

fn accepted(receipt: &CommandReceipt) -> (&Disposition, Option<RunId>, Option<SessionId>) {
    match &receipt.outcome {
        CommandOutcome::Accepted {
            disposition,
            run,
            session,
        } => (disposition, *run, session.clone()),
        other => panic!("期望接受，得到 {other:?}"),
    }
}

// ---------------------------------------------------------------- F01

#[test]
fn f01_s1_command_result_shows_session_and_run() {
    let h = harness();
    let receipt = h.runtime.send(Command::Start {
        session: session("s1"),
        writer: writer("w1"),
        text: "开始".into(),
    });
    let (disposition, run, session_id) = accepted(&receipt);
    let Disposition::Started { run: created } = disposition else {
        panic!("期望 Started，得到 {disposition:?}");
    };
    assert_eq!(run, Some(*created));
    assert_eq!(session_id, Some(session("s1")));
    let view = h.runtime.run(*created).expect("运行可查询");
    assert_eq!(view.session, session("s1"));
    assert_eq!(view.state, RunState::Running);
}

#[test]
fn f01_s2_closed_runtime_or_invalid_command_is_rejected_without_new_run() {
    let h = harness();
    h.runtime.close();
    let receipt = h.runtime.send(Command::Start {
        session: session("s1"),
        writer: writer("w1"),
        text: "开始".into(),
    });
    assert_eq!(receipt.rejection(), Some(&Rejection::RuntimeClosed));
    assert!(h.runtime.snapshot().sessions.is_empty());

    let h = harness();
    let invalid = h.runtime.send(Command::Start {
        session: session(""),
        writer: writer("w1"),
        text: "开始".into(),
    });
    assert!(matches!(
        invalid.rejection(),
        Some(Rejection::InvalidCommand { .. })
    ));
    assert_eq!(events_of(&h.runtime, "RunStarted"), 0);
}

#[test]
fn f01_s3_two_runs_in_one_session_have_separate_boundaries() {
    let h = harness();
    let first = start(&h, "s1", "w1");
    finish(&h, first, TerminalState::Succeeded);
    let second = start(&h, "s1", "w1");
    assert_ne!(first, second);
    let replay = h.runtime.replay(None, usize::MAX);
    let started: Vec<_> = replay
        .events
        .iter()
        .filter(|event| matches!(event.kind, EventKind::RunStarted))
        .collect();
    assert_eq!(started.len(), 2);
    assert_eq!(started[0].session, Some(session("s1")));
    assert_eq!(started[0].run, Some(first));
    assert_eq!(started[1].session, Some(session("s1")));
    assert_eq!(started[1].run, Some(second));
    let first_view = h.runtime.run(first).unwrap();
    let second_view = h.runtime.run(second).unwrap();
    assert_eq!(
        first_view.state,
        RunState::Terminal(TerminalState::Succeeded)
    );
    assert_eq!(second_view.state, RunState::Running);
}

#[test]
fn f01_s4_approval_and_supplemental_requests_are_distinct_and_labelled() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let approval = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::Approval {
                    tool_call: ToolCallId("tool-1".into()),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    let question = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::SupplementalInput {
                    wait_point: WaitPointId(7),
                },
                origin: InteractionOrigin::RecoveredFromDurable,
            },
        )
        .expect("运行活动时创建请求");
    assert_ne!(approval.id, question.id);
    assert_eq!(
        approval.kind,
        InteractionKind::Approval {
            tool_call: ToolCallId("tool-1".into())
        }
    );
    assert_eq!(
        question.kind,
        InteractionKind::SupplementalInput {
            wait_point: WaitPointId(7)
        }
    );
    assert_eq!(approval.origin, InteractionOrigin::InProcess);
    assert_eq!(question.origin, InteractionOrigin::RecoveredFromDurable);
    assert_eq!(approval.session, session("s1"));
    assert_eq!(approval.run, run);
    let requested: Vec<_> = h
        .observer
        .items()
        .into_iter()
        .filter_map(|item| match item {
            LiveItem::Event(event) => match event.kind {
                EventKind::InteractionRequested { interaction } => Some(interaction),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(requested.len(), 2);
    assert_eq!(requested[0].kind, approval.kind);
    assert_eq!(requested[1].kind, question.kind);
}

#[test]
fn f01_s5_two_runs_are_distinguishable_even_in_same_session() {
    // 契约本身提供运行标识；实现不要求独立运行标识时，判定场景只要求起止边界可区分。
    let h = harness();
    let first = start(&h, "s1", "w1");
    finish(&h, first, TerminalState::Failed);
    let second = start(&h, "s1", "w1");
    let replay = h.runtime.replay(None, usize::MAX);
    let terminal_runs: Vec<_> = replay
        .events
        .iter()
        .filter(|event| matches!(event.kind, EventKind::RunTerminal { .. }))
        .map(|event| event.run)
        .collect();
    assert_eq!(terminal_runs, vec![Some(first)]);
    assert!(
        replay
            .events
            .iter()
            .any(|event| matches!(event.kind, EventKind::RunStarted) && event.run == Some(second))
    );
    assert_eq!(
        h.runtime.session(&session("s1")).unwrap().active,
        Some(second)
    );
}

// ---------------------------------------------------------------- F02

#[test]
fn f02_s1_start_on_active_session_is_queued_or_rejected() {
    let h = harness();
    let active = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Continue {
        session: session("s1"),
        writer: writer("w1"),
        text: "继续".into(),
    });
    let (disposition, _, _) = accepted(&receipt);
    assert!(matches!(disposition, Disposition::Queued { .. }));
    let view = h.runtime.session(&session("s1")).unwrap();
    assert_eq!(view.active, Some(active));
    assert_eq!(view.queued.len(), 1);
}

#[test]
fn f02_s2_supplemental_input_into_current_run() {
    let h = harness();
    let active = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Input {
        session: session("s1"),
        writer: writer("w1"),
        text: "补充".into(),
    });
    let (disposition, run, _) = accepted(&receipt);
    assert_eq!(disposition, &Disposition::IntoCurrent { run: active });
    assert_eq!(run, Some(active));
    let view = h.runtime.session(&session("s1")).unwrap();
    assert_eq!(view.active, Some(active));
    assert!(view.queued.is_empty());
}

#[test]
fn f02_s3_queued_input_is_processed_or_withdrawn() {
    let h = harness();
    let active = start(&h, "s1", "w1");
    let queued = h.runtime.send(Command::Continue {
        session: session("s1"),
        writer: writer("w1"),
        text: "下一轮".into(),
    });
    let (disposition, _, _) = accepted(&queued);
    let &Disposition::Queued { input } = disposition else {
        panic!();
    };
    finish(&h, active, TerminalState::Succeeded);
    let next = h
        .runtime
        .run_for_input(input)
        .expect("排队输入转为后续运行");
    let view = h.runtime.run(next).unwrap();
    assert_eq!(view.input, Some(input));
    assert_eq!(view.state, RunState::Running);

    let h = harness();
    let active = start(&h, "s1", "w1");
    let queued = h.runtime.send(Command::Continue {
        session: session("s1"),
        writer: writer("w1"),
        text: "下一轮".into(),
    });
    let (Disposition::Queued { input }, _, _) = accepted(&queued) else {
        panic!();
    };
    let input = *input;
    let withdrawn = h.runtime.send(Command::Withdraw { input });
    let (disposition, _, _) = accepted(&withdrawn);
    assert_eq!(disposition, &Disposition::Withdrawn { input });
    finish(&h, active, TerminalState::Succeeded);
    assert_eq!(h.runtime.run_for_input(input), None);
    assert_eq!(events_of(&h.runtime, "RunStarted"), 1);
}

#[test]
fn f02_s4_cross_session_parallel_or_explicit_wait_rejection() {
    let h = harness_with(RuntimeConfig {
        allow_parallel_sessions: true,
        capacity: None,
    });
    let a = start(&h, "s1", "w1");
    let b_receipt = h.runtime.send(Command::Start {
        session: session("s2"),
        writer: writer("w2"),
        text: "开始".into(),
    });
    let (Disposition::Started { run: b }, _, _) = accepted(&b_receipt) else {
        panic!("允许并行时应互不阻塞");
    };
    assert_eq!(h.runtime.run(a).unwrap().state, RunState::Running);
    assert_eq!(h.runtime.run(*b).unwrap().state, RunState::Running);

    let serial = harness_with(RuntimeConfig {
        allow_parallel_sessions: false,
        capacity: None,
    });
    start(&serial, "s1", "w1");
    let rejected = serial.runtime.send(Command::Start {
        session: session("s2"),
        writer: writer("w2"),
        text: "开始".into(),
    });
    assert_eq!(rejected.rejection(), Some(&Rejection::ParallelNotAllowed));
}

#[test]
fn f02_s5_capacity_full_is_rejected_or_waits() {
    let h = harness_with(RuntimeConfig {
        allow_parallel_sessions: true,
        capacity: Some(1),
    });
    start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Start {
        session: session("s2"),
        writer: writer("w2"),
        text: "开始".into(),
    });
    assert_eq!(receipt.rejection(), Some(&Rejection::CapacityFull));
}

// ---------------------------------------------------------------- F03

#[test]
fn f03_s1_persisted_events_link_command_run_and_session() {
    let h = harness();
    let receipt = h.runtime.send(Command::Start {
        session: session("s1"),
        writer: writer("w1"),
        text: "开始".into(),
    });
    let (Disposition::Started { run }, _, _) = accepted(&receipt) else {
        panic!();
    };
    let run = *run;
    finish(&h, run, TerminalState::Succeeded);
    let replay = h.runtime.replay(None, usize::MAX);
    let started = replay
        .events
        .iter()
        .find(|event| matches!(event.kind, EventKind::RunStarted))
        .unwrap();
    assert_eq!(started.session, Some(session("s1")));
    assert_eq!(started.run, Some(run));
    assert_eq!(started.command, Some(receipt.command));
    let terminal = replay
        .events
        .iter()
        .find(|event| matches!(event.kind, EventKind::RunTerminal { .. }))
        .unwrap();
    assert_eq!(terminal.session, Some(session("s1")));
    assert_eq!(terminal.run, Some(run));
}

#[test]
fn f03_s2_scoped_event_numbers_order_events() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let _ = control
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
    finish(&h, run, TerminalState::Succeeded);
    h.runtime.close();
    let replay = h.runtime.replay(None, usize::MAX);
    let session_numbers: Vec<u64> = replay
        .events
        .iter()
        .filter(|event| event.seq.scope == EventScope::Session(session("s1")))
        .map(|event| event.seq.number)
        .collect();
    assert_eq!(
        session_numbers,
        (1..=session_numbers.len() as u64).collect::<Vec<_>>()
    );
    let runtime_events: Vec<_> = replay
        .events
        .iter()
        .filter(|event| event.seq.scope == EventScope::Runtime)
        .collect();
    assert_eq!(runtime_events.len(), 2);
    assert_eq!(runtime_events[0].seq.number, 1);
    assert_eq!(runtime_events[1].seq.number, 2);
}

#[test]
fn f03_s3_live_subscription_and_persisted_replay_are_distinguishable() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    let live: Vec<LiveItem> = h.observer.items();
    assert!(live.iter().all(|item| matches!(item, LiveItem::Event(_))));
    let batch: ReplayBatch = h.runtime.replay(None, 2);
    assert_eq!(batch.events.len(), 2);
    assert!(batch.next.is_some());
    let rest = h.runtime.replay(batch.next.clone(), 100);
    assert!(!rest.events.is_empty());
    assert!(
        rest.events
            .iter()
            .all(|event| matches!(event.seq.scope, EventScope::Session(_)))
    );
}

#[test]
fn f03_s4_repeated_or_late_live_items_add_no_run_or_second_terminal() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
    let replay_before = h.runtime.replay(None, usize::MAX).events.len();
    let control = h.worker.reporter(run).unwrap();
    control.report_duplicate_state(EventSeq {
        scope: EventScope::Session(session("s1")),
        number: 1,
    });
    control.report_late_result(run, ToolCallId("late".into()));
    control.report_terminal(run, TerminalState::Failed);
    let live = h.observer.items();
    assert!(
        live.iter()
            .any(|item| matches!(item, LiveItem::Repeated { .. }))
    );
    assert!(
        live.iter()
            .any(|item| matches!(item, LiveItem::Late { .. }))
    );
    assert_eq!(
        h.runtime.replay(None, usize::MAX).events.len(),
        replay_before
    );
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
    assert_eq!(events_of(&h.runtime, "RunStarted"), 1);
    assert_eq!(
        h.runtime.run(run).unwrap().state,
        RunState::Terminal(TerminalState::Succeeded)
    );
}

#[test]
fn f03_s5_telemetry_loss_keeps_authoritative_events_and_marks_gap() {
    let h = harness();
    h.telemetry.lose_matching("RunTerminal");
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    let report = h.runtime.telemetry();
    assert!(
        report
            .gaps
            .iter()
            .any(|gap| gap.item.contains("RunTerminal"))
    );
    assert!(report.items.iter().all(|item| item.name != "RunTerminal"));
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
}

// ---------------------------------------------------------------- F04

#[test]
fn f04_s1_interrupt_shows_terminal_then_separate_cleanup() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Interrupt { run });
    let (disposition, _, _) = accepted(&receipt);
    assert_eq!(disposition, &Disposition::InterruptRequested { run });
    assert_eq!(
        h.worker.signals(run),
        vec![
            WorkerSignal::Graceful,
            WorkerSignal::ForceStop,
            WorkerSignal::Cleanup
        ]
    );
    assert_eq!(h.runtime.run(run).unwrap().state, RunState::Cancelling);
    let control = h.worker.reporter(run).unwrap();
    control.report_terminal(run, TerminalState::Interrupted);
    let view = h.runtime.run(run).unwrap();
    assert_eq!(view.state, RunState::Terminal(TerminalState::Interrupted));
    assert_eq!(view.cleanup, CleanupState::Pending);
    control.report_cleanup_complete(run);
    let view = h.runtime.run(run).unwrap();
    assert_eq!(view.cleanup, CleanupState::Complete);
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
    assert_eq!(events_of(&h.runtime, "CleanupCompleted"), 1);
}

#[test]
fn f04_s2_interrupt_without_interruptible_point_is_rejected() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    control.report_interruptible(run, false);
    let receipt = h.runtime.send(Command::Interrupt { run });
    assert_eq!(receipt.rejection(), Some(&Rejection::NoInterruptiblePoint));
    control.report_terminal(run, TerminalState::Succeeded);
    assert_eq!(
        h.runtime.run(run).unwrap().state,
        RunState::Terminal(TerminalState::Succeeded)
    );
}

#[test]
fn f04_s6_interrupt_accepted_but_run_ends_before_take_effect() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Interrupt { run });
    assert!(accepted(&receipt).0 == &Disposition::InterruptRequested { run });
    let control = h.worker.reporter(run).unwrap();
    control.report_terminal(run, TerminalState::Succeeded);
    control.report_cleanup_complete(run);
    control.report_terminal(run, TerminalState::Failed);
    let view = h.runtime.run(run).unwrap();
    assert_eq!(view.state, RunState::Terminal(TerminalState::Succeeded));
    assert_eq!(view.cleanup, CleanupState::Complete);
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
}

#[test]
fn f04_s3_late_result_after_cancel_creates_no_run_or_terminal() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Interrupt { run });
    accepted(&receipt);
    let control = h.worker.reporter(run).unwrap();
    control.report_terminal(run, TerminalState::Interrupted);
    control.report_cleanup_complete(run);
    let before = h.runtime.replay(None, usize::MAX).events.len();
    control.report_late_result(run, ToolCallId("bg-1".into()));
    assert!(
        h.observer
            .items()
            .iter()
            .any(|item| matches!(item, LiveItem::Late { run: r, .. } if *r == run))
    );
    assert_eq!(h.runtime.replay(None, usize::MAX).events.len(), before);
    assert_eq!(events_of(&h.runtime, "RunStarted"), 1);
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
}

#[test]
fn f04_s4_close_rejects_new_commands_and_reports_cleanup_and_persistence() {
    let h = harness();
    let _run = start(&h, "s1", "w1");
    let rejected: Arc<Mutex<Option<CommandReceipt>>> = Arc::new(Mutex::new(None));
    let slot = rejected.clone();
    let runtime = h.runtime.clone();
    h.worker.set_signal_hook(move |_run, signal| {
        if signal == WorkerSignal::ForceStop {
            let receipt = runtime.send(Command::Start {
                session: session("s9"),
                writer: writer("w9"),
                text: "关闭中".into(),
            });
            *slot.lock().unwrap() = Some(receipt);
        }
    });
    let queued = h.runtime.send(Command::Continue {
        session: session("s1"),
        writer: writer("w1"),
        text: "关闭前排队".into(),
    });
    let Some(&Disposition::Queued { input }) = queued.disposition() else {
        panic!("活动运行期间应排队");
    };
    let run = h.runtime.session(&session("s1")).unwrap().active.unwrap();
    let reporter = h.worker.reporter(run).unwrap();
    let approval = reporter
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::Approval {
                    tool_call: ToolCallId("shell-1".into()),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    let report = h.runtime.close();
    let receipt = rejected.lock().unwrap().clone().expect("关闭中提交过命令");
    assert_eq!(receipt.rejection(), Some(&Rejection::RuntimeClosing));
    assert_eq!(report.resources, CleanupOutcome::TimedOut);
    assert_eq!(report.persistence, PersistenceClose::Closed);
    assert_eq!(h.runtime.snapshot().state, RuntimeState::Closed);
    assert_eq!(events_of(&h.runtime, "RuntimeClosed"), 1);
    // 关闭时排队输入被丢弃，不产生后续运行。
    assert!(h.runtime.session(&session("s1")).unwrap().queued.is_empty());
    assert_eq!(h.runtime.run_for_input(input), None);
    assert_eq!(events_of(&h.runtime, "InputDiscarded"), 1);
    // 关闭时待答交互请求以 Cancelled 结束，迟到回复不生效。
    assert_eq!(
        h.runtime.interaction(approval.id).unwrap().status,
        InteractionStatus::Closed(InteractionOutcome::Cancelled)
    );
    assert_eq!(
        h.runtime.respond(approval.id, Reply::Approve),
        ReplyOutcome::NotEffective(ReplyRejection::Cancelled)
    );
    assert_eq!(events_of(&h.runtime, "InteractionClosed"), 1);
    assert!(h.observer.items().iter().any(|item| matches!(
        item,
        LiveItem::Event(RuntimeEvent {
            kind: EventKind::RuntimeClosing,
            ..
        })
    )));

    // 清理已完成时关闭报告 Complete；持久化失败单独报告。
    let h = harness();
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    h.store.fail_close("磁盘只读");
    let report = h.runtime.close();
    assert_eq!(report.resources, CleanupOutcome::Complete);
    assert_eq!(
        report.persistence,
        PersistenceClose::Failed {
            reason: "磁盘只读".into()
        }
    );

    // 关闭不等待在途运行：再次调用重新评估资源清理结果，关闭后的事件记入 undurable。
    let h = harness();
    let run = start(&h, "s1", "w1");
    let first = h.runtime.close();
    assert_eq!(first.resources, CleanupOutcome::TimedOut);
    assert!(h.runtime.snapshot().undurable.is_empty());
    let reporter = h.worker.reporter(run).unwrap();
    reporter.report_terminal(run, TerminalState::Interrupted);
    reporter.report_cleanup_complete(run);
    let second = h.runtime.close();
    assert_eq!(second.resources, CleanupOutcome::Complete);
    assert_eq!(second.persistence, PersistenceClose::Closed);
    assert!(!h.runtime.snapshot().undurable.is_empty());
}

#[test]
fn f04_s5_close_signals_running_worker() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let _ = h.runtime.close();
    assert_eq!(
        h.worker.signals(run),
        vec![
            WorkerSignal::Graceful,
            WorkerSignal::ForceStop,
            WorkerSignal::Cleanup
        ]
    );
}

// ---------------------------------------------------------------- F05

#[test]
fn f05_s1_history_readable_without_unfinished_execution() {
    let h = harness();
    h.store.put_session(
        session("s1"),
        StoredSession {
            history: HistoryAvailability::Readable,
            unfinished: Vec::new(),
        },
    );
    let report = h.runtime.reopen(&session("s1"));
    assert_eq!(report.history, HistoryAvailability::Readable);
    assert_eq!(report.execution, ExecutionRecovery::None);
}

#[test]
fn f05_s2_history_and_execution_recovery_reported_separately() {
    let h = harness();
    h.store.put_session(
        session("s1"),
        StoredSession {
            history: HistoryAvailability::Readable,
            unfinished: vec![StoredExecution {
                id: ExecutionId(1),
                unknown_effects: vec![PendingEffect {
                    tool_call: ToolCallId("t1".into()),
                }],
            }],
        },
    );
    let report = h.runtime.reopen(&session("s1"));
    assert_eq!(report.history, HistoryAvailability::Readable);
    assert_eq!(
        report.execution,
        ExecutionRecovery::AtLeastOnce {
            side_effects: vec![PendingEffect {
                tool_call: ToolCallId("t1".into())
            }]
        }
    );
    assert_eq!(h.store.claims().len(), 1);
}

#[test]
fn f05_s3_unknown_side_effect_is_marked_pending() {
    let h = harness();
    h.store.put_session(
        session("s1"),
        StoredSession {
            history: HistoryAvailability::Readable,
            unfinished: vec![StoredExecution {
                id: ExecutionId(2),
                unknown_effects: vec![PendingEffect {
                    tool_call: ToolCallId("write-file".into()),
                }],
            }],
        },
    );
    let report = h.runtime.reopen(&session("s1"));
    let ExecutionRecovery::AtLeastOnce { side_effects } = report.execution else {
        panic!("应报告至少一次");
    };
    assert_eq!(
        side_effects,
        vec![PendingEffect {
            tool_call: ToolCallId("write-file".into())
        }]
    );
}

#[test]
fn f05_s4_store_sees_unfinished_record_claimed() {
    let h = harness();
    h.store.put_session(
        session("s1"),
        StoredSession {
            history: HistoryAvailability::Readable,
            unfinished: vec![StoredExecution {
                id: ExecutionId(9),
                unknown_effects: Vec::new(),
            }],
        },
    );
    let _ = h.runtime.reopen(&session("s1"));
    let claims = h.store.claims();
    assert_eq!(claims.len(), 1);
    assert_eq!(claims[0].0, session("s1"));
    assert_eq!(claims[0].1, ExecutionId(9));
    assert!(matches!(
        claims[0].2,
        ClaimOutcome::Retained | ClaimOutcome::Released
    ));
}

#[test]
fn f05_s5_corrupted_history_reported_separately_from_recovery() {
    let h = harness();
    h.store.put_session(
        session("s1"),
        StoredSession {
            history: HistoryAvailability::Corrupted,
            unfinished: Vec::new(),
        },
    );
    let report = h.runtime.reopen(&session("s1"));
    assert_eq!(report.history, HistoryAvailability::Corrupted);
    assert_eq!(report.execution, ExecutionRecovery::None);
}

// ---------------------------------------------------------------- F06

#[test]
fn f06_s1_approval_request_carries_ids_and_links() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let view = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::Approval {
                    tool_call: ToolCallId("shell-1".into()),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    assert_eq!(
        view.kind,
        InteractionKind::Approval {
            tool_call: ToolCallId("shell-1".into())
        }
    );
    assert_eq!(view.session, session("s1"));
    assert_eq!(view.run, run);
    let listed = h.runtime.interaction(view.id).unwrap();
    assert_eq!(listed.id, view.id);
    assert_eq!(listed.kind, view.kind);
}

#[test]
fn f06_s2_supplemental_request_carries_identifier_and_wait_point() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let control = h.worker.reporter(run).unwrap();
    let view = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::SupplementalInput {
                    wait_point: WaitPointId(3),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    assert_eq!(
        view.kind,
        InteractionKind::SupplementalInput {
            wait_point: WaitPointId(3)
        }
    );
    assert_eq!(view.session, session("s1"));
    assert_eq!(view.run, run);
    assert_eq!(h.runtime.pending_interactions().len(), 1);
}

#[test]
fn f06_s3_duplicate_and_unknown_replies_do_not_change_settlement() {
    let h = harness();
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
    let first = h.runtime.respond(view.id, Reply::Approve);
    assert_eq!(
        first,
        ReplyOutcome::Closed(InteractionOutcome::Approval { approved: true })
    );
    let again = h.runtime.respond(view.id, Reply::Deny);
    assert_eq!(
        again,
        ReplyOutcome::NotEffective(ReplyRejection::AlreadyClosed)
    );
    let unknown = h.runtime.respond(InteractionId(999), Reply::Approve);
    assert_eq!(
        unknown,
        ReplyOutcome::NotEffective(ReplyRejection::UnknownInteraction)
    );
    assert_eq!(
        h.runtime.interaction(view.id).unwrap().status,
        InteractionStatus::Closed(InteractionOutcome::Approval { approved: true })
    );
}

#[test]
fn f06_s4_late_reply_after_cancel_is_not_effective() {
    let h = harness();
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
    let cancelled = h.runtime.respond(view.id, Reply::Cancel);
    assert_eq!(
        cancelled,
        ReplyOutcome::Closed(InteractionOutcome::Cancelled)
    );
    let late = h.runtime.respond(view.id, Reply::Approve);
    assert_eq!(late, ReplyOutcome::NotEffective(ReplyRejection::Cancelled));
    assert_eq!(
        h.runtime.interaction(view.id).unwrap().status,
        InteractionStatus::Closed(InteractionOutcome::Cancelled)
    );
}

#[test]
fn f06_s5_supplemental_input_becomes_input_and_settles_separately() {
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
    let question = control
        .request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::SupplementalInput {
                    wait_point: WaitPointId(5),
                },
                origin: InteractionOrigin::InProcess,
            },
        )
        .expect("运行活动时创建请求");
    let reply = h
        .runtime
        .respond(question.id, Reply::Input("用 A 方案".into()));
    let ReplyOutcome::Closed(InteractionOutcome::Input { input }) = reply else {
        panic!("补充输入应结算为输入");
    };
    assert_eq!(h.runtime.input_origin(input), Some(WaitPointId(5)));
    assert_eq!(
        h.runtime.interaction(approval.id).unwrap().status,
        InteractionStatus::Pending
    );
    let accepted = h.observer.items().into_iter().any(|item| {
        matches!(
            item,
            LiveItem::Event(RuntimeEvent {
                kind: EventKind::InputAccepted {
                    input: id,
                    wait_point: Some(WaitPointId(5))
                },
                ..
            }) if id == input
        )
    });
    assert!(accepted);
    let denied = h.runtime.respond(approval.id, Reply::Deny);
    assert_eq!(
        denied,
        ReplyOutcome::Closed(InteractionOutcome::Approval { approved: false })
    );
}

#[test]
fn f06_s6_timeout_leaves_request_pending_not_settled() {
    let h = harness();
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
    let timed = h.runtime.time_out(view.id).unwrap();
    assert_eq!(timed.status, InteractionStatus::TimedOutPending);
    assert!(matches!(
        timed.status,
        InteractionStatus::Pending | InteractionStatus::TimedOutPending
    ));
    assert!(!matches!(timed.status, InteractionStatus::Closed(_)));
    assert_eq!(h.runtime.pending_interactions().len(), 1);
}

// ---------------------------------------------------------------- F07

#[test]
fn f07_s1_second_writer_is_rejected_or_reported() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Input {
        session: session("s1"),
        writer: writer("w2"),
        text: "另一个写者".into(),
    });
    assert_eq!(
        receipt.rejection(),
        Some(&Rejection::WriterConflict {
            held_by: writer("w1")
        })
    );
    assert_eq!(h.runtime.session(&session("s1")).unwrap().active, Some(run));
    assert_eq!(events_of(&h.runtime, "InputAccepted"), 0);
    assert_eq!(events_of(&h.runtime, "RunStarted"), 1);
}

#[test]
fn f07_s2_input_during_cleanup_is_rejected_or_queued_for_next() {
    let h = harness();
    let run = start(&h, "s1", "w1");
    let receipt = h.runtime.send(Command::Interrupt { run });
    accepted(&receipt);
    let view = h.runtime.session(&session("s1")).unwrap();
    assert!(view.cleaning);
    let input = h.runtime.send(Command::Input {
        session: session("s1"),
        writer: writer("w1"),
        text: "清理期输入".into(),
    });
    let (disposition, _, _) = accepted(&input);
    let Disposition::Queued { input } = *disposition else {
        panic!("最小实现排到下一轮");
    };
    let control = h.worker.reporter(run).unwrap();
    control.report_terminal(run, TerminalState::Interrupted);
    assert_eq!(h.runtime.run_for_input(input), None);
    control.report_cleanup_complete(run);
    let next = h
        .runtime
        .run_for_input(input)
        .expect("清理完成后排到下一轮");
    assert_eq!(h.runtime.run(next).unwrap().state, RunState::Running);
}

// ---------------------------------------------------------------- F08

#[test]
fn f08_s1_capability_set_is_queryable() {
    let h = harness();
    let set = h.runtime.capabilities();
    assert_eq!(set.entries, capabilities());
}

#[test]
fn f08_s2_capabilities_invoked_and_released_old_cleanup_does_not_affect_new_run() {
    let h = harness();
    let first = start(&h, "s1", "w1");
    assert_eq!(h.provider.invoked().len(), 4);
    assert!(h.provider.invoked().iter().all(|(_, run)| *run == first));
    let receipt = h.runtime.send(Command::Interrupt { run: first });
    accepted(&receipt);
    let control = h.worker.reporter(first).unwrap();
    control.report_terminal(first, TerminalState::Interrupted);
    control.report_cleanup_complete(first);
    assert!(h.provider.released().contains(&(
        capabilities(),
        ReleaseCause::RunEnded(TerminalState::Interrupted)
    )));
    let second = start(&h, "s1", "w1");
    assert!(h.provider.invoked().iter().any(|(_, run)| *run == second));
    // 旧任务的迟到清理发生：重复的清理完成与迟到结果只关联旧运行。
    control.report_cleanup_complete(first);
    control.report_late_result(first, ToolCallId("old".into()));
    let view = h.runtime.run(second).unwrap();
    assert_eq!(view.state, RunState::Running);
    assert_eq!(view.cleanup, CleanupState::Pending);
    assert_eq!(events_of(&h.runtime, "RunTerminal"), 1);
    assert!(
        h.observer
            .items()
            .iter()
            .any(|item| matches!(item, LiveItem::Late { run, .. } if *run == first))
    );
    let control_second = h.worker.reporter(second).unwrap();
    control_second.report_terminal(second, TerminalState::Succeeded);
    assert_eq!(
        h.runtime.run(second).unwrap().state,
        RunState::Terminal(TerminalState::Succeeded)
    );
}

#[test]
fn f08_s3_observation_data_carries_links_scope_and_gaps() {
    let h = harness();
    h.telemetry.lose_matching("RunStarted");
    let run = start(&h, "s1", "w1");
    finish(&h, run, TerminalState::Succeeded);
    let report = h.runtime.telemetry();
    assert!(!report.items.is_empty());
    assert!(
        report
            .gaps
            .iter()
            .any(|gap| gap.item.contains("RunStarted"))
    );
    let replay = h.runtime.replay(None, usize::MAX);
    for event in &replay.events {
        assert!(matches!(
            event.seq.scope,
            EventScope::Runtime | EventScope::Session(_)
        ));
        if let Some(run_id) = event.run {
            assert_eq!(run_id, run);
        }
    }
}
