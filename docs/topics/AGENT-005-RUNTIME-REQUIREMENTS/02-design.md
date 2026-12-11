# AGENT-005：Agent Runtime 技术方案

## 基本信息

- 专题编号：AGENT-005
- 专题名称：Agent Runtime 需求调研
- 状态：方案中；权威状态以 `control/STATUS.md` 为准
- 关联调研：[`01-research.md`](01-research.md)
- 共同基准：[Agent 统一领域模型与组件协作设计](../../architecture/agent-system-design.md)
- 关联 ADR：[ADR-0001](../../architecture/adr/0001-capability-workspace.md)、[ADR-0002](../../architecture/adr/0002-cordis-inspired-interaction.md)、[ADR-0003](../../architecture/adr/0003-multi-surface-host.md)
- 更新时间：2026-12-11

## 前置条件与确认

本方案依据用户已经确认的调研版本起草：当前 `revision = 4`，计划哈希为 `38563b74a71fff457d34ecff7fe5e7242e4a274760a8483b43f1e63be74f634e`，调研哈希为 `134cc888b1263e52cdce7c2c276e7a6899e365dd2a4fb03c7b43669e726bc889`。调研中的 P01—P14、I01—I14、C01—C05、F01—F21、N01—N10 和 E01—E10、M01—M31 是本方案的输入。

调研已确认，设计尚未确认。本文类型名、Rust 风格签名、状态枚举、配置和事件全部标为待确认，不表示公共 API 已实现。设计经用户确认前保持 `方案中`，不编写实现或验证代码，不运行真实模型或第三方项目。

## 设计目标与非目标

### 目标

1. 提供前端无关的 AgentRuntime 应用外观，统一创建实例、提交命令、查询、订阅、审批、取消、恢复和关闭。
2. 在同一套领域模型中区分 Session、运行实例、Command、Run、RunExecution、Turn、Step、ModelAttempt、ToolCall、ToolAttempt、Interaction 和 WaitingPoint。
3. Runtime 只直接依赖 Core、Loop 和 Session，通过 Loop 公共契约组合 Context、Tools 和 Model，不实现 Loop 算法。
4. 让命令接收、准入、开始、逻辑结算，以及 Run 终态、实例静止、后台结束、事实持久化、事件结束和资源释放分别可观察。
5. 用同一原子准入和写所有权协调同 Session 启动、steer、排队、恢复和实例替换，同时把跨 Session 公平和资源调度保留为独立策略。
6. 固定交互一次结算、迟到失效、分阶段取消、未知副作用和依赖反序清理语义。

### 非目标

- 不实现模型—工具循环、上下文投影、工具执行、事实存储或 Provider 协议。
- 不读取 stdin、打印 stdout、弹终端审批或调用 `process::exit()`。
- 不设计 CLI 展示、HTTP/SSE/WebSocket、认证、多租户、外部 DTO 或客户端 SDK。
- 不实现分布式调度、跨进程公平、通用 exactly-once、任意外部效果回滚或任意崩溃自动续跑。
- 不在本轮形成实测性能、容量、公平或恢复保证。

## 统一领域模型

| 对象 | 定义与所有者 | 关键边界 |
| --- | --- | --- |
| AgentRuntime | Runtime 拥有的前端无关应用外观 | 管理实例和命令，不拥有 Loop 内部算法 |
| Session | Session 拥有的稳定逻辑身份及事实域 | 不等于进程、活实例、账号或一次 Run |
| 运行实例 | Runtime 拥有的一次实际能力组装 | `InstanceRef { InstanceId, InstanceGeneration }` 区分同 ID 新旧实例 |
| Command | Runtime 接收的输入或控制请求 | Runtime 拥有 CommandId 和状态机；不等于 Run |
| Run | Runtime 拥有身份、Loop 执行的逻辑运行 | 可跨实例恢复；不等于一次模型请求或实例空闲 |
| RunExecution | Run 的一次实际执行关联 | `RunExecutionId` 关联 RunId 和当前 InstanceRef；恢复、续跑、移交保留 RunId，新增 InstanceRef、Command 关联和 RunExecution |
| Turn | Loop 执行的一次输入工作单元 | 默认一次新输入一个 Run/Turn；未启动排队项不创建 Turn |
| Step | 一次逻辑模型—工具迭代 | 无工具最终响应也是 Step；模型重试不自动新增 Step |
| ModelAttempt | 一次实际模型请求 | 准备前预留、Context 成功后固化 Prepared、发送另记 dispatch |
| ToolCall / ToolAttempt | 逻辑工具调用及一次实际执行尝试 | 重试新增 ToolAttempt，不复制 ToolCall；执行前失败可以没有 Attempt |
| Interaction | 一次逻辑审批或补充输入请求 | Loop 创建逻辑需求，Runtime 路由，不绕过 Tools 再准入 |
| WaitingPoint | 一次具体挂起等待 | Runtime 原子裁决；恢复或移交创建新等待点，旧等待点失效 |
| 后台任务 | 条件能力中的父子工作 | 父 Run 终态不自动表示后台任务结束 |

