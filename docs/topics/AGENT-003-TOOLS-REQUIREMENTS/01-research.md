# AGENT-003：Agent Tools 需求调研

## 基本信息

- 专题编号：AGENT-003
- 专题名称：Agent Tools 需求调研
- 状态：调研审查（权威状态以 `control/STATUS.md` 为准）
- 关联研究计划：[`00-research-plan.md`](00-research-plan.md)
- 更新时间：2026-12-09

## 前置条件

`00-research-plan.md` 已由用户确认。本文以计划中的五个研究问题为边界，综合五份独立 Tools 案例。案例中的“已完成”只表示计划内覆盖动作、候选处置和缺口登记完成，不表示来源全部资料已读完，也不表示运行时保证已经验证。

本文区分源码事实、文档事实、静态测试源码、调研推断和项目约束。五个来源均未执行第三方构建、测试、脚本、网络服务或真实模型，因此本文没有第三方运行事实。候选需求用于后续设计讨论，不代表本项目已经选择公共接口、状态存储、调度器或外部协议。

## 要回答的问题

1. 工具声明、注册绑定、模型可见集合、调用、执行请求、执行结果、持久事实和执行资源分别是什么，Tools 与相邻能力的职责如何划分。
2. 工具怎样注册、发现、解析、校验和调用，能力变化时怎样保持模型所见声明与实际执行含义一致。
3. 执行准入、业务失败、系统故障、并发、取消、超时、进度、输出、资源清理、副作用和恢复分别需要什么语义。
4. 只读与有副作用、单调用与并行、短任务与长任务、本地与远程、有人监督与无人值守、单进程与恢复场景会增加哪些要求。
5. 哪些功能与非功能需求可以支持可替换实现、确定性测试、可观察性、兼容性、安全边界和资源控制。

## 术语与阅读约定

本文先使用通用描述，再对照来源中的准确名称。相同名称不表示跨项目等价。

| 术语 | 本文含义与边界 |
| --- | --- |
| 工具声明 | 名称、描述、输入结构、可选输出结构以及发现或加载提示。DeepSeek Harness 的 `ToolDefinition` 同时含执行入口；Pi Agent、Codex 和 OpenCode 则在不同程度上分离声明与执行器。 |
| 注册绑定 | 注册表中名称或命名空间到执行器、修订和能力元数据的关系。注册不表示模型已看见，也不表示调用已获批准。 |
| 模型可见与程序可调用 | 模型可见是声明进入指定模型请求；程序可调用是某个程序入口可以发起调用。Pi Agent 的 registered、active/declared、callable 说明这些集合可以不同。 |
| 请求级声明—执行快照 | 一次模型请求所见声明与对应执行绑定的确定关系。对象身份、不可变注册表或修订号都可实现，不能把 Pi Agent 的声明差异记录误称为不可变执行快照。 |
| 原始工具调用 | 模型或程序给出的调用 ID、名称、原始载荷和来源。流式片段、完整调用和通过校验的调用是不同状态。 |
| 执行请求 | 完整调用与最终参数、声明—执行快照、执行所有者、取消和观察上下文结合后的内部输入。它仍不表示副作用已发生。 |
| 实际执行尝试 | 一次具体本地 dispatch、客户端请求或远程请求。重试形成新的尝试并关联原逻辑调用，不能改写第一次尝试的事实。 |
| 执行所有者 | 实际负责动作的本地 handler、宿主客户端、扩展执行器、远程 server 或模型服务。模型服务已执行工具不得再进入本地执行。 |
| 宿主、Provider 与组合根 | 宿主是嵌入 Agent 能力的应用程序；Provider 是模型服务提供方，hosted 表示由该服务方托管执行；Composition Root（组合根）负责选择并连接具体实现。 |
| SDK、CLI 与 DSL | SDK 是软件开发工具包，CLI 是命令行界面，DSL 是面向特定领域的声明或构造语言。它们都是接入方式，不是内部领域语义本身。 |
| dispatch、handler 与 settle | dispatch 是把调用分发给执行器，handler 是具体处理器，settle 表示异步执行已经以成功或失败落定；settle 不表示外部资源已经释放。 |
| transcript 与 loadout | transcript 是模型消息历史记录，loadout 是某个入口当前加载的工具集合；二者都不等于注册表或权限集合。 |
| Fatal | 宿主或批次无法按普通工具结果继续的致命故障。Fatal 可以向上传播，但不得吞掉已结算结果或伪装成普通业务失败。 |
| defect 与 Durable | defect 是 OpenCode 使用的非预期执行缺陷分类，区别于普通工具错误；Durable 是其持久执行机制名称，当前证据明确为 at-least-once（至少一次），不是恰好一次。 |
| 执行结果 | 一次尝试的成功值或失败，以及执行阶段、是否开始、结果确定性等信息。结果返回不等于持久化完成或资源释放。 |
| 结果投影 | 面向程序、模型、界面、日志、外部协议、持久存储或遥测的结果表示。投影可以选择、转换、截断或外化字段，不能互相冒充完整事实。 |
| 准入与审批 | 执行前的规则、hooks、人工或自动决策。可见性不是权限，`canUseTool` 一类条件回调也不一定是全量审计点。 |
| 前置与后置钩子（hooks） | 前置 hooks 在执行前允许、拒绝或按契约修改输入；后置 hooks 在执行后观察、拒绝或修改结果投影。后置修改不能撤销副作用。 |
| 进度与长任务 | 进度是活动期观察；长任务是被独立任务 ID 和所有者继续跟踪的工作。任务接受、进度、最终成功和资源释放互不等价。 |
| 协作取消、abort 与强制中断 | 协作取消要求执行器响应信号并停稳；abort 是中止某个框架任务；强制中断停止某个框架任务或等待。三者都不自动证明子进程、连接、文件或远程任务已经清理。 |
| 结果未知 | 已有调用或执行迹象，但无法确定是否开始、是否完成或外部结果是什么。结果未知不能当成未开始，也不能伪造成成功。 |
| 失败关闭 | 必需的定义、参数、并发分类、审批或安全检查无法完成时，不放行、不默认并行；具体回退为拒绝还是互斥必须明确。 |
| 执行事实与 best-effort 观察 | 执行事实是调用和结果结算的权威记录；best-effort（尽力而为）观察允许延迟、有界丢弃或缺失，缺失不能反推调用未发生。 |
| 本质推导 | 从设计问题、失效或不变量推出的要求，不冒称某个来源已经实现。 |
| 项目约束 | 本项目既定架构和工作方式带来的限制，例如能力 Crate 不依赖 Runtime、核心能力不直接操作终端。 |

## 设计问题与失效分析

Tools 的核心问题不是提供多少内置工具，而是把模型或程序的调用意图转化为可追踪的执行，同时不在声明变化、并发、失败、取消和恢复中歪曲实际发生的行为。

| 编号  | 使用场景                       | 设计问题                       | 典型失效                                                      | 失效后果                               | 关联不变量       | 关联需求与约束                 |
| --- | -------------------------- | -------------------------- | --------------------------------------------------------- | ---------------------------------- | ----------- | ----------------------- |
| P01 | 本地、远程和模型服务已执行工具并存          | 怎样区分声明、调用、执行请求、执行所有者和结果事实？ | 把模型服务已执行结果再次交给本地 handler。                                 | 重复副作用，权限、取消和资源语义被归给错误的执行者。         | I01、I10     | F01、F16；C01、C02         |
| P02 | 注册表、曝光策略和声明在多次模型请求间变化      | 旧调用怎样继续对应模型实际见到的定义？        | 只按名称实时查找，旧请求落到同名新实现。                                      | 模型看到 A、实际执行 B，参数与权限契约错配。           | I01、I02     | F01、F02；N01、N07         |
| P03 | 流式片段、完整调用、程序调用和重复 ID 同时出现  | 何时才能形成待校验调用和执行请求？          | 执行截断参数，或把相同 ID 的不同调用合并。                                   | 错误动作、结果错配、审计失真，嵌套入口绕过准入。           | I03、I04     | F03、F04、F05、F19；N01、N02 |
| P04 | 参数、结果和 hooks 都可变化          | 怎样保证实际执行值和成功结果符合声明？        | 校验后改参不重验；声明 output schema 却不检查；后置改写造成投影矛盾。                | 畸形输入产生副作用，无效结果被当成功，不同消费者看到相互冲突的事实。 | I04、I05、I13 | F05、F06、F07；N03、N06；C03 |
| P05 | 单调用失败、批次基础设施故障和宿主 Fatal 交错 | 不同失败怎样分别结算并保留已有事实？         | 所有异常压成字符串；一个失败吞掉兄弟结果；Fatal 被伪装成普通业务失败。                    | 模型得到错误反馈，已提交事实丢失，自动策略误判。           | I06         | F08、F10；N01、N02、N03         |
| P06 | 同批调用需要并行、互斥和确定历史顺序         | 谁可以重叠，互斥作用于哪里，结果按什么顺序交付？   | 默认全部并行；分类失败仍并行；完成顺序直接成为历史；锁被误当全局约束。                       | 数据竞争、资源冲突、历史不确定、队头等待或资源耗尽。         | I07、I14     | F09、F10；N01、N05         |
| P07 | 长任务有进度、后台化、远程任务和迟到更新       | 怎样观察活动状态而不提前宣布完成？          | settle 后 update 改结果；进度当日终；后台占位当成功；任务 ID 与调用 ID 混用。        | 状态倒退、恢复错配、消费者漏掉最终结果。               | I03、I11     | F04、F11、F12；N04、N05     |
| P08 | 取消、业务超时、强制中断和资源清理同时存在      | 每种停止操作具体承诺什么？              | 只发 signal 就报告全部停止；等待不配合工具无限阻塞；abort 后迟到结果覆盖终态。            | 无限等待、资源泄漏、状态覆盖，误以为副作用未发生。          | I08、I14     | F13、F14；N02、N05         |
| P09 | 有副作用的调用在断线、崩溃或恢复后结果不明      | 何时可以重试，怎样表达不确定性？           | 将 unknown 当 not-started；仅凭 replay/idempotent 字段自动重放；伪造成功。 | 重复写入或重复付款，历史与外部状态长期不一致。            | I06、I09     | F15、F21；N02、N03、N06         |
| P10 | 结构值、模型内容、界面、日志、持久记录和大型输出并存 | 怎样为不同消费者投影并公开信息损失？         | 把日志文本当权威结果；静默截断；持久消息被当完整 outcome；外化失败仍返回虚假路径。             | 信息丢失、模型与程序判断分叉、无法恢复或审计。            | I05、I12     | F07、F17、F18；N04、N07     |
| P11 | 权限、审批和进程内扩展干预执行            | 怎样控制开始和结果接受而不制造虚假安全边界？     | 可见即许可；缺审批通道仍执行；把扩展当沙箱；事后改写被当回滚。                           | 未授权副作用、审计缺口、不可信代码扩大权限。             | I01、I13     | F06、F07、F20；N03、N06     |
| P12 | 外部协议与 hosted 结果进入内部模型      | 怎样隔离名称、schema、载荷、传输和协议差异？  | 外部全限定名或 SDK 语言类型直接成为核心领域类型；远程错误被误当本地业务失败。                 | 核心被协议绑死，兼容、取消和恢复语义错误。              | I10、I12     | F16、F17、F22；N07；C01、C02     |
| P13 | 无真实模型的确定性验证和运行观察           | 怎样复现竞争、失败和恢复，并保留可解释证据？     | 只测成功路径；用遥测代替执行事实；只计 execute 时间却称端到端时延。                    | 回归不可复现，竞争与丢失窗口不可诊断。                | I15         | F20；N02、N04、N07；C01     |
| P14 | 并发、队列、输出、重试和文件保留持续累积       | 怎样限制资源成本并公开溢出？             | 无上限调度或输出；溢出和丢弃不可见；保存与清理成本被忽略。                             | 内存、上下文、文件或外部服务资源耗尽。                | I12、I14     | F09、F12、F18；N05、N06     |

