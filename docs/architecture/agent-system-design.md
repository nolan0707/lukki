# Agent 统一领域模型与组件协作设计

## 基本信息

- 日期：2026-12-11
- 状态：候选设计，尚未获得用户设计确认。
- 适用专题：AGENT-001（Loop）、AGENT-002（Session）、AGENT-003（Tools）、AGENT-004（Context）、AGENT-005（Runtime）。
- 设计输入：五个专题已经用户确认的调研正文，以及[初始工作架构](overview.md)、[ADR-0002](adr/0002-cordis-inspired-interaction.md)和[ADR-0003](adr/0003-multi-surface-host.md)。

本文固定跨组件共享的领域语义、所有权和协作顺序。各组件的 `02-design.md` 负责自己的服务契约、内部状态机、需求追踪和验证方案。两者冲突时不能各自漂移：先记录冲突，修订本文件及受影响的组件设计，再提交用户审查。

本轮不设计具体模型供应商、存储产品、工具权限产品或外部传输协议，不编写实现和验证代码。文中的 Rust 风格名称用于说明契约，不表示这些 API 已经存在。

## 设计目标与非目标

### 目标

1. 五个组件使用同一套对象身份、层级和生命周期语义。
2. 每个可观察结果都有明确所有者，不用某一个返回值替代其他层的状态。
3. Runtime 只依赖其他组件的公共契约，不依赖 Context、Tools 或 Model 的内部实现。
4. 启动 Run、工具执行、审批、补充输入、取消、恢复和关闭可以用同一套模型表达。
5. 最小内存实现与持久恢复、多 Session 调度、长任务等条件能力分层，避免把条件能力变成所有实现的前置成本。

### 非目标

- 不把任一调研项目的类图或模块名直接移植为本项目架构。
- 不承诺副作用恰好执行一次、事件恰好投递一次或所有资源都能被强制释放。
- 不确定未经测量的容量、时延、吞吐、token 估算误差或效果阈值。
- 不展开 CLI、HTTP、SSE、WebSocket、认证授权、多租户和客户端 SDK。
- 不为 Model 新建独立设计专题；这里只保留 Loop 和 Context 所需的最小模型契约。

## 核心设计决策

| 编号 | 决策 | 直接回答的问题 | 主要取舍 |
| --- | --- | --- | --- |
| U-D01 | 分离 Session 逻辑身份、运行实例身份和实例世代 | 同一会话重开或替换后，旧句柄和迟到结果如何失效 | 多一层身份核对，换取可诊断的替换与恢复语义 |
| U-D02 | 分离 Command、Run、RunExecution、Turn、Step、ModelAttempt、ToolCall 和 ToolAttempt | 输入、逻辑工作、实际执行、模型重试和工具重试如何关联而不互相冒充 | 保留必要标识，不为每次重试复制逻辑工作或历史 |
| U-D03 | Session 拥有持久事实，Context 拥有请求投影，Loop 拥有推进决策 | 谁有权改历史，谁决定下一次模型请求 | 避免 Context 成为第二份历史，也避免 Session 反向控制 Loop |
| U-D04 | 命令阶段、Run 终态、持久化、idle、后台任务和资源释放分别观察 | 调用方何时可以重试、续跑或释放资源 | 查询和事件字段更多，但不制造虚假的单一“完成” |
| U-D05 | Runtime 经 Loop 的句柄、事件和交互回复组合 Context/Tools | 现有依赖白名单下怎样提供完整 Agent 能力 | Runtime 不需要直接依赖 Context/Tools；Loop 必须提供足够的类型化交界 |
| U-D06 | Tools 分阶段完成接收、校验、准入和执行，审批不是一次工具调用内部的隐式阻塞 | 审批等待时谁拥有等待点，取消怎样穿过各层 | 增加显式准备和准入结果，换取暂停、恢复和单次结算能力 |
| U-D07 | Runtime 原子裁决交互等待点的有效决定，Loop 消费裁决结果，Tools 再确认执行准入 | 审批、取消和迟到回复竞争时由谁结算 | Runtime 不直接放行工具，Loop 不另建一套相互竞争的审批终态 |
| U-D08 | 取消先停止扩张，再结算已接纳工作，最后按层次观察终态和资源状态 | 取消信号返回是否等于已经停止 | 不承诺所有第三方执行器响应取消，也不撤销已发生副作用 |
| U-D09 | 恢复按只读、可写、显式续跑、挂起移交和持久执行恢复分型 | 打开历史是否等于继续执行 | 默认不自动续跑；持久执行恢复需要额外所有权、检查点和预算 |
| U-D10 | Core 只保存实际跨组件共享的稳定标识、消息词汇和取消原语 | 公共基础 crate 应包含什么 | 富领域对象留在所属组件，避免 Core 汇集全部类型 |
| U-D11 | 最小实现采用同 Session 单活动执行，跨 Session 可并行 | 并发输入怎样不形成多写者 | 以明确的启动、注入、排队或拒绝结果代替无归属并发 |
| U-D12 | 效果评价先过正确性、安全和清理门槛，再比较成本与效率 | 候选指标怎样参与方案判断 | 关键失效单列，不被总分或低成本抵消 |

