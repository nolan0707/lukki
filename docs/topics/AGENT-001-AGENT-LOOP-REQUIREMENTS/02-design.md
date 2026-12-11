# AGENT-001：Agent Loop 技术方案

## 基本信息

- 专题编号：`AGENT-001`
- 专题名称：Agent Loop 需求调研
- 状态：`方案中`，受控状态版本 `revision = 7`；以 [`control/STATUS.md`](control/STATUS.md) 和权威状态为准
- 关联调研：[`01-research.md`](01-research.md)
- 共同基准：[Agent 统一领域模型与组件协作设计](../../architecture/agent-system-design.md)
- 关联 ADR：[ADR-0001](../../architecture/adr/0001-capability-workspace.md)、[ADR-0002](../../architecture/adr/0002-cordis-inspired-interaction.md)、[ADR-0003](../../architecture/adr/0003-multi-surface-host.md)
- 计划哈希：`4a42db83146e7f88ce2deec4fa0e5c9f8be0cfa5c41d0fed3e7ea3c164e6fb67`
- 已确认调研哈希：`394b780950c770fe3046e6150ff11da40a57a2dbf99cc2c391b76f16d85c8430`
- 当前调研哈希：`307c5208649c07e2b5e8f1856f80f97e210793f16bfac57f7c8501d783009efa`；与已确认版本相比只有表格对齐空白变化，没有语义差异
- 更新时间：2026-12-11

## 前置条件与确认

`research-workflow check` 返回 `方案中`、`revision = 7` 且无诊断，说明已进入设计阶段。`verify` 仍报告 `INPUT_CHANGED`，因为当前调研正文只有表格对齐空白变化，但哈希已不同于确认记录；本文不因此把当前哈希写成新的用户确认。本文只是候选设计，尚未获得用户设计确认；设计确认前不编写本项目实验、验证或稳定实现代码。

本方案沿用共同基准的 U-D01—U-D12、U-I01—U-I15、对象基数和端到端流程。Run 的逻辑身份及公开终态由 Runtime 拥有，Loop 负责 Turn、Step 和 Attempt 的推进并给出本次执行结果；Loop 不另设一套与 Runtime 竞争的 Run 终态。

当前 `01-research.md` 含 P01—P08、I01—I08、C01—C03、F01—F20、N01—N05 和 N07—N10，但没有 E/M 定义。本方案的 E/M 因而是设计阶段候选口径，不是调研已经确认的内容，也没有实测结果。是否回补调研或直接随本设计确认，列入未决事项。

## 设计目标与非目标

### 目标

1. 建立“输入准入—请求模型—处理完整响应—结算本地工具—反馈后续请求—结束”的闭环，覆盖 P01—P08，并保持 I01—I08。
2. 按共同基准区分 Session、运行实例、Command、Run、RunExecution、Turn、Step、ModelAttempt、ToolCall、ToolAttempt、Interaction 和 WaitingPoint，避免输入、实际执行、重试、工具执行和终态互相冒充。
3. 提供前端无关的 `AgentLoop`、公共运行句柄、类型化事件和交互回复入口，使 Runtime 只依赖 Core、Loop、Session 即可组合完整能力。
4. 固定 Provider 中立的最小 Model 契约，包括不可变请求、流式响应、能力约束、错误分类和取消，不建立 Model 专题或接入具体 Provider。
5. 分离 Session 事实、历史与模型投影、Provider 请求副本、实时通知、可合并视图和遥测，分别表达持久化、终态、idle、后台结束、事件流结束和资源释放。
6. 最小主干采用内存 Session、同 Session 单活动执行、一次输入对应一个 Run/Turn、顺序工具、无自动重试、截断即停止和协作取消；条件能力只有在相应场景激活后才进入实现。
7. 用可控模型、工具、存储和时钟验证正常、工具反馈、失败、截断、重试、取消、反馈暂停和恢复，不以真实模型成功案例代替正确性验证。

### 非目标

- 不实现具体模型供应商、认证、连接池、Provider 私有协议或真实模型评测。
- 不展开 Session 存储介质、Context 压缩与裁剪算法、Tools 权限产品、Runtime 跨 Session 调度和接入协议内部实现。
- 不纳入规划、记忆、多 Agent、确定性 Workflow、MCP、具体工具生态或完整 Agent 产品。
- 不承诺外部副作用 exactly-once、事件 exactly-once、任意资源均可强制释放或跨 Session 公平。
- 不把相同文本去重、调用 ID 去重或单 Session 串行解释为崩溃恢复和副作用安全。
- 不设置没有实测依据的毫秒、吞吐、内存、费用或任务质量阈值。

## 问题与需求追踪

### 设计决策索引

| 决策 | 内容 | 对应共同决策 |
| --- | --- | --- |
| D01 | 分离 Session、实例世代、Command、Run、Turn、Step 和两类 Attempt | U-D01、U-D02 |
| D02 | Runtime 负责命令和 Run，Loop 通过 `LoopRunHandle` 暴露本次执行、Turn 结果和控制入口 | U-D04、U-D05 |
| D03 | 每次 ModelAttempt 使用不可变 `PreparedContext`、工具声明—执行绑定和模型配置 | U-D03 |
| D04 | 重试留在原 Step；部分输出留在原 Attempt，不复制输入、助手事实或工具结果 | U-D02 |
| D05 | 本地调用先校验、再准入、后执行；逻辑 ToolCall 与 ToolAttempt 分离且只结算一次 | U-D06 |
| D06 | 工具反馈、模型失败、权限、协议、取消、控制和清理错误分通道处理 | U-D08、U-D12 |
| D07 | 只有继续条件完整时才新建下一 Step；Turn 结果与 Run 终态分层发布 | U-D04 |
| D08 | 取消请求、停止扩张、协作停稳、强制中止、终态和资源清理分别观察 | U-D08 |
| D09 | 同 Session 原子准入和单写权；输入、事件和模型结果分别定义顺序与背压 | U-D11 |
| D10 | Interaction 保留逻辑关联，WaitingPoint 由 Runtime 原子裁决，Loop 消费唯一裁决 | U-D07 |
| D11 | 事实、投影、Provider 副本、通知、视图和遥测分别保存与测量 | U-D03、U-D04 |
| D12 | 恢复分只读、可写、显式续跑、挂起移交和持久执行恢复；未知副作用不盲放 | U-D09 |
| D13 | 可控替身、虚拟时钟、故障注入和固定评价口径支持确定性验证 | U-D12 |
| D14 | Core 只放共享标识、基础消息词汇和取消原语，公共接口不含 Provider、CLI、HTTP 或 Tokio 类型 | U-D10 |

### P/I/C 逐项追踪

以下六列分别记录设计决策、问题、不变量、需求或约束及未解决限制。分支覆盖以需求正文为准，实例化示例只用于核对可解释性。

