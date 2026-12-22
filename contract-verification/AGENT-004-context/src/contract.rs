//! AGENT-004 Context 方案设计的公开契约骨架。
//!
//! 只定义对外类型、角色操作与提供方端口，不规定目标 Crate 的内部结构。
//! 全部操作同步返回；不引入运行时，不包含 Provider 协议转换。
//!
//! 端口调用约定（R20）：
//! - 提供方端口方法在调用方线程上同步调用，可能在上下文内部锁被持有时调用，因此同一实例上的端口调用按到达顺序串行发生。
//! - 端口实现不得回调 `ContextCaller`、`ContextObserver`、`ProviderView` 或再次进入同一上下文实例，否则死锁。
//! - 端口方法允许阻塞（网络、磁盘）；需要异步 I/O 的实现在同步方法内自行等待，或在调用上下文之前准备好数据。契约不提供异步边界。
//! - 指令、资料、历史与工具提供方没有失败返回：返回空集合表示该来源当前没有内容，失败与空来源不可区分。
//! - 外部内容存储的失败经 `SaveResult`、`ReadResult`、`ReferenceState` 报告。
//! - 契约不提供期限、超时或中断在途调用；端口阻塞时调用方同步等待，`cancel` 只改尝试终态。

use std::sync::Arc;

// ---------- 标识与边界 ----------

/// 一次步骤的编号。一个步骤可包含多个尝试（重试、溢出恢复、模型切换）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StepId(pub u64);

/// 上下文材料、指令或工具结果的标识，由提供方给出并在边界内保持稳定。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MaterialId(pub u64);

/// 外部化引用的标识。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReferenceId(pub u64);

/// 修订记录的编号。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RevisionId(pub u64);

/// 修订或运行中变化生效的边界：从该步骤的该次尝试起生效。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Boundary {
    pub step: StepId,
    pub attempt: u32,
}

/// 材料来源名称，由来源提供，原样显示。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SourceName(pub String);

/// 材料作用域。指令与资料的作用域由来源提供；历史、运行中输入与工具结果的作用域由上下文赋予。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    System,
    Developer,
    Workspace,
    DirectUser,
    CrossSessionReference,
    ToolOutput,
    Environment,
    History,
    RuntimeInput,
}

/// 来源提供的优先级标注，原样显示，不解释为数值。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PriorityLabel(pub String);

/// 来源提供的信任标注。未提供时为 `None`；没有“已隔离”或“已认证”变体（F07）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrustLabel {
    LowTrustReadOnlyBackground,
}

// ---------- 材料与修订输入 ----------

/// 修订种类，由提供方在提供修订时给出（F02）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevisionKind {
    Added,
    Updated,
    Replaced,
    Retired,
}

/// 指令提供方提供的一项指令修订（F01、F02、F07）。
#[derive(Clone, Debug)]
pub struct InstructionInput {
    pub id: MaterialId,
    pub source: SourceName,
    pub scope: Scope,
    pub content: String,
    pub order: u32,
    pub revision: RevisionKind,
    pub priority: Option<PriorityLabel>,
    pub trust: Option<TrustLabel>,
}

/// 非指令材料的类型。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Audio,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaterialKind {
    Text,
    Media(MediaKind),
}

/// 指令与资料提供方提供的材料（F01、F03、F07）。
#[derive(Clone, Debug)]
pub struct MaterialInput {
    pub id: MaterialId,
    pub source: SourceName,
    pub scope: Scope,
    pub content: String,
    pub order: u32,
    pub kind: MaterialKind,
    /// 为 `false` 时本次组装不进入模型可见上下文，但仍报告未进入（F01-S3）。
    pub include: bool,
    pub priority: Option<PriorityLabel>,
    pub trust: Option<TrustLabel>,
}

/// 两条材料之间的冲突声明；只声明存在冲突，不给出裁决（F07-S6）。
#[derive(Clone, Debug)]
pub struct ConflictDeclaration {
    pub parties: Vec<MaterialId>,
}

/// 工具提供方提供的一项工具声明（F02）。
#[derive(Clone, Debug)]
pub struct ToolDeclarationInput {
    pub name: String,
    pub order: u32,
    pub revision: RevisionKind,
    pub source: SourceName,
    pub scope: Scope,
}

/// 可执行集合中的一项工具：名称与实现标识。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutableTool {
    pub name: String,
    pub implementation: String,
}