## 统一领域模型

### 标识与对象

标识在各自声明的作用域内唯一。标识的具体编码可以是新类型包装的字符串或整数，不要求统一使用 UUID，也不把数据库键、Provider 的会话标识或 Rust 对象地址当作公共身份。

| 对象 | 标识与必要关联 | 所有者 | 定义与生命周期边界 |
| --- | --- | --- | --- |
| Session | `SessionId` | Session | 稳定的逻辑会话及其事实域。关闭运行实例或替换进程不改变该身份；分支获得新的 Session 或可明确区分的历史身份 |
| 运行实例 | `InstanceId`、`InstanceGeneration` | Runtime | 某个 Session 在当前 Runtime 中的执行对象。世代用于区分替换和恢复前后的执行所有权；实例关闭不等于逻辑历史删除 |
| Command | `CommandId`、目标 `SessionId`，以及适用时的 `RunId` 或 `WaitingPointId` | Runtime | 调用方提交的输入或控制请求。接收、准入、开始和结算分别记录；重复命令不自动形成新工作 |
| Run | `RunId`、`SessionId` | Runtime 拥有逻辑身份，Loop 执行 | 调用方可以关联和等待的逻辑运行。Run 可以跨实例恢复，因此 Run 身份不永久等于某个实例 |
| RunExecution | `RunExecutionId`、`RunId`、当前 `InstanceRef` | Runtime 建立关联，Loop 执行 | Run 的一次实际执行。恢复、续跑或移交保留 RunId，新增 RunExecutionId 和当前实例世代；旧执行不能结算新执行 |
| Turn | `TurnId`、`RunId`、触发输入标识 | Loop | 一次输入处理工作单元。默认一次新输入形成一个 Run 和一个 Turn；只有明确的续跑或合并策略才让一个 Run 包含多个 Turn |
| Step | `StepId`、`TurnId` | Loop | 一次逻辑模型—工具迭代，包括一次完整模型输出及由其产生的本地工具批次。没有工具调用的最终响应也是一个 Step |
| ModelAttempt | `ModelAttemptId`、`StepId` | Loop 协调，Model 执行 | 一次实际模型请求。传输重试建立新 Attempt，但不复制用户输入、Step 或已确认工具结果 |
| ContextRevision | `ContextRevisionId`、`RunId`、`RunExecutionId`、`StepId`、`ModelAttemptId` | Context | 一次请求准备所使用的事实位置、指令、工具、模型设置和运行时值的可核对版本。普通重试可以按策略复用或重捕不同部分 |
| ToolDeclarationSnapshot | 工具快照标识及声明—执行绑定 | Tools 生成，Context 引用，Loop 使用 | 模型当时可见的声明与对应执行绑定。后续同名替换不得无标记改变旧调用含义 |
| ToolCall | `ToolCallId`、`StepId`、执行所有者 | Tools 管理执行语义，Loop 协调 | 模型或程序提出的一次逻辑调用。逻辑调用与参数、来源和执行所有者关联，不因重试或完成顺序改变身份 |
| ToolAttempt | `ToolAttemptId`、`ToolCallId` | Tools | 一次实际工具执行尝试。只有满足明确重试依据时才可新增 Attempt，原尝试事实不被改写 |
| Interaction | `InteractionId`、Session、Run 和适用时的 ToolCall | Runtime 路由，Loop 表达需求 | 一次逻辑审批或补充输入请求。恢复后仍可保留逻辑关联，但旧等待点不能继续接收回复 |
| WaitingPoint | `WaitingPointId`、`InteractionId`、当前实例身份与世代 | Runtime 裁决，Loop 等待 | 一次具体挂起等待。每个等待点只接受一个有效裁决；恢复或移交建立新的等待点，旧等待点失效 |
| Fact | Session 内部的 `FactId`、位置或父链、来源关联 | Session | 已经按 Session 契约确认的记录。通知、投影或遥测失败不回写为“事实未发生” |
| Event | `EventId`、来源序号或合并坐标、对象关联 | 产生该观察面的组件 | 某个观察面的一次通知。共享 RunId 不意味着两个事件可以合并，局部序号也不扩展为跨恢复全序 |

