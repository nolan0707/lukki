//! AGENT-005 Runtime 方案设计的公开契约骨架。
//!
//! 只定义对外类型、角色可做的操作和提供方端口，不规定目标 Crate 的内部结构。
//! 全部操作同步返回；不引入执行器或异步运行时事务边界，回调在调用方线程上同步发生。
//!
//! 并发与回调约定（R20）：
//! - 端口（`CapabilityProvider`、`DurableStore`、`RunWorker`、`TelemetrySink`）的实现不在 Runtime 内部锁上被调用；
//!   端口可以同步调用 Runtime 的查询与命令方法，也可以调用 `RunReporter`，也可以从任意线程调用。实现不得在持有
//!   自身锁时再调用 Runtime（可能死锁），也不得假定这些调用发生在调用方原线程上。
//! - `RunReporter` 的方法可从任意线程调用；同一运行的终态与清理完成后到的报告不覆盖已记录状态。
//! - `LiveObserver::on_item` 在产生该条目的线程上同步调用，此时 Runtime 未持有内部锁。观察者可以读 Runtime 状态，
//!   也可以提交命令，但不得阻塞或做耗时处理。在 `on_item` 内提交的命令所产生的条目是之后的新条目，可能在本次
//!   `on_item` 返回之前、在同一线程上嵌套送达同一观察者；观察者调用 Runtime 时不得持有自身的非重入锁。
//!   不同线程可能并发调用同一观察者的 `on_item`，观察者自行同步；不同线程产生的实时条目不保证按事件序号送达，
//!   权威顺序以 `EventSeq` 与 `Runtime::replay` 为准。观察者处理慢不影响事件日志。
//! - 端口方法允许阻塞（磁盘、网络）；契约不提供异步边界，需要异步 I/O 的实现在同步方法内自行等待。
//! - 契约不提供系统时钟。取消的宽限期由实现决定（可为 0）：中断被接受后实现先发 `WorkerSignal::Graceful`，
//!   宽限到期后发 `ForceStop` 与 `Cleanup`；最简实现宽限期为 0，在 `Interrupt` 调用内依次发出三个信号。
//!   等待点超时由外部计时源调用 `Runtime::time_out`，超时不自动结算。

use std::sync::Arc;

// ---------- 标识与作用域 ----------

/// 会话标识，由应用调用方提供。
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(pub String);

/// 写者标识，由应用调用方提供；同一会话同一时刻只有一个写者。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WriterId(pub String);

/// 输入标识，由 Runtime 在接受输入时分配。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InputId(pub u64);

/// 命令标识，每条被提交的命令一个。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CommandId(pub u64);

/// 一次运行的标识，由 Runtime 分配；同一会话的多次运行各有自己的标识与起止边界。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RunId(pub u64);

/// 审批请求或补充输入请求的标识，在请求的一生内稳定。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InteractionId(pub u64);

/// 等待点的标识：产生补充输入请求的等待位置，由运行组件给出。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WaitPointId(pub u64);

/// 工具调用标识，由运行组件给出。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToolCallId(pub String);

/// 事件序号的作用域。序号只在所属作用域内可比。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EventScope {
    /// 整个 Runtime 作用域（关闭等 Runtime 级事件）。
    Runtime,
    /// 会话作用域。
    Session(SessionId),
}

/// 带作用域标注的事件序号。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EventSeq {
    pub scope: EventScope,
    pub number: u64,
}

/// 持久回放的起点：从该序号之后继续。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventCursor(pub EventSeq);

// ---------- 能力集合 ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CapabilityKind {
    Loop,
    Session,
    Tools,
    Model,
}

/// 应用调用方在创建 Runtime 时指定的一项能力。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CapabilityEntry {
    pub kind: CapabilityKind,
    pub name: String,
}

/// 运行时使用的能力列表（F08-S1）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilitySet {
    pub entries: Vec<CapabilityEntry>,
}

// ---------- 配置 ----------

/// 创建 Runtime 时的配置。只包含需求要求可调的两项（F02）：跨会话是否并行、活动运行容量上限。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// 是否允许不同会话的运行同时进行。
    pub allow_parallel_sessions: bool,
    /// 整个 Runtime 同时活动的运行上限；`None` 表示不设上限。
    pub capacity: Option<usize>,
}

// ---------- 命令与命令结果 ----------

