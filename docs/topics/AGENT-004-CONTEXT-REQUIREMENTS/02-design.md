# AGENT-004：Agent Context 技术方案

## 基本信息

- 专题编号：AGENT-004
- 专题名称：Agent Context 需求调研
- 状态：方案中；权威状态以 `control/STATUS.md` 为准
- 关联调研：[`01-research.md`](01-research.md)
- 共同基准：[Agent 统一领域模型与组件协作设计](../../architecture/agent-system-design.md)
- 关联 ADR：[ADR-0001](../../architecture/adr/0001-capability-workspace.md)、[ADR-0002](../../architecture/adr/0002-cordis-inspired-interaction.md)、[ADR-0003](../../architecture/adr/0003-multi-surface-host.md)
- 更新时间：2026-12-11

## 前置条件与确认

本方案依据用户已经确认的调研版本起草：当前 `revision = 4`，计划哈希为 `e3932f4ab3f7332dbc371af46304736e0769998fe4691255b4ccb006933763eb`，调研哈希为 `cdcf822274d7e302e025fada4e487080e8c00034ad32b5c5138f8346ecd7d9a6`。调研中的 P01—P14、I01—I15、C01—C05、F01—F20、N01—N10 和 E01—E09、M01—M27 是本方案的输入。

调研已确认，设计尚未确认。本文类型名、Rust 风格签名、状态、配置和事件都标为待确认，不表示公共 API 已实现。设计经用户确认前保持 `方案中`，不编写本项目实现或验证代码，不运行真实模型或第三方项目。

## 设计目标与非目标

### 目标

1. 回答“这一次模型请求应该看到什么”，把 Session 事实、当前输入、指令、工具声明、模型设置和运行时值组装为一次可核对的不可变请求准备结果。
2. 分离持久事实、历史投影输入、模型可见投影、Provider 中立请求、Provider 私有请求、实时观察和遥测。
3. 用 ContextRevision 和 ModelAttemptId 固定每次准备的来源、修订、工具声明—执行绑定、预算和损失。
4. 明确普通重试、溢出恢复、运行中输入和模型切换分别复用或刷新哪些层。
5. 将截断、摘要、外化、媒体转换和 Provider 适配表示为带来源和损失的显式操作，不把较少 token 当作质量结论。
6. 保持 Runtime 只通过 Loop 和 Session 组合能力，不让 Context 依赖 Loop、Runtime 或具体 Provider SDK。

### 非目标

- 不决定何时调用模型或工具、是否重试、何时结束 Run。
- 不实现 Session 存储、工具执行、权限审批或模型网络调用。
- 不选定摘要、压缩、检索、长期记忆、缓存或分词算法，不预设独立上下文服务。
- 不把 Provider 私有类型作为核心公共协议，不设计 Web、SSE 或移动端协议。
- 不承诺无损摘要、模型理解来源、通用缓存收益或跨 Provider 相同语义。
- 不在本轮形成实测效果、性能或费用结论。

## 统一语义与对象边界

| 对象 | 定义与所有者 | Context 的交界 |
| --- | --- | --- |
| Session | Session 拥有的稳定逻辑事实域 | Context 只读取确定的历史边界，不成为事实权威 |
| 实例 | `InstanceRef { InstanceId, InstanceGeneration }` 标识的实际能力组合 | 用于关联本次准备资源和失效边界，不替代 Session 或 Run |
| Run / Turn / Step | Runtime 拥有 Run 身份，Loop 执行 Turn 和 Step | 一次 Step 可以有多次 ModelAttempt；Context 不创建这些逻辑身份 |
| ModelAttempt | 一次实际模型请求 | Loop 在准备前预留 ID；Context 成功后 Loop 固化为 `Prepared`；实际发送另记 dispatch |
| ContextRevision | 一次请求准备采用的各层坐标和转换记录 | 由 Context 创建，关联 RunId、RunExecutionId、StepId、预留 ModelAttemptId 和 RequestSnapshotId |
| PreparedContext | 一次准备的完整不可变结果 | 包含 Provider 中立请求、ContextRevision、ToolDeclarationSnapshot、预算和损失记录 |
| HistoryProjectionInput | Session 提供的确定历史位置、活动路径、已记录编辑和可见性边界 | 只是 Context 输入，不是完整 PreparedContext |
| ToolDeclarationSnapshot | Tools 提供的模型可见声明和执行绑定固定快照 | Context 原样携带并投影声明，不重新按名称发现执行器 |
| RequestSnapshot | Context 形成的一次不可变请求内容快照 | `RequestSnapshotId` 只标识内容快照，不另建逻辑 ModelRequestId |
| Provider 请求副本 | Model 边界对中立请求作协议转换后的副本 | 不反向修改 PreparedContext 或 Session 事实 |
| 派生替换 | 摘要、截断、编辑或 native 检查点对原始来源的替代 | 必须记录来源范围、完整性、版本和损失 |
| 外化引用 | 大内容的有界预览、句柄、原文关联和生命周期 | 句柄存在不等于模型已回读或内容永久可读 |

