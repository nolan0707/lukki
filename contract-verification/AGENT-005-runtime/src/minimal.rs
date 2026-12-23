//! 只为跑通契约验证用例的最简实现。单把锁，同步返回，不考虑性能；每条规则标注对应需求。
//! 不是任何能力 Crate 的实现，设计确认后不迁入 `crates/`。
//!
//! 实现者对端口的调用都在释放内部锁之后进行，端口可以同步调用 Runtime 或回调 `RunReporter`。
//! 最简实现不设计时器：宽限期为 0，取消时依次发出宽限、强制停止与清理信号，终态与清理完成由运行组件报告。

use crate::contract::*;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct QueuedInput {
    input: InputId,
    command: Option<CommandId>,
}

struct SessionState {
    writer: Option<WriterId>,
    active: Option<RunId>,
    cleaning: bool,
    queue: VecDeque<QueuedInput>,
}

struct RunRecord {
    session: SessionId,
    command: Option<CommandId>,
    input: Option<InputId>,
    state: RunState,
    cleanup: CleanupState,
    cancel_requested: bool,
    interruptible: bool,
}

struct InteractionRecord {
    kind: InteractionKind,
    session: SessionId,
    run: RunId,
    origin: InteractionOrigin,
    status: InteractionStatus,
}

struct Inner {
    config: RuntimeConfig,
    state: RuntimeState,
    next_command: u64,
    next_run: u64,
    next_input: u64,
    next_interaction: u64,
    next_subscription: u64,
    runtime_seq: u64,
    session_seq: HashMap<SessionId, u64>,
    sessions: HashMap<SessionId, SessionState>,
    runs: HashMap<RunId, RunRecord>,
    interactions: HashMap<InteractionId, InteractionRecord>,
    input_origin: HashMap<InputId, WaitPointId>,
    run_for_input: HashMap<InputId, RunId>,
    events: Vec<RuntimeEvent>,
    undurable: Vec<EventSeq>,
    subscribers: HashMap<SubscriptionId, Arc<dyn LiveObserver>>,
    telemetry_items: Vec<TelemetryItem>,
    telemetry_gaps: Vec<MeasurementGap>,
    persistence_close: Option<PersistenceClose>,
}

enum Effect {
    Record(RuntimeEvent),
    NotifyLive(LiveItem),
    Telemetry(TelemetryItem),
    ProviderInvoked(CapabilityEntry, RunId),
    ProviderReleased(Vec<CapabilityEntry>, ReleaseCause),
    WorkerStart(RunAssignment),
    WorkerSignal(RunId, WorkerSignal),
}

pub struct MinimalRuntime {
    core: Arc<Core>,
}

pub(crate) struct Core {
    capabilities: Vec<CapabilityEntry>,
    ports: RuntimePorts,
    inner: Mutex<Inner>,
}

impl MinimalRuntime {
    /// 创建 Runtime 并记录所用能力集合（F08-S1、F01-S1）。
    pub fn create(
        config: RuntimeConfig,
        capabilities: Vec<CapabilityEntry>,
        ports: RuntimePorts,
    ) -> MinimalRuntime {
        let inner = Inner {
            config,
            state: RuntimeState::Open,
            next_command: 1,
            next_run: 1,
            next_input: 1,
            next_interaction: 1,
            next_subscription: 1,
            runtime_seq: 0,
            session_seq: HashMap::new(),
            sessions: HashMap::new(),
            runs: HashMap::new(),
            interactions: HashMap::new(),
            input_origin: HashMap::new(),
            run_for_input: HashMap::new(),
            events: Vec::new(),
            undurable: Vec::new(),
            subscribers: HashMap::new(),
            telemetry_items: Vec::new(),
            telemetry_gaps: Vec::new(),
            persistence_close: None,
        };
        MinimalRuntime {
            core: Arc::new(Core {
                capabilities,
                ports,
                inner: Mutex::new(inner),
            }),
        }
    }

    pub fn capabilities(&self) -> CapabilitySet {
        CapabilitySet {
            entries: self.core.capabilities.clone(),
        }
    }

    pub fn send(&self, command: Command) -> CommandReceipt {
        match command {
            Command::Close => self.close_command(),
            other => {
                let mut effects = Vec::new();
                let receipt = {
                    let mut inner = self.core.lock();
                    self.core.send_locked(&mut inner, &mut effects, other)
                };
                run_effects(&self.core, effects);
                receipt
            }
        }
    }

    pub fn run(&self, run: RunId) -> Option<RunView> {
        let inner = self.core.lock();
        inner.runs.get(&run).map(|record| RunView {
            run,
            session: record.session.clone(),
            command: record.command,
            input: record.input,
            state: record.state,
            cleanup: record.cleanup,
        })
    }

    pub fn run_for_input(&self, input: InputId) -> Option<RunId> {
        self.core.lock().run_for_input.get(&input).copied()
    }