/// 工具提供方提供的一条工具结果（F03、F04）。
#[derive(Clone, Debug)]
pub struct ToolResultInput {
    pub id: MaterialId,
    pub tool: String,
    pub content: Option<String>,
    pub media: Option<MediaKind>,
    pub source: SourceName,
    pub order: u32,
}

/// 工具提供方报告的一次工具调用及其实际执行的实现（F02-S13）。
#[derive(Clone, Debug)]
pub struct ToolCallReport {
    pub call_id: u64,
    pub step: StepId,
    pub tool: String,
    pub implementation: Option<String>,
}

// ---------- 历史与模型输入 ----------

/// 历史提供方提供的原始事实。
#[derive(Clone, Debug)]
pub struct RawFact {
    pub id: String,
    pub content: String,
}

/// 历史提供方提供的活动历史条目。
#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub id: MaterialId,
    pub content: String,
    pub order: u32,
}

/// 模型与 Provider 提供的模型能力、窗口与模态（F01、F05、F06）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelCapability {
    pub model: String,
    pub modalities: Vec<String>,
    pub context_window: u64,
    pub output_reserve: u64,
    pub auto_compact_threshold: u64,
}

/// 模型与 Provider 提供的路由条件。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteConditions {
    pub provider: String,
    pub route: String,
}

/// 模型与 Provider 报告的用量（F06）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderUsage {
    pub tokens: u64,
}

/// 请求条件：模型能力与路由条件（F05）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestConditions {
    pub capability: ModelCapability,
    pub route: RouteConditions,
}

// ---------- 外部内容存储 ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidationCause {
    RetentionExpired,
    StoreUnavailable,
}

/// 引用状态：可回读或因何种原因失效（F04）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceState {
    Readable,
    Invalidated(InvalidationCause),
}

/// 外部内容存储方保存内容的结果。
#[derive(Clone, Debug)]
pub enum SaveResult {
    Saved {
        locator: String,
        preview: String,
        retention: String,
    },
    Failed,
}

/// 外部内容存储方读取内容的结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadResult {
    Complete(String),
    Invalidated(InvalidationCause),
    ReadFailed,
}

// ---------- 提供方端口 ----------

/// 指令提供方一次返回的只读事实。
#[derive(Clone, Debug, Default)]
pub struct InstructionFacts {
    pub instructions: Vec<InstructionInput>,
    pub conflicts: Vec<ConflictDeclaration>,
}

/// 指令提供方端口（指令与资料提供方实现）。
pub trait InstructionSource: Send + Sync {
    fn facts(&self) -> InstructionFacts;
}

/// 资料提供方端口（指令与资料提供方实现）。
pub trait MaterialSource: Send + Sync {
    fn materials(&self) -> Vec<MaterialInput>;
}

/// 历史提供方一次返回的只读事实。
#[derive(Clone, Debug, Default)]
pub struct HistoryFacts {
    pub raw_facts: Vec<RawFact>,
    pub activity_history: Vec<HistoryEntry>,
}

/// 历史提供方端口。
pub trait HistorySource: Send + Sync {
    fn facts(&self) -> HistoryFacts;
}

/// 工具提供方一次返回的只读事实。
#[derive(Clone, Debug, Default)]
pub struct ToolFacts {
    pub declarations: Vec<ToolDeclarationInput>,
    pub executable: Vec<ExecutableTool>,
    pub results: Vec<ToolResultInput>,
    pub calls: Vec<ToolCallReport>,
}

/// 工具提供方端口。
pub trait ToolSource: Send + Sync {
    fn facts(&self) -> ToolFacts;
}

/// 模型与 Provider 对一个模型名返回的能力与路由条件；未知模型时 `capability` 为 `None`。
#[derive(Clone, Debug)]
pub struct ModelInfo {
    pub capability: Option<ModelCapability>,
    pub route: RouteConditions,
}

/// 模型与 Provider 端口。
pub trait ModelSource: Send + Sync {
    fn info(&self, model: &str) -> ModelInfo;
    /// 未报告用量时返回 `None`，不返回 0（F06-S6）。
    fn usage(&self, step: StepId) -> Option<ProviderUsage>;
    /// 切换模型前旧模型（`old_model`）的压缩是否成功；默认成功（F05-S7 的失败分支）。
    fn compression_before_switch_succeeds(&self, _old_model: &str) -> bool {
        true
    }
}

