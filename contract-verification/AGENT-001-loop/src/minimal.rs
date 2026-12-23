//! 最简实现：一运行一线程，每条规则标注对应需求。只用于检验契约，不是能力实现。

use crate::contract::*;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub struct RunShared {
    pub cancel_state: Arc<CancelState>,
    pub cancellation: Cancellation,
    events: Mutex<Option<Events>>,
    inbox: Arc<dyn InputInbox>,
    outcome: Mutex<Option<Arc<RunOutcome>>>,
    outcome_cv: Condvar,
    cleanup: Mutex<Option<Cleanup>>,
    cleanup_cv: Condvar,
    closed: std::sync::atomic::AtomicBool,
}

impl RunShared {
    pub fn take_events(&self) -> Option<Events> {
        self.events.lock().unwrap().take()
    }
    pub fn submit_input(&self, input: RunInput) -> InputReceipt {
        if self.closed.load(Ordering::SeqCst) {
            return InputReceipt::Closed;
        }
        let timing = match &input {
            RunInput::NextStep(_) => InputTiming::NextStep,
            RunInput::NextTurn(_) => InputTiming::NextTurn,
        };
        self.inbox.push(input);
        InputReceipt::Accepted(timing)
    }
    pub fn wait(&self) -> Arc<RunOutcome> {
        let mut g = self.outcome.lock().unwrap();
        loop {
            if let Some(o) = g.as_ref() {
                return o.clone();
            }
            g = self.outcome_cv.wait(g).unwrap();
        }
    }
    pub fn wait_cleanup(&self, timeout: Duration) -> Cleanup {
        let deadline = Instant::now() + timeout;
        let mut g = self.cleanup.lock().unwrap();
        loop {
            if let Some(c) = *g {
                return c;
            }
            let now = Instant::now();
            if now >= deadline {
                // 运行尚未结束或清理未收敛：超时可再次调用。
                return Cleanup::TimedOut;
            }
            let (ng, _) = self.cleanup_cv.wait_timeout(g, deadline - now).unwrap();
            g = ng;
        }
    }
    fn finish(&self, outcome: RunOutcome, cleanup: Cleanup) {
        self.closed.store(true, Ordering::SeqCst);
        self.cancel_state.finished.store(true, Ordering::SeqCst);
        *self.outcome.lock().unwrap() = Some(Arc::new(outcome));
        self.outcome_cv.notify_all();
        *self.cleanup.lock().unwrap() = Some(cleanup);
        self.cleanup_cv.notify_all();
    }
}

pub fn start(config: Arc<LoopConfig>, request: RunRequest) -> Run {
    let cancel_state = Arc::new(CancelState::new());
    let (tx, rx) = std::sync::mpsc::channel();
    let inbox = config.inboxes.open();
    let shared = Arc::new(RunShared {
        cancel_state: cancel_state.clone(),
        cancellation: Cancellation {
            inner: cancel_state,
        },
        events: Mutex::new(Some(Events {
            inner: Arc::new(Mutex::new(rx)),
        })),
        inbox,
        outcome: Mutex::new(None),
        outcome_cv: Condvar::new(),
        cleanup: Mutex::new(None),
        cleanup_cv: Condvar::new(),
        closed: std::sync::atomic::AtomicBool::new(false),
    });
    let s2 = shared.clone();
    let built = thread::Builder::new()
        .name("agent-loop-run".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                drive(&config, &request, &s2, tx)
            }));
            match result {
                Ok((outcome, cleanup)) => s2.finish(outcome, cleanup),
                Err(_) => s2.finish(
                    RunOutcome {
                        turns: vec![],
                        end: RunEnd::Failed(LoopFailure::Internal("worker panicked")),
                    },
                    Cleanup::NotReported,
                ),
            }
        });
    if built.is_err() {
        shared.finish(
            RunOutcome {
                turns: vec![],
                end: RunEnd::Failed(LoopFailure::Internal("spawn failed")),
            },
            Cleanup::NotReported,
        );
    }
    Run { inner: shared }
}