/// 应用调用方提交的命令。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// 在会话上启动一次运行。会话空闲时创建运行；有活动运行或在清理中时排到下一轮。
    Start {
        session: SessionId,
        writer: WriterId,
        text: String,
    },
    /// 继续会话的上一次运行：会话在本 Runtime 内已有过运行时与 `Start` 处置相同；
    /// 从没有过运行的会话得到 `Rejection::NoPreviousRun`。
    Continue {
        session: SessionId,
        writer: WriterId,
        text: String,
    },
    /// 向会话提交补充输入。
    Input {
        session: SessionId,
        writer: WriterId,
        text: String,
    },
    /// 撤回一条仍在排队的输入。
    Withdraw { input: InputId },
    /// 请求中断一次运行。
    Interrupt { run: RunId },
    /// 关闭 Runtime：与 `Runtime::close` 执行同一关闭步骤（首次产生效果，之后只重新评估资源清理）；
    /// 回执为 `Accepted { disposition: Closing }`，关闭中重复发送仍得到该回执，已关闭时得到 `RuntimeClosed`。
    /// 回执不携带关闭报告，资源清理与持久化结果经 `Runtime::close()` 读取。
    Close,
}

/// 命令被接受后的处置；调用方凭它知道这次输入去了哪里。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// 创建了新运行。
    Started { run: RunId },
    /// 进入当前活动运行。
    IntoCurrent { run: RunId },
    /// 已接受，排在当前运行之后作为下一轮。
    Queued { input: InputId },
    /// 排队输入已被撤回。
    Withdrawn { input: InputId },
    /// 中断请求已被接受；运行终态随后从运行视图或事件看到。
    InterruptRequested { run: RunId },
    /// 关闭已开始。
    Closing,
}

/// 命令被拒绝的原因；调用方据此处置，不必解析文本。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rejection {
    /// 关闭已开始，不再接受命令。
    RuntimeClosing,
    /// Runtime 已关闭。
    RuntimeClosed,
    /// 命令本身不合法（如缺少会话或运行标识）。
    InvalidCommand { reason: String },
    /// 同一会话已有其他写者。
    WriterConflict { held_by: WriterId },
    /// 达到创建时配置的容量上限。
    CapacityFull,
    /// 创建时配置为不允许跨会话并行，且其他会话有活动运行。
    ParallelNotAllowed,
    /// `Continue` 的会话在本 Runtime 内从未有过运行。
    NoPreviousRun,
    /// 运行当前没有可中断点。
    NoInterruptiblePoint,
    /// 引用的运行不存在。
    UnknownRun,
    /// 引用的运行已到终态。
    RunEnded,
    /// 中断已被接受，运行正在取消中。
    AlreadyStopping,
    /// 引用的排队输入不存在或已被处理。
    UnknownInput,
}

/// 命令回执。`command` 是这次命令的标识，被拒绝时也分配，用于关联事件与日志。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandReceipt {
    pub command: CommandId,
    pub outcome: CommandOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandOutcome {
    /// `session`：除 `Close` 外为命令所指会话；`Close` 为 `None`。
    /// `run`：`Started`、`IntoCurrent` 为对应运行，`InterruptRequested` 为被中断运行；
    /// `Queued`、`Withdrawn`、`Closing` 为 `None`。`Queued` 的后续运行在启动后经 `run_for_input` 查询。
    Accepted {
        session: Option<SessionId>,
        run: Option<RunId>,
        disposition: Disposition,
    },
    Rejected(Rejection),
}

impl CommandReceipt {
    pub fn disposition(&self) -> Option<&Disposition> {
        match &self.outcome {
            CommandOutcome::Accepted { disposition, .. } => Some(disposition),
            CommandOutcome::Rejected(_) => None,
        }
    }

    pub fn rejection(&self) -> Option<&Rejection> {
        match &self.outcome {
            CommandOutcome::Accepted { .. } => None,
            CommandOutcome::Rejected(rejection) => Some(rejection),
        }
    }
}

// ---------- 运行、会话与关闭的可观察状态 ----------

/// 运行终态。只出现一次；取消后到达的旧结果不产生新终态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalState {
    Succeeded,
    Failed,
    Interrupted,
}

/// 清理完成状态，与运行终态分开观察（F04）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupState {
    Pending,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Running,
    /// 中断已被接受，运行尚未到终态；`cleanup` 仍为 `Pending`。
    Cancelling,
    Terminal(TerminalState),
}