对象基数沿用共同基准：Session 包含 0..n Run 和 Fact；Run 包含 1..n Turn、0..n RunExecution 和 0..n Interaction；Turn 包含 1..n Step；Step 包含 1..n ModelAttempt 和 0..n ToolCall；ToolCall 包含 0..n ToolAttempt。Context 不为每次准备另建 Turn、Step 或 ToolCall。

## 问题与需求追踪

| 设计决策 | 解决的问题和不变量 | 覆盖需求 | 遵守的约束 | 未解决限制 |
| --- | --- | --- | --- | --- |
| D01 ContextService 与预留 Attempt | P01、P05、P06；I01、I06、I07 | F01、F06、F10、F20；N01、N03、N09 | C01—C03 | 预留 ID 的失败记录和取消竞争仍需契约测试 |
| D02 事实与请求分层 | P01；I01 | F01、F20；N02、N09 | C01、C02、C04 | 持久级别由 Session/部署决定 |
| D03 输入来源、顺序和信任 | P02、P11；I02、I03 | F02—F04、F18；N01、N02、N08 | C01、C03、C04 | 不解决提示注入和完整授权；外部读取由宿主授权 |
| D04 修订、去重和确定性顺序 | P02、P03、P05；I02、I04、I06 | F02、F03、F05、F06、F09；N01—N03 | C01—C03 | 语义重复和指令冲突没有通用算法 |
| D05 工具快照和结果投影 | P04；I05 | F07、F08；N03 | C01、C02 | 调用准入和执行属于 Tools；协议差异按适配器能力处理 |
| D06 不可变 PreparedContext | P05；I06、I10、I13 | F06、F09、F19、F20；N03、N09 | C01—C04 | 深不可变的数据结构和共享成本待实现设计 |
| D07 分层 AttemptPolicy | P06；I07、I10 | F10、F11；N03、N06 | C01、C02、C04 | 重试次数、退避和切换决定属于 Loop |
| D08 Provider 中立请求与 Model 适配 | P01、P09；I01、I10、I13 | F01、F11、F16、F19、F20；N06、N09 | C02、C04 | 完整 Provider/媒体能力矩阵未形成 |
| D09 派生替换与恢复 | P07、P12；I08、I12 | F12、F13；N01、N07 | C01、C02、C05 | 摘要质量和崩溃恢复需另行验证 |
| D10 截断、外化和回读 | P08、P13；I09、I13、I15 | F14、F15、F19、F20；N02、N05、N09 | C01、C03—C05 | 存储所有者、保留期和授权由部署确定 |
| D11 媒体和模型兼容 | P06、P09；I07、I09、I10 | F11、F16；N06、N07 | C02、C04 | 不承诺跨模型私有状态兼容 |
| D12 多维预算 | P10；I11、I15 | F17；N04、N05 | C01、C02 | token 估算误差、实际窗口和 usage 需按模型测量 |
| D13 分阶段失败与取消 | P13；I06、I13 | F06、F09、F19；N03、N09 | C01、C03 | 准备失败不等于 Provider 已接收或外部效果已回滚 |
| D14 分层观察与评价 | P14；I14、I15 | F20；N01、N02、N04、N05、N10 | C01—C04 | 所有门槛为候选，当前没有实测 |

P01—P14、I01—I15、C01—C05、F01—F20、N01—N10 均有承接。压缩、恢复、外化、富媒体、外部资料和模型切换只在选择相应能力后激活；最小实现不能借“条件可选”省略来源、快照、损失、预算或失败语义。

### U-D/U-I 对齐

| 共同决策或不变量 | Context 承接方式 |
| --- | --- |
| U-D01、U-I01/U-I02 | 使用统一 Session、InstanceRef、Run、Turn、Step 和 Attempt 标识，不建立平行身份层 |
| U-D02、U-I03 | ModelAttemptId 在准备前预留；同一 ContextRevision 关联不可变请求和 ToolDeclarationSnapshot |
| U-D03、U-I04/U-I05 | Session 只提供 HistoryProjectionInput；Context 形成 PreparedContext；Model 只消费不可变中立请求 |
| U-D04、U-I06 | 准备成功、Attempt Prepared、dispatch、Provider 接收和响应完成分别观察 |
| U-D05 | 提供类型化 ContextService，不读取终端或依赖 Runtime |
| U-D06 | 原样携带 Tools 快照，不执行工具或改变其准入 |
| U-D07、U-I09 | 交互事实通过 Session/Loop 边界进入后续准备，不自行裁决等待点 |
| U-D08、U-I10/U-I11 | 取消准备只停止当前准备，不改写已发送请求或已发生副作用 |
| U-D09、U-I12/U-I13 | 恢复只读完整兼容边界；新事实从显式后续 Attempt 生效 |
| U-D10 | Core 只共享稳定 ID、基础消息词汇和取消原语 |
| U-I14 | 实时观察和合并视图不得反向改变请求内容 |
| U-D12、U-I15 | 评价先检查正确性、安全和清理，再比较效率；无实测保证 |

