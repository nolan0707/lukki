//! AGENT-001 Agent Loop 对外契约骨架。只写调用方与端口提供方看得到的类型，
//! 对应 `docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`。

use std::sync::Arc;
use std::time::Duration;

pub type TurnIndex = usize;
pub type StepIndex = usize;

/// 一次运行的请求描述。
#[derive(Clone)]
pub struct RunRequest {
    pub(crate) prompt: Option<String>,
    pub(crate) max_turns: Option<u32>,
    pub(crate) budget_tokens: Option<u64>,
    pub(crate) retry: Option<Arc<dyn RetryPolicy>>,
    pub(crate) on_cancel: OnCancel,
}

impl RunRequest {
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: Some(prompt.into()),
            max_turns: None,
            budget_tokens: None,
            retry: None,
            on_cancel: OnCancel::RetainUnstarted,
        }
    }
    pub fn resume() -> Self {
        Self {
            prompt: None,
            max_turns: None,
            budget_tokens: None,
            retry: None,
            on_cancel: OnCancel::RetainUnstarted,
        }
    }
    pub fn max_turns(mut self, turns: u32) -> Self {
        self.max_turns = Some(turns);
        self
    }
    pub fn budget(mut self, tokens: u64) -> Self {
        self.budget_tokens = Some(tokens);
        self
    }
    pub fn retry(mut self, policy: Arc<dyn RetryPolicy>) -> Self {
        self.retry = Some(policy);
        self
    }
    pub fn on_cancel(mut self, rule: OnCancel) -> Self {
        self.on_cancel = rule;
        self
    }
}

/// 驱动方提交的输入：变体表示调用方希望它在下一个 Step 边界还是下一个 Turn 边界生效。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunInput {
    NextStep(String),
    NextTurn(String),
}
/// `InputReceipt::Accepted` 回告的生效边界类别，与 `RunInput` 的两种意图一一对应。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputTiming {
    NextStep,
    NextTurn,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputReceipt {
    Accepted(InputTiming),
    Closed,
}