### 身份关系与基数

```text
AgentRuntime
  └─ 0..n 个运行实例
       └─ 每个执行实例关联 1 个 SessionId 和 1 个当前 InstanceGeneration

Session
  ├─ 0..n 个 Run（最小实现按时间串行推进）
  └─ 0..n 条 Fact

Run
  ├─ 1..n 个 Turn（默认 1 个；多个 Turn 必须由显式策略形成）
  ├─ 0..n 次 RunExecution（恢复或接管时更换实例世代）
  └─ 0..n 个 Interaction

Turn
  └─ 1..n 个 Step
       ├─ 1..n 个 ModelAttempt
       └─ 0..n 个 ToolCall
            └─ 0..n 个 ToolAttempt
```

一个输入命令可以被拒绝而不产生 Run，也可以在准入后启动新 Run、注入当前 Turn 或进入明确的后续队列。控制命令可以只作用于已有 Run 或等待点，不创建 Turn。查询和订阅不是 Run。

同 Session 单活动执行只约束逻辑写推进，不要求不同 Session 共享全局锁。只读视图不参与写者所有权竞争。跨进程接管必须由 Session 的写权协议再次保证，进程内活动槽不能替代它。

### 事实、投影与观察面

| 表示 | 权威内容 | 不得据此推断 |
| --- | --- | --- |
| 持久事实 | Session 已确认的用户输入、助手输出、工具调用和结果、工作边界、修订或恢复记录 | 已达到持久化屏障、观察者已收到或模型已经看到 |
| 活动历史 | Session 按当前活动路径和可见性规则组织的事实 | 某次模型请求实际使用的全部输入 |
| 模型可见投影 | Context 从历史、指令、工具和当前输入形成的规范输入及损失记录 | 原始事实完整复制、Provider 已接受或模型已理解 |
| Provider 请求副本 | 针对具体模型能力转换后的实际请求及必要私有字段 | 核心历史包含 Provider 私有状态，或不同 Provider 可以直接重放该副本 |
| 实时通知 | 当前订阅边界内的工作、调用、进度和交互变化 | 全部事件可靠持久化、恰好一次交付或消费者已处理 |
| 可合并视图 | 某一时刻可替换的状态快照 | 所有中间版本都已交付 |
| 遥测 | 带采样、缓冲、导出和缺失说明的测量记录 | 执行事实的唯一权威或缺失值等于零 |

文本增量默认属于观察面。只有满足 Session 明示的完整记录和提交条件后，才进入可恢复事实。工具结果成为模型可见事实、成功写入存储和成功通知界面是三件不同的事。

## 组件契约与所有权

