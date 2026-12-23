//! 端口桩：脚本化模型、记录型工具网关、内存历史与输入队列、固定重试策略。

use crate::contract::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct ScriptedModel {
    steps: Mutex<VecDeque<ScriptStep>>,
    pub requests: Mutex<Vec<ModelRequest>>,
}
pub enum ScriptStep {
    Text {
        text: &'static str,
        tokens: u64,
        length_limited: bool,
    },
    Calls {
        text: &'static str,
        calls: Vec<ToolCall>,
    },
    Fail {
        error: ModelError,
    },
    BlockUntilCancel,
    Hold {
        started: Arc<AtomicBool>,
        release: Arc<AtomicBool>,
        calls: Vec<ToolCall>,
    },
}
pub struct Call {
    pub id: &'static str,
    pub name: &'static str,
    pub args: &'static str,
}
pub fn call(id: &'static str, name: &'static str, args: &'static str) -> ToolCall {
    ToolCall {
        id: id.into(),
        name: name.into(),
        arguments: args.into(),
    }
}
impl ScriptStep {
    pub fn text(t: &'static str) -> Self {
        ScriptStep::Text {
            text: t,
            tokens: 1,
            length_limited: false,
        }
    }
    pub fn limited(t: &'static str) -> Self {
        ScriptStep::Text {
            text: t,
            tokens: 1,
            length_limited: true,
        }
    }
    pub fn with_tokens(t: &'static str, tokens: u64) -> Self {
        ScriptStep::Text {
            text: t,
            tokens,
            length_limited: false,
        }
    }
    pub fn calls(t: &'static str, calls: Vec<ToolCall>) -> Self {
        ScriptStep::Calls { text: t, calls }
    }
    pub fn fail(retryable: bool, message: &'static str) -> Self {
        ScriptStep::Fail {
            error: ModelError {
                retryable,
                message: message.into(),
            },
        }
    }
}
impl ScriptedModel {
    pub fn new(steps: Vec<ScriptStep>) -> Self {
        Self {
            steps: Mutex::new(steps.into()),
            requests: Mutex::new(Vec::new()),
        }
    }
    pub fn requests(&self) -> Vec<ModelRequest> {
        self.requests.lock().unwrap().clone()
    }
}
impl ModelSource for ScriptedModel {
    fn stream(
        &self,
        request: ModelRequest,
        sink: &mut dyn ResponseSink,
        cancel: &Cancellation,
    ) -> ModelResult {
        self.requests.lock().unwrap().push(request);
        let mut steps = self.steps.lock().unwrap();
        let Some(step) = steps.pop_front() else {
            // 脚本耗尽时按无工具调用完成。
            return ModelResult::Finished(ModelResponse::ok());
        };
        drop(steps);
        match step {
            ScriptStep::Text {
                text,
                tokens,
                length_limited,
            } => {
                if cancel.is_cancelled() {
                    return ModelResult::Cancelled;
                }
                sink.delta(text);
                let response = if length_limited {
                    ModelResponse::limited()
                } else {
                    ModelResponse::ok()
                };
                ModelResult::Finished(response.with_tokens(tokens))
            }
            ScriptStep::Calls { text, calls } => {
                if cancel.is_cancelled() {
                    return ModelResult::Cancelled;
                }
                if !text.is_empty() {
                    sink.delta(text);
                }
                for c in calls {
                    sink.call(c);
                }
                ModelResult::Finished(ModelResponse::ok())
            }
            ScriptStep::Fail { error } => ModelResult::Failed(error),
            ScriptStep::BlockUntilCancel => {
                while !cancel.is_cancelled() {
                    std::thread::sleep(Duration::from_millis(1));
                }
                ModelResult::Cancelled
            }
            ScriptStep::Hold {
                started,
                release,
                calls,
            } => {
                started.store(true, Ordering::SeqCst);
                while !release.load(Ordering::SeqCst) && !cancel.is_cancelled() {
                    std::thread::sleep(Duration::from_millis(1));
                }
                if cancel.is_cancelled() {
                    return ModelResult::Cancelled;
                }
                for c in calls {
                    sink.call(c);
                }
                ModelResult::Finished(ModelResponse::ok())
            }
        }
    }
}