对象基数固定为：

```text
AgentRuntime
  └─ 0..n 个运行实例

Session
  ├─ 0..n 个 Run
  └─ 0..n 条 Fact

Run
  ├─ 1..n 个 Turn（默认 1；多个 Turn 必须由显式续跑或合并策略形成）
  ├─ 0..n 次 RunExecution
  └─ 0..n 个 Interaction

Turn
  └─ 1..n 个 Step
       ├─ 1..n 个 ModelAttempt
       └─ 0..n 个 ToolCall
            └─ 0..n 个 ToolAttempt
```

控制命令、查询和订阅不自动创建 Run/Turn。排队时可预留 RunId，但只有开始处理输入才创建 Turn。工具权限拒绝先形成有来源的工具结果，不自动等于整个 Run 被拒绝。

## 问题与需求追踪

| 设计决策 | 解决的问题和不变量 | 覆盖需求 | 遵守的约束 | 未解决限制 |
| --- | --- | --- | --- | --- |
| D01 AgentRuntime 外观与精确实例身份 | P01、P02；I01、I02 | F01、F04、F05；N02、N04 | C01—C03、C05 | 实例与 Session 的部署基数仍按组合配置 |
| D02 CommandEnvelope 与分层结算 | P03；I03 | F02、F03；N01、N04 | C01、C04、C05 | 去重保留期和持久级别待部署确认 |
| D03 Run/RunExecution 和统一终态 | P01、P07；I01、I07 | F04、F05、F12；N03、N04 | C01、C02 | 哪些清理先于终态由关闭和 Loop 契约共同固定 |
| D04 分层查询和事件观察面 | P04；I04、I13 | F05—F07、F21；N04、N05 | C01、C04、C05 | 各观察面的持久与重放能力分别配置 |
| D05 同 Session 原子准入和写权 | P05；I05 | F08；N01、N02 | C01—C03 | 最小实现单活动，不推出跨 Session 公平 |
| D06 条件跨 Session 调度和有界资源 | P06；I06 | F09、F10；N05、N06、N09 | C01、C03 | 公平算法、容量和配额需按负载确认 |
| D07 通过 Loop 固定能力组合 | P02；I02 | F11；N01、N02、N08 | C01—C03 | Runtime 不直接获得 Context/Tools 富类型 |
| D08 分阶段取消和超时 | P08；I08 | F13、F14、F17；N02、N03 | C01、C04 | 强制中止和宽限由部署及执行器能力决定 |
| D09 分阶段关闭和精确注销 | P09；I09 | F01、F15；N03、N05 | C01—C04 | 进程强制退出属于接入宿主 |
| D10 分类型恢复 | P10；I10 | F16、F20；N02、N07 | C01—C03 | 外部效果和跨进程崩溃矩阵未验证 |
| D11 等待点一次裁决和输入边界 | P11、P12；I11、I12 | F18、F19；N01、N02、N08 | C01、C04、C05 | 无人值守和迟到回复策略按类型配置 |
| D12 条件后台任务 | P13；I01、I07、I10 | F20；N02、N03、N07 | C01—C03 | 不承诺分布式子任务或远程进程恢复 |
| D13 启动校验和组合根清理 | P02、P09；I02、I09 | F01、F11、F15；N03、N08 | C01—C04 | 动态插件和热更新不在范围 |
| D14 分层测量和评价 | P14；I13、I14 | F21；N04、N05、N09、N10 | C01—C05 | 所有阈值为候选，当前无实测 |

P01—P14、I01—I14、C01—C05、F01—F21、N01—N10 均有承接。跨 Session 调度、Run 超时、持久恢复和后台任务为条件能力；未选择时不开放对应入口，选择后相应语义不可省略。

### U-D/U-I 对齐

| 共同决策或不变量 | Runtime 承接方式 |
| --- | --- |
| U-D01、U-I01/U-I02 | Core 的 InstanceRef 区分世代，RunId 保持逻辑身份，RunExecution 关联当前实例 |
| U-D02、U-I03 | 每个 Attempt 使用 Loop 提供的不可变 PreparedContext、ContextRevision 和 ToolDeclarationSnapshot 摘要 |
| U-D03、U-I04/U-I05 | Runtime 不重建事实、Context 或 Provider 请求；通过 Session 和 Loop 查询分层状态 |
| U-D04、U-I06 | 命令四阶段、Run 终态、idle、后台、事实、事件和资源分别公开 |
| U-D05 | 前端只依赖 AgentRuntime；Runtime 只直接依赖 Core、Loop、Session |
| U-D06 | 工具准备、准入、许可、执行和结算由 Loop/Tools 完成，Runtime 不直接 dispatch |
| U-D07、U-I09 | Tools 提需求、Loop 建交互、Runtime 登记并唯一裁决、Tools 再准入 |
| U-D08、U-I10/U-I11 | 取消先停止扩张，再协作停稳、必要强制、逻辑结算和资源清理 |
| U-D09、U-I12/U-I13 | 冷恢复、可写恢复、显式续跑、挂起移交和持久执行恢复分开；未知副作用不盲重试 |
| U-D10 | 不另建 Runtime 同义身份层；CommandId 和 Runtime 状态留在 Runtime |
| U-D11、U-I07/U-I08 | 同 Session 原子准入与写权由 Runtime/Loop/Session 协作，不承诺全局公平 |
| U-I14 | 命令和事件分别有界，背压、合并和丢弃不改变结果归属 |
| U-D12、U-I15 | 先验证正确性和清理，再比较公平、效率和任务效用 |