| 编号 | 设计决策 | 解决的问题 | 保持的不变量 | 覆盖的需求 / 遵守的约束 | 未解决的限制 |
| --- | --- | --- | --- | --- | --- |
| P01 | D03、D05、D07：完整助手输出与每个工具结果进入下一请求边界 | 模型—工具—结果—再请求闭环 | I01—I03；U-I03、U-I04 | F02—F06；C01、C02 | 投影可以损失信息，但不得无声丢失调用关联 |
| P02 | D01、D04：Run/Turn/Step/Attempt 分层 | 工作、逻辑迭代和实际请求的归属 | I04—I06；U-I01 | F01、F07、F11、F14 | 多 Turn Run 和恢复执行不是最小实现 |
| P03 | D05、D06：不可信调用完整校验，无法关联时走协议/控制失败 | 缺失、重复、冲突或截断的工具调用 | I01、I03、I08；U-I09 | F03、F04、F08；N08 | 具体 Schema 和工具权限策略由 Tools 决定 |
| P04 | D06：工具结果与控制错误分离 | 可反馈失败和不可继续失败的分流 | I08；U-I11 | F09；N04 | Provider 原始错误到中立分类需要适配器契约测试 |
| P05 | D09、D11：按 ID 关联，逻辑结果顺序与通知完成顺序分离 | 异步工具、事件和模型结果顺序 | I03、I04；U-I14 | F13、F16；N07 | 高负载容量和时延没有实测 |
| P06 | D02、D07、D08、D10：继续、等待、取消、终态和清理分层 | 持续运行中的边界和资源释放 | I05—I07；U-I06、U-I10 | F07、F10、F12、F15、F17、F19、F20 | 强制中止由 Runtime/部署能力执行 |
| P07 | D12：先取得写权并重验证，再决定修复或续跑 | 跨进程恢复与未知副作用 | I02、I03、I06；U-I02、U-I12、U-I13 | F18；N09 | 不承诺所有崩溃窗口和外部系统均可恢复 |
| P08 | D02、D11、D13：分层轨迹和确定性重放 | 可观察、可定位、可重复验证 | I06；U-I05、U-I15 | F11、F13；N01—N05；C01—C03 | 当前无本项目运行事实 |
| I01 | D03：准备后冻结，重试不得原地修改旧快照 | P01、P03 | 请求一致性；U-I03 | F02、F06；N03 | 显式重捕必须产生新修订，不能修改已发请求 |
| I02 | D05、D07、D11、D12：事实和结果沿明确边界进入下一 Step | P01、P07 | 因果完整性；U-I04、U-I05 | F06、F18；N02、N03、N09 | 压缩算法及持久屏障由相邻专题确认 |
| I03 | D05、D10：ToolCall 与 WaitingPoint 各有一次有效结算 | P01、P03、P05、P07 | 一次逻辑结算；U-I09 | F03—F05、F18；N04、N08 | 不推出外部副作用 exactly-once |
| I04 | D01、D04、D09：完成、重试和通知顺序不改变逻辑归属 | P02、P05 | 逻辑过程与实际执行分离；U-I01、U-I14 | F05、F14、F16；N03、N07 | 并行策略需要单独验证 |
| I05 | D07、D09、D10：未欠响应、工具结果和必处理输入才可正常完成 | P02、P06 | 继续条件完整；U-I04、U-I06 | F07、F12、F15、F17、F20 | 外部 `until` 是条件策略 |
| I06 | D02、D07：Turn 结束、Run 终态、idle、通知结束和释放分别观察 | P02、P06—P08 | 终态唯一且可观察；U-I06 | F01、F07、F11、F13；N02、N04 | 多 Turn Run 时中间 Turn 不得发布 Run 终态 |
| I07 | D08：取消接受后禁止新 Attempt、工具、重试和交互 | P06 | 取消后不再扩张；U-I10 | F10、F12、F17；N05 | 已发生外部效果不能撤销 |
| I08 | D06：保留错误来源和首因，清理错误另列 | P03、P04 | 错误通道不混淆；U-I11 | F04、F08、F09；N04、N08 | 不依据错误字符串猜测未知错误 |
| C01 | D01、D02、D14：Composition Root 注入具体能力，Runtime 只接触 Loop/Session 契约 | P01、P08 | U-D05、U-D10 | 所有公共接口 | 若未来要求 Runtime 逐命令直接重组 Context/Tools，需先补 Loop 选择器契约或另提 ADR |
| C02 | D02、D06—D11：变更审查字段、终态、顺序、取消、重试、同步返回与事件的关系 | P01、P08 | U-I05、U-I06 | 公共契约演进 | 尚无兼容性实验和旧版本调用方 |
| C03 | D13：性能只规定测量点，不设未经验证的数值保证 | P08 | U-I15 | N05、N07、N10 的评价边界 | 当前没有性能基线 |

### F/N 逐项追踪

| 编号 | 设计决策及正文分支覆盖 | 解决的问题 | 保持的不变量 | 关联需求或约束 | 未解决的限制 |
| --- | --- | --- | --- | --- | --- |
| F01 | Runtime 幂等准入后调用 `start_turn`；新输入只追加一次，已有历史复用；相同文本的新 InputId 是新输入；崩溃恢复走 F18 | P02 | I02、I06 | D01、D02、D12 | Command 去重和事实提交细节由 Runtime/Session 确认 |
| F02 | 固定消息、指令、工具声明—执行绑定、模型和生成参数；等待期间变化只影响未来修订；完整完成、显式错误、取消之外，提前 EOF 和缺少结束标记均非完成 | P01 | I01 | D03、D04 | 各 Provider 的完整性标记需适配验证 |
| F03 | 按执行所有者区分本地调用和 Provider 已执行结果；后者只保留事实；所有者不明或缺必要 ID 时不执行并进入 F04/F09 | P01、P03 | I03、I08 | D05、D06 | 私有扩展需显式转换，不按名称猜测 |
| F04 | 分发前检查 ID 存在且响应内唯一、工具存在、参数完整可解析并符合最终 Schema；可关联则回校验错误，不可唯一关联则协议/控制失败；同名调用仍按 ID 分开 | P03 | I03、I08 | D05 | 参数被 hook 或审批修改后必须重新校验 |
| F05 | 已接纳 ToolCall 只有一个逻辑结果；未启动取消、运行失败和已完成成功分别结算，清理不得再补相反结果；ToolAttempt 重试不新增逻辑结果 | P01、P05 | I03、I04 | D05、D08 | 用结果确定性和副作用知识表达 Unknown，不增加第四种静默终态 |
| F06 | 续步输入包含完整助手消息和每个应回送调用的唯一结果及原 ID；并行反序完成不得错配；最终不再请求时不构造额外请求 | P01 | I01、I02 | D03、D07 | 投影损失须显式记录，不能删除必要关联 |
| F07 | 工具齐备、已接纳 steering 或显式策略要求时才继续；无工具且无待处理输入时完成；失败、取消、限制各有原因；每个 Turn 只结算一次，Runtime 只发布一个 Run 终态，之后禁止扩张 | P02、P06 | I05—I07 | D02、D07 | 多 Turn Run 的 Run 终态由 Runtime 汇总 |
| F08 | 长度原因、缺失协议结束标记和部分 JSON 都禁止执行相关工具；最小策略为 `Limited(OutputTruncated)`；条件策略可回送错误或有界续写，续写达到上限后失败 | P03、P04 | I08 | D06 | 最小默认选停止；回送和续写需另行验证 |
| F09 | 八类错误分别覆盖校验、工具执行、工具/模型权限、可重试模型或传输、不可重试模型、截断/协议、调用方取消、内部及清理失败；未知来源或可重试性按不可重试控制失败；清理保留首因和全部错误 | P04 | I08 | D06、D08 | HTTP 状态码不是跨 Provider 通用协议 |
| F10 | 模型连接/流、工具、退避和反馈暂停均可取消；接受后停新请求、工具和重试；未启动、已完成和执行中竞争分别结算；随后清理模型流、工具任务和 Loop 观察资源，再形成取消结果；强制路径另记 | P06 | I03、I06、I07 | D08 | 不响应协作取消的外部资源可能残留 |
| F11 | 句柄提供 Run/Turn 关联、最终新增消息和唯一执行结果；终态分完成、失败、取消、限制及原因；Command 回执、Step/Tool 结束、Run 终态和实例 idle 不互相替代 | P02、P08 | I06 | D02、D07、D11 | idle 与后台结束由 Runtime 观察 |
| F12 | 最小实现对活动 Session 的新启动返回 `AlreadyRunning`；选择排队、steer 或独立 Run 时必须返回明确目标和状态；已接纳输入恰好启动或明确取消，相同文本不自动去重 | P06 | I05、I07 | D01、D09 | 最小实现不启用运行中多输入 |
| F13 | 条件过程事件含 Run/Turn/Step/Attempt/ToolCall 关联及开始、结束、原因；增量另带消息/块标识；完整最终消息独立查询；批处理可不启用增量 | P05、P08 | I04、I06 | D02、D11 | 实时通知不自动可重放 |
| F14 | 仅重试明确可重试模型/传输错误；保持 Run/Turn/Step，创建新 ModelAttempt；有上限和退避，可采用 Retry-After；部分输出不拼接；成功、不可重试、耗尽或取消即停，退避可取消 | P02、P06 | I01、I02、I04 | D04、D06 | 最小实现无自动重试；启用时必须配置上限 |
| F15 | 条件限制 Step、Run 工作量、token、费用和外部 `until`；在启动、下一 Step 和新 Attempt 前检查，响应后更新；耗尽后不再扩张并结算已接纳调用；缺失用量记未知 | P06 | I05、I06 | D07、D13 | 预算单位和来源由部署策略固定 |
| F16 | 条件并行必须有上限并遵守互斥范围；全顺序合法；各调用独立结算，通知按实际完成而模型结果按确定的响应声明顺序；部分失败和取消仍结算其余调用 | P05 | I03、I04 | D05、D09 | 最小实现为顺序工具 |
| F17 | steering 指定目标 Run/Turn 并在下一次准备请求时生效，不能改写已发 Attempt；无后续请求时转 follow-up 或明确未生效；follow-up/pending 记录目标和队列状态，定义与完成、取消竞争及保留/清除规则 | P06 | I05、I07 | D03、D09 | 具体队列保留策略由 Runtime/Session 协同确认 |
| F18 | 恢复先认领执行所有权并重验证；识别未关闭 Run、Attempt、ToolCall；未知副作用只核对、挂起、转人工或失败；仅安全操作可新增 Attempt；恢复有界，无所有权不得推进 | P07 | I02、I03、I06 | D12 | 不承诺外部副作用恰好一次 |
| F19 | 分别配置整体截止、单请求、流空闲和取消宽限；记录起点、阶段和后续动作；流空闲不等同整体截止；宽限耗尽只请求 Runtime 强制处理，不伪报已清理 | P06 | I05—I07 | D08、D13 | 实际数值和时延待测量 |
| F20 | 暂停时公开 Interaction/WaitingPoint 和 Run/ToolCall 关联，不启动新 Step/ToolAttempt；批准或成功反馈后继续并进入下一投影；独立人工停止可结束，负反馈作为事实继续；暂停可取消，超时才由 F19 激活 | P06 | I05—I07 | D10 | 工具权限拒绝仍先形成工具结果，不与独立人工停止混同 |
| N01 | 脚本化响应、工具成功/失败/挂起、流中断和取消；控制每次释放与虚拟时钟；断言请求数、历史、结算和终态；同脚本得到相同规范逻辑序列 | P08 | 全部 | D13 | 未运行前只有验证设计 |
| N02 | 记录 Run/Turn/Step/ModelAttempt/ToolCall/ToolAttempt 及开始、结束、取消、清理、终态原因；最终文本、费用不能代替调用轨迹 | P08 | I06 | D01、D11 | 日志格式不是外部协议 |
| N03 | 已捕获快照只读；自动传输重试复用语义快照，仅 Attempt 身份变化；显式重捕产生新 ContextRevision；均不得复制历史 | P01、P02 | I01、I02、I04 | D03、D04 | 重捕策略属于条件扩展 |
| N04 | 工具、模型、控制和清理错误保留来源；单项清理失败不阻断其余清理；聚合全部错误、只发布一个执行结果并释放活动所有权 | P04、P08 | I04、I06、I08 | D06、D08 | 外部不可控资源须标记 Incomplete/Unknown |
| N05 | 分别注入模型连接/流、工具、退避、反馈暂停和清理中的取消；断言无扩张、唯一结算、资源状态；虚拟时钟测分支，墙钟另测实际时延 | P06、P08 | I06、I07 | D08、D13 | 不以配置值冒充实测时延 |
| N07 | 事件、模型结果和输入分别定义顺序；每个队列声明容量及满时等待/拒绝；必需生命周期事件不静默丢弃；慢消费者不改变结果归属或终态 | P05、P08 | I04、I06 | D09、D11 | 容量与高负载表现待验证 |
| N08 | 模型输出和工具输入均不可信；无效、重复、未知、不可解析、Schema 不符和截断输入不执行；工具权限与模型授权分源 | P03、P04 | I03、I08 | D05、D06 | 沙箱和审批界面不在 Loop |
| N09 | 分别记录 Session 已接受事实、可选持久屏障、已进入模型投影和通知已交付；文本增量不自动成为可恢复事实；一种状态失败不改写其他状态 | P07、P08 | I02、I06 | D11、D12 | 不预设统一事务或存储介质 |
| N10 | 按 Run/Step/Attempt/ToolCall 记录用量、费用、首输出、耗时和重试；指标带层级身份，缺失为 Unknown；单次观测不形成阈值 | P08 | 可观察性；U-I15 | D11、D13；C03 | 当前没有性能或成本基线 |

