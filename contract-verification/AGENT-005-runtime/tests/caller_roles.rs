//! 方案设计中的各角色使用方代码，按契约骨架原样可编译、可运行。

mod common;

use agent005_runtime_contract::contract::*;
use agent005_runtime_contract::stubs::*;
use common::*;
use std::sync::Arc;

/// 应用调用方：创建运行时、提交与撤回命令、查询运行与队列、中断、关闭、重开恢复（F01、F02、F04、F05、F07、F08）。
fn application_caller(h: &Harness) {
    let _capabilities: CapabilitySet = h.runtime.capabilities();

    let receipt = h.runtime.send(Command::Start {
        session: session("s1"),
        writer: writer("w1"),
        text: "整理这份文档".into(),
    });
    let run = match receipt.outcome {
        CommandOutcome::Accepted {
            disposition: Disposition::Started { run },
            ..
        } => run,
        _ => return,
    };
    let _view: RunView = h.runtime.run(run).expect("运行视图");

    let queued = h.runtime.send(Command::Continue {
        session: session("s1"),
        writer: writer("w1"),
        text: "再看一遍".into(),
    });
    let queued_input = match queued.outcome {
        CommandOutcome::Accepted {
            disposition: Disposition::Queued { input },
            ..
        } => Some(input),
        _ => None,
    };
    if let Some(input) = queued_input {
        let _next: Option<RunId> = h.runtime.run_for_input(input);
        let withdraw = h.runtime.send(Command::Withdraw { input });
        let _withdrawn = withdraw.disposition();
    }
    let intake = h.runtime.send(Command::Input {
        session: session("s1"),
        writer: writer("w1"),
        text: "补充一句".into(),
    });
    let _into = intake.disposition();

    let second = h.runtime.send(Command::Input {
        session: session("s1"),
        writer: writer("w2"),
        text: "另一个写者".into(),
    });
    let _conflict: Option<&Rejection> = second.rejection();

    let interrupt = h.runtime.send(Command::Interrupt { run });
    let _requested = interrupt.disposition();
    let _snapshot: RuntimeSnapshot = h.runtime.snapshot();
    let _session: Option<SessionView> = h.runtime.session(&session("s1"));

    let _recovery: RecoveryReport = h.runtime.reopen(&session("s1"));
    let _close: CloseReport = h.runtime.close();
}

/// 前端与观察方：订阅实时事件、回放持久事件、读取快照与运行状态（F01、F02、F03、F04、F07）。
fn frontend_and_viewer(h: &Harness, observer: Arc<dyn LiveObserver>) {
    let _subscription: SubscriptionId = h.runtime.subscribe(observer);
    let batch: ReplayBatch = h.runtime.replay(None, 50);
    for event in &batch.events {
        let _scope = &event.seq.scope;
        let _number = event.seq.number;
        let _links = (event.session.as_ref(), event.run, event.command);
        match &event.kind {
            EventKind::RunStarted => {}
            EventKind::RunTerminal { state } => {
                let _terminal = *state;
            }
            EventKind::CleanupCompleted => {}
            EventKind::InteractionRequested { interaction } => {
                let _kind = &interaction.kind;
                let _origin = interaction.origin;
            }
            _ => {}
        }
    }
    if let Some(cursor) = batch.next.clone() {
        let _more: ReplayBatch = h.runtime.replay(Some(cursor), 50);
    }
    let _run_view: Option<RunView> = h.runtime.run(RunId(1));
    let _session_view: Option<SessionView> = h.runtime.session(&session("s1"));
    let _state: RuntimeState = h.runtime.snapshot().state;
}

/// 审批与补充输入提供方：读取请求、返回决定与补充输入、撤回决定（F06）。
fn interaction_provider(h: &Harness) {
    for request in h.runtime.pending_interactions() {
        match &request.kind {
            InteractionKind::Approval { tool_call } => {
                let _ = tool_call;
                let _approve = Reply::Approve;
                let _deny = Reply::Deny;
                let _outcome: ReplyOutcome = h.runtime.respond(request.id, _approve);
                let _cancelled: ReplyOutcome = h.runtime.respond(request.id, Reply::Cancel);
            }
            InteractionKind::SupplementalInput { wait_point } => {
                let _ = wait_point;
                let outcome = h.runtime.respond(request.id, Reply::Input("选 B".into()));
                if let ReplyOutcome::Closed(InteractionOutcome::Input { input }) = outcome {
                    let _origin: Option<WaitPointId> = h.runtime.input_origin(input);
                }
            }
        }
    }
    let _cancel = Reply::Cancel;
}

