# 综合

> 结论链接问题 P01—P08 与证据条目 E1—E41（定义见 [`evidence.md`](evidence.md)，来源笔记在 `docs/research/implementations/*/agent-runtime.md`）。条目区分来源事实与本质推导；候选机制不写成已确认设计。五个来源均无运行验证，所有“可观察”“完成”“失效”都来自静态源码或官方文档。

## 共用领域模型

模型概念是综合五个来源得到的本质推导，不直接等同于任一来源的实现；来源对象只作参考与证据，不作为设立对象或采用理由。每个对象写明存在理由、必要性、身份与生命周期、与其他对象的关系和命名依据。

### 运行时（Agent Runtime）

- **存在理由**：调用方与前端需要一个与传输、界面和具体能力组合无关的入口，用来提交命令、观察运行、回答交互请求并结束运行；它持有运行所需的能力组合与资源，但不实现 Loop 算法（P01、P07）。
- **必要性**：五个来源都没有统一的“Runtime”类，运行语义分散在 Session 服务、协调器、注册表、Runner、执行层和组合根中；不抽出这个边界，调用方只能依赖某个来源的产品外观（E1、E20、E31、E38）。Codex 的 `ThreadManager` 与 `CodexThread`、DeepSeek Harness 的 Registry/Agent 契约与 Factory、OpenCode 的 Session 外观与协调器、Pi Agent 的低层 `Agent` 与 coding-agent 组合根都说明入口与实现可以分离（E1、E20、E38、E39）。
- **身份与生命周期**：随宿主或组合根创建，持有能力集合和运行对象；可被关闭，关闭后停止接纳新命令并释放资源。各来源对接纳停止、清理和进程退出的完成时点表达不同（E17、E28、E34）。
- **与其他对象的关系**：创建并持有运行、收件箱、事件订阅和交互请求；从组合根取得 Loop、Session、Tools、Model 等能力（E20）。
- **命名依据**：名称说明它是调用方的运行入口，不指某个来源的类名或进程形态。
- **来源事实**：E1、E9、E20、E30、E38、E39、E40。

### 命令（Command）

- **存在理由**：调用方表达“启动、继续、中断、改变配置、回答交互、关闭”等意图的提交单元；提交的结果需要与执行结果区分（P03）。
- **必要性**：来源都把命令的接受或准入与运行的实际执行分开：Codex 将命令入队、路由准入、TurnStarted 和终态作为不同阶段；OpenCode 分离持久准入、执行唤醒和终态；Pi Agent 的 Durable 层用 Submission 表达原子准入、去重和撤回（E2、E9、E30、E40）。把命令返回值当完成通知会丢失这些区别。
- **身份与生命周期**：一次提交一个标识（Codex Submission ID；Pi Durable 的 requestId/Submission ID；OpenCode 的 inbox/message ID）；被接受后进入排队或执行，被拒绝时不进入执行（E9、E12、E22、E40）。OpenCode 的输入有 steer/queue/control 范围；DeepSeek Harness 区分 next-turn 与 next-step（E22、E32）。
- **与其他对象的关系**：可创建或影响运行；可由交互请求的回复构成；命令产生的状态变化经事件观察。
- **命名依据**：名称说明它是调用方提交的意图，不预设同步或异步返回。
- **来源事实**：E2、E9、E11、E12、E22、E30、E32、E40。

### 运行与 Turn（Run / Turn）

- **存在理由**：一次可观察的执行单元，有开始和终态；来源对“一个 Turn 内多个 step”与“Run 多次”划分不同，综合保留层次而不强行统一（P01、P04）。
- **必要性**：Codex 的 Turn、OpenCode 的 busy period、Pi Agent 的高层 Run 和 Durable Run、DeepSeek Harness 的 turn/step 都说明执行有独立于 Session 和命令的生命周期；没有这个对象，终态和取消无法归属（E9、E11、E23、E31、E39、E40）。OpenCode 甚至没有独立 Run ID，只有 Session 级执行事件，说明标识设计存在分歧（E37）。
- **身份与生命周期**：通常有 Turn/Run ID（Codex Turn ID、root Turn ID；Pi Durable Run 由 generation taskId 与 Submission IDs 表示）；同一 Session 内一般只有一个活动运行或活动 Turn（E10、E31、E39）；终态可为成功、失败、中断；旧任务的迟到完成不得结算替代它的新运行（E15、E34）。
- **与其他对象的关系**：由命令触发或由运行中的 step 推进；产生事件；持有或引用取消令牌与等待者；与工具调用、审批和补充输入关联（E5、E11、E14、E26）。
- **命名依据**：名称表达有开始与终态的一次可观察执行单元的语义，来源中的 Turn、Run、busy period 只作对照，不规定内部 step 数。
- **来源事实**：E9、E10、E11、E15、E23、E30、E31、E39、E40。

### 输入消息与收件箱（Input / Inbox）