## 方案

### 总体结构与依赖

```text
CLI / 未来 Server
  └─ AgentRuntime
       ├─ InstanceRegistry / CommandAdmission / EventRouter
       ├─ InteractionRouter / Scheduler / RecoveryCoordinator
       ├─ AgentLoop
       │    ├─ Context → Session + Tools + Model 能力
       │    ├─ Model
       │    ├─ Tools
       │    └─ Session
       └─ SessionService

Composition Root
  └─ 选择 Provider → 构造能力 → 组装 Loop/Session/Runtime
       → 启动校验 → 发布 Runtime → 停止接纳 → 按依赖反序清理
```

Runtime 不直接依赖 Context、Tools 或 Model。Composition Root 把已组装的 AgentLoop 和 SessionService 注入 Runtime。Context、Tools、Model 及其 Provider 由 Loop 的组合使用；Runtime 只接收类型化执行结果、公共事件和错误。

### 类型归属

| Crate | 放置内容 | 不放置内容 |
| --- | --- | --- |
| `agent-core` | 跨组件共享的 SessionId、InstanceRef、RunId、RunExecutionId、TurnId、StepId、ModelAttemptId、ToolAttemptId、ToolCallId、InteractionId、WaitingPointId、基础消息词汇和取消原语 | Command 状态机、Runtime 策略、Loop 算法或外部协议 |
| `agent-loop` | StartTurnRequest、LoopRunHandle、执行结果、Loop 公共事件、恢复和取消契约 | 实例注册、前端订阅和命令去重 |
| `agent-session` | 输入幂等准入、事实、写权、HistoryProjectionInput 和恢复边界 | Runtime 命令状态机 |
| `agent-runtime` | AgentRuntime、CommandEnvelope、Run/RunExecution 投影、实例注册、调度、交互路由、事件、恢复协调和关闭报告 | Context/Tools/Model 具体类型与算法 |
| `agent-cli` / 未来 Server | 外部输入输出转换、部署配置和进程退出 | 可复用核心规则 |

## 公共契约

以下签名全部待确认，只表达服务边界，不要求逐字采用。

### AgentRuntime

```rust
// 待确认
pub trait AgentRuntime {
    async fn create_instance(
        &self,
        request: CreateInstance,
    ) -> Result<InstanceRef, InstanceError>;

    async fn replace_instance(
        &self,
        request: ReplaceInstance,
    ) -> Result<InstanceRef, InstanceError>;

    async fn recover(
        &self,
        request: RecoveryRequest,
    ) -> Result<RecoveryOutcome, RecoveryError>;

    async fn submit(
        &self,
        command: CommandEnvelope,
    ) -> Result<Submission, SubmitError>;

    async fn query(
        &self,
        query: RuntimeQuery,
    ) -> Result<RuntimeView, QueryError>;

    async fn subscribe(
        &self,
        request: SubscribeRequest,
    ) -> Result<EventSubscription, SubscribeError>;

    async fn close_instance(
        &self,
        target: InstanceRef,
        options: CloseOptions,
    ) -> Result<CloseReport, CloseError>;

    async fn shutdown(
        &self,
        options: ShutdownOptions,
    ) -> Result<ShutdownReport, ShutdownError>;
}
```

`create_instance` 返回精确 InstanceRef；同 ID 活实例未声明替换时冲突。创建失败回滚本次已创建资源。`replace_instance` 先停止旧实例接纳并处理写权和活动执行，再发布新世代；旧实例的迟到清理只作用于旧 InstanceRef。

普通查询不取得拆除所有权。实例注销、资源释放和后台结束分别报告。

### 命令与提交

```rust
// 待确认
pub struct CommandEnvelope {
    pub command_id: CommandId,
    pub deduplication: DeduplicationScope,
    pub target: CommandTarget,
    pub expected_instance: Option<InstanceRef>,
    pub payload: CommandPayload,
}

pub enum CommandPayload {
    StartInput(InputPayload),
    Steer { run_id: RunId, turn_id: TurnId, input: InputPayload },
    AnswerInteraction { waiting_point: WaitingPointId, verdict: InteractionVerdict },
    Supplement { waiting_point: WaitingPointId, input: InputPayload },
    Cancel(CancelRequest),
}

pub struct Submission {
    pub command_id: CommandId,
    pub receipt: CommandReceipt,
    pub admission: AdmissionResult,
    pub run: Option<RunId>,
}
```

CommandId 去重作用于声明的目标和保留范围，不能只在当前待处理队列查重。首次、同内容重复、同 ID 不同内容、未知目标和跨目标提交分别返回。重复返回原接收或结算关联，不新增执行；冲突不猜测合并。

