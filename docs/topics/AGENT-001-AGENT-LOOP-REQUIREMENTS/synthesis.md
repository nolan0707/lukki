# 综合

> 结论链接问题 P01—P07 与证据条目 E1—E48（定义见 [`evidence.md`](evidence.md)，来源笔记在 `docs/research/implementations/`）。条目区分来源事实与本质推导；候选机制不写成已确认设计。五个来源均无运行验证，所有行为描述来自静态源码阅读或官方文档，其中 Claude Code 没有公开 Loop 源码（E7）。

## 共用领域模型

以下概念是综合五个来源得到的本质推导，不直接等同于任一来源的实现；来源对象只作参考与证据。每个对象写明存在理由、必要性、身份与生命周期、与其他对象的关系和命名依据。

### 循环运行（Loop Run）

- **存在理由**：调用方发起一次“驱动工作到结束”的入口，并持有这次驱动产生的状态与结果；它对应问题 P01、P06。
- **必要性**：Pi Agent 的 `Agent` 用 ActiveRun 表示活动运行并拒绝并发 `prompt`（E39、E47）；OpenCode 的 SessionRunner 用执行 fiber 表示活动执行（E30）；Codex 的 `run_turn` 与 DeepSeek Harness 的 Turn 循环都由一个外层入口驱动。没有这个对象，取消、事件归属和“运行中不接受新驱动”就无处挂靠。
- **身份与生命周期**：一次驱动一个实例，随调用或活动执行产生，在结束事件或结果返回时结束；Pi Agent 的 Run 由一次低层调用和包装器 ActiveRun 表达，没有跨来源统一的公开类型（E40）。
- **与其他对象的关系**：包含一个或多个 Turn；读取输入；产生循环事件；引用取消信号。
- **命名依据**：名称表达“一次驱动循环”的行为，不指某个来源的类名（如 `Agent`、`SessionRunner`）。
- **来源事实**：E30、E39、E40、E47。

### Turn

- **存在理由**：把一段由同一触发输入引起的模型—工具往复归为一个工作单元，便于结束原因、输入归属和观察（P01、P04）。
- **必要性**：Codex 的 Turn 由准入触发并可含多个 Step（E9）；DeepSeek Harness 的 Turn 含零个或多个 Step 并有 live 终态（E18、E23）；Pi Agent 的 Turn 是一次助手响应加其工具结果，没有独立 Step（E40）；OpenCode 通用 `ai.loop` 没有 Turn 类型，持久化 Runner 的 Turn 由 durable Idle 消息划界（E29、E49）。没有 Turn，多个模型迭代的终止原因和输入提升规则无法归属。
- **身份与生命周期**：通常有 Turn 标识（Codex Turn ID、DeepSeek 的 live Turn、Pi 的 turn 事件）；在本次 Turn 的模型请求之前产生，在结束原因确定时结束；`max-tokens` 在 DeepSeek 中同一 Turn 内保持粘性（E23）。
- **与其他对象的关系**：属于一次循环运行；包含零个或多个 Step；next-step 输入进入当前 Turn 的下一 Step，next-turn 输入属于下一 Turn（E19）。
- **命名依据**：名称表达“由同一触发输入引起的一段模型—工具工作单元”，不规定它必须包含 Step；来源中的 Turn 只作对照。
- **来源事实**：E9、E18、E19、E23、E40。Claude Code 笔记记录公开 Turn 指一次模型输出及可能的工具执行和结果反馈，并声明不能与其他源码项目的 Turn、Step 直接等同（claude-code 笔记“公开 Loop 与控制流”）。

### Step

- **存在理由**：一次逻辑模型迭代，包含一次模型请求及其工具执行，是重试与续步判定的单位（P01、P03、P05）。
- **必要性**：Codex 的 Step/StepContext 是一次采样请求的快照（E9）；DeepSeek Harness 的 Step 是模型请求加工具执行，重试留在同一 Step（E18）；OpenCode 区分 Logical Step 与 Physical Attempt（E31）；Pi Agent 没有公共 Step 类型（E40）。若只有 Turn，重试是否消耗步数、长度截断是否影响下一步都无法表达。
- **身份与生命周期**：在一次 Turn 内顺序产生，重试不产生新的逻辑 Step；在模型响应处理完且工具批次结算（或确定无工具）后结束。
- **与其他对象的关系**：属于一个 Turn；包含一次或多次模型请求尝试；触发零个或一个工具调用批次。
- **命名依据**：名称表达“循环中的一步”，不预设必须对调用方公开。
- **来源事实**：E9、E18、E31、E40。