/// 能力提供方：实现 `CapabilityProvider`，被通知能力调用与释放（F08）。
struct MyProvider;

impl CapabilityProvider for MyProvider {
    fn invoked(&self, _entry: &CapabilityEntry, _run: RunId) {}
    fn released(&self, _entries: &[CapabilityEntry], _cause: ReleaseCause) {}
}

/// 持久存储方：实现 `DurableStore`，保存记录，重开时提供会话与未完成执行（F05）。
struct MyStore;

impl SessionHistoryStore for MyStore {
    fn load_session(&self, _session: &SessionId) -> StoredSession {
        StoredSession {
            history: HistoryAvailability::Readable,
            unfinished: vec![StoredExecution {
                id: ExecutionId(1),
                unknown_effects: vec![PendingEffect {
                    tool_call: ToolCallId("t-1".into()),
                }],
            }],
        }
    }
}

impl ExecutionClaimer for MyStore {
    fn claim_execution(&self, _session: &SessionId, execution: ExecutionId) -> ClaimOutcome {
        let _ = execution;
        ClaimOutcome::Released
    }
}

impl RecordSink for MyStore {
    fn record(&self, event: &RuntimeEvent) -> RecordOutcome {
        let _seq = &event.seq;
        RecordOutcome::Stored
    }
}

impl StoreCloser for MyStore {
    fn close(&self) -> Result<(), String> {
        Ok(())
    }
}

/// 运行组件与后台工作方：实现 `RunWorker`，收到运行指派与宽限、强制停止、清理信号，经 `RunReporter` 报告（F04、F06、F08）。
struct MyWorker;

impl RunWorker for MyWorker {
    fn start(&self, assignment: RunAssignment, reporter: Arc<dyn RunReporter>) {
        let run = assignment.run;
        reporter.report_interruptible(run, true);
        if let Some(request) = reporter.request_interaction(
            run,
            InteractionProposal {
                kind: InteractionKind::Approval {
                    tool_call: ToolCallId("shell-1".into()),
                },
                origin: InteractionOrigin::InProcess,
            },
        ) {
            let _id: InteractionId = request.id;
        }
        reporter.report_terminal(run, TerminalState::Succeeded);
        reporter.report_duplicate_state(EventSeq {
            scope: EventScope::Session(assignment.session),
            number: 1,
        });
        reporter.report_cleanup_complete(run);
        reporter.report_late_result(run, ToolCallId("bg-1".into()));
    }

    fn signal(&self, run: RunId, signal: WorkerSignal) {
        match signal {
            WorkerSignal::Graceful => {}
            WorkerSignal::ForceStop => {}
            WorkerSignal::Cleanup => {}
        }
        let _run = run;
    }
}

/// 观察与评价方：读取遥测与权威事件，核对关联与测量缺口（F01、F03、F08）。
fn observer_and_evaluator(h: &Harness) {
    let telemetry: TelemetryReport = h.runtime.telemetry();
    for gap in &telemetry.gaps {
        let _missing = &gap.item;
    }
    let replay: ReplayBatch = h.runtime.replay(None, 100);
    for event in &replay.events {
        let _linked = (event.seq.scope.clone(), event.run, event.session.clone());
    }
}

/// 应用调用方还可以用一条命令关闭运行时（F04）。
fn close_by_command(runtime: &Arc<dyn Runtime>) {
    let receipt = runtime.send(Command::Close);
    let _closing = receipt.disposition();
}

#[test]
fn roles_use_the_contract_as_written() {
    let h = harness();
    application_caller(&h);
    let h = harness();
    frontend_and_viewer(&h, RecordingObserver::new());
    let h = harness();
    interaction_provider(&h);
    MyProvider.invoked(
        &CapabilityEntry {
            kind: CapabilityKind::Model,
            name: "m".into(),
        },
        RunId(1),
    );
    let _stored = MyStore.load_session(&session("s1"));
    let worker = Arc::new(MyWorker);
    assert!(Arc::strong_count(&worker) >= 1);
    let h = harness();
    observer_and_evaluator(&h);
    close_by_command(&h.runtime);
}