命令分别观察：

```text
Received → Admitted(Start | Steer | Queue | DurableWait) → Started
         → Settled(Completed | Failed | Cancelled | Limited | WaitingPersisted)
任一执行前阶段可以 Rejected(reason)
```

`Suspended` 是稳定非终态的等待结果，不是 Run 终态；命令的 `WaitingPersisted` 只表示本次前台等待或命令阶段结束，并把 Run 留在 `Suspended`，不改变 Run 终态。命令已接收不等于已开始，调用方停止等待不自动撤销命令。拒绝不得启动模型、工具或业务历史写入，但可保留命令审计。

新输入默认形成一个 Run 和一个 Turn。steer 指向 RunId+TurnId，在下一次请求准备边界生效，不默认新建 Turn。follow-up 或排队输入只有在显式启动时才创建 Turn。控制命令不创建 Run/Turn。

### Run、执行关联和终态

```rust
// 待确认
pub enum RunTerminal {
    Completed,
    Failed,
    Cancelled,
    Limited,
}

pub enum RunPhase {
    Pending,
    Running,
    WaitingForInteraction,
    Suspended,
    Finalizing,
    Terminal(RunTerminal),
}

pub struct RunExecutionRef {
    pub id: RunExecutionId,
    pub instance: InstanceRef,
}

pub struct RunView {
    pub run_id: RunId,
    pub session_id: SessionId,
    pub phase: RunPhase,
    pub current_execution: Option<RunExecutionRef>,
    pub terminal_reason: Option<TerminalReason>,
    pub persistence: PersistenceStatus,
    pub resources: ResourceStatus,
    pub background: Option<BackgroundSummary>,
}
```

RunTerminal 只包含 Completed、Failed、Cancelled、Limited。超时是 TerminalReason 和触发路径，不是第五种终态。Suspended 可以续跑或移交，不进入 Terminal。

Run 的逻辑终态在声明作用域内唯一。显式续跑、挂起移交和持久执行恢复沿用 RunId，新增 RunExecution 和当前 InstanceRef；旧 RunExecution 的迟到事件不能结算新执行。Run 终态、实例 idle、后台结束、事实持久化、事件流结束和资源释放分别可见。

### 原子准入与调度

```text
submit StartInput
  → 校验实例接纳状态和命令去重
  → 原子占用 Session 活动槽或选择 steer/queue/reject
  → Session 幂等准入输入并取得写权
  → 创建 Run 身份和 RunExecution
  → 启动 Loop
```

Session 输入准入失败时释放本次占槽，不把拒绝输入写成已接收业务输入。Loop 启动失败保留“准入成功、执行失败”，不能回退成从未准入。准备阶段即占槽，避免同 tick 双启动。

恢复和实例替换使用同一活动槽与写所有权协调，不能绕过常规入口形成第二个写者。同 Session 原子性不等于跨 Session 公平。最小实现每 Session 单活动、跨 Session 独立推进；条件调度扩展才引入有界全局并发、队列、配额和公平策略。

命令队列、活动实例、后台任务和事件积压分别有界。达到容量时返回等待、背压、拒绝或降级结果，不用无界队列隐藏过载。可运行、等待外部输入和资源不足分别记录。

### 查询与订阅

```rust
// 待确认
pub enum RuntimeQuery {
    Command(CommandId),
    Run(RunId),
    Instance(InstanceRef),
    Session(SessionId),
    Background { session: SessionId },
}

pub enum RuntimeView {
    Command(CommandView),
    Run(RunView),
    Instance(InstanceView),
    Session(SessionSnapshotRef),
    Background(BackgroundView),
}
```

查询结果标明实时内存视图、可合并快照或 Session 持久读取，不能用一个状态回答所有层。实例 idle 不表示后台结束；Run 终态不表示写句柄已 drain；持久化成功不表示所有订阅者已处理。

事件分为：

| 观察面 | 顺序和交付语义 | 主要用途 |
| --- | --- | --- |
| Session 持久事实 | 以 Session 的 FactSeq 和活动路径为准 | 恢复、审计和权威历史 |
| Runtime 实时通知 | 在声明的实例或订阅范围内排序，可有重复、断开和迟到 | 低延迟状态变化 |
| 可合并视图 | 只承诺某一水位的最新快照，可省略中间版本 | 状态展示和慢消费者 |
| 遥测 | 可采样、缓冲和丢失，标明缺口 | 测量和诊断 |

每个事件使用独立 EventId，关联 CommandId、RunId、SessionId 或 InstanceRef 不能代替 EventId。局部序号不扩展为跨进程或跨恢复全序。订阅起点、重放、背压、合并、丢弃、断开和结束分别公开；发布成功不等于消费者已处理。

### 审批与补充输入

工具审批路径固定为：