/// 一次运行的对外视图。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunView {
    pub run: RunId,
    pub session: SessionId,
    /// 启动这次运行的命令：由 `Start`/`Continue`/`Input` 创建或排队转来的运行取原命令标识；
    /// 由补充输入回复在运行结束后转为运行的取 `None`（它不是任何命令触发的）。
    pub command: Option<CommandId>,
    /// 触发这次运行的输入；排队后转为运行的输入在这里关联回原输入（F02-S3）。
    pub input: Option<InputId>,
    pub state: RunState,
    pub cleanup: CleanupState,
}

/// 会话的对外视图。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionView {
    pub session: SessionId,
    /// 当前活动运行；同一时刻至多一个。
    pub active: Option<RunId>,
    /// 等待处理的输入，按接受顺序排列。
    pub queued: Vec<InputId>,
    /// 中断被接受、清理尚未完成的运行正在占用会话（F07-S2）。由中断被接受置真，清理完成后置假；
    /// `close` 发起的取消不改变该字段（关闭后会话不再接受命令）。
    pub cleaning: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeState {
    Open,
    /// 关闭已开始：不再接受命令（`Close` 除外），正在结束待答请求、丢弃排队输入并通知活动运行。
    Closing,
    /// 不再接受任何命令，能力已释放。持久化关闭结果与在途运行的清理结果见 `CloseReport`。
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeSnapshot {
    pub state: RuntimeState,
    /// 在事件日志中但没有被存储方保存的事件序号：存储方 `record` 返回 `RecordOutcome::Failed` 的事件，
    /// 以及持久化关闭之后才产生的事件（在途运行的终态与清理完成；Runtime 此时不再调用 `record`）。
    /// 这些事件仍可经 `replay` 读取，不保证重开后存在。
    pub undurable: Vec<EventSeq>,
    pub sessions: Vec<SessionView>,
}

/// 关闭的资源清理结果。超时不算完成。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupOutcome {
    Complete,
    TimedOut,
}

/// 关闭的持久化结果，与资源清理分别报告（F04-S4）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersistenceClose {
    Closed,
    Failed {
        reason: String,
    },
    /// 首次 `close` 尚未返回时（从观察者、端口或其他线程）再次调用得到：持久化还没有关闭完，
    /// 结果以首次调用的返回值为准，或在它返回后再调用一次。
    InProgress,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseReport {
    pub resources: CleanupOutcome,
    pub persistence: PersistenceClose,
}

// ---------- 交互请求 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InteractionKind {
    Approval { tool_call: ToolCallId },
    SupplementalInput { wait_point: WaitPointId },
}

/// 交互请求的来源标注：只在当前进程内等待，或随持久执行恢复（F01-S4）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionOrigin {
    InProcess,
    RecoveredFromDurable,
}

/// 交互请求的结束方式；回复结果、请求状态、事件与关闭流程共用这一种表示。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InteractionOutcome {
    /// 审批回复结算：允许或拒绝。
    Approval { approved: bool },
    /// 补充输入回复结算：成为后续执行可处理的输入，并关联回原等待点。所属运行仍在运行时作为当前
    /// 运行的输入（发 `InputAccepted`），否则入队并发 `InputQueued`，会话无活动运行且不在清理中时
    /// 随即作为下一轮运行启动（该运行的 `command` 为 `None`，`input` 为该输入）。
    Input { input: InputId },
    /// 回复方用 `Reply::Cancel` 撤回（审批与补充输入请求均可），或关闭 Runtime 时结束为取消。
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InteractionStatus {
    Pending,
    /// 带计时的等待点超时：只标为待定，不算结算（F06-S6），仍可回复或撤回。
    TimedOutPending,
    /// 已结束，之后不再改变。
    Closed(InteractionOutcome),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteractionView {
    pub id: InteractionId,
    pub kind: InteractionKind,
    pub session: SessionId,
    pub run: RunId,
    pub origin: InteractionOrigin,
    pub status: InteractionStatus,
}

/// 审批与补充输入提供方对某个请求的回复。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// 只对审批请求有效，结束为 `InteractionOutcome::Approval { approved: true }`。
    Approve,
    /// 只对审批请求有效，结束为 `InteractionOutcome::Approval { approved: false }`。
    Deny,
    /// 只对补充输入请求有效，结束为 `InteractionOutcome::Input`。
    Input(String),
    /// 对审批与补充输入请求均有效，结束为 `InteractionOutcome::Cancelled`。
    Cancel,
}