## 方案

### 领域对象与所有权

| 对象 | 所有者 | Loop 中的职责和边界 |
| --- | --- | --- |
| Session / Fact | Session | `SessionId` 是稳定逻辑身份和事实域；Loop 只提交带来源关联的事实并读取确定历史边界 |
| 运行实例 | Runtime | `InstanceRef { InstanceId, InstanceGeneration }` 标识实际执行所有权；Loop 在写入、交互和清理时核对世代 |
| Command | Runtime | 接收、准入、开始和结算均不进入 Loop 状态机；Loop 只接收已准入工作 |
| Run | Runtime 拥有身份，Loop 执行 | `RunId` 供调用方关联；默认一个 Run 一个 Turn，多 Turn 只能由显式续跑或合并策略形成 |
| RunExecution | Runtime 建立关联，Loop 执行 | `RunExecutionId` 关联 RunId 和当前 InstanceRef；恢复、续跑和移交保留 RunId，新增 RunExecution，旧执行不能结算新执行 |
| Turn | Loop | 一次输入处理单元；每个 Turn 有唯一逻辑结果 |
| Step | Loop | 一次逻辑模型—工具迭代，含一次完整模型输出及其本地工具批次；最终无工具响应也是一个 Step |
| ModelAttempt | Loop 协调，Model 执行 | 一次实际 Provider 请求；传输重试新增 Attempt，不新增 Step |
| ToolCall | Tools 管执行，Loop 协调 | 一次逻辑工具调用；校验失败可以没有 ToolAttempt |
| ToolAttempt | Tools | 一次实际工具执行尝试；只有明确安全依据才能新增 |
| Interaction | Runtime 路由，Loop 表达需求 | 跨恢复可保留的逻辑审批或补充输入关联 |
| WaitingPoint | Runtime 裁决，Loop 等待 | 一次具体实例世代下的等待；只接受一个有效裁决，恢复或移交新建等待点 |

基数沿用共同基准：Session 有 0..n Run；Run 有 1..n Turn 和 0..n 次实际执行；Turn 有 1..n Step；Step 有 1..n ModelAttempt 和 0..n ToolCall；ToolCall 有 0..n ToolAttempt。查询、订阅和控制命令不自动创建 Run 或 Turn。排队时只预留 RunId，尚未启动的 Run 不创建 Turn。

### 组件和数据流

```text
调用方
  → Runtime：Command 接收、去重、准入、排队或拒绝
  → Session：输入事实幂等准入、确定历史边界、写权
  → Runtime：建立 Run 与 InstanceRef 关联
  → AgentLoop.start_turn：取得 LoopRunHandle
  → Loop：预留 ModelAttemptId 并选择 AttemptPolicy
  → Context：形成不可变 PreparedContext 和 ContextRevision
  → Loop：把预留 ID 固化为 ModelAttempt::Prepared
  → Model：以该 ModelAttemptId 启动流式请求，实际发送另记 dispatch
  → Loop：定稿完整响应，识别本地与 Provider 已执行工具
  → Tools：校验、准入、可选审批、ToolAttempt、逻辑结果
  → Session：按写权提交助手输出、调用和结果事实
  → Context：从最新确定边界形成下一 Step 投影
  → Loop：继续或给出 Turn 结果
  → Runtime：发布唯一 Run 终态并分别观察 idle、后台和资源状态
```

Loop 内的易失状态只包括当前 Turn/Step、活动 Attempt、已接纳 ToolCall、等待点、取消和策略计数。Session 不决定下一步，Context 不保存第二份权威历史，Tools 不决定 Run 是否继续，Runtime 不实现 Loop 算法。

### 正常完成与工具反馈

1. Loop 在开始每个 Step 前检查取消、截止、预算、写权和继续条件。
2. Loop 预留 ModelAttemptId 并把它交给 Context。Context 返回不可变请求视图、`ToolDeclarationSnapshot`、模型能力和损失记录。准备成功后，Loop 固定该修订并把预留 ID 固化为 `ModelAttempt::Prepared`；准备来源失败时只有失败关联，不虚构已经形成的实际 Attempt。
3. 只有收到完整 `ModelCompletion` 才能定稿助手消息。无本地工具且无后续输入时，保存最终消息并结束 Turn。
4. 有本地工具时，Loop 先分区 Provider 已执行结果和本地调用；后者经 Tools 校验与准入。无效调用不执行，能关联时形成校验结果，不能关联时进入协议/控制失败。
5. Loop 为已准入调用取得有界执行许可，再调用 `begin_execution` 创建 ToolAttempt 和执行句柄。审批需求只形成等待，不提前创建执行句柄。
6. 本批已接纳调用全部形成唯一结果后才允许续步。通知完成顺序可以不同，Session 和下一模型输入采用响应中声明的逻辑顺序。
7. 下一 Step 的 Context 必须能取得上一步完整助手输出和每个应回送结果。工具失败、权限拒绝和负反馈均可作为模型可见事实，不自动成为 Loop 控制失败。

### 失败、截断、重试和限制

- 普通工具执行失败形成工具结果；模型无效请求、认证、授权和未知模型不重试；明确可重试的限流、服务或传输错误只有启用 F14 时才进入有界退避。
- 提前 EOF、缺失必要结束标记、未知结束原因和无法匹配的消息块属于协议或传输失败，不能产生正常完成。
- 最小截断策略不执行该响应中的本地工具，保存可核对的原因后以 `Limited(OutputTruncated)` 结束。回送截断错误和有界续写是条件策略，续写仍不完整时不得无限继续。
- ModelAttempt 的部分文本和参数增量仅属于原 Attempt 的观察或诊断副本。重试不得拼接多份部分输出，也不得重复追加用户输入、完整助手输出或工具结果。
- 达到 Step、时间、用量、费用或外部停止条件后不再开启新工作；已接纳工具仍按 F05 结算，终态记录具体限制类型。Provider 未返回用量时为 `Unknown`，不是零。