    pub fn input_origin(&self, input: InputId) -> Option<WaitPointId> {
        self.core.lock().input_origin.get(&input).copied()
    }

    pub fn session(&self, session: &SessionId) -> Option<SessionView> {
        let inner = self.core.lock();
        inner.sessions.get(session).map(|state| SessionView {
            session: session.clone(),
            active: state.active,
            queued: state.queue.iter().map(|q| q.input).collect(),
            cleaning: state.cleaning,
        })
    }

    pub fn snapshot(&self) -> RuntimeSnapshot {
        let inner = self.core.lock();
        let mut sessions: Vec<SessionView> = inner
            .sessions
            .iter()
            .map(|(session, state)| SessionView {
                session: session.clone(),
                active: state.active,
                queued: state.queue.iter().map(|q| q.input).collect(),
                cleaning: state.cleaning,
            })
            .collect();
        sessions.sort_by(|a, b| a.session.cmp(&b.session));
        RuntimeSnapshot {
            state: inner.state,
            undurable: inner.undurable.clone(),
            sessions,
        }
    }

    pub fn interaction(&self, id: InteractionId) -> Option<InteractionView> {
        self.core.lock().view(id)
    }

    pub fn pending_interactions(&self) -> Vec<InteractionView> {
        let inner = self.core.lock();
        let mut ids: Vec<InteractionId> = inner.interactions.keys().copied().collect();
        ids.sort_by_key(|id| id.0);
        ids.into_iter()
            .filter_map(|id| inner.view(id))
            .filter(|view| {
                matches!(
                    view.status,
                    InteractionStatus::Pending | InteractionStatus::TimedOutPending
                )
            })
            .collect()
    }

    pub fn respond(&self, interaction: InteractionId, reply: Reply) -> ReplyOutcome {
        let mut effects = Vec::new();
        let outcome = {
            let mut inner = self.core.lock();
            self.core
                .respond_locked(&mut inner, &mut effects, interaction, reply)
        };
        run_effects(&self.core, effects);
        outcome
    }

    /// 等待点计时到期时由外部计时源调用；只把待定请求标为超时待定，不结算（F06-S6）。
    pub fn time_out(&self, interaction: InteractionId) -> Option<InteractionView> {
        let mut inner = self.core.lock();
        if let Some(record) = inner.interactions.get_mut(&interaction)
            && matches!(record.status, InteractionStatus::Pending)
        {
            record.status = InteractionStatus::TimedOutPending;
        }
        inner.view(interaction)
    }

    pub fn subscribe(&self, observer: Arc<dyn LiveObserver>) -> SubscriptionId {
        let mut inner = self.core.lock();
        let id = SubscriptionId(inner.next_subscription);
        inner.next_subscription += 1;
        inner.subscribers.insert(id, observer);
        id
    }

    pub fn unsubscribe(&self, id: SubscriptionId) {
        self.core.lock().subscribers.remove(&id);
    }

    pub fn replay(&self, after: Option<EventCursor>, limit: usize) -> ReplayBatch {
        let inner = self.core.lock();
        let start = match after {
            None => 0,
            Some(EventCursor(seq)) => inner
                .events
                .iter()
                .position(|event| event.seq == seq)
                .map_or(inner.events.len(), |index| index + 1),
        };
        let slice: Vec<RuntimeEvent> = inner
            .events
            .iter()
            .skip(start)
            .take(limit)
            .cloned()
            .collect();
        let next = if start + slice.len() < inner.events.len() {
            slice.last().map(|event| EventCursor(event.seq.clone()))
        } else {
            None
        };
        ReplayBatch {
            events: slice,
            next,
        }
    }

    /// 重开后分别报告历史可读性与执行恢复（F05）。
    pub fn reopen(&self, session: &SessionId) -> RecoveryReport {
        let stored = self.core.ports.store.load_session(session);
        let mut side_effects = Vec::new();
        for execution in &stored.unfinished {
            self.core.ports.store.claim_execution(session, execution.id);
            side_effects.extend(execution.unknown_effects.iter().cloned());
        }
        let execution = if stored.unfinished.is_empty() {
            ExecutionRecovery::None
        } else {
            ExecutionRecovery::AtLeastOnce { side_effects }
        };
        RecoveryReport {
            history: stored.history,
            execution,
        }
    }

    pub fn telemetry(&self) -> TelemetryReport {
        let inner = self.core.lock();
        TelemetryReport {
            items: inner.telemetry_items.clone(),
            gaps: inner.telemetry_gaps.clone(),
        }
    }

