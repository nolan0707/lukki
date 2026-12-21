//! AGENT-006 SDK 方案设计的对外契约骨架：公开类型、提供方接口与访问器。
//! 调用流程和最简实现行为在 `minimal` 模块；这里不写规则。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

/// 调用方会话的标识，由 SDK 签发；与运行组件内部会话实例的标识无关，后者不出现在公开类型里。
pub type ConversationId = String;
pub type InputId = String;
pub type RequestId = String;

// ---------------------------------------------------------------- 配置

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSourceChoice {
    /// 默认配置来源（宿主设置等）参与合并。
    Default,
    /// 只保留运行组件给出的显式来源；默认来源（宿主设置等）不参与。
    Explicit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageChoice {
    /// 持久存储，历史可重读。
    Durable,
    /// 进程内存储，随入口结束消失。
    Memory,
    /// 不提供存储。
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponderChoice {
    /// 交互请求经事件流转交给调用方，由 `Conversation::respond` 回复。
    Host,
    /// 不配置回答方，请求不转交。
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryPolicy {
    /// 运行中提交补充输入必须显式指定语义，未指定时拒绝。
    ExplicitRequired,
    /// 未指定语义时按默认语义（当前工作结束后执行）处置。
    DefaultAfterCurrent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionSpec {
    pub name: String,
    pub source: String,
}

impl ExtensionSpec {
    pub fn new(name: &str, source: &str) -> Self {
        Self {
            name: name.into(),
            source: source.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    /// 运行组件；`None` 表示采用默认运行组件。
    pub program: Option<String>,
    pub cwd: Option<String>,
    pub config_sources: ConfigSourceChoice,
    /// 显式环境，键唯一（重复键以后出现的为准）；`None` 表示沿用默认环境。
    pub env: Option<BTreeMap<String, String>>,
    pub storage: StorageChoice,
    pub responder: ResponderChoice,
    pub delivery_policy: DeliveryPolicy,
    /// 会话只接受一次输入。
    pub single_shot: bool,
    /// 诊断摘要保留的最大字符数。
    pub diagnostics_limit: usize,
    pub extensions: Vec<ExtensionSpec>,
}

impl ClientConfig {
    pub fn new() -> Self {
        Self {
            program: None,
            cwd: None,
            config_sources: ConfigSourceChoice::Default,
            env: None,
            storage: StorageChoice::None,
            responder: ResponderChoice::Host,
            delivery_policy: DeliveryPolicy::DefaultAfterCurrent,
            single_shot: false,
            diagnostics_limit: 64,
            extensions: Vec::new(),
        }
    }

    pub fn with_cwd(mut self, cwd: &str) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    pub fn with_program(mut self, program: &str) -> Self {
        self.program = Some(program.into());
        self
    }

    pub fn with_config_sources(mut self, choice: ConfigSourceChoice) -> Self {
        self.config_sources = choice;
        self
    }

    pub fn with_env(mut self, env: Vec<(&str, &str)>) -> Self {
        self.env = Some(
            env.into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        self
    }

    pub fn with_storage(mut self, storage: StorageChoice) -> Self {
        self.storage = storage;
        self
    }

    pub fn with_responder(mut self, responder: ResponderChoice) -> Self {
        self.responder = responder;
        self
    }

    pub fn with_delivery_policy(mut self, policy: DeliveryPolicy) -> Self {
        self.delivery_policy = policy;
        self
    }

    pub fn with_single_shot(mut self, single_shot: bool) -> Self {
        self.single_shot = single_shot;
        self
    }

    pub fn with_diagnostics_limit(mut self, limit: usize) -> Self {
        self.diagnostics_limit = limit;
        self
    }

    pub fn with_extensions(mut self, extensions: Vec<ExtensionSpec>) -> Self {
        self.extensions = extensions;
        self
    }
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------- 客户端状态与配置可见性

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientState {
    Ready,
    Failed,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenFailureKind {
    Startup,
    Configuration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub kind: OpenFailureKind,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigSourceInfo {
    pub name: String,
    pub settings: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveConfig {
    pub cwd: Option<String>,
    pub sources: Vec<ConfigSourceInfo>,
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionInfo {
    pub sdk: String,
    /// 运行组件版本；不报告时为 `None`。
    pub engine: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capabilities {
    /// 运行组件是否报告了能力信息。
    pub reported: bool,
    pub names: BTreeSet<String>,
    pub unknown: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityStatus {
    Supported,
    Unsupported,
    /// 运行组件不报告能力信息，无法判断。
    Unknown,
}

impl Capabilities {
    /// 运行组件未报告能力（`reported == false`）时一律返回 `Unknown`，不采信 `names` 内容。
    pub fn status(&self, name: &str) -> CapabilityStatus {
        if !self.reported {
            CapabilityStatus::Unknown
        } else if self.names.contains(name) {
            CapabilityStatus::Supported
        } else {
            CapabilityStatus::Unsupported
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelScope {
    /// 取消只影响指定会话。
    Conversation,
    /// 入口只能整体停止，取消影响入口内所有会话。
    Client,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionState {
    Loaded,
    /// 扩展加载失败（配置无效、缺少必需组件或扩展自身出错）；使用说明中的原因，不回退到未声明的组合。
    Failed {
        reason: String,
    },
    /// 扩展加载被拒绝（例如信任边界不允许）；使用说明中的原因，生效集合不含其改动。
    Rejected {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionInfo {
    pub name: String,
    pub state: ExtensionState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustBoundary {
    pub same_privileges: bool,
    pub accessible_data: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostics {
    pub tail: String,
    pub truncated: bool,
    pub limit: usize,
}

/// 关闭入口的完成点。`Completed` 不携带原因，其余变体必须带原因。
/// - `Completed`：运行组件在 `close(grace)` 给出的期限内停止全部在途工作并释放资源。
/// - `TimedOut { reason }`：期限到达时运行组件仍未完成停止；运行组件必须强制停止，清理是否完成未确认。
/// - `PartialFailure { pending, reason }`：运行组件在期限内返回，但报告有未清理完成的项；`pending` 是运行组件给出的
///   未完成项标识（会话标识或运行组件自定的资源名，不透明），调用方只用于记录与排查，不解析其格式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseOutcome {
    Completed,
    TimedOut {
        reason: String,
    },
    PartialFailure {
        pending: Vec<String>,
        reason: String,
    },
}

impl CloseOutcome {
    pub fn completed() -> Self {
        Self::Completed
    }

    pub fn timed_out(reason: &str) -> Self {
        Self::TimedOut {
            reason: reason.into(),
        }
    }

    pub fn partial_failure(pending: Vec<&str>, reason: &str) -> Self {
        Self::PartialFailure {
            pending: pending.into_iter().map(String::from).collect(),
            reason: reason.into(),
        }
    }
}

// ---------------------------------------------------------------- 错误与恢复

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Startup,
    Transport,
    Protocol,
    Timeout,
    Cancelled,
    Unsupported,
    Closed,
    Replaced,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SdkError {
    pub kind: ErrorKind,
    pub message: String,
    /// 运行组件给出的结构化错误码（例如 `"rate_limited"`、`"E_PROTOCOL"`）；未给出时为 `None`。
    pub code: Option<String>,
    /// 关联标识（例如请求标识或运行组件会话内的操作标识），用于与事件、记录或运行组件日志对照；未给出时为 `None`。
    pub correlation: Option<String>,
    /// 其余不透明的补充细节，不保证可解析。
    pub detail: Option<String>,
    /// 原始结构化信息无法保留时为 `true`；此时 `message` 只是文本，不是完整错误，`code` 与 `correlation` 不保证可用。
    pub original_lost: bool,
}

impl SdkError {
    pub fn new(kind: ErrorKind, message: &str) -> Self {
        Self {
            kind,
            message: message.into(),
            code: None,
            correlation: None,
            detail: None,
            original_lost: false,
        }
    }

    pub fn with_code(mut self, code: &str) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn with_correlation(mut self, correlation: &str) -> Self {
        self.correlation = Some(correlation.into());
        self
    }

    pub fn with_detail(mut self, detail: &str) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn text_only(kind: ErrorKind, message: &str) -> Self {
        Self {
            kind,
            message: message.into(),
            code: None,
            correlation: None,
            detail: None,
            original_lost: true,
        }
    }
}

/// 恢复失败。恢复超过 `resume_conversation` 给出的期限时表现为 `Sdk(SdkError { kind: ErrorKind::Timeout, .. })`；
/// 失败时不产生会话，也不改变已有会话。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumeError {
    NotFound,
    Corrupted,
    Occupied,
    Unsupported,
    Sdk(SdkError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryError {
    /// 没有配置存储。
    Unavailable,
    /// 句柄已失效。
    Invalidated,
    Sdk(SdkError),
}

// ---------------------------------------------------------------- 输入、提交与结果

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Text(String),
    Command { name: String, args: Vec<String> },
}

impl Input {
    pub fn text(text: &str) -> Self {
        Input::Text(text.into())
    }

    pub fn command(name: &str, args: &[&str]) -> Self {
        Input::Command {
            name: name.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// 调用方请求的补充语义：这次输入相对会话中正在进行的工作如何执行。生效语义由运行组件决定并报告在 `Disposition` 中：
/// - 空闲时（提交时该会话没有尚未结束的工作）：所有补充语义都按普通提交执行，处置为 `Started { delivery: EffectiveDelivery::Normal }`；
///   `AfterCurrent` 在空闲时不等任何工作，不返回 `Waiting`。
/// - 运行中：`Unspecified` 在 `ExplicitRequired` 下被拒绝（`RejectedKind::DeliveryRequired`），在 `DefaultAfterCurrent` 下按“当前工作结束后执行”处置；
///   `AfterCurrent` 等当前工作结束后执行，处置为 `Waiting`；`IntoCurrent` 并入当前工作；`NewWork` 在同一会话内另起一项独立工作。
///
/// `NewWork` 不新建会话：输入仍提交到同一个 `Conversation`，属于同一会话的事件流、历史与取消范围，有各自的 `input_id` 与结果；
/// 需要另一个会话时使用 `Client::create_conversation`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// 未指定补充语义：会话空闲时按普通提交执行；运行中按会话的 `delivery_policy` 处置。
    Unspecified,
    /// 补充输入：会话运行中时等当前工作结束后再执行，不并入当前工作，也不影响当前工作的结果与终止；
    /// 会话空闲时按普通提交执行，处置为 `Started { delivery: EffectiveDelivery::Normal }`。
    AfterCurrent,
    /// 运行中补充输入：并入当前工作，结果标明并入关系。
    IntoCurrent,
    /// 运行中补充输入：在同一会话内另起一项独立工作，与当前工作并行，不等待也不并入当前工作；不新建会话。
    NewWork,
}

/// 生效的交付语义：输入实际如何被处置。调用方请求的意图见 `Delivery`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveDelivery {
    /// 会话空闲时的普通提交。
    Normal,
    /// 运行中补充输入，并入当前工作。
    IntoCurrent,
    /// 运行中补充输入，在同一会话内另起一项独立工作。
    NewWork,
}

/// 提交被拒绝的类别，调用方据此处置，不必解析原因文本。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectedKind {
    /// 入口已关闭。
    Closed,
    /// 入口启动失败。
    StartupFailed,
    /// 会话已替换、已终止或已关闭。
    ConversationInactive,
    /// 单次输入会话在运行中不接受补充输入。
    SingleShot,
    /// 会话要求显式指定补充语义。
    DeliveryRequired,
    /// 运行组件拒绝该输入。
    Engine,
    /// 运行组件或当前形态不支持请求的补充语义；原因说明不支持的语义。
    Unsupported,
}

/// 处置结果。`Started` 附带生效语义，`Waiting` 表示输入已接受、等当前工作结束后执行；调用方不必凭提交参数推断 SDK 或运行组件实际采用的语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Disposition {
    Started {
        delivery: EffectiveDelivery,
    },
    /// 已接受，等当前工作结束后执行；不会与当前工作重叠。
    Waiting,
    Rejected {
        kind: RejectedKind,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission {
    pub input_id: InputId,
    pub disposition: Disposition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionKind {
    Input {
        text: Option<String>,
        /// 并入本次执行的补充输入标识（F03）。
        inserted: Vec<InputId>,
    },
    Command {
        name: String,
        exit: i32,
        output: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutcomeFailure {
    Error,
    Denied,
    TimedOut,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Succeeded(CompletionKind),
    Failed {
        kind: OutcomeFailure,
        reason: String,
    },
    /// 工作被取消（调用方请求的取消被接受后的停止，或强制停止后确认）；`reason` 说明取消依据，不是结果内失败。
    Cancelled {
        reason: String,
    },
    /// 历史中未完成的工作（非调用方请求的取消，例如运行组件退出或进程中断），恢复时不续跑。
    Interrupted,
    /// 结果未知：不能当作确定失败，也不会自动重试。
    Unknown {
        cause: Option<SdkError>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribution {
    /// 结果属于本次输入。
    Own,
    /// 存在重叠工作，结果无法与另一项工作唯一区分。
    Ambiguous,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledOutcome {
    pub outcome: Outcome,
    pub attribution: Attribution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitOutcome {
    Completed(SettledOutcome),
    /// 本地等待超时；工作未被取消，结果仍未知。
    TimedOut,
    /// 输入被拒绝，不会出现结果。
    NotAccepted,
    Error(SdkError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeout(pub Duration);

impl From<Duration> for Timeout {
    fn from(d: Duration) -> Self {
        Self(d)
    }
}

impl Timeout {
    /// 零期限：`wait` 立即返回；`cancel` 不等待优雅停止，直接要求强制停止。
    pub const ZERO: Timeout = Timeout(Duration::ZERO);

    pub fn from_millis(ms: u64) -> Self {
        Self(Duration::from_millis(ms))
    }

    pub fn from_secs(secs: u64) -> Self {
        Self(Duration::from_secs(secs))
    }

    pub fn duration(self) -> Duration {
        self.0
    }
}

// ---------------------------------------------------------------- 交互请求与回复

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub name: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestKind {
    Approval { action: String },
    Question { prompt: String, required: bool },
    Form { fields: Vec<FormField> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractionRequest {
    pub id: RequestId,
    pub conversation: ConversationId,
    pub input: Option<InputId>,
    pub kind: RequestKind,
    /// 从请求送达起算的剩余期限；`None` 表示没有已知期限。
    pub remaining: Option<Timeout>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Approve,
    Deny,
    Answer(String),
    Form(BTreeMap<String, String>),
    Cancel,
}

/// 回复的处理结果。格式校验由 SDK 按请求类型判定；通过校验的回复转交运行组件，运行组件的回执原样返回。
/// 通过校验的回复会消耗待答请求，之后对同一请求的回复得到 `Ignored`；无效回复不消耗请求，可改正后重发。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplyResult {
    Accepted,
    /// 回复格式与请求类型不符或缺少必答项（SDK 判定）；请求仍待答。
    Invalid {
        reason: String,
    },
    /// 请求不存在、已结束、迟到、重复或会话已不活跃，或运行组件未接受该回复；不影响新请求。
    Ignored {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoBasis {
    Rule { name: String },
    Policy,
    Unattended,
}

/// 交互请求的结局。用户拒绝统一表示为 `Answered { reply: Reply::Deny }`，回答方取消表示为
/// `Answered { reply: Reply::Cancel }`；`Cancelled` 只表示未经回复而终止（如请求所属输入已结束）。
/// `Answered` 只承载经有效回复提交的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    Auto { basis: AutoBasis },
    Answered { reply: Reply },
    Cancelled,
    TimedOut,
}

// ---------------------------------------------------------------- 事件与订阅

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationState {
    Ready,
    /// 运行组件已退出，会话不再接受输入。
    Terminated,
    /// 会话句柄已被替换。
    Replaced,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    /// SDK 生成的提交事件：SDK 接受并转交运行组件的每次提交都产生，运行组件拒绝时 `disposition` 为拒绝。
    /// SDK 自身拒绝的提交（入口关闭、会话不可用、策略拒绝）不产生本事件，调用方从 `Submission.disposition` 得知。
    Submitted {
        disposition: Disposition,
    },
    Started,
    Progress {
        text: String,
    },
    InteractionRequested {
        request: InteractionRequest,
    },
    InteractionResolved {
        request: RequestId,
        resolution: Resolution,
    },
    Outcome {
        settled: SettledOutcome,
    },
    StateChanged {
        state: ConversationState,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// 会话内公开事件序号，由 SDK 按送达顺序连续分配（含 SDK 生成的 `Submitted` 事件，不跳号）。
    /// `StreamSignal::Duplicate` 中的序号也是公开序号。
    pub seq: u64,
    pub conversation: ConversationId,
    /// 涉及某次输入或工作时关联到它；`None` 表示事件无法关联（运行组件未给出关联标识），事件中明示。
    pub input: Option<InputId>,
    /// `true` 表示对应记录已确认持久化；`false` 表示实时通知先于持久写入确认到达。
    /// SDK 生成的 `Submitted` 事件不是持久化确认，固定为 `false`。
    pub durable: bool,
    pub kind: EventKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    SubscriptionEnded,
    ClientClosed,
    Replaced,
    Overflow,
    Truncated,
    ConnectionLost,
}

/// 事件流信号。
/// - `Duplicate { seq }`：运行组件重复投递已为其分配过公开序号的会话事件；`seq` 是会话级公开序号，
///   可能是本订阅建立前或其他订阅收到的事件，调用方不得据此在本地缓冲定位。SDK 无法换算（该运行组件序号
///   从未分配公开序号，或重复报告先于对应事件到达）时丢弃信号，不产生 `Duplicate`。
/// - `Late { input }`：迟到事件的关联输入，不引用公开序号。
/// - `Gap { missed }`：未送达事件数量，不引用公开序号。公开序号由 SDK 顺序分配、连续递增，不体现缺失。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamSignal {
    Duplicate { seq: u64 },
    Late { input: Option<InputId> },
    Gap { missed: usize },
    Overflow { dropped: usize },
    Truncated,
    Closed { reason: CloseReason },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamItem {
    Event(Event),
    Signal(StreamSignal),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionStatus {
    Active,
    Ended {
        reason: CloseReason,
    },
    /// 回调返回错误；`reason` 是回调给出的原因。订阅终止，工作不受影响。
    Failed {
        reason: String,
    },
}

/// 观察与记录方实现的事件观察者：调用方为自己的业务逻辑实现本 trait，经 `Conversation::subscribe` 传入。
///
/// 调用线程与时机：`on_item` 在触发送达的线程上同步调用——运行组件经 `RawEventSink` 送达的事件或信号在调用 sink 的线程上；
/// SDK 生成的条目（`submit` 产生的 `Submitted`、`Subscription::close` 或入口关闭产生的 `Closed`）在调用对应方法的线程上。
/// 同一订阅按公开序号顺序串行调用，SDK 不会并发调用同一个观察者。调用期间 SDK 持有该入口的内部状态锁，
/// 因此 `on_item` 不得重入同一 `Client`、`Conversation` 或 `Subscription` 的任何方法，也不得阻塞；
/// 触发线程若在调用 `submit` 等方法前持有调用方自己的锁，`on_item` 不得再去获取同一把锁，否则会死锁。
/// 需要回复、提交或耗时处理时在回调外进行；需要异步处理时，在 `on_item` 内把条目交给调用方自己的队列或异步通道，
/// 由后者在别的线程或任务中消费，SDK 不等待观察者的异步工作。
/// 观察者处理得慢会阻塞送达线程，可能导致运行组件缓冲达到上限并以 `StreamSignal::Overflow` 或 `Truncated` 结束该订阅。
/// 返回 `Err` 时该订阅终止并记为 `SubscriptionStatus::Failed`，工作不受影响。
pub trait EventObserver: Send + 'static {
    fn on_item(&mut self, item: &StreamItem) -> Result<(), String>;
}

/// 闭包也可以作为观察者，便于没有独立状态的简单场景。
impl<F> EventObserver for F
where
    F: FnMut(&StreamItem) -> Result<(), String> + Send + 'static,
{
    fn on_item(&mut self, item: &StreamItem) -> Result<(), String> {
        self(item)
    }
}

// ---------------------------------------------------------------- 历史记录

/// 历史读取起点，由运行组件在返回的 `History.start` 中给出：`Beginning` 表示本次读取从最早记录开始；
/// `After { seq }` 表示本次读取从该记录之后开始。`seq` 是记录序号（`Record.seq`，持久记录自己的序号空间，与 `Event.seq` 无关）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryStart {
    Beginning,
    After { seq: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordKind {
    /// 输入被接受的记录及处置；被拒绝的输入不产生本记录，也不产生结果。
    Submitted { disposition: Disposition },
    /// 已结算的结果连同归属标识；历史也保留 F02-S6 的归属。
    Outcome { settled: SettledOutcome },
    InteractionResolved {
        request: RequestId,
        resolution: Resolution,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub seq: u64,
    pub conversation: ConversationId,
    pub input: Option<InputId>,
    pub kind: RecordKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    /// 记录按 `seq` 升序返回。
    pub records: Vec<Record>,
    /// 本次读取实际采用的起点。
    pub start: HistoryStart,
    pub complete: bool,
}

// ---------------------------------------------------------------- 取消与测试支持

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancelOutcome {
    /// 运行组件接受取消请求；受影响的工作按 `grace` 内的优雅停止，超期强制停止，最终结果经等待或事件观察。
    Accepted {
        scope: CancelScope,
    },
    Rejected {
        reason: String,
    },
}

/// 入口名。上层入口用已知变体，运行组件额外入口用 `Other`，避免拼写错误静默得到 `Stable`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryName {
    Cancel,
    Replace,
    Other(String),
}

impl EntryName {
    pub fn name(&self) -> &str {
        match self {
            EntryName::Cancel => "cancel",
            EntryName::Replace => "replace",
            EntryName::Other(name) => name,
        }
    }
}

pub const ENTRY_CANCEL: EntryName = EntryName::Cancel;
pub const ENTRY_REPLACE: EntryName = EntryName::Replace;

/// 入口状态是查询结果；实际调用被拒绝时以返回的 `SdkError` 为准。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryStatus {
    Stable,
    Experimental,
    /// 废弃入口；`usable` 为 `false` 时调用被拒绝。
    Deprecated {
        replacement: Option<String>,
        usable: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestSupport {
    Available { how: String },
    Unavailable { note: String },
}

// ---------------------------------------------------------------- 提供方接口

/// 运行组件自述：一次读取得到的一组只读事实，字段含义与 `Client` 上的同名查询一致。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineDescription {
    /// 运行组件版本；不报告时为 `None`。
    pub version: Option<String>,
    pub capabilities: Capabilities,
    pub effective_config: EffectiveConfig,
    pub extensions: Vec<ExtensionInfo>,
    pub tools: BTreeSet<String>,
    pub trust_boundary: TrustBoundary,
    pub test_support: TestSupport,
    pub cancel_scope: CancelScope,
    /// 非稳定入口的状态；未列出的入口为 `Stable`。
    pub entries: Vec<(EntryName, EntryStatus)>,
    /// 未截断的诊断文本；SDK 按配置的上限截断后交给调用方。
    pub diagnostics: String,
}

impl EngineDescription {
    pub fn entry_status(&self, entry: &EntryName) -> EntryStatus {
        self.entries
            .iter()
            .find(|(name, _)| name == entry)
            .map(|(_, status)| status.clone())
            .unwrap_or(EntryStatus::Stable)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelAck {
    pub accepted: bool,
    pub reason: Option<String>,
}

/// 运行组件产生的事实事件。不含 `Submitted`，该事件只由 SDK 生成。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawEventKind {
    Started,
    Progress {
        text: String,
    },
    InteractionRequested {
        request: InteractionRequest,
    },
    InteractionResolved {
        request: RequestId,
        resolution: Resolution,
    },
    /// 工作发出的交互请求无效（缺少必填内容或类型无法识别）；SDK 不把它当作可回复请求，而是以带原因的
    /// `Outcome::Failed { kind: OutcomeFailure::Error, .. }` 结算关联输入，经事件与记录让观察方看到同一结果。
    InvalidInteractionRequest {
        request: RequestId,
        reason: String,
    },
    Outcome {
        settled: SettledOutcome,
    },
    StateChanged {
        state: ConversationState,
    },
}

/// 运行组件信号。序号字段都是运行组件自己的会话内事件序号，SDK 换算为公开序号后才交给订阅方。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawSignal {
    /// 重复投递的已送达运行组件事件；SDK 换算为该事件的公开序号。
    Duplicate {
        engine_seq: u64,
    },
    Late {
        input: Option<InputId>,
    },
    Gap {
        missed: usize,
    },
    Overflow {
        dropped: usize,
    },
    Truncated,
    Closed {
        reason: CloseReason,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawKind {
    /// 运行组件事件及其会话内序号（单调递增）。SDK 生成的 `Submitted` 不占用运行组件序号。
    Event {
        seq: u64,
        kind: RawEventKind,
    },
    Signal(RawSignal),
}

/// 经会话通道回传的一条事件或信号。所属会话由回传它的 sink 决定，不由运行组件在事件里填写。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEvent {
    pub input: Option<InputId>,
    pub durable: bool,
    pub kind: RawKind,
}

/// 一个会话的事件回传入口，由 SDK 在开通、恢复或替换会话时交给运行组件。
pub type RawEventSink = Arc<dyn Fn(RawEvent) + Send + Sync>;

/// 运行组件：SDK 所驱动的 Agent 运行一侧（进程内库、子进程或远程服务的适配）。
/// 由组合根选择实现，测试替身也实现它。它只负责整体的启停、自述和开通会话通道；
/// 单个会话上的操作在 [`ConversationChannel`]。
///
/// 约定：`describe` 在任何时候都可调用，包括启动失败之后；`open` 与 `resume` 只在 `start` 成功后调用；
/// `shutdown` 之后不再调用 `open` 与 `resume`。
pub trait Engine: Send + Sync + 'static {
    fn start(&self, config: &ClientConfig) -> Result<(), Failure>;
    /// 按给定配置读取自述。
    fn describe(&self, config: &ClientConfig) -> EngineDescription;
    /// 为一个新会话开通通道。`conversation` 是 SDK 签发的会话标识。
    fn open(
        &self,
        conversation: &ConversationId,
        events: RawEventSink,
    ) -> Result<Arc<dyn ConversationChannel>, Failure>;
    /// 为一个已持久保存的会话重新开通通道。`conversation` 是该会话原有的标识。
    /// `timeout` 是调用方给出的恢复期限：实现必须在期限内返回；期限内无法完成时中止恢复，
    /// 返回 `ResumeError::Sdk(SdkError { kind: ErrorKind::Timeout, .. })`，不创建可用的会话。
    fn resume(
        &self,
        conversation: &ConversationId,
        events: RawEventSink,
        timeout: Timeout,
    ) -> Result<Arc<dyn ConversationChannel>, ResumeError>;
    /// 关闭运行组件。`grace` 是调用方给出的关闭期限：实现必须在期限内停止全部在途工作并释放资源后返回 `CloseOutcome::Completed`；
    /// 期限内未能清理完的项以 `PartialFailure { pending, reason }` 报告；期限到达仍未完成停止时必须强制停止并返回
    /// `CloseOutcome::TimedOut { reason }`。实现必须在 `grace` 内返回。
    fn shutdown(&self, grace: Timeout) -> CloseOutcome;
}

/// 会话通道：运行组件一侧承接一个调用方会话。
///
/// 会话标识由 SDK 签发并保持不变。运行组件内部用哪个会话实例承接这个会话、何时更换实例，
/// 都在通道背后，不经本接口暴露：更换实例后通道继续可用，事件继续经开通时拿到的 sink 送达，
/// 事件序号继续递增，`history` 返回的仍是这个会话的记录。
///
/// 通道只产生事实；公开序号、关联、订阅分发、回复校验与关闭后过滤由 SDK 负责。
/// 同一会话的事件与信号按序经 sink 送达；通道方法内不得同步回调 sink。
pub trait ConversationChannel: Send + Sync {
    /// 收到的语义已由 SDK 解析：`AfterCurrent`、`IntoCurrent`、`NewWork` 或 `Unspecified`（空闲时的普通提交）。
    fn submit(&self, input_id: &InputId, input: &Input, delivery: Delivery) -> Disposition;
    /// 取消本会话的工作。`grace` 是优雅停止期限：期限内运行组件应让工作到达安全点后收尾；
    /// 期限到达仍未收尾时，运行组件必须强制停止，不等待调用方再次请求，也不再受理新的优雅停止。
    /// 最终结果经事件送达：确认停止为 `Outcome::Cancelled { reason }`；强制停止后无法确认时为 `Outcome::Unknown`。
    fn cancel(&self, grace: Timeout) -> CancelAck;
    fn respond(&self, request: &RequestId, reply: &Reply) -> ReplyResult;
    fn history(&self) -> Result<History, HistoryError>;
    /// 调用方替换会话：为接替的会话开通通道，本通道此后不再使用。`successor` 是 SDK 为接替会话签发的标识。
    fn replace(
        &self,
        successor: &ConversationId,
        events: RawEventSink,
    ) -> Result<Arc<dyn ConversationChannel>, SdkError>;
}

// ---------------------------------------------------------------- 对外对象

/// 入口句柄。`Client` 是 `Clone + Send + Sync`：可从多个线程并发调用其方法，各调用独立同步，
/// 并发调用之间不承诺先后（事件序号与记录序号仍按 SDK 或运行组件的顺序分配）。
/// `EventObserver::on_item` 可能在某个调用线程上同步执行并阻塞同一入口上的其他调用，见该 trait 的说明。
#[derive(Clone)]
pub struct Client {
    pub(crate) core: Arc<crate::minimal::ClientCore>,
}

impl Client {
    /// 用给定的运行组件（由组合根选择，包括测试替身）打开入口。
    /// 启动失败不返回 `Err`，而是体现在 `state()` 与 `failure()` 上，失败的入口仍可查询；调用方使用前应检查 `state()`。
    pub fn open_with(config: ClientConfig, engine: Arc<dyn Engine>) -> Client {
        Client {
            core: crate::minimal::open(config, engine),
        }
    }

    pub fn state(&self) -> ClientState {
        crate::minimal::client_state(&self.core)
    }

    pub fn failure(&self) -> Option<Failure> {
        crate::minimal::client_failure(&self.core)
    }

    pub fn effective_config(&self) -> EffectiveConfig {
        crate::minimal::effective_config(&self.core)
    }

    pub fn version(&self) -> VersionInfo {
        crate::minimal::version_info(&self.core)
    }

    pub fn capabilities(&self) -> Capabilities {
        crate::minimal::capabilities(&self.core)
    }

    pub fn cancel_scope(&self) -> CancelScope {
        crate::minimal::cancel_scope(&self.core)
    }

    pub fn create_conversation(&self) -> Result<Conversation, SdkError> {
        crate::minimal::create_conversation(&self.core)
    }

    /// 恢复一个已持久保存的会话。`id` 是此前从 `Conversation::id()` 得到的标识，可以来自上一个进程；
    /// 恢复得到的会话仍是这个标识。
    ///
    /// 本方法同步：返回 `Ok` 时恢复已经完成（通道已开通、会话可提交），不存在单独的“已接受”阶段；
    /// 返回 `Err` 时没有创建会话，原有会话不受影响。恢复可能因读取存储或取得独占访问而阻塞，
    /// 调用方用 `timeout` 给出期限，原样交给运行组件；超时返回 `ResumeError::Sdk(SdkError { kind: ErrorKind::Timeout, .. })`，
    /// 不产生会话，之后可重新调用。本方法不承诺超过 `timeout` 后立即返回以外的行为。
    pub fn resume_conversation(
        &self,
        id: &str,
        timeout: Timeout,
    ) -> Result<Conversation, ResumeError> {
        crate::minimal::resume_conversation(&self.core, id, timeout)
    }

    pub fn extensions(&self) -> Vec<ExtensionInfo> {
        crate::minimal::extensions(&self.core)
    }

    pub fn effective_tools(&self) -> BTreeSet<String> {
        crate::minimal::effective_tools(&self.core)
    }

    pub fn trust_boundary(&self) -> TrustBoundary {
        crate::minimal::trust_boundary(&self.core)
    }

    pub fn diagnostics(&self) -> Diagnostics {
        crate::minimal::diagnostics(&self.core)
    }

    pub fn test_support(&self) -> TestSupport {
        crate::minimal::test_support(&self.core)
    }

    /// 某个入口的稳定、实验或废弃状态。
    pub fn entry_status(&self, entry: &EntryName) -> EntryStatus {
        crate::minimal::entry_status(&self.core, entry)
    }

    /// 关闭入口。`grace` 是调用方给出的关闭期限，原样交给运行组件。
    ///
    /// 调用一开始入口即进入 `ClientState::Closed`：不再接受新提交（类别 `Closed`），全部订阅以 `ClientClosed` 结束，
    /// 关闭前尚未结算的在途工作结算为 `Outcome::Unknown`（原因 `Closed`）；之后到达的迟到事件与回复被忽略。
    /// 本方法阻塞直到运行组件返回关闭报告：`Completed` 表示期限内完成停止与清理；`TimedOut` 表示期限到达仍未完成，
    /// 运行组件已强制停止，清理结果未确认；`PartialFailure` 表示运行组件在期限内返回但有未清理完成的项，
    /// 标识列在 `pending`。三种结局下入口都保持 `Closed`，不会恢复为 `Ready`。
    /// 可重复调用：返回第一次的报告，不再调用运行组件的关闭。启动失败的入口关闭返回 `Completed`，状态保持 `Failed`。
    pub fn close(&self, grace: Timeout) -> CloseOutcome {
        crate::minimal::close_client(&self.core, grace)
    }

    /// 审批与回答方的独立回复入口：只需拿到请求所属会话标识与请求标识，不必持有会话句柄。
    /// 校验与结果语义同 `Conversation::respond`。
    pub fn respond(&self, conversation: &str, request_id: &str, reply: Reply) -> ReplyResult {
        crate::minimal::respond(&self.core, &conversation.to_string(), request_id, reply)
    }
}

/// 会话：调用方可见的持续性会话，不是运行组件内部的会话实例。
///
/// 标识由 SDK 签发，在句柄存续期间不变。运行组件内部承接它的会话实例更换时，句柄、订阅和标识都不受影响。
/// 只有调用方自己替换（`replace`）、入口关闭或运行组件退出会改变它的状态。
/// `Conversation` 是 `Clone + Send + Sync`，可跨线程共享与并发调用；并发调用之间不承诺先后。
#[derive(Clone)]
pub struct Conversation {
    pub(crate) core: Arc<crate::minimal::ClientCore>,
    pub(crate) id: ConversationId,
}

impl Conversation {
    pub fn id(&self) -> ConversationId {
        self.id.clone()
    }

    pub fn state(&self) -> ConversationState {
        crate::minimal::conversation_state(&self.core, &self.id)
    }

    pub fn submit(&self, input: Input, delivery: Delivery) -> Submission {
        crate::minimal::submit(&self.core, &self.id, input, delivery)
    }

    pub fn wait(&self, submission: &Submission, timeout: Timeout) -> WaitOutcome {
        crate::minimal::wait(&self.core, &self.id, submission, timeout)
    }

    pub fn outcome(&self, input_id: &str) -> Option<SettledOutcome> {
        crate::minimal::conversation_outcome(&self.core, &self.id, input_id)
    }

    /// 订阅事件。调用方传入自己实现的观察者；`impl EventObserver` 也接受闭包。
    /// 替换或关闭后的句柄返回 `Closed`；已终止（运行组件退出）的会话仍可订阅，不会再收到新事件。
    pub fn subscribe(&self, observer: impl EventObserver) -> Result<Subscription, SdkError> {
        crate::minimal::subscribe(&self.core, &self.id, Box::new(observer))
    }

    /// 读取持久记录。未配置存储返回 `HistoryError::Unavailable`；替换后的旧句柄返回 `Invalidated`；入口关闭后按运行组件存储结果返回。
    pub fn history(&self) -> Result<History, HistoryError> {
        crate::minimal::history(&self.core, &self.id)
    }

    /// 请求取消当前工作。`grace` 是优雅停止期限：期限内运行组件让工作到达安全点后收尾，期限到达仍未收尾则强制停止。
    /// 返回是否被接受及影响范围；被取消的工作最终以 `Outcome::Cancelled { reason }` 结束（强制停止后无法确认时为 `Outcome::Unknown`），
    /// 经 `wait`、`outcome`、事件与历史观察。`Timeout::ZERO` 表示不等待优雅停止。
    pub fn cancel(&self, grace: Timeout) -> Result<CancelOutcome, SdkError> {
        crate::minimal::cancel(&self.core, &self.id, grace)
    }

    /// 回复待答请求。`Invalid` 时请求仍待答，可改正后重发；被接受或忽略后请求不再待答。
    /// 与 `Client::respond` 是同一操作；持有会话句柄时用本方法，只拿到标识时用 `Client::respond`。
    pub fn respond(&self, request_id: &str, reply: Reply) -> ReplyResult {
        crate::minimal::respond(&self.core, &self.id, request_id, reply)
    }

    /// 替换会话，返回新句柄；旧句柄与旧订阅失效。
    pub fn replace(&self) -> Result<Conversation, SdkError> {
        crate::minimal::replace_conversation(&self.core, &self.id)
    }
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client").finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Conversation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Conversation")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription")
            .field("conversation", &self.conversation)
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

#[derive(Clone)]
pub struct Subscription {
    pub(crate) core: Arc<crate::minimal::ClientCore>,
    pub(crate) conversation: ConversationId,
    pub(crate) id: u64,
}

impl Subscription {
    /// 结束本次订阅；不影响其他订阅、客户端或工作。
    pub fn close(&self) {
        crate::minimal::close_subscription(&self.core, &self.conversation, self.id);
    }

    pub fn status(&self) -> SubscriptionStatus {
        crate::minimal::subscription_status(&self.core, &self.conversation, self.id)
    }
}