- **存在理由**：保存运行期间或下一轮要处理的用户消息与补充输入，支持排队、认领、退回、取消和去重（P02、P05）。
- **必要性**：Codex 有 Session 级活动槽与 steer；DeepSeek Harness 有持久 inbox 的 next-turn/next-step 与认领/退回；OpenCode 有持久 inbox 区分 steer/queue/control 并用 doorbell 合并唤醒；Pi Agent 的 Durable 有持久队列与提交范围（E10、E22、E32、E40）。只靠一次性回调无法表达运行中补充输入与排队。
- **身份与生命周期**：消息有 ID（DeepSeek 的 MessageId；OpenCode 的 inbox/message ID；Codex 的 `sub_id`）；被认领后进入执行或退回；pending-only 查重不是全局幂等（E22）。
- **与其他对象的关系**：命令可写入收件箱；运行认领消息；补充输入请求的回复也是输入消息（E26、E36）。
- **命名依据**：名称指向待处理输入的集合，不规定存储形态。
- **来源事实**：E10、E22、E32、E36、E40。

### 运行事件与订阅（Run Event / Subscription）

- **存在理由**：把运行的状态变化以可观察记录交给订阅者；来源区分持久事件日志、实时事件、快照和遥测（P03）。
- **必要性**：Codex 的 `Event.id` 不唯一、事件可重复；OpenCode 区分 volatile subscribe 与 durable replay/follow 及 synced 水位；DeepSeek Harness 把持久事实、实时 emit、serial、waterfall 和 telemetry 分型；Claude Code 的事件含重复状态、迟到任务消息与结果序号检查（E3、E11、E27、E33）。一个通道不能同时承担全部语义。
- **身份与生命周期**：事件有事件 ID 与关联 ID（Session、Turn、Submission、ToolCall）；持久事件按 aggregate 内 seq 排序；实时事件无跨进程投递保证（E3、E11、E33）。
- **与其他对象的关系**：由运行、命令、交互与关闭过程产生；订阅者读取；遥测是独立观察面（E7、E27）。
- **命名依据**：名称覆盖所有从运行观察到的记录，不承诺可靠传输。
- **来源事实**：E3、E7、E11、E27、E33。

### 交互请求：审批与补充输入（Interaction Request）

- **存在理由**：运行中需要外部裁决或用户回答的等待点；审批决定与补充输入在来源中路由方式不同，需要统一表达请求与结算（P05）。
- **必要性**：Codex 用 originating Turn、expected Turn 与一次性等待者路由并按 ID 回复；DeepSeek Harness 审批按 ApprovalRequestId/open turn 一次结算，补充输入按 ToolCallId 与 live root 经 inbox；OpenCode 按 Location 结算内存 Permission/Form、按 Session inbox 路由补充输入；Claude Code 分开权限裁决与宿主审批路由（E5、E14、E26、E36）。把二者合成一个回调会丢失重复、未知、超时与迟到处理。
- **身份与生命周期**：审批请求有独立 ID（ApprovalRequestId、call ID、Permission 请求 ID）；补充输入请求按 ToolCallId 或 Form ID 关联等待点；一次决定结算后重复和未知回复不再解决；可因取消或关闭结束。超时语义在已读来源中不一致：OpenCode 的 Form 等待不过期，DeepSeek Harness 的 continued 问题没有固定期限，计时的 open 问题超时后只返回待定（E14、E26、E36；OpenCode 笔记问题 4、5；DeepSeek Harness 笔记问题 4），超时结算登记为待定问题（E41）。
- **与其他对象的关系**：由运行中的工具调用或交互产生；回复作为命令或输入消息进入；结算结果进入事件与审计记录（E26）。
- **命名依据**：名称说明它是运行向边界外发出的交互请求，不规定传输方式。
- **来源事实**：E5、E14、E26、E36、E41。

### 取消、关闭与清理（Cancellation / Shutdown）

- **存在理由**：调用方需要在运行中中断、停止接纳并在结束时确认资源已释放；来源把接受中断、执行终态和清理完成分开（P04）。
- **必要性**：Codex 取消组合协作令牌、有限宽限、强制 abort、清理与终态发布；关闭区分执行停止、后台清理、持久化关闭与 ShutdownComplete。DeepSeek Harness 的协作取消含首因、keepInbox、quiescence，关闭分 teardown、dispose 与进程退出；OpenCode 分开 interrupt 接受、执行终态与 awaitIdle；Pi Agent 的 abort→dispose→rebind（E4、E16、E17、E24、E28、E34、E39）。单一终态无法表达这些阶段。
- **身份与生命周期**：取消针对某个运行或交互请求，可能带原因与宽限；关闭针对 Runtime 或 Session；清理完成是可观察事件，不等于进程退出（E16、E17、E28、E34）。
- **与其他对象的关系**：取消影响运行与交互请求；关闭停止命令接纳并涉及后台工作与持久化（E17、E28）。
- **命名依据**：名称覆盖中断和关闭两类生命周期操作，不承诺取消时延。
- **来源事实**：E4、E16、E17、E24、E28、E34、E39。

### 恢复边界（Recovery Boundary）

- **存在理由**：进程崩溃或重开后，需要区分哪些历史可读、哪些执行可以恢复以及外部副作用由谁负责（P04、P06）。
- **必要性**：Codex 区分冷加载、显式恢复同 Turn、挂起移交与进程崩溃；OpenCode 用写前 claim 发现未完成执行并提供至少一次语义；DeepSeek Harness 的恢复边界由写所有权、interrupted closers、inbox claim 与结果不明工具副作用构成；Pi Agent Durable 处理跨重开执行与调用失效（E18、E25、E35、E40）。历史恢复不等于任务恢复。
- **身份与生命周期**：按持久记录（claim、Submission、TaskInvocation、generation）界定；恢复预算有限；至少一次语义下外部副作用需额外处理（E35、E40）。
- **与其他对象的关系**：引用命令、输入消息、运行与工具结果记录；决定哪些运行重新进入执行。
- **命名依据**：名称说明它是恢复所依据的事实边界，不指存储实现。
- **来源事实**：E18、E25、E35、E40。