### 取消、暂停与清理

```text
取消请求已记录
  → Loop 接受并关闭扩张闸门
  → 传播到模型流、ToolAttempt、退避计时和交互等待
  → 已接纳调用按实际完成/失败/取消竞争唯一结算
  → 协作停稳，或宽限耗尽后由 Runtime 请求强制中止
  → Loop 完成其可控清理并报告未决资源
  → Turn 取消结果 → Runtime Run 取消终态
  → 事件流结束、实例 idle、后台结束和资源释放分别观察
```

取消请求返回只表示请求被记录或接受，不表示已停稳。已完成的工具结果不能被取消覆盖；执行中工具若实际成功先完成则保留成功，否则形成取消结果，并用 `OutcomeKnowledge::Unknown` 和 `EffectKnowledge` 说明外部结果及副作用是否确定。强制中止不撤销副作用，也不能把未释放资源写成 `Released`。

需要反馈时，Loop 建立 Interaction 和 WaitingPoint，再发出请求供 Runtime 登记。Runtime 先原子裁决首个有效回答、重复、冲突、旧世代和取消，再把裁决交给 Loop。批准后 Tools 仍须重新校验和准入；工具权限拒绝形成工具结果，独立人工停止策略才可结束当前工作。暂停期间取消走同一取消路径。

### 恢复

| 模式 | Loop/相邻能力的动作 | 明确禁止 |
| --- | --- | --- |
| 只读冷恢复 | Session 验证有效提交位置并构造只读视图；Loop 不启动 | 取得写权、修复事实、自动续跑 |
| 可写恢复 | 取得新世代写权，重读最新位置，追加可辨认修复记录 | 把修复成功当成执行恢复 |
| 显式续跑 | 调用方选择目标 Run/输入，保留已有 RunId，建立新 Command、InstanceRef 和 RunExecution 后启动 | 复活旧后台任务或 Provider 私有现场，或把续跑强制改成新 Run |
| 挂起移交 | 持久化挂起边界，旧等待点失效，新实例建立新 WaitingPoint | 旧实例和新实例同时推进 |
| 持久执行恢复 | 认领所有权，验证 Run、Step、Attempt、ToolCall 和检查点，按有界预算继续 | 将结果未知且可能有副作用的行动按未开始重试 |

对未知工具结果只能查询、对账、保持未决、转人工或明确失败。只有部署认可的幂等查询、外部去重或对账依据充分时，才可在原 ToolCall 下新建 ToolAttempt。Provider 请求是否已产生费用也需标为未知；旧世代返回的工具请求不得执行。

### 最小主干与条件扩展

最小主干包括：共享标识和消息词汇、内存 Session、单 Session 单活动执行、一个 Run/Turn、不可变请求、统一 Model 流、完整响应定稿、本地工具校验和顺序执行、唯一结果、Turn/Run 分层结果、协作取消、必要控制事件、分层查询和资源清理。

条件扩展包括：富生命周期与文本增量、自动模型重试、预算和超时策略、有界并行与互斥、运行中输入、多 Turn Run、端到端人工审批通道和外部反馈暂停、持久化屏障与恢复、强制中止、截断反馈或续写。Tools 对审批需求的表达和必需审批失败关闭仍属于主干；未部署交互通道时不能默认批准。未启用能力在能力视图返回明确的 `Unsupported`，不能用空成功、默认批准或伪造空状态代替。

## 能力边界与依赖

| Crate | 本方案使用或提供的内容 | 不承担 |
| --- | --- | --- |
| `agent-core` | 跨组件 ID 新类型、`InstanceRef`、基础角色/内容块/调用关联、Provider 中立取消信号和原因 | RunPolicy、Fact、PreparedContext、ToolResult 富视图、调度和具体错误策略 |
| `agent-model` | `ModelService`、`ModelRequest`、流式响应词汇、能力、用量和中立错误 | Loop 控制、Session 历史、本地工具执行 |
| `agent-tools` | `ToolDeclarationSnapshot`、调用准备、校验、准入、执行句柄、ToolAttempt 和资源状态 | Loop 继续/终止、Runtime 路由和审批界面 |
| `agent-session` | 事实追加、确定历史视图、写权/世代 fencing、恢复和提交状态 | 下一步决策和跨 Session 公平 |
| `agent-context` | `PreparedContext`、ContextRevision、模型能力与损失记录 | 修改原始事实、决定请求或工具时机 |
| `agent-loop` | `AgentLoop`、`LoopRunHandle`、Turn/Step 状态机、事件、交互回复、重试/停止/取消 | 具体 Provider、存储算法、投影算法、前端交互 |
| `agent-runtime` | Command、Run 身份和终态、实例、交互原子裁决、idle、后台与关闭协调 | 直接 Model/Context/Tools 调用和 Loop 算法 |

依赖保持为 `loop -> core/model/tools/session/context` 和 `runtime -> core/loop/session`，不修改白名单。Composition Root 将具体 Model、Tools、Session、Context 注入 Loop，再把 Loop 和 Session 公共契约注入 Runtime。

Loop 公共事件只暴露 Core 标识及 Loop 自有的只读摘要，例如 ContextRevisionId、工具调用关联、能力不支持原因，不向 Runtime 泄露 `PreparedContext`、Tools 富类型或 Provider SDK 类型。该契约足以支持预组装的 Runtime 路径。

当前缺口是“Runtime 在每条命令中直接选择不同 Context/Tools 实例”没有公共契约；本方案不把它当成最小需求。若后续确认该场景，优先增加 Loop 所有的类型化 `RunCapabilitySelector` 或工厂入口；只有该方式仍无法表达时才提出 ADR 和白名单调整，不能由 Runtime 直接新增依赖绕过限制。

## 接口与生命周期

### Rust 风格候选契约

以下只固定语义，不是稳定签名。Future、Stream、trait 对象和取消原语的具体形式在实现前按 Rust 1.100.0 与依赖选择复核。

```rust
pub trait AgentLoop: Send + Sync {
    fn start_turn(
        &self,
        request: StartTurnRequest,
    ) -> BoxFuture<'_, Result<LoopRunHandle, LoopStartError>>;
}

pub struct StartTurnRequest {
    pub run: RunId,
    pub execution: RunExecutionId,
    pub turn: TurnId,
    pub input: InputId,
    pub session: SessionId,
    pub instance: InstanceRef,
    pub policy: LoopPolicy,
}

// 句柄关联 Runtime 的 Run，但不拥有公开 Run 终态。
impl LoopRunHandle {
    pub fn identity(&self) -> &LoopExecutionIdentity;
    pub fn snapshot(&self) -> LoopExecutionView;
    pub fn subscribe(&self, options: SubscriptionOptions)
        -> Result<LoopEventStream, SubscribeError>;
    pub fn submit_input(&self, input: LoopInput)
        -> BoxFuture<'_, Result<InputReceipt, InputError>>;
    pub fn apply_interaction_verdict(&self, resolution: InteractionResolution)
        -> BoxFuture<'_, Result<VerdictReceipt, VerdictError>>;
    pub fn request_cancel(&self, request: CancelRequest)
        -> BoxFuture<'_, Result<CancelReceipt, CancelError>>;
    pub fn wait_turn_result(&self) -> BoxFuture<'_, TurnResult>;
    pub fn wait_fact_state(&self) -> BoxFuture<'_, FactState>;
    pub fn wait_resource_state(&self) -> BoxFuture<'_, ResourceState>;
}

pub struct InteractionResolution {
    pub interaction: InteractionId,
    pub waiting_point: WaitingPointId,
    pub instance: InstanceRef,
    pub verdict: InteractionVerdict,
}

pub trait RecoverableAgentLoop: AgentLoop {
    fn recover(&self, request: LoopRecoveryRequest)
        -> BoxFuture<'_, Result<LoopRunHandle, RecoveryError>>;
}
```

相同 Run/RunExecution/Turn/Input 的相同启动请求返回原处理关联；相同标识但载荷冲突返回 `Conflict`。RunId、RunExecutionId 的创建和 Command 去重属于 Runtime。Loop 对未准入输入不启动模型或工具。`RecoverableAgentLoop` 是条件能力，不让最小内存实现伪装支持恢复。

`InteractionResolution` 必须同时携带 InteractionId、WaitingPointId 和当前 InstanceRef，避免一个 Loop 句柄存在多个交互时只凭裁决内容路由。Loop 核对它与当前等待关系一致后再交给 Tools；旧世代或已结算回复不再次生效。

### 最小 Model 契约