/// 外部内容存储方的写入能力（工具提供方侧与调用方侧经上下文使用）。
pub trait ExternalContentWriter: Send + Sync {
    fn save(&self, content: &str) -> SaveResult;
}

/// 外部内容存储方的读取与状态能力。
pub trait ExternalContentReader: Send + Sync {
    fn read(&self, locator: &str) -> ReadResult;
    fn state(&self, locator: &str) -> ReferenceState;
}

/// 外部内容存储方端口的组合 trait，只经 supertrait 汇总，不新增方法。
pub trait ExternalStore: ExternalContentWriter + ExternalContentReader {}

impl<T: ExternalContentWriter + ExternalContentReader> ExternalStore for T {}

/// 组合根注入的全部提供方端口。
pub struct ContextPorts {
    pub instructions: Arc<dyn InstructionSource>,
    pub materials: Arc<dyn MaterialSource>,
    pub history: Arc<dyn HistorySource>,
    pub tools: Arc<dyn ToolSource>,
    pub models: Arc<dyn ModelSource>,
    pub external: Arc<dyn ExternalStore>,
}

// ---------- 模型可见上下文 ----------

/// 模型能力差异或媒体转换产生的生成标注原因（F01-S4、F03-S5、F05-S6）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneratedReason {
    /// 当前模型不支持该媒体模态时的占位（F01-S4、F03-S5）。
    MediaPlaceholder,
    /// 模型切换后按目标模型能力转换的内容（F05-S6）。
    CapabilityConversion,
}

/// 可见条目上的标注。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Annotation {
    /// 模型能力差异产生的内容，不显示为原始事实（F01-S4）。
    Generated(GeneratedReason),
    /// 摘要或替换的派生内容（F03-S3、F03-S6）。
    Derived,
    /// 缺失结果合成（F03-S4）。
    Synthesized,
    /// 合成结果上的错误标记（F03-S4）。
    ErrorMarker,
    /// 截断说明（F03-S2）。
    Truncated(String),
}

/// 模型可见条目的内容形态。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VisibleContent {
    Text(String),
    /// 外部化后的引用：预览、定位符与回读说明，不含完整内容（F04-S1）。
    Reference {
        reference: ReferenceId,
        preview: String,
        locator: String,
        read_back_instructions: String,
    },
    /// 外部化失败且不能内联保留时的不可用报告（F04-S3）。
    Unavailable(String),
}

/// 模型可见上下文中的一项条目。
#[derive(Clone, Debug)]
pub struct VisibleEntry {
    pub material: MaterialId,
    pub source: SourceName,
    pub scope: Scope,
    pub order: u32,
    pub effective: Boundary,
    pub content: VisibleContent,
    pub annotations: Vec<Annotation>,
    pub priority: Option<PriorityLabel>,
    pub trust: Option<TrustLabel>,
}

/// 冲突的参与方：各自来源、作用域与来源提供的优先级标注；没有“已裁决”字段（F07-S6）。
#[derive(Clone, Debug)]
pub struct ConflictParty {
    pub material: MaterialId,
    pub source: SourceName,
    pub scope: Scope,
    pub priority: Option<PriorityLabel>,
}

#[derive(Clone, Debug)]
pub struct ConflictView {
    pub parties: Vec<ConflictParty>,
}

/// 一个步骤中模型可见的工具声明。
#[derive(Clone, Debug)]
pub struct VisibleToolDeclaration {
    pub name: String,
    pub order: u32,
    pub effective: Boundary,
    pub revision: RevisionKind,
}

/// 模型可见的工具声明集合与可执行集合的一致情况（F02-S11、S12）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationConsistency {
    Consistent,
    Different {
        visible_only: Vec<String>,
        executable_only: Vec<String>,
    },
}

/// 步骤工具快照：模型可见声明与可执行集合分别可见（F02）。取自该步骤最近一次尝试。
#[derive(Clone, Debug)]
pub struct ToolSnapshot {
    pub step: StepId,
    pub attempt: u32,
    pub visible_declarations: Vec<VisibleToolDeclaration>,
    pub executable: Vec<ExecutableTool>,
    pub consistency: DeclarationConsistency,
}

/// 模型可见上下文：一次尝试交给模型与 Provider 的 Provider 中立内容（F01）。
#[derive(Clone, Debug)]
pub struct ModelVisibleContext {
    pub step: StepId,
    pub attempt: u32,
    pub entries: Vec<VisibleEntry>,
    pub tool_declarations: Vec<VisibleToolDeclaration>,
    pub conflicts: Vec<ConflictView>,
}