### 运行资源与所有权（Run Resource / Ownership）

- **存在理由**：运行持有的 Loop、工具、写句柄、后台工作和订阅需要明确所有权与释放时机（P01、P06、P07）。
- **必要性**：DeepSeek Harness 区分 handle、owner Context、Loop provider、scope 和 writer，拆除捕获精确 entry；Pi Agent 的 Durable 处理后台所有权与 join 后资源释放；Codex 的旧任务若不做活动槽与对象身份检查会结算新 Turn（E15、E21、E40）。不区分所有权，迟到清理可能误删同 ID 新实例。
- **身份与生命周期**：随运行或 Session 创建，在终态、取消或关闭时释放；清理绑定精确对象而非仅按 ID（E21）。
- **与其他对象的关系**：由 Runtime 持有，关联运行与持久写者；释放属于关闭与清理过程（E17、E28）。
- **命名依据**：名称说明它关注谁拥有资源与何时释放，不预设具体资源类型。
- **来源事实**：E15、E21、E28、E40。

### 边界概念与同词不同义

- **命令与运行**：来源普遍把提交命令与执行运行分开，但命令能否创建会话、是否等待终态不一致；综合以命令表达意图、以运行表达执行（E2、E9、E30、E40）。
- **Turn 与 Run**：Codex 的 Turn 容纳多个 step，OpenCode 的 busy period 容纳多个 drain，Pi Agent 低层与 Durable 的 Run 层次不同；本综合不假定三者等价（E9、E30、E39、E40）。
- **实时事件与持久事件**：OpenCode 的 volatile subscribe 与 durable replay 分明，DeepSeek Harness 的 emit/serial 与持久事实分明；实时交付不承诺可靠投递（E27、E33）。
- **审批与补充输入**：审批是一次性裁决，补充输入可跨 turn 等待并经 inbox 进入后续执行（E26、E36）。
- **历史恢复与执行恢复**：读回 Session 历史与重新执行未完成任务是两种能力，Pi Agent 的 coding-agent 与 Durable 分别位于两侧（E18、E39、E40）。
- **取消接受与清理完成**：中断被接受、运行终态出现、资源清理完成和进程退出是不同观察点（E16、E17、E34、E39）。

## 问题域

### 交互方与场景

#### 各来源枚举的交互方（来源事实）

| 来源 | 来源中出现的交互方 | 证据定位 |
| --- | --- | --- |
| Claude Code | SDK/CLI 调用方与宿主；CLI 子进程与 Agent loop；模型服务与工具；Session/transcript 与恢复；权限裁决与宿主审批路由；hooks、后台任务与 Monitor；OTel/raw 遥测与观测者 | E1—E8；“按计划八个问题逐项回答·问题 1、2、5”“公开状态、事件、审批和生命周期的系统分析” |
| Codex | SDK 与 Core 调用方；`ThreadManager`、`CodexThread` 与 Session；SessionTask 与活动 Turn；模型与工具；Session rollout 与持久化；审批等待者与用户；遥测与测试观察者 | E9—E19；“对研究问题的回答·1—5”“系统分析” |
| DeepSeek Harness | 宿主与消费方；AgentRegistry 与 Factory/AgentLoop；Session 与持久写句柄；持久 inbox 与执行驱动；Tools 与审批/用户问题服务；模型与 Provider；组合根 bundle 与进程关闭；telemetry 观察者 | E20—E29；“八个研究问题的回答·问题 1—5”“端到端技术方案分析” |
| OpenCode | SDK/服务调用方与 server 路由；Session 服务、协调器与执行层；SessionInbox 与 Runner；Bus 订阅者；Permission/Form 等待点与用户；Location 能力图；存储与后台任务；重启恢复 | E30—E37；“对研究问题的回答·1—5”“系统分析” |
| Pi Agent | 嵌入应用与宿主；低层 `Agent`；coding-agent `AgentSession` 与 `AgentSessionRuntime`；Durable Harness/Conversation/Submission/Task；模型与工具；扩展与监听者；测试与评价观察者 | E38—E41；“对研究问题的回答·1—5”“技术方案系统分析” |

#### 归并后的角色

角色按“向 Runtime 提供什么、从它得到什么”归并；同一方可在不同场景扮演多个角色。未归入的缺口在“取证缺口”中说明。