struct Emitter {
    tx: std::sync::mpsc::Sender<LoopEvent>,
    seq: HashMap<&'static str, u64>,
}
impl Emitter {
    fn emit(
        &mut self,
        source: EventSource,
        turn: Option<TurnIndex>,
        step: Option<StepIndex>,
        kind: EventKind,
    ) {
        let key = match source {
            EventSource::Loop => "loop",
            EventSource::Model => "model",
            EventSource::Tools => "tools",
        };
        let n = self.seq.entry(key).or_insert(0);
        *n += 1;
        let _ = self.tx.send(LoopEvent {
            turn,
            step,
            source,
            seq: *n,
            kind,
        });
    }
}

struct CollectSink<'a> {
    em: &'a mut Emitter,
    turn: TurnIndex,
    step: StepIndex,
    text: String,
    calls: Vec<ToolCall>,
}
impl ResponseSink for CollectSink<'_> {
    fn delta(&mut self, text: &str) {
        self.text.push_str(text);
        self.em.emit(
            EventSource::Model,
            Some(self.turn),
            Some(self.step),
            EventKind::Delta { text: text.into() },
        );
    }
    fn call(&mut self, call: ToolCall) {
        self.calls.push(call);
    }
}

fn text_of(input: &RunInput) -> String {
    match input {
        RunInput::NextStep(t) | RunInput::NextTurn(t) => t.clone(),
    }
}

