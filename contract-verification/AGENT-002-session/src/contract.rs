//! AGENT-002 Session 方案设计的公开契约骨架。
//!
//! 只定义对外类型、角色操作与存储提供方端口 `SessionStorage`，不规定目标 Crate 的内部结构。

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

// ---------- 标识与位置 ----------

/// 会话标识。由创建签发，跨运行实例替换、关闭与恢复保持不变；格式不透明。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(String);

impl SessionId {
    /// 从持久表示还原标识。只检查非空；不要求该标识对应的会话已存在（F01-S4）。
    pub fn parse(text: &str) -> Result<Self, InvalidSessionId> {
        if text.is_empty() {
            Err(InvalidSessionId)
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidSessionId;

impl fmt::Display for InvalidSessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("会话标识不能为空")
    }
}

/// 请求标识，用于重复请求判定（F06）。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(String);

impl RequestId {
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 一次写入的编号，用于读取完成点状态。
pub type WriteId = u64;

/// 事实在会话历史中的顺序位置。
pub type Position = u64;

/// 写者令牌。由 Session 为每个运行实例或句柄签发，存储提供方据此判定写者所有权。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WriterToken(pub u64);

// ---------- 错误 ----------

/// 普通操作错误。恢复失败类别在 `RestoreReport` 中报告，不在这里合并。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionError {
    /// 标识对应的会话从未创建（F01-S4）。
    NotFound,
    /// 存储提供方报告不可恢复的存储错误。
    Storage(String),
    /// 当前句柄或运行实例已不可用于该操作。
    Unavailable,
}

/// 写入结果的可区分类别（F04、F06、F09）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// 写入失败：存储接受失败或追加失败。刷写失败不走本类别，只报告为完成点 `flushed: PointState::Failed` 或关闭结果失败。
    WriteFailed(String),
    /// 写者所有权冲突或自上次读取以来会话已被推进。
    OwnershipConflict,
    /// 句柄已关闭。
    HandleClosed,
    /// 句柄因运行实例被替换而失效。
    HandleInvalidated,
    /// 相同请求标识跨会话或跨类型复用。
    RequestConflict,
}

/// 非写入的句柄操作失败的类别。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HandleError {
    /// 句柄已关闭。
    Closed,
    /// 句柄因运行实例被替换而失效。
    Invalidated,
    /// 非写入操作（`update_config`、`revert` 读写配置或元数据）遇到存储失败。
    /// `flush` 的刷写失败不走此类别，而是报告在完成点 `flushed: PointState::Failed`。
    Storage(String),
}

/// 等待结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitError {
    /// 在给定期限内关闭未完成；关闭本身继续，可再次等待。
    TimedOut,
    /// 等待时无法访问会话（会话不存在或已不可用）；关闭未被取消。
    Session(SessionError),
}

// ---------- 配置 ----------

/// 会话运行规则。创建时给出，可通过 `SessionHandle::update_config` 修改。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionConfig {
    /// 是否配置持久化。未配置时为内存会话（F02-S11）。
    pub durable: bool,
    /// 会话忙碌时新输入的接受规则（F02-S5、F02-S6）。
    pub acceptance: AcceptanceRule,
    /// 中断后未被处理的输入如何处置（F02-S8—S10）。
    pub interrupt: InterruptRule,
}

impl SessionConfig {
    pub fn in_memory() -> Self {
        Self {
            durable: false,
            acceptance: AcceptanceRule::Accept,
            interrupt: InterruptRule::RetainPending,
        }
    }

    pub fn durable() -> Self {
        Self {
            durable: true,
            acceptance: AcceptanceRule::Accept,
            interrupt: InterruptRule::RetainPending,
        }
    }

    pub fn with_acceptance(mut self, rule: AcceptanceRule) -> Self {
        self.acceptance = rule;
        self
    }