```rust
pub trait ModelService: Send + Sync {
    fn capabilities(&self, model: &ModelRef)
        -> BoxFuture<'_, Result<ModelCapabilities, ModelError>>;

    fn stream(
        &self,
        request: ModelRequest,
        cancel: CancellationToken,
    ) -> BoxFuture<'_, Result<ModelResponseStream, ModelError>>;
}

pub struct ModelRequest {
    pub attempt: ModelAttemptId,
    pub instance: InstanceRef,
    pub model: ModelRef,
    pub request: ProviderNeutralRequest,
    pub context_revision: ContextRevisionId,
    pub request_snapshot: RequestSnapshotId,
    pub tool_declarations: ToolDeclarationSnapshotId,
}

pub enum ModelStreamItem {
    Started { attempt: ModelAttemptId },
    MessageStarted { message: MessageId },
    ContentDelta { message: MessageId, block: BlockId, delta: ContentDelta },
    Usage(Usage),
    Complete(ModelCompletion),
}

pub struct ModelCompletion {
    pub message: Message,
    pub stop: StopReason,
    pub usage: Usage,
}
```

语义约定：

- `ProviderNeutralRequest` 由 `agent-model` 定义，Context 负责生成，Loop 将它与预留后固化的 ModelAttemptId 组装为 `ModelRequest`。Model 的 ProviderRequestAdapter 只在请求副本上转换具体协议，不反向修改 PreparedContext。
- `ModelRequest` 在调用后不可变。自动传输重试预留并创建新的 ModelAttempt，但按 AttemptPolicy 复用语义内容；显式重捕使用新 ContextRevision，不能改写已发副本。
- `ModelResponseStream` 的每个元素带 Attempt 关联，完整响应以恰好一个 `Complete` 或明确错误结束。提前 EOF、缺少完成标记和未知终止原因由 Loop 转为不完整响应。流必须提供显式关闭语义，丢弃对象不能成为唯一清理保证。
- `StopReason` 至少区分正常结束、工具使用、长度限制和拒绝。未知值不得映射为正常结束；Provider 内部暂停或私有续跑字段由适配器处理，未支持时明确报错。
- `ModelCapabilities` 分别表达流式、工具调用、Provider 工具结果、并行工具、输入模态、输入/输出上限；未知使用 `Unknown/None`，不得当作能力具备，也不得把缺失用量当零。
- `ModelError` 保留 `InvalidRequest`、认证、授权、模型不存在、限流、服务、连接/超时/重置、流中断、协议、取消和内部缺陷等来源，并带 `Retryable { retry_after }`、`NotRetryable` 或 `Unknown`。`Unknown` 在 Loop 中按不可重试控制失败处理，原始错误链保留但不向事件泄露秘密。
- 取消通过 Core 的 Provider 中立信号传入。Model 只承诺传播和报告响应状态，不承诺远程生成已经停止或费用未发生。
- Provider 请求副本由 Model/适配层保存，可含私有续跑字段；它不是 Session 事实，也不能直接被另一 Provider 重放。公开事件只含中立摘要。

Tools 与 Context 的具体签名由各自专题定稿。Loop 对它们的最低要求是：Tools 能对固定 `ToolDeclarationSnapshot` 完成校验、准入、取消和一次逻辑结算；Context 能返回不可变、可核对、带损失记录的模型输入。若审批修改参数，Tools 必须重新校验最终输入。

### 状态机

```text
Turn：Admitted → Preparing → AwaitingModel → ProcessingResponse
                   → AwaitingTools → Preparing（仍需模型判断）
                   → WaitingForInteraction → Preparing / Finalizing
                   → Finalizing → Completed | Failed | Cancelled | Limited
                   → Suspended（仅挂起能力；不是 Run 终态）

Step：Preparing → AwaitingModel → ProcessingResponse
                  → AwaitingTools → Closed
                  → Closed（无工具最终响应）

ModelAttempt：Prepared → Streaming → Complete
                          → RetryableFailure | Failed | Cancelled

ToolCall：Received → Validated → WaitingForAdmission → Admitted → Executing
           ├→ ValidationFailed | AdmissionDenied | Cancelled
           └→ Succeeded | Failed | Cancelled
              另带 OutcomeKnowledge = Known | Unknown 与 EffectKnowledge
```

共同基准与本文采用同一表达：结果未知是确定性和副作用知识属性，不是 AGENT-001 F05 之外的第四种逻辑终态。恢复期间的未知执行迹象可以先记录审计事实，随后仍以有来源的成功、失败或取消之一完成唯一逻辑结算。

### 事件、视图与观察状态

`LoopEventEnvelope` 至少携带 EventId、当前 InstanceRef、SessionId、RunId、RunExecutionId，以及适用时的 TurnId、StepId、ModelAttemptId、ToolCallId、ToolAttemptId、InteractionId 和 WaitingPointId。`sequence` 只在声明的当前执行观察面内排序，不扩展为跨恢复全序。

控制面最小事件包括执行开始、Turn 结果、交互请求/裁决、取消状态和执行结束。F13 激活后增加 Step、Attempt、ToolCall 生命周期和内容增量。EventId 与关联 ID 不混用，工具完成通知顺序不等于模型结果顺序。

每个订阅使用有界队列并声明容量。必需控制事件满时等待容量，等待可被取消中断；实现也可选择明确拒绝新订阅，但不能无界积压或静默丢失。可选文本增量可按事先声明的规则合并；发生缺口时必须可检测。内部事件分发器缺陷进入控制失败，单个订阅者主动断开只关闭该订阅，不反向伪造工具或模型失败。

`LoopExecutionView` 是可替换快照，带 `(InstanceRef, ViewRevision)`；终态、取消原因和已结算结果具有单调性，旧世代视图不能覆盖新世代。它不代表所有中间事件均已交付，也不是 Session 权威事实。

以下状态分别查询：

| 观察 | 权威所有者 | 不能据此推断 |
| --- | --- | --- |
| Command Received/Admitted/Started/Settled | Runtime | Run 已开始或完成 |
| Run Completed/Failed/Cancelled/Limited | Runtime | 实例 idle、后台结束或资源释放 |
| Instance idle | Runtime | 所有后台任务和持久写入完成 |
| 后台任务结束 | Runtime/任务所有者 | 父 Run 刚进入终态 |
| SessionAccepted / 可选 DurableAt / Failed | Session | 模型已看到或观察者已收到 |
| LoopEventStream Closed | 订阅所有者 | 消费者已处理或资源已释放 |
| Resources Released/Incomplete/Unknown | Loop、Runtime 与各资源所有者 | 外部副作用已撤销 |

### 错误、幂等与并发

- **错误首因**：Run/Turn 保留首个控制原因，后续清理错误进入 `CleanupReport`。取消中的清理失败不覆盖取消原因，但资源状态不能记成功。
- **启动幂等**：Run/Turn/Input 在声明作用域内去重；同载荷返回原关联，冲突载荷报错。相同文本的新 InputId 仍是新输入。
- **调用幂等**：ToolCallId 只去重逻辑结果，不证明外部副作用幂等。ToolAttempt 的每次效果和结果独立记录。
- **交互幂等**：Runtime 对 WaitingPoint 原子裁决；同载荷重复返回原处理关联，冲突、旧世代和已结算回复明确拒绝且不再唤醒。
- **写权 fencing**：每次事实写入、恢复推进和旧资源注销核对 InstanceRef。世代过期后不能发布新终态或修改新事实；fencing 不能撤回已经发生的外部效果。
- **并发范围**：最小实现同 Session 单活动写者、工具顺序执行；跨 Session 可并行但没有公平保证。跨 Session 调度、配额和公平由 Runtime 另行设计，不能从单 Session 串行推出。

### 超时与清理

整体截止从 Run 的执行起点计算；单请求超时从 ModelAttempt 发起计算；流空闲从最近一个有效分块计算；取消宽限从 Loop 接受取消计算。反馈等待只有显式配置后才计时。计时使用可替换时钟，墙钟时间与单调计时分开。

超时先记录具体类型，再按策略进入可重试失败、限制终态或取消清理。取消宽限耗尽只产生强制中止请求和可见状态，不自动等于进程、连接或远程任务已经停止。

清理按“停止扩张—模型流—工具执行—等待者与计时器—Loop 订阅—Session 在途写入和写权—具体 Provider”的所有权顺序协作进行。任一失败仍继续后续可执行清理，逐项保留错误。旧实例只能清理自己的资源，不得注销同 ID 的新世代实例。

## 备选方案与取舍