### 模型请求尝试（Attempt）

- **存在理由**：把一次实际发出的模型请求及其流式响应从逻辑 Step 中分出来，使重试、流提交和废弃边界有明确归属（P02、P05）。
- **必要性**：DeepSeek Harness 的 Attempt 有 start、chunk、end 事件，只有成功消息或失败 Attempt 先写入 Session 再发布 committed end（E21）；OpenCode 的 Physical Attempt 位于逻辑 Step 配额之外（E31）；Codex 重试位于单次 Step 的采样请求层（E12）；Pi Agent 笔记未出现 Attempt 概念。请求在发出时冻结、取消仍有效也只有在尝试这一层才能描述（E20）。
- **身份与生命周期**：每个 Step 内按顺序产生；以提交（committed）或废弃（abandoned）结束，失败是流终止原因、可与提交并存；已发出的请求不被后续输入改写（E20、E41）。
- **与其他对象的关系**：属于一个 Step；发出模型请求；产生流式事件；可能触发重试。
- **命名依据**：名称表达“一次实际尝试”，与逻辑 Step 区分。
- **来源事实**：E12、E20、E21、E31、E45。

### 工具调用批次（Tool Call Batch）

- **存在理由**：一次模型响应中的工具调用需要按规则启动、并行或顺序执行，并把结果按模型可见顺序回送（P03）。
- **必要性**：Codex 在响应完成前启动工具、响应结束后统一 drain，读锁并行、写锁串行（E11）；OpenCode 在模型流期间启动工具 fiber，下一 Step 前必须结算（E32）；DeepSeek Harness 用有界滚动池并让 exclusive 调用形成屏障（E27）；Pi Agent 默认并行但任何 sequential 工具使整批顺序执行（E46）。没有批次，并行规则与结果顺序无法表达。
- **身份与生命周期**：随一次模型响应中的工具调用产生；在全部调用结算后结束；结果按调用顺序提交（E27、E32、E46）。
- **与其他对象的关系**：属于一个 Step；包含多个工具调用；调用 Tools 能力；结果进入后续请求历史（E10、E22）。
- **命名依据**：名称表达“同一次响应的一批调用”，不规定调度实现。
- **来源事实**：E11、E27、E32、E46。

### 循环事件（Loop Event）

- **存在理由**：把流式增量、生命周期状态和最终结果交给调用方或观察者（P06）。
- **必要性**：DeepSeek Harness 区分实时流事件与 committed end（E21）；OpenCode 区分生命周期事件与临时增量，且只保证每个来源自身顺序（E37）；Codex 以 TurnComplete/TurnAborted 表达终态（E14）；Pi Agent 用 EventStream 发事件，`agent_end` 不等于所有监听器完成（E47）；Claude Code 的 `ResultMessage` 后仍可能有少量系统事件（E2）。单一返回通道无法同时表达这些区别。
- **身份与生命周期**：随 Step、Attempt、Turn 产生；增量事件是临时的，提交事件对应已进入历史或已确定的结果；终态事件后不保证没有迟到事件（E2）。
- **与其他对象的关系**：由循环运行、Step、Attempt 产生；引用 Turn、工具调用等标识。
- **命名依据**：名称覆盖从循环观察到的一切记录，不承诺可靠投递。
- **来源事实**：E2、E14、E21、E37、E47。

### 待处理输入（Pending Input）

- **存在理由**：Loop 每次推进前需要知道是否有新的用户输入要进入当前 Turn 的下一步或下一 Turn（P02、P07）。
- **必要性**：DeepSeek Harness 的 Inbox 区分 next-turn 与 next-step，首轮与后续 Step 的领取规则不同（E19）；Claude Code 运行中的输入排队并在工具结束后进入同一 Turn（E5）；Pi Agent 有 follow-up 与 steer 两个队列（E39）。输入队列由谁持有因来源而异（Loop 驱动器或相邻能力），持久化是否由 Session 承担也未在所有来源说明；“何时领取、进入哪个请求”是 Loop 的决策。
- **身份与生命周期**：由持有方标识，Loop 只按接口领取；领取后进入 Turn 或 Step 的输入集合。
- **与其他对象的关系**：由 Session 或 Loop 驱动器提供（因来源而异）；被循环运行在 Step 边界领取。
- **命名依据**：名称说明它是 Loop 即将读取的输入，不指存储形态。
- **来源事实**：E5、E19、E39。输入队列所有权归 Loop 还是相邻能力，是待需求与设计阶段确定的边界。