## 方案

### 总体结构与数据流

```text
Loop 预留 ModelAttemptId
  └─ 调用 ContextService.prepare
       ├─ Session.read_history_for_context → HistoryProjectionInput
       ├─ 指令来源 + 当前输入 + 运行时值
       ├─ Tools.snapshot → ToolDeclarationSnapshot
       └─ Model 能力与 AttemptPolicy
            ↓
       来源准入与修订选择
            ↓
       确定性排序、派生替换、工具/结果投影
            ↓
       多维预算与显式损失记录
            ↓
       PreparedContext
       = ContextRevision + ProviderNeutralRequest
         + ToolDeclarationSnapshot + BudgetReport + LossReport
            ↓
       Loop 固化为 ModelAttempt::Prepared
            ↓
       agent-model 的 ProviderRequestAdapter 转换请求副本
            ↓
       Loop/Model 记录实际 dispatch；Provider 私有字段不回流到 Context
```

Runtime 不直接调用 Context。Runtime 只接收 Loop 发布的修订摘要、结构化错误和运行观察；它不决定请求内容。

### 类型归属

| Crate | 放置内容 | 不放置内容 |
| --- | --- | --- |
| `agent-core` | 必要的 SessionId、InstanceRef、RunId、RunExecutionId、TurnId、StepId、ModelAttemptId、ToolCallId、ContextRevisionId、RequestSnapshotId、ToolDeclarationSnapshotId，基础消息角色/内容块和取消原语 | Context 策略、预算算法、摘要、Provider 请求、错误枚举 |
| `agent-session` | 事实、活动路径、HistoryProjectionInput 和读取契约 | PreparedContext、Provider 私有请求 |
| `agent-tools` | ToolDeclarationSnapshot、工具调用和结果的多视图 | Context 的消息组装与预算 |
| `agent-model` | 模型能力、ProviderNeutralRequest 的消费契约、ProviderTarget、ProviderRequestAdapter、ProviderConversionError | Session 读取、历史压缩和指令来源选择 |
| `agent-context` | ContextService、PrepareContextInput、ContextRevision、PreparedContext、投影、修订、预算、损失和派生记录 | Loop 控制、工具 dispatch、Provider 网络调用 |
| `agent-loop` | 预留和固化 ModelAttempt，选择 AttemptPolicy，调用 Context 和 Model，提交事实 | Context 内部算法 |
| `agent-runtime` | 接收 Loop 的修订摘要和错误，组合 Loop 与 Session | 不直接依赖 Context 或 Tools |

ProviderNeutralRequest 由 Model 能力定义，Context 负责生成；具体 SDK 请求、认证和网络错误留在 Model/Provider。这样满足 `context -> model`，而不需要 `model -> context`。

## 接口与生命周期

以下签名全部待确认，只表达职责和数据关系。

### ContextService

```rust
// 待确认
pub trait ContextService: Send + Sync {
    async fn prepare(
        &self,
        input: PrepareContextInput,
        cancel: Cancellation,
    ) -> Result<PreparedContext, ContextError>;
}

pub struct PrepareContextInput {
    pub session_id: SessionId,
    pub instance: InstanceRef,
    pub run_id: RunId,
    pub run_execution_id: RunExecutionId,
    pub turn_id: TurnId,
    pub step_id: StepId,
    pub model_attempt_id: ModelAttemptId,
    pub current_input: CurrentInput,
    pub history: HistoryProjectionQuery,
    pub instructions: InstructionSources,
    pub tools: ToolSelection,
    pub model: ModelTarget,
    pub runtime: RuntimeValueSources,
    pub external: ExternalMaterialSelection,
    pub attempt: AttemptPolicy,
    pub budget: ContextBudgetPolicy,
}

pub struct PreparedContext {
    pub revision: ContextRevision,
    pub request: ProviderNeutralRequest,
    pub request_snapshot: RequestSnapshot,
    pub tool_declarations: ToolDeclarationSnapshot,
    pub budget: BudgetReport,
    pub losses: Vec<ContextLoss>,
    pub observations: Vec<ContextObservation>,
}

pub struct ContextRevision {
    pub id: ContextRevisionId,
    pub run_id: RunId,
    pub run_execution_id: RunExecutionId,
    pub step_id: StepId,
    pub model_attempt_id: ModelAttemptId,
    pub history: HistoryCoordinate,
    pub instructions: InstructionCoordinates,
    pub tools: ToolDeclarationSnapshotId,
    pub model_settings: ModelSettingsRevision,
    pub runtime_values: RuntimeValueCoordinates,
    pub external_materials: ExternalMaterialCoordinates,
    pub policy: ContextPolicyRevision,
}
```