```text
Tools.evaluate_admission → NeedInteraction
  → Loop 创建 Interaction + WaitingPoint，并发布公共事件
  → Runtime 先登记 WaitingPoint 与 Session/Run/ToolCall/InstanceRef 的关系
  → Runtime 再向接入端公开
  → 接入端 submit AnswerInteraction
  → Runtime 原子 Open → Settled(verdict)
  → Runtime → Loop.apply_interaction_verdict(InteractionResolution)
  → Tools.resume_admission(checkpoint, verdict)
  → Tools 重新校验和准入，成功后才可 begin_execution
```

没有 `AnswerAccepted` 中间等待状态。相同等待点的同内容重复回复返回原结算，不同内容返回冲突；未知、过期、取消或旧 InstanceRef 回复失效。每个 ToolCall 和 WaitingPoint 最多一次有效逻辑结算。

Runtime 的批准不等于工具已准入，更不能绕过 Tools 直接执行。无人值守且没有审批通道时按部署策略拒绝或明确持久等待，不默认允许。Tools 主干可以表达审批需求并失败关闭，端到端 UI 和持久等待属于条件部署能力。

补充输入区分已接收、已排队、已注入和已形成后续命令。steer 在当前 Turn 的下一准备边界生效，不改写已发送请求。旧等待点的迟到回复按类型失效或形成新的持久输入，不能假装恢复原等待。

### 取消与超时

```text
CancelRequested
  → 停止新 ModelAttempt、ToolAttempt、自动重试和新交互
  → 按声明保留或清除排队输入
  → 传播到当前 Model、Tools、Interaction 和后台工作
  → 协作停稳
  → 必要时按部署策略请求强制中止
  → 形成逻辑终态
  → 分别观察事实收尾、idle 和资源释放
```

取消请求、停止扩张、协作停稳、强制中止、逻辑终态和资源清理分别表达。abort 或 signal 不是已经停止；执行器不响应时保持未完成可见。已可能产生外部副作用但结果未知的工作不得按未开始直接重试，取消也不回滚外部效果。

Run 时限、交互等待和关闭期限分别定义起止点、暂停和累计规则。到期可以触发拒绝、取消、降级或强制路径，但保留 DeadlineExceeded 等原因。前台等待到期可以只结束前台等待，不自动取消整个 Run。

### 恢复

```rust
// 待确认
pub enum RecoveryMode {
    ColdReadOnly,
    ColdWritable,
    ResumeRun { run_id: RunId },
    TransferSuspended { run_id: RunId },
    DurableExecution { run_id: RunId },
}
```

- 冷只读恢复只加载事实和视图，不自动复活模型任务、工具进程或后台任务。
- 可写冷恢复取得 Session 写权，但是否续跑仍需显式命令。
- 显式续跑保留 RunId，新增 RunExecution，形成新的 Turn 或当前 Turn 边界由已确认续跑策略决定。
- 挂起移交使旧等待点失效，创建新等待点和 RunExecution。
- 持久执行恢复核对命令认领、工具开始检查点、未知外部效果、交互和后台任务，再决定可恢复、需修复或失败。

恢复不能由事实缺口推断工具未开始。已 dispatch 或存在执行迹象而结果未知时保持 OutcomeKnowledge::Unknown，先查询、对账或人工处理；没有部署认可的幂等或去重证据不得重试。活写者冲突明确拒绝，旧资源不得服务新实例。

### 关闭

关闭按共同基准分阶段：

1. Runtime 进入 Draining，停止接纳新命令和新实例替换，记录已在途工作。
2. 按取消或正常等待策略停止 Run 扩张，处理当前、排队、交互和后台工作。
3. Loop 停止新写入，结算或明确挂起执行，释放模型、工具句柄和订阅。
4. Session 处理在途写入、持久屏障和写权释放；内存接受不等于持久成功。
5. Composition Root 按依赖反序清理具体执行器、Provider 和共享资源。
6. Runtime 只注销精确 InstanceRef；超时、失败或状态未知项保留注册和可查询状态，不冒充已清理。

聚合清理错误但继续后续清理。普通关闭、实例替换、Runtime shutdown 和接入宿主强制退出分别处理，核心不调用 `process::exit()`。

### 条件后台任务

后台任务扩展关联父 Session/Run、TaskId 和 TaskRunId，公开父 Run 终态、实例 idle 与后台结束的关系。取消可以选择级联或显式保留，但必须记录所有者。关闭和恢复分别处理旧任务和迟到通知；同 TaskId 的旧 TaskRun 不能复活旧进程任务。

本专题不实现完整分布式编排、具体工具进程管理或远程任务恢复。

## 备选方案与取舍