## 问题域

### 交互方与场景

交互方逐个来源从来源笔记枚举，再按“向 Loop 提供什么、从它得到什么”归并；来源未写明或未公开的地方标为缺口。

| 来源 | 来源中出现的交互方 | 证据定位 |
| --- | --- | --- |
| Codex | Session 准入与 RegularTask、模型客户端（采样请求）、Tools 路由器与并行调度、输入提交通道、事件订阅者（含 SSE 消费者）、取消令牌持有者、外部进程 | E8、E9、E11、E12、E13、E16 |
| DeepSeek Harness | Agent 工厂与生命周期服务、`ReactLoopAgent`（持有 Session、模型、Inbox、scope）、Session（历史、事件）、Tools 调度器、LLM 适配器、request-error 扩展、Assistant 流观察者 | E17、E19、E20、E21、E25、E26、E27 |
| OpenCode | SessionRunner 与运行协调器、`ai.loop` 客户端工具回调、Tools 运行时、模型传输、权限/问题交互方、事件订阅者、输入写入方 | E29、E30、E33、E34、E35、E37 |
| Pi Agent | `Agent` 包装器与调用方、模型边界、工具与 hooks（prepare/transform/after）、事件流监听器、follow-up/steer 输入方 | E39、E41、E43、E44、E46、E47 |
| Claude Code | SDK/headless 调用方、模型服务、内置与自定义工具、权限系统、hooks（PreToolUse/PostToolUse/PostToolBatch/Stop）、中断与输入排队方 | E1、E2、E3、E4、E5、E6 |

归并后的角色：

| 角色 | 向 Loop 提供或从中得到什么 | 各来源对应方 | 证据定位 |
| --- | --- | --- | --- |
| 驱动方 | 发起一次循环运行，取得结果或事件流；Pi Agent 还拒绝活动运行中的再次驱动 | Claude Code：SDK/headless 调用方；Codex：Session 准入；DeepSeek Harness：Turn 调用；OpenCode：SessionRunner 与协调器；Pi Agent：`Agent` 包装器 | E8、E17、E30、E39、E47 |
| 模型提供方 | 接收一次请求尝试并返回流式响应；重试策略因来源而异（位置见候选表），已确认的超时多为传输层或 Provider/SDK 的请求超时（E16、E38、E45） | 五来源均有；Codex 采样请求层、DeepSeek LLM 适配器、OpenCode 模型传输、Pi Agent 模型边界、Claude Code 模型服务 | E12、E20、E25、E35、E45 |
| 工具执行方 | 接收工具调用批次，返回结果、错误或取消；并行规则由 Loop 或 Tools 声明决定 | Codex 并行调度、DeepSeek Tools 调度器、OpenCode Tools 运行时、Pi Agent 工具与 hooks、Claude Code 权限与工具 | E3、E11、E27、E32、E33、E43、E46 |
| 历史与输入提供方 | 提供派生历史供请求快照使用，提供待处理输入，并接收已提交消息 | DeepSeek Harness：Session 与 `ReactLoopAgent` 持有的 Inbox；Codex：Session 历史；OpenCode：Session/Context；Pi Agent：包装器持有消息与输入队列；Claude Code：会话与输入排队 | E5、E10、E20、E21、E41 |
| 观察者 | 订阅流式增量、生命周期事件与终态；慢消费者与监听器异常的处理各异 | Codex 事件订阅者；DeepSeek Assistant 流观察者；OpenCode 事件订阅者；Pi Agent 事件流监听器；Claude Code SDK 消息流 | E2、E14、E21、E37、E47 |
| 取消发起方 | 请求取消当前运行；收到取消被接受与执行收敛的不同结果 | Codex 取消令牌持有者；DeepSeek 调用方 abort（默认清空 Inbox，可保留未开始输入）；OpenCode `interrupt`（以 `awaitIdle` 等待收敛）；Pi Agent AbortSignal；Claude Code `interrupt()` | E5、E13、E26、E34、E44 |