/// 一项材料是否进入本次模型可见上下文（F01-S2、S3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InclusionOutcome {
    Included,
    Excluded(ExclusionReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExclusionReason {
    Filtered,
    Retired,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialInclusion {
    pub material: MaterialId,
    pub outcome: InclusionOutcome,
}

// ---------- 投影损失 ----------

/// 损失类别（F03）。外化不计入损失分类（F03 边界）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossCategory {
    FilteredOrOmitted,
    Replaced,
    Truncated,
    Summarized,
    SynthesizedMissingResult,
    MediaPlaceholder,
}

/// 损失记录到原始内容的关联；无法关联时显式报告（F03-S7）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provenance {
    Linked(MaterialId),
    Unavailable,
}

#[derive(Clone, Debug)]
pub struct LossRecord {
    pub step: StepId,
    pub attempt: u32,
    pub category: LossCategory,
    pub provenance: Provenance,
}

// ---------- 修订记录 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevisionTarget {
    Instruction(MaterialId),
    ToolDeclaration(String),
}

#[derive(Clone, Debug)]
pub struct RevisionRecord {
    pub revision: RevisionId,
    pub kind: RevisionKind,
    pub target: RevisionTarget,
    pub source: SourceName,
    pub scope: Scope,
    pub order: u32,
    pub effective: Boundary,
}

// ---------- 请求快照与尝试记录 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetConfig {
    pub max_estimated_tokens: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryBoundary {
    pub included: Vec<MaterialId>,
}

/// 估算 token 的锚点：该估算依据的材料集合（F06-S3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EstimateAnchor {
    pub materials: Vec<MaterialId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimateState {
    Valid,
    Stale,
    Recomputed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub tokens: u64,
    pub anchor: EstimateAnchor,
    pub state: EstimateState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderTokenState {
    Reported(u64),
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetMeasureSummary {
    pub config: BudgetConfig,
    pub estimated_tokens: Option<Estimate>,
}

/// 一次尝试的请求快照：模型能力与路由条件、工具快照、历史边界与预算口径（F05-S1）。
#[derive(Clone, Debug)]
pub struct RequestSnapshot {
    pub step: StepId,
    pub attempt: u32,
    pub conditions: RequestConditions,
    pub tool_snapshot: ToolSnapshot,
    pub history_boundary: HistoryBoundary,
    pub budget_measure: BudgetMeasureSummary,
}

/// 尝试记录里“保持”与“重新获取”的条件类别（F05-S3）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionKind {
    ModelCapability,
    RouteConditions,
    ToolSnapshot,
    Instructions,
    HistoryBoundary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionsRecord {
    pub retained: Vec<ConditionKind>,
    pub refetched: Vec<ConditionKind>,
}

/// 模型与 Provider 报告的错误类别（F05-S4、S5）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorClass {
    Overflow,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttemptOutcome {
    Prepared,
    Failed(ErrorClass),
    Cancelled,
}

/// 一次尝试的完整记录。已发出的尝试（此前的尝试）的快照与上下文不被后续修订、重试、取消或投影改写；
/// 当前（最近一次）尝试在发出前可被投影与外部化操作修改其上下文，`outcome` 随错误报告或取消更新。
#[derive(Clone, Debug)]
pub struct AttemptRecord {
    pub step: StepId,
    pub attempt: u32,
    pub snapshot: RequestSnapshot,
    pub context: ModelVisibleContext,
    pub conditions: ConditionsRecord,
    pub outcome: AttemptOutcome,
}

// ---------- 调用结果 ----------

#[derive(Clone, Debug)]
pub struct AssembleRequest {
    pub model: String,
    pub current_input: String,
    pub budget: BudgetConfig,
}

#[derive(Clone, Debug)]
pub struct AssemblyResult {
    pub step: StepId,
    pub attempt: u32,
    pub context: ModelVisibleContext,
    pub snapshot: RequestSnapshot,
    pub inclusions: Vec<MaterialInclusion>,
}

/// 一次新尝试（重试或溢出恢复）的结果。
#[derive(Clone, Debug)]
pub struct AttemptResult {
    pub step: StepId,
    pub attempt: u32,
    pub context: ModelVisibleContext,
    pub snapshot: RequestSnapshot,
    pub conditions: ConditionsRecord,
}

/// 记录模型错误后的处置（F05-S4、S5）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorOutcome {
    OrdinaryFailure,
    Recovered { step: StepId, attempt: u32 },
}

/// 模型切换时按目标模型能力转换的条目说明（F05-S6）。
#[derive(Clone, Debug)]
pub struct ConversionNote {
    pub material: MaterialId,
    pub annotation: Annotation,
}

#[derive(Clone, Debug)]
pub struct SwitchRecord {
    pub from: ModelCapability,
    pub to: Option<ModelCapability>,
    /// 切换前旧模型产生的压缩所在的独立步骤与尝试（F05-S6）。
    pub old_model_compression: Option<Boundary>,
    pub converted: Vec<ConversionNote>,
    /// 切换失败时保留的旧请求条件（F05-S7）。
    pub retained_conditions: Option<RequestConditions>,
    /// 切换失败时先前提交的输入仍可使用且未被当作已发送（F05-S7）。
    pub pending_input_retained: bool,
}

#[derive(Clone, Debug)]
pub enum SwitchOutcome {
    Switched {
        step: StepId,
        attempt: u32,
        record: SwitchRecord,
    },
    Failed {
        record: SwitchRecord,
    },
}

/// 运行中输入或模型选择变化的接受结果：从该边界生效（F05-S9、S11）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputAcceptance {
    pub effective_at: Boundary,
}