| 方案 | 选择结果 | 理由 | 代价 |
| --- | --- | --- | --- |
| Session、实例和 Run 共用 ID 或分层身份 | 选择 SessionId、InstanceRef、RunId、RunExecution 分层 | 防止恢复、替换和结果错关联 | 调用方需管理更多关联字段 |
| Command 等于 Run 或独立命令模型 | 选择独立 Command 和 Run | 支持拒绝、steer、控制、去重和多次执行 | 需要两层状态及关联 |
| Suspended 作为终态或稳定非终态 | 选择非终态 | 支持续跑和移交，避免终态后重开 | 查询需区分等待和最终结果 |
| 超时作为终态或原因 | 选择现有四类终态加 TerminalReason | 保留取消路径和首因，不混合结果类别 | 原因枚举需版本化 |
| 续跑新建 Run 或保留 RunId | 选择保留 RunId，新增 RunExecution | 保持逻辑工作和实际执行可分别追踪 | 查询和事件必须关联执行世代 |
| Runtime 直接组合全部能力或经 Loop | 选择直接依赖 Loop/Session，间接使用其他能力 | 遵守白名单，避免重写 Loop | Runtime 不能直接暴露 Context/Tools 富类型 |
| 接受后直接启动或先原子占槽和 Session 准入 | 选择占槽、幂等准入、再启动 | 消除同 tick 双启动和拒绝后副作用 | 启动路径增加协调 |
| 单 Session 串行推出全局公平或独立调度 | 选择独立条件调度策略 | 避免错误公平承诺 | 多运行需要额外评价 |
| 所有事件统一可靠流或分观察面 | 选择事实、实时、合并视图和遥测分层 | 匹配不同顺序和背压需求 | 消费者需选择正确契约 |
| Runtime 或 Tools 各自裁决审批 | 选择 Loop 建等待、Runtime 唯一裁决、Tools 再准入 | 避免双重状态机和权限绕过 | 需要显式回复路由 |
| abort 即停止或分阶段取消 | 选择停止扩张、协作、强制、结算和清理分阶段 | 防止虚假停止和资源释放 | 状态和验证矩阵增加 |
| 超时注销或保留未完成项 | 选择精确注销并保留失败/超时项 | 避免旧资源误清和新实例冲突 | 注册项需持续跟踪 |
| 未知工具结果直接重试或证据约束恢复 | 选择 Unknown 和禁止盲重试 | 避免重复副作用 | 需要查询、对账和人工分支 |

## 安全、成本与兼容性

### 安全与数据边界

- 接入端认证和授权由未来 Server 负责，Runtime 仍核对目标、世代、等待点和命令作用域。
- 审批决定只结算指定等待点，不扩大工具权限；无人值守不等于允许。
- 取消、关闭和恢复不声称撤销外部副作用；未知状态必须可见。
- 命令和事件可能含敏感输入与工具结果，查询、订阅、持久和遥测分别执行可见性策略。

### 成本与资源

身份关联、事件轨迹、持久检查和恢复记录增加内存、存储和时延成本。命令、事件、后台和实例容量独立设置，不用无界积压换低时延。测量本身的开销单独记录。当前没有容量、吞吐或时延实测。

### 兼容性

Runtime 领域对象和错误不直接作为外部协议。未来 Server 负责 DTO、版本、认证和断线重连。恢复记录、命令和等待点携带格式版本；旧格式和不完整检查点采用明确迁移、回退或失败。多接入端复用相同核心终态和清理语义，不要求不同语言错误类型一致。

## 最小主干与条件扩展

最小主干包含：

- 单进程、单 Runtime、每 Session 单活动实例；
- 一次新输入一个 Run/Turn，无多 Turn 合并；
- 内存 Session、直接 Loop 调用、可控 Model/Tools 替身；
- 命令去重、四阶段、Run 四类终态和 TerminalReason；
- 有界命令和事件队列，分层查询、实时通知和可合并视图；
- steer 在当前 Turn 下一准备边界生效；
- Tools 审批需求失败关闭；没有端到端审批通道时明确拒绝或持久等待；
- 协作取消、迟到失效、精确实例清理和无盲重试；
- 不启用跨 Session 公平调度、自动 Run 超时、持久执行恢复或后台任务。

条件扩展分别增加跨 Session 调度、持久命令与恢复、端到端审批、挂起移交、后台任务和强制中止。每个扩展独立声明资源、失效和验证范围。

## 验证方案

### 测量点与评价状态

E01—E10 和 M01—M31 沿用已确认调研，本节将其绑定到 Runtime 设计测量点。所有阈值仍是候选规则，当前没有实测。

| 测量点 | 必留数据 | 主要指标 |
| --- | --- | --- |
| 命令接收、准入、开始、结算 | CommandId、目标、去重、RunId、拒绝原因和各阶段时点 | M01—M03、M10、M13 |
| Run 与实例状态变化 | RunExecution、InstanceRef、终态、首因、idle、事实和资源状态 | M02、M07—M09、M14—M16 |
| 事件发布和订阅 | EventId、观察面、序号范围、订阅起点、合并/丢弃/重复和缺口 | M04—M06 |
| 同/跨 Session 调度 | 活动槽、写权、可运行区间、选择原因、服务量、配额和积压 | M08、M10—M13 |
| 取消、超时和关闭 | 请求、停止扩张、信号、执行返回、终态、清理和资源清单 | M14—M19 |
| 恢复 | 恢复类型、检查点、命令认领、等待、外部效果和新旧执行关联 | M20—M22 |
| 交互 | InteractionId、WaitingPointId、ToolCallId、InstanceRef、裁决和生效时点 | M23—M25 |
| 效率与测量 | 直接 Loop 基线、Runtime 路径、资源探针、持久/观察范围和插桩配置 | M26—M28 |
| 下游任务 | 同任务、模型、工具、预算、直接 Loop/Runtime 组合和完整失败记录 | M29—M31 |