| 组件 | 对外提供 | 接受的主要输入 | 明确不承担 |
| --- | --- | --- | --- |
| Core | 共享标识、基础消息词汇、取消原语 | 无业务流程 | 实例注册、事实存储、上下文算法、工具调度、具体错误策略 |
| Model | `ModelService` 的 Provider 中立请求、流式响应和能力查询 | 不可变模型请求、Attempt 标识、取消信号 | 决定何时调用、组装 Session 历史、执行本地工具 |
| Session | `SessionService`、读写句柄、事实追加、用途明确的视图、写权和恢复边界 | 带来源关联的事实批次、输入准入、读取和恢复请求 | 决定下一步动作、跨 Session 调度、模型或工具具体协议 |
| Context | `ContextService`、不可变 `PreparedContext`、修订与损失记录 | Session 视图、Tools 快照、Model 能力、指令和 Attempt 策略 | 改写原始事实、决定模型或工具调用时机、承载 Provider SDK 类型；Provider 请求适配位于 Model 边界 |
| Tools | 注册与能力视图、声明—执行快照、调用准备、准入、执行句柄、结果和资源状态 | 原始调用、固定快照、最终参数、审批裁决、取消信号 | Loop 的继续与终止、Runtime 的交互路由、审批界面 |
| Loop | `AgentLoop`、运行句柄、类型化 Loop 事件、交互回复入口 | 已准入工作、Session/Context/Model/Tools 契约、取消 | 实例注册、前端协议、存储算法、投影算法和具体工具 |
| Runtime | `AgentRuntime`、实例与命令、Run 查询、事件订阅、交互路由、关闭和恢复协调 | 调用方命令、Loop 和 Session 公共契约 | Loop 算法、直接工具分发、Context 组装、具体 Provider 选择 |
| Composition Root | 具体实现选择、静态组装、启动校验、反序清理 | 部署配置与 Provider | 在业务调用过程中动态查找服务或改变核心语义 |

### Core 的最小范围

首轮候选共享类型包括：

- 实际跨组件传递的 `SessionId`、`InstanceId`、`InstanceGeneration`、`InstanceRef { InstanceId, InstanceGeneration }`、`RunId`、`RunExecutionId`、`TurnId`、`StepId`、`ModelAttemptId`、`ToolCallId`、`ToolAttemptId`、`InputId`、`InteractionId`、`WaitingPointId`、`ContextRevisionId`、`RequestSnapshotId` 和 `ToolDeclarationSnapshotId` 等新类型；
- 不含执行策略的基础消息角色、内容块和调用关联词汇；
- 不暴露 Tokio 等具体运行时的取消信号及取消原因基本词汇。

`CommandId` 和 Command 状态机留在 Runtime，`FactId`、Fact 和写权留在 Session。`PreparedContext` 和损失记录属于 Context，`ToolResult` 的多视图结构属于 Tools，Run 的调度状态属于 Runtime。只有确有至少两个组件需要以相同语义传递的基础部分才进入 Core；其他组件可以把相邻组件的标识当作不透明关联值，但不能因此依赖其富领域类型。

公共签名不直接暴露具体 Provider SDK、HTTP、CLI、Tokio 任务句柄或存储驱动类型。Rust 的 Future、Stream 和 trait 对象擦除方式在实现前核对 Rust 1.100.0 与选定依赖支持；本文只固定异步和流式语义，不借伪代码预先选定第三方适配库。

## 状态与观察点

### 命令与 Run

```text
Command：Received → Admitted | Queued | Rejected
                   Admitted/Queued → Started → Settled
                   已接收但未开始 → Cancelled | Rejected（按命令类型）

Run：Pending → Running ↔ WaitingForInteraction
                   Running → Suspended → Running（仅选择挂起或移交能力后）
                   Running/Waiting/Suspended → Finalizing → Terminal
```

`Rejected` 的准入命令不得新增业务事实或启动模型、工具。输入已经由 Session 接受后才发生的执行失败，应表达为“准入成功、执行失败”，不能改写为“从未接收”。排队输入的取消保留或清除策略必须随命令结果公开。

Run 的唯一逻辑终态至少区分 `Completed`、`Failed`、`Cancelled` 和 `Limited`，另带具体原因。超时是原因和触发路径，不与取消或失败混成同一种文本。`Suspended` 是可以续跑或移交的稳定非终态，不用它同时表示“调用方已经得到最终结果”。

工具权限拒绝先形成带来源的工具结果，不直接等同于整个 Run 被拒绝。只有 Loop 的明确策略或独立的人工停止反馈才决定当前工作是否终止。

### Step 与 Attempt

```text
Step：Preparing → AwaitingModel → ProcessingResponse
        → AwaitingTools → ReadyToContinue | Finalizing
        → Closed

ModelAttempt：Prepared → Streaming → Complete
                         → RetryableFailure | Failure | Cancelled

ToolCall：Received → Validated → WaitingForAdmission → Admitted → Executing
             ├─ 执行前形成 ValidationFailure | AdmissionDenied | Cancelled
             └─ 执行后形成 Succeeded | Failed | Cancelled
                另带 OutcomeKnowledge = Known | Unknown 和 EffectKnowledge
```