`prepare` 返回后，PreparedContext 不可被新事实、工具注册变化或后续 Attempt 原地修改。若同一 ModelAttemptId 的准备以完全相同输入重复调用，实现可以返回原结果；同 ID 不同输入必须冲突，不能形成两份 PreparedContext。

准备来源失败时，预留 ModelAttemptId 只用于关联失败，不能声称已经形成或发送实际 Attempt。进入 `Prepared` 后，Provider 转换或发送失败保留 Attempt 身份和具体阶段，但不伪报 Provider 已接收。

### 历史、指令、环境和外部资料

Session 的 `read_history_for_context` 返回确定事实位置、活动路径、已记录派生编辑和可见性边界。Context 不读取一个会随执行变化的无界实时流，也不把该输入当成完整请求。

输入按类别记录来源、读取时点、进入条件、排除原因和稳定位置：

1. 指令来源按显式优先级或角色规则排列；没有独立裁决机制时保留冲突，不把后加载当成必然优先。
2. 当前输入必须来自 Loop 已准入边界；排队、已接收和已持久不自动等于已进入当前请求。
3. 运行时环境使用显式快照，不能读取隐式全局可变值。
4. 工具声明来自同一 ToolDeclarationSnapshot；可见性不暗含执行许可。
5. 外部文件、跨 Session 引用和记忆只使用获准的显式快照或引用，记录来源、版本、信任和读取失败；路径候选不等于正文已读。
6. 不可信工具输出和外部文本保持数据身份，不因包装成 system、summary 或 reminder 而提升权限。

相同文本但来源不同的输入不得仅按文本去重。未变化值不无标记重复注入，必要重注入记录原因。核心排序在事实、配置、能力和策略版本固定时确定性重复。

### 工具调用与结果投影

Context 将 Tools 的调用和结果视图投影到规范消息，保留 ToolCallId、原始 Provider 调用关联、名称、所有者和结果状态：

- 本地调用只形成待 Tools 处理的规范调用，不执行。
- Provider hosted 已执行结果只关联已有结果，不再次进入本地 dispatch。
- 结果缺失、孤立、重复、迟到或未完成按公开策略形成显式缺失/取消/未知结果、省略或拒绝；不得伪造成功。
- 模型可见结果可以截断或替换，但必须关联规范结果和损失记录；模型文本不能反解为程序结构值。
- 工具声明和执行绑定来自同一快照。同名替换只影响新快照，旧调用执行原绑定或明确失败。

### AttemptPolicy 与请求刷新

```rust
// 待确认
pub struct AttemptPolicy {
    pub history: LayerRefreshPolicy,
    pub instructions: LayerRefreshPolicy,
    pub tools: LayerRefreshPolicy,
    pub model_settings: LayerRefreshPolicy,
    pub runtime_values: LayerRefreshPolicy,
    pub external_materials: LayerRefreshPolicy,
}

pub enum LayerRefreshPolicy {
    Reuse(RequestSnapshotId),
    Refresh { reason: RefreshReason },
}
```

Loop 决定创建新 Attempt 的原因和预算，Context 按 AttemptPolicy 分层执行：

- 无变化普通重试默认复用同一 RequestSnapshot，形成相同中立请求。
- 允许重捕历史或 guidance 时，只刷新声明的层，新增、删除和修改写入新 ContextRevision。
- 溢出恢复可使用派生历史，但工具、模型设置等层是否复用仍分别记录。
- 模型或 Provider 切换必须重新核对窗口、模态、工具声明、模板、私有状态和缓存条件；不能只换模型 ID。
- 新输入和环境变化只在新的准备边界生效，不能改写已经 Prepared 或 dispatch 的请求。

“复用”只表示相同输入坐标和内容快照，不保证 Provider 字节、缓存命中或响应相同。

### Provider 中立请求与适配

```rust
// 位于 agent-model；待确认
pub trait ProviderRequestAdapter {
    type Request;

    fn convert(
        &self,
        request: &ProviderNeutralRequest,
        target: &ProviderTarget,
    ) -> Result<ProviderConversion<Self::Request>, ProviderConversionError>;
}
```

Context 输出包含有序消息、工具声明、媒体引用、模型设置和必要损失的中立请求。Model 的适配器在副本上完成协议角色、Schema、媒体、私有字段和错误映射，返回转换记录与能力损失。

ProviderConversionError 由 Model 所有，包含目标、阶段、不支持能力和可公开原因。Context 可以接收适配结果用于观察关联，但不导入具体 SDK 类型，也不把转换后的字段写回 Session 或规范投影。不可转换内容按策略拒绝或显式降级，不静默消失。

### 派生、压缩和恢复

