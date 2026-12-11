# pi-agent：Agent Runtime 案例研究

## 基本信息

- 项目名称：pi
- 仓库地址：https://github.com/earendil-works/pi
- 许可证：MIT，固定版本 `LICENSE`
- commit SHA：`35690c6ded0c2f8bd5d53055694c794efd028dc0`
- 调研日期：2026-12-10
- 关联 Topic 与研究计划：[AGENT-005：Agent Runtime 需求调研](../../../topics/AGENT-005-RUNTIME-REQUIREMENTS/00-research-plan.md)
- source_id：`pi-agent`
- 状态：已完成（只表示本次定向取证、候选处置和缺口登记完成，不表示整个来源已覆盖）

## 研究问题与范围

本案例回答研究计划的八个问题，重点是运行外观、能力组装、命令与事件、同 Session 并发、取消、恢复和清理。固定树中实际区分三条路径：

1. `packages/agent` 的无持久化控制循环及有状态 `Agent` 包装；
2. `packages/coding-agent` 的 `AgentSession` 产品外观和 `AgentSessionRuntime` Session 替换层；
3. `packages/durable` 的持久化 `Harness`、Conversation、Submission 和 Task 调度器。

允许使用固定 commit 的源码、测试和官方文档。既有 Loop、Session、Context、Tools 案例只用于定位，本案例重新登记实际阅读范围，不继承它们的覆盖或行为结论。

非目标包括完整模型 Provider 协议、Session 存储与压缩算法、工具执行框架内部、TUI、MCP、外部传输协议和分布式调度。工具与模型只读取解释运行等待、取消和结果关联所需的交界。测试只作静态预期阅读，不执行第三方构建、脚本、测试、服务或真实模型。

## 来源与永久链接

以下链接都固定到 `35690c6ded0c2f8bd5d53055694c794efd028dc0`。正文中的行号指该 commit 的文件行号。