/// 回复不生效的原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyRejection {
    UnknownInteraction,
    /// 请求已以审批或补充输入方式结算，不再接受回复。
    AlreadyClosed,
    /// 请求已被回复方撤回或随关闭结束为 `Cancelled`，迟到或重复回复不生效。
    Cancelled,
    /// 回复与请求类型不符；请求保持原状态，可改正重发。
    KindMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplyOutcome {
    Closed(InteractionOutcome),
    NotEffective(ReplyRejection),
}

// ---------- 事件与读取 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    /// 中断请求被接受；`RunStarted`、`InputQueued`、`InputAccepted`、`InputWithdrawn`、`RuntimeClosing`
    /// 分别是其他命令被接受时的结果事件，不另发本事件。
    InterruptAccepted {
        run: RunId,
    },
    /// 运行开始。由补充输入回复在运行结束后触发的运行，其事件的 `command` 为 `None`（同 `RunView.command`）。
    RunStarted,
    RunTerminal {
        state: TerminalState,
    },
    CleanupCompleted,
    InteractionRequested {
        interaction: InteractionView,
    },
    InteractionClosed {
        interaction: InteractionId,
        outcome: InteractionOutcome,
    },
    /// 补充输入已作为输入进入执行，`wait_point` 是它关联的等待点。
    InputAccepted {
        input: InputId,
        wait_point: Option<WaitPointId>,
    },
    InputQueued {
        input: InputId,
    },
    InputWithdrawn {
        input: InputId,
    },
    /// 关闭 Runtime 时仍在排队的输入被丢弃，不会产生后续运行。
    InputDiscarded {
        input: InputId,
    },
    RuntimeClosing,
    RuntimeClosed,
}

/// Runtime 事件日志中的一条事件，经 `replay` 读取并交给存储方记录。`session`、`run`、`command` 是可关联标识，
/// 能关联的都填写。事件是否已被存储方保存见 `RuntimeSnapshot.undurable`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeEvent {
    pub seq: EventSeq,
    pub session: Option<SessionId>,
    pub run: Option<RunId>,
    pub command: Option<CommandId>,
    pub kind: EventKind,
}

/// 实时订阅收到的条目。实时条目可能重复或迟到，但不会产生新的运行或第二次终态（F03-S4）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveItem {
    Event(RuntimeEvent),
    /// 重复的状态通知，指向已有事件。
    Repeated {
        of: EventSeq,
    },
    /// 迟到结果，属于已有运行。
    Late {
        run: RunId,
        tool_call: ToolCallId,
    },
}

/// 实时观察者由前端与观察方实现，经 `Runtime::subscribe` 传入；同一观察者的 `on_item` 可能被多个线程并发调用。
pub trait LiveObserver: Send + Sync {
    fn on_item(&self, item: &LiveItem);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SubscriptionId(pub u64);

/// 持久回放批次。`next` 是下次回放的起点，没有更多事件时为 `None`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayBatch {
    pub events: Vec<RuntimeEvent>,
    pub next: Option<EventCursor>,
}

// ---------- 恢复报告 ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryAvailability {
    Readable,
    Missing,
    Corrupted,
}

/// 结果不明的工具副作用，重开时标为待处理（F05-S3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingEffect {
    pub tool_call: ToolCallId,
}