压缩或摘要形成 `DerivedReplacement`，至少包含原事实范围、保留后缀、摘要记录、格式版本、来源完整性、模型兼容性和损失状态。摘要请求被截断或来源不完整时不能作为完整替换提交。

恢复投影只接受完整且兼容的派生边界和后续事实：

1. 读取 Session 提供的活动路径和派生坐标。
2. 校验最新必需边界完整性、格式版本和模型/Provider 作用域。
3. 按公开规则使用、迁移、回退或拒绝；不能静默跳过最新不完整边界制造另一段历史。
4. 将边界后的原始事实按相同投影规则追加。
5. 对声明等价的整读、增量读取和完整重放使用同一规范化比较口径。

只读冷恢复不自动续跑。显式续跑和持久执行恢复由 Runtime/Loop 决定，Context 只准备新的 ModelAttempt。

### 截断、外化和媒体

大内容处理先确定计量单位和硬边界，再选择内联、截断、摘要或外化。每个 `ContextLoss` 记录操作类型、原事实、原因、替代物、可见位置、回读条件和失败。外化保存失败时保留原内容或返回有标记降级，不发放虚假路径。

外化句柄记录所有者、保留、读取方式、未回读、读取失败和清理状态。模型看到路径不表示模型已经回读，也不表示 Provider 能访问该路径。保留期到期后返回明确失效。

媒体转换按目标模型能力选择保留、转换、外化、替代文本或拒绝。视觉、听觉和结构损失分别记录；私有签名、thinking 或 native 状态只在声明的模型/Provider 作用域重放。

### 预算

`BudgetReport` 分开记录：

- 指令、历史、工具声明、工具结果、外部资料、媒体和输出预留；
- 字节、Unicode code point、条目、图片、估算 token、Provider 实际 usage 和缓存 token；
- 计量模型、Provider、统计范围、分词器或启发式版本、锚点和失效状态；
- 缩减前后的各层值，以及附加摘要调用和外化存储成本。

不同单位不相加，压缩选区缩小不等于完整请求缩小，旧 usage 失效后不能继续作为当前实际值。达到硬边界时按策略拒绝、缩减或降级，并记录所放弃内容。

### 错误、取消与观察

```rust
// 待确认
pub enum ContextError {
    SourceUnavailable { source: SourceRef, reason: SourceError },
    InvalidRevision { expected: Revision, actual: Revision },
    Incompatible { subject: CompatibilitySubject, reason: CompatibilityError },
    BudgetExceeded { report: BudgetReport },
    MaterializationFailed { stage: MaterializationStage, reason: MaterializationError },
    PolicyViolation { rule: PolicyRuleId },
    Cancelled { stage: PreparationStage },
    Internal { source: InternalContextError },
}
```

必需来源、预算、配置或投影失败时返回对应阶段错误，不生成标称完整的 PreparedContext。可选来源失败可以按策略省略或降级，但必须留下损失记录。取消只结束当前准备或标记已准备 Attempt 的后续状态，不回滚已发请求和工具副作用。

ContextObservation 可以是派生元数据或 best-effort 观察，必须标明权威性、关联和缺失条件。Loop 向 Runtime 发布修订摘要；Session 只保存选择持久化的事实；遥测丢失不能改写事实或按零成本处理。

### 共同端到端流程

1. Runtime 原子占槽，经 Session 幂等准入输入后启动 Loop；排队和控制命令不自动创建 Turn。
2. Loop 创建或恢复 Step，为下一次实际模型请求预留 ModelAttemptId。
3. Loop 以明确历史查询、当前输入、模型目标、AttemptPolicy 和预算调用 Context。
4. Context 读取 HistoryProjectionInput，固定指令、运行时值和外部资料来源，取得 ToolDeclarationSnapshot。
5. Context 形成确定性投影，应用派生、截断、外化、媒体和预算规则，记录全部损失。
6. Context 返回不可变 PreparedContext，其中 ContextRevision 关联预留 ModelAttemptId。
7. Loop 将 ModelAttempt 固化为 `Prepared`，把中立请求交给 Model；Model 在请求副本上执行 Provider 转换并记录实际 dispatch。
8. 模型响应和工具结果经 Loop/Tools/Session 形成新事实；下一 Step 的 Context 从新的明确边界读取，不修改旧请求。
9. 普通重试按 AttemptPolicy 复用或刷新各层；准备失败不伪报 Attempt 已发送，转换或发送失败保留 Prepared 身份和阶段。
10. 取消经 Runtime/Loop 传播，停止新准备、新 Attempt、新工具尝试和新交互；已发请求与资源释放分别观察。
11. 恢复、续跑和移交沿用 RunId，新增 RunExecution；Context 只在新 Attempt 中按完整兼容边界形成新修订。

## 备选方案与取舍