### 使用场景如何改变要求

最小闭环需要保持调用身份、声明—执行一致性、最终参数有效性、逐调用结算和结果关联。以下场景不会取消这些基础保证，而会激活额外机制。

| 使用场景      | 新增或放大的失效风险            | 要求变化                      | 关联需求与约束         |
| --------- | --------------------- | ------------------------- | --------------- |
| 只读工具      | 错误只读声明仍可能掩盖真实写入       | 注解只能指导调度；若需要强制隔离，另需部署机制   | F09；N06         |
| 有副作用工具    | 失败、断线和重试造成重复效果        | 区分执行前失败与结果未知，重试需要外部安全依据   | F08、F15、F21；N03     |
| 单个与并行调用   | 资源冲突、结果乱序、兄弟结果被吞      | 明确并发安全、互斥作用域、独立结算和交付顺序    | F09、F10；N01、N05 |
| 短任务与长任务   | 进度或后台占位被误当最终成功        | 进度限活动期；长任务另有身份、所有者和最终通知   | F11、F12、F14     |
| 本地与远程执行   | 本地保证被错误外推到远端          | 保留执行所有者，适配器公开远程能力损失和不确定性  | F15、F16、F22；N07；C02 |
| 有人监督      | 审批缺失、来源不明、审批后输入改变     | 决策来源可追踪，必需审批失败关闭，最终输入重验   | F06、F20；N03、N04 |
| 无人值守      | 仅按错误文本自动重试，系统故障被当业务失败 | 使用机器可判定阶段和确定性，限制自动恢复与资源预算 | F08、F15、F21；N03、N05 |
| 单进程与跨进程恢复 | 无结果被当未开始，持久投影被当完整结果   | 保存足够的执行事实，区分未开始、已知终态和未知   | F15、F17；N01、N02 |
| 大型或不可信输出  | 静默截断、内容越权、全文保存失败      | 公开投影变化和资源状态，外部内容不自动获得指令权限 | F17、F18；N05、N06 |

## 验收前需要弄清楚什么

1. 请求级声明与执行绑定采用对象身份、不可变注册表还是修订号，恢复时怎样重建。
2. 输入和输出支持哪些 Schema 子集、 coercion、默认值和非 JSON 值，不能完整校验时是拒绝还是显式降级。
3. 是否允许 hooks 或审批改参；若允许，原输入、最终输入、修改来源和重新校验怎样记录。
4. 机器错误模型需要哪些最小维度，Fatal 与普通工具结果怎样共存，批次部分结果怎样交付。
5. 并发安全按工具、参数还是资源判断，互斥与队列作用于哪个范围，跨请求和跨进程不作什么保证。
6. 取消和超时分别覆盖审批等待、执行等待还是资源清理，强制停止需要哪些执行器与资源回执。
7. 长任务、持久恢复和无人值守是否进入目标部署；若进入，任务所有者、幂等、查询、去重和对账怎样实现。
8. 哪些结果字段进入程序结果、模型历史和 Session，完整结构值是否另存，大输出外化由谁保留和清理。
9. 如何用可控时钟、信号、调度、hooks、存储和执行器故障注入验证竞争与恢复，而不访问真实模型。
10. 核心契约怎样保持不依赖 Loop、Runtime、CLI 或具体 Provider，并由组合根选择审批、持久化和外部适配。

## 资料与证据

<!-- research-workflow: research-sources -->

| 来源 | 固定源码版本 | 动态资料读取日期 | 覆盖方式 | 覆盖结论 | 覆盖缺口 | 实际阅读范围 | 证据类型 | 支持的结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [deepseek-harness](../../research/implementations/deepseek-harness/agent-tools.md) | `841f76d3c51966375ebed9b25512ebce4ac02079` | 不适用；未采用动态资料 | 固定版本路径核对 | 明确缺口（`explicit_gap`） | 超时 README 与测试 blob 缺失；Schema 和部分测试定向选读；程序化工具调用、模型上下文协议（MCP）与模型服务已执行工具未展开；无运行验证 | Tools 契约、注册、ToolStep、Pipeline、Batch、Schema、事件、官方文档、Loop/Session 交界及 timeout-policy | 固定版本源码与文档事实、静态测试源码；无运行事实 | 声明对象身份、冻结参数、输出校验、保守并行、顺序提交、协作取消、结果未知恢复 |
| [claude-code](../../research/implementations/claude-code/agent-tools.md) | 不适用；未读取私有实现源码 | 2026-12-09 | 官方目录筛查与直接相关正文阅读 | 明确缺口（`explicit_gap`） | 私有实现不可见；无统一页面快照和完整兼容矩阵；其他语言未读；无运行验证；Code Mode experimental（实验性）、OpenTelemetry（OTel，开放遥测）tracing beta（测试版） | 完整读取英文 `llms.txt` 1—440 行并筛查 220 页，采用 25 份目录或正文资料，覆盖 custom tools、SDK、tool search、MCP、权限、hooks、长任务和遥测 | 动态官方文档事实；无私有源码事实、无运行事实 | 注册/可见/准入分离、完整调用、权限与 hooks、外部执行所有者、断线不确定、长任务和结果多视图 |
| [pi-agent](../../research/implementations/pi-agent/agent-tools.md) | `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 不适用；未采用动态资料 | 固定版本路径核对与定向阅读 | 明确缺口（`explicit_gap`） | 五份固定 blob 缺失；嵌套调用补充实现和测试未读；远程与恢复未展开；无运行验证 | `packages/agent` 低层契约与批次、`packages/ai` 校验和 transcript、coding-agent 注册、曝光和当前加载集合（loadout）、官方文档和测试 | 固定版本源码与文档事实、静态测试源码；无运行事实 | 声明与 loadout、参数副本、三集合可见性、双顺序、进度生命周期、hooks 改参和 outputSchema 反例 |
| [codex](../../research/implementations/codex/agent-tools.md) | `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 不适用；未采用动态资料 | 固定版本路径核对与定向阅读 | 明确缺口（`explicit_gap`） | `spec_plan.rs`、`registry_tests.rs`、`mcp_tool_call.rs` 缺失；未证明统一 JSON Schema 校验；无运行验证 | 共享 `codex-tools`、Core Router/Registry/ToolCallRuntime、handlers、protocol、审批、Session/采样交界及 R01—R32 阅读记录 | 固定版本源码事实、静态测试源码；无运行事实 | 执行所有者、路由快照、错误分层、运行时互斥、取消责任、结果接受与历史分离、best-effort 观察边界 |
| [opencode](../../research/implementations/opencode/agent-tools.md) | 主要 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 本次未使用 | 不适用；未采用动态资料 | 固定版本路径核对与定向阅读 | 明确缺口（`explicit_gap`） | projector、to-llm-message、history 和三份 AI 测试 blob 缺失；补充输出测试未读；通用互斥、业务超时、重试和背压未形成结论；无运行验证 | 通用 AI 工具运行时、Core 注册与 Snapshot、Session Runner、schema、hooks、Durable、输出限界和直接测试 | 固定版本源码与规范事实、静态测试源码；无运行事实 | 三层职责、声明—执行配对、校验回退、临时进度与持久终态、Provider 已执行结果、at-least-once 恢复 |

五个来源的详细候选采用或排除、实际阅读位置和继续条件见案例及 [`control/sources.json`](control/sources.json)。固定树中的 blob 缺失表示资料无法取得，不表示文件或能力不存在。静态测试只说明作者写入的预期，不表示测试已经通过。

## 业界方案比较

### 实际入口与分层

| 来源 | 实际入口与实现层次 | 状态与事实所有权 | 不能跨层外推的结论 |
| --- | --- | --- | --- |
| DeepSeek Harness | `ToolsService` 组合注册和作用域；`ToolExecutionPipeline` 处理单调用；`executeToolBatch` 处理并发和提交；Loop 捕获 ToolStep；Session 保存 `tool/call`、`tool/result` | 注册表持当前定义，ToolStep 持声明对象，执行对象持冻结参数，具体工具持副作用，Session 持持久投影 | 无 Session 的批次可独立成立；Session 不能重建规范 `value`；本地根注册表语义不能直接外推 PTC/MCP |
| Claude Code | 公开资料分宿主 SDK、CLI 子进程、工具发现、权限/hooks、执行、结果与长任务层；没有公开私有 Dispatcher 源码 | 宿主、CLI、远程 server 和模型服务分别持有执行状态；transcript、消息、后台通知和 telemetry 是不同视图 | 公开行为链不是私有类调用链；普通 SDK 权限顺序不覆盖所有 mods/管理配置；客户端文档不能证明 server 行为 |
| Pi Agent | `packages/agent` 负责声明差异、校验、hooks、批次和结果；`Agent` 持有状态包装；coding-agent 负责注册、loadout 和扩展 | transcript 持模型声明历史，context.tools 持当前可执行集合，Agent 持活动 Run，AgentSession 持注册与曝光 | coding-agent 的曝光不是低层核心要求；声明恢复不是执行恢复；`replay` 字段未证明持久执行器存在 |
| Codex | `codex-tools` 提供共享契约；Router 固定每次采样声明与注册表；Registry 分发；ToolCallRuntime 负责任务、互斥和取消；handler 执行；Session drain 写历史 | StepContext 持 Router，Registry 持执行器，ToolCallState 持调用状态，ActiveTurn 持动态调用，Session 持历史，外部系统持副作用 | ToolOrchestrator 不是所有工具的统一执行器；RwLock 不跨运行时；best-effort `ExecutedToolCalls` 不是恢复账本 |
| OpenCode | 通用 AI 层执行内存工具；Core 注册表和 Snapshot 处理请求策略；Session Runner 用并发执行单元（Fiber）和持久事件执行、取消和恢复 | Core 持可变注册与请求快照，Publisher 持调用状态，Session 事件持 Called/Durable/Success/Failed，外部资源由具体工具或 Provider 持有 | 三层不能合并；通用无上限并发不是 Core 的资源策略；Durable 有条件且 at-least-once，不是 exactly-once |