fn sleep_cancellable(d: Duration, cancel: &Cancellation) -> bool {
    // 返回 true 表示等待期间被取消。
    let deadline = Instant::now() + d;
    loop {
        if cancel.is_cancelled() {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        let slice = (deadline - now).min(Duration::from_millis(2));
        thread::sleep(slice);
    }
}

struct TurnState {
    steps: Vec<StepOutcome>,
    requests: Vec<ModelRequest>,
}

enum StepDisposition {
    Responded(Option<Stop>),
    Limited(LimitKind),
    Failed(LoopFailure),
    Cancelled,
}

#[allow(clippy::collapsible_if)]
fn drive(
    config: &Arc<LoopConfig>,
    req: &RunRequest,
    shared: &Arc<RunShared>,
    tx: std::sync::mpsc::Sender<LoopEvent>,
) -> (RunOutcome, Cleanup) {
    let mut em = Emitter {
        tx,
        seq: HashMap::new(),
    };
    let mut turns: Vec<TurnOutcome> = Vec::new();
    let mut budget_used: u64 = 0;
    let mut pending_turn_inputs: Vec<String> = req.prompt.clone().into_iter().collect();
    let mut cleanup_report = Cleanup::Cleaned;

    loop {
        let mut inputs = std::mem::take(&mut pending_turn_inputs);
        if inputs.is_empty() {
            inputs.extend(
                shared
                    .inbox
                    .take(Boundary::Turn)
                    .into_iter()
                    .map(|i| text_of(&i)),
            );
        }
        let turn = turns.len();
        if inputs.is_empty() {
            if turns.is_empty() {
                // F01-S5：没有输入也没有后续工作，零 Step Turn。
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    None,
                    EventKind::TurnStarted { turn },
                );
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    None,
                    EventKind::TurnFinished {
                        turn,
                        end: TurnEnd::Completed(Stop::NoWork),
                    },
                );
                let end = RunEnd::Completed(Stop::NoWork);
                em.emit(
                    EventSource::Loop,
                    None,
                    None,
                    EventKind::RunFinished { end: end.clone() },
                );
                turns.push(TurnOutcome {
                    steps: vec![],
                    end: TurnEnd::Completed(Stop::NoWork),
                    requests: vec![],
                });
                return (RunOutcome { turns, end }, cleanup_report);
            }
            break;
        }
        if let Some(max) = req.max_turns {
            if turn >= max as usize {
                // F05-S4：达到最大 Turn 数，零 Step 限制结束。
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    None,
                    EventKind::TurnStarted { turn },
                );
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    None,
                    EventKind::TurnFinished {
                        turn,
                        end: TurnEnd::Limited(LimitKind::MaxTurns),
                    },
                );
                let end = RunEnd::Limited(LimitKind::MaxTurns);
                em.emit(
                    EventSource::Loop,
                    None,
                    None,
                    EventKind::RunFinished { end: end.clone() },
                );
                turns.push(TurnOutcome {
                    steps: vec![],
                    end: TurnEnd::Limited(LimitKind::MaxTurns),
                    requests: vec![],
                });
                return (RunOutcome { turns, end }, cleanup_report);
            }
        }
        em.emit(
            EventSource::Loop,
            Some(turn),
            None,
            EventKind::TurnStarted { turn },
        );
        let mut state = TurnState {
            steps: vec![],
            requests: vec![],
        };
        let mut step = 0usize;
        let mut step_inputs = inputs;
        let turn_end: TurnEnd;
        loop {
            if shared.cancellation.is_cancelled() {
                let report = cancel_report(shared, req.on_cancel, &mut cleanup_report);
                turn_end = TurnEnd::Cancelled(report);
                break;
            }
            step_inputs.extend(
                shared
                    .inbox
                    .take(Boundary::Step)
                    .into_iter()
                    .map(|i| text_of(&i)),
            );
            let (outcome, disposition, request) = run_step(
                config,
                req,
                shared,
                &mut em,
                &mut budget_used,
                turn,
                step,
                std::mem::take(&mut step_inputs),
                &mut cleanup_report,
            );
            if let Some(r) = request {
                state.requests.push(r);
            }
            state.steps.push(outcome);
            match disposition {
                StepDisposition::Responded(stop) => {
                    if let Some(b) = req.budget_tokens {
                        if budget_used >= b {
                            // F05-S5：达到预算，区别于最大 Turn 数；先于完成判定。
                            turn_end = TurnEnd::Limited(LimitKind::Budget);
                            break;
                        }
                    }
                    if let Some(stop) = stop {
                        turn_end = TurnEnd::Completed(stop);
                        break;
                    }
                    step += 1;
                }
                StepDisposition::Limited(k) => {
                    turn_end = TurnEnd::Limited(k);
                    break;
                }
                StepDisposition::Failed(f) => {
                    turn_end = TurnEnd::Failed(f);
                    break;
                }
                StepDisposition::Cancelled => {
                    let report = cancel_report(shared, req.on_cancel, &mut cleanup_report);
                    turn_end = TurnEnd::Cancelled(report);
                    break;
                }
            }
        }
        em.emit(
            EventSource::Loop,
            Some(turn),
            None,
            EventKind::TurnFinished {
                turn,
                end: turn_end.clone(),
            },
        );
        let run_should_stop = !matches!(turn_end, TurnEnd::Completed(Stop::NoToolCalls));
        turns.push(TurnOutcome {
            steps: state.steps,
            end: turn_end,
            requests: state.requests,
        });
        if run_should_stop {
            break;
        }
    }
    let end = run_end_from_turn(&turns.last().unwrap().end);
    em.emit(
        EventSource::Loop,
        None,
        None,
        EventKind::RunFinished { end: end.clone() },
    );
    (RunOutcome { turns, end }, cleanup_report)
}

fn run_end_from_turn(end: &TurnEnd) -> RunEnd {
    match end {
        TurnEnd::Completed(s) => RunEnd::Completed(s.clone()),
        TurnEnd::Limited(k) => RunEnd::Limited(*k),
        TurnEnd::Failed(f) => RunEnd::Failed(f.clone()),
        TurnEnd::Cancelled(c) => RunEnd::Cancelled(c.clone()),
    }
}

fn cancel_report(shared: &Arc<RunShared>, rule: OnCancel, cleanup: &mut Cleanup) -> CancelReport {
    let pending_inputs = shared.inbox.dispose(rule);
    CancelReport {
        pending_inputs,
        cleanup: *cleanup,
    }
}