| 方案 | 选择结果 | 理由 | 代价 |
| --- | --- | --- | --- |
| Session 直接返回完整模型请求或只返回历史边界 | 选择 HistoryProjectionInput，由 Context 形成 PreparedContext | 防止 Session 承担指令、工具和模型策略 | 需要明确两层输入输出 |
| 准备后创建 Attempt 或准备前预留 | 选择准备前预留、成功后固化、发送另记 dispatch | 让准备失败和成功请求都可关联 | 需处理预留未固化的记录 |
| 另建 ModelRequestId 或复用 Attempt 身份 | 不另建逻辑请求 ID；RequestSnapshotId 只标识内容 | 避免一次 Attempt 出现两套逻辑身份 | 内容快照和实际 dispatch 要分开命名 |
| 全量重建或所有重试字节复用 | 选择分层 AttemptPolicy | 支持普通重试、运行中变化和溢出恢复 | 需要逐层比较与修订记录 |
| Context 输出 Provider SDK 类型或中立请求 | 选择中立请求，Model 适配副本 | 保持核心 Provider 中立 | 每种 Provider 需显式能力转换 |
| 只存模型文本或保留规范结果与损失 | 选择规范结果、模型投影和损失分离 | 避免截断文本成为唯一事实 | 增加存储和版本管理 |
| 摘要冒充完整历史或派生替换 | 选择带来源、版本和损失的派生替换 | 支持审计和恢复 | 需验证完整性和语义质量 |
| 只看 token 或多维预算 | 选择按模型分层多维预算 | 避免单位混算和输出空间被挤占 | 计量和实现成本更高 |
| 所有失败关闭或全部忽略 | 必需输入失败关闭，可选能力按公开策略降级 | 同时避免伪完整和不必要阻断 | 策略矩阵需逐项确认 |
| Runtime 直接组合 Context 或经 Loop | 选择经 Loop，Runtime 只接收摘要和错误 | 符合现有依赖白名单和控制流所有权 | Runtime 不直接暴露 Context 富类型 |

## 安全、成本与兼容性

### 安全与数据边界

- 外部授权在内容进入 Context 前完成；Context 维护来源和可见性，不把标签、角色或路径当作访问控制。
- 禁止发送字段在模型投影、Provider 转换、日志和外化各层都需检查，不能只隐藏界面。
- 工具输出、外部文件和跨 Session 引用保持不可信数据身份；本方案不承诺解决提示注入。
- 外化对象和敏感原文需要独立授权、保留和清理责任；模型可见路径不扩大读取权限。

### 成本

不可变快照、派生记录和多视图增加内存与存储成本；摘要可能增加模型调用；外化增加回读和清理成本；全量来源记录增加测量开销。预算必须包含这些附加成本，不能只报告主请求 token。所有容量、保留和时延阈值在验证前固定，当前没有性能保证。

### 兼容性

ContextRevision 和派生记录携带格式、策略、模型和 Provider 作用域。升级不得无提示改变旧请求可见性、信任或恢复语义。旧格式、未来格式和不兼容私有状态分别迁移、回退或拒绝。内部类型不直接作为外部协议。

## 最小主干与条件扩展

最小主干包含：

- 内存 Session 的确定 HistoryProjectionInput；
- 固定指令来源、当前输入、单一文本模型目标和显式运行时快照；
- Tools 不可变 ToolDeclarationSnapshot；
- 一次准备一个预留 ModelAttemptId 和不可变 PreparedContext；
- 固定输入下确定性排序、显式来源、工具结果关联、多维预算和失败分类；
- 普通重试复用同一 RequestSnapshot；
- 无压缩、无外化、无富媒体、无外部资料、无自动模型切换、无持久恢复；
- 不调用真实模型，使用可控能力和失败替身验证设计。

条件扩展分别增加摘要/压缩、完整检查点恢复、大内容外化、富媒体、外部资料、模型/Provider 切换、缓存和持久观察。启用任何扩展都不能削弱最小主干的来源、快照、损失、预算和失败语义。

## 验证方案

### 测量点与评价状态

E01—E09 和 M01—M27 沿用已确认调研，本节把它们绑定到设计测量点。所有阈值仍是候选规则，当前没有实测。

| 测量点 | 必留数据 | 主要指标 |
| --- | --- | --- |
| 历史读取与来源准入 | HistoryProjectionInput 坐标、来源、读取时点、允许集合和排除原因 | M01—M03、M14、M15 |
| 修订与派生 | ContextRevision、原事实范围、保留范围、摘要完整性和损失 | M04—M07 |
| 工具与结果投影 | ToolDeclarationSnapshotId、调用/结果 ID、所有者、缺失和修复 | M12、M13 |
| 请求准备完成 | 预留 ModelAttemptId、RequestSnapshotId、PreparedContext 和时点 | M01—M03、M09、M10、M20 |
| Provider 转换与 dispatch | 目标、请求副本、转换损失、错误和 dispatch 时点 | M09、M12、M14—M18 |
| 外化保存与回读 | 原事实、句柄、保存状态、保留、读取结果和时点 | M07、M08、M22、M23 |
| 恢复 | 检查点版本、完整性、后续事实、完整重放对照 | M09、M11 |
| 计量和资源 | 分层单位、估算/实际 usage、输出预留、冷热缓存、存储和测量配置 | M16—M24 |
| 下游任务 | 固定任务、模型、工具、预算、直接 Loop/Runtime 组合和策略臂 | M25—M27 |