/// 应用调用方请求的投影操作（F03）。作用于该步骤当前（最近一次）尝试的可见条目。
/// `provenance` 为 `Some(id)` 时损失关联到该原始材料，为 `None` 时记录为 `Provenance::Unavailable`。
/// 目标条目不存在时返回 `ContextError::UnknownMaterial`。
#[derive(Clone, Debug)]
pub enum ProjectionOperation {
    /// 从模型可见上下文移除目标条目；产生一条 `FilteredOrOmitted` 损失记录。
    Omit {
        target: MaterialId,
        provenance: Option<MaterialId>,
    },
    /// 以新文本替换目标条目内容并加 `Derived` 标注；产生一条 `Replaced` 损失记录。
    Replace {
        target: MaterialId,
        content: String,
        provenance: Option<MaterialId>,
    },
    /// 以截断后的文本替换目标条目内容并加 `Truncated(note)` 标注；产生一条 `Truncated` 损失记录。
    Truncate {
        target: MaterialId,
        content: String,
        note: String,
        provenance: Option<MaterialId>,
    },
    /// 以摘要替换目标条目内容并加 `Derived` 标注；产生一条 `Summarized` 损失记录。
    Summarize {
        target: MaterialId,
        summary: String,
        provenance: Option<MaterialId>,
    },
    /// 以占位文本替换目标条目内容并加 `Generated(MediaPlaceholder)` 标注；产生一条 `MediaPlaceholder` 损失记录。
    ConvertMedia {
        target: MaterialId,
        placeholder: String,
        provenance: Option<MaterialId>,
    },
    /// 以合成内容替换目标条目内容并加 `Synthesized` 与 `ErrorMarker` 标注；产生一条 `SynthesizedMissingResult` 损失记录。
    SynthesizeMissingResult {
        target: MaterialId,
        content: String,
        provenance: Option<MaterialId>,
    },
}

/// 外部化失败时原结果的处置（F04-S2、S3）。
#[derive(Clone, Debug)]
pub enum InlineFallback {
    RetainInline,
    Unavailable,
}

#[derive(Clone, Debug)]
pub enum ExternalizeOutcome {
    Stored { reference: ReferenceId },
    Failed { fallback: ExternalizeFallback },
}

#[derive(Clone, Debug)]
pub enum ExternalizeFallback {
    InlineRetained(String),
    Unavailable,
}

/// 外部化引用的完整观察面（F04）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalizedReference {
    pub id: ReferenceId,
    pub store: SourceName,
    pub locator: String,
    pub preview: String,
    pub retention: String,
    pub read_back_instructions: String,
    pub state: ReferenceState,
}

/// 工具调用与步骤快照执行集合的对应（F02-S13）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallBinding {
    Corresponds,
    Inconsistent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallRecord {
    pub call_id: u64,
    pub step: StepId,
    pub tool: String,
    pub snapshot_step: Option<StepId>,
    pub executed_implementation: Option<String>,
    pub binding: CallBinding,
}