- [固定版本根树](https://github.com/earendil-works/pi/tree/35690c6ded0c2f8bd5d53055694c794efd028dc0)
- [低层 Agent](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts)
- [低层 Loop](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts)
- [coding-agent SDK 组装](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts)
- [AgentSession](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts)
- [AgentSessionRuntime](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts)
- [Durable Harness](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/harness.ts)
- [Durable 规范](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md)

本地 `external/pi-mono` 是 partial clone，工作区未物化多数包文件。取证通过 `GIT_DIR`、`GIT_WORK_TREE` 和 `git show <commit>:<path>`、`git grep <commit>` 读取固定 Git 对象；工作区缺文件不等于固定树缺文件。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对，直接相关文件定向选读。
- 固定版本目录或树清单：根树及 `packages/`；重点核对 `packages/agent/{src,test}/`、`packages/coding-agent/{src/core,test,docs}/`、`packages/durable/{src/harness,test,docs}/`。
- 官方目录或导航及读取日期：coding-agent 与 Durable 包内官方文档目录，2026-12-10；这些文档随固定 commit 保存，不作为动态网页资料。
- 目录不可用时的发现方法与覆盖限制：固定树可读，但部分 Blob 未物化。Git 按需抓取曾尝试访问 promisor remote，网络不可达；未能读取的候选逐项排除并保留缺口。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/agent/src/agent.ts` | 1、2、3、4 | 采用 | 全文；低层状态、单 active run、事件和取消，见[实际阅读记录](#实际阅读记录) |
| `packages/agent/src/agent-loop.ts` | 2、3、4、5 | 采用 | 全文；模型—工具闭环、顺序/并行工具和取消交界 |
| `packages/agent/test/agent.test.ts` | 3、4、8 | 采用 | 362—612、710—790 行附近；静态预期，未执行 |
| `packages/agent/test/agent-loop.test.ts` | 3、4、8 | 采用 | 721—811、1003—1070 行；静态预期，未执行 |
| `packages/coding-agent/src/core/sdk.ts` | 1、2、4 | 采用 | 全文；组合根与 Session 恢复关联 |
| `packages/coding-agent/src/core/agent-session.ts` | 1—6 | 采用 | 定向阅读构造、工具 hook、事件、订阅、dispose、运行启动、prompt/continue、排队和 abort；不是全文覆盖 |
| `packages/coding-agent/src/core/agent-session-runtime.ts` | 1、2、4、6 | 采用 | 全文；Session 替换、rebind 与 dispose |
| `packages/coding-agent/src/core/agent-session-services.ts` | 1、2 | 采用 | 全文；cwd 绑定服务组装，不把它误作 Session 调度器 |
| `packages/coding-agent/src/main.ts` | 1、2 | 采用 | 31—76、944—960 行；确认产品主入口创建 Runtime，未展开 CLI |
| `packages/coding-agent/src/core/extensions/runner.ts` | 3、5 | 采用 | 1262—1280 行；工具调用拦截的等待和阻断交界 |
| `packages/coding-agent/docs/sdk.md` | 1—6 | 采用 | 全文；公开外观和 `agent_settled` 语义 |
| `packages/coding-agent/docs/how-pi-works.md` | 1、3、4、5 | 采用 | 全文；turn/run、队列和取消产品语义 |
| `packages/coding-agent/docs/sessions.md` | 1、4、6 | 采用 | 全文；Session 恢复、fork 和 ephemeral 边界 |
| `packages/coding-agent/test/agent-session-concurrent.test.ts` | 2、3、8 | 采用 | 128—179、483—629 行；并发准入和慢扩展静态预期 |
| `packages/coding-agent/test/agent-session-retry.test.ts` | 3、4、8 | 采用 | 162—177、237—323 行；重试与完整运行结算静态预期 |
| `packages/coding-agent/test/agent-session-runtime-events.test.ts` | 3、4、6 | 采用 | 115—207、229—276 行；Session 切换、取消切换和重绑静态预期 |
| `packages/durable/README.md` | 1—8 | 采用 | 全文；Experimental 的持久执行外观、恢复、watch、busy 和取消 |
| `packages/durable/docs/spec.md` | 1—6 | 采用 | 1—93、2485—2732、3093—3320 行；不变量、调度/取消/所有权、Submission/inbox，未声称全文覆盖 |
| `packages/durable/src/harness/harness.ts` | 1、2、4 | 采用 | 116—191、420—452 行；Conversation 委托和关闭资源顺序 |
| `packages/durable/src/harness/submissions.ts` | 2、3、4 | 采用 | 66—319 行；原子准入、requestId、撤回和 waiter |
| `packages/durable/src/harness/scheduler.ts` | 2、4、6 | 采用 | 598—726、1948—1970、2080—2132、2284—2359、2732—2785 行；取消、idle、批量启动、调用结束和关闭 |
| `packages/durable/test/harness-submissions.test.ts` | 3、4、8 | 采用 | 57—247 行；静态预期，未执行 |
| `packages/durable/test/harness-generation-recovery.test.ts` | 4、8 | 采用 | 42—212 行；准备、请求、partial 和 retry 恢复静态预期 |
| `packages/durable/test/harness-lifecycle.test.ts` | 4、8 | 采用 | 161—345 行；忽略 signal、资源清理和重开静态预期 |
| `packages/durable/test/harness-cancellation-barrier.test.ts` | 4、8 | 排除（无法取得） | 固定树存在，Blob `2f59177c419521fa29d5c3b5227f494cc9ddd694` 未物化，网络抓取失败；未读、未执行 |
| `packages/durable/test/harness-{ownership,signals,idle-scopes}.test.ts` | 4、5、6 | 排除（定向范围） | 只定位场景名，未逐段读取断言；规范与 scheduler 已覆盖本案例所需交界，不借测试名补行为结论 |
| `packages/durable/src/harness/live.ts` | 1、3、4 | 排除（定向范围） | 只定位 live 状态类型；未把类型名当成完整运行清理证据 |
| `packages/durable/src/harness/prompt.ts` | 1、2 | 排除 | 主要是 prompt section 构建，不是 Conversation 提交入口；提交由 `submissions.ts` 表达 |
| `packages/durable/docs/suspendable/` | 4、6 | 排除 | 固定树含 `book.md`、`index.html`、`spec.md`，本案例未读；可挂起执行的额外语义不纳入覆盖 |
| `packages/agent/README.md` | 1—4 | 排除 | 已定位；核心行为以源码和测试为直接证据 |
| `SessionManager` 内部、压缩和存储算法 | 1、4 | 排除 | 只读恢复交界，完整算法属于相邻专题 |
| 完整 Provider、工具、TUI、RPC、MCP 与外部协议资料 | 2、3、5 | 排除 | 非目标；不据此推断外部传输可靠性 |
| `packages/evals/` 及其他包 | 7、8 | 排除 | 本案例需要 Runtime 机制评价点，不展开下游任务评测框架或其他能力包 |
| 既有 pi-agent Loop、Session、Context、Tools 案例 | 全部 | 排除 | 只用于定位，不继承覆盖和行为结论 |

## 术语与阅读约定

- **低层 Loop**：`agent-loop.ts` 中一次模型响应及其工具处理的控制流程。它通过事件流或 async sink 输出事实，不自行保存 Session。
- **`Agent`**：`packages/agent` 的有状态包装。它持有内存 transcript、工具、streaming 状态、steering/follow-up 队列和当前 `activeRun`，但仍不拥有产品 Session 的持久化与恢复。
- **Turn**：一次 assistant 响应及由它触发的工具调用。低层 `agent_end` 表示一次低层 Agent 运行结束，不等于高层所有自动活动结束。
- **高层 Run**：`AgentSession._startRun()` 从准备到 `agent_settled` 的活动区间。一次高层 Run 可包含自动重试、自动压缩续跑、队列续跑和多次低层 `prompt()`/`continue()`。
- **`AgentSessionRuntime`**：持有一个当前 `AgentSession` 及其 cwd 绑定服务的替换层，负责 new/resume/fork/import 时拆除旧实例并重建，不是跨 Session 公平调度器。
- **Durable `Session`**：规范中的单条原子 mutation line 及其 conversations、entries、tasks、submissions、documents；与 coding-agent 的 `AgentSession` 不是同一对象。
- **Conversation**：Durable 的 transcript 作用域。handle 以 ID 委托共享 Submissions 和 TaskScheduler，不在 handle 内保存完整运行状态。
- **Submission**：Durable 中可持久查询和等待的 input、continue 或 write。`queued`、`placed`、`done`、`unanswered` 区分排队、进入运行和结算。
- **Task / TaskInvocation**：Durable 的持久状态机及一次内存调用。持久 checkpoint 可以跨重开恢复，invocation 的 AbortController、watches、timers 和 Promise 不持久。
- **steering / follow-up**：运行中补充输入的两种时机。steering 在当前 assistant turn 和工具轮次后加入；follow-up 在当前工作准备停止时进入。
- **背压**：下游处理速度限制上游继续推进的程度。本案例严格区分低层异步监听者、高层公共同步监听者和 Durable watch 合并，三者语义不同。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [`agent.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L224-L565) | 全文；重点 224—565、600—623 | 源码事实 | `activeRun`、并发拒绝、异步订阅、abort、等待和 finishRun |
| [`agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L47-L110) | 全文；重点 47—110、580—780、792—935 | 源码事实 | Loop 外观、工具顺序/并行、取消和结果事件 |
| [`agent.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent.test.ts#L362-L612) | 362—612、710—790 附近 | 源码事实 | 慢监听者延迟结算、abort signal、迟到 progress update、并发拒绝；未执行 |
| [`agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts#L721-L811) | 721—811、1003—1070 | 源码事实 | 并行完成事件顺序与 transcript 顺序不同；取消后每个调用有结果和终态事件；未执行 |
| [`sdk.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L191-L211) | 全文；重点 191—475 | 源码事实 | 创建服务、恢复消息进入 `initialState`、sessionId 与 AgentSession 组装 |
| [`agent-session.ts`：构造和工具交界](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L544-L585) | 544—585、731—850 | 源码事实 | 内部 Agent 订阅、工具调用 ID 和父调用 ID 传递 |
| [`agent-session.ts`：事件和释放](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1125-L1289) | 1125—1289、1479—1524、1570—1577 | 源码事实 | 公共同步分发、内部异步处理、持久化顺序、settled、dispose、idle |
| [`agent-session.ts`：运行与命令](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1974-L2025) | 1974—2025、2140—2251、2309—2326、2664—2681 | 源码事实 | 高层 Run、同 tick 准入、steer/followUp、复合 abort |
| [`agent-session-runtime.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L180-L212) | 全文；重点 180—212、220—451 | 源码事实 | 先 abort 后 dispose、旧实例失效、创建新实例、rebind、最终清理 |
| [`agent-session-services.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-services.ts#L125-L211) | 全文 | 源码事实 | cwd 绑定 ModelRuntime、SettingsManager、ResourceLoader 与诊断返回 |
| [`main.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/main.ts#L944-L960) | 31—76、944—960 | 源码事实 | 产品入口通过工厂创建 `AgentSessionRuntime` 并取出当前 session/services |
| [`extensions/runner.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/runner.ts#L1262-L1280) | 1262—1280 | 源码事实 | 顺序等待 tool_call handler，block 可停止后续 handler |
| [`docs/sdk.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md) | 全文 | 文档事实 | prompt 完成边界、排队选项、agent_settled、Session 替换后的重订阅 |
| [`docs/how-pi-works.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/how-pi-works.md) | 全文 | 文档事实 | active branch、turn/run、steering/follow-up 和 abort 产品语义 |
| [`docs/sessions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sessions.md) | 全文 | 文档事实 | Session 记录 cwd、恢复/fork/clone、ephemeral 退出不可恢复 |
| [`agent-session-concurrent.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/agent-session-concurrent.test.ts#L483-L629) | 128—179、483—629 | 源码事实 | busy 输入拒绝或 queued；慢扩展下消息仍按 system/user/assistant/toolResult/... 持久化；未执行 |
| [`agent-session-retry.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/agent-session-retry.test.ts#L237-L323) | 162—177、237—323 | 源码事实 | prompt 等待重试和完整工具 Loop，返回后 isStreaming=false；未执行 |
| [`agent-session-runtime-events.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/agent-session-runtime-events.test.ts#L115-L207) | 115—207、229—276 | 源码事实 | before_switch 可取消；shutdown→invalidate→rebind；旧扩展上下文失效；未执行 |
| [`durable/README.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/README.md#L92-L162) | 全文；重点 92—162、214—269、581—695、885—925 | 文档事实 | Experimental；Harness/Submission/Task、恢复、watch 合并、busy、取消与后台边界 |
| [`durable/spec.md`：不变量](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L42-L93) | 1—93 | 文档事实 | 原子提交线、发布顺序、延迟提交窗口、外部效果在事务外 |
| [`durable/spec.md`：调度和取消](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L2485-L2574) | 2485—2732 | 文档事实 | invocation 失效、abort 协议、所有权、正常 close 与 crash、restart limit |
| [`durable/spec.md`：提交与队列](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L3093-L3185) | 3093—3320 | 文档事实 | inbox、run busy、Submission 状态、requestId、边界选择、失败队列策略 |
| [`durable/harness.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/harness.ts#L116-L191) | 116—191、420—452 | 源码事实 | Conversation 委托；join invocations 后清理 provider session resources |
| [`durable/submissions.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/submissions.ts#L66-L170) | 66—319 | 源码事实 | 原子 admission、requestId 去重、busy/idle、撤回、waiter 注册和发布观察 |
| [`durable/scheduler.ts`：取消与 idle](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L598-L726) | 598—726 | 源码事实 | abortConversation、waitForIdle、正常 close 回写 pending |
| [`durable/scheduler.ts`：调度与结束](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L1948-L1970) | 1948—1970、2080—2132、2284—2359、2732—2785 | 源码事实 | 批量 reservation、并发 invocation、identity 检查、watch/timer/abort 清理 |
| [`harness-submissions.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/harness-submissions.test.ts#L57-L147) | 57—247 | 源码事实 | busy reject 无写入、requestId 作用域、只取消等待、重开后重新取得 Submission；未执行 |
| [`harness-generation-recovery.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/harness-generation-recovery.test.ts#L42-L165) | 42—212 | 源码事实 | prepare 重跑、固定请求重发、partial 转 aborted、retry checkpoint；未执行 |
| [`harness-lifecycle.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/harness-lifecycle.test.ts#L161-L260) | 161—345 | 源码事实 | 忽略 signal 会推迟 close；先 join 后清资源；close 后无旧 invocation 再运行；未执行 |

## 运行验证

未运行第三方构建、脚本、测试、服务、恢复实验或真实模型，也未安装工具。本案例没有运行事实、性能数值或测试通过声明。所有测试内容都是固定版本的静态预期。

读取 `harness-cancellation-barrier.test.ts` 时，partial clone 缺少上述 Blob，Git 尝试从 `https://github.com/earendil-works/pi.git` 获取但连接失败。该测试不进入行为证据；继续条件是取得同一 commit 的 Blob 后补读，不需要改用其他版本。

## 对研究问题的回答

### 1. 领域对象和能力边界

低层 `Agent` 同时是有状态外观和单运行协调者，持有内存 transcript、工具、消息队列与 `activeRun`；`agent-loop.ts` 才执行模型和工具控制。它没有产品 Session 的持久化职责。[`Agent.activeRun` 与入口](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L224-L224)、[`prompt`/`continue`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L380-L440)证明同一实例同时只有一个低层运行。

coding-agent 的组合根是 `createAgentSessionServices()`、`createAgentSession()` 和 `createAgentSessionRuntime()`。服务层组装 cwd、ModelRuntime、SettingsManager、ResourceLoader；`createAgentSession()` 把 SessionManager 的恢复消息放入 `Agent.initialState`，用 `sessionManager.getSessionId()` 关联资源，再构造 `AgentSession`。[恢复与构造](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L404-L475)显示 Session 历史、运行外观和模型/工具资源在此汇合。CLI 产品主路径在 [`main.ts:954—960`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/main.ts#L954-L960) 创建 Runtime，并消费当前 session 和 services。

`AgentSession` 是运行命令、事件、持久化、扩展和自动策略的应用外观；`AgentSessionRuntime` 只拥有“当前 Session”及替换过程。Session 与低层 Agent 在当前包装中一对一，高层 Run 与 Session 是多对一的历史关系，但同一时刻一个高层 active run。Run 没有独立公共 Run ID 的证据；工具调用有 `toolCallId`，Submission 只存在于 Durable，不能把这些标识混用。

Durable 是另一种边界：Conversation 标识 transcript 作用域，`pi.live.run` 以 generation taskId 和 input Submission IDs 表示当前 Run，Task 是持久执行单元。规范明确 [`run !== undefined` 定义 busy](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L3140-L3153)，因此 Durable 的 Run、Submission 和 Task 可分别观察，不能简单套用 coding-agent 的 `isStreaming`。

### 2. 能力组合和调度

低层并发策略是拒绝第二个 `prompt()`/`continue()`，调用方改用 `steer()` 或 `followUp()`，没有跨实例调度。高层 `AgentSession` 把 busy 标记提前到 `_startRun()` 开头，覆盖 `before_agent_start` 等准备阶段；`prompt()` 在异步 input/auth 准备后再次检查 busy，最终检查到 `_startRun()` 置位之间没有 await，处理同 tick 两个 prompt 的竞态。[高层运行启动](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1980-L2025)和[`prompt` 二次检查](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2200-L2251)共同保证只有一个调用启动低层 Run。

busy 输入必须显式选择 `steer` 或 `followUp`，否则拒绝；queued 结果通过 preflight 返回。[排队准入](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2309-L2326)。队列消费策略在高层 Run 的 settle 循环中，不在 Loop 内形成全局调度器。当前证据没有跨 Session 公平性、全局容量上限、队列容量或有界背压保证。

Durable 的 admission 在一条原子提交线中完成：idle input 直接 `placed` 并创建 run/generation，busy input 按策略 queued 或 reject，continue 在 busy 时拒绝且不排队；同一 Conversation 的 `requestId` 先去做重，类型冲突报错。[`admitSubmission`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/submissions.ts#L220-L319)。scheduler 串行 reserve、在提交线外运行 handler，一轮可以把多个 reservation 都交给 `#start`。[drain](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L1948-L1970)和[`#start`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L2299-L2320)证明允许多个 Task invocation 并发，但不能证明跨 Conversation 公平。

coding-agent 的模型、设置、资源加载器和工具由组合根注入，`AgentSessionRuntime` 在 new/resume/fork/import 时复用同一工厂，不直接实现 Context 投影或工具执行。`createAgentSession()` 在请求准备交界使用 SessionManager 的历史和当前能力配置；已读路径没有独立 Context 修订号或工具集版本随高层 Run 冻结的公共契约。Durable 的恢复测试只证明已准备的模型请求和 retry 配置可形成 checkpoint，不能据此推出 coding-agent 也有相同快照保证。

### 3. 命令与事件语义

低层 `subscribe()` 的监听者可返回 Promise。Loop 逐个 await 监听者，`agent_end` 的所有监听者 settle 后才 `finishRun()`；所以慢监听者会延迟 `prompt()` 和 `waitForIdle()`。[低层订阅](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L275-L279)、[`finishRun`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L518-L565)。362—471 行的静态测试也以此构造预期，未执行。

`AgentSession` 自己作为低层异步监听者，先等待扩展事件，再同步调用公共监听者，随后在 `message_end` 写入 SessionManager。[内部事件处理](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1190-L1289)。因此扩展慢处理既背压低层 Loop，也推迟持久化和运行结束；公共 `subscribe()` 的 [`_emit()`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1125-L1130) 却不等待公共监听者 Promise，不能声称公共订阅具有相同背压语义。

高层至少有两个结束观察点：`agent_end` 后可能自动重试、压缩续跑或处理队列，`agent_settled` 才表示 `_startRun()` 不再自动继续。`agent_settled` 还等待扩展，执行 settle 期间延迟的动作，最后 resolve idle waiter。[settled 处理](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1146-L1187)。官方 SDK 文档明确建议用 `agent_settled` 观察最终自动活动结束。

并行工具的 `tool_execution_end` 可按实际完成顺序发出，但最终 toolResult 消息按原调用顺序组织。721—811 行静态测试预期事件顺序为 `tool-2`、`tool-1`，持久结果为 `tool-1`、`tool-2`。这说明“事件流顺序”和“transcript 顺序”是两个观察面，不要求所有事件按 transcript 重排。

Durable watch 不是完整事件日志。慢回调期间的提交合并到下一次回调，后加入者从当前 view 开始，不重放历史；pending operation 超过 10,000 时可发送 root replacement。部分回答和工具输出默认至多每 100ms 提交一次，持久化可延迟至默认 1000ms，崩溃可丢失该窗口。[README watch 章节](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/README.md#L581-L631)。规范的[不变量](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L59-L92)则规定已存储提交按 line order 发布；两者共同说明有序提交不等于每个中间状态都可靠送达每个观察者。

### 4. 失败、取消、关闭和恢复

低层 `abort()` 只触发当前 AbortController，不强制结束 Promise；模型、工具、hook 或监听者若不响应 signal，idle 会推迟。顺序和并行工具在准备或执行边界检查 abort，未执行调用也生成 `Operation aborted` 错误结果及 start/end 终态事件。[工具取消实现](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L580-L780)及 1003—1070 行静态测试支持这一点，但不证明第三方工具及时停止或其外部副作用回滚。

高层 `AgentSession.abort()` 同时标记 `_agentRunAbortRequested`、取消 retry/compaction/branch summary、标记 before-settle abort、调用低层 abort，最后 `waitForIdle()`。[复合取消](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2664-L2681)。`dispose()` 自身同步清理监听者、扩展上下文和 Session 资源，但不等待 idle；安全替换由 `AgentSessionRuntime` 先 `await session.abort()`，发 shutdown，使旧上下文失效，再 `dispose()`，最后创建并 rebind 新 Session。[替换顺序](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L186-L212)。

已 settle 工具的迟到 progress update 会被忽略，362—612 行静态测试还预期没有新的 update 事件和 unhandled rejection。这个结论仅限该 update 通道；不能推广为所有模型结果、所有工具副作用或跨 Session 迟到结果均已隔离。Durable 则有更明确的调用边界：invocation 结束后 runtime operation 拒绝，`#end()` 以对象 identity 防止旧 invocation 删除新实例，并停止 watches、timers、abort signal。[`#end`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L2731-L2744)。规范还禁止 abort mark 出现后的 run invocation 再提交。

coding-agent 的 Session 文档支持恢复历史、fork 和 ephemeral 限制，但没有证明中断中的低层 Run 会自动续跑。Durable 明确以 checkpoint 恢复：正常 close 先 signal 并 `Promise.allSettled` 等所有 invocation，再将仍为 running 的任务写回 pending，不增加 crash restart 计数；进程死亡留下的 running 在 open 时计数，restart limit 默认 5。[scheduler join](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L616-L636)和[规范恢复规则](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L2589-L2634)。静态测试预期准备中断会重跑、请求中断使用已固定的请求重发、已提交 partial 转为 aborted entry；这些不是本案例实测恢复结果。

Durable 的 abort 不只是 signal：先持久写入 `abortRequested`，再 signal 并 join 活跃 run invocation，等普通 owned work 不再 live，最后启动新的 abort invocation 写终态。abort mark 出现后，原 run invocation 不得再 commit；正常 close 则停止并 join invocation，但不替它们写取消终态，重开后可恢复。[Durable abort 与 close 协议](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L2510-L2535)。规范还规定每条 Run 终态路径结算当时的 `run.inputs`，这是静态状态迁移规则，不是本案例验证过的恰好一次运行结果。

`Submission.wait()` 和 Conversation idle 也不是同一终点：选择 afterRun hooks 时，输入可以已经 `done`，而 Run 和 Conversation busy 仍继续。[Submission 与 Run 终点](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L3149-L3153)。因此等待单条输入结算不能代替等待整个 Conversation 停止；终态唯一性、idle 和资源清理需要分别观察。

Durable 关闭在 task invocation join 后才调用 `cleanupSessionResources(sessionId)`。[Harness.beforeClose](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/harness.ts#L440-L452)。161—345 行静态测试明确让工具或 hook 忽略 signal，预期 close 和 Storage 关闭等待人为 release；这直接支持“关闭协作式且可能延迟”，而不是及时关闭保证。

### 5. 审批和用户补充输入

低层工具交界提供 `beforeToolCall` 和 `afterToolCall`。`AgentSession._beforeToolCall()` 把 `toolName`、`toolCallId`、可选 `parentToolCallId` 和输入交给扩展 runner；runner 顺序 await handler，`block` 可阻断。[工具调用交界](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L731-L768)和[runner](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/runner.ts#L1262-L1280)。工具执行仍在原 Loop 的工具准入链中，扩展不绕过它。

等待中的 handler 会推迟工具执行和 Run 结算；abort 传播到 Agent signal，但 `emitToolCall()` 这一段没有独立审批决定 ID、超时、重复决定或过期决定协议。本案例也未展开具体 UI 权限扩展。因此可以确认“工具调用 ID 是审批/拦截交界的一部分”，不能确认通用 Runtime 审批命令、并发决定去重或取消后 UI 等待一定立即释放。

补充输入在 coding-agent 中由 `prompt(..., { streamingBehavior })` 进入当前 Session 的 steering/follow-up 队列；在 Durable 中由持久 Submission 和 inbox 表达，按 ID 和边界模式选择。[Durable 边界表](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L3251-L3264)规定 postTools 只选 steer，final 可选 steer 和 follow-up，均为确定性 ID 顺序。Durable signal 还支持人的回答或 webhook 等持久等待输入，delivery 有 delivered/duplicate/invalid/closed/not_found；本案例只采用 README 的公开语义，未系统阅读 signals 测试。

### 6. 使用场景和失效后果

一次性内存调用可以直接使用低层 `Agent`，但调用者要自行处理持久化、恢复和最终自动活动。持续 coding 产品使用 `AgentSession` 与替换层，主要失效是同 tick 重复启动、把 `agent_end` 误当最终结束、慢扩展拖住持久化、替换后继续使用旧订阅或旧扩展上下文，以及把 abort 误当立即停止。

多 Session 场景没有从 coding-agent 证据得到统一调度、容量或公平性保证。Durable 适合需要跨重开、可重新取得 Submission、持久等待和后台所有权的路径，但引入原子存储、checkpoint、任务定义版本、restart 计数和恢复策略成本。错误恢复可能造成重复外部效果；规范只把外部效果放在事务外，并区分 replay-safe 等任务语义，没有证明任意外部副作用 exactly once。

无人值守或长任务尤其受慢监听者、忽略 signal 的工具、队列积压和崩溃循环影响。Durable 用 restart limit 终止崩溃循环，用 afterFailedRun 决定失败后队列 keep/continue/withdraw；coding-agent 对应的全局恢复和资源上限证据不足。单进程之外的一致性、多个 Harness 同时打开同一存储的调度和分布式公平性不在本案例范围。

### 7. 可汇入需求分析的机制

本案例只提供候选机制，不替本项目形成正式需求：

- 区分低层 Turn/Agent run、高层自动活动 Run 和持久 Task，结束事件必须对应明确层级。
- 同 Session busy 从准备阶段开始，不只从模型请求开始；运行中输入要显式拒绝或选择注入时机。
- 命令至少区分接收、准入、queued/placed、开始和终态；持久提交还需要稳定请求标识及去重作用域。
- 事件契约分别说明内部背压、公共通知、持久事实和可合并 view，不能统称“可靠事件流”。
- 取消请求、实际停止、运行 idle 和资源释放是不同观察点；清理依赖被等待操作实际返回。
- Session 恢复与 Run 恢复分开。coding-agent 恢复历史不自动证明续跑，Durable 通过 checkpoint 和持久 Submission 续跑。
- 工具调用关联需要调用 ID，嵌套调用还需要父 ID；审批决定的去重、超时和取消语义仍需直接证据。
- 多运行调度需要单独评价公平性和容量，不能由单 active run 或批量启动推断。

### 8. 效果评价方法

固定树中的测试提供可复用的场景设计，不提供本案例的实测结果。评价应先检查命令、事件、取消和清理正确性，再比较时延、公平性和资源成本；不能用一次 prompt 成功或平均时延掩盖错路由、重复终态和残留资源。

| 候选维度 | 指标定义与计算 | 对象、单位与方向 | 基线、样本、分组与汇总 | 测量成本与候选判定 |
| --- | --- | --- | --- | --- |
| 命令正确性 | 各命令按 `received→admitted/rejected→queued/placed→terminal` 计数；终态数减成功准入数，重复 requestId 另计 | 每 Session/Conversation，计数；未结算和重复终态越接近 0 越好 | 与无排队单次运行为基线；覆盖同 tick 双提交、busy steer/followUp/reject、continue、重复 ID；按结果类型列分布，不只报成功率 | 需可控模型和提交日志；先要求无错路由、无重复写入、accepted 命令恰有一个逻辑终态，再比较准入时延 |
| 事件与事实一致性 | 对比事件序列、公共通知、持久 transcript/view：丢失数、重复数、错序对数、最终事实差异 | 每 Run 计数及事件对；越少越好 | 覆盖慢异步监听者、慢公共监听者、并行工具、晚订阅和 watch 合并；分别报告，不把可合并 view 当逐事件日志 | 记录全量事件成本较高；门槛是持久事实顺序满足该层契约，公共订阅不错误背压，允许合并的 view 不声称无丢失 |
| 调度等待与公平性 | 从准入到首次执行的时间；各 Session 等待分布、最长连续可运行未执行区间、吞吐 | 毫秒、任务/秒、每 Session 分位数；长尾和饥饿越低越好 | 单运行作基线；多 Session 混合长短任务、持续新输入和后台任务；按 Session 与任务类型报告 p50/p95/max，保留每次轨迹 | 需要受控时钟或真实调度测量；没有公平策略证据前不设“公平已达成”，先检查可运行任务是否长期得不到执行 |
| 取消与终态一致性 | abort 调用到 signal 发出、模型/工具返回、终态事件、idle 的各段时延；终态种类及数量 | 毫秒和计数；时延低、重复终态为 0 | 分别在模型等待、工具执行、审批等待、retry、settle、queued 阶段取消；按是否响应 signal 分组 | 需可控 barrier 和超时；取消请求不等于停止，超时须标记未清理而非记成成功取消 |
| 资源清理 | close/dispose 后存活 invocation、watch、timer、listener、provider session、Storage handle 数 | 计数与清理毫秒；残留为 0 目标 | 覆盖正常、失败、abort、忽略 signal、重复 close、Session 替换；每类重复多轮，报告最大值和残留清单 | 需要资源追踪钩子；任何旧 invocation 在替换后写入或旧资源存活先判失败 |
| 恢复一致性 | 重开后 Submission/Task/Run 状态与持久事实的差异；重复准备、请求、工具和外部效果次数 | 计数、状态差异数；非预期重复和事实差异为 0 目标 | 在 prepare、request 前、partial、工具、retry sleep、终态提交前后中断；正常 close 与 crash 分组 | 需持久测试存储和故障注入；只比较 checkpoint 承诺范围内的一致性，外部效果另列，不能宣称通用 exactly once |
| 审批与补充输入路由 | 按 Session/Run/toolCallId/父调用 ID 统计正确、重复、过期、取消后决定；steer/follow-up 实际注入边界 | 计数；错路由、非预期执行为 0 目标 | 嵌套工具、并行工具、拒绝、重复决定、abort 与决定竞争；按工具调用和决定结果汇总 | 当前审批协议证据不全，先补设计样本；工具未获准不得执行，迟到决定不得影响新 Run |
| Runtime 附加成本 | 同一模型/工具轨迹下，直接 Loop 与各 Runtime 路径的 wall time、提交数、内存和持久字节差 | 毫秒、提交/Run、字节、内存；额外成本越低越好 | 以直接低层 Loop 为基线，分别在空闲、长流、慢消费者和多 Session 下测量；报告中位数和尾部分布及测量开销 | 正确性和清理门槛通过后才比较；静态源码不能给数值，需另行授权受控运行 |
| 下游任务结果 | 在相同任务集上比较任务成功率、任务质量评分和完成成本，并按 Runtime 路径计算配对差值 | 每任务成功/失败、评分和成本；成功率与质量高、成本低较好 | 直接 Loop 或无持久 Runtime 为基线；任务、难度和输入长度分层，相同样本重复运行，报告配对分布和波动 | 需要独立任务评价和模型成本，本案例未读 evals、未运行；只有正确性和清理达标后才用于方案比较，不能用下游成功掩盖 Runtime 错误 |

这些判定规则是候选评价设计，不是来源已经承诺的阈值。公平性、取消时延、恢复一致性、性能和容量没有运行证据，本案例不作量化保证。

## 技术方案系统分析

### 1. 实现定位与分层

三条实现路径解决不同问题。`agent-loop.ts` 可独立执行一次闭环，`Agent` 在其上保存当前内存状态并限制单 active run；coding-agent 再把 SessionManager、模型和工具资源、扩展、重试和压缩组合成产品外观。`AgentSessionRuntime` 管理的是产品 Session 的替换，不是 Loop 算法。Durable 则把 Run 拆成持久 Submission、live run control 和 Task checkpoint，使等待和恢复成为存储事实。

**调研推断**：低层和高层可独立成立，但“有 Session 历史”与“有持久执行”是两种不同能力。coding-agent 位于前一种，Durable 位于后一种；把二者都命名为 Runtime 会掩盖恢复保证的差异。

### 2. 端到端控制流

coding-agent 主路径为：

```text
main/createAgentSessionRuntime
  → cwd 绑定服务 + SessionManager + 恢复消息
  → AgentSession.prompt
  → 输入 hook / busy 复核 / _startRun 置位
  → Agent.prompt → agent-loop 模型响应与工具执行
  → Agent 内部异步事件监听者
       → 扩展处理 → 公共同步通知 → SessionManager 持久化
  → agent_end
  → 重试、压缩、队列或 before-settle 判断
       → 可能再次 Agent.continue
  → agent_settled → idle waiter / prompt 返回
```

如果运行中输入到达，准入结果不是另起一个低层 Run，而是拒绝或进入 steer/follow-up。工具等待、扩展等待和 settle boundary 都在同一高层活动区间内，因此 `agent_end` 和 `agent_settled` 不能合并。

Durable 主路径为：

```text
Conversation.submit
  → Submissions 原子 admission / requestId 去重
  → placed + 创建 run，或 queued 到 pi.inbox，或 reject
  → TaskScheduler reserve → 提交线外 TaskInvocation
  → generation / tool round / postTools 或 final boundary
  → 持久化 Submission、entry、live、checkpoint 并发布
  → terminal 后结算 input，按策略处理 inbox
  → close 时 join invocation → 回写 pending → 清 provider 资源
```

### 3. 状态与事实流

低层 transcript 在 `Agent.state`，高层权威模型上下文由 SessionManager 的 active branch 投影；`createAgentSession()` 恢复时把投影消息复制进 Agent 初始状态，后续 `message_end` 再持久化。请求准备时高层又从 SessionManager 构造 canonical context，说明内存 streaming 状态和持久 Session 事实不是同一存储。

Durable 把 input、entry、run control、Submission 和 Task checkpoint 放入同一原子提交线，watch/view 是提交后的观察投影。外部效果不在事务内运行。规范允许 deferred commit 的可观察状态短暂领先 Storage，因此“观察者看到”不总等于“崩溃后仍在”；只有该窗口之外的可见进度才具有持久保证。

### 4. 关键策略及归属

- 并发：低层和 coding-agent 都是单 Session 准入；Durable scheduler 管 Task 可运行性，Conversation admission 管 Run busy。
- 重试与压缩：coding-agent 高层拥有，能跨多次低层 run；Durable 由 generation Task checkpoint 和 retry sleep 持久化。
- 工具并发：低层 Loop 选择顺序或并行；事件完成顺序与最终 transcript 顺序分别处理。
- 运行中输入：低层队列提供机制，高层决定准入和 settle 续跑；Durable 用持久 inbox 和确定性边界。
- 取消：各层传播 AbortSignal；Durable 额外持久化 abort mark 和所有权级联。
- 恢复：coding-agent 恢复 Session 历史，Durable 恢复执行任务。两者不能互相替代。
- 全局公平、队列容量和统一超时：当前阅读没有形成直接证据。

### 5. 方案如何解决问题

coding-agent 用提前 busy 标记和无 await 的最终准入段避免同 Session 双启动，用高层 settle 循环把自动策略纳入同一命令完成边界，用内部异步监听者把扩展处理和持久化纳入低层结算，再用外层 abort→dispose→rebind 避免旧 Session 在替换后继续活动。

Durable 用原子 admission 避免并发提交各自判断 idle，用 Submission ID/requestId 维持重试关联，用持久 Task checkpoint 让进程重开后恢复，用 invocation identity 和 ended 标记限制旧调用，用 ownership 遍历定义 idle 和取消范围，用 join 后清资源避免提供者资源被提前释放。

### 6. 代价、替代路径与边界

coding-agent 的高层 Run 同时承载用户命令、自动重试、压缩和队列，调用方容易把低层事件误当最终状态。内部监听者背压保证顺序，却让扩展成为运行可用性和持久化时延的一部分；公共监听者不背压又形成另一种观察语义。单 active run 简化一致性，但没有解决跨 Session 公平与容量。

Durable 的持久状态机提高恢复能力，也增加任务定义版本、迁移、存储失败、checkpoint 粒度和外部效果重放的复杂度。watch 合并降低慢消费者成本，但不能用于逐事件审计。close 等待不响应 signal 的调用能保护资源顺序，也可能无限推迟关闭；当前没有通用强制超时证据。

**调研推断**：若只需要进程内单 Session 产品外观，Durable 的原子任务系统成本未必必要；若需要崩溃后续跑和可重新取得的命令句柄，仅有 Session 历史恢复又不够。两条路径应按保证选择，而不是按模块名称对应。

## 推断与假设

- “高层 Run 与 Session 多对一”是从 `_startRun()` 可在同一 Session 多次调用推导的生命周期关系；当前没有独立公共 Run ID 证据。
- “扩展慢处理影响可用性”是由 await 链推导的失效分析，不是实测故障率或时延。
- “单 active run 不能推出跨 Session 公平”是证据边界判断，不表示实现一定饥饿。
- “外部效果不能宣称 exactly once”来自外部效果在事务外和恢复重放机制；具体工具可能有自身去重，本案例未展开。
- 未验证假设：具体 UI 权限扩展可能另有审批决定关联和超时机制；需要直接读取该扩展及测试后才能补充，不能由 tool_call hook 推断完整协议。

## 失败、差异与限制

1. `harness-cancellation-barrier.test.ts` Blob 缺失且网络抓取失败，取消屏障的该组测试预期未覆盖。
2. `AgentSession`、Durable 规范和 scheduler 都是定向区段阅读；ownership、signals、idle-scopes 测试只定位场景，不能声称整个测试树已覆盖。
3. 未展开 Durable suspendable 文档、`live.ts` 全文、具体 generation/tool 内部算法，因此模型与工具所有迟到结果的内部过滤链不是完整源码覆盖。
4. 迟到的工具 progress update 有直接忽略证据；迟到模型结果、跨 Session 迟到结果和外部副作用隔离没有同等级通用证据。
5. 没有跨 Session 公平性、全局并发上限、队列容量、统一超时和背压策略的直接证据。
6. 高层公共订阅没有可靠队列、重放或慢消费者等待语义；Durable watch 又允许合并和不重放。外部传输的断线重连、重复和乱序未研究。
7. 没有运行证据，不能给取消时延、资源清理时延、恢复一致性、调度公平性、性能容量和前端复用效果的量化结论。
8. coding-agent 的工具 hook 交界已读，但完整权限 UI、审批决定去重/过期/并发协议仍是缺口。

## 范围变化与停止

没有新增来源、资料类别或研究问题。发现 Durable 是独立持久执行路径后，只在原计划允许的同一来源内补读直接相关的规范、Submission、scheduler、生命周期测试，登记于此；没有展开完整存储、外部协议或分布式调度。

停止时，固定树筛查、直接候选处置、三条运行路径的主要控制流和缺口均可核查。继续阅读同类测试不会再改变本案例对层级、busy、settled、协作式取消和恢复边界的主要判断；缺失 Blob、审批协议和运行效果继续保留明确继续条件。案例状态“已完成”不表示所有研究问题都有肯定答案，也不表示来源全覆盖。

## 汇入专题的结论

可带入专题综合的不是某个统一“pi Runtime API”，而是三组有证据边界的机制：

1. [低层单 active run 与异步监听者结算](#2-能力组合和调度)：适合说明最小运行包装、同实例并发和监听者背压。
2. [coding-agent 高层 Run、settled 和 Session 替换](#4-失败取消关闭和恢复)：适合说明准备期 busy、自动活动完成边界、Session 历史恢复及 abort→dispose→rebind 清理。
3. [Durable Submission、TaskInvocation 和持久恢复](#2-能力组合和调度)：适合说明命令去重、持久队列、跨重开执行、调用失效、后台所有权和 join 后资源释放。

专题还需保留四类问题：Run 的公共标识和终态模型怎样选择；公共事件与内部背压怎样分层；审批决定的稳定标识、超时和重复语义怎样补齐；跨 Session 调度、公平性、容量和运行效果需要哪些直接验证。上述内容都是后续综合和设计的输入，不是本项目已确认的架构或接口。