| 方案 | 选择结果 | 理由 | 代价 |
| --- | --- | --- | --- |
| 无历史低层 Loop 加可选包装器 / Session 驱动 Loop | 采用共同基准的 Session 驱动主干，同时保持 Model/Context 契约可独立测试 | 最小项目目标已包含持续 Session 和 Runtime 组合 | 比纯内存消息 Loop 多写权、事实和恢复交界 |
| Loop 拥有 Run / Runtime 拥有 Run | Runtime 拥有逻辑 Run 和终态，Loop 拥有 Turn/Step | 符合 U-D02/U-D04，避免跨实例恢复时身份冲突 | 需要明确 Turn 结果到 Run 终态的映射 |
| 每次重试新建 Step / 原 Step 新 ModelAttempt | 原 Step 新 ModelAttempt | 防止输入、预算和历史重复 | 状态与标识较多 |
| 非流式 Model / 统一流式 Model | 统一流式，允许只消费最终完整响应 | 同一契约支持首输出、截断和取消，调用方可忽略增量 | 需要处理提前 EOF、消息块和流关闭 |
| 首版并行工具 / 顺序工具 | 最小顺序，条件有界并行与互斥 | 顺序减少调度竞态，契约仍保持 ID 关联 | 并行场景需要额外调度器和测试 |
| 内置固定重试 / 外置策略 / 可配置有界重试 | 最小不重试，保留可配置有界扩展 | 调研没有统一内置算法证据 | 调用方启用时必须提供正确上限和退避 |
| 截断停止 / 回送错误 / 有界续写 | 最小停止，其余条件扩展 | 三种来源均有不同策略，停止最容易证明不执行不完整调用 | 可能降低长输出任务效用 |
| 事件即事实 / 事实与通知分离 | 分离事实、投影、通知、视图和遥测 | 防止界面增量或遥测缺失被当成业务事实 | 查询和测量字段更多 |
| Loop 裁决审批 / Runtime 裁决等待点 | Runtime 原子裁决，Loop 消费，Tools 再准入 | 避免取消、重复回答和旧世代竞争 | 多一次明确交接 |
| 协作取消 / 强制中止 | 最小协作取消，强制路径由 Runtime 条件激活 | 核心不依赖 Tokio 或具体进程能力 | 不响应的执行可能长期未完成 |
| 恢复即续跑 / 分型恢复 | 分型且默认不自动续跑 | 防止未知副作用盲放和旧等待点复活 | 持久恢复需要检查点和部署协议 |

## 安全、成本与兼容性

### 安全与数据边界

- 模型输出、工具参数、外部反馈和恢复记录均不可信；执行前校验执行所有者、调用 ID、参数完整性、Schema、当前工具绑定和实例世代。
- 审批批准不绕过 Tools 的最终参数校验和执行准入；无人值守没有审批人时按部署策略拒绝或持久等待，不默认允许。
- Provider 凭据、私有请求字段和敏感内容不进入 Loop 公共事件。Provider 请求副本和诊断副本需要独立访问控制、脱敏和保留策略。
- 取消、终态和强制中止不表示外部副作用已回滚；未知结果必须保留不确定性。
- Core 和 Loop 不读取 stdin、不打印 stdout、不弹终端审批、不调用 `process::exit()`。

### 成本与资源

自动重试增加请求和费用；并行工具增加任务、句柄和峰值内存；持久化与恢复增加提交、读取和检查点成本；事件背压会降低生产速度但限制积压。N10 的用量、费用、首输出和耗时均按执行层级记录，缺失为 Unknown。当前没有实测数据，不声称任何成本或时延优势。

### 兼容性

公共契约变更按 C02 审查标识作用域、字段是否可缺失、事件顺序、终态原因、重试归属、取消时点、同步返回与异步事件的关系及旧调用方迁移。Rust 枚举扩展和 trait 对象兼容性在实现时评估，不能把编译通过当成语义兼容。

内部 Loop 事件不直接作为 Web/移动端协议。未来 Server 负责 DTO、版本、认证、重连和外部事件序号；Loop 的局部 sequence 不直接充当跨实例断线恢复游标。新 Provider 只能通过适配 Model 契约接入，不在公共请求中增加 Provider SDK 类型。

## 验证方案

### 评价口径状态与测量点

设计候选评价口径版本为 `AGENT001-EVAL-D1`。它在执行前固定；产生结果后若修订，保留原版本、原结果和原因，按新版本重算或标记不可比。当前没有运行结果。

| 测量点 | 需要记录的数据 |
| --- | --- |
| T01 准入与启动 | CommandId、InputId、RunId、TurnId、接收/准入/开始/拒绝时点、载荷摘要 |
| T02 请求准备 | 预留及固化后的 ModelAttemptId、ContextRevisionId、StepId、消息/指令/工具/模型配置摘要、工具绑定版本、准备与 dispatch 时点 |
| T03 模型流 | Attempt 开始、首分块、结束、完整性、StopReason、错误、用量、取消和关闭 |
| T04 工具链 | ToolCallId、ToolAttemptId、校验、准入、执行、结果、OutcomeKnowledge/EffectKnowledge、互斥与取消 |
| T05 事实与投影 | Session 写入接受、可选持久屏障、历史位置、下一投影是否包含必要因果、损失记录 |
| T06 通知与视图 | EventId、局部序号、队列长度、等待/拒绝/合并/关闭、ViewRevision、订阅者进度 |
| T07 取消与超时 | 请求、接受、停止扩张、协作停稳、宽限、强制请求、首因和各阶段时点 |
| T08 资源清理 | 模型流、工具、等待者、计时器、订阅、写权和 Provider 资源的 Released/Incomplete/Unknown 及错误 |
| T09 交互与输入 | InteractionId、WaitingPointId、Run/ToolCall/InstanceRef、裁决、重复/冲突/迟到、输入生效边界 |
| T10 恢复 | 恢复模式、所有权、重验证位置、检查点、恢复预算、对账依据、RunExecution、新旧 Attempt 和未知副作用 |
| T11 资源与遥测 | token、费用、时长、任务数、队列和内存样本、缺失原因、遥测采样与导出失败 |

### 效果维度及好坏表现

以下 E/M 是设计新增候选，不是当前调研已有编号。

| 编号 | 效果维度 | 好的表现 | 不好的表现 | 关联需求 |
| --- | --- | --- | --- | --- |
| E01 | 请求与因果 | 每次请求快照可核对，后续请求完整取得必要助手输出和工具结果 | 已发请求被改写、历史重复、结果缺失或错配 | F02、F06；N03 |
| E02 | 调用与错误 | 无效调用不执行，已接纳调用唯一结算，八类错误来源清楚 | 猜测执行、重复结果、工具故障掩盖控制缺陷 | F03—F05、F08、F09；N04、N08 |
| E03 | 生命周期 | 准入、Turn 结果、Run 终态、idle、事实、事件结束和释放可区分 | 回执冒充完成、重复终态、终态后重启 | F01、F07、F11、F13；N02 |
| E04 | 取消与清理 | 各等待阶段取消后停止扩张，实际竞争只结算一次，残留资源可追踪 | 取消后继续调用、成功被清理覆盖、失败被写成释放 | F10、F19；N04、N05 |
| E05 | 有界推进 | 重试、退避、续写、预算和超时均可取消、有上限且归属稳定 | 无限重试/续跑、部分输出拼接、用量缺失记零 | F08、F14、F15、F19；N10 |
| E06 | 并发与输入 | 并行结果按 ID 关联，互斥有效，输入按声明边界恰好生效，队列有界 | 完成顺序改变逻辑顺序、输入丢失/重复、无界积压 | F12、F16、F17；N07 |
| E07 | 交互与恢复 | 等待点只裁决一次，旧世代失效，恢复分型且未知副作用不盲放 | 迟到回答唤醒新工作、打开历史即续跑、重复扣款 | F18、F20；N09 |
| E08 | 事实与观察 | 事实、投影、Provider 副本、通知、视图和遥测状态独立且可解释 | 文本增量冒充事实、事件失败改写事实、遥测当权威 | N02、N09；C01、C02 |
| E09 | 可重复验证 | 同脚本、时钟和故障注入得到相同规范逻辑轨迹，失败可定位 | 只能看最终文本，测试依赖真实模型或时序偶然性 | N01—N05 |
| E10 | 资源与成本 | 正确性和清理通过后，时延、用量、费用和资源分布可与基线比较 | 用单次最快值、配置值或低成本掩盖关键失效 | N07、N10；C03 |

### 评价对象、基线、样本、分组和成本