// ---------- 预算与用量 ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    ContextWindow,
    OutputReserve,
    AutoCompactThreshold,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitEntry {
    pub kind: LimitKind,
    pub value: u64,
}

/// 预算与用量报告：各计量口径分别列出（F06）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetUsageReport {
    pub utf8_bytes: u64,
    pub code_points: u64,
    pub messages: u64,
    pub images: u64,
    pub estimated_tokens: Option<Estimate>,
    pub provider_tokens: ProviderTokenState,
    pub limits: Vec<LimitEntry>,
    pub configured_limit: Option<u64>,
}

// ---------- 错误 ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextError {
    UnknownStep(StepId),
    UnknownAttempt {
        step: StepId,
        attempt: u32,
    },
    UnknownMaterial(MaterialId),
    /// 目标条目存在但不是可外部化的文本（例如已是外部化引用）。
    NotExternalizable(MaterialId),
    ModelUnavailable(String),
}

// ---------- 角色对象 ----------

/// 应用调用方持有的上下文入口。
#[derive(Clone)]
pub struct ContextCaller {
    engine: Arc<crate::minimal::Engine>,
}

impl ContextCaller {
    pub(crate) fn new(engine: Arc<crate::minimal::Engine>) -> Self {
        Self { engine }
    }

    pub fn assemble(&self, request: AssembleRequest) -> Result<AssemblyResult, ContextError> {
        self.engine.assemble(request)
    }

    pub fn retry(&self, step: StepId) -> Result<AttemptResult, ContextError> {
        self.engine.retry(step)
    }

    /// 记录该步骤当前（最近一次）尝试的模型错误：`Prepared` 置为 `Failed(class)`，
    /// 其中 `Overflow` 追加一次恢复尝试；当前尝试已为 `Failed` 或 `Cancelled` 时保持不变并返回 `OrdinaryFailure`。
    pub fn record_model_error(
        &self,
        step: StepId,
        class: ErrorClass,
    ) -> Result<ErrorOutcome, ContextError> {
        self.engine.record_model_error(step, class)
    }

    pub fn switch_model(&self, step: StepId, model: &str) -> Result<SwitchOutcome, ContextError> {
        self.engine.switch_model(step, model)
    }

    /// 取消该步骤当前（最近一次）尝试：返回即完成，终态从 `AttemptRecord.outcome` 观察。
    /// 当前尝试为 `Prepared` 时置为 `Cancelled`；已为 `Failed` 或 `Cancelled` 时保持不变。不承诺取消的响应时限。
    pub fn cancel(&self, step: StepId) -> Result<(), ContextError> {
        self.engine.cancel(step)
    }

    pub fn submit_runtime_input(&self, content: &str) -> InputAcceptance {
        self.engine.submit_runtime_input(content)
    }

    /// 挂起的模型选择在下一次 `assemble` 或 `retry` 时优先于请求中的模型名，使用后清除。
    pub fn change_model_selection(&self, model: &str) -> InputAcceptance {
        self.engine.change_model_selection(model)
    }

    pub fn report_late_result(
        &self,
        step: StepId,
        content: &str,
    ) -> Result<InputAcceptance, ContextError> {
        self.engine.report_late_result(step, content)
    }

    /// 对当前（最近一次）尝试应用投影；此前尝试不受影响。
    pub fn apply_projection(
        &self,
        step: StepId,
        operation: ProjectionOperation,
    ) -> Result<(), ContextError> {
        self.engine.apply_projection(step, operation)
    }

    /// 外部化当前（最近一次）尝试中的一个文本条目；非文本或已是引用的条目返回 `NotExternalizable`。
    pub fn externalize(
        &self,
        step: StepId,
        target: MaterialId,
        fallback: InlineFallback,
    ) -> Result<ExternalizeOutcome, ContextError> {
        self.engine.externalize(step, target, fallback)
    }

    /// 回读引用：未知引用、存储读取失败都返回 `ReadResult::ReadFailed`。
    pub fn read_externalized(&self, reference: ReferenceId) -> ReadResult {
        self.engine.read_externalized(reference)
    }

    /// 该步骤当前（最近一次）尝试的序号；步骤级操作（投影、外部化、工具快照）都作用于该尝试。
    pub fn current_attempt(&self, step: StepId) -> Result<u32, ContextError> {
        self.engine.current_attempt(step)
    }