| 角色 | 向 Runtime 提供什么、从 Runtime 得到什么 | 各来源中的对应方 | 证据 |
| --- | --- | --- | --- |
| 应用调用方 | 提交命令（启动、继续、中断、配置、关闭），提供运行选项与能力组合；得到命令接受或拒绝、运行标识、终态和错误 | Claude Code：SDK/CLI 调用方与宿主；Codex：SDK 与 Core 调用方；DeepSeek Harness：宿主与消费方；OpenCode：SDK/服务调用方；Pi Agent：嵌入应用与 Host | E1、E2、E9、E20、E30、E38、E39 |
| 前端与观察方 | 订阅运行事件、读取快照或回放事件流；得到带关联 ID 的事件、状态与终态 | Claude Code：SDK 消息流与流式输出观察者；Codex：事件消费者与 app-server；DeepSeek Harness：实时事件与 serial 观察者；OpenCode：volatile 与 durable 订阅者；Pi Agent：监听者与事件订阅 | E3、E11、E27、E33、E38 |
| 审批与补充输入提供方 | 接收审批请求和用户问题，返回决定或补充输入；得到请求标识、结算结果与迟到或重复回复的处理 | Claude Code：权限 host 与用户；Codex：审批等待者与用户；DeepSeek Harness：user-approval 与 user-questions 交互方；OpenCode：Permission/Form 交互方；Pi Agent：扩展拦截与用户 | E5、E14、E26、E36、E41 |
| 能力提供方 | 通过组合根提供 Loop、Session、Tools、Model、Context 能力；得到能力调用与释放信号 | Claude Code：CLI 子进程内能力；Codex：`ThreadManager` 组合的 SessionTask、模型与工具；DeepSeek Harness：Factory 与 bundle；OpenCode：Instance/Location 能力图与 Runner；Pi Agent：组合根与 cwd 绑定服务 | E9、E20、E21、E31、E39 |
| 持久存储方 | 保存命令、收件箱、Session 事实、事件日志与执行 claim；得到写入、恢复与关闭请求 | Claude Code：Session transcript；Codex：rollout 与持久化；DeepSeek Harness：Session 写句柄与持久 inbox；OpenCode：SessionStore 与持久 inbox；Pi Agent：Durable 的 Conversation 与 Task | E18、E22、E25、E35、E40 |
| 运行组件与后台工作方 | 执行 Loop 步骤、工具调用和后台任务；得到取消、宽限与清理信号 | Claude Code：agent loop、后台任务与 Monitor；Codex：SessionTask 与后台清理；DeepSeek Harness：执行驱动与 closers；OpenCode：Runner、后台工作与 Job；Pi Agent：activeRun 与后台所有权 | E4、E10、E16、E17、E24、E31、E38、E40 |
| 观察与评价方 | 读取事件、遥测、状态与测试预期，运行检查或评价；得到可核对的事件、关联 ID 与测量缺口 | Claude Code：OTel、raw 遥测、plugin eval 与文章方法；Codex：遥测、测试与评价缺口；DeepSeek Harness：telemetry 与 `BENCHMARK.md`；OpenCode：事件观察者、测试与 perf 入口；Pi Agent：测试与候选评价线索 | E7、E8、E19、E29、E37、E41 |

边界外相关方（来源事实）：外部传输协议、认证授权、多租户、部署与前端产品不在 Runtime 边界内，但会影响事件交付与审批路由的形态（`direction.md`“初始边界”；各来源“范围与边界”）；完整 Provider、Tools、Session、Context 内部算法属于相邻能力（各来源“资料发现与覆盖记录”）。

```mermaid
flowchart LR
  Caller[应用调用方] -->|命令、运行选项| Runtime[Runtime]
  Runtime -->|接受或拒绝、终态、错误| Caller
  Viewer[前端与观察方] -->|订阅、查询| Runtime
  Runtime -->|事件、快照、回放| Viewer
  Interactor[审批与补充输入提供方] -->|决定、补充输入| Runtime
  Runtime -->|审批请求、用户问题| Interactor
  Providers[能力提供方] -->|Loop、Session、Tools、Model| Runtime
  Runtime -->|能力调用、释放| Providers
  Store[持久存储方] -->|取回的命令、事实、claim| Runtime
  Runtime -->|保存命令、事件、收件箱| Store
  Workers[运行组件与后台工作方] -->|生命周期信号| Runtime
  Runtime -->|执行、取消、清理| Workers
  Observer[观察与评价方] -->|读取事件、遥测、测试| Runtime
  Runtime -->|关联 ID 与测量缺口| Observer
```

#### 场景

- 启动与继续运行：命令被接受或拒绝，运行开始、推进 step 并到达终态（P01、P03）。
- 运行中补充输入：steer 介入当前运行，queue 留待下一轮，control 影响生命周期（P02、P05）。
- 同 Session 并发与多运行：同一会话的串行协调与不同会话并行、全局容量与背压（P02、P06）。
- 审批裁决与用户问题：一次性决定、重复或未知回复、跨 turn 等待、取消与超时（P05）。
- 取消与清理：接受中断、协作令牌与宽限、终态发布、清理完成与迟到结果（P04）。
- 关闭：停止接纳、后台清理、持久化关闭与进程退出分别观察（P04、P06）。
- 崩溃与重开恢复：读回历史与恢复执行分开，至少一次与外部副作用（P04、P06）。
- 慢消费者与多观察者：实时订阅与持久回放的差异，重复状态与快照修复（P03、P06）。
- 多前端与同 Session 多写者：不同前端观察同一会话，写者所有权与冲突（P06）。
- 评价：错路由、重复终态、残留资源等正确性检查先于时延、效率与下游结果（P08）。

#### 取证缺口