    /// 关闭 Runtime（F04-S4）。首次调用执行关闭步骤；之后的调用只重新评估资源清理结果。
    pub fn close(&self) -> CloseReport {
        let first = {
            let mut inner = self.core.lock();
            if inner.state == RuntimeState::Open {
                inner.state = RuntimeState::Closing;
                true
            } else {
                false
            }
        };
        if first {
            let mut effects = Vec::new();
            {
                let mut inner = self.core.lock();
                let seq = inner.next_seq(None);
                inner.push_event(
                    &mut effects,
                    seq,
                    None,
                    None,
                    None,
                    EventKind::RuntimeClosing,
                );
                let mut pending: Vec<InteractionId> = inner
                    .interactions
                    .iter()
                    .filter(|(_, record)| {
                        matches!(
                            record.status,
                            InteractionStatus::Pending | InteractionStatus::TimedOutPending
                        )
                    })
                    .map(|(id, _)| *id)
                    .collect();
                pending.sort_by_key(|id| id.0);
                for pending_id in pending {
                    close_interaction(&mut inner, &mut effects, pending_id);
                }
                let mut sessions: Vec<SessionId> = inner.sessions.keys().cloned().collect();
                sessions.sort();
                for session in sessions {
                    let Some(state) = inner.sessions.get_mut(&session) else {
                        continue;
                    };
                    let discarded: Vec<QueuedInput> = state.queue.drain(..).collect();
                    for queued in discarded {
                        let seq = inner.next_seq(Some(&session));
                        inner.push_event(
                            &mut effects,
                            seq,
                            Some(session.clone()),
                            None,
                            queued.command,
                            EventKind::InputDiscarded {
                                input: queued.input,
                            },
                        );
                    }
                }
                let mut active: Vec<RunId> = inner
                    .runs
                    .iter()
                    .filter(|(_, record)| {
                        matches!(record.state, RunState::Running | RunState::Cancelling)
                    })
                    .map(|(run, _)| *run)
                    .collect();
                active.sort_by_key(|run| run.0);
                for run in active {
                    if let Some(record) = inner.runs.get_mut(&run) {
                        record.cancel_requested = true;
                        if record.state == RunState::Running {
                            record.state = RunState::Cancelling;
                        }
                    }
                    effects.push(Effect::WorkerSignal(run, WorkerSignal::Graceful));
                    effects.push(Effect::WorkerSignal(run, WorkerSignal::ForceStop));
                    effects.push(Effect::WorkerSignal(run, WorkerSignal::Cleanup));
                }
            }
            run_effects(&self.core, effects);

            let mut effects = Vec::new();
            {
                let mut inner = self.core.lock();
                inner.state = RuntimeState::Closed;
                let capabilities = self.core.capabilities.clone();
                effects.push(Effect::ProviderReleased(
                    capabilities,
                    ReleaseCause::RuntimeClosed,
                ));
                let seq = inner.next_seq(None);
                inner.push_event(
                    &mut effects,
                    seq,
                    None,
                    None,
                    None,
                    EventKind::RuntimeClosed,
                );
            }
            run_effects(&self.core, effects);

            let persistence = match self.core.ports.store.close() {
                Ok(()) => PersistenceClose::Closed,
                Err(reason) => PersistenceClose::Failed { reason },
            };
            self.core.lock().persistence_close = Some(persistence);
        }

        let inner = self.core.lock();
        let resources = if inner
            .runs
            .values()
            .any(|record| record.cleanup == CleanupState::Pending)
        {
            CleanupOutcome::TimedOut
        } else {
            CleanupOutcome::Complete
        };
        let persistence = inner
            .persistence_close
            .clone()
            .unwrap_or(PersistenceClose::InProgress);
        CloseReport {
            resources,
            persistence,
        }
    }

    fn close_command(&self) -> CommandReceipt {
        let command = {
            let mut inner = self.core.lock();
            let command = CommandId(inner.next_command);
            inner.next_command += 1;
            let state = inner.state;
            if state == RuntimeState::Closed {
                return CommandReceipt {
                    command,
                    outcome: CommandOutcome::Rejected(Rejection::RuntimeClosed),
                };
            }
            command
        };
        let _ = self.close();
        CommandReceipt {
            command,
            outcome: CommandOutcome::Accepted {
                session: None,
                run: None,
                disposition: Disposition::Closing,
            },
        }
    }
}