    pub fn budget_report(&self) -> BudgetUsageReport {
        self.engine.budget_report()
    }

    pub fn context(&self, step: StepId, attempt: u32) -> Result<ModelVisibleContext, ContextError> {
        self.engine.context(step, attempt)
    }

    pub fn attempt(&self, step: StepId, attempt: u32) -> Result<AttemptRecord, ContextError> {
        self.engine.attempt(step, attempt)
    }

    pub fn attempts(&self, step: StepId) -> Result<Vec<AttemptRecord>, ContextError> {
        self.engine.attempts(step)
    }

    pub fn loss_records(&self, step: StepId) -> Result<Vec<LossRecord>, ContextError> {
        self.engine.loss_records(step)
    }

    pub fn revision_records(&self) -> Vec<RevisionRecord> {
        self.engine.revision_records()
    }

    /// 该步骤最近一次尝试的工具快照；`ToolSnapshot.attempt` 标明来源尝试。
    pub fn tool_snapshot(&self, step: StepId) -> Result<ToolSnapshot, ContextError> {
        self.engine.tool_snapshot(step)
    }

    pub fn raw_facts(&self) -> Vec<RawFact> {
        self.engine.raw_facts()
    }

    pub fn activity_history(&self) -> Vec<HistoryEntry> {
        self.engine.activity_history()
    }
}

/// 观察与评价方持有的只读入口。
#[derive(Clone)]
pub struct ContextObserver {
    engine: Arc<crate::minimal::Engine>,
}

impl ContextObserver {
    pub(crate) fn new(engine: Arc<crate::minimal::Engine>) -> Self {
        Self { engine }
    }

    pub fn context(&self, step: StepId, attempt: u32) -> Result<ModelVisibleContext, ContextError> {
        self.engine.context(step, attempt)
    }

    pub fn attempt(&self, step: StepId, attempt: u32) -> Result<AttemptRecord, ContextError> {
        self.engine.attempt(step, attempt)
    }

    pub fn attempts(&self, step: StepId) -> Result<Vec<AttemptRecord>, ContextError> {
        self.engine.attempts(step)
    }

    pub fn loss_records(&self, step: StepId) -> Result<Vec<LossRecord>, ContextError> {
        self.engine.loss_records(step)
    }

    pub fn revision_records(&self) -> Vec<RevisionRecord> {
        self.engine.revision_records()
    }

    pub fn tool_snapshot(&self, step: StepId) -> Result<ToolSnapshot, ContextError> {
        self.engine.tool_snapshot(step)
    }

    pub fn call_records(&self) -> Vec<CallRecord> {
        self.engine.call_records()
    }

    pub fn references(&self) -> Vec<ExternalizedReference> {
        self.engine.references()
    }

    pub fn reference(&self, id: ReferenceId) -> Option<ExternalizedReference> {
        self.engine.reference(id)
    }

    pub fn budget_report(&self) -> BudgetUsageReport {
        self.engine.budget_report()
    }

    pub fn switch_records(&self) -> Vec<SwitchRecord> {
        self.engine.switch_records()
    }

    pub fn raw_facts(&self) -> Vec<RawFact> {
        self.engine.raw_facts()
    }

    pub fn activity_history(&self) -> Vec<HistoryEntry> {
        self.engine.activity_history()
    }
}

/// 模型与 Provider 持有的只读入口：读取请求条件与模型可见上下文（F05-S6）。
#[derive(Clone)]
pub struct ProviderView {
    engine: Arc<crate::minimal::Engine>,
}

impl ProviderView {
    pub(crate) fn new(engine: Arc<crate::minimal::Engine>) -> Self {
        Self { engine }
    }

    pub fn request_conditions(
        &self,
        step: StepId,
        attempt: u32,
    ) -> Result<RequestConditions, ContextError> {
        self.engine.request_conditions(step, attempt)
    }

    pub fn context(&self, step: StepId, attempt: u32) -> Result<ModelVisibleContext, ContextError> {
        self.engine.context(step, attempt)
    }
}

/// 组合根入口：注入提供方端口，得到三个角色的入口对象。
pub fn context(ports: ContextPorts) -> (ContextCaller, ContextObserver, ProviderView) {
    let engine = Arc::new(crate::minimal::Engine::new(ports));
    (
        ContextCaller::new(Arc::clone(&engine)),
        ContextObserver::new(Arc::clone(&engine)),
        ProviderView::new(engine),
    )
}