    pub fn with_interrupt(mut self, rule: InterruptRule) -> Self {
        self.interrupt = rule;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptanceRule {
    /// 忙碌时也接受新输入并立即生效：作为新事实按接受顺序追加，不并入、不取消在途工作（F02-S7）。
    Accept,
    /// 忙碌时接受，等待前序工作结束后生效：进入待处理输入视图，前序工作 `finish` 后按提交顺序成为事实（F02-S6）。
    WaitAfterCurrent,
    /// 忙碌时拒绝新输入：返回 `Rejected(SessionRule)`，不产生事实（F02-S5）。
    RejectWhileBusy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptRule {
    /// 中断后未处理的待处理输入留在待处理输入视图，不成为事实（F02-S8）。
    RetainPending,
    /// 中断后未处理的待处理输入被丢弃，从待处理输入视图移除，不成为事实（F02-S9）。
    Discard,
    /// 中断后未处理的待处理输入从待处理输入视图移除，由调用方在会话外处置，不成为事实（F02-S10）。
    HandleSeparately,
}

/// 配置修改。只修改给出的字段。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigUpdate {
    pub acceptance: Option<AcceptanceRule>,
    pub interrupt: Option<InterruptRule>,
}

// ---------- 句柄状态与关闭 ----------

/// 应用调用方句柄的状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleStatus {
    Active,
    /// 运行实例被替换，旧句柄失效（F01-S2）。
    Invalidated,
    /// 句柄已关闭（F09）。
    Closed,
}

/// 关闭开始后返回的进度对象；`wait` 给出关闭完成点。
pub struct CloseHandle {
    inner: Arc<dyn CloseWait>,
}

impl CloseHandle {
    pub(crate) fn new(inner: Arc<dyn CloseWait>) -> Self {
        Self { inner }
    }