缺口：Claude Code 未公开 Loop 源码，其驱动方、取消与事件行为只来自公开文档与文章（E7）；OpenCode 通用 `ai.loop` 没有会话与输入队列，持久化行为只在 SessionRunner（E29、E30）；Pi Agent 低层 Loop 没有重试与整体超时（E45）。

### 场景与调用过程

1. 驱动方发起一次循环运行，Loop 从历史与输入准备 Turn。
2. 每个 Step 前读取待处理输入，固定模型、工具声明与上下文形成请求快照，发出模型请求尝试（E19、E20、E41）。
3. 流式响应以增量事件发布；成功消息或失败 Attempt 先追加到历史再发布 committed end，无法写入时为 abandoned（E21）。
4. 响应含工具调用时，按并行规则启动工具调用，在下一 Step 前结算，结果按调用顺序进入历史（E11、E27、E32、E46）；不含工具调用时 Step 结束，Turn 按停止条件结束或继续（E10、E22、E43）。
5. 停止条件包括无工具调用、工具要求终止、长度或 token 上限、最大 Turn 数或预算（Claude Code `max_turns` 按 Turn 计数，claude-code 笔记“公开 Loop 与控制流”；E2、E6）、失败与取消（E23、E29、E36）。
6. 失败在尝试层可重试（E12、E25、E35），普通工具错误作为结果回到模型（E15、E24、E33、E43），取消在运行中传播到模型流、待处理输入与已启动工具（E13、E26、E34、E44）。

### 结果

- 正常结束：模型不再请求工具，或工具结果要求终止（E10、E29、E43）。
- 受限结束：达到最大 Turn 数或预算、长度上限或输出长度上限，结果可区分（E2、E6、E23、E36）；长度上限时通用 Loop 不执行本批工具（E23、E36、E42），OpenCode 持久化 Runner 会结算未完成工具并在连续截断时续写（E36）。
- 失败结束：模型流错误、fatal 工具错误、调度器失败或包装器捕获的异常，形成错误结果并结束（E14、E24、E48）。
- 取消结束：形成取消终态；取消前已提交的内容保留，半截工具调用不执行（E14、E26）。

### 失效

- 旧尝试的迟到内容被当作新 Step 的结果：来源用 committed end、废弃与事件关联标识避免（E21、E14）。
- 运行中输入被误读为可改写已发出请求：来源在请求前固定快照（E20、E41）。
- 工具失败被伪装为成功输出或静默丢弃：来源转为 isError 结果或显式中止（E15、E24、E33、E43）。
- 取消后仍有工具或监听器在运行而被当作已完成：来源区分取消接受与静止，Codex 与 OpenCode 设有限宽限（E13、E34）；Pi Agent 只发出协作信号，监听器未完成不等同于静止（E44、E47）。
- 慢观察者或未等待监听器：Codex event 通道无界，Pi Agent 无界队列且 `agent_end` 不等于监听器完成（E16、E47）。
- 长度截断后继续执行工具造成状态不一致：DeepSeek Harness、OpenCode 通用 Loop 与 Pi Agent 不执行本批工具（E23、E36、E42），OpenCode 持久化 Runner 会结算未完成工具（E36）。

### 功能与非功能需求线索

- 功能：Turn/Step 推进、请求快照、流式响应提交、工具批次并行与顺序结果、停止条件分类、错误结果回送、重试扩展点、取消传播与收敛、事件上报（E9—E48）。
- 非功能：请求发出后不可改写；结果按调用顺序；事件按来源保序、不承诺全局顺序与可靠投递；已有宽限的来源设有限等待；异常不能使活动运行状态悬挂（E20、E21、E27、E37、E47、E48）。

## 解决方案域（条件性）

### 本质抽象

Loop 是“读输入与历史 → 固定请求 → 模型尝试 → 提交结果 → 工具批次 → 再判断”的迭代器；重试在尝试层，步数/预算/长度是停止策略，取消是贯穿三层的信号，事件是迭代过程中的观察输出。

### 正确性不变量

- 工具结果先进入历史才影响后续请求（E10、E22）。
- 请求发出后内容不被改写，取消信号仍有效（E20、E41）。
- 先写入历史再发布 committed end；无法写入的尝试被废弃（E21）。失败但已提交的尝试是否参与后续模型历史，来源未说明。
- 结果进入下一请求的顺序与模型调用顺序一致（E27、E32、E46）。
- 取消后不启动新的工具调用，已启动调用收敛后才报告完成（E13、E26、E34）。
- 运行结束后活动状态必须被清理，即使发生异常（E47、E48）。