pub struct ProbeTools {
    declarations: Vec<ToolDeclaration>,
    pub batches: Mutex<Vec<Vec<ToolCall>>>,
    script: Mutex<VecDeque<ToolScript>>,
    overlaps: AtomicBool,
    /// 是否响应取消：false 表示忽略取消、仍返回 Completed（F07-S5 探针）。
    pub responds_to_cancel: AtomicBool,
}
pub enum ToolScript {
    AllOk { terminate: bool },
    Fail { recoverable: bool },
    BlockUntilCancel,
    WaitCancelThenSettle,
}
impl ProbeTools {
    pub fn new(declarations: Vec<ToolDeclaration>) -> Self {
        Self {
            declarations,
            batches: Mutex::new(Vec::new()),
            script: Mutex::new(VecDeque::new()),
            overlaps: AtomicBool::new(false),
            responds_to_cancel: AtomicBool::new(true),
        }
    }
    pub fn script(&self, s: ToolScript) {
        self.script.lock().unwrap().push_back(s);
    }
    pub fn overlaps(&self) -> bool {
        self.overlaps.load(Ordering::SeqCst)
    }
    pub fn batches(&self) -> Vec<Vec<ToolCall>> {
        self.batches.lock().unwrap().clone()
    }
    pub fn declarations(&self) -> Vec<ToolDeclaration> {
        self.declarations.clone()
    }
}
impl ToolGateway for ProbeTools {
    fn check(&self, call: &ToolCall) -> Result<(), RejectReason> {
        if call.name == "ghost" {
            return Err(RejectReason::Unavailable);
        }
        match self.declarations.iter().find(|d| d.name == call.name) {
            None => Err(RejectReason::UnknownTool),
            Some(_) if call.arguments != "{}" => Err(RejectReason::InvalidArguments),
            Some(_) => Ok(()),
        }
    }
    fn execute(&self, batch: CallBatch, cancel: &Cancellation) -> BatchSettlement {
        self.batches.lock().unwrap().push(batch.calls.clone());
        let mut outcomes = Vec::new();
        for c in &batch.calls {
            let s = self
                .script
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(ToolScript::AllOk { terminate: false });
            match s {
                ToolScript::AllOk { terminate } => {
                    if cancel.is_cancelled() && self.responds_to_cancel.load(Ordering::SeqCst) {
                        outcomes.push(CallOutcome::Cancelled { call: c.id.clone() });
                    } else {
                        outcomes.push(CallOutcome::Completed {
                            call: c.id.clone(),
                            output: format!("out:{}", c.name),
                            terminate,
                        });
                    }
                }
                ToolScript::Fail { recoverable } => outcomes.push(CallOutcome::Failed {
                    call: c.id.clone(),
                    error: ToolError {
                        message: "tool error".into(),
                    },
                    recoverable,
                }),
                ToolScript::BlockUntilCancel => {
                    let deadline = std::time::Instant::now() + Duration::from_secs(2);
                    while !cancel.is_cancelled() && std::time::Instant::now() < deadline {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    outcomes.push(CallOutcome::Cancelled { call: c.id.clone() });
                }
                ToolScript::WaitCancelThenSettle => {
                    let deadline = std::time::Instant::now() + Duration::from_secs(2);
                    while !cancel.is_cancelled() && std::time::Instant::now() < deadline {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    if self.responds_to_cancel.load(Ordering::SeqCst) {
                        outcomes.push(CallOutcome::Cancelled { call: c.id.clone() });
                    } else {
                        outcomes.push(CallOutcome::Completed {
                            call: c.id.clone(),
                            output: format!("out:{}", c.name),
                            terminate: false,
                        });
                    }
                }
            }
        }
        BatchSettlement { outcomes }
    }
}

#[derive(Default)]
pub struct MemoryTranscript {
    items: Mutex<Vec<TranscriptItem>>,
    version: Mutex<u64>,
    pub fail_write: AtomicBool,
}
impl MemoryTranscript {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn items(&self) -> Vec<TranscriptItem> {
        self.items.lock().unwrap().clone()
    }
}
struct MemDraft {
    t: Arc<MemoryTranscript>,
}
impl DraftSink for MemDraft {
    fn commit(self: Box<Self>, items: Vec<TranscriptItem>) -> Result<(), WriteFailed> {
        if self.t.fail_write.load(Ordering::SeqCst) {
            return Err(WriteFailed {
                message: "disk full".into(),
            });
        }
        self.t.items.lock().unwrap().extend(items);
        *self.t.version.lock().unwrap() += 1;
        Ok(())
    }
    fn abandon(self: Box<Self>, _cause: AbandonCause) {}
}
pub struct SharedTranscript(pub Arc<MemoryTranscript>);
impl TranscriptRead for SharedTranscript {
    fn derive(&self) -> Result<DerivedHistory, HistoryError> {
        Ok(DerivedHistory {
            items: self.0.items(),
            version: *self.0.version.lock().unwrap(),
        })
    }
}
impl TranscriptWrite for SharedTranscript {
    fn begin_attempt(&self) -> AttemptDraft {
        AttemptDraft::new(Box::new(MemDraft { t: self.0.clone() }))
    }
}

#[derive(Default)]
pub struct MemoryInbox {
    next_step: Mutex<VecDeque<RunInput>>,
    next_turn: Mutex<VecDeque<RunInput>>,
    pub taken: Mutex<Vec<String>>,
    pub disposed: Mutex<Vec<PendingInputs>>,
}
impl MemoryInbox {
    pub fn new() -> Self {
        Self {
            next_step: Mutex::new(VecDeque::new()),
            next_turn: Mutex::new(VecDeque::new()),
            taken: Mutex::new(Vec::new()),
            disposed: Mutex::new(Vec::new()),
        }
    }
}
impl InputInbox for MemoryInbox {
    fn push(&self, input: RunInput) {
        match input {
            RunInput::NextStep(_) => self.next_step.lock().unwrap().push_back(input),
            RunInput::NextTurn(_) => self.next_turn.lock().unwrap().push_back(input),
        }
    }
    fn take(&self, at: Boundary) -> Vec<RunInput> {
        let taken: Vec<RunInput> = match at {
            Boundary::Step => self.next_step.lock().unwrap().drain(..).collect(),
            Boundary::Turn => self.next_turn.lock().unwrap().drain(..).collect(),
        };
        for i in &taken {
            match i {
                RunInput::NextStep(t) | RunInput::NextTurn(t) => {
                    self.taken.lock().unwrap().push(t.clone())
                }
            }
        }
        taken
    }
    fn dispose(&self, rule: OnCancel) -> PendingInputs {
        match rule {
            OnCancel::Clear => {
                self.next_step.lock().unwrap().clear();
                self.next_turn.lock().unwrap().clear();
                let p = PendingInputs::Cleared;
                self.disposed.lock().unwrap().push(p.clone());
                p
            }
            OnCancel::RetainUnstarted => {
                let count =
                    self.next_step.lock().unwrap().len() + self.next_turn.lock().unwrap().len();
                let p = PendingInputs::Retained { count };
                self.disposed.lock().unwrap().push(p.clone());
                p
            }
        }
    }
}

/// 固定间隔重试：`max` 是尝试总数上限（含首次请求），`max: 2` 最多发出 2 次请求。
pub struct FixedRetry {
    pub max: u32,
    pub delay: Duration,
}
impl RetryPolicy for FixedRetry {
    fn decide(&self, _failure: &ModelError, attempt: u32) -> RetryDecision {
        if attempt < self.max {
            RetryDecision::RetryAfter(self.delay)
        } else {
            RetryDecision::Stop
        }
    }
}
pub struct DenyRetry;
impl RetryPolicy for DenyRetry {
    fn decide(&self, _failure: &ModelError, _attempt: u32) -> RetryDecision {
        RetryDecision::Stop
    }
}

/// 每次 `open` 创建一个独立的内存输入队列，并保留最近一个供用例检查。
#[derive(Default)]
pub struct MemoryInboxFactory {
    last: Mutex<Option<Arc<MemoryInbox>>>,
}
impl MemoryInboxFactory {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn last(&self) -> Option<Arc<MemoryInbox>> {
        self.last.lock().unwrap().clone()
    }
}
impl InputInboxFactory for MemoryInboxFactory {
    fn open(&self) -> Arc<dyn InputInbox> {
        let inbox = Arc::new(MemoryInbox::new());
        *self.last.lock().unwrap() = Some(inbox.clone());
        inbox
    }
}