    /// 等待关闭完成，最多等待 `timeout`。超时返回 `WaitError::TimedOut`，关闭本身不回滚，
    /// 可在同一进度对象或再次调用 `close()` 得到的进度对象上继续等待。
    pub fn wait(&self, timeout: Duration) -> Result<CloseResult, WaitError> {
        self.inner.wait(timeout)
    }
}

pub(crate) trait CloseWait: Send + Sync {
    fn wait(&self, timeout: Duration) -> Result<CloseResult, WaitError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseResult {
    pub outcome: CloseOutcome,
    /// 关闭完成前在途工作的终态（F09-S2—S4）。
    pub in_flight: Vec<WorkTerminal>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloseOutcome {
    /// 待处理事实已持久化。
    Succeeded,
    Failed {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkTerminal {
    Completed,
    Cancelled,
    Failed { reason: String },
}

// ---------- 输入与完成点 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    text: String,
}

impl Input {
    pub fn text(text: &str) -> Self {
        Self {
            text: text.to_owned(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestKind {
    Input,
    Control,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestKey {
    pub id: RequestId,
    pub kind: RequestKind,
}

impl RequestKey {
    pub fn new(id: RequestId, kind: RequestKind) -> Self {
        Self { id, kind }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SubmitOptions {
    /// 参与去重判定的请求标识与类型（F06）。
    pub request: Option<RequestKey>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Disposition {
    ExecuteNow,
    WaitAfterCurrent,
    Rejected(RejectReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectReason {
    /// 会话接受规则拒绝（F02-S5）。
    SessionRule,
    /// 关闭已开始（F09-S2）。
    Closing,
}

/// 提交结果。按结局分成三类，每类携带的字段固定。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitResult {
    /// 输入被会话接受，有写入编号；`error` 为 `Some(WriteFailed)` 表示存储接受失败，
    /// 写入编号仍可查询完成点（F02-S4）。同一作用域的重复请求 `replayed` 为真并返回第一次写入的结果（F06-S4、S8）。
    Accepted {
        write_id: WriteId,
        disposition: Disposition,
        replayed: bool,
        error: Option<WriteError>,
    },
    /// 按会话接受规则或关闭状态拒绝，未产生写入编号（F02-S5、F09-S2）。
    Rejected { disposition: Disposition },
    /// 未进入会话：句柄不可用或请求冲突（F04-S10、F06-S5、F06-S6、F09-S6）。
    Failed { error: WriteError },
}

impl SubmitResult {
    pub fn accepted(write_id: WriteId, disposition: Disposition) -> Self {
        Self::Accepted {
            write_id,
            disposition,
            replayed: false,
            error: None,
        }
    }

    pub fn replayed(write_id: WriteId, disposition: Disposition) -> Self {
        Self::Accepted {
            write_id,
            disposition,
            replayed: true,
            error: None,
        }
    }

    pub fn rejected(disposition: Disposition) -> Self {
        Self::Rejected { disposition }
    }

    pub fn failed(error: WriteError) -> Self {
        Self::Failed { error }
    }

    pub fn write_id(&self) -> Option<WriteId> {
        match self {
            Self::Accepted { write_id, .. } => Some(*write_id),
            _ => None,
        }
    }

    pub fn disposition(&self) -> Option<&Disposition> {
        match self {
            Self::Accepted { disposition, .. } | Self::Rejected { disposition } => {
                Some(disposition)
            }
            Self::Failed { .. } => None,
        }
    }

    pub fn is_replayed(&self) -> bool {
        matches!(self, Self::Accepted { replayed: true, .. })
    }

    pub fn error(&self) -> Option<&WriteError> {
        match self {
            Self::Accepted { error, .. } => error.as_ref(),
            Self::Failed { error } => Some(error),
            Self::Rejected { .. } => None,
        }
    }
}

/// 中断结果：只列出待处理输入的处置；在途工作不在其中，继续运行直到 `WorkHandle::finish` 报告终态。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterruptOutcome {
    /// 中断后未被处理的输入及其处置类别（F02-S8—S10）。
    pub unprocessed: Vec<UnprocessedInput>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnprocessedInput {
    pub write_id: WriteId,
    pub disposition: UnprocessedDisposition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnprocessedDisposition {
    RetainedPending,
    Discarded,
    HandledSeparately,
}

/// 写入完成点状态。三个完成点分别报告（F02）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteCompletion {
    pub in_session: PointState,
    pub store_accepted: PointState,
    pub flushed: PointState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointState {
    Complete,
    Pending,
    Failed,
    /// 未配置持久化的会话不声明存储与刷写完成点（F02-S11）。
    NotApplicable,
}

// ---------- 读取视图 ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewScope {
    /// 完整事实记录。
    FullFacts,
    /// 待处理输入。
    PendingInputs,
    /// 模型请求范围的历史投影。
    ModelRequest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKind {
    Input,
    RequestPrepared,
    RequestSent,
    PartialResponse,
    ToolResult,
    TaskCheckpoint,
    /// 历史记录中“投影已变化”的事实类别；与 `ProjectionChange` 指令不同（F03）。
    ProjectionChanged,
    ExternalCall,
    Response,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRecord {
    pub position: Position,
    pub kind: FactKind,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactsView {
    pub scope: ViewScope,
    pub facts: Vec<FactRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionItem {
    pub text: String,
}

impl ProjectionItem {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionRef {
    pub item_index: usize,
    pub fact_position: Position,
}

/// 投影与原始事实的对应关系。不可用是正常结果（F03-S9、S10）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    Mapped(Vec<ProjectionRef>),
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionView {
    pub items: Vec<ProjectionItem>,
    pub provenance: Provenance,
}

/// 运行组件读取的模型请求投影（F03-S6）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelProjection {
    pub scope: ViewScope,
    pub items: Vec<ProjectionItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingInput {
    pub write_id: WriteId,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingInputsView {
    pub scope: ViewScope,
    pub inputs: Vec<PendingInput>,
}

// ---------- 读取问题与修复 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactsRead {
    pub view: FactsView,
    pub issues: Vec<ReadIssue>,
    /// 可读取的有效连续前缀的结束位置（尾部部分写入时给出）。
    pub prefix_end: Option<Position>,
    /// 读取是否修改了原文件；读取恒为 `false`。
    pub modified_file: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadIssue {
    /// 尾部部分写入，可截断尾部（F04-S2）。
    PartialTail { prefix_end: Position },
    /// 可跳过的损坏记录（F04-S5）。
    SkippableCorruption { position: Position },
    /// 已确认缺失的记录（F04-S5）。
    MissingRecord { position: Position },
    /// 顺序位置缺口（F04-S9）。
    Gap { position: Position },
    /// 未知事件类型，前后事实仍可读取（F04-S3）。
    UnknownEvent { position: Position },
    /// 格式版本不兼容（F04-S4）。
    VersionIncompatible { supported: u32, found: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairMode {
    /// 原地修复，可能修改原文件。
    InPlace,
    /// 修复结果写入新文件，不修改原文件。
    WriteCopy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairResult {
    pub modified_file: bool,
    pub remaining: Vec<ReadIssue>,
}

// ---------- 分支、回退、恢复、续跑 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchSource {
    pub session: SessionId,
    pub cut: Position,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateCategory {
    Config,
    Projection,
    PendingInputs,
    Other(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InheritanceValue {
    Inherited,
    Reset,
    Undefined,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InheritanceEntry {
    pub category: StateCategory,
    pub value: InheritanceValue,
}

/// 继承范围报告。未列出的非消息状态按 `Undefined` 报告（F07-S5、S6）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InheritanceReport {
    entries: Vec<InheritanceEntry>,
    unlisted: InheritanceValue,
}

impl InheritanceReport {
    pub fn new(entries: Vec<InheritanceEntry>, unlisted: InheritanceValue) -> Self {
        Self { entries, unlisted }
    }

    pub fn get(&self, category: StateCategory) -> InheritanceValue {
        self.entries
            .iter()
            .find(|entry| entry.category == category)
            .map(|entry| entry.value)
            .unwrap_or(self.unlisted)
    }

    pub fn unlisted(&self) -> InheritanceValue {
        self.unlisted
    }
}

pub struct BranchResult {
    pub id: SessionId,
    pub handle: SessionHandle,
    pub source: BranchSource,
    pub inheritance: InheritanceReport,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevertResult {
    Reverted { pointer: Position },
    Conflict { current: Position },
}

/// 恢复范围，决定 `restore` 读取并报告哪些持久状态（F05）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreScope {
    /// 只恢复历史事实与当前指向，报告 `config: ScopeOutcome::NotRequested`。
    ///
    /// 恢复得到的句柄按默认内存配置（`SessionConfig::in_memory()`：不持久化、`AcceptanceRule::Accept`、
    /// `InterruptRule::RetainPending`）运行：读取到恢复出的历史事实与当前指向，后续写入与配置修改只在进程内生效，
    /// 不写入存储，也不恢复待处理输入。持久配置缺失、损坏或版本不兼容不导致恢复失败，也不被报告为已恢复。
    HistoryOnly,
    /// 恢复历史事实与持久配置，分别报告结果（F05-S9、F05-S13—S15）。
    ///
    /// 历史或配置任一失败时 `handle` 为 `None`；配置缺失、损坏或版本不兼容时 `config` 报告对应失败类别，
    /// 不给句柄（F05-S13—S15）。
    HistoryAndConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreRequest {
    pub scope: RestoreScope,
}

impl RestoreRequest {
    pub fn history_only() -> Self {
        Self {
            scope: RestoreScope::HistoryOnly,
        }
    }

    pub fn history_and_config() -> Self {
        Self {
            scope: RestoreScope::HistoryAndConfig,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreFailure {
    HistoryMissing,
    HistoryCorrupted,
    HistoryVersionIncompatible,
    ConfigMissing,
    ConfigCorrupted,
    ConfigVersionIncompatible,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeOutcome {
    Completed,
    NotRequested,
    Failed(RestoreFailure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideEffectNote {
    pub description: String,
    pub outcome: SideEffectOutcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideEffectOutcome {
    /// 结果未知，不被标为未发生（F05-S8）。
    Unknown,
}

#[derive(Clone)]
pub struct RestoreReport {
    pub session_id: SessionId,
    /// 恢复成功时给出新句柄；任何请求范围内的恢复失败时为 `None`。
    pub handle: Option<SessionHandle>,
    pub history: ScopeOutcome,
    pub config: ScopeOutcome,
    /// 上一次工作中已发出但结果未知的外部副作用（F05-S8）。
    pub unknown_side_effects: Vec<SideEffectNote>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    InputAccepted,
    RequestPrepared,
    RequestSent,
    PartialResponse,
    ToolResult,
    TaskCheckpoint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResumeReport {
    pub last_committed_stage: Stage,
    pub unknown_side_effects: Vec<SideEffectNote>,
}

// ---------- 分支位置、去重作用域 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DedupScope {
    pub session: SessionId,
    pub kind: RequestKind,
}

// ---------- 运行组件一侧 ----------

/// 运行组件写入的新事实。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFact {
    pub kind: FactKind,
    pub content: String,
}

impl NewFact {
    pub fn new(kind: FactKind, content: &str) -> Self {
        Self {
            kind,
            content: content.to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteReceipt {
    pub write_id: WriteId,
    pub position: Position,
}

/// 尚未完成的响应。完成前不出现在事实记录中，完成后作为事实出现（F03-S11）。
pub struct ResponseDraft {
    inner: Arc<dyn ResponseDraftOps>,
}

impl ResponseDraft {
    pub(crate) fn new(inner: Arc<dyn ResponseDraftOps>) -> Self {
        Self { inner }
    }

    pub fn complete(self, content: &str) -> Result<WriteReceipt, WriteError> {
        self.inner.complete(content)
    }

    pub fn abandon(self) {
        self.inner.abandon();
    }
}

pub(crate) trait ResponseDraftOps: Send + Sync {
    fn complete(&self, content: &str) -> Result<WriteReceipt, WriteError>;
    fn abandon(&self);
}

/// 一项在途工作。运行组件通过 `finish` 报告终态，关闭结果读取该终态（F09）。
pub struct WorkHandle {
    inner: Arc<dyn WorkOps>,
}

impl WorkHandle {
    pub(crate) fn new(inner: Arc<dyn WorkOps>) -> Self {
        Self { inner }
    }

    pub fn finish(self, terminal: WorkTerminal) -> Result<(), SessionError> {
        self.inner.finish(terminal)
    }
}

pub(crate) trait WorkOps: Send + Sync {
    fn finish(&self, terminal: WorkTerminal) -> Result<(), SessionError>;
}

/// 投影变化。投影内容与对应关系由边界外的 Context 能力给出，会话只负责保存并保证事实不被删除（F03）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectionChange {
    /// 压缩：给出压缩后的投影项与对应关系；`Mapped` 保留，`Unavailable` 标为不可用。
    Compress {
        items: Vec<ProjectionItem>,
        provenance: Provenance,
    },
    /// 替换：投影被整体替换，对应关系不可用。
    Replace(Vec<ProjectionItem>),
    /// 重置：投影为空，对应关系为空映射。
    Reset,
    /// 编辑：投影被逐项编辑，对应关系不可用。
    Edit(Vec<ProjectionItem>),
    /// 重建：给出重建后的投影项与对应关系。
    Rebuild {
        items: Vec<ProjectionItem>,
        provenance: Provenance,
    },
}

// ---------- 存储提供方端口 ----------

/// 持久化记录的类型标签；未知标签按未知事件报告（F04-S3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredRecord {
    pub position: Position,
    pub type_tag: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageAnomaly {
    PartialTail { prefix_end: Position },
    SkippableCorruption { position: Position },
    MissingRecord { position: Position },
    Gap { position: Position },
    VersionIncompatible { supported: u32, found: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurableRead {
    pub records: Vec<StoredRecord>,
    pub anomalies: Vec<StorageAnomaly>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionData {
    pub items: Vec<String>,
    /// `None` 表示对应关系不可用。
    pub mapping: Option<Vec<(usize, Position)>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionMeta {
    pub pointer: Position,
    pub branch_source: Option<BranchSource>,
    pub version: u64,
    pub owner: Option<WriterToken>,
    pub pending_inputs: Vec<PendingInput>,
    pub memory_facts: Vec<FactRecord>,
}

impl SessionMeta {
    pub fn new() -> Self {
        Self {
            pointer: 0,
            branch_source: None,
            version: 0,
            owner: None,
            pending_inputs: Vec::new(),
            memory_facts: Vec::new(),
        }
    }
}

impl Default for SessionMeta {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigRead {
    Present(SessionConfig),
    Missing,
    Corrupted,
    VersionIncompatible,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewRecord {
    pub write_id: WriteId,
    pub type_tag: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppendRequest {
    pub writer: WriterToken,
    pub expected_version: Option<u64>,
    pub records: Vec<NewRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppendReceipt {
    pub version: u64,
    pub positions: Vec<Position>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairOutcome {
    pub modified_file: bool,
    pub remaining: Vec<StorageAnomaly>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageError {
    /// 写入、创建或元数据写入失败。`flush` 失败也经本类别返回给会话，由会话转为完成点 `flushed: PointState::Failed`。
    WriteFailed(String),
    /// 读取元数据、配置、事实、投影或修复失败。
    ReadFailed(String),
    OwnershipConflict,
}

/// 会话元数据与配置能力：创建会话、读写元数据与配置。由生命周期操作使用。调用约定见 [`SessionStorage`]。
pub trait SessionLifecycleStorage: Send + Sync {
    fn create(
        &self,
        id: &SessionId,
        meta: &SessionMeta,
        config: &SessionConfig,
    ) -> Result<(), StorageError>;
    fn read_meta(&self, id: &SessionId) -> Result<Option<SessionMeta>, StorageError>;
    fn write_meta(&self, id: &SessionId, meta: &SessionMeta) -> Result<(), StorageError>;
    /// 配置的唯一读取路径；恢复时据此报告配置缺失、损坏或版本不兼容（F05-S13—S15）。
    fn read_config(&self, id: &SessionId) -> Result<ConfigRead, StorageError>;
    /// 配置的唯一写入路径（F05-S9）。
    fn write_config(&self, id: &SessionId, config: &SessionConfig) -> Result<(), StorageError>;
}

/// 事实记录能力：追加事实、推进已刷写完成点、读取持久事实。由提交、写入与观察路径使用。调用约定见 [`SessionStorage`]。
pub trait SessionRecordStorage: Send + Sync {
    fn append(
        &self,
        id: &SessionId,
        request: &AppendRequest,
    ) -> Result<AppendReceipt, StorageError>;
    fn flush(&self, id: &SessionId, receipt: &AppendReceipt) -> Result<(), StorageError>;
    fn read_durable(&self, id: &SessionId) -> Result<DurableRead, StorageError>;
}

/// 投影能力：读写模型请求投影。由运行组件与观察路径使用，与事实记录分开。调用约定见 [`SessionStorage`]。
pub trait SessionProjectionStorage: Send + Sync {
    fn read_projection(&self, id: &SessionId) -> Result<Option<ProjectionData>, StorageError>;
    fn write_projection(&self, id: &SessionId, data: &ProjectionData) -> Result<(), StorageError>;
}

/// 修复能力：按模式修复持久存储并报告剩余异常。由观察与记录方使用。调用约定见 [`SessionStorage`]。
pub trait SessionRepairStorage: Send + Sync {
    fn repair(&self, id: &SessionId, mode: RepairMode) -> Result<RepairOutcome, StorageError>;
}

/// 写者所有权能力：运行实例替换时转移写者所有权，关闭后释放。由生命周期与关闭路径使用。调用约定见 [`SessionStorage`]。
pub trait SessionOwnershipStorage: Send + Sync {
    /// 运行实例替换：把写者所有权转给新写者（F01-S2）。
    fn takeover(&self, id: &SessionId, new_writer: WriterToken) -> Result<(), StorageError>;
    /// 关闭后释放写者所有权（F06-S3 的所有权交接）。
    fn release_writer(&self, id: &SessionId, writer: WriterToken) -> Result<(), StorageError>;
}

/// 存储提供方端口：由五个原子能力 trait 经 supertrait 组合而成，不新增方法。组合根以 `Arc<dyn SessionStorage>` 注入一个存储实现；
/// 调用方按职责只依赖需要的原子能力 trait。任何同时实现五个原子能力 trait 的类型自动实现本 trait。
///
/// 共同调用约定：
/// - 全部方法在调用会话操作的线程上同步调用，可能从多个线程并发进入；实现须为 `Send + Sync` 并对同一会话的调用自行串行化。
/// - 实现不得回调会话对象（`SessionStore`、`SessionHandle`、`RuntimeInstance`、`SessionReader`），调用期间不允许重入会话接口。
/// - 方法可以阻塞；耗时由存储实现决定。会话侧同步等待存储返回。写路径失败经 `StorageError::WriteFailed` 或 `OwnershipConflict` 报告；读路径失败经 `StorageError::ReadFailed` 报告，由会话转为 `SessionError::Storage` 返回调用方，不伪装成空结果或读取异常。存储报告的数据异常（部分写入、损坏、缺失、缺口、未知事件、版本不兼容、配置缺失或损坏）仍按各读取类型的异常类别报告。
/// - 不提供异步边界；只有异步存储客户端的调用方在实现内部用自建桥接接入，不要求会话或调用方引入执行器。
pub trait SessionStorage:
    SessionLifecycleStorage
    + SessionRecordStorage
    + SessionProjectionStorage
    + SessionRepairStorage
    + SessionOwnershipStorage
{
}

impl<T> SessionStorage for T where
    T: SessionLifecycleStorage
        + SessionRecordStorage
        + SessionProjectionStorage
        + SessionRepairStorage
        + SessionOwnershipStorage
        + ?Sized
{
}

// ---------- 对外对象 ----------

/// 应用调用方的会话句柄。可克隆、可共享；操作不消费句柄（F09-S2）。
///
/// 使用约定：可在多个线程间克隆并并发调用同一句柄的方法；同一会话上的调用按到达顺序串行处理，并发提交的先后不确定；方法可能阻塞等待存储返回；不提供回调，调用方不得在 `SessionStorage` 实现内部调用本类型（见端口约定）。
#[derive(Clone)]
pub struct SessionHandle {
    inner: Arc<dyn HandleOps>,
}

impl SessionHandle {
    pub(crate) fn new(inner: Arc<dyn HandleOps>) -> Self {
        Self { inner }
    }

    pub fn id(&self) -> SessionId {
        self.inner.id()
    }

    pub fn status(&self) -> HandleStatus {
        self.inner.status()
    }

    pub fn submit(&self, input: Input, options: SubmitOptions) -> SubmitResult {
        self.inner.submit(input, options)
    }

    /// 处理待处理输入：按 `InterruptRule` 报告每项待处理输入的处置并据此更新待处理视图。
    /// 不取消在途工作；在途工作继续运行，其终态只由 `WorkHandle::finish` 报告，并经 `close().wait` 的在途终态列表观察（F02-S8—S10）。
    pub fn interrupt(&self) -> Result<InterruptOutcome, HandleError> {
        self.inner.interrupt()
    }

    /// 推进指定写入的已刷写完成点。同步阻塞到存储 `flush` 返回，不设期限；句柄可用时返回 `Ok`，
    /// 存储刷写失败报告为 `flushed: PointState::Failed`（F02-S3、F09-S5），不返回 `HandleError::Storage`。
    /// 句柄已关闭或失效时返回 `HandleError`。
    pub fn flush(&self, write_id: WriteId) -> Result<WriteCompletion, HandleError> {
        self.inner.flush(write_id)
    }

    pub fn completion(&self, write_id: WriteId) -> Result<WriteCompletion, SessionError> {
        self.inner.completion(write_id)
    }

    pub fn visible_position(&self, write_id: WriteId) -> Result<Option<Position>, SessionError> {
        self.inner.visible_position(write_id)
    }

    pub fn facts(&self) -> Result<FactsView, SessionError> {
        self.inner.facts()
    }

    pub fn projection(&self) -> Result<ProjectionView, SessionError> {
        self.inner.projection()
    }

    pub fn pending_inputs(&self) -> Result<PendingInputsView, SessionError> {
        self.inner.pending_inputs()
    }

    pub fn current_pointer(&self) -> Result<Position, SessionError> {
        self.inner.current_pointer()
    }

    pub fn revert(&self, target: Position) -> Result<RevertResult, HandleError> {
        self.inner.revert(target)
    }

    pub fn branch(&self, at: Position) -> Result<BranchResult, SessionError> {
        self.inner.branch(at)
    }

    pub fn resume_work(&self) -> Result<ResumeReport, SessionError> {
        self.inner.resume_work()
    }

    pub fn update_config(&self, update: ConfigUpdate) -> Result<(), HandleError> {
        self.inner.update_config(update)
    }

    pub fn dedup_scope(&self, request: &RequestId) -> Option<DedupScope> {
        self.inner.dedup_scope(request)
    }

    pub fn close(&self) -> CloseHandle {
        self.inner.close()
    }
}

pub(crate) trait HandleOps: Send + Sync {
    fn id(&self) -> SessionId;
    fn status(&self) -> HandleStatus;
    fn submit(&self, input: Input, options: SubmitOptions) -> SubmitResult;
    fn interrupt(&self) -> Result<InterruptOutcome, HandleError>;
    fn flush(&self, write_id: WriteId) -> Result<WriteCompletion, HandleError>;
    fn completion(&self, write_id: WriteId) -> Result<WriteCompletion, SessionError>;
    fn visible_position(&self, write_id: WriteId) -> Result<Option<Position>, SessionError>;
    fn facts(&self) -> Result<FactsView, SessionError>;
    fn projection(&self) -> Result<ProjectionView, SessionError>;
    fn pending_inputs(&self) -> Result<PendingInputsView, SessionError>;
    fn current_pointer(&self) -> Result<Position, SessionError>;
    fn revert(&self, target: Position) -> Result<RevertResult, HandleError>;
    fn branch(&self, at: Position) -> Result<BranchResult, SessionError>;
    fn resume_work(&self) -> Result<ResumeReport, SessionError>;
    fn update_config(&self, update: ConfigUpdate) -> Result<(), HandleError>;
    fn dedup_scope(&self, request: &RequestId) -> Option<DedupScope>;
    fn close(&self) -> CloseHandle;
}

/// 运行组件持有的运行实例。绑定会话标识，可读取模型请求投影、写入事实与瞬态、报告工作终态。
///
/// 使用约定：可克隆并跨线程共享；方法可能阻塞等待存储返回；不提供回调；同一会话的写入按到达顺序串行处理。
#[derive(Clone)]
pub struct RuntimeInstance {
    inner: Arc<dyn RuntimeOps>,
}

impl RuntimeInstance {
    pub(crate) fn new(inner: Arc<dyn RuntimeOps>) -> Self {
        Self { inner }
    }

    pub fn session_id(&self) -> SessionId {
        self.inner.session_id()
    }

    pub fn projection(&self) -> Result<ModelProjection, SessionError> {
        self.inner.projection()
    }

    pub fn append_fact(&self, fact: NewFact) -> Result<WriteReceipt, WriteError> {
        self.inner.append_fact(fact)
    }

    pub fn begin_response(&self) -> ResponseDraft {
        self.inner.begin_response()
    }

    pub fn begin_work(&self) -> WorkHandle {
        self.inner.begin_work()
    }

    pub fn release(&self) -> Result<(), SessionError> {
        self.inner.release()
    }
}

pub(crate) trait RuntimeOps: Send + Sync {
    fn session_id(&self) -> SessionId;
    fn projection(&self) -> Result<ModelProjection, SessionError>;
    fn append_fact(&self, fact: NewFact) -> Result<WriteReceipt, WriteError>;
    fn begin_response(&self) -> ResponseDraft;
    fn begin_work(&self) -> WorkHandle;
    fn release(&self) -> Result<(), SessionError>;
}

/// 观察与记录方的只读入口。读取持久存储、报告问题、执行修复（F04）。
///
/// 使用约定：可跨线程共享引用并发调用；方法同步阻塞到存储返回；不提供回调。
/// 所有读取与修复方法都返回 `Result`：存储读失败报告为 `Err(SessionError::Storage(_))`，不伪装成空结果；
/// 存储返回的数据异常仍在 `Ok` 的结果类型内按 `ReadIssue` 报告。
pub struct SessionReader {
    inner: Arc<dyn ReaderOps>,
}

impl SessionReader {
    pub(crate) fn new(inner: Arc<dyn ReaderOps>) -> Self {
        Self { inner }
    }

    pub fn read_facts(&self) -> Result<FactsRead, SessionError> {
        self.inner.read_facts()
    }

    pub fn read_projection(&self) -> Result<ProjectionView, SessionError> {
        self.inner.read_projection()
    }

    pub fn read_pending_inputs(&self) -> Result<PendingInputsView, SessionError> {
        self.inner.read_pending_inputs()
    }

    pub fn current_pointer(&self) -> Result<Position, SessionError> {
        self.inner.current_pointer()
    }

    pub fn branch_source(&self) -> Result<Option<BranchSource>, SessionError> {
        self.inner.branch_source()
    }

    pub fn repair(&self, mode: RepairMode) -> Result<RepairResult, SessionError> {
        self.inner.repair(mode)
    }
}

pub(crate) trait ReaderOps: Send + Sync {
    fn read_facts(&self) -> Result<FactsRead, SessionError>;
    fn read_projection(&self) -> Result<ProjectionView, SessionError>;
    fn read_pending_inputs(&self) -> Result<PendingInputsView, SessionError>;
    fn current_pointer(&self) -> Result<Position, SessionError>;
    fn branch_source(&self) -> Result<Option<BranchSource>, SessionError>;
    fn repair(&self, mode: RepairMode) -> Result<RepairResult, SessionError>;
}

/// 应用调用方与运行组件共用的入口。
///
/// 使用约定：可克隆并跨线程共享；方法同步阻塞到存储返回；不提供回调；同一会话上的操作按到达顺序串行处理。
#[derive(Clone)]
pub struct SessionStore {
    inner: Arc<dyn StoreOps>,
}

impl SessionStore {
    pub(crate) fn new(inner: Arc<dyn StoreOps>) -> Self {
        Self { inner }
    }

    /// 由存储提供方创建入口。组合根选择具体存储实现。
    pub fn new_with_storage(storage: Arc<dyn SessionStorage>) -> Self {
        crate::minimal::MinimalStore::new(storage)
    }

    pub fn create(&self, config: SessionConfig) -> Result<CreatedSession, SessionError> {
        self.inner.create(config)
    }

    pub fn select(&self, id: &SessionId) -> Result<SessionHandle, SessionError> {
        self.inner.select(id)
    }

    /// 按范围恢复会话（F05）。
    ///
    /// 期限与取消：本调用同步阻塞到存储返回，不设期限，也不提供取消途径；存储长期不返回时调用方只能在其
    /// 调用线程之外自行处置（例如放弃该线程），会话不承诺在调用返回前恢复任何部分状态，也不承诺中止在途的
    /// 存储调用。调用返回后，失败按 `RestoreReport` 或 `SessionError` 报告，不产生半恢复的会话。
    pub fn restore(
        &self,
        id: &SessionId,
        request: RestoreRequest,
    ) -> Result<RestoreReport, SessionError> {
        self.inner.restore(id, request)
    }

    pub fn load_runtime(&self, id: &SessionId) -> Result<RuntimeInstance, SessionError> {
        self.inner.load_runtime(id)
    }

    /// 边界外的 Context 能力应用投影变化；原始事实不受影响（F03）。
    pub fn apply_projection_change(
        &self,
        id: &SessionId,
        change: ProjectionChange,
    ) -> Result<(), SessionError> {
        self.inner.apply_projection_change(id, change)
    }

    pub fn reader(&self, id: &SessionId) -> SessionReader {
        self.inner.reader(id)
    }
}

pub(crate) trait StoreOps: Send + Sync {
    fn create(&self, config: SessionConfig) -> Result<CreatedSession, SessionError>;
    fn select(&self, id: &SessionId) -> Result<SessionHandle, SessionError>;
    fn restore(
        &self,
        id: &SessionId,
        request: RestoreRequest,
    ) -> Result<RestoreReport, SessionError>;
    fn load_runtime(&self, id: &SessionId) -> Result<RuntimeInstance, SessionError>;
    fn apply_projection_change(
        &self,
        id: &SessionId,
        change: ProjectionChange,
    ) -> Result<(), SessionError>;
    fn reader(&self, id: &SessionId) -> SessionReader;
}

pub struct CreatedSession {
    pub id: SessionId,
    pub handle: SessionHandle,
}