逻辑结果只能结算一次。后置处理、取消竞争或迟到通知不能覆盖已经定稿的结果。`OutcomeKnowledge::Unknown` 表示行动可能已发生但结果不能确认，它是失败或取消结果的确定性属性，不是在 AGENT-001 F05 的成功、失败和取消之外新增第四种逻辑终态；恢复期间的未知执行迹象可以先形成独立审计事实，再按证据结算。未知不等于未开始，也不等于业务失败。

Attempt 的部分输出保留在原 Attempt 下。重试时不得把多段不完整输出拼成一份正常完整响应。Step 的下一请求必须能取得该 Step 已确认的助手输出和每个应回送工具调用的唯一逻辑结果；允许投影损失，但损失和必要调用关联必须显式。

### 交互等待点

```text
Open → Settled(Approved | Rejected | Supplied | Cancelled | Expired)
```

Runtime 先登记 Interaction、WaitingPoint、Session、Run、ToolCall（适用时）和实例世代，再向订阅者公开请求。回答命令自己的接收与准入不代替等待点结算。第一个符合当前等待点的有效决定以一次原子迁移取得裁决权；重复同载荷返回原处理关联，冲突载荷、旧世代和已结算回复返回明确结果。Runtime 的批准裁决仍要经 Loop 交回 Tools 完成准入，不能直接调用工具主体。

补充输入还需区分“等待点回答”和“普通运行中输入”。前者关联 Interaction 与 WaitingPoint；后者按目标 Run/Turn 选择注入、排队或拒绝。已结束的前台等待不能因迟到回答而假装恢复，若产品允许继续，应形成有来源的新输入。

### 实例与关闭

```text
Active → Draining → Closing → Closed
                   └→ CloseIncomplete（保留注册、失败项和重试入口）
```

关闭先停止新执行准入，再按策略处理排队输入、当前 Run、交互和后台工作，随后处理 Session 在途写入、释放写权和订阅，最后按依赖反序清理资源并注销精确的 `InstanceId + InstanceGeneration`。旧实例的迟到清理不得删除替代实例的注册项。

`Closed` 只表示该实例的声明关闭流程完成，不推出逻辑 Session 已删除。任一步失败都保留具体错误；关闭超时或失败不能被统一写成资源全部释放。

## 端到端协作流程

### 启动 Run

1. 接入端把外部输入转换为 Runtime 命令；Runtime 按 `CommandId` 的声明作用域检查重复。
2. Runtime 核对实例状态，并在同 Session 协调边界内原子决定启动、注入、排队或拒绝。检查和占据活动槽之间不能留下未协调竞态。
3. 对新输入，Runtime 通过 Session 公共契约完成幂等准入。仅准入不启动、准入后排队和准入后执行是不同结果。
4. Runtime 建立 Run 与命令、输入和当前实例世代的关联，再调用 `AgentLoop` 启动 Turn。
5. Loop 从 Session 取得确定的历史边界，预留 `ModelAttemptId`，再要求 Context 固定本 Step 的指令、事实、工具声明—执行快照和模型设置。
6. Context 返回关联预留 ID 的不可变 `PreparedContext`；成功后 Loop 将该 ID 固化为 `ModelAttempt::Prepared` 并调用 Model，实际发送另记 dispatch。准备来源失败时只把预留 ID 用于失败关联，不声称已经形成或发送了实际 Attempt。Runtime 只通过 Loop 事件观察 Run、Step、Attempt 和修订关联。
7. 完整无本地工具的模型响应由 Loop 定稿，按需追加 Session 事实并完成 Turn；Runtime 在声明的自动活动和必要逻辑收尾结束后发布唯一 Run 终态。

若 Loop 启动失败，已经准入的输入仍保留其实际状态。Run 终态、输入已处理、事实持久化和实例 idle 分别可查询。

### 本地工具批次