- Claude Code 私有实现与未公开协议未读；动态文档与官方文章无固定 commit，Run/Query 对象、内部终态模型、Run ID、审批决定稳定标识和超时语义缺少源码证据（E1、E8；Claude Code 笔记“限制与证据缺口”）。
- Codex 的 `thread_manager/registry.rs` 与 `shutdown.rs` 的 Blob 未取得；app-server 外部协议与认证未读；模型、工具、Context 与完整 Provider 协议未覆盖（E17；Codex 笔记“失败、差异与限制”）。
- DeepSeek Harness 的 Cordis 内部 dispose 与事件算法未读；完整 Provider、Tools、Session、Context 内部算法和外部协议未覆盖（E21、E28；DeepSeek Harness 笔记“失败、差异与覆盖限制”）。
- OpenCode 多个固定 Blob 缺失：上层 Session 组合、Location 服务、server options、性能基准与官方设计文档未取得；补充测试提交未用于证据（E30、E33、E37；OpenCode 笔记“失败、差异与限制”）。
- Pi Agent 部分 Blob 未物化，包括取消屏障测试与 durable suspendable 文档；相对 `SessionManager` 内部与完整 Provider、工具、外部协议未覆盖（E40；Pi Agent 笔记“失败、差异与限制”）。
- 五个来源均无运行验证：调度时延、吞吐、公平性、资源占用与下游效果缺少实测证据（E8、E19、E29、E37、E41）。
- 审批决定的稳定标识、超时与重复语义只在 Codex、DeepSeek Harness、OpenCode 有部分证据；超时方面 OpenCode 的 Form 等待不过期，DeepSeek Harness 的 continued 问题没有固定期限，Claude Code 把审批过期列为缺口，Pi Agent 明确列为待补问题（E41）。
- 跨 Session 调度、全局容量与公平性在各来源都只有局部机制（OpenCode 的跨键并行、DeepSeek Harness 的 inbox 与任务、Codex 多 Thread、Pi Agent Durable 多 invocation），没有统一契约（E29、E31、E40）。

### 调用过程与结果

按来源事实汇总的过程分段（本质推导）：

1. **组合与接纳**：Codex 的 `ThreadManager` 组合会话与任务，命令经 Submission 入队；DeepSeek Harness 由 Registry 经 Factory 创建或恢复 Agent；OpenCode 的 Session 把输入写入持久 inbox 并唤醒协调器；Pi Agent 由组合根组装服务并交给 `AgentSession` 或 Durable Harness（E9、E20、E30、E32、E39）。
2. **准入与调度**：Codex 用 Session 级活动槽协调 start 与 steer；OpenCode 以 Session ID 为键串行、不同键并行；DeepSeek Harness 的 inbox 区分 next-turn/next-step 并驱动 turn；Pi Agent 低层只允许单 active run（E10、E22、E31、E38）。
3. **执行与事件**：Step 或 Turn 推进时产生持久事件与实时事件；Codex 的 `Event.id` 不唯一；OpenCode 的 durable seq 只在 aggregate 内有序；DeepSeek Harness 对事件分型；Claude Code 的流式输出可含重复与局部顺序（E3、E11、E27、E33）。
4. **交互**：工具调用触发审批或用户问题；Codex 按 originating Turn 与 oneshot 等待者路由；DeepSeek Harness 审批一次结算、补充输入经 inbox；OpenCode 按 Location 结算内存等待点；Claude Code 先做权限裁决再进宿主审批（E5、E14、E26、E36）。
5. **取消与关闭**：中断先被接受，再进入协作取消、宽限与清理；Codex 与 OpenCode 都区分执行终态与清理完成；DeepSeek Harness 的 disposal 停止接纳并等待 quiescence；关闭分多层（E16、E17、E24、E28、E34）。
6. **恢复与观察**：OpenCode 用写前 claim 与恢复预算发现未完成执行；Pi Agent Durable 以持久 Submission 与 Task checkpoint 恢复；Codex 区分冷加载与恢复同 Turn；观测面包括持久日志、实时订阅、遥测和测试（E7、E18、E25、E33、E35、E40）。

结果与可观察状态因来源不同（来源事实）：Codex 给出 Turn 终态事件、审批等待者结果与关闭完成信号（E9、E14、E17）；DeepSeek Harness 给出输入接收结果、turn 终态、Agent 静止、持久化与 disposal 等分层状态（E23）；OpenCode 给出 Started/Succeeded/Failed/Interrupted、Step 事件与 awaitIdle（E30、E34）；Pi Agent 给出 Run/settled、Session 替换与 Durable 的 busy、join 和取消结果（E39、E40）；Claude Code 给出 ResultMessage、流结束、任务通知与进程退出等独立信号（E2）。来源没有统一的结果对象。

### 失效与缺口

- **命令当完成**（P03）：把提交返回值当作完成通知，丢失准入、开始、终态与清理阶段（E2、E9、E30）。
- **旧任务误结算**（P04、P06）：不带活动槽或对象身份检查，旧任务完成结算替代它的新 Turn（E15、E21）。
- **取消时延误设**（P04）：把配置的宽限当作取消完成保证，忽略宽限后的强制 abort 与清理（E16）。
- **关闭超时误当完成**（P04）：批量关闭超时被当作资源已清理；清理期新输入与 successor 处理不明（E17、E28、E34）。
- **事件可靠性误设**（P03、P06）：把实时订阅当作可靠投递，忽略重复、迟到、无全局序号和慢消费者内存增长（E3、E13、E33）。
- **审批重复或错配**（P05）：重复或未知回复被多次解决，审批按错误 Turn 路由，或把审批与补充输入混用同一简化生命周期（E14、E26）。
- **恢复语义误设**（P04）：把历史恢复等同于任务恢复，把至少一次恢复当作恰好一次，忽略结果不明工具副作用（E18、E25、E35）。
- **输入竞争**（P02、P05、P06）：清理期或中断后立即提交的新输入丢失，被取消运行的后代被误恢复，pending-only 查重被当成全局幂等（E22、E34）。
- **观察缺口**（P07、P08）：把可能丢失的遥测当作权威事实，忽略同 Session 多写者与慢消费者（E6、E7、E13）。
- **评价缺口**（P08）：缺少样本、基线、阈值与运行测量，静态测试被当作运行效果证据（E8、E19、E29、E37、E41）。