### 设计约束

- `agent-loop` 只依赖 `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context`，不依赖 Runtime、CLI、HTTP 或具体 Provider（方向约束）。
- Loop 不感知前端交互，不读取 stdin、不打印 stdout、不调用 `process::exit()`。
- 运行外观、会话存储与恢复由相邻能力承担（E29、E30）；输入队列的所有权因来源而异，作为项目约束在需求与设计阶段确定。

### 候选机制与取舍

| 候选 | 来源 | 适用条件 | 代价与反例 |
| --- | --- | --- | --- |
| 请求在 Step 前冻结，运行中输入只进入后续 Step | DeepSeek、Pi Agent | 模型请求不可变、输入有明确边界 | 用户无法打断在途生成以改提示，只能取消后重发 |
| 重试位置与策略因来源而异：扩展点（DeepSeek request-error）、不自动重试（Pi Agent 低层）、Step 内或 Runner 重试模块内置分类与退避（Codex 采样层、OpenCode Runner） | DeepSeek、Pi Agent、Codex、OpenCode | 重试策略依赖错误分类与 Provider | 内置策略有固定次数与退避；扩展点无扩展时失败直接结束；不把固定次数和退避写成通用要求 |
| 响应完成前启动工具、下一 Step 前结算 | Codex、OpenCode | 降低工具延迟，需要并发控制 | 取消与错误时需要处理半截工具；Pi Agent 的响应完成后再执行与 sequential 规则属于另一候选 |
| 并行规则由工具只读/写或 sequential 声明决定 | Claude Code、Codex、Pi Agent、DeepSeek | 工具需要声明并发属性 | 声明缺失时默认顺序或并行不一，结果顺序需单独规定 |
| 长度上限时通用 Loop 不执行本批工具，让模型重新发起 | OpenCode 通用 Loop、Pi Agent；DeepSeek 粘性 max-tokens | 避免截断参数导致错误执行 | 需要模型重发；OpenCode 持久化 Runner 会结算未完成工具并续写 |
| 取消分阶段：请求取消、执行收敛、清理完成 | Codex、OpenCode、DeepSeek | 存在外部进程或后台工作 | 调用方需区分阶段；宽限数值是来源特定策略 |
| 事件按来源保序、增量与提交分开 | DeepSeek、OpenCode、Pi Agent；Codex 只有终态事件与无界通道 | 多个并发来源产生事件 | 不提供全局顺序；慢消费者需要独立处理 |

### 适用条件、代价与反例

- 上述候选都以“工具结果经历史回送”为前提；OpenCode 通用 `ai.loop` 在内存消息列表上操作（E29），不进入持久会话，提交边界退化为内存消息列表。
- 没有来源提供整体 Turn 超时（E16、E28、E38、E45）；不把超时写成 Loop 承诺。
- Pi Agent 低层 Loop 没有重试与异常转换，异常清理只在包装器（E45、E48）；说明清理责任放在哪一层是设计选择。

## 两域评价（条件性）

没有运行证据，只登记评价框架：后续契约验证与实现需用 Mock Model 与确定性工具检验请求不可变、提交边界、工具结果顺序、取消收敛与异常清理；指标为场景是否产生可观察的预期结果，不评价性能或模型质量。

## 追踪与未决问题

- P01 → 共用领域模型 Turn、Step、Attempt；E9、E18、E31、E40。
- P02 → 请求快照与提交边界；E5、E19、E20、E21、E41。
- P03 → 工具批次与结果回送；E11、E27、E32、E33、E43、E46。
- P04 → 停止条件与终态；E2、E6、E14、E23、E36、E42。
- P05 → 重试位置与取消分层；E12、E13、E25、E26、E28、E34、E35、E44、E47、E48。
- P06 → 循环事件与顺序承诺；E2、E14、E21、E37、E47。
- P07 → 与相邻能力的交界；E7、E16、E17、E19、E28、E29、E30、E38、E45。
- 未决问题：失败但已提交的 Attempt 是否参与后续模型历史，来源未说明（E21）；OpenCode 持久化 Runner 的截断行为与通用 Loop 不同，是否纳入需求待定（E36）；输入队列所有权归 Loop 还是相邻能力（E19、E39）；整体超时没有来源承诺（E16、E28、E38、E45）；Pi Agent 无 Step 公共类型（E40）对公共契约的影响待需求阶段判断。