1. Model 的流式响应先形成带 Attempt 关联的增量；Loop 只有在响应完整且没有截断或协议错误时才把完整本地调用交给 Tools。Provider 已执行的工具只保留其结果，不进入本地分发。
2. Loop 把 Model 的原始调用转换为 Tools 的中立输入，同时携带本 Step 固定的声明—执行快照。Tools 检查调用 ID、完整性、名称、最终参数和当前有效性；失败时不调用工具主体。
3. 需要修改参数的 hook 或审批路径必须重新校验最终输入。Tools 返回准入、拒绝或审批需求，不直接面向终端或客户端。
4. 已准入调用由 Loop 取得有界执行许可，再调用 Tools 的 `begin_execution` 创建执行句柄。Loop 按有界并发和互斥声明协调本批执行，Tools 负责每次 ToolAttempt 的分类结果、进度和资源状态；接受调用或返回审批需求时都不提前创建执行句柄。
5. 完成事件可以按实际先后发出；Session 历史和后续模型输入按公开的逻辑顺序排列，并始终按 ToolCallId 关联。部分失败不丢弃其他已结算结果。
6. Loop 将本 Step 的助手输出和每个应回送调用的唯一结果纳入后续 Context 边界，再判断是否继续。Tools 不替 Loop 作出继续或终止决定。

要求持久执行恢复时，工具 Attempt 的开始检查点必须先按声明屏障提交，再允许可能产生副作用的执行。检查点失败时不得继续假装具备未知结果识别能力。普通内存实现不因此自动获得崩溃恢复承诺。

### 审批与补充输入

1. Tools 对准备好的调用返回审批需求及所需决策类型，Loop 建立逻辑 Interaction 和具体 WaitingPoint。
2. Loop 发出类型化交互请求；Runtime 核对当前实例世代并先注册可结算关系，再向 Runtime 订阅者发布请求。
3. 调用方向 Runtime 提交带 `InteractionId + WaitingPointId` 的回答。Runtime 原子处理首个有效决定、重复、取消和旧世代回复。
4. Runtime 把唯一裁决交给对应 Loop 句柄。Loop 恢复同一逻辑工具调用，Tools 根据裁决重新完成准入；批准后仍需执行参数校验和当前有效性检查。
5. 拒绝形成权限类别明确的工具结果或按独立人工停止策略结束工作。无人值守时按部署策略拒绝或持久等待，不因没有终端而默认允许。
6. 普通 steer 在目标 Turn 下一次准备请求时生效；follow-up 形成明确的后续工作。二者不得原地修改已经发出的 Attempt。

### 取消

1. Runtime 记录取消原因、目标 Command/Run/实例及排队输入保留策略，并发布“取消已请求”观察。
2. Loop 接受取消后停止新 ModelAttempt、ToolAttempt、自动重试和新交互，向当前模型流、Tools 执行和等待点传播取消。
3. 未启动调用形成未开始取消；已完成调用保留原结果；正在执行的调用按实际完成与取消竞争只结算一次。Runtime 对等待点的取消裁决与回答竞争也只有一个有效结果。
4. Loop 完成声明的逻辑结算和必要清理后产生取消终态。Runtime 分别公开信号发出、执行返回、Run 终态、实例 idle 和资源释放状态。
5. 协作取消未响应时保持未完成可见。宽限期和强制中止是条件策略，不能由终态推断第三方进程、连接或远程任务已经停止。

### 恢复

| 模式 | 必要动作 | 默认不做什么 |
| --- | --- | --- |
| 只读冷恢复 | 按 SessionId 验证记录、版本和有效提交位置，形成只读事实或历史视图 | 不取得写权，不修复源记录，不启动 Run |
| 可写恢复 | 取得写权后重新验证最新位置，按需追加可辨认的修复事实 | 不因恢复成功自动续跑 |
| 显式续跑 | 调用方选择目标 Run 或待处理输入，建立新实例世代和命令关联后继续 | 不把旧后台任务或 Provider 私有现场当作已经恢复 |
| 挂起移交 | 恢复完整等待或挂起检查点，建立新等待点和资源所有权 | 不让旧等待点回复进入新执行 |
| 持久执行恢复 | 认领命令和执行所有权，验证 Run、Attempt、ToolCall 与交互检查点，按有界预算续跑 | 不直接重试结果未知且可能已有副作用的行动 |

对结果未知的工具行动，只能查询、对账、标记未决、转人工或明确失败。只有部署认可的幂等查询、外部去重或对账依据满足时，才能建立新的 ToolAttempt。恢复次数、预算耗尽和不可恢复记录必须可观察。

### 关闭