### 需求方向（问题域承诺，不是候选机制）

以下只写调用方可观察的承诺方向，具体条文在需求基线中确定：

- 调用方能够区分命令的提交、接受或拒绝、运行开始与终态；不同 Session 与多次运行可分别观察（P01、P03）。
- 同一会话内的并发输入与运行有明确协调结果；跨会话并行、容量与背压的行为可表达或可配置，不默认全局承诺（P02）。
- 运行事件带有可关联的会话、运行、命令与交互标识；持久回放与实时订阅的区别可观察，不承诺全事件可靠投递（P03）。
- 取消的接受、运行终态与清理完成分别可观察；关闭时停止接纳、后台清理与持久化完成的顺序可观察（P04）。
- 恢复时历史可读与执行可恢复分别报告；恢复语义与外部副作用责任明确，不承诺恰好一次（P04）。
- 审批与补充输入的请求有稳定标识，重复、未知、取消与迟到回复有确定结算；超时结算尚无一致来源证据，不作为承诺；只在当前进程内等待的交互与随持久执行恢复的补充输入分别可观察（P05）。
- 崩溃重开、同 Session 多写者、慢消费者、多 Session 并发与清理期新输入等场景有明确的可观察结果（P06）。
- 运行时依赖的能力集合由组装方选择并在运行中可追溯；资源所有权与释放可观察；观察数据带关联 ID 与测量缺口（P07）。
- 组合调度效果先以确定性正确性检查为主，运行测量与下游结果只作为层面报告，无运行证据时不写量化承诺（P08）。

## 解决方案域（条件性）

### 本质抽象

- Runtime 是把命令、运行、事件、交互与生命周期组织成与前端无关入口的协调层；它不实现 Loop 算法，也不含传输与界面。
- 命令与运行分开：命令表达意图并得到接受或拒绝，运行表达执行并产生终态；同一会话的输入与运行需要活动槽式协调。
- 事件分层：持久事实、实时通知、未知投递保证的遥测和快照修复是不同的观察面。
- 交互请求分两类：一次性裁决的审批与跨 turn 等待的补充输入；按标识结算，重复与迟到不重复解决。
- 取消、关闭与清理是有阶段的：接受、执行终态、资源释放与进程退出分别表达。
- 恢复是至少一次的持久执行恢复，与历史读回分开；所有权按精确对象绑定，旧任务不能结算新实例。

### 正确性不变量（候选，来源支持，待需求基线确认）

- 被拒绝的命令不进入执行、不改变会话状态（E12）。
- 同一会话同时只有一个活动运行或活动 Turn；旧任务的完成不结算替代它的新运行（E10、E15、E21、E31）。
- 运行终态只发布一次，重复终态不出现（E14、E19、E30）。
- 事件携带会话、运行、命令或交互的关联标识；序号只在已知作用域内有序，不当作全局顺序（E11、E33）。
- 审批或补充输入请求按标识一次结算，未知或重复回复不改变已结算结果（E14、E26、E36）。
- 取消被接受后，运行终态与清理完成分别可观察；清理完成前不宣称资源已释放（E16、E17、E34）。
- 恢复不把历史读回当作执行恢复；至少一次语义下结果不明的工具副作用不自动重放或确认（E18、E25、E35）。
- 组合根选择的能力集合是运行可依赖的唯一集合，核心不依赖具体 Provider、存储或传输（E20、`direction.md`）。

### 设计约束（项目约束，不进入需求）

- `agent-runtime` 不实现 Loop 算法，也不包含 CLI、HTTP 或平台交互；依赖白名单允许依赖 `agent-core`、`agent-loop`、`agent-session`，不依赖具体 Provider、存储实现或传输协议（`direction.md`“初始边界”）。
- 核心能力不读取 stdin、不打印 stdout、不弹出终端审批、不调用 `process::exit()`；审批与补充输入经 Runtime 命令与事件表达（`direction.md`“初始边界”；`CLAUDE.md`“架构红线”）。
- 内部领域类型不直接作为 Web 或手机端的外部协议；外部接入协议与 Runtime 领域类型分开。
- 本专题不负责 Loop 控制算法、Session 存储与恢复算法、Context 投影、Tools 执行框架、完整 Provider 协议，不设计具体调度算法或分布式调度（`direction.md`“初始边界”）。

### 候选机制与取舍