/// Loop 从 inbox 领取输入时的边界位置；`InputInbox::take` 只收到此参数，不解析输入内容。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    Step,
    Turn,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnCancel {
    Clear,
    RetainUnstarted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingInputs {
    Cleared,
    Retained { count: usize },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cleanup {
    /// 已启动调用已收敛，清理完成。
    Cleaned,
    /// 运行已结束且清理未收敛（仅协作信号或提供方未报告）。
    NotReported,
    /// 调用方等待超时；运行可能仍在进行，可再次调用 `wait_cleanup`。
    TimedOut,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelReceipt {
    Accepted,
    AlreadyFinished,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    NoToolCalls,
    AllTerminate,
    NoWork,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    MaxTurns,
    Budget,
    Length,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelError {
    pub retryable: bool,
    pub message: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopFailure {
    Model(ModelError),
    Tool(ToolError),
    Internal(&'static str),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelReport {
    pub pending_inputs: PendingInputs,
    /// 取消路径上的清理结果：`Cleaned`（已启动调用已收敛）或 `NotReported`（仅协作信号或提供方未报告）；`TimedOut` 只出现在 `wait_cleanup` 返回值中。
    pub cleanup: Cleanup,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnEnd {
    Completed(Stop),
    Limited(LimitKind),
    Failed(LoopFailure),
    Cancelled(CancelReport),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunEnd {
    Completed(Stop),
    Limited(LimitKind),
    Failed(LoopFailure),
    Cancelled(CancelReport),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepEnd {
    Responded,
    Limited(LimitKind),
    Failed(LoopFailure),
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallOutcome {
    Completed {
        call: CallId,
        output: String,
        terminate: bool,
    },
    Failed {
        call: CallId,
        error: ToolError,
        recoverable: bool,
    },
    Rejected {
        call: CallId,
        reason: RejectReason,
    },
    Cancelled {
        call: CallId,
    },
}
impl CallOutcome {
    pub fn call(&self) -> &CallId {
        match self {
            CallOutcome::Completed { call, .. }
            | CallOutcome::Failed { call, .. }
            | CallOutcome::Rejected { call, .. }
            | CallOutcome::Cancelled { call } => call,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolError {
    pub message: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectReason {
    UnknownTool,
    Unavailable,
    InvalidArguments,
}

pub type CallId = String;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    pub id: CallId,
    pub name: String,
    pub arguments: String,
}
/// 工具声明。`parallel` 为 true 时允许与同批其他调用并发；`exclusive_key` 为 Some 时
/// 该调用与同批其他所有调用不重叠。参数是否合法、工具是否可执行由 [`ToolGateway::check`] 判定。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolDeclaration {
    pub name: String,
    pub parallel: bool,
    pub exclusive_key: Option<String>,
}
impl ToolDeclaration {
    pub fn read_only(name: &str) -> Self {
        Self {
            name: name.into(),
            parallel: true,
            exclusive_key: None,
        }
    }
    pub fn exclusive(name: &str, key: &str) -> Self {
        Self {
            name: name.into(),
            parallel: false,
            exclusive_key: Some(key.into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    Tool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestItem {
    pub role: Role,
    pub content: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRequest {
    pub items: Vec<RequestItem>,
    pub history_version: u64,
}
impl ModelRequest {
    pub fn last_role(&self) -> Role {
        self.items.last().map(|i| i.role).unwrap_or(Role::User)
    }
    pub fn contains(&self, text: &str) -> bool {
        self.items.iter().any(|i| i.content.contains(text))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TranscriptItem {
    User(String),
    Assistant(String),
    ToolResult { call: CallId, output: String },
    FailedAttempt(String),
}
impl TranscriptItem {
    pub fn text(&self) -> &str {
        match self {
            TranscriptItem::User(t)
            | TranscriptItem::Assistant(t)
            | TranscriptItem::FailedAttempt(t) => t,
            TranscriptItem::ToolResult { output, .. } => output,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedHistory {
    pub items: Vec<TranscriptItem>,
    pub version: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryError {
    pub message: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteFailed {
    pub message: String,
}

/// 模型提供方端口。`stream` 在运行的工作线程同步调用，可阻塞，调用方不提供期限；
/// 多个运行可能并发调用，实现须并发安全。收到取消信号后应尽快返回 `Cancelled`，
/// 但不保证时延；`sink` 只在本次调用内使用，实现不得跨调用保存。
pub trait ModelSource: Send + Sync {
    fn stream(
        &self,
        request: ModelRequest,
        sink: &mut dyn ResponseSink,
        cancel: &Cancellation,
    ) -> ModelResult;
}
/// 模型流回调。由 `stream` 在同一线程同步逐次调用，不并发、不重入；慢处理只影响本次响应时长。
pub trait ResponseSink {
    fn delta(&mut self, text: &str);
    fn call(&mut self, call: ToolCall);
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelResponse {
    pub length_limited: bool,
    pub tokens: u64,
}
impl ModelResponse {
    pub fn ok() -> Self {
        Self {
            length_limited: false,
            tokens: 1,
        }
    }
    pub fn limited() -> Self {
        Self {
            length_limited: true,
            tokens: 1,
        }
    }
    pub fn with_tokens(mut self, tokens: u64) -> Self {
        self.tokens = tokens;
        self
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelResult {
    Finished(ModelResponse),
    Cancelled,
    Failed(ModelError),
}

/// 工具执行方端口。`check` 在 `execute` 前逐个调用，判定未知工具、缺少执行入口或参数校验失败，
/// 这些调用不进入批次；工具声明由实现自行持有，Loop 不读取。
/// 两个方法在工作线程同步调用、可阻塞，多个运行可能并发调用，实现须并发安全。
pub trait ToolGateway: Send + Sync {
    fn check(&self, call: &ToolCall) -> Result<(), RejectReason>;
    fn execute(&self, batch: CallBatch, cancel: &Cancellation) -> BatchSettlement;
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallBatch {
    pub calls: Vec<ToolCall>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchSettlement {
    pub outcomes: Vec<CallOutcome>,
}

/// 历史读取端口：提供请求使用的派生历史。工作线程同步调用，可阻塞，多个运行可能并发调用。
pub trait TranscriptRead: Send + Sync {
    /// 返回 `Err` 时当前 Step 以失败结束，Loop 不发出请求。
    fn derive(&self) -> Result<DerivedHistory, HistoryError>;
}
/// 尝试写入端口：每次模型尝试开始一份草稿，以提交或废弃收尾。工作线程同步调用，可阻塞，
/// 多个运行可能并发调用同一实现。同一提供方可同时实现 `TranscriptRead`，但读取与写入按能力分开注入。
pub trait TranscriptWrite: Send + Sync {
    fn begin_attempt(&self) -> AttemptDraft;
}
pub struct AttemptDraft {
    inner: Box<dyn DraftSink>,
}
impl AttemptDraft {
    /// 历史提供方（`TranscriptWrite` 实现）用自定义接收器构造一份尝试草稿。
    pub fn new(inner: Box<dyn DraftSink>) -> Self {
        Self { inner }
    }
    pub fn commit(self, items: Vec<TranscriptItem>) -> Result<(), WriteFailed> {
        self.inner.commit(items)
    }
    pub fn abandon(self, cause: AbandonCause) {
        self.inner.abandon(cause);
    }
}
/// 尝试草稿的接收端，由历史提供方实现：`commit` 与 `abandon` 由 Loop 在工作线程同步调用，可阻塞，
/// 同一接收器只服务一次尝试；多个运行的接收器可能并发调用同一提供方的共享状态。
pub trait DraftSink: Send {
    fn commit(self: Box<Self>, items: Vec<TranscriptItem>) -> Result<(), WriteFailed>;
    fn abandon(self: Box<Self>, cause: AbandonCause);
}

/// 单次运行持有的待处理输入端口，由 [`InputInboxFactory::open`] 为每个运行创建，
/// 因此运行之间不共享输入。`push` 在工作线程之外（驱动方线程）调用；`take` 与 `dispose`
/// 在工作线程同步调用。实现须并发安全。
pub trait InputInboxFactory: Send + Sync {
    fn open(&self) -> Arc<dyn InputInbox>;
}
pub trait InputInbox: Send + Sync {
    fn push(&self, input: RunInput);
    fn take(&self, at: Boundary) -> Vec<RunInput>;
    /// 取消时按 `rule` 处置未读输入；规则以本次运行的 `RunRequest` 为准。
    fn dispose(&self, rule: OnCancel) -> PendingInputs;
}

/// 重试策略端口。`attempt` 是刚失败的尝试序号，从 1 起。工作线程同步调用，可阻塞；
/// 策略可跨运行共享，多个运行可能并发调用同一实现。
pub trait RetryPolicy: Send + Sync {
    fn decide(&self, failure: &ModelError, attempt: u32) -> RetryDecision;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryDecision {
    RetryAfter(Duration),
    Stop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventSource {
    Loop,
    Model,
    Tools,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbandonCause {
    WriteFailed,
    Cancelled,
    ModelFailed,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    TurnStarted {
        turn: TurnIndex,
    },
    StepStarted {
        turn: TurnIndex,
        step: StepIndex,
    },
    AttemptStarted {
        turn: TurnIndex,
        step: StepIndex,
        attempt: u32,
    },
    Delta {
        text: String,
    },
    AttemptCommitted {
        turn: TurnIndex,
        step: StepIndex,
        attempt: u32,
    },
    AttemptAbandoned {
        turn: TurnIndex,
        step: StepIndex,
        attempt: u32,
        cause: AbandonCause,
    },
    ToolBatchStarted {
        turn: TurnIndex,
        step: StepIndex,
        calls: usize,
    },
    StepFinished {
        turn: TurnIndex,
        step: StepIndex,
        end: StepEnd,
    },
    TurnFinished {
        turn: TurnIndex,
        end: TurnEnd,
    },
    RunFinished {
        end: RunEnd,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopEvent {
    pub turn: Option<TurnIndex>,
    pub step: Option<StepIndex>,
    pub source: EventSource,
    pub seq: u64,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepOutcome {
    pub attempts: u32,
    pub calls: Vec<CallOutcome>,
    pub end: StepEnd,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnOutcome {
    pub steps: Vec<StepOutcome>,
    pub end: TurnEnd,
    pub requests: Vec<ModelRequest>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunOutcome {
    pub turns: Vec<TurnOutcome>,
    pub end: RunEnd,
}

/// 取消句柄，可从任意线程调用。
#[derive(Clone)]
pub struct Cancellation {
    pub(crate) inner: Arc<CancelState>,
}
impl Cancellation {
    pub fn cancel(&self) -> CancelReceipt {
        self.inner.cancel()
    }
    pub fn is_cancelled(&self) -> bool {
        self.inner
            .cancelled
            .load(std::sync::atomic::Ordering::SeqCst)
    }
}
pub(crate) struct CancelState {
    pub(crate) cancelled: std::sync::atomic::AtomicBool,
    pub(crate) finished: std::sync::atomic::AtomicBool,
}
impl CancelState {
    pub(crate) fn new() -> Self {
        Self {
            cancelled: Default::default(),
            finished: Default::default(),
        }
    }
    fn cancel(&self) -> CancelReceipt {
        if self.finished.load(std::sync::atomic::Ordering::SeqCst) {
            return CancelReceipt::AlreadyFinished;
        }
        self.cancelled
            .store(true, std::sync::atomic::Ordering::SeqCst);
        CancelReceipt::Accepted
    }
}

pub struct LoopConfig {
    pub model: Arc<dyn ModelSource>,
    pub tools: Arc<dyn ToolGateway>,
    pub history: Arc<dyn TranscriptRead>,
    pub attempts: Arc<dyn TranscriptWrite>,
    pub inboxes: Arc<dyn InputInboxFactory>,
}

/// 循环入口：组合根构造，持有注入的端口。
#[derive(Clone)]
pub struct Loop {
    pub(crate) config: Arc<LoopConfig>,
}
impl Loop {
    pub fn new(config: LoopConfig) -> Self {
        Self {
            config: Arc::new(config),
        }
    }
    pub fn start(&self, request: RunRequest) -> Run {
        crate::minimal::start(self.config.clone(), request)
    }
}

/// 一次运行的句柄，可克隆，可从任意线程调用。
#[derive(Clone)]
pub struct Run {
    pub(crate) inner: Arc<crate::minimal::RunShared>,
}
impl Run {
    pub fn submit_input(&self, input: RunInput) -> InputReceipt {
        self.inner.submit_input(input)
    }
    pub fn cancellation(&self) -> Cancellation {
        self.inner.cancellation.clone()
    }
    /// 取得唯一的事件观察句柄；第二次调用返回 `None`。
    pub fn events(&self) -> Option<Events> {
        self.inner.take_events()
    }
    /// 等待清理结果直到 `timeout`。运行未结束或尚未收敛时返回 `TimedOut`，可再次调用；
    /// 运行已结束且清理未收敛时返回 `NotReported`。
    pub fn wait_cleanup(&self, timeout: Duration) -> Cleanup {
        self.inner.wait_cleanup(timeout)
    }
    /// 返回运行终态，不设期限：运行结束前一直等待。取消不会强制 `ModelSource::stream` 返回；
    /// 调用方可用 `wait_cleanup` 的超时作为升级观察点，但 Loop 不提供强制中止。
    pub fn wait(&self) -> Arc<RunOutcome> {
        self.inner.wait()
    }
}

/// 观察者读取事件的唯一句柄，不克隆：一个运行只有一个接收端，事件不被分走。
/// `next` 与 `next_timeout` 阻塞等待下一条事件；调用方只应由一个读取者依次调用，不得并发读取。
pub struct Events {
    pub(crate) inner: Arc<std::sync::Mutex<std::sync::mpsc::Receiver<LoopEvent>>>,
}
impl Events {
    pub fn next_timeout(&self, timeout: Duration) -> Option<LoopEvent> {
        self.inner.lock().unwrap().recv_timeout(timeout).ok()
    }
    pub fn next(&self) -> Option<LoopEvent> {
        self.inner.lock().unwrap().recv().ok()
    }
}