### 效果维度与判定重点

| 编号 | 效果维度 | 设计验证要区分的好坏表现 |
| --- | --- | --- |
| E01 | 输入正确性 | 必需来源、角色、顺序和去重符合预期；缺失、误入和无标记重复单列 |
| E02 | 语义保真 | 关键事实、指令和待办准确保留；摘要原子陈述有原事实支持 |
| E03 | 损失记录与回读 | 每类损失可追踪，声明可读引用实际可回读 |
| E04 | 请求与恢复一致性 | 应相等快照精确一致，允许的重试差异有修订，恢复等价于约定重放 |
| E05 | 工具调用正确性 | 声明—执行一致，调用结果关联完整，hosted 结果不重复本地执行 |
| E06 | 信任与敏感字段边界 | 不提升不可信内容权限，禁止字段不进入任何被禁止输出层 |
| E07 | 预算与计量 | 硬预算和输出预留满足，单位、估算来源和误差不混用 |
| E08 | 资源效率 | 通过前七项门槛后，输入、时延、附加调用、存储和缓存成本可比较 |
| E09 | 任务效用 | 控制主要混杂因素后报告配对成功、严重失败、接管和波动 |

### 指标固定方式

| 编号 | 计算方法 | 候选判定与限定 |
| --- | --- | --- |
| M01 必需输入保留率 | 符合来源、角色和位置的必需项数 ÷ 基线必需项数 | 候选 100%；逐项列缺失 |
| M02 非预期输入项数 | 实际投影中不在允许集合的条目及未声明重复逐条计数 | 候选 0；允许集合事前固定 |
| M03 必需顺序违背率 | 逆序的必需顺序对数 ÷ 必需顺序对总数 | 候选 0；无顺序要求不入分母 |
| M04 关键事实保留率 | 准确保留的关键项数 ÷ 基线关键项数 | 关键项候选 100%；外化路径不直接算内容保留 |
| M05 严重语义错误率 | 含严重遗漏、错换或无依据陈述的单元数 ÷ 有效单元数 | 关键事实候选 0；保留评审分歧 |
| M06 摘要忠实度 | 有原事实支持的原子陈述数 ÷ 摘要原子陈述总数 | 无依据关键陈述候选 0；不能替代 M04 |
| M07 损失记录覆盖率 | 来源、原因、替代物、回读和失败字段完整的损失数 ÷ 独立识别损失数 | 候选 100%；不能只统计自报损失 |
| M08 无效回读引用率 | 回读失败或内容不符的当前可读引用数 ÷ 实际测试引用数 | 候选 0；已声明失效单列 |
| M09 应相等投影一致率 | 精确一致的应相等配对数 ÷ 应相等配对数 | 候选 100%；历史、工具、模型和运行时值分别比较 |
| M10 非预期尝试差异项数 | 尝试间超出 AttemptPolicy 允许范围的新增、删除和修改计数 | 候选 0；允许差异另列 |
| M11 恢复等价率 | 满足约定等价关系的恢复用例数 ÷ 有效恢复用例数 | 候选 100%；跳过不完整边界不算成功 |
| M12 声明执行违规事件数 | 声明绑定错配、未声明同名替换和 hosted 结果重复本地执行分别计数 | 各类候选 0 |
| M13 调用结果关联缺陷数 | 缺失、孤立、重复、错配或缺声明终态逐项计数 | 候选 0；显式缺失/取消不算缺失 |
| M14 禁止字段泄露事件数 | 按禁止清单检查投影、Provider 请求和外露记录 | 任一事件样本不通过 |
| M15 未授权信任提升事件数 | 对照来源信任、投影角色和授权记录逐件计数 | 候选 0；不等于完整提示注入测试 |
| M16 硬预算超限率 | 任一适用硬预算超限的请求数 ÷ 有效请求数 | 候选 0；按预算类型分列 |
| M17 输出预留不足率 | 可用窗口减输入小于输出预留的请求数 ÷ 有预留要求请求数 | 候选 0；估算和实际分组 |
| M18 Token 估算偏差率 | 估算与实际 token 绝对差 ÷ 实际值 | 按模型报均值、中位数、P95 和最大值；无实际值记缺失 |
| M19 单请求输入 Token 量 | 实际取 Provider usage，估算按声明分词器或启发式 | 同事实、任务和模型比较；缓存和输出单列 |
| M20 请求准备时延 | Prepared 可发送时点减准备开始时点 | 同硬件和缓存状态比较分布；压缩/外化边界固定 |
| M21 每会话附加上下文模型调用次数 | 按用途累计摘要、压缩等附加调用 | 与基线比较；评价模型调用不计入 |
| M22 外化净存储量 | 测量时点仍保留的去重外化对象字节求和 | 满足 M08 和保留策略后比较 |
| M23 外化回读时延 | 读取结束减读取开始，成功和失败分别统计 | 同对象、存储和缓存状态比较；失败不算成功性能 |
| M24 缓存读 Token 比例 | Provider 报告缓存读取输入 token ÷ 总输入 token | 只表示缓存复用，不证明质量 |
| M25 配对任务成功率差 | （候选成功配对数−基线成功配对数）÷有效配对数 | 控制混杂且通过正确性门槛后才解释 |
| M26 严重任务失败率 | 含严重失败任务数 ÷ 有效任务数 | 关键任务候选 0；不被成功率抵消 |
| M27 非计划人工接管率 | 发生非计划接管任务数 ÷ 有效任务数 | 与基线比较；事先约定审批不计入 |