### 纵向机制比较

每行只记录一个来源、一个实现层和一个比较环节。实际机制来自案例；收益和代价另表评价。

| 来源 | 实际实现层次 | 比较环节 | 实际机制 |
| --- | --- | --- | --- |
| DeepSeek Harness | ToolsService / ToolStep | 声明—执行一致性 | ToolStep 捕获定义对象，执行时检查声明身份，dispatch 前再解析当前来源；无法保持同一对象则拒绝。[案例](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析) |
| DeepSeek Harness | Pipeline | 参数与前置 hooks | 参数无损快照并深冻结，前置决策不能改参；`defineTool` 提供 DSL 校验，原始 `ToolDefinition` 不自动获得。[案例](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录) |
| DeepSeek Harness | Pipeline | 输出与后置 hooks | 成功值校验并投影；替换成功值需重验；失败不能被后置策略偷换为成功值。[案例](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析) |
| DeepSeek Harness | Batch | 并发与结果顺序 | 只有并发分类精确为 `true` 才并行，其余互斥；滚动池和屏障限制重叠，按模型顺序提交连续就绪前缀。[案例](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析) |
| DeepSeek Harness | Pipeline / timeout-policy | 取消与超时 | 核心等待 body settle；独立 wrapper 实施 deadline 并替换超时结果，仍等待原 Promise；Session repair 区分未开始与结果未知。[案例](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录) |
| Claude Code | 公开声明与发现层 | 模型可见性 | 注册后经连接、schema/name 过滤和 tool search 延迟加载才进入模型上下文；可见性与权限分别评估。[案例](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析) |
| Claude Code | 公开权限与 hooks | 执行准入与输入修改 | Pre 可 allow/deny/ask/defer/替换输入，权限链另行评估；`canUseTool` 只在需要 prompt 时调用，不是全量审计点。[案例](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析) |
| Claude Code | 公开 hooks / mods | 后置干预与信任 | Post 可改模型输出；mod 可短路、改写、直接回答或显式重试；事后改写不回滚，进程内扩展不是沙箱。[案例](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析) |
| Claude Code | 公开 MCP 交界 | 重试与结果不确定 | 断线后只对声明只读或幂等的 pending 调用按文档自动重放一次，其他调用可能已经执行；注解不是副作用证明。[案例](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析) |
| Claude Code | 公开长任务与遥测 | 任务和观察事实 | 本地后台与服务端 MCP task 分所有者，占位与最终通知分开；决策、执行、权限等待和 telemetry 分视图，遥测可丢失。[案例](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析) |
| Pi Agent | 低层 agent / ai | 声明变化与参数 | transcript 重放声明，context.tools 持可执行集；参数副本经 coercion 校验后进入 before，声明历史不等于执行快照。[案例](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析) |
| Pi Agent | 低层 hooks | 改参反例 | before/tool_call 在校验后可改参且不重验；扩展可因此制造不符合声明的执行输入。[案例](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录) |
| Pi Agent | 低层结果管线 | 输出校验反例 | 有 `outputSchema` 字段，但已读执行路径不做运行时输出校验；`structuredContent` 不进入 ToolResultMessage。[案例](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录) |
| Pi Agent | 低层批次与事件 | 并发、顺序和进度 | 默认并行，任一 sequential 使整批顺序；end 按完成序，结果消息按源序；settle 后迟到 update 被忽略。[案例](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析) |
| Pi Agent | coding-agent | 曝光与扩展边界 | registered、active/declared、callable 分离，曝光决定入口；扩展与工具同进程、同 OS 权限运行。[案例](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析) |
| Codex | 共享契约 / Router | 执行所有者 | ToolSpec 可声明 hosted WebSearch，但只有指定调用转本地 ToolCall；hosted 响应不进入本地分发。[案例](../../research/implementations/codex/agent-tools.md#实现分层) |
| Codex | Registry / handlers | 参数与错误 | 原始 payload 延迟到 handler 解析，Serde 反序列化辅助函数映射部分参数错误；名称、payload 兼容和 Fatal 分开，未证明统一 Schema 校验。[案例](../../research/implementations/codex/agent-tools.md#实际阅读记录) |
| Codex | ToolCallRuntime | 并发互斥 | 工具级并行能力配合每次运行时读写锁（`RwLock`），默认不支持并行；锁不跨运行时，也不是数值并发上限。[案例](../../research/implementations/codex/agent-tools.md#实现分层) |
| Codex | ToolCallRuntime / DynamicHandler | 取消与终态 | 普通任务可 abort，动态工具声明自行结清；取消与回复竞争只完成一次是静态测试意图，Tokio abort 不证明外部资源停止。[案例](../../research/implementations/codex/agent-tools.md#端到端调用与结果流) |
| Codex | Registry / ExecutedToolCalls | 结果接受与观察 | Pre 控制开始，Post 可拒绝或替换模型结果，OnceLock 防重复终态；调用元数据 best-effort、有界且可缺失。[案例](../../research/implementations/codex/agent-tools.md#状态与事实所有权) |
| OpenCode | 通用 AI runtime | codec 与批次 | 支持多种 Schema；原始 JSON Schema 输入直接通过；`runTools` 无上限并发并保持结果顺序。[案例](../../research/implementations/opencode/agent-tools.md#技术方案系统分析) |
| OpenCode | Core Snapshot | 声明—执行配对 | 每次请求固定 definitions 与执行器；hook 后按对象身份和名称映射，无法映射的新定义被丢弃。[案例](../../research/implementations/opencode/agent-tools.md#技术方案系统分析) |
| OpenCode | Core runtime | 输入输出结算 | before 在 decode 前；输入失败不执行，输出 encode/settle 失败不成功，after 后再规范化；原始 Schema codec 构造失败可回退。[案例](../../research/implementations/opencode/agent-tools.md#实际阅读记录) |
| OpenCode | Session Runner / Publisher | 权限、进度与终态 | 普通 Tool.Error、权限拒绝、interrupt 和 defect 分开；Input delta/Progress 临时，Called/Durable/Success/Failed 持久。[案例](../../research/implementations/opencode/agent-tools.md#技术方案系统分析) |
| OpenCode | Durable / ToolOutput | 恢复与输出限界 | Durable 以 start/data/wait/cancel 支持有条件接管，明确 at-least-once；输出有界预览、全文外化和保存失败回退。[案例](../../research/implementations/opencode/agent-tools.md#技术方案系统分析) |

### 收益、代价与证据边界

以下评价是调研推断，不是来源的自我评价。

| 来源与比较环节 | 主要收益 | 主要代价 | 证据边界 |
| --- | --- | --- | --- |
| DeepSeek Harness：声明快照 | 防止旧声明落到同名替换对象 | 快照、注册和对象身份增加协调成本 | 仅固定版本本地核心；远程路径未读 |
| DeepSeek Harness：参数与输出 | 审批、日志和执行可共享同一参数，成功值与模型内容可一致演进 | 构造层选错会绕过 DSL 参数校验，严格 JSON 限制值域 | Schema 定向选读，无运行验证 |
| DeepSeek Harness：并发与取消 | 默认保守，历史确定，核心与超时策略可分离 | 连续前缀有队头等待；不配合工具会延长等待 | 默认上限 10 是产品策略；外部资源状态未知 |
| Claude Code：动态发现与权限 | 支持大规模目录，能在副作用前控制并反馈模型 | 注册、可见、可执行列表不同，多决策源增加审计复杂度 | 动态文档事实，私有实现不可见 |
| Claude Code：长任务与重试 | 区分本地和远程任务，限制无差别重试 | 统一“后台完成”会丢失状态；注解仍需外部对账 | server 行为未验证；远程恢复依赖 server |
| Claude Code：结果与遥测 | 不同消费目的有独立视图，权限等待与执行可分别观察 | 原始、模型、结构和遥测可能分叉 | tracing beta；产品上限不是通用数值 |
| Pi Agent：声明与参数管线 | 声明历史和执行 loadout 解耦，参数副本减少原消息污染 | 声明差异不等于不可变快照；校验后改参破坏最终输入保证 | 动态补充测试缺失；改参是反例 |
| Pi Agent：并发与进度 | 同时支持实时完成事件和确定历史，阻止迟到 update 改结果 | 整批 sequential 保守，消费者需区分双顺序 | 无统一并发上限证据；忽略 update 不表示工作停止 |
| Pi Agent：曝光与扩展 | 可隐藏声明而保留程序调用 | “可用”语义和信任边界更复杂 | 产品层机制；同进程扩展不是权限隔离 |
| Codex：路由与错误分层 | 支持 hosted、本地和多形状调用，失败点较明确 | 参数错误较晚，适配器需正确映射；部分失败路径 call id 有特例 | spec_plan 与 MCP 下层缺失；未证明统一校验 |
| Codex：互斥与取消 | 共享和互斥调用可同批独立结算，动态工具可自行结清 | 写锁可能覆盖长准入和结果路径；实现者须选择正确取消契约 | 锁不跨运行时；测试未运行；外部资源未知 |
| Codex：结果接受与观察 | Pre/Post 分离开始和结果接受，观察记录成本有界 | Post 不回滚；记录可缺失、失效或截断 | best-effort 记录不是恢复或 exactly-once 证据 |
| OpenCode：请求 Snapshot | 注册变化不改写旧请求，hook 重命名仍可映射原执行器 | 深拷贝、身份映射和新定义丢弃增加调试成本 | 投影内部实现未读 |
| OpenCode：Runner 与 Durable | 区分业务失败和控制失败，支持有条件长任务接管 | 能力条件多，两段结果增加消费者理解成本 | 明确 at-least-once；崩溃重复副作用仍可能 |
| OpenCode：并发与输出 | 低层闭环轻量，模型预览有界且可保留全文 | 无上限并发外移资源压力，外化文件增加生命周期成本 | 数值是产品策略；清理和性能无运行证据 |

## 本质建模与正确性不变量

### 抽象对象与职责

以下是语义对象，不预设 Rust 类型或模块数量，也不要求每个实现都建立同样多的对象。

| 抽象对象       | 需要表达的信息                            | 不应混入的含义                |
| ---------- | ---------------------------------- | ---------------------- |
| 工具声明       | 名称、描述、输入/可选输出结构、发现提示和声明修订          | 某次调用、已批准状态或实际资源        |
| 注册绑定       | 执行器、注册身份或修订、信任和能力元数据               | 模型已可见或权限已批准            |
| 可见/可调用视图   | 指定请求或程序入口的声明集合、发现状态和不可用原因          | 操作系统权限或审批结果            |
| 请求级声明—执行快照 | 模型所见声明与执行绑定的确定关系                   | 后续同名注册的静默替换            |
| 原始工具调用     | 调用 ID、名称、原始载荷、来源和完整性状态             | 参数已校验或执行已接受            |
| 执行请求       | 完整调用、最终参数、快照、执行所有者、取消和观察上下文        | 副作用已经发生                |
| 实际执行尝试     | 一次 dispatch 或远程请求、尝试 ID、开始与结束、重试来源 | 逻辑调用与外部副作用恰好一次         |
| 执行结果       | 成功结构值或失败、错误阶段、是否开始和结果确定性           | 持久化完成或资源释放             |
| 结果投影       | 程序、模型、界面、日志、外部协议、持久和遥测视图           | 任一视图就是完整原始事实           |
| 进度与任务      | 活动期 update；长任务另有任务 ID、所有者、占位和通知    | 进度即成功、后台接受即终态          |
| 执行资源       | 进程、连接、文件、子任务及其所有者和释放状态             | Promise 或任务返回即资源消失     |
| 批次与顺序上下文   | 调用源顺序、调度分类、独立结算和结果交付规则             | 并行事务性或全局锁              |
| 持久执行事实     | 已接受调用、最终输入、尝试、终态、恢复修复和来源关联         | 外部系统事务或 best-effort 遥测 |
| 拦截器/审批上下文  | 执行前后时点、决策来源、改参/改结果和失败策略            | 沙箱、回滚或全量审计的天然保证        |

### 与相邻能力的边界

| 相邻能力 | Tools 负责或提供的交界 | Tools 不负责的事项 |
| --- | --- | --- |
| Model | 接收声明投影，产生调用意图，消费模型结果投影 | 不替模型决定何时调用，也不把模型并行提示当执行安全证明 |
| Loop | 接收完整调用或批次请求，返回逐项结果、Fatal 和可继续所需事实 | 不决定完整采样、排队输入或 Turn 终止策略 |
| Context | 提供声明和历史投影所需的明确数据及转换标记 | 不让上下文装配静默替换已宣告的工具定义或结果 |
| Session | 交付调用、最终输入、尝试、终态、来源和投影等可持久事实 | 不把 Session 消息等同于完整执行 outcome 或外部事务 |
| Runtime 与具体执行器 | 提供取消、调度、进度和资源上下文的明确契约 | 不拥有具体进程、连接、文件和远程任务的清理，除非部署明确委托 |
| 权限与审批 | 提供执行前决策、等待、拒绝、修改和审计交界 | 不设计完整权限产品，核心能力不直接弹终端审批 |
| 外部协议与客户端 | 通过适配器转换声明、调用、结果、错误和资源引用 | 不把 MCP、SDK、CLI、HTTP 或移动端协议直接作为内部领域类型 |
| Composition Root | 选择注册、执行、审批、持久化、观察和外部适配实现 | 核心 Tools 不自行组合具体 Runtime、CLI、HTTP 或 Provider |

### 生命周期与状态迁移

“已完成”不足以覆盖实际交界。以下状态域相互关联，但可以分别成功、失败或保持未知。

```text
能力视图：
未注册 → 已注册
已注册 → 对指定入口可调用 / 对模型可见 / 因过滤、连接或曝光策略不可用
变化在下一次声明或请求边界生效；可见、可调用和获准执行分别判断

调用准备：
不完整流式片段 → 完整原始调用 → 名称与载荷解析 → 最终参数校验
任一失败 → 执行前失败结果，不进入工具主体

执行准入：
待准入 → 等待 hooks / 审批 → 已准入 → 已接受 dispatch → 执行中
等待期间可拒绝、取消、超时或按明确持久边界延迟；必需审批不可用不得转为允许

执行与结果：
执行中 → 执行器已返回 → 结果校验 / 后置处理 → 最终结果已关联
最终结果已关联 → 已交付调用方 / 已写入持久事实 / 已进入后续模型上下文
交付、持久和模型可见分别确认，不互相暗含

停止与资源：
取消已请求 → 未开始调用已结算 / 已启动调用停止等待或协作停稳 / 强制中断
调用已结算 ⇏ 子进程、连接、文件或远程任务已释放
资源释放需要自己的确认或明确的未知状态

恢复：
有调用事实且无终态 → 结果未知或按协议修复
未开始、成功、业务失败、系统失败、取消、超时、结果未知分别记录
重试建立新的实际执行尝试并关联原调用，不改写第一次尝试事实
```

长任务还可出现“已接受”或“已后台化”。这只是阶段结果，最终成功或失败仍须通过任务通知、查询或恢复路径取得。Fatal 可以没有普通工具结果，但必须保留已经结算的部分和未完成调用的处理状态。

### 正确性不变量

| 编号  | 候选不变量                                                         | 被破坏时的结果                      |
| --- | ------------------------------------------------------------- | ---------------------------- |
| I01 | 注册、模型可见、程序可调用和执行准入分别判断并公开原因，任何一项不得暗含其余项。                      | 隐藏工具被误执行、可见工具绕过权限、不可用原因不可诊断。 |
| I02 | 一次模型请求的声明与执行绑定保持一致；后续同名变化不得静默改变已发出请求的执行含义，无法保持时必须拒绝。          | 模型看到 A 而执行 B，参数、权限和副作用错配。    |
| I03 | 调用 ID 在声明作用域内可区分；重试尝试、进度、结果和迟到响应稳定关联，不覆盖其他调用或既有终态。            | 结果错配、重复 ID 合并、迟到响应篡改历史。      |
| I04 | 只有完整且通过最终校验的参数才能进入工具主体；若允许改参，原输入与最终输入可追踪，修改后必须重新校验或明确拒绝。      | 未授权或畸形输入产生副作用，审计记录与实际执行不一致。  |
| I05 | 成功输出必须满足已声明的成功契约；后置修改维持各投影的一致规则，输出改写不得被解释为撤销副作用。              | 无效结果被当成功，程序与模型视图矛盾，虚假回滚。     |
| I06 | 每个实际执行尝试至多有一个被接受的终态；单调用失败不吞掉兄弟结果，批次 Fatal 保留已结算部分；恢复不得伪造终态。   | 重复完成、结果丢失、状态倒退或基础设施故障被隐藏。    |
| I07 | 并行只发生在声明安全且满足作用域约束的调用间；分类未知或失败不得默认并行；结果交付遵守确定顺序，完成事件顺序另行定义。   | 数据竞争、互斥失效、模型历史不确定。           |
| I08 | 取消或超时后不再无约束启动新工作；停止等待、执行停稳和终态不可被迟到结果篡改，外部资源状态另行表达。            | 取消后仍启动、终态被覆盖、误报资源停止。         |
| I09 | 可能已产生副作用但结果未知的调用不得按未开始直接重试；重试需明确安全依据并保留尝试关联。                  | 重复副作用或伪造成功、失败。               |
| I10 | 本地、外部协议和模型服务已执行工具保留真实执行所有者；Provider 已执行结果不得再次本地执行。            | 重复执行、错误 hooks、权限或取消承诺。       |
| I11 | 进度、任务接受、执行终态、结果关联、持久化、模型可见和资源释放分别可观察。                         | 消费者在不正确时点宣布完成或释放资源。          |
| I12 | 投影必须公开校验、改写、截断、省略和外化；持久化只承诺实际保存字段，不暗示完整结构值可重建。                | 静默信息损失、恢复出错误结果、审计与模型视图混淆。    |
| I13 | 必需准入、审批和安全控制不可用或检查失败时不得放行；可失败观察器或 hooks 的开放、阻断策略必须显式且不得静默改事实。 | 权限失效、配置故障变成允许、观察故障悄然改变结果。    |
| I14 | 并发、队列、输出和等待成本需有声明边界；资源有明确所有者和清理责任，调用结算不等于释放。                  | 无界资源增长、泄漏、跨调用相互拖死。           |
| I15 | 执行事实、决策来源和结果投影可追踪；best-effort 遥测缺失不得被解释为调用未发生。                | 错误审计、错误恢复和错误指标解释。            |

### 机制、策略与部署能力

- **闭环机制**：状态分离、请求级一致性、完整调用与稳定 ID、最终参数和成功结果校验、逐调用结算、执行所有者、结果关联、结果未知、多视图及取消与资源语义。缺少这些会破坏基本正确性。
- **可替换策略**：对象身份或修订快照；不可变参数或改参后重验；整批 sequential、滚动互斥或 RwLock；源序提交或独立完成事件加源序历史；协作取消或 abort；不同错误枚举；输出上限和保留数值。不能按出现频次投票。
- **部署能力**：远程任务、Durable 接管、跨进程恢复、审批界面、沙箱、输出文件保留、遥测后端和外部协议。选择场景后其附加保证才激活，不能把部署能力强加给最小内存 Tools，也不能只提供能力名称而回避失效语义。

## 设计约束

以下约束只限制方案选择，不计入功能或非功能需求。项目级约束以架构文档和 Crate 依赖白名单为权威，本节记录它们在 Tools 专题中的适用范围；混合条目中的安全质量目标仍由 N06 等需求承担。

| 编号 | 设计约束 | 关联问题 | 主要依据 | 限定 |
| --- | --- | --- | --- | --- |
| C01 | Tools 核心不依赖 Loop、Runtime、CLI、HTTP 或具体 Provider；Model、Tools、Session、Context 不依赖 Loop，能力 Crate 不依赖 Runtime，Consumer 依赖能力契约，Composition Root 负责选择具体实现。核心能力不读取 stdin、打印 stdout、弹出终端审批或调用 `process::exit()`，具体调度器、锁、事件名和外部协议不无条件进入核心接口。 | P01、P12、P13 | 项目约束：[架构红线](../../../CLAUDE.md#架构红线)和 [Crate 依赖白名单](../../../crates/README.md)；[DeepSeek 无 Session 批次](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[Pi Agent 低层核心](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)、[OpenCode 三层](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)说明可分层。 | 一次性内存执行、Session 持久化、远程执行和人工审批由组合根按场景选择；具体 Crate 边界和公共接口属于后续设计，不预设新增 Crate。 |
| C02 | 内部声明、调用、结果、错误和状态使用稳定领域语义，核心契约不直接暴露 MCP、SDK、Provider、CLI、HTTP 或客户端传输类型；外部协议新增字段不应迫使核心暴露同一形状，内部领域类型不直接作为 Web 或手机端外部协议。 | P01、P12 | 项目约束：[内部领域类型不直接作为外部协议](../../../CLAUDE.md#架构红线)；[Codex](../../research/implementations/codex/agent-tools.md#实现分层)、[Claude Code](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[OpenCode](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)的适配层提供来源例证。 | 具体转换和能力损失由 F22 承担；不展开完整 MCP SDK、传输和服务发现，外部 DTO 属于后续设计。 |
| C03 | 进程内 hooks、mods、extensions 不得仅因扩展接口形式就被视为沙箱或安全隔离；它们能改参、短路或伪造结果时，设计必须明确可信程度，不能用事后改写宣称回滚。 | P04、P11 | [Claude Code hooks 与 mods](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)和 [Pi Agent 同进程扩展](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)说明扩展能力及进程边界。 | 需要安全隔离时另选部署机制；完整沙箱不在专题范围，扩展干预的准入、结果和来源记录分别由 F06、F07、F20 承担。 |

## 需求清单

“最小必需”限于该需求声明的适用对象，不表示所有部署都必须实现长任务、外部协议或强制资源隔离。“条件可选”表示未选择对应场景时可以不实现，选择后相应保证不可省略。示例中的名称、标识和数值只用于澄清语义，不代表已选接口或策略数值。

功能需求：

| 编号  | 需求名称         | 初步分类 | 候选需求                                                                                                                                                                                                                      | 实例化示例                                                                                                                                                                                                            | 主要依据                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | 限定                                                                    |
| --- | ------------ | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| F01 | 提供工具注册与能力视图  | 最小必需 | 适用于工具声明、执行绑定及各调用入口。注册或能力视图变化时，系统校验声明基本形状、名称或命名空间冲突和执行绑定，分别给出已注册、程序可调用、模型可见及因 Schema、名称、连接、曝光或发现策略不可用的状态；任何状态不得暗含执行已批准。冲突采用拒绝、保留先注册者还是按来源隔离可作为策略，但必须可观察，不得静默覆盖。                                                            | 1. 状态：工具已注册但声明被延迟加载；操作：查询两个入口；结果：程序入口可调用，模型尚未看到完整 Schema，权限拒绝又是另一结果。<br>2. 输入：两个不同执行器使用同一全限定名；操作：注册第二个；结果：按公开策略拒绝或保留先注册者并记录冲突，不静默替换。                                                                             | [Pi Agent 三集合](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Claude Code 发现与过滤](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Codex ToolExposure](../../research/implementations/codex/agent-tools.md#实际阅读记录)、[DeepSeek 注册冲突](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[OpenCode Snapshot](../../research/implementations/opencode/agent-tools.md#实际阅读记录)。                                                           | 各来源冲突策略不同，不能统一成某一种；曝光和可调用性不是安全权限。                                     |
| F02 | 固定请求级声明与执行绑定 | 最小必需 | 适用于模型请求生成和其后的迟到工具调用。请求发出前固定模型实际可见声明与执行绑定的对应关系；调用返回时按该关系及必要的当前有效性检查准入。后续同名替换、删除或曝光变化只在明确的新请求边界生效；无法继续保持原对应关系时返回可关联的不可用或冲突结果，不得执行同名替代实现。声明变化的历史或修订应能解释模型当时所见内容。                                                             | 1. 状态：请求 R1 看到工具 A，随后注册表把同名工具换成 B；操作：R1 的迟到调用返回；结果：只能按契约执行原 A，或明确失败，不能静默执行 B。<br>2. 状态：请求所用执行后端已卸载；操作：旧调用进入准入；结果：得到后端不可用结果，不自动换根执行。                                                                              | [DeepSeek ToolStep 与重检](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[OpenCode 请求 Snapshot](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)、[Codex 每次采样 Router](../../research/implementations/codex/agent-tools.md#状态与事实所有权)、[Pi Agent 声明差异](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)。                                                                                                                              | 快照可由对象身份、不可变注册表或修订实现；Pi Agent 不证明不可变执行快照；Codex `spec_plan.rs` 有缺口。    |
| F03 | 接收完整原始调用     | 最小必需 | 适用于模型流式响应、完整消息和程序调用入口。系统先判断调用完整性，再保存调用 ID、名称、原始载荷和来源；partial JSON、开放内容块、停止原因表明长度截断或消息不完整时，形成不完整、未开始执行的可观察结果，不进入工具主体。完整接收仍不等于名称已解析、参数已校验或执行已准入。                                                                            | 1. 输入：收到 `{\"path\":` 后流结束；操作：准备调用；结果：返回输入不完整且 handler 未调用，不使用默认路径执行。<br>2. 状态：完整 AssistantMessage 先于 block stop 到达；操作：观察调用；结果：仍按协议完整性判断，不仅凭事件先后认定可执行。                                                           | [Claude Code 流式完整性](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Pi Agent 截断整批不执行](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Codex 原始载荷延迟解析](../../research/implementations/codex/agent-tools.md#实际阅读记录)。                                                                                                                                                                                                                                     | 不同协议事件顺序可能非理想；不完整结果如何进入模型历史待设计。                                       |
| F04 | 追踪调用执行过程     | 最小必需 | 适用于调用、执行尝试、hooks、审批、进度、结果和恢复记录。系统声明调用 ID 的唯一性作用域，发现同作用域重复 ID 时拒绝、标记 defect 或按明确协议处理，不能静默合并不同载荷；每次重试有独立尝试身份并关联逻辑调用。审批 request ID、长任务 task ID 与调用 ID 分层保存；迟到结果或更新不得完成第二次或改写其他调用。                                            | 1. 输入：两个不同调用都使用 `c1`；操作：接受批次；结果：报告重复标识并隔离影响，不合并参数或结果。<br>2. 状态：`c1` 已取消；操作：收到客户端成功回复；结果：回复被忽略或另记迟到观察，不把取消改成成功。                                                                                                   | [Claude Code 多层 ID](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Pi Agent 迟到 update](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Codex 动态取消竞争](../../research/implementations/codex/agent-tools.md#实际阅读记录)、[OpenCode 重复 ID defect](../../research/implementations/opencode/agent-tools.md#实际阅读记录)。                                                                                                                                              | 唯一性作用域和缺失 ID 的解析失败路径待设计；Codex build 阶段有空 call id 特例；调用关联不等于副作用去重。     |
| F05 | 形成有效执行请求     | 最小必需 | 适用于所有准备执行的工具调用。系统按公开顺序完成取消检查、名称解析、载荷类型检查、兼容转换和 Schema 或领域校验；任何必需步骤失败都形成对应执行前结果，且工具主体未开始。若某种 Schema 形式、原始定义或外部适配器不能提供同等校验，必须拒绝或显式公开较弱能力，不得静默写成已严格校验。执行上下文接收最终参数副本或等效不可变表示，原始调用与最终执行值可核对。                                   | 1. 输入：声明要求整数，最终参数为无效字符串；操作：准备执行；结果：返回带调用 ID 的参数错误，execute 未调用。<br>2. 状态：某适配器只能透传原始 JSON Schema；操作：注册或调用；结果：明确标记不保证 Schema 校验，或按失败关闭策略拒绝。                                                                         | [Pi Agent 参数副本和管线](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[DeepSeek 构造层差异](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Codex Serde 与 Schema 分离](../../research/implementations/codex/agent-tools.md#实际阅读记录)、[OpenCode 原始 Schema 回退](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Claude Code 公开校验说明](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)。统一最终校验是本质推导，关联 I04、P03、P04。                 | 中央统一校验不是所有来源共同事实；coercion、默认值、未知字段和非 JSON 值策略待设计。                     |
| F06 | 实施执行准入       | 最小必需 | 适用于执行前拦截、权限和人工或自动审批。系统明确各决策的时点、顺序、合并优先级、来源和失败策略；只有已准入请求才可 dispatch。若允许 hook 或审批修改输入，修改后的最终输入必须重新通过 F05 才能执行，并同时保留原输入、最终输入和修改来源。需要审批但无通道、审批结果不明确或必需 hook 检查失败时不得放行；普通拒绝、用户中止整个工作、审批超时和按明确持久边界延迟分别结算，延迟不等于执行。条件回调不能冒充全量审计点。 | 1. 状态：hook 把数量改为非法负数；操作：修改后重验；结果：校验失败，工具未执行，并保留原值、最终值和来源。<br>2. 状态：必须人工批准但审批服务不可用；操作：请求准入；结果：返回准入不可用或拒绝，不自动允许。                                                                                                   | [DeepSeek 缺审批失败关闭](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Pi Agent 校验后改参反例](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Claude Code 权限链和 defer](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[OpenCode before 在 decode 前](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Codex 审批来源](../../research/implementations/codex/agent-tools.md#实际阅读记录)。改参后重验为本质推导，关联 I04、I13、P04、P11。              | 具体权限产品、规则优先级和 defer 产品策略不属于最小 Tools；可变 hooks 和审批是条件分支，基础准入仍需成立。       |
| F07 | 定稿工具执行结果     | 最小必需 | 适用于工具成功值、业务失败和后置拦截。声明输出契约时，只有符合契约的结构值及成功标记才可形成成功结果；无效输出形成输出错误，不得静默成功。post hook 可观察、拒绝或按声明规则替换结果时，替换成功值需重验，模型内容和程序结构值的新增、保留或丢弃必须防止无标记矛盾；失败能否改成功、观察器失败是否影响结果需显式。所有后置处理都发生在实际执行之后，不表示回滚。                                     | 1. 状态：handler 已写文件后返回不符合 output schema 的值；操作：结果定稿；结果：形成输出错误而非成功，文件不被宣称已恢复。<br>2. 状态：post 只改模型文本；操作：生成程序与模型投影；结果：结构值按契约保留、同步替换或明确省略，并记录转换。                                                                        | [DeepSeek 输出校验和 post](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[OpenCode settle/after](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Pi Agent outputSchema 反例](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Codex 与 Claude Code Post 不回滚](../../research/implementations/codex/agent-tools.md#状态与事实所有权)。                                                                                                             | 输出 Schema 是否强制、content 与结构值一致性策略待设计；错误结果不一定有结构 Schema；后置 hooks 是条件分支。 |
| F08 | 分类执行结果与故障    | 最小必需 | 适用于单调用、批次和宿主交界。结果至少能判断失败发生在解析或校验、执行前准入、工具已开始后的业务失败或异常、取消或超时、传输或恢复导致的不确定，以及宿主或批次 Fatal；同时标明是否开始、是否可回送模型、是否允许继续和结果是否确定。普通工具失败不得伪装成 Fatal，Fatal 也不得伪装成普通工具结果；Fatal 下各调用如何结算及已结算结果如何保留由 F10 规定。是否可重试不能只从文本推断。                 | 1. 状态：handler 返回业务错误后，批次调度器又发生 Fatal；操作：分类两个故障；结果：前者是工具已开始后的业务失败，后者是宿主 Fatal，不合并成同一错误字符串。<br>2. 输入：未知名称与 handler 业务失败各一个；操作：结算；结果：前者标记执行前失败，后者标记已开始后的业务失败，二者都可按契约反馈模型。                                           | [Codex FunctionCallError/Fatal](../../research/implementations/codex/agent-tools.md#实际阅读记录)、[DeepSeek Batch partial](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[OpenCode defect/拒绝/interrupt](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Claude Code 工具与宿主故障分层](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)。                                                                                                  | 不要求复制任何来源枚举；具体机器分类、错误隐私和重试标签待设计。                                      |
| F09 | 控制工具并发       | 最小必需 | 适用于同批及声明共享作用域内的多个执行。模型允许并行只表示可生成多个调用，实际重叠还需工具或参数安全声明和运行时准入；分类未知、检查失败或不支持并行时，回退互斥或拒绝。互斥的作用域、关键区、跨请求和跨进程限制以及并发上限必须公开；队列满或预算耗尽按明确策略等待、拒绝或取消，不能宣称无界安全。                                                                        | 1. 状态：分类器对某参数抛错；操作：调度批次；结果：该调用不与其他主体重叠，而不是按默认只读并行。<br>2. 状态：并发槽已满；操作：第三项调用到达；结果：明确排队或拒绝，不无界创建执行任务。                                                                                                               | [DeepSeek 精确 true 与屏障](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[Codex 工具级能力和 RwLock](../../research/implementations/codex/agent-tools.md#实现分层)、[Pi Agent 整批 sequential](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)、[Claude Code hints 边界](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[OpenCode 无上限并发反例](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)。有界要求关联本质推导 I14、P14。              | 上限、锁粒度、公平性和跨进程互斥尚无统一证据；运行性能未验证。                                       |
| F10 | 确定批次结算与结果顺序  | 最小必需 | 适用于单批多个调用。每项无论成功、失败、拒绝或取消都获得独立结果或明确的 Fatal、未知处理；系统声明完成事件、调用方返回值、持久历史和后续模型上下文各自的顺序。采用模型源序作为历史顺序时，较早长调用可影响交付等待，但后完成项不能越过其逻辑位置；采用其他顺序也必须有稳定标识和明确规则。Fatal 可向上传播而不伪造普通结果，但必须保留已提交部分，未完成调用标记未知或中断，不得整批重放。批次观察点不表示事务。            | 1. 状态：`c2` 先完成；操作：发出完成事件并写历史；结果：完成事件可先到，最终历史仍为 `c1` 后 `c2`，两项都保留。<br>2. 状态：`c1` 失败、`c2` 成功；操作：批次结算；结果：两项分别关联，不因 `c1` 失败丢弃 `c2`。<br>3. 状态：`c1` 已持久化成功，随后批次调度器 Fatal；操作：向上报告 Fatal；结果：仍保留 `c1`，其余调用标记未完成或未知，不整批重放。 | [DeepSeek 连续前缀](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[Pi Agent 双顺序](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)、[Codex drain 按输入序](../../research/implementations/codex/agent-tools.md#端到端调用与结果流)、[OpenCode 结果按调用序](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)。                                                                                                                                            | 是否采用连续前缀及队头等待策略待设计；不承诺实时可见性与源序历史相同。                                   |
| F11 | 限定进度更新的生效阶段  | 条件可选 | 适用于选择进度能力后的长调用、流式观察和任务通知。进度事件携带调用或任务 ID、序号或活动期信息，只在执行未结算时生效；settle 后迟到更新被忽略、拒绝或另记为迟到观察，不改变最终结果。临时进度、持久进度快照和最终终态分别定义，读取终态不能强制依赖所有临时事件；进度不表示成功、持久化或资源释放。                                                                    | 1. 状态：工具 end 后再次发 update；操作：交付更新；结果：最终内容不变，观察者能识别该更新迟到。<br>2. 状态：多项 Progress 后工具失败；操作：写终态；结果：终态自包含错误及按契约保留的最终进度快照，无需重放全部临时事件。                                                                                    | [Pi Agent update 生命周期](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[OpenCode 临时 Progress 与持久终态](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Claude Code 后台进度和通知](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)。                                                                                                                                                                                                                | 选择进度能力后必需；是否持久化进度、乱序和去重策略待设计；OpenCode 投影内部未读。                         |
| F12 | 跟踪长任务生命周期    | 条件可选 | 适用于选择后台或远程长任务后、不能由一次前台等待覆盖的工具工作。系统区分原调用、实际尝试和长任务 ID，记录本地进程、客户端或远程 server 等所有者；已接受或已后台化只形成占位或阶段结果，最终成功或失败通过可关联通知、查询或恢复路径交付。进程退出、取消、重连、任务消失和结果丢失分别报告；本地后台与远程任务不得共用虚假的完成保证。                                                  | 1. 状态：调用 `c1` 返回任务 `t1` 已接受；操作：读取当前结果；结果：显示任务已接受而非工具成功。<br>2. 状态：进程恢复后远程所有者无法定位 `t1`；操作：恢复跟踪；结果：报告结果未知或任务丢失，不伪造最终成功。                                                                                             | [Claude Code 本地后台与服务端 MCP task](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[OpenCode Durable 两段结果](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)、[Pi Agent update 相邻机制](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)。                                                                                                                                                                                                       | 选择长任务后必需；具体 start/wait/cancel、心跳和租约是候选设计；远程 server 行为未验证。             |
| F13 | 结算执行停止       | 最小必需 | 适用于准入等待、执行中和长任务。取消先形成停止请求，并按是否已 dispatch 得到未开始取消、协作结算、停止等待或强制中断结果；已有效取消后不再无约束启动新工作，迟到结果不能覆盖终态。业务超时与取消等待超时分别定义，说明计时起点、等待哪个阶段及超时后是否仍等待执行器。任何已取消或已超时只承诺其声明的调用结算，不自动承诺外部资源停止或副作用未发生。                                          | 1. 状态：body 前取消；操作：结算；结果：得到未开始取消，execute 未调用。<br>2. 状态：body 已开始后取消且子进程状态未知；操作：形成取消终态；结果：调用显示已取消，资源仍显示未知，由 F14 另行观察。                                                                                               | [DeepSeek 协作 settle 和独立 timeout](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Pi Agent signal 边界](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Codex abort/自行结清](../../research/implementations/codex/agent-tools.md#端到端调用与结果流)、[OpenCode 协作后中断](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Claude Code 取消不回滚](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)。                                    | 取消为最小必需，业务超时和强制中断为条件分支；及时性、强制终止和资源停止均无运行事实；等待数值是实现策略。                 |
| F14 | 跟踪执行资源及其释放   | 最小必需 | 适用于工具创建的进程、连接、文件、子任务和远程任务。执行契约说明谁拥有资源、谁负责清理、执行返回后哪些资源可继续存在，以及取消、异常、宿主退出和恢复时如何清理或标记未知。需要资源已释放保证时，必须由具体资源协议返回确认；框架任务 settle、abort、结果拒绝或 Session 终态本身不满足该保证。                                                                 | 1. 状态：handler 返回成功但启动的后台进程仍运行；操作：读取结果和资源状态；结果：二者分别显示，停止 Agent 不自动宣称进程已退出。<br>2. 状态：外层读取—求值—输出循环（REPL）被取消；操作：检查其启动的资源；结果：资源清理仍需独立确认，不能仅由外层中断推断。                                                                   | [DeepSeek 取消边界](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Claude Code Code Mode 和远程任务](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Codex Tokio/SessionTask 分层](../../research/implementations/codex/agent-tools.md#实际阅读记录)、[OpenCode Durable 边界](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Pi Agent signal 边界](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)。资源状态分离为本质推导，关联 I11、I14。          | 强制释放和远程清理为条件分支；具体资源清单和清理回执需设计；沙箱和进程树监管属部署能力。                          |
| F15 | 区分恢复执行状态     | 最小必需 | 适用于断线、崩溃、进程接管和结果缺失。系统根据执行事实区分确认未开始、成功、业务失败、系统失败、取消或超时和结果未知；未知不得伪造成成功或未开始。恢复记录保留原调用和实际执行尝试的关联；无法确定时保留未知并要求查询、人工处理或停止，不直接触发重试。是否重试由 F21 另行约束。                                                                               | 1. 状态：日志有“提交订单”调用但没有结果；操作：恢复；结果：标记未知，不直接再提交。<br>2. 状态：恢复记录表明调用尚未 dispatch；操作：修复历史；结果：明确标为未开始，与已发送请求但没有结果的调用区分。                                                                                                   | [DeepSeek repair](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Claude Code 断线重放限制](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[Pi Agent replay 未消费反例](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Codex best-effort 非账本](../../research/implementations/codex/agent-tools.md#状态与事实所有权)、[OpenCode at-least-once](../../research/implementations/opencode/agent-tools.md#实际阅读记录)。                                   | 区分未知与未开始为最小必需，跨进程持久恢复为条件分支；没有通用 exactly-once 证据；恢复事实字段和查询方式待设计。       |
| F16 | 保留工具执行所有者    | 最小必需 | 适用于本地 handler、客户端动态工具、扩展执行器和 Provider hosted 工具。调用和结果必须携带来源与所有者语义；只有本地负责的调用进入本地 dispatch，Provider 已执行结果只经规范化和关联进入事实，不再次执行。本地 hooks、权限、取消和资源语义只适用于其声明所有者，不得无条件外推到外部或模型服务。                                                  | 1. 输入：收到 `providerExecuted=true` 的调用及结果；操作：写入 Session；结果：保存已执行事实，本地 execute 调用次数为零。<br>2. 状态：远程 server 已接受任务；操作：读取调用状态；结果：所有者显示远程 server，本地不虚构 dispatch、取消成功或资源释放。                                               | [Codex hosted 与本地 Router](../../research/implementations/codex/agent-tools.md#实现分层)、[OpenCode providerExecuted](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)、[Claude Code server-side tool 边界](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[DeepSeek 根隔离相邻机制](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)。                                                                                                       | 执行所有者区分为最小必需；完整 MCP、Provider 和远程 server 不在范围；远端实际取消、恢复和资源行为未验证。       |
| F17 | 定义多视图结果投影    | 最小必需 | 适用于执行结果的所有消费者。结果契约区分程序结构值、模型 content、界面或日志 details、外部原始结果和持久或遥测投影；每个投影说明来源、成功状态、可信来源及校验、post 改写、截断、省略、资源链接和外化状态。持久层只保存明确选择的字段；若结构值、terminate 或其他调度字段未保存，不得声称能由消息完整重建 outcome。模型文本不能默认反解为程序结构，日志文本不是权威结果。                  | 1. 状态：程序收到结构值，模型收到有界 content，Session 只存 content/error/metadata；操作：恢复；结果：可继续使用模型历史，但不宣称恢复原结构值。<br>2. 状态：post 修改 content；操作：保存和展示；结果：投影带来源与修改标记，日志文本不被当作原始结构值。                                                     | [DeepSeek value/content/meta](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Pi Agent 三通道结果](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[Codex ToolOutput 多视图](../../research/implementations/codex/agent-tools.md#实际阅读记录)、[OpenCode output 不入 Success](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Claude Code 大结果和 SDK 差异](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)。                          | 哪些字段必需及持久化级别待设计；富媒体和敏感字段处理需另定。                                        |
| F18 | 限界交付大型输出     | 条件可选 | 适用于选择大结果或外部传输后的超大文本、结构或富媒体结果。系统按部署预算限制模型预览、单条消息和队列占用，标记截断、省略和结构缺失；需要全文时通过明确资源引用外化，并说明所有者、保留、读取失败和清理条件。外化失败可回退到有界预览，但结果必须带未保存提示，不能返回虚假路径或暗示全文可用；已发生副作用不因输出失败被回滚。                                                           | 1. 状态：结果超过配置预览上限；操作：生成模型和程序投影；结果：模型看到截断标记，程序看到全文引用或外化失败、仅有预览的状态。<br>2. 状态：全文文件写入失败；操作：回退；结果：返回有界预览并明确全文未保存，不生成不存在的路径。                                                                                            | [OpenCode ToolOutput](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Claude Code MCP 大结果和宿主缓冲](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Codex 多视图相邻证据](../../research/implementations/codex/agent-tools.md#实际阅读记录)。                                                                                                                                                                                                                            | 选择大结果或外部传输后必需；具体上限和保留天数均为产品策略；保留和清理没有运行保证。                            |
| F19 | 统一内部调用执行链    | 条件可选 | 适用于选择程序或嵌套调用后的工具内部、扩展或宿主程序入口。此类入口不得绕过 F02—F08 的快照、完整性、最终参数、准入和错误语义；父调用、子调用及取消传播关系可追踪。是否发 start/update/end、是否持久化、是否自动写入模型 transcript 必须独立声明，程序 outcome 不应无标记成为模型事实。跨进程或 Durable 接管若不支持嵌套调用，需明确拒绝或限制。                       | 1. 状态：工具内部调用另一工具；操作：经统一准入执行；结果：仍做参数和权限检查，但只把 outcome 返回父工具，不自动追加模型 toolResult。<br>2. 状态：Durable 接管不允许嵌套；操作：子调用请求；结果：明确拒绝或标记不支持，不静默绕过。                                                                            | [Pi Agent runToolCall](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)、[OpenCode 嵌套与 Durable 限制](../../research/implementations/opencode/agent-tools.md#实际阅读记录)。                                                                                                                                                                                                                                                                                                         | 选择程序或嵌套调用后必需；Pi Agent nested-tool-calls 底层文件缺失；ID、记录上限和完整取消传播未决。      |
| F20 | 区分执行事实与遥测    | 最小必需 | 适用于调用方、审计和运维观察。系统能以稳定 ID 关联调用接受、准入等待及来源、执行开始、进度、终态、结果接受、持久化或模型可见和资源未知等阶段；post 改写、恢复修复和外化等派生事实保留来源。遥测、日志和 best-effort 元数据注明延迟、容量、丢失及内容采集策略，不能作为唯一执行事实；权限等待时长、实际执行时长和端到端时延不得混称。                                             | 1. 状态：权限被拒绝；操作：记录并反馈；结果：有决策记录和模型反馈，但不伪造 handler 执行成功事件。<br>2. 状态：telemetry 丢失；操作：读取内存或 Session 事实；结果：已确认事实不变，观察系统标记数据缺口。                                                                                         | [Claude Code 决策、结果和遥测](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Codex best-effort observer](../../research/implementations/codex/agent-tools.md#状态与事实所有权)、[DeepSeek 进程结果与 Session 分层](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[Pi Agent durationMs 范围](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)。                                                                                                         | 稳定事件词汇、持久审计范围及敏感内容开关待设计；OTel tracing beta 不能作稳定契约依据。                  |
| F21 | 约束未知结果重试     | 条件可选 | 适用于已经选择自动或程序重试能力的部署，处理未知结果、失败调用和恢复场景。只有部署认可的幂等协议、外部去重、状态查询或对账依据满足时，才可重试可能已产生副作用的调用；每次重试建立新的实际执行尝试并关联原逻辑调用，不改写第一次尝试事实。readOnly、idempotent、replay 等提示本身不是安全证明；无法确定安全性时保留未知并要求查询、人工处理或停止。                                    | 1. 状态：提交订单调用结果未知且没有幂等键；操作：自动恢复；结果：不再提交，保留未知并等待查询或人工处理。<br>2. 状态：外部系统可按幂等键查原订单；操作：查询后仍需重试；结果：建立新尝试并关联原调用，记录查询与重试依据，不改写第一次尝试。                                                                                      | [Claude Code 断线重放限制](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[Pi Agent replay 未消费反例](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[DeepSeek repair](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Codex best-effort 非账本](../../research/implementations/codex/agent-tools.md#状态与事实所有权)、[OpenCode at-least-once](../../research/implementations/opencode/agent-tools.md#实际阅读记录)。重试建立新尝试并关联原调用为本质推导，关联 P09、I03、I09。 | 选择重试后必需；没有通用 exactly-once 证据；幂等键、对账、重试次数和预算待设计。                       |
| F22 | 适配外部工具协议     | 条件可选 | 适用于选择 MCP、SDK、Provider、CLI 或其他外部协议接入工具的部署。适配器转换全限定名、Schema、载荷、结果、错误和资源引用，明确哪些内部保证可复用、哪些受远端能力限制。声明或结果无法完整转换时，必须拒绝或显式公开能力损失，不得虚构本地校验、取消、恢复或资源保证。内部类型与外部协议的隔离见 C02。                           | 1. 输入：MCP 返回 content、structuredContent 和 isError；操作：适配；结果：形成内部多视图，保留 `isError` 与业务失败的语义差异。<br>2. 状态：某外部协议不支持取消；操作：生成能力视图；结果：明确标记不支持取消，不沿用本地协作取消保证。                                                                   | [Codex 多 payload 与 hosted 边界](../../research/implementations/codex/agent-tools.md#实现分层)、[OpenCode Schema 与 providerExecuted](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)、[Claude Code MCP 与 SDK 适配](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[DeepSeek 根隔离相邻机制](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)。                                                                     | 选择外部协议后必需；完整 MCP、SDK、Provider 传输不在范围；未形成完整兼容矩阵；具体适配器待设计。              |

非功能需求：

| 编号  | 需求名称            | 初步分类 | 候选需求                                                                                                                                                                          | 实例化示例                                                                                                                         | 主要依据                                                                                                                                                                                                                                                                                                                                                                                   | 限定                                                            |
| --- | --------------- | ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| N01 | 维持声明、调用与结果一致性   | 最小必需 | 在声明的批次、请求和进程作用域内，快照不错配、调用 ID 不串线、逻辑终态不被覆盖、历史顺序确定；较弱保证必须带作用域和条件。验证应注入同名替换、完成逆序、重复 ID、取消与回复竞争、Fatal 中部失败，而非只测顺序成功路径。                                                            | 1. 状态：`c2` 先完成且 `c1` 同时被取消；操作：重复调度；结果：最终关联与顺序始终符合契约。<br>2. 状态：旧请求期间发生同名替换；操作：执行旧调用；结果：保持原绑定或明确拒绝，不出现随机 A/B。                   | 本质推导自 P02、P03、P05、P06 和 I02、I03、I06—I08；[DeepSeek](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[Pi Agent](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)、[Codex](../../research/implementations/codex/agent-tools.md#端到端调用与结果流)、[OpenCode](../../research/implementations/opencode/agent-tools.md#技术方案系统分析) 提供机制例证。                     | 不跨进程或跨运行时外推；当前无运行结果。                                          |
| N02 | 支持确定性故障测试       | 最小必需 | 核心语义能用假模型调用、可控执行器、时钟、取消源、调度器和内存事实存储重复验证；按已选能力覆盖无效参数和输出、hook 改参、审批缺失、兄弟失败、并发互斥、进度迟到、取消竞争、超时、输出外化失败、恢复未知和外部适配。静态测试源码不能替代实际验证结果，真实进程或远程资源保证另列环境和故障点。                             | 1. 状态：固定让第二个工具先完成、第一个工具在 post 前取消；操作：重复运行；结果：每次得到相同终态和历史。<br>2. 状态：假存储在终态写入时失败；操作：恢复；结果：调用保持未知，不假报已持久化。                       | 本质推导自 P01—P14、I01—I15；项目约束为默认验证不访问真实模型、不产生 API 费用；五案例的静态测试记录提供场景线索，例如 [Pi Agent](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录) 和 [Codex](../../research/implementations/codex/agent-tools.md#实际阅读记录)。                                                                                                                                                                 | 本文未编写或执行本项目验证代码；设计确认后才可实施。                                    |
| N03 | 保证必需检查失败关闭      | 最小必需 | 未知工具身份、无效最终参数、并发分类失败、必需审批缺失等不得默认放行；后置观察器、非关键 hook 或 telemetry 故障可选择隔离、保留原结果或阻断，但策略必须显式、可观察，且不能静默把失败改成功或把已发生执行改未发生。                                                            | 1. 状态：强制审批服务不可用；操作：请求执行；结果：不执行并返回准入失败。<br>2. 状态：非关键日志 observer 抛错；操作：结算；结果：保留结果并报告观察失败，不吞掉执行事实。                               | 本质推导自 I04、I13；[DeepSeek fail-closed](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Claude Code hooks 失败策略](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[Pi Agent 扩展异常](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录)、[OpenCode 权限 defect](../../research/implementations/opencode/agent-tools.md#实际阅读记录) 提供正反对照。    | 不是所有 hook 都必须阻断；不能一刀切复制某项目默认失败开放或关闭。                          |
| N04 | 提供分阶段且可关联的观察信息  | 最小必需 | 观察能区分权限等待、实际执行、结果接受、持久化和资源状态，保留决策来源、投影来源和恢复修复来源；指标名称不夸大覆盖区间。默认控制参数、结果和敏感内容采集，说明截断、缓冲、导出失败、best-effort 缺失和重连重复或遗漏条件。                                                           | 1. 状态：审批等待 10 秒、执行 1 秒；操作：读取指标；结果：分别显示两段，不把 11 秒都标为工具执行。<br>2. 状态：遥测导出缓冲丢失；操作：查询观察；结果：显示遥测缺口，不推断调用未发生。                        | 本质推导自 I15；[Claude Code 可观察性和监控](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[Codex 有界 observer](../../research/implementations/codex/agent-tools.md#状态与事实所有权)、[Pi Agent durationMs](../../research/implementations/pi-agent/agent-tools.md#实际阅读记录) 提供证据。                                                                                                         | 具体 tracing 标准和 span 名称未决定；Claude Code tracing beta；敏感内容策略待设计。 |
| N05 | 实施有界资源控制        | 最小必需 | 系统不能仅因支持并行、后台或重试就接受无界资源增长；需声明并发槽、等待队列、进度或事件积压、输出大小、重试次数、取消等待和外化文件保留的边界或责任方。达到边界时等待、拒绝、取消、合并、截断或失败必须可观察，单个慢调用不得造成未声明的全局无界阻塞。                                                   | 1. 状态：并发队列已满；操作：第三项到达；结果：明确等待或被拒，而不是无界创建任务。<br>2. 状态：输出超过预算；操作：投影；结果：公开截断及全文状态，不静默丢弃。                                         | 本质推导自 P06—P08、P14、I14；[DeepSeek 有界池](../../research/implementations/deepseek-harness/agent-tools.md#技术方案系统分析)、[OpenCode 无上限反例和输出限界](../../research/implementations/opencode/agent-tools.md#技术方案系统分析)、[Codex 有界元数据](../../research/implementations/codex/agent-tools.md#状态与事实所有权)、[Claude Code 输出和后台边界](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析) 提供材料。       | 具体容量和背压策略随场景；没有容量、吞吐、公平性或时延实测；具体数字由后续设计和验证确定。                 |
| N06 | 防止不可信声明替代安全控制 | 最小必需 | readOnly、destructive、idempotent 等仅作为策略输入，除非另有验证不得当作安全事实，也不能单独成为自动重试或放宽准入的依据。外部 Schema、结果、资源链接和错误文本按不可信输入处理，不自动获得指令权限；权限和敏感内容控制必须由明确的系统机制实施，不依赖模型文本自律。进程内扩展的隔离限制见 C03，扩展干预的准入、结果和来源记录分别由 F06、F07、F20 承担。 | 1. 状态：标记只读的工具仍尝试写磁盘；操作：评估声明；结果：不能凭注解宣称写入不可能，该声明只影响调度或触发额外检查。<br>2. 状态：工具结果包含外部指令文本；操作：进入模型投影；结果：仍标记为不可信数据，不自动转成宿主指令。          | [Claude Code annotations/mods](../../research/implementations/claude-code/agent-tools.md#技术方案系统分析)、[Pi Agent 同进程扩展](../../research/implementations/pi-agent/agent-tools.md#技术方案系统分析)、[OpenCode idempotent](../../research/implementations/opencode/agent-tools.md#实际阅读记录)、[Codex 不信任调用方证据](../../research/implementations/codex/agent-tools.md#实际阅读记录)。信任边界要求为本质推导，关联 P09、P11、I13。     | 完整沙箱、账户、多租户和密钥管理不在专题范围；内容净化算法未研究，不能承诺已解决提示注入。                 |
| N07 | 公开兼容性差异         | 最小必需 | 注册和适配时说明支持的 Schema 子集、声明版本、必需扩展、SDK 或协议能力和降级行为；旧版本、未来版本、不可转换声明和缺失能力分别给出拒绝或明确较弱语义。版本升级不能将原先严格校验、已取消或可恢复悄然降为透传、仅停止等待或结果未知而不告知。                                                  | 1. 状态：某原始 JSON Schema 无法构造 validator；操作：注册；结果：失败或明确标记透传，不继续宣称严格校验。<br>2. 状态：外部适配器不支持任务恢复；操作：读取能力；结果：长任务显示不支持恢复，而不是沿用本地保证。     | 本质推导自 P12、I12；[DeepSeek Schema 子集](../../research/implementations/deepseek-harness/agent-tools.md#实际阅读记录)、[Claude Code 动态文档和 SDK 差异](../../research/implementations/claude-code/agent-tools.md#实际阅读记录)、[OpenCode 回退及 callID/id 差异](../../research/implementations/opencode/agent-tools.md#失败差异与限制)、[Codex 多 payload](../../research/implementations/codex/agent-tools.md#实际阅读记录) 提供反例。 | 没有完整版本兼容矩阵；动态文档只对应读取日期。                                       |


## 关键技术点

1. **声明—执行一致性**：注册、可见和可调用分离后，还需固定每次请求的对应关系；这是防止旧调用错配的核心，不是单纯注册表设计。
2. **最终输入与成功输出有效性**：Schema 字段、反序列化和运行时校验必须分开。hooks 若可改参，最终值仍需重验；输出 Schema 若被声明，成功路径必须真正检查。
3. **稳定身份与逐尝试终态**：调用、审批、任务和重试尝试使用不同身份层；每个实际尝试至多接受一个终态，迟到响应不能倒退状态。
4. **阶段化错误与部分结算**：执行前失败、业务失败、系统故障、Fatal、取消、超时和结果未知需要可机器判定的维度，批次 Fatal 仍要保留已结算事实。
5. **并发安全与双顺序**：模型并行提示不等于执行安全；完成事件可以按完成序，持久历史和模型上下文则按明确规则排序。
6. **取消、超时和资源状态分离**：停止请求、停止等待、协作停稳、强制中断和资源释放是不同承诺，任何单一 signal 或任务 abort 都不能包办。
7. **结果未知与有限重试**：副作用调用的恢复必须保留未知状态，自动重试需要外部幂等、去重、查询或对账依据，而不是依赖注解。
8. **多视图结果与持久边界**：程序结构值、模型内容、界面、日志、外部原始结果、持久事实和遥测可能不同，转换和信息损失必须可见。
9. **长任务与外部执行所有者**：本地、客户端、远程 server 和模型服务已执行工具共享最少的关联语义，但不能虚构相同的执行、取消和恢复保证。
10. **确定性验证与事实权威**：可控故障注入应覆盖竞争、取消、恢复和投影失败；best-effort 遥测只辅助观察，不能成为执行与恢复的唯一依据。

## 尚未验证的内容

1. 五个来源均缺少本次运行事实。性能、实际并发、取消及时性、资源释放、崩溃恢复和副作用次数仍待独立验证。
2. Claude Code 私有实现与完整版本矩阵不可见；experimental Code Mode 和 beta tracing 只能作替代机制对照，动态文档结论只对应 2026-12-09 的英文页面。
3. DeepSeek timeout 文档与测试、Pi Agent 嵌套及动态补充文件、Codex `spec_plan.rs`、`registry_tests.rs`、`mcp_tool_call.rs`、OpenCode projector、history、to-llm-message 和若干 AI 测试仍有固定 blob 缺口。
4. 模型服务已执行工具只有部分交界证据；远程 MCP server 的实际取消、去重、恢复和资源行为没有服务端证据。
5. 通用跨请求或跨进程互斥、资源级冲突、全局并发上限、公平性和背压没有充分证据，不应写成现有业界一致答案。
6. exactly-once、通用崩溃恢复和外部事务不在现有保证内。若目标场景需要，必须补充具体执行记录、幂等、去重或对账协议与故障验证。
7. 不可信工具输出的提示注入、内容净化和富媒体安全未被系统研究；当前只能提出信任边界和可观察性要求，不能宣称已经解决。
8. “最终参数重验”“无效成功输出不得成功”“未知结果不得盲目重试”等要求包含从失效和不变量作出的本质推导，不应因逻辑必要就写成所有来源已经实现。
9. 下列设计问题仍未决：声明与执行绑定是否指向同一个对象；快照怎样恢复；Schema 子集和 coercion；hooks 改参及结果一致性；错误最小维度；并发安全粒度；结果提交顺序；超时覆盖阶段；长任务是否进入第一版；持久字段与外化责任；hooks 信任级别；确定性故障注入范围。

现有材料足以形成候选需求，没有因此自动新增来源或扩大研究问题。若后续设计的选择依赖上述缺口中的具体事实，应登记补充证据和范围影响，再按确认规则补证。

## 供设计阶段考虑的候选方案

| 候选方向 | 可选择的机制 | 适用条件 | 主要代价 | 需要守住的不变量 |
| --- | --- | --- | --- | --- |
| 声明—执行快照 | 对象身份、不可变注册表或声明修订 | 需要防止同名替换；不可变注册表较简单，修订便于持久恢复 | 生命周期、内存和恢复映射不同 | I01、I02、I03 |
| 参数修改策略 | 参数不可变与前置只决策，或允许改参但统一重验 | 前者适合审计简单场景；后者适合兼容转换、权限填充和审批编辑 | 后者增加原值、终值、来源记录和重验成本 | I04、I13 |
| 输入输出校验 | 中央统一校验，或各适配器校验并公开能力矩阵 | 中央机制适合保持一致；适配器适合多 Schema 和外部协议 | 中央需处理多 Schema；分散模式易出现覆盖空洞 | I04、I05、I12 |
| 错误结果模型 | 阶段、类别、是否开始、确定性和可回送性的组合维度 | 需要模型反馈、宿主 Fatal、自动策略或恢复 | 分类映射与隐私处理复杂，不能照抄某项目枚举 | I06、I09 |
| 并发与互斥 | 整批 sequential、滚动互斥池或 RwLock | 分别适合保守简单、参数级安全和共享与互斥混合 | 整批吞吐保守；前缀提交有队头等待；锁有作用域成本 | I07、I14 |
| 结果顺序 | 完成事件按完成序，历史按源序；或其他明确稳定顺序 | 同时需要实时观察和确定上下文 | 消费者必须理解不同顺序及等待关系 | I07、I11 |
| 取消与停止 | 协作 settle、可 abort dispatch、隔离执行器强制停止 | 分别适合轻量本地、可取消任务和需资源隔离的部署 | 强制停止需进程或资源协议，仍不能推出远程回滚 | I08、I14 |
| 进度与长任务 | 临时进度加持久终态，或另增长任务账本 | 前者适合一般进度；后者适合后台和跨进程恢复 | 长任务增加任务 ID、所有者、查询、通知和恢复协议 | I03、I11 |
| 结果持久化 | 仅持久模型投影，或另存完整执行 outcome | 前者成本低；后者利于程序恢复和审计 | 字段一致、隐私、版本和存储成本增加 | I05、I12、I15 |
| 未知结果与重试 | 禁止未知调用自动重试，或基于幂等键、查询、去重的有限重试 | 前者安全保守；后者适合无人值守 | 需要外部协议与对账，仍不天然 exactly-once | I09 |
| 执行所有者适配 | 本地、远程和 hosted 分适配器，共享最小内部结果语义 | 需要避免核心绑定单一执行位置 | 每个所有者需明确能力损失，不可假定同一 hooks 和取消链 | I10、I12 |
| 事实与遥测分层 | 内存执行事实、Session 持久事实和 best-effort 遥测分层 | 需要避免遥测成为错误权威，同时支持不同部署 | 消费者需选择正确事实来源，关联 ID 必须一致 | I11、I15 |

## 调研审查

本文已提交专题调研审查。以下自查针对当前修订版本：

- 五个研究问题均有对应分析；P01—P14、I01—I15、C01—C03、F01—F22、N01—N07 形成从场景、失效、不变量和设计约束到需求的追踪关系。正式清单保留 22 项功能需求和 7 项非功能需求，共 29 项。
- 原领域协议和核心依赖两项非功能需求已分别迁入 C02、C01；N06 保留不可信声明不得替代安全控制的质量目标，进程内扩展的隔离限制迁入 C03。移出的编号不再引用，其余需求编号不重排。
- 五份案例均有固定版本或动态读取日期、覆盖方式、实际阅读范围、候选处置和具体缺口；结构化来源与综合资料表使用相同的 `source_id`。
- 业界比较按一个来源、一个实现层和一个比较环节展开，实际机制与收益、代价、证据边界分开；保留了校验后改参、原始 Schema 回退、无上限并发和 best-effort 记录等反例。
- 需求名称以简要短语概括核心动作和对象；正文分别写明适用对象、触发条件、处理行为、可观察结果和分支；示例只澄清语义，不承担正文遗漏的定义。
- 来源行为链接到对应案例；跨来源统一保证标为本质推导并关联 P 或 I；本项目架构限制标为项目约束。
- 未把静态测试写成测试通过，未把取消写成资源释放，未把持久消息写成完整 outcome，未把 Durable 或注解写成 exactly-once，也未把定向选读写成来源全部覆盖。
- 本文只形成需求与候选方向，未创建 `02-design.md`，未编写验证代码，未确认进入设计。