#[allow(clippy::too_many_arguments, clippy::collapsible_if)]
fn run_step(
    config: &Arc<LoopConfig>,
    req: &RunRequest,
    shared: &Arc<RunShared>,
    em: &mut Emitter,
    budget_used: &mut u64,
    turn: TurnIndex,
    step: StepIndex,
    step_inputs: Vec<String>,
    cleanup: &mut Cleanup,
) -> (StepOutcome, StepDisposition, Option<ModelRequest>) {
    let cancel = &shared.cancellation;
    em.emit(
        EventSource::Loop,
        Some(turn),
        Some(step),
        EventKind::StepStarted { turn, step },
    );
    let mut attempt: u32 = 0;
    let mut last_request: Option<ModelRequest> = None;
    let pending_inputs = step_inputs;
    loop {
        if cancel.is_cancelled() {
            em.emit(
                EventSource::Loop,
                Some(turn),
                Some(step),
                EventKind::StepFinished {
                    turn,
                    step,
                    end: StepEnd::Cancelled,
                },
            );
            return (
                StepOutcome {
                    attempts: attempt,
                    calls: vec![],
                    end: StepEnd::Cancelled,
                },
                StepDisposition::Cancelled,
                last_request,
            );
        }
        attempt += 1;
        em.emit(
            EventSource::Loop,
            Some(turn),
            Some(step),
            EventKind::AttemptStarted {
                turn,
                step,
                attempt,
            },
        );
        let history = match config.history.derive() {
            Ok(h) => h,
            Err(e) => {
                let end = StepEnd::Failed(LoopFailure::Internal("derive failed"));
                let _ = e;
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    Some(step),
                    EventKind::StepFinished {
                        turn,
                        step,
                        end: end.clone(),
                    },
                );
                return (
                    StepOutcome {
                        attempts: attempt,
                        calls: vec![],
                        end,
                    },
                    StepDisposition::Failed(LoopFailure::Internal("derive failed")),
                    last_request,
                );
            }
        };
        // F02-S6：请求读取提供方给出的派生历史；F02：本次 Step 的输入作为用户消息加入。
        let mut items: Vec<RequestItem> = history
            .items
            .iter()
            .map(|i| match i {
                TranscriptItem::User(t) => RequestItem {
                    role: Role::User,
                    content: t.clone(),
                },
                TranscriptItem::Assistant(t) => RequestItem {
                    role: Role::Assistant,
                    content: t.clone(),
                },
                TranscriptItem::FailedAttempt(t) => RequestItem {
                    role: Role::Assistant,
                    content: t.clone(),
                },
                TranscriptItem::ToolResult { call, output } => RequestItem {
                    role: Role::Tool,
                    content: format!("{call}:{output}"),
                },
            })
            .collect();
        // 重试复用同一请求：本次 Step 的输入在每次尝试中加入，不因重试丢失。
        for input in &pending_inputs {
            items.push(RequestItem {
                role: Role::User,
                content: input.clone(),
            });
        }
        let request = ModelRequest {
            items,
            history_version: history.version,
        };
        last_request = Some(request.clone());
        let draft = config.attempts.begin_attempt();
        let mut sink = CollectSink {
            em,
            turn,
            step,
            text: String::new(),
            calls: Vec::new(),
        };
        let result = config.model.stream(request, &mut sink, cancel);
        let text = std::mem::take(&mut sink.text);
        let calls = std::mem::take(&mut sink.calls);
        match result {
            ModelResult::Cancelled => {
                // F07-S2：提交安全前缀（纯文本，不含半截调用）。
                commit_assistant(draft, &text, &pending_inputs, true, em, turn, step, attempt);
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    Some(step),
                    EventKind::StepFinished {
                        turn,
                        step,
                        end: StepEnd::Cancelled,
                    },
                );
                return (
                    StepOutcome {
                        attempts: attempt,
                        calls: vec![],
                        end: StepEnd::Cancelled,
                    },
                    StepDisposition::Cancelled,
                    last_request,
                );
            }
            ModelResult::Failed(err) => {
                if err.retryable {
                    if let Some(policy) = &req.retry {
                        if let RetryDecision::RetryAfter(d) = policy.decide(&err, attempt) {
                            draft.abandon(AbandonCause::ModelFailed);
                            em.emit(
                                EventSource::Loop,
                                Some(turn),
                                Some(step),
                                EventKind::AttemptAbandoned {
                                    turn,
                                    step,
                                    attempt,
                                    cause: AbandonCause::ModelFailed,
                                },
                            );
                            if sleep_cancellable(d, cancel) {
                                em.emit(
                                    EventSource::Loop,
                                    Some(turn),
                                    Some(step),
                                    EventKind::StepFinished {
                                        turn,
                                        step,
                                        end: StepEnd::Cancelled,
                                    },
                                );
                                return (
                                    StepOutcome {
                                        attempts: attempt,
                                        calls: vec![],
                                        end: StepEnd::Cancelled,
                                    },
                                    StepDisposition::Cancelled,
                                    last_request,
                                );
                            }
                            // F06-S1：原 Step 内以相同请求重试，不增加 Step。
                            continue;
                        }
                    }
                }
                // F03-S2：失败尝试可写时提交。
                match draft.commit(with_users(
                    &pending_inputs,
                    vec![TranscriptItem::FailedAttempt(err.message.clone())],
                )) {
                    Ok(()) => em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::AttemptCommitted {
                            turn,
                            step,
                            attempt,
                        },
                    ),
                    Err(_) => em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::AttemptAbandoned {
                            turn,
                            step,
                            attempt,
                            cause: AbandonCause::WriteFailed,
                        },
                    ),
                }
                let failure = LoopFailure::Model(err);
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    Some(step),
                    EventKind::StepFinished {
                        turn,
                        step,
                        end: StepEnd::Failed(failure.clone()),
                    },
                );
                return (
                    StepOutcome {
                        attempts: attempt,
                        calls: vec![],
                        end: StepEnd::Failed(failure.clone()),
                    },
                    StepDisposition::Failed(failure),
                    last_request,
                );
            }
            ModelResult::Finished(resp) => {
                *budget_used += resp.tokens;
                if cancel.is_cancelled() {
                    commit_assistant(draft, &text, &pending_inputs, true, em, turn, step, attempt);
                    em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::StepFinished {
                            turn,
                            step,
                            end: StepEnd::Cancelled,
                        },
                    );
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: vec![],
                            end: StepEnd::Cancelled,
                        },
                        StepDisposition::Cancelled,
                        last_request,
                    );
                }
                if resp.length_limited {
                    // F04-S7、F05-S6：长度上限时本批调用不执行，Turn 以 Length 结束。
                    commit_assistant(
                        draft,
                        &text,
                        &pending_inputs,
                        false,
                        em,
                        turn,
                        step,
                        attempt,
                    );
                    let end = StepEnd::Limited(LimitKind::Length);
                    em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::StepFinished {
                            turn,
                            step,
                            end: end.clone(),
                        },
                    );
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: vec![],
                            end,
                        },
                        StepDisposition::Limited(LimitKind::Length),
                        last_request,
                    );
                }
                if calls.is_empty() {
                    commit_assistant(
                        draft,
                        &text,
                        &pending_inputs,
                        false,
                        em,
                        turn,
                        step,
                        attempt,
                    );
                    em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::StepFinished {
                            turn,
                            step,
                            end: StepEnd::Responded,
                        },
                    );
                    // F05-S1：无工具调用，完成结束。
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: vec![],
                            end: StepEnd::Responded,
                        },
                        StepDisposition::Responded(Some(Stop::NoToolCalls)),
                        last_request,
                    );
                }
                // 校验调用：未知、缺少执行入口、参数校验失败不进入执行（由工具网关判定）。
                let mut rejected: Vec<CallOutcome> = Vec::new();
                let mut valid: Vec<ToolCall> = Vec::new();
                for c in &calls {
                    match config.tools.check(c) {
                        Err(reason) => rejected.push(CallOutcome::Rejected {
                            call: c.id.clone(),
                            reason,
                        }),
                        Ok(()) => valid.push(c.clone()),
                    }
                }
                if !valid.is_empty() {
                    em.emit(
                        EventSource::Tools,
                        Some(turn),
                        Some(step),
                        EventKind::ToolBatchStarted {
                            turn,
                            step,
                            calls: valid.len(),
                        },
                    );
                }
                let settlement = if valid.is_empty() {
                    BatchSettlement { outcomes: vec![] }
                } else {
                    config.tools.execute(
                        CallBatch {
                            calls: valid.clone(),
                        },
                        cancel,
                    )
                };
                let settlement_ok = settlement.outcomes.len() == valid.len()
                    && settlement
                        .outcomes
                        .iter()
                        .zip(valid.iter())
                        .all(|(o, c)| o.call() == &c.id);
                if !settlement_ok {
                    // I4：缺项、重复或错配结算转为工具失败。
                    commit_assistant(
                        draft,
                        &text,
                        &pending_inputs,
                        false,
                        em,
                        turn,
                        step,
                        attempt,
                    );
                    let failure = LoopFailure::Tool(ToolError {
                        message: "settlement mismatch".into(),
                    });
                    em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::StepFinished {
                            turn,
                            step,
                            end: StepEnd::Failed(failure.clone()),
                        },
                    );
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: settlement.outcomes,
                            end: StepEnd::Failed(failure.clone()),
                        },
                        StepDisposition::Failed(failure),
                        last_request,
                    );
                }
                // 合并结果并按模型调用顺序排列。
                let mut outcomes: Vec<CallOutcome> = Vec::new();
                let mut rejected_iter = rejected.into_iter();
                let mut settlement_iter = settlement.outcomes.into_iter();
                for c in &calls {
                    if valid.iter().any(|v| v.id == c.id) {
                        outcomes.push(settlement_iter.next().unwrap());
                    } else {
                        outcomes.push(rejected_iter.next().unwrap());
                    }
                }
                if cancel.is_cancelled() {
                    // F07-S5：已启动调用未对取消作出响应 → 清理未报告。
                    if outcomes
                        .iter()
                        .any(|o| matches!(o, CallOutcome::Completed { .. }))
                    {
                        // F07-S5：已启动调用未响应取消，清理未报告。
                        *cleanup = Cleanup::NotReported;
                    }
                    let mut items =
                        with_users(&pending_inputs, vec![TranscriptItem::Assistant(text)]);
                    for o in &outcomes {
                        push_call_item(&mut items, o);
                    }
                    match draft.commit(items) {
                        Ok(()) => em.emit(
                            EventSource::Loop,
                            Some(turn),
                            Some(step),
                            EventKind::AttemptCommitted {
                                turn,
                                step,
                                attempt,
                            },
                        ),
                        Err(_) => em.emit(
                            EventSource::Loop,
                            Some(turn),
                            Some(step),
                            EventKind::AttemptAbandoned {
                                turn,
                                step,
                                attempt,
                                cause: AbandonCause::WriteFailed,
                            },
                        ),
                    }
                    em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::StepFinished {
                            turn,
                            step,
                            end: StepEnd::Cancelled,
                        },
                    );
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: outcomes,
                            end: StepEnd::Cancelled,
                        },
                        StepDisposition::Cancelled,
                        last_request,
                    );
                }
                let fatal = outcomes.iter().find_map(|o| match o {
                    CallOutcome::Failed {
                        recoverable: false,
                        error,
                        ..
                    } => Some(error.message.clone()),
                    _ => None,
                });
                // I1：工具结果先写入派生历史，下一请求才读取。
                let mut items = with_users(&pending_inputs, vec![TranscriptItem::Assistant(text)]);
                for o in &outcomes {
                    push_call_item(&mut items, o);
                }
                match draft.commit(items) {
                    Ok(()) => em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::AttemptCommitted {
                            turn,
                            step,
                            attempt,
                        },
                    ),
                    Err(_) => em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::AttemptAbandoned {
                            turn,
                            step,
                            attempt,
                            cause: AbandonCause::WriteFailed,
                        },
                    ),
                }
                if let Some(message) = fatal {
                    let failure = LoopFailure::Tool(ToolError { message });
                    em.emit(
                        EventSource::Loop,
                        Some(turn),
                        Some(step),
                        EventKind::StepFinished {
                            turn,
                            step,
                            end: StepEnd::Failed(failure.clone()),
                        },
                    );
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: outcomes,
                            end: StepEnd::Failed(failure.clone()),
                        },
                        StepDisposition::Failed(failure),
                        last_request,
                    );
                }
                em.emit(
                    EventSource::Loop,
                    Some(turn),
                    Some(step),
                    EventKind::StepFinished {
                        turn,
                        step,
                        end: StepEnd::Responded,
                    },
                );
                let all_terminate = !outcomes.is_empty()
                    && outcomes.iter().all(|o| {
                        matches!(
                            o,
                            CallOutcome::Completed {
                                terminate: true,
                                ..
                            }
                        )
                    });
                if all_terminate {
                    // F05-S2：整批要求终止。
                    return (
                        StepOutcome {
                            attempts: attempt,
                            calls: outcomes,
                            end: StepEnd::Responded,
                        },
                        StepDisposition::Responded(Some(Stop::AllTerminate)),
                        last_request,
                    );
                }
                // F05-S3：部分终止时继续下一 Step。
                return (
                    StepOutcome {
                        attempts: attempt,
                        calls: outcomes,
                        end: StepEnd::Responded,
                    },
                    StepDisposition::Responded(None),
                    last_request,
                );
            }
        }
    }
}