| 候选方向 | 解决哪些问题 | 适用条件与不适用场景 | 收益 | 代价与反例 | 证据 |
| --- | --- | --- | --- | --- | --- |
| 命令分阶段：入队、准入、开始、终态分开 | P03 | 适用：需要可核对的提交语义；不适用：单次同步调用 | 拒绝与失败可区分，不把返回值当完成 | 命令通道需有界并传播背压（E13）；各来源阶段命名不同 | E2、E9、E12、E30 |
| Session 活动槽协调 start 与 steer | P02、P04 | 适用：同一会话有并发输入；不适用：一次只运行一个会话且无并发 | 同会话串行、临时 steer 与排队可区分 | 跨会话公平性与容量仍需独立策略（E31） | E10、E31、E38 |
| 持久 inbox：steer/queue/control 与 next-turn/next-step | P02、P05 | 适用：运行中补充输入与下一轮排队；不适用：输入只在启动时给定 | 补充输入不丢失，可按阶段认领与退回 | 查重范围有限，不是全局幂等（E22）；需要 doorbell 式唤醒（E32） | E22、E32、E40 |
| 事件分层：持久日志、实时 emit、遥测、快照 | P03、P07 | 适用：多观察者与重连；不适用：单一同步结果 | 观察面各自语义清楚，不宣称全事件可靠 | 慢消费者与无界队列代价（E13）；无全局序号（E33） | E3、E11、E27、E33 |
| 交互按标识一次结算 | P05 | 适用：审批和用户问题可能重复或迟到；不适用：无外部交互 | 重复、未知与迟到处理确定 | 审批与补充输入生命周期不同，需分别建模（E26）；跨进程 deferred 有适用条件（E5） | E5、E14、E26、E36 |
| 取消分阶段：接受、协作令牌、宽限、强制、清理、终态 | P04 | 适用：可取消的长运行；不适用：不可中断的短任务 | 取消时延与清理结果可观察，不算作保证 | 宽限不保证时延（E16）；清理期需处理新输入与 successor（E34） | E4、E16、E24、E34 |
| 关闭分层：停止接纳、清理、持久化关闭、完成 | P04、P06 | 适用：需要优雅关闭的进程；不适用：进程退出即终止 | 清理完成可确认，不把超时当完成 | 多层机制与等待成本；进程强制退出仍可能丢清理（E28） | E17、E28 |
| 写前 claim 与恢复预算 | P04、P06 | 适用：跨重开恢复；不适用：无持久化的内存运行 | 能发现未完成执行，至少一次语义明确 | 结果不明的工具副作用需另行处理（E35）；旧任务需身份检查（E21） | E15、E18、E25、E35、E40 |
| 组合根选择能力，外观与 Factory 分离 | P01、P07 | 适用：需要替换 Loop 或能力实现；不适用：单一固定实现 | 消费方依赖契约，核心不依赖具体实现 | 需要注册表与精确所有权（E20、E21） | E20、E21、E39 |
| 观察与评价先正确性后效率 | P08 | 适用：需要核对路由、终态、清理；不适用：只做单元测试 | 错误先暴露，时延效率不与正确性混比 | 运行测量需要运行授权与基线（E8、E19、E37） | E7、E8、E19、E29、E37、E41 |

这些候选有明确反例与边界：OpenCode 没有独立 Run ID，不能把 Session ID 当多次运行的唯一标识（E30）；实时订阅不保证可靠投递，无界事件队列有慢消费者代价（E13、E33）；配置宽限不等于取消时延保证（E16）；关闭分批超时不等于清理完成（E17）；恢复只提供至少一次语义（E35）；审批与补充输入不能共用简化生命周期（E26）；没有来源给出调度效果或公平性的量化保证（E8、E19、E29、E37）。

### 来源接口组织与扩展点

来源事实（供设计对照，不直接复制）：

- Claude Code：SDK query 与 streaming input、CLI 子进程、权限 `canUseTool`、hooks、sessions 恢复与遥测；没有公开 Runtime 模块或固定源码树（E1、E2、E5、E6）。
- Codex：`ThreadManager`、`CodexThread`、`Submission`、`Session`、`SessionTask`、活动 Turn、审批等待者、`TurnStarted`/终态事件与 `ShutdownComplete`（E9—E18）。
- DeepSeek Harness：`AgentRegistry`/`AgentFactory`、`AgentHandle`、持久 inbox、`whenIdle`、user-approval 与 user-questions 服务、事件分型、bundle 组合根与进程关闭（E20—E29）。
- OpenCode：Session 服务、`SessionExecution`、`SessionRunCoordinator`、`SessionInbox`、Bus、Instance/Location、Permission/Form、`SessionRestart`（E30—E37）。
- Pi Agent：低层 `Agent`/Loop、`AgentSession`/`AgentSessionRuntime`、Durable Harness/Conversation/Submission/Task（E38—E41）。

来源没有形成统一的公共 Runtime 接口，命名与层次差异大；这些接口只作为设计对照，不作为本项目公共接口的依据。

## 两域评价（条件性）

五个来源均无运行验证，以下只形成评价框架（P08），不写量化承诺。表中的“出现即不通过”“全部”是正确性判定条件，不是量化承诺。