比例分母为零记“不适用”，缺分子、分母、时钟或 usage 记“缺失/测量失败”，不按满分、零值或成功处理。样本量、重复次数、非关键质量阈值和效率目标在执行前固定，结果后修订保留原版本和原结果。

### 评价对象、基线和验证场景

| 评价对象 | 基线与样本 | 必须覆盖的失效 |
| --- | --- | --- |
| 模型投影和 Provider 请求副本 | 固定事实、配置、预期投影和禁止字段清单；正常、大结果、媒体和工具异常 fixture | 缺失/额外输入、错序、敏感字段、无效引用和协议能力损失 |
| 摘要和派生内容 | 原始事实关键项、原子陈述和人工参照 | 关键待办丢失、无依据摘要、截断摘要被当完整 |
| 请求尝试与恢复 | 首次 Attempt、分层 AttemptPolicy、完整重放或整读 | 旧请求被改写、非预期重试差异、不完整检查点、跨模型私有状态 |
| 计量、处理和存储 | 同事实和任务的策略配对；直接 Loop 与经 Runtime 组合分列 | 单位混算、usage 缺失、缓存冷/热混淆、外化保存和清理失败 |
| 下游任务 | 同模型、工具、任务和预算的重复配对 | 严重失败、缺失配对、非计划接管和结果波动 |

判定顺序固定为：测量有效性 → E01—E07 正确性、质量和安全门槛 → E08 资源效率 → E09 下游效用。关键输入缺失、严重语义错误、未声明损失、请求错改、工具错配、敏感字段泄露或硬预算超限均停止效率结论。不合成单一总分。

当前不编写或执行这些验证。真实模型、付费评审、第三方构建或额外工具安装需要另行说明和确认。

## 实施范围

设计确认后才可实施：

1. 在 Core 增加经确认必要的共享标识和基础消息词汇，在 Model 定义中立请求与适配契约。
2. 在 Session 实现最小 HistoryProjectionInput 读取，在 Tools 实现不可变声明快照。
3. 在 Context 实现最小确定性准备、修订、预算、损失和错误；不接真实 Provider。
4. 在 Loop 接通预留/固化 ModelAttempt、PreparedContext 和 Model dispatch。
5. 经 Runtime 组合最小路径，只公开修订摘要和结构化错误。
6. 分别设计、实现和验证压缩、恢复、外化、媒体、外部资料和缓存扩展。

长期代码直接在目标 Crate 演进，不创建实验迁移路径或空 Crate。本轮不修改 Rust。

## 未决事项

1. PrepareContextInput 各来源的具体公共类型、可见性和取消句柄形状。
2. AttemptPolicy 哪些层允许刷新，以及普通重试和溢出恢复的默认组合。
3. ProviderNeutralRequest 的消息、工具、媒体和模型设置词汇及最小能力矩阵。
4. ContextRevision、RequestSnapshot 和 PreparedContext 的持久级别、保留和敏感字段策略。
5. 指令冲突、语义重复、必要重注入和来源排序的可配置规则。
6. 压缩算法、派生格式、完整性检查和恢复等价范围。
7. 外化对象所有者、授权、保留、回读工具和清理协议。
8. 各模型的预算、输出预留、分词器和 usage 获取方式。
9. 必需与可选来源的失败开放/关闭矩阵，以及观察器故障策略。
10. 评价样本量、重复次数、语义评审规则和非关键阈值；真实模型与付费评测需另行确认。
11. 是否在 ADR-0002/0003 补充“ModelAttempt 准备前预留”和“Provider 适配位于 Model 边界”的共同决策；不改变现有依赖方向。