### 效果维度与判定重点

| 编号 | 效果维度 | 设计验证要区分的好坏表现 |
| --- | --- | --- |
| E01 | 命令结算 | 每条已接收命令可解释拒绝或唯一结算，四阶段可追踪 |
| E02 | 事件观察 | 各观察面按契约保持关联、顺序、重放和背压，缺失可检测 |
| E03 | 运行隔离 | Session、Run、实例和等待点不串线，旧工作和迟到结果失效 |
| E04 | 调度公平 | 同资格可运行工作的等待、服务和积压可解释，不无说明饥饿 |
| E05 | 取消与终态 | 取消、超时、失败和完成分类，当前和排队工作可解释 |
| E06 | 资源清理 | 无未说明任务、等待者、写句柄或注册项，失败可继续追踪 |
| E07 | 恢复一致性 | 事实、命令、等待和执行符合恢复类型，未知效果不误置成功 |
| E08 | 交互路由 | 审批和输入准确路由，等待点只结算一次，迟到回复不错入新运行 |
| E09 | 资源效率 | 通过正确性和清理门槛后，Runtime 附加时延和资源可比较 |
| E10 | 任务效用 | 控制混杂因素后报告配对成功、严重失败、接管和波动 |

### 指标固定方式

| 编号 | 计算方法 | 候选判定与限定 |
| --- | --- | --- |
| M01 命令可解释结算率 | 有明确拒绝或唯一终态的命令数 ÷ 已接收命令数 | 候选 100%；无结果逐条列出 |
| M02 重复逻辑终态数 | 同命令或 Run 超过一个逻辑终态的额外终态计数 | 候选 0；正常重放单独标记 |
| M03 拒绝命令执行副作用数 | 拒绝后模型请求、工具执行、历史写入或设置变化逐类计数 | 各类候选 0；接收审计不算业务副作用 |
| M04 事件丢失率 | （应到事件数−唯一收到数）÷应到事件数 | 仅对承诺无丢失层候选 0；合并/遥测按各自契约 |
| M05 事件重复率 | （总收到数−唯一逻辑事件数）÷唯一逻辑事件数 | 声明去重层候选 0；允许重复层报告去重结果 |
| M06 事件错序对数 | 在声明顺序范围内枚举逆序对 | 承诺顺序层候选 0；不跨层混算 |
| M07 跨运行错关联事件数 | 命令、事件、审批或结果关联到错误对象的数量 | 候选 0；同 Session 错 Run 与跨 Session 分列 |
| M08 同 Session 活动槽违规数 | 准备、执行或收尾出现未声明重叠的事件数 | 候选 0；steer 和声明收尾不误判 |
| M09 旧实例迟到效果数 | 失效旧工作对新实例、新 Run 或当前事实的非预期效果计数 | 候选 0；不可撤销外部效果另记风险 |
| M10 命令准入等待时延 | 准入、排队或拒绝时点减接收时点 | 同负载基线比较分布；不等同全部执行等待 |
| M11 可运行未调度最长时延 | 可运行开始至首次执行的最长区间；结束仍未执行记右删失 | 阈值执行前确认；等待外部输入不算可运行 |
| M12 Session 服务份额公平指数 | 对同资格 Session 服务量计算 Jain 指数 | 与 M11 联合；高指数不证明无饥饿 |
| M13 待处理命令积压峰值 | 已接收未终态命令数按队列和 Session 取最大值 | 超容量必须触发公开行为；无界队列不能判健康 |
| M14 取消到终态时延 | 请求、信号、执行返回、清理和终态各阶段分别相减 | 清理和结算后比较；逾期不计成功时延 |
| M15 取消后未结算工作数 | 当前、排队、审批、输入和后台工作逾期未解释项计数 | 候选 0；明确持久保留项需所有者和状态 |
| M16 超时分支误分类数 | 超时、主动取消、失败和完成被错误归类的数量 | 候选 0；超时触发取消保留首因 |
| M17 关闭后残留资源数 | 按任务、等待者、监听、进程、写句柄和注册项清单计数 | 正常关闭候选 0；失败项持续跟踪 |
| M18 清理完成时延 | 关闭开始至全部释放或明确无法清理的时间 | 成功、失败和超时分别汇总 |
| M19 清理失败可见率 | 有错误、所有者和后续状态的失败数 ÷ 独立发现失败数 | 候选 100%；聚合错误不得吞掉单项 |
| M20 恢复事实一致率 | 符合规范化等价的恢复样本数 ÷ 有效恢复样本数 | 候选 100%；损坏或不兼容不能跳过后算成功 |
| M21 非预期重复外部效果数 | 恢复或重试造成不可安全重放效果再次发生的数量 | 候选 0；不宣称通用 exactly-once |
| M22 恢复后待处理状态错误数 | 排队、认领、审批、输入和后台被错误复活、遗漏或重复的数量 | 候选 0；按设计不恢复的资源显式标记 |
| M23 交互错路由数 | 决定或输入关联到错误 Session、Run、调用或等待点的数量 | 候选 0；未知目标拒绝或记录 |
| M24 重复或迟到决定生效数 | 等待点结算、过期或取消后再次改变执行的数量 | 候选 0；重复返回原结果不算再次生效 |
| M25 交互等待与输入生效时延 | 有效决定减请求、声明边界生效减接收分别计算 | 正确路由后比较；人工思考时间单列 |
| M26 Runtime 附加墙钟时延 | 候选 Runtime 路径减同轨迹直接 Loop 基线 | 通过正确性和清理后比较；新增工作另作成本 |
| M27 Runtime 附加资源峰值 | 候选与基线内存、句柄、任务和持久字节分别作配对差 | 同时报告积压和残留，不合成总分 |
| M28 测量附加开销率 | （开启测量成本−未开启成本）÷未开启成本 | 时延、CPU、内存分别计算；插桩不冒称生产性能 |
| M29 配对任务成功率差 | （候选成功配对数−基线成功配对数）÷有效配对数 | 控制混杂并通过正确性门槛后才解释 |
| M30 严重任务失败率 | 含严重失败任务数 ÷ 有效任务数 | 关键任务候选 0；不被成功率抵消 |
| M31 非计划人工接管率 | 发生非计划接管任务数 ÷ 有效任务数 | 与基线比较；事先约定审批不计入 |