| 评价对象 | 覆盖维度 | 对照基线 | 评价样本 | 分组与汇总 | 测量成本 |
| --- | --- | --- | --- | --- | --- |
| 请求、事实和模型响应轨迹 | 请求与因果、事实与观察 | 手工写明的期望事实序列和请求摘要；重试关闭的直接路径 | 新输入、已有历史、异步配置变化、完整/不完整流、Provider 工具、投影损失 | 按请求类型、错误和重试策略分组；逐请求核对后汇总比例和完整失败清单 | 请求摘要、事实差分和规范化比较成本；无模型费用 |
| 工具校验、执行和错误轨迹 | 调用与错误、可重复验证 | 不执行工具的直接响应路径；顺序执行路径 | 未知工具、缺失/重复 ID、无效/截断参数、成功、失败、权限、异常、清理失败 | 按校验阶段、错误来源和执行结果分组；关键违规逐件列出 | 工具桩、Schema 用例和错误注入成本 |
| 生命周期、取消和资源清单 | 生命周期、取消与清理 | 仅返回最终结果、无显式分层观察的路径 | 各阶段正常/失败/取消、完成竞争、强制中止、多个清理失败 | 按取消阶段和资源类型分组；分别报告时点、终态和残留，不合并成单一完成率 | 虚拟时钟、资源探针、故障注入和墙钟测量成本 |
| 重试、截断、预算和超时 | 有界推进 | 无自动重试、截断即停止、无扩展预算的最小主干 | 可重试/不可重试错误、Retry-After、退避取消、耗尽、部分输出、续写、各类预算 | 按策略和停止原因配对比较；报告请求数、Step 数、结果和费用缺失 | 可控时钟和替身成本；真实模型另需确认 |
| 并行、输入、通知和慢消费者 | 并发与输入、事实与观察 | 顺序工具、无运行中输入、直接同步结果 | 反序完成、互斥、部分失败、steer/follow-up、终态竞态、队列满和订阅断开 | 按并发策略、输入时机和观察面分组；报告顺序违例、积压和丢失/合并 | 调度轨迹、队列探针和重复运行成本 |
| 交互和恢复故障注入 | 交互与恢复 | 只读冷恢复、不自动续跑路径 | 批准/拒绝/反馈/取消竞争、重复和旧世代回复、五种恢复、未知副作用、恢复耗尽 | 按恢复模式、故障点和效果知识分组；逐项差分事实、等待和外部效果 | 持久测试存储、对账桩和多轮恢复成本 |
| 运行时资源观察 | 资源与成本 | 相同轨迹下最小顺序、无重试、无增量的主干 | 固定响应长度、工具时延、队列负载和观察配置 | 只报告分布、峰值、缺失和测量开销；正确性通过后才比较 | 墙钟、内存和句柄探针及观察者效应；当前未执行 |

所有配对比较固定模型替身脚本、工具轨迹、时钟、存储条件和观察范围，并区分直接 Loop 与经 Runtime 组合。比例分母为零记“不适用”，缺少分子、分母、时钟或资源数据记“缺失/测量失败”，不记满分或零故障。评价结束仍未结束的样本记右删失并单列。

### 指标定义、计算方法与判定

| 编号 | 覆盖维度 | 指标 | 定义与计算方法 | 计量对象、单位、方向 | 候选判定 |
| --- | --- | --- | --- | --- | --- |
| M01 | 请求与因果 | 快照不可变合规率 | T02 摘要与 Provider 实际中立输入一致且准备后无改写的请求数 ÷ 已发请求总数 × 100% | ModelAttempt，%，越高越好 | 候选 100%；任何已发请求原地修改单列 |
| M02 | 请求与因果 | 因果反馈完整率 | 含完整助手输出和每个应回送工具结果各一次的续步数 ÷ 需要续步总数 × 100% | Step 边界，%，越高越好 | 候选 100%；分母零不适用 |
| M03 | 请求与因果 | 历史重复追加数 | 同 InputId、完整助手事实或 ToolCall 结果被非重放追加的额外份数 | Fact，件，越低越好 | 候选 0；持久重放与重复业务事实分开 |
| M04 | 请求与因果 | 不完整响应误完成数 | 提前 EOF、缺结束标记、未知 StopReason 或流错误仍记 Completed 的响应数 | ModelAttempt，件，越低越好 | 候选 0 |
| M05 | 调用与错误 | 无效调用执行数 | 未知工具、ID 缺失/重复、参数无效/截断、所有者不明仍启动 ToolAttempt 的数量 | ToolCall，件，越低越好 | 候选 0，按无效类型分列 |
| M06 | 调用与错误 | 调用结果关联正确率 | 结果 ID、内容和原调用一致的已结算结果数 ÷ 已结算结果总数 × 100% | ToolCall，%，越高越好 | 候选 100%；反序完成不得降低 |
| M07 | 调用与错误 | 唯一逻辑结算合规率 | 恰好一个逻辑结果的已接纳调用数 ÷ 已接纳调用总数 × 100% | ToolCall，%，越高越好 | 候选 100%；缺失和重复分别列清单 |
| M08 | 调用与错误 | 错误通道误分类数 | 八类注入错误被放入错误来源、权限来源或可重试性通道的数量 | 故障样本，件，越低越好 | 候选 0；清理首因保留另核 |
| M09 | 生命周期 | 唯一终态合规率 | 恰好一个 Turn 结果和一个 Run 终态的适用对象数 ÷ 应结束对象总数 × 100% | Turn/Run，%，越高越好 | 候选 100%；多 Turn Run 分开计算 |
| M10 | 生命周期 | 过早完成数 | 尚欠模型响应、工具结果、必处理输入或续跑原因时正常完成的数量 | Turn/Run，件，越低越好 | 候选 0 |
| M11 | 生命周期 | 观察点可区分率 | 能分别取得命令四阶段、Run 终态、idle、后台、事实、事件关闭和释放状态的适用场景数 ÷ 声明支持场景数 × 100% | 场景，%，越高越好 | 声明范围内候选 100%；不支持项须显式 |
| M12 | 取消与清理 | 取消后扩张数 | 取消被接受后新启动的 ModelAttempt、ToolAttempt、重试和 WaitingPoint 总数 | Run，件，越低越好 | 候选 0，按类型分列 |
| M13 | 取消与清理 | 取消竞态结算错误数 | 已完成结果被覆盖、未启动被执行、执行中调用缺失或重复结算的数量 | 取消样本，件，越低越好 | 候选 0 |
| M14 | 取消与清理 | 资源释放完整率 | 状态为 Released 的应清资源数 ÷ 应清资源总数 × 100%，另列 Incomplete/Unknown | 资源，%，越高越好 | 正常协作路径候选 100%；强制路径不得伪报成功 |
| M15 | 取消与清理 | 清理错误保留率 | 错误、资源所有者和后续状态均保留且未阻断其他清理的注入失败数 ÷ 注入清理失败总数 × 100% | 清理故障，%，越高越好 | 候选 100% |
| M16 | 取消与清理 | 取消阶段时延 | 请求→接受、接受→停稳、停稳→Turn 结果、Run 终态→资源释放分别作时间戳差 | Run，毫秒，正确后越低越好 | 只报分布；阈值须实测前另定，右删失单列 |
| M17 | 有界推进 | 重试归属合规率 | 同 Step、新 Attempt、无历史复制且满足上限/退避/取消规则的重试序列数 ÷ 重试序列总数 × 100% | 重试序列，%，越高越好 | 启用重试时候选 100% |
| M18 | 有界推进 | 部分输出误拼接数 | 多 Attempt 的不完整输出被拼成正常完整响应的次数 | Step，件，越低越好 | 候选 0 |
| M19 | 有界推进 | 限制执行合规率 | 耗尽或 until 后无新扩张、已接纳调用结算且原因正确的样本数 ÷ 限制触发样本数 × 100% | 限制样本，%，越高越好 | 候选 100%，按限制类型分列 |
| M20 | 有界推进 | 缺失用量误置零数 | Provider 未给 token/费用时记录为数值零或据此判定未超预算的次数 | Usage 记录，件，越低越好 | 候选 0 |
| M21 | 并发与输入 | 逻辑顺序违例数 | 模型可见结果顺序违反固定声明顺序或因完成顺序错配的数量 | Step，件，越低越好 | 候选 0；通知完成顺序不作同一口径 |
| M22 | 并发与输入 | 互斥违例数 | 声明同一互斥范围的 ToolAttempt 执行区间重叠数量 | 互斥组，件，越低越好 | 启用互斥时候选 0 |
| M23 | 并发与输入 | 已接纳输入一次生效合规率 | 按声明边界恰好生效或明确取消的输入数 ÷ 已接纳输入总数 × 100% | Input，%，越高越好 | 候选 100%；同文本不同 InputId 分开 |
| M24 | 并发与输入 | 队列约束违例数 | 超过容量、无界增长、静默丢必需事件或背压改变终态/归属的次数 | 队列场景，件，越低越好 | 候选 0；允许合并的增量另记 |
| M25 | 交互与恢复 | 等待点重复生效数 | 已结算、冲突、旧世代或迟到决定再次唤醒、准入或执行的数量 | WaitingPoint，件，越低越好 | 候选 0；同载荷只返回原关联 |
| M26 | 交互与恢复 | 恢复所有权违例数 | 未取得当前写权、未重验证或旧世代仍推进/写入/注销新资源的次数 | 恢复样本，件，越低越好 | 候选 0 |
| M27 | 交互与恢复 | 未知副作用盲放数 | 结果未知且可能有效果的行动在对账/安全依据不足时新增 Attempt 的数量 | ToolCall，件，越低越好 | 候选 0，不被恢复成功率抵消 |
| M28 | 事实与观察 | 观察面状态混淆数 | 增量当事实、通知失败改写事实、投影成功当持久成功、遥测缺失当未执行的数量 | 故障样本，件，越低越好 | 候选 0 |
| M29 | 可重复验证 | 确定性重放一致率 | 同脚本和时钟重复后规范逻辑轨迹完全一致的运行数 ÷ 重复运行总数 × 100% | 脚本运行，%，越高越好 | 候选 100%；通知时延和墙钟不纳入逻辑等价 |
| M30 | 可重复验证 | 轨迹关联完整率 | 具有所属 Run/Turn/Step/Attempt/ToolCall 和必要原因字段的必需记录数 ÷ 必需记录总数 × 100% | 轨迹记录，%，越高越好 | 声明范围内候选 100% |
| M31 | 资源与成本 | 每 Run 模型用量和费用 | 按 Run 汇总各 Attempt 的实际 input/output token 与费用；Unknown 不进入数值和，另报缺失数 | Run，token/货币，越低越好但不牺牲门槛 | 与同轨迹基线比较，不用估算冒充实测 |
| M32 | 资源与成本 | 首输出与迭代时延 | 首有效分块减 Attempt 开始；Step Closed 减 Preparing 开始；分别报告中位数、95 分位、最大值 | Attempt/Step，毫秒，正确后越低越好 | 与同配置基线比较，不设无依据阈值 |
| M33 | 资源与成本 | 工具耗时与重试次数 | ToolAttempt 结束减开始；按 Run/Step 统计 ModelAttempt 数减一和 ToolAttempt 重试数 | ToolAttempt/Run，毫秒/次，解释性指标 | 与失败率、M17 和 M27 联合解释 |
| M34 | 资源与成本 | 资源峰值和测量开销 | 比较相同负载下任务、队列、内存、句柄峰值；分别计算开启/关闭轨迹的配对差值和比例 | 运行组，个/字节/%，越低越好 | 先通过正确性和清理；记录探针自身成本 |