impl Inner {
    fn next_seq(&mut self, session: Option<&SessionId>) -> EventSeq {
        match session {
            None => {
                self.runtime_seq += 1;
                EventSeq {
                    scope: EventScope::Runtime,
                    number: self.runtime_seq,
                }
            }
            Some(session) => {
                let counter = self.session_seq.entry(session.clone()).or_insert(0);
                *counter += 1;
                EventSeq {
                    scope: EventScope::Session(session.clone()),
                    number: *counter,
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_event(
        &mut self,
        effects: &mut Vec<Effect>,
        seq: EventSeq,
        session: Option<SessionId>,
        run: Option<RunId>,
        command: Option<CommandId>,
        kind: EventKind,
    ) {
        let event = RuntimeEvent {
            seq,
            session,
            run,
            command,
            kind,
        };
        self.events.push(event.clone());
        effects.push(Effect::Record(event.clone()));
        effects.push(Effect::Telemetry(TelemetryItem {
            name: event_name(&event.kind).to_owned(),
            run,
        }));
        effects.push(Effect::NotifyLive(LiveItem::Event(event)));
    }

    fn view(&self, id: InteractionId) -> Option<InteractionView> {
        self.interactions.get(&id).map(|record| InteractionView {
            id,
            kind: record.kind.clone(),
            session: record.session.clone(),
            run: record.run,
            origin: record.origin,
            status: record.status.clone(),
        })
    }
}

/// 关闭时结束一条待答交互请求：状态改为已结束，发 `InteractionClosed` 事件。
fn close_interaction(inner: &mut Inner, effects: &mut Vec<Effect>, id: InteractionId) {
    let Some(record) = inner.interactions.get_mut(&id) else {
        return;
    };
    if !matches!(
        record.status,
        InteractionStatus::Pending | InteractionStatus::TimedOutPending
    ) {
        return;
    }
    let session = record.session.clone();
    let run = record.run;
    record.status = InteractionStatus::Closed(InteractionOutcome::Cancelled);
    let seq = inner.next_seq(Some(&session));
    let command = None;
    inner.push_event(
        effects,
        seq,
        Some(session),
        Some(run),
        command,
        EventKind::InteractionClosed {
            interaction: id,
            outcome: InteractionOutcome::Cancelled,
        },
    );
}

impl Core {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().expect("最小实现内部锁")
    }

    fn send_locked(
        &self,
        inner: &mut Inner,
        effects: &mut Vec<Effect>,
        command: Command,
    ) -> CommandReceipt {
        let command_id = CommandId(inner.next_command);
        inner.next_command += 1;

        if inner.state == RuntimeState::Closed {
            return CommandReceipt {
                command: command_id,
                outcome: CommandOutcome::Rejected(Rejection::RuntimeClosed),
            };
        }
        if inner.state == RuntimeState::Closing {
            return CommandReceipt {
                command: command_id,
                outcome: CommandOutcome::Rejected(Rejection::RuntimeClosing),
            };
        }

        match command {
            Command::Start {
                session,
                writer,
                text,
            } => {
                if session.0.is_empty() {
                    return rejected(
                        command_id,
                        Rejection::InvalidCommand {
                            reason: "会话标识为空".into(),
                        },
                    );
                }
                let _ = text;
                self.submit_run_like(inner, effects, command_id, session, writer, None)
            }
            Command::Continue {
                session,
                writer,
                text,
            } => {
                if session.0.is_empty() {
                    return rejected(
                        command_id,
                        Rejection::InvalidCommand {
                            reason: "会话标识为空".into(),
                        },
                    );
                }
                if !inner.runs.values().any(|record| record.session == session) {
                    return rejected(command_id, Rejection::NoPreviousRun);
                }
                let _ = text;
                self.submit_run_like(inner, effects, command_id, session, writer, None)
            }
            Command::Input {
                session,
                writer,
                text,
            } => {
                if session.0.is_empty() {
                    return rejected(
                        command_id,
                        Rejection::InvalidCommand {
                            reason: "会话标识为空".into(),
                        },
                    );
                }
                let _ = text;
                self.submit_run_like(inner, effects, command_id, session, writer, Some(()))
            }
            Command::Withdraw { input } => {
                let mut found: Option<SessionId> = None;
                for (session, state) in inner.sessions.iter_mut() {
                    if let Some(index) = state.queue.iter().position(|q| q.input == input) {
                        state.queue.remove(index);
                        found = Some(session.clone());
                        break;
                    }
                }
                match found {
                    Some(session) => {
                        let seq = inner.next_seq(Some(&session));
                        inner.push_event(
                            effects,
                            seq,
                            Some(session.clone()),
                            None,
                            Some(command_id),
                            EventKind::InputWithdrawn { input },
                        );
                        CommandReceipt {
                            command: command_id,
                            outcome: CommandOutcome::Accepted {
                                session: Some(session),
                                run: None,
                                disposition: Disposition::Withdrawn { input },
                            },
                        }
                    }
                    None => rejected(command_id, Rejection::UnknownInput),
                }
            }
            Command::Interrupt { run } => {
                let Some(record) = inner.runs.get(&run) else {
                    return rejected(command_id, Rejection::UnknownRun);
                };
                match record.state {
                    RunState::Running => {}
                    RunState::Cancelling => {
                        return rejected(command_id, Rejection::AlreadyStopping);
                    }
                    RunState::Terminal(_) => {
                        return rejected(command_id, Rejection::RunEnded);
                    }
                }
                if !record.interruptible {
                    return rejected(command_id, Rejection::NoInterruptiblePoint);
                }
                let session = record.session.clone();
                let record = inner.runs.get_mut(&run).expect("运行存在");
                record.cancel_requested = true;
                record.state = RunState::Cancelling;
                if let Some(state) = inner.sessions.get_mut(&session) {
                    state.cleaning = true;
                }
                let seq = inner.next_seq(Some(&session));
                inner.push_event(
                    effects,
                    seq,
                    Some(session.clone()),
                    Some(run),
                    Some(command_id),
                    EventKind::InterruptAccepted { run },
                );
                effects.push(Effect::WorkerSignal(run, WorkerSignal::Graceful));
                effects.push(Effect::WorkerSignal(run, WorkerSignal::ForceStop));
                effects.push(Effect::WorkerSignal(run, WorkerSignal::Cleanup));
                CommandReceipt {
                    command: command_id,
                    outcome: CommandOutcome::Accepted {
                        session: Some(session),
                        run: Some(run),
                        disposition: Disposition::InterruptRequested { run },
                    },
                }
            }
            Command::Close => unreachable!("Close 在 Runtime::send 中单独处理"),
        }
    }

    fn submit_run_like(
        &self,
        inner: &mut Inner,
        effects: &mut Vec<Effect>,
        command_id: CommandId,
        session: SessionId,
        writer: WriterId,
        supplemental: Option<()>,
    ) -> CommandReceipt {
        let active_count = inner
            .runs
            .values()
            .filter(|record| matches!(record.state, RunState::Running | RunState::Cancelling))
            .count();
        let session_active = inner.sessions.get(&session).and_then(|state| state.active);
        if let Some(capacity) = inner.config.capacity
            && active_count >= capacity
            && session_active.is_none()
        {
            return rejected(command_id, Rejection::CapacityFull);
        }
        if !inner.config.allow_parallel_sessions && active_count >= 1 && session_active.is_none() {
            return rejected(command_id, Rejection::ParallelNotAllowed);
        }
        let entry = inner
            .sessions
            .entry(session.clone())
            .or_insert(SessionState {
                writer: None,
                active: None,
                cleaning: false,
                queue: VecDeque::new(),
            });
        match &entry.writer {
            None => entry.writer = Some(writer.clone()),
            Some(held) if held != &writer => {
                return rejected(
                    command_id,
                    Rejection::WriterConflict {
                        held_by: held.clone(),
                    },
                );
            }
            Some(_) => {}
        }
        let active = entry.active;
        let cleaning = entry.cleaning;
        if let Some(run) = active {
            if supplemental.is_some() && !cleaning {
                let input = InputId(inner.next_input);
                inner.next_input += 1;
                let seq = inner.next_seq(Some(&session));
                inner.push_event(
                    effects,
                    seq,
                    Some(session.clone()),
                    Some(run),
                    Some(command_id),
                    EventKind::InputAccepted {
                        input,
                        wait_point: None,
                    },
                );
                return CommandReceipt {
                    command: command_id,
                    outcome: CommandOutcome::Accepted {
                        session: Some(session),
                        run: Some(run),
                        disposition: Disposition::IntoCurrent { run },
                    },
                };
            }
            let input = InputId(inner.next_input);
            inner.next_input += 1;
            if let Some(state) = inner.sessions.get_mut(&session) {
                state.queue.push_back(QueuedInput {
                    input,
                    command: Some(command_id),
                });
            }
            let seq = inner.next_seq(Some(&session));
            inner.push_event(
                effects,
                seq,
                Some(session.clone()),
                Some(run),
                Some(command_id),
                EventKind::InputQueued { input },
            );
            return CommandReceipt {
                command: command_id,
                outcome: CommandOutcome::Accepted {
                    session: Some(session),
                    run: None,
                    disposition: Disposition::Queued { input },
                },
            };
        }
        let input = InputId(inner.next_input);
        inner.next_input += 1;
        if let Some(state) = inner.sessions.get_mut(&session) {
            state.queue.push_back(QueuedInput {
                input,
                command: Some(command_id),
            });
        }
        self.start_next_queued(inner, effects, &session);
        CommandReceipt {
            command: command_id,
            outcome: CommandOutcome::Accepted {
                session: Some(session),
                run: inner.run_for_input.get(&input).copied(),
                disposition: inner
                    .run_for_input
                    .get(&input)
                    .copied()
                    .map_or(Disposition::Queued { input }, |run| Disposition::Started {
                        run,
                    }),
            },
        }
    }

    fn start_next_queued(&self, inner: &mut Inner, effects: &mut Vec<Effect>, session: &SessionId) {
        if inner.state != RuntimeState::Open {
            return;
        }
        let Some(state) = inner.sessions.get(session) else {
            return;
        };
        if state.active.is_some() || state.cleaning {
            return;
        }
        let Some(next) = inner
            .sessions
            .get_mut(session)
            .and_then(|state| state.queue.pop_front())
        else {
            return;
        };
        let run = RunId(inner.next_run);
        inner.next_run += 1;
        inner.runs.insert(
            run,
            RunRecord {
                session: session.clone(),
                command: next.command,
                input: Some(next.input),
                state: RunState::Running,
                cleanup: CleanupState::Pending,
                cancel_requested: false,
                interruptible: true,
            },
        );
        if let Some(state) = inner.sessions.get_mut(session) {
            state.active = Some(run);
        }
        inner.run_for_input.insert(next.input, run);
        let seq = inner.next_seq(Some(session));
        inner.push_event(
            effects,
            seq,
            Some(session.clone()),
            Some(run),
            next.command,
            EventKind::RunStarted,
        );
        for entry in &self.capabilities {
            effects.push(Effect::ProviderInvoked(entry.clone(), run));
        }
        effects.push(Effect::WorkerStart(RunAssignment {
            run,
            session: session.clone(),
            input: Some(next.input),
            command: next.command,
        }));
    }

    fn respond_locked(
        &self,
        inner: &mut Inner,
        effects: &mut Vec<Effect>,
        interaction: InteractionId,
        reply: Reply,
    ) -> ReplyOutcome {
        let Some(record) = inner.interactions.get(&interaction) else {
            return ReplyOutcome::NotEffective(ReplyRejection::UnknownInteraction);
        };
        match &record.status {
            InteractionStatus::Closed(InteractionOutcome::Cancelled) => {
                return ReplyOutcome::NotEffective(ReplyRejection::Cancelled);
            }
            InteractionStatus::Closed(_) => {
                return ReplyOutcome::NotEffective(ReplyRejection::AlreadyClosed);
            }
            InteractionStatus::Pending | InteractionStatus::TimedOutPending => {}
        }
        let kind = record.kind.clone();
        let session = record.session.clone();
        let run = record.run;
        let outcome = match (&kind, reply) {
            (InteractionKind::Approval { .. }, Reply::Approve) => {
                InteractionOutcome::Approval { approved: true }
            }
            (InteractionKind::Approval { .. }, Reply::Deny) => {
                InteractionOutcome::Approval { approved: false }
            }
            (InteractionKind::Approval { .. }, Reply::Cancel) => InteractionOutcome::Cancelled,
            (InteractionKind::SupplementalInput { .. }, Reply::Cancel) => {
                InteractionOutcome::Cancelled
            }
            (InteractionKind::SupplementalInput { wait_point }, Reply::Input(_)) => {
                let input = InputId(inner.next_input);
                inner.next_input += 1;
                inner.input_origin.insert(input, *wait_point);
                InteractionOutcome::Input { input }
            }
            _ => return ReplyOutcome::NotEffective(ReplyRejection::KindMismatch),
        };
        if let Some(record) = inner.interactions.get_mut(&interaction) {
            record.status = InteractionStatus::Closed(outcome.clone());
        }
        let seq = inner.next_seq(Some(&session));
        inner.push_event(
            effects,
            seq,
            Some(session.clone()),
            Some(run),
            None,
            EventKind::InteractionClosed {
                interaction,
                outcome: outcome.clone(),
            },
        );
        if let InteractionOutcome::Input { input } = &outcome {
            let wait_point = inner.input_origin.get(input).copied();
            let running = inner
                .runs
                .get(&run)
                .is_some_and(|record| record.state == RunState::Running);
            if running {
                let seq = inner.next_seq(Some(&session));
                inner.push_event(
                    effects,
                    seq,
                    Some(session.clone()),
                    Some(run),
                    None,
                    EventKind::InputAccepted {
                        input: *input,
                        wait_point,
                    },
                );
            } else if let Some(state) = inner.sessions.get_mut(&session) {
                state.queue.push_back(QueuedInput {
                    input: *input,
                    command: None,
                });
                let seq = inner.next_seq(Some(&session));
                inner.push_event(
                    effects,
                    seq,
                    Some(session.clone()),
                    Some(run),
                    None,
                    EventKind::InputQueued { input: *input },
                );
                self.start_next_queued(inner, effects, &session);
            }
        }
        ReplyOutcome::Closed(outcome)
    }
}

/// 执行端口调用与通知；此时不持有内部锁，端口可以同步调用 Runtime 或回调 `RunReporter`（R20）。
fn run_effects(core: &Arc<Core>, effects: Vec<Effect>) {
    for effect in effects {
        match effect {
            Effect::Record(event) => {
                // 持久化关闭之后不再调用存储方，事件只留在内存日志中。
                let store_closed = core.lock().persistence_close.is_some();
                let outcome = if store_closed {
                    RecordOutcome::Failed
                } else {
                    core.ports.store.record(&event)
                };
                if outcome == RecordOutcome::Failed {
                    core.lock().undurable.push(event.seq.clone());
                }
            }
            Effect::NotifyLive(item) => {
                let subscribers: Vec<Arc<dyn LiveObserver>> = {
                    let inner = core.lock();
                    inner.subscribers.values().cloned().collect()
                };
                for observer in subscribers {
                    observer.on_item(&item);
                }
            }
            Effect::Telemetry(item) => {
                let outcome = core.ports.telemetry.export(&item);
                let mut inner = core.lock();
                if outcome == ExportOutcome::Lost {
                    inner.telemetry_gaps.push(MeasurementGap {
                        item: format!("{item:?}"),
                    });
                } else {
                    inner.telemetry_items.push(item);
                }
            }
            Effect::ProviderInvoked(entry, run) => core.ports.provider.invoked(&entry, run),
            Effect::ProviderReleased(entries, cause) => {
                core.ports.provider.released(&entries, cause)
            }
            Effect::WorkerStart(assignment) => {
                let reporter: Arc<dyn RunReporter> = Arc::new(Control { core: core.clone() });
                core.ports.worker.start(assignment, reporter);
            }
            Effect::WorkerSignal(run, signal) => core.ports.worker.signal(run, signal),
        }
    }
}

/// 交给运行组件的 `RunReporter` 实现，回到 Runtime 的报告入口。
struct Control {
    core: Arc<Core>,
}

impl Core {
    fn job_request_interaction(
        &self,
        core: &Arc<Core>,
        run: RunId,
        proposal: InteractionProposal,
    ) -> Option<InteractionView> {
        let mut effects = Vec::new();
        let view = {
            let mut inner = self.lock();
            if inner.state != RuntimeState::Open {
                return None;
            }
            let record = inner.runs.get(&run)?;
            if matches!(record.state, RunState::Terminal(_)) {
                return None;
            }
            let session = record.session.clone();
            let id = InteractionId(inner.next_interaction);
            inner.next_interaction += 1;
            inner.interactions.insert(
                id,
                InteractionRecord {
                    kind: proposal.kind,
                    session: session.clone(),
                    run,
                    origin: proposal.origin,
                    status: InteractionStatus::Pending,
                },
            );
            let view = inner.view(id).expect("刚插入");
            let seq = inner.next_seq(Some(&session));
            inner.push_event(
                &mut effects,
                seq,
                Some(session),
                Some(run),
                None,
                EventKind::InteractionRequested {
                    interaction: view.clone(),
                },
            );
            view
        };
        run_effects(core, effects);
        Some(view)
    }

    fn job_report_terminal(&self, core: &Arc<Core>, run: RunId, state: TerminalState) {
        let mut effects = Vec::new();
        {
            let mut inner = self.lock();
            let Some(record) = inner.runs.get(&run) else {
                return;
            };
            if matches!(record.state, RunState::Terminal(_)) {
                return;
            }
            let session = record.session.clone();
            let record = inner.runs.get_mut(&run).expect("运行存在");
            record.state = RunState::Terminal(state);
            let was_cleaning = inner
                .sessions
                .get(&session)
                .is_some_and(|session| session.cleaning);
            if let Some(session_state) = inner.sessions.get_mut(&session)
                && session_state.active == Some(run)
            {
                session_state.active = None;
            }
            let seq = inner.next_seq(Some(&session));
            inner.push_event(
                &mut effects,
                seq,
                Some(session.clone()),
                Some(run),
                None,
                EventKind::RunTerminal { state },
            );
            let capabilities = self.capabilities.clone();
            effects.push(Effect::ProviderReleased(
                capabilities,
                ReleaseCause::RunEnded(state),
            ));
            if !was_cleaning {
                self.start_next_queued(&mut inner, &mut effects, &session);
            }
        }
        run_effects(core, effects);
    }

    fn job_report_cleanup_complete(&self, core: &Arc<Core>, run: RunId) {
        let mut effects = Vec::new();
        {
            let mut inner = self.lock();
            let Some(record) = inner.runs.get(&run) else {
                return;
            };
            if record.cleanup == CleanupState::Complete {
                return;
            }
            let session = record.session.clone();
            if !matches!(record.state, RunState::Terminal(_)) {
                return;
            }
            let record = inner.runs.get_mut(&run).expect("运行存在");
            record.cleanup = CleanupState::Complete;
            let seq = inner.next_seq(Some(&session));
            inner.push_event(
                &mut effects,
                seq,
                Some(session.clone()),
                Some(run),
                None,
                EventKind::CleanupCompleted,
            );
            let cancelled = inner
                .runs
                .get(&run)
                .is_some_and(|record| record.cancel_requested);
            if cancelled
                && let Some(session_state) = inner.sessions.get_mut(&session)
                && session_state.active.is_none()
                && session_state.cleaning
            {
                session_state.cleaning = false;
            }
            let ready = inner
                .sessions
                .get(&session)
                .is_some_and(|state| state.active.is_none() && !state.cleaning);
            if ready {
                self.start_next_queued(&mut inner, &mut effects, &session);
            }
        }
        run_effects(core, effects);
    }

    fn job_report_interruptible(&self, run: RunId, interruptible: bool) {
        let mut inner = self.lock();
        if let Some(record) = inner.runs.get_mut(&run) {
            record.interruptible = interruptible;
        }
    }

    fn job_report_late_result(&self, core: &Arc<Core>, run: RunId, tool_call: ToolCallId) {
        let exists = {
            let inner = self.lock();
            inner.runs.contains_key(&run)
        };
        if exists {
            run_effects(
                core,
                vec![Effect::NotifyLive(LiveItem::Late { run, tool_call })],
            );
        }
    }

    fn job_report_duplicate_state(&self, core: &Arc<Core>, of: EventSeq) {
        run_effects(core, vec![Effect::NotifyLive(LiveItem::Repeated { of })]);
    }
}

impl RunReporter for Control {
    fn request_interaction(
        &self,
        run: RunId,
        proposal: InteractionProposal,
    ) -> Option<InteractionView> {
        self.core.job_request_interaction(&self.core, run, proposal)
    }

    fn report_terminal(&self, run: RunId, state: TerminalState) {
        self.core.job_report_terminal(&self.core, run, state);
    }

    fn report_cleanup_complete(&self, run: RunId) {
        self.core.job_report_cleanup_complete(&self.core, run);
    }

    fn report_interruptible(&self, run: RunId, interruptible: bool) {
        self.core.job_report_interruptible(run, interruptible);
    }

    fn report_late_result(&self, run: RunId, tool_call: ToolCallId) {
        self.core.job_report_late_result(&self.core, run, tool_call);
    }

    fn report_duplicate_state(&self, of: EventSeq) {
        self.core.job_report_duplicate_state(&self.core, of);
    }
}

impl Runtime for MinimalRuntime {
    fn capabilities(&self) -> CapabilitySet {
        MinimalRuntime::capabilities(self)
    }
    fn send(&self, command: Command) -> CommandReceipt {
        MinimalRuntime::send(self, command)
    }
    fn run(&self, run: RunId) -> Option<RunView> {
        MinimalRuntime::run(self, run)
    }
    fn run_for_input(&self, input: InputId) -> Option<RunId> {
        MinimalRuntime::run_for_input(self, input)
    }
    fn input_origin(&self, input: InputId) -> Option<WaitPointId> {
        MinimalRuntime::input_origin(self, input)
    }
    fn session(&self, session: &SessionId) -> Option<SessionView> {
        MinimalRuntime::session(self, session)
    }
    fn snapshot(&self) -> RuntimeSnapshot {
        MinimalRuntime::snapshot(self)
    }
    fn interaction(&self, id: InteractionId) -> Option<InteractionView> {
        MinimalRuntime::interaction(self, id)
    }
    fn pending_interactions(&self) -> Vec<InteractionView> {
        MinimalRuntime::pending_interactions(self)
    }
    fn respond(&self, interaction: InteractionId, reply: Reply) -> ReplyOutcome {
        MinimalRuntime::respond(self, interaction, reply)
    }
    fn time_out(&self, interaction: InteractionId) -> Option<InteractionView> {
        MinimalRuntime::time_out(self, interaction)
    }
    fn subscribe(&self, observer: Arc<dyn LiveObserver>) -> SubscriptionId {
        MinimalRuntime::subscribe(self, observer)
    }
    fn unsubscribe(&self, id: SubscriptionId) {
        MinimalRuntime::unsubscribe(self, id);
    }
    fn replay(&self, after: Option<EventCursor>, limit: usize) -> ReplayBatch {
        MinimalRuntime::replay(self, after, limit)
    }
    fn reopen(&self, session: &SessionId) -> RecoveryReport {
        MinimalRuntime::reopen(self, session)
    }
    fn telemetry(&self) -> TelemetryReport {
        MinimalRuntime::telemetry(self)
    }
    fn close(&self) -> CloseReport {
        MinimalRuntime::close(self)
    }
}

fn rejected(command: CommandId, rejection: Rejection) -> CommandReceipt {
    CommandReceipt {
        command,
        outcome: CommandOutcome::Rejected(rejection),
    }
}

/// 遥测项名称，与事件类别一一对应。
fn event_name(kind: &EventKind) -> &'static str {
    match kind {
        EventKind::InterruptAccepted { .. } => "InterruptAccepted",
        EventKind::RunStarted => "RunStarted",
        EventKind::RunTerminal { .. } => "RunTerminal",
        EventKind::CleanupCompleted => "CleanupCompleted",
        EventKind::InteractionRequested { .. } => "InteractionRequested",
        EventKind::InteractionClosed { .. } => "InteractionClosed",
        EventKind::InputAccepted { .. } => "InputAccepted",
        EventKind::InputQueued { .. } => "InputQueued",
        EventKind::InputWithdrawn { .. } => "InputWithdrawn",
        EventKind::InputDiscarded { .. } => "InputDiscarded",
        EventKind::RuntimeClosing => "RuntimeClosing",
        EventKind::RuntimeClosed => "RuntimeClosed",
    }
}