1. Runtime 将实例转为 Draining，停止新执行准入，明确处理排队输入。
2. 当前 Run、交互和后台工作按取消或等待策略收敛；未完成项保留身份和原因。
3. Loop 停止新事实写入并结算当前工作，Session 完成或报告在途写入与持久化屏障结果，再释放写权；Loop 随后释放模型、工具和订阅资源。
4. Composition Root 按依赖反序清理具体 Provider；Runtime 只注销原实例身份和世代。
5. 清理错误逐项聚合并继续后续清理。失败或超时实例保持可查询和可重试，不为了得到干净注册表而伪报成功。

## 跨组件正确性不变量

| 编号 | 不变量 | 失效表现 |
| --- | --- | --- |
| U-I01 | Session、实例、Run、Turn、Step、Attempt、ToolCall 和 WaitingPoint 的身份与所属关系不可混用 | 重试复制输入、迟到回复进入新 Run、结果错配 |
| U-I02 | 同 ID 实例替换后，旧世代不能发布新终态、修改新事实或注销新实例 | 旧清理误删新注册项，旧任务污染恢复结果 |
| U-I03 | 每次模型请求使用不可变且可核对的输入与工具绑定快照 | 已发请求被原地修改，迟到调用执行同名替代实现 |
| U-I04 | 下一逻辑 Step 能取得必要的助手输出和每个工具调用的唯一结果 | 重复执行、协议非法或模型缺失环境反馈 |
| U-I05 | 原始事实、模型投影、Provider 请求、事件和遥测不互相冒充 | 把截断预览当完整历史，把遥测缺失当未执行 |
| U-I06 | 命令接收、准入、开始、Run 终态、idle、持久化和资源释放分别观察 | 调用方误判可重试性或清理状态 |
| U-I07 | 同 Session 的启动、注入、排队、恢复和写权变更原子协调 | 多写者、输入丢失或重复执行 |
| U-I08 | 跨 Session 调度策略单独公开，不能由单 Session 串行推导公平 | 长任务无说明地饿死其他 Session |
| U-I09 | 每个工具逻辑调用和交互等待点最多一次有效逻辑结算 | 取消后补成功、并发审批重复执行 |
| U-I10 | 取消接受后不再无约束扩张，已接纳工作和资源状态分别结算 | 取消后继续产生副作用，终态掩盖残留资源 |
| U-I11 | 普通工具失败、模型失败、权限拒绝、控制缺陷和清理失败保留来源 | Loop 把系统故障伪装成模型可处理工具结果 |
| U-I12 | 恢复先取得所需所有权并重验证事实，不自动等同于续跑 | 覆盖新历史、崩溃循环、旧等待点复活 |
| U-I13 | 结果未知且可能有外部副作用的行动不得按未开始直接重试 | 重复下单、重复扣款或伪造成功 |
| U-I14 | 有界队列、背压、合并和丢弃规则不得改变逻辑结果归属 | 慢消费者导致结果错配或静默丢失必需终态 |
| U-I15 | 配置值、静态测试预期和 best-effort 遥测不得写成实测保证 | 未测量却声称固定时延、容量或恢复成功率 |

## 依赖验证与架构影响

现有白名单可以继续表达上述流程：

```text
Runtime ──> Loop ──> Context ──> Session
             │           └──────> Tools
             ├────────> Model
             └────────> Session
```

- Runtime 构造时只接收 Loop 和 Session 的公共契约；具体 Model、Context 和 Tools 由 Composition Root 注入 Loop 及其下游。
- Runtime 与 Tools 的交界是 Loop 的工具事件和交互请求，与 Context 的交界是 Loop 公开的修订摘要和失败原因。Loop 的公共类型若需要暴露这些摘要，应使用 Core 标识或 Loop 自有只读类型，不能为了少做一次转换把 Context/Tools 富类型泄露给 Runtime。
- Session 不需要知道 Loop 的推进算法。它只校验事实归属、顺序和写权；Run/Turn/Step/Attempt 的来源关联由 Loop 或 Runtime 作为写入输入提供。
- Tools 不需要知道 Runtime。审批需求先交给 Loop，由 Runtime 的公共交互协议路由。
- Model 不需要知道 Session 或 Tools。Loop 负责把 Model 的响应词汇转换为 Session 事实和 Tools 原始调用。