| 编号 | 维度 | 候选指标与方向 | 口径与限定 |
| --- | --- | --- | --- |
| M01 | 命令与路由正确性 | 被拒绝命令进入执行次数（出现即不通过）；错路由到其他会话或运行的次数（出现即不通过）；命令与运行关联缺失数 | 确定性检查；覆盖启动、继续、steer、queue、中断与关闭；对照命令与事件日志 |
| M02 | 终态与重复 | 同一运行终态发布次数超过一次（出现即不通过）；旧任务结算新运行的次数（出现即不通过）；终态缺失的运行数 | 确定性检查；覆盖取消、关闭、崩溃恢复与并发输入 |
| M03 | 交互结算 | 审批或补充输入被重复解决的次数（出现即不通过）；未知或迟到回复改变结果次数（出现即不通过）；交互请求无结算的等待数 | 确定性检查；审批与补充输入分别统计；覆盖取消、关闭与迟到回复 |
| M04 | 取消与关闭 | 取消被接受后终态与清理完成的观察完整率；取消后残留资源次数（出现即不通过）；关闭超时后资源未释放被报告为完成的次数（出现即不通过） | 确定性检查；区分宽限、强制 abort、清理与进程退出；不把宽限当取消时延 |
| M05 | 恢复与副作用 | 过期 claim 被发现的次数；恢复后重复执行未完成运行的次数；结果不明工具副作用被自动确认次数（出现即不通过） | 确定性检查；至少一次语义下统计重复，不承诺零重复；需固定 fixture |
| M06 | 事件与订阅 | 事件关联 ID 缺失数；作用域内序号错位数；慢消费者队列增长；实时订阅丢失不被报告的次数 | 确定性检查加静态资源观察；不宣称外部可靠投递；持久回放与实时订阅分别统计 |
| M07 | 慢消费者与多写者 | 慢消费者下内存或队列增长；同 Session 多写者冲突被发现的次数；清理期新输入丢失次数（出现即不通过） | 需要运行或模拟环境；已读来源缺少实测数据（E13、E6） |
| M08 | 调度效果与下游结果 | 等待时延、取消时延、吞吐、公平性、Runtime 附加成本；下游任务成功率与费用 | 需要运行授权、固定样本、基线与重复测量；当前证据不足，不作为量化承诺；静态测试不替代运行测量（E8、E19） |

指标冲突按正确性门槛优先解释：更低的取消时延、更高的吞吐或更低的资源占用不能抵消错路由、重复终态、重复结算、残留资源或失败被隐藏（E16、E17、E19、E29）。来源没有样本、基线、阈值或评价规程；在取得运行证据前只保留口径。

## 追踪与未决问题

- **问题追踪**：P01—P08 均映射到领域模型对象、场景、失效与需求方向；P08 对应评价框架 M01—M08；需求编号在需求基线阶段分配。

| 问题 | 主要对象 | 主要证据 |
| --- | --- | --- |
| P01 | 运行时、运行与 Turn、运行资源与所有权 | E1、E9、E11、E20、E21、E38、E39、E40 |
| P02 | 运行与 Turn、输入消息与收件箱、运行资源与所有权 | E2、E10、E13、E21、E22、E29、E31、E32、E38 |
| P03 | 命令、运行事件与订阅、运行与 Turn | E2、E3、E9、E11、E14、E27、E30、E33 |
| P04 | 取消、关闭与清理、恢复边界、运行与 Turn | E4、E16、E17、E18、E24、E25、E28、E34、E35、E40 |
| P05 | 交互请求、输入消息与收件箱 | E5、E14、E26、E36、E41 |
| P06 | 恢复边界、运行资源与所有权、运行事件与订阅 | E6、E7、E12、E13、E15、E23、E34、E35、E39、E40 |
| P07 | 运行时、运行资源与所有权、运行事件与订阅 | E6、E7、E8、E20、E21、E27、E29、E39、E41 |
| P08 | 评价框架 M01—M08 | E7、E8、E19、E29、E37、E41 |

- **未决问题与后续待办**（逐项写明来源、当前处置和重新纳入的条件）：
  - Run 的公共标识与终态模型：来源 P01、E37、E39、E41；OpenCode 无独立 Run ID，Pi Agent 未定公共 Run 标识；当前处置为在需求基线决定是否要求稳定运行标识与统一终态；重新纳入条件为需求基线明确或补充来源。
  - 公共事件与内部背压分层：来源 P03、P07、E13、E33；当前处置为区分持久事件、实时订阅与遥测，不承诺全事件可靠投递；重新纳入条件为需求基线确定交付边界。
  - 审批决定的稳定标识、超时与重复语义：来源 P05、E41；当前处置为要求按标识一次结算并登记超时缺口；重新纳入条件为补充来源证据或需求基线确定。
  - 跨 Session 调度、公平性与容量：来源 P02、E29、E31；当前处置为只承诺同会话协调，跨会话策略留作实现策略；重新纳入条件为需求基线或设计确认纳入。
  - 取消时延与关闭完成时限：来源 P04、E16、E17；当前处置为不写时延承诺，只要求阶段可观察；重新纳入条件为取得运行证据并确认指标。
  - 恢复的至少一次语义与外部副作用：来源 P04、E25、E35；当前处置为明确不承诺恰好一次，外部副作用另行处理；重新纳入条件为需求基线明确责任边界。
  - 来源笔记缺口：Codex 辅助实现 Blob、DeepSeek Harness Cordis 内部、OpenCode 多个 Blob、Pi Agent 部分 Blob、Claude Code 私有实现与动态文档；当前处置为按已读范围登记，不改写为已覆盖；重新纳入条件为取得同版本可读对象或补充来源并确认。
  - 无运行验证：所有时延、吞吐、公平性、资源占用与下游效果结论均无实测；当前处置为评价只保留口径；重新纳入条件为获得运行授权后按 M01—M08 设计与执行。
  - 不纳入的来源项：`direction.md`“初始边界”中不负责的内容（Loop 控制算法、Session 存储与恢复算法、Context 投影、Tools 执行框架、完整 Provider 协议、CLI/HTTP/平台交互、外部传输协议、认证授权、多租户、部署、具体调度算法与分布式调度）；当前处置为不作为本专题证据要求；重新纳入条件为方向范围修订并重新确认后。