/// 执行恢复结果；与历史可读性分开报告（F05）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionRecovery {
    None,
    /// 未完成执行被恢复为至少一次：同一执行可能再次发生。
    AtLeastOnce {
        side_effects: Vec<PendingEffect>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryReport {
    pub history: HistoryAvailability,
    pub execution: ExecutionRecovery,
}

// ---------- 遥测（独立观察面） ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TelemetryItem {
    pub name: String,
    pub run: Option<RunId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportOutcome {
    Exported,
    Lost,
}

/// 遥测导出失败在观察面留下的测量缺口。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasurementGap {
    pub item: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TelemetryReport {
    pub items: Vec<TelemetryItem>,
    pub gaps: Vec<MeasurementGap>,
}

// ---------- 对外能力：Runtime ----------

/// 应用调用方、前端与观察方、审批与补充输入提供方、观察与评价方共用的对外对象。
/// 所有操作同步返回；完成点与期限见各方法注释。
#[allow(clippy::module_name_repetitions)]
pub trait Runtime: Send + Sync {
    /// 创建时指定的能力集合；生命周期内不变（F08-S1）。
    fn capabilities(&self) -> CapabilitySet;
    /// 提交命令；返回回执即表示命令被接受或拒绝，不表示工作完成。
    fn send(&self, command: Command) -> CommandReceipt;
    /// 查询运行视图；未知运行返回 `None`。
    fn run(&self, run: RunId) -> Option<RunView>;
    /// 查询排队输入转成的后续运行（F02-S3）；未转为运行返回 `None`。
    fn run_for_input(&self, input: InputId) -> Option<RunId>;
    /// 补充输入回复关联的原等待点（F06-S5）。
    fn input_origin(&self, input: InputId) -> Option<WaitPointId>;
    fn session(&self, session: &SessionId) -> Option<SessionView>;
    fn snapshot(&self) -> RuntimeSnapshot;
    fn interaction(&self, id: InteractionId) -> Option<InteractionView>;
    /// 待答的交互请求（`Pending` 与 `TimedOutPending`），按标识升序。
    fn pending_interactions(&self) -> Vec<InteractionView>;
    /// 回复交互请求；已结束或未知的请求返回 `NotEffective`。
    fn respond(&self, interaction: InteractionId, reply: Reply) -> ReplyOutcome;
    /// 外部计时源报告等待点超时；只把 `Pending` 标为 `TimedOutPending`，不结算。已 `Closed` 的请求保持不变
    /// 并返回其视图；未知请求返回 `None`。
    fn time_out(&self, interaction: InteractionId) -> Option<InteractionView>;
    /// 订阅此后的实时条目；不回放既有事件（既有事件经 `replay` 读取）。
    fn subscribe(&self, observer: Arc<dyn LiveObserver>) -> SubscriptionId;
    /// 取消订阅；未知的 `SubscriptionId` 不做事，不报错。
    fn unsubscribe(&self, id: SubscriptionId);
    /// 从游标之后读取事件日志；`limit` 为本次最多返回的事件数。
    fn replay(&self, after: Option<EventCursor>, limit: usize) -> ReplayBatch;
    /// 重开后报告历史可读性与执行恢复（F05）；不自动续跑。
    fn reopen(&self, session: &SessionId) -> RecoveryReport;
    fn telemetry(&self) -> TelemetryReport;
    /// 关闭 Runtime，与 `send(Command::Close)` 执行同一关闭步骤，并返回关闭报告。首次调用依次：进入 `Closing`
    /// 并拒绝新命令；待答交互请求以 `Cancelled` 结束；排队输入被丢弃（`InputDiscarded`）；向活动运行发宽限、
    /// 强制停止与清理信号；进入 `Closed` 并释放能力；关闭持久化。不等待在途运行结束：`resources` 报告返回时
    /// 清理是否已全部完成，`TimedOut` 表示仍有运行未清理完。之后再次调用不重复上述步骤，只重新评估 `resources`，
    /// `persistence` 保持首次关闭的结果（首次关闭尚未返回时的重入调用得到 `PersistenceClose::InProgress`）。
    fn close(&self) -> CloseReport;
}

// ---------- 提供方端口（边界另一侧实现） ----------

/// 能力提供方：看到能力在运行中被调用，以及运行结束、取消或关闭后被释放（F08-S2）。
pub trait CapabilityProvider: Send + Sync {
    fn invoked(&self, entry: &CapabilityEntry, run: RunId);
    fn released(&self, entries: &[CapabilityEntry], cause: ReleaseCause);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseCause {
    RunEnded(TerminalState),
    RuntimeClosed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExecutionId(pub u64);

/// 重开时对未完成执行记录的处置结果（F05-S4）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimOutcome {
    Retained,
    Released,
}

/// 持久存储中一条未完成执行记录。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredExecution {
    pub id: ExecutionId,
    /// 对该执行中工具副作用是否结果未知。
    pub unknown_effects: Vec<PendingEffect>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredSession {
    pub history: HistoryAvailability,
    pub unfinished: Vec<StoredExecution>,
}

/// 读取会话历史。
pub trait SessionHistoryStore: Send + Sync {
    fn load_session(&self, session: &SessionId) -> StoredSession;
}

/// 认领未完成执行记录；返回记录被保留还是释放（F05-S4）。
pub trait ExecutionClaimer: Send + Sync {
    fn claim_execution(&self, session: &SessionId, execution: ExecutionId) -> ClaimOutcome;
}

/// 单个持久条目的写入结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordOutcome {
    Stored,
    /// 条目仍在 Runtime 内存日志中并可经 `replay` 读取，其序号出现在 `RuntimeSnapshot.undurable`。
    Failed,
}

pub trait RecordSink: Send + Sync {
    /// 记录一条事件；Runtime 在持久化关闭之后不再调用本方法。
    fn record(&self, event: &RuntimeEvent) -> RecordOutcome;
}

/// 关闭持久化；`Err` 的原因进入 `PersistenceClose::Failed`。
pub trait StoreCloser: Send + Sync {
    fn close(&self) -> Result<(), String>;
}

/// 持久存储方：四类能力分别定义，组合 trait 只汇总、不新增方法（R19）。
pub trait DurableStore: SessionHistoryStore + ExecutionClaimer + RecordSink + StoreCloser {}

impl<T> DurableStore for T where T: SessionHistoryStore + ExecutionClaimer + RecordSink + StoreCloser
{}

/// 运行组件与后台工作方收到的信号；不响应时运行保持 `Cancelling`，关闭报告为 `TimedOut`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerSignal {
    /// 宽限开始：停止接受新工作并尽快自行结束；运行组件应正常报告终态与清理完成。
    Graceful,
    /// 宽限期到期：立即停止在途工作；运行组件应尽快报告终态与清理完成。
    ForceStop,
    /// 终止后清理资源（后台任务、句柄、临时文件），完成后报告 `report_cleanup_complete`。
    Cleanup,
}