fn with_users(pending: &[String], rest: Vec<TranscriptItem>) -> Vec<TranscriptItem> {
    let mut items: Vec<TranscriptItem> =
        pending.iter().cloned().map(TranscriptItem::User).collect();
    items.extend(rest);
    items
}

fn push_call_item(items: &mut Vec<TranscriptItem>, o: &CallOutcome) {
    match o {
        CallOutcome::Completed { call, output, .. } => items.push(TranscriptItem::ToolResult {
            call: call.clone(),
            output: output.clone(),
        }),
        CallOutcome::Failed { call, error, .. } => items.push(TranscriptItem::ToolResult {
            call: call.clone(),
            output: format!("error:{}", error.message),
        }),
        CallOutcome::Rejected { call, reason } => items.push(TranscriptItem::ToolResult {
            call: call.clone(),
            output: format!("rejected:{reason:?}"),
        }),
        CallOutcome::Cancelled { call } => items.push(TranscriptItem::ToolResult {
            call: call.clone(),
            output: "cancelled".into(),
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn commit_assistant(
    draft: AttemptDraft,
    text: &str,
    pending_inputs: &[String],
    cancelled: bool,
    em: &mut Emitter,
    turn: TurnIndex,
    step: StepIndex,
    attempt: u32,
) {
    // 取消路径在无可提交文本时废弃；正常结束（含空文本响应）总是提交，至少写入本 Step 的输入项。
    if cancelled && text.is_empty() {
        draft.abandon(AbandonCause::Cancelled);
        em.emit(
            EventSource::Loop,
            Some(turn),
            Some(step),
            EventKind::AttemptAbandoned {
                turn,
                step,
                attempt,
                cause: AbandonCause::Cancelled,
            },
        );
        return;
    }
    let mut rest = Vec::new();
    if !text.is_empty() {
        rest.push(TranscriptItem::Assistant(text.to_string()));
    }
    let items = with_users(pending_inputs, rest);
    match draft.commit(items) {
        Ok(()) => em.emit(
            EventSource::Loop,
            Some(turn),
            Some(step),
            EventKind::AttemptCommitted {
                turn,
                step,
                attempt,
            },
        ),
        Err(_) => em.emit(
            EventSource::Loop,
            Some(turn),
            Some(step),
            EventKind::AttemptAbandoned {
                turn,
                step,
                attempt,
                cause: AbandonCause::WriteFailed,
            },
        ),
    }
}