因此本轮不要求修改 `crates/README.md` 或现有 ADR 的依赖方向。组件设计审查仍需检查是否出现隐性类型泄露；若实际契约无法满足上述流程，应先记录最小缺口，再单独提出 ADR 和白名单修订。

## 最小主干与条件扩展

最小主干包括：内存 Session、单 Session 单活动执行、一次新输入对应一个 Run/Turn、确定请求快照、完整模型响应、本地工具校验与执行、唯一结果和 Run 终态、协作取消、分层查询和必要资源清理。

以下能力只有选择对应场景后才成为必需，但其语义不能因“可选”而省略：持久化屏障与恢复、自动重试、运行中多输入、并行与互斥工具、端到端人工审批通道和反馈暂停、跨 Session 调度、输出压缩与外化、富媒体、长任务和后台子任务、历史分支与迁移、外部协议适配。

Tools 主干仍必须表达审批需求并失败关闭：必需审批不可用时按部署策略拒绝或进入明确的持久等待，不得默认允许。这里列为条件能力的是实际界面、Runtime 路由和持久暂停等部署通道，不是跳过 Tools 的审批判定。

条件能力未启用时，公共能力视图应明确“不支持”，不能用空成功、默认允许或伪造空历史代替。

## 效果评价的共同规则

五个专题使用各自已确认调研中的 E/M 编号和详细指标；AGENT-001、AGENT-002、AGENT-003 的当前确认正文没有正式 E/M 表，其设计中的新增编号只作为候选口径，须由用户明确批准随设计确认，或先补齐调研并重新确认，不能写成已有调研结论。本文件只固定共同的测量与判定边界：

1. 测量点使用统一身份关联命令接收、准入、开始、Attempt、ToolCall、交互、终态、持久化和资源释放，不能用单一日志时间戳代替阶段定义。
2. 基线至少区分直接 Loop 与经 Runtime 组合、相关策略开启与关闭；比较时固定模型工具轨迹、时钟、负载和存储条件。
3. 结构正确性、安全和清理是关键门槛。跨 Run 错路由、关键指令丢失、敏感字段误发、重复审批结算和未知副作用直接重试均单列，不由总分抵消。
4. 每项指标记录定义、分子分母或可复核计算公式、单位、方向、样本、分组、汇总、缺失和不可比处理、测量成本及判定规则。
5. 配置值、固定测试预期和单次观察只能支持相应范围内的结论。当前没有本项目运行数据，不形成性能、容量、语义质量或恢复成功率的实测保证。
6. 默认验证使用可控模型、工具、存储和时钟，不访问真实模型。真实模型调用和付费评测需要另行明确确认。

## 设计审查清单

- 五份组件设计是否使用相同的对象定义、所有者和基数，没有另建同义身份层。
- 每个 trait 是否写明输入输出、前置条件、状态变化、错误分类、重复调用、取消和资源边界。
- 正常完成、工具失败、模型重试、输出截断、审批与取消竞争、旧实例迟到结果、恢复未知副作用和关闭部分失败是否都有明确路径。
- Runtime 是否只经 Loop/Session 公共契约组合能力，未直接引用 Context/Tools 富类型或具体实现。
- 每项 P/I/C/F/N 是否追踪到设计决策，条件需求是否注明激活场景，而不是只覆盖示例。
- E/M 是否具有测量点、定义、计算和判定方法，且未把候选指标写成实测结果。
- 内部类型与外部协议是否保持分离，核心是否没有 stdin、stdout、终端审批和 `process::exit()`。

## 尚未定稿的实现事项

- 具体 Rust trait 名称、泛型与 trait 对象形式、Future/Stream 适配和模块路径，以五份组件设计的交叉审查结果为准。
- 命令去重记录和写权记录的持久化级别、保留期及后端能力，需要与选择持久恢复的部署一起确定。
- 队列容量、并发数、重试与恢复预算、超时、输出预算和外化保留期均是部署策略，当前不填无依据数值。
- 输出截断采用停止、回送错误还是有界续写，需要在 Loop 设计中固定最小默认策略及可替换边界。
- 多 Turn Run、自动持久恢复、后台任务和跨 Session 公平调度不进入最小实现承诺；启用前需对应的确认设计和验证范围。