比例分母为零记“不适用”，缺分子、分母、时钟或资源数据记“缺失/测量失败”，右删失单列。样本量、重复次数、公平目标和效率阈值在验证前固定，结果后修订保留原版本和原结果。

### 评价对象、基线和验证场景

| 评价对象 | 基线与样本 | 必须覆盖的失效 |
| --- | --- | --- |
| 命令、事件和交互轨迹 | 直接 Loop 加最小 Session 包装；可控模型、工具和稳定 ID | 重复提交、拒绝、慢消费者、并发决定、错路由和迟到输入 |
| 同/跨 Session 调度 | 单活动无全局调度、无排队直接运行或另一明确策略 | 同 tick 双启动、长短任务、持续输入、满队列和饥饿 |
| 取消、超时、关闭和资源 | 仅 abort 无屏障路径与完整协作清理路径对照 | 忽略 signal 的工具、审批等待、清理失败、关闭超时和旧实例迟到 |
| 恢复和故障注入 | 只读历史恢复与显式持久恢复分别对照 | 准备、模型、工具、部分输出、终态和等待点中断，未知外部效果 |
| 下游任务 | 同任务、模型、工具和预算的直接 Loop/Runtime 配对 | 严重失败、缺失配对、非计划接管和结果波动 |

判定顺序固定为：测量有效性 → 命令、事件、隔离、取消、清理、恢复和交互正确性 → 调度公平 → 资源效率 → 下游效用。错路由、拒绝后副作用、重复终态、非预期外部效果和未说明残留均停止效率结论。不合成单一总分。

当前不编写或执行这些验证。真实模型、付费评审、第三方构建或额外工具安装需要另行说明和确认。

## 实施范围

设计确认后才可实施：

1. 在 Core 固定必要共享 ID、InstanceRef 和取消词汇，在 Loop/Session 固定最小交界。
2. 在 Runtime 实现实例注册、CommandEnvelope、原子占槽、Run/RunExecution、四类终态和内存查询。
3. 接通 Loop 启动、事件摘要、取消和结果，不直接依赖 Context/Tools/Model。
4. 实现有界命令/事件观察、分层订阅和精确关闭。
5. 实现 Loop/Runtime/Tools 审批交界和 steer 边界。
6. 分别设计、实现和验证跨 Session 调度、持久恢复、后台任务和强制中止。

长期代码直接在目标 Crate 演进，不创建实验迁移路径或空 Crate。本轮不修改 Rust。

## 未决事项

1. AgentRuntime 是否采用静态泛型、`BoxFuture` 或其他对象安全形式，以及订阅流的具体 Rust 类型。
2. CommandId 去重作用域、保留期、持久级别和同 ID 不同内容的冲突协议。
3. RunExecution、Turn 和显式续跑的精确关系，以及 follow-up 合并策略。
4. 哪些事实收尾必须先于 Run Finalizing/Terminal，哪些资源可以在终态后继续清理。
5. 各事件观察面的可靠性、顺序、容量、重放和断开策略。
6. 跨 Session 调度算法、配额、公平目标和部署容量。
7. 无人值守审批、持久等待、补充输入迟到后形成新输入的规则。
8. Run、交互和关闭超时的具体起止点、宽限和强制中止能力。
9. 持久恢复检查点、工具开始屏障、后台任务恢复和格式迁移协议。
10. 评价样本量、重复次数、公平与效率阈值；真实模型和付费评测需另行确认。
11. 是否在 ADR-0002/0003 补充“RunExecution 分离”和“Runtime 经 Loop 完成审批”的共同决策；不改变现有依赖方向。