### 场景矩阵与通过顺序

| 验证组 | 必覆盖路径 | 主要指标 |
| --- | --- | --- |
| V01 正常闭环 | 无工具完成、已有历史继续、相同文本新输入、最终消息独立查询 | M01—M04、M09—M11、M29、M30 |
| V02 工具反馈 | 本地/Provider 已执行、工具成功/失败、权限拒绝、反序完成、下一请求回送 | M02、M05—M08、M21 |
| V03 无效与截断 | 缺失/重复 ID、未知工具、无效 Schema、部分 JSON、EOF、长度截断及条件续写 | M04、M05、M08、M18、M19 |
| V04 重试与限制 | 各可重试/不可重试错误、Retry-After、退避取消、耗尽、Step/token/费用/超时/until | M17—M20、M31—M33 |
| V05 取消与清理 | 模型连接/流、工具、退避、反馈暂停、完成竞争、宽限、强制请求、多个清理失败 | M12—M16 |
| V06 并发与输入 | 顺序/有界并行、互斥、部分失败、steer/follow-up、终态/取消竞态、慢消费者 | M21—M24 |
| V07 交互与恢复 | 批准、工具拒绝、独立停止、正负反馈、重复/迟到/旧世代、五种恢复和未知效果 | M25—M28 |
| V08 组合与依赖 | Runtime 仅经 Loop/Session 启动、观察、取消和回复；事件无 Context/Tools 富类型；Core 无内部依赖 | M11、M30 及静态依赖检查 |
| V09 资源观察 | 固定轨迹下主干与条件扩展的配对资源测量、遥测缺失和测量开销 | M31—M34 |

判定顺序固定为：

1. 先检查样本、时钟、标识、基线和公式是否有效，缺失和不可比样本单列。
2. 正确性、安全和清理是关键门槛。无效调用执行、历史错配、重复终态、取消后扩张、重复等待点结算、未知副作用盲放等任一关键失效都阻止“通过”，不被平均分或低成本抵消。
3. 门槛通过后才比较并行、重试、观察和持久化带来的资源与成本变化；指标冲突同时报告。
4. 本专题不设置下游任务成功率指标。未来使用真实模型评价任务效用时，应固定任务、模型、工具和预算并单独确认费用，不能把结果直接归因于 Loop。

失败或停止条件包括：确定性轨迹不可复现、必要事实无法核对、公共契约迫使 Runtime 直接依赖 Context/Tools/Model、无法阻止无效或未知副作用执行、清理状态只能伪报成功、验证需要未授权真实模型/第三方运行或付费测量。出现这些情况时回到设计修订；新增行为需求则回到调研审查。

### 评价设计复盘

| 审查项 | 本方案的处理 | 保留限制 |
| --- | --- | --- |
| 相关性与可区分性 | 快照、因果、结算、终态、取消、恢复和效率分别计量 | 指标多不等于覆盖充分，仍需核对故障清单 |
| 可计算性 | 每项给出分子分母、计数规则或时间戳差 | 外部效果和真实资源需要探针，缺失不得补零 |
| 可比性 | 配对固定脚本、时钟、存储和观察范围 | 不同策略功能不同，成本差不能全归为开销 |
| 覆盖完整性 | 覆盖正常、失败、截断、重试、取消、交互、恢复、回读、通知和清理 | 最小未启用能力只在激活后验收 |
| 可解释性 | 效果维度使用名称，E/M 独立编号，单位和方向单列 | 当前 E/M 未经过调研确认 |
| 判定有效性 | 先质量门槛后效率，无总分，分母零和右删失单列 | 所有阈值均为候选，性能无数值保证 |

## 实施范围

设计确认前只维护本文。确认后的建议实施顺序如下，不代表已经编码或验证。

### 第一阶段：最小契约与闭环

- `agent-core`：跨组件标识、InstanceRef、基础消息和取消词汇。
- `agent-model`：Provider 中立能力、请求、流、完整性、用量和错误契约；不接真实 Provider。
- `agent-loop`：Turn/Step/ModelAttempt 状态、不可变快照、完整响应、顺序本地工具反馈、Turn 结果和协作取消。
- `agent-session` / `agent-context` / `agent-tools`：只实现各自已确认设计所需的最窄交界，不借本专题确定其内部算法。
- 测试工具：可控 Model、Tools、Session、Context 和虚拟时钟，不访问真实模型。

### 第二阶段：观察和安全收尾

- `LoopRunHandle`、必要控制事件、分层查询、事实/通知状态分离、有界订阅和清理报告。
- Runtime 组合契约测试只依赖 Core/Loop/Session，验证事件不泄露相邻能力富类型。
- 覆盖错误八类、截断停止、各阶段取消、清理部分失败和终态唯一。

### 条件扩展

只有相应场景和设计获得确认后实现：自动重试、预算和细分超时、有界并行与互斥、运行中输入、多 Turn Run、端到端交互暂停、截断反馈/续写、强制中止和持久执行恢复。每项扩展沿用本方案不变量和评价口径，不以 `Unsupported` 路径冒充成功。

### 文档与架构

- 实施前核对本设计与共同基准及 AGENT-002—AGENT-005 的契约是否一致。
- 当前无需修改依赖白名单或 ADR。若引入 Runtime 逐命令能力选择、第四种 ToolCall 终态或新的内部依赖，先记录冲突并按 ADR/调研流程处理。
- 验证结果写入 `03-validation.md`，保留评价口径版本、样本、原始分子分母、缺失、成本和限制；不以设计文档代替运行证据。

## 未决事项

1. 当前调研没有 E/M；本文 E01—E10、M01—M34 是设计新增候选，需确认其归属和验收口径。
2. Run 终态由 Runtime 发布，Loop 只发布 Turn/本次执行结果；Runtime 设计需明确多 Turn、失败映射和恢复时的唯一终态规则。
3. Session 的写权记录、事实提交屏障、命令去重持久化和恢复保留期尚未定稿。
4. Tools 如何表达重试安全、EffectKnowledge、OutcomeKnowledge 和最终参数重校验，需要与 AGENT-003 对齐。
5. ContextRevision 在自动重试与显式重捕时的复用边界、损失记录和 Provider 转换副本需要与 AGENT-004 对齐。
6. 队列容量、并发数、重试/恢复预算、超时和续写次数均不在设计阶段填无依据数值。
7. Runtime 逐命令直接重组 Context/Tools 当前不在最小范围；出现明确需求时先扩展 Loop 交界，再判断是否需要 ADR。