/// 交给运行组件执行的一次运行：运行标识、所属会话、触发输入与原命令（含义同 `RunView.command`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunAssignment {
    pub run: RunId,
    pub session: SessionId,
    pub input: Option<InputId>,
    pub command: Option<CommandId>,
}

pub trait RunWorker: Send + Sync {
    fn start(&self, assignment: RunAssignment, reporter: Arc<dyn RunReporter>);
    fn signal(&self, run: RunId, signal: WorkerSignal);
}

/// 运行组件发起交互请求时给出的内容；`kind` 与 `InteractionView.kind` 是同一类型。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteractionProposal {
    pub kind: InteractionKind,
    pub origin: InteractionOrigin,
}

/// 运行组件与 Runtime 之间的报告入口，由 Runtime 提供给 `RunWorker::start`。
pub trait RunReporter: Send + Sync {
    /// 产生审批请求或补充输入请求；返回创建的请求视图。运行不存在或已到终态，或 Runtime 已离开 `Open`
    /// （关闭开始）时返回 `None`，不创建请求、不发事件。
    fn request_interaction(
        &self,
        run: RunId,
        proposal: InteractionProposal,
    ) -> Option<InteractionView>;
    /// 报告运行终态；已终态的运行不受理第二次终态。
    fn report_terminal(&self, run: RunId, state: TerminalState);
    /// 报告清理完成。终态之前报告被忽略；终态后重复报告不再产生 `CleanupCompleted`。
    fn report_cleanup_complete(&self, run: RunId);
    /// 报告运行当前是否可中断。运行创建后默认可中断；终态后的报告被忽略。
    fn report_interruptible(&self, run: RunId, interruptible: bool);
    /// 报告取消后到达的迟到结果；只通知实时订阅，不产生新运行或终态。
    fn report_late_result(&self, run: RunId, tool_call: ToolCallId);
    /// 报告重复状态通知，指向已有事件；不产生新事件。
    fn report_duplicate_state(&self, of: EventSeq);
}

/// 遥测导出端口；导出丢失时观察面记录测量缺口。
pub trait TelemetrySink: Send + Sync {
    fn export(&self, item: &TelemetryItem) -> ExportOutcome;
}

/// 创建 Runtime 所需的提供方端口。
#[derive(Clone)]
pub struct RuntimePorts {
    pub provider: Arc<dyn CapabilityProvider>,
    pub store: Arc<dyn DurableStore>,
    pub worker: Arc<dyn RunWorker>,
    pub telemetry: Arc<dyn TelemetrySink>,
}
