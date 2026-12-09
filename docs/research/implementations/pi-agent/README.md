# Pi Agent：Agent Loop 源码调研

## 基本信息

- source_id：pi-agent
- 项目：Pi Agent，原 `badlogic/pi-mono` 已重定向到 [earendil-works/pi](https://github.com/earendil-works/pi)
- 核心包：`@earendil-works/pi-agent-core`，固定版本中的包版本为 `1.8.0`
- 许可证：MIT，见 [`LICENSE`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/LICENSE#L1-L21)
- commit SHA：`35690c6ded0c2f8bd5d53055694c794efd028dc0`
- 调研日期：2026-12-04
- 关联计划：[`AGENT-001`](../../../topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/00-research-plan.md)
- 状态：已完成源码阅读，未运行构建或测试

包清单记录了作者、包名和当前仓库地址（[`packages/agent/package.json`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/package.json#L1-L50)）。本地 `external/pi-mono` 是同一 commit 的干净过滤稀疏克隆，只检出根 README 和 LICENSE；Loop、类型和测试通过同一 SHA 的 GitHub Contents API 阅读。主要入口、截断保护、取消和包装器清理已按源码复核。

## 术语与阅读约定

`Run` 指一次低层 Loop 调用，`Turn` 指一次模型助手响应及其工具调用和结果。transcript 指跨运行保留的消息记录，Provider 指模型服务提供方，hook 指扩展钩子，steering 指运行中插入输入，follow-up 指自然停止前取出的后续输入。`AbortSignal` 是传给模型、工具和钩子的协作取消信号。其他源码名在首次出现处说明用途，不表示其他项目的同名概念具有相同边界。

## 研究范围

只阅读 Loop、直接类型、事件流和针对性测试。未研究模型上下文协议（MCP）、codemode、coding-agent、终端用户界面（TUI）、具体模型服务、持久会话（Session/Durable）、扩展系统或工具生态。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 事实 |
| --- | --- | --- | --- |
| [`README.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/README.md) | 全文；采用 13–21、72–84、198–200 行 | 文档事实 | 仓库定位与说明 |
| [`LICENSE`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/LICENSE) | 1–21 | 文档事实 | 许可证 |
| [`packages/agent/package.json`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/package.json) | 1–50 | 源码事实 | 核心包身份与版本 |
| [`packages/agent/README.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md) | 1–571，重点为概念、事件、控制、低层 API 和错误说明 | 文档事实 | 概念、事件、控制、低层 API 和错误说明 |
| [`src/index.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/index.ts)、[`stream-fn.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/stream-fn.ts) | 全部 | 源码事实 | 公共入口与模型流函数 |
| [`src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts) | 1–551 | 源码事实 | Loop 直接类型与事件契约 |
| [`src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts) | 全部 | 源码事实 | 低层 Loop 实现 |
| [`src/agent.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts) | 1–623 | 源码事实 | 有状态包装器实现 |
| [`test/agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts) | 1–80、160–579、700–918、990–1070、1215–1526、1850–2254、2280–2357；另索引测试名 | 源码事实 | 低层 Loop 测试断言 |
| [`test/agent.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent.test.ts) | 1–70、325–613、660–784；另索引测试名 | 源码事实 | 有状态包装器测试断言 |
| [`packages/ai/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/types.ts) | 仅 Loop 直接引用类型：1–70、170–239、390–529、555–694、795–879 | 源码事实 | Loop 直接引用的模型类型 |
| [`packages/ai/src/utils/event-stream.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/event-stream.ts) | 1–135 | 源码事实 | 事件流实现 |

下文提到测试时指阅读测试源码，不表示本次执行通过。

## 定义与职责边界

Pi 提供两层入口：

1. `agentLoop` 从新提示启动，`agentLoopContinue` 不新增提示，从现有上下文继续。二者返回事件流 `EventStream<AgentEvent, AgentMessage[]>`，最终结果是本次调用新增的消息，不是完整历史（[`agent-loop.ts` 43–109](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L43-L109)）。
2. 有状态 `Agent` 包装器持有消息记录、工具、模型配置、两个输入队列、监听器和当前活动运行（ActiveRun），调用低层 Loop，并把事件折算为跨运行保留的 AgentState（[`agent.ts` 182–263](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L182-L263)）。

公共事件契约将 Turn 定义为一次模型助手响应及其工具调用和结果（[`types.ts` 521–551](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L521-L551)）。没有独立 Step 公共类型；Run 由一次低层调用、agent_start/end 和包装器内部 ActiveRun 表达。

| 能力 | 职责分界 |
| --- | --- |
| Loop | 驱动 Turn，调用模型流，提取并执行工具调用，把结果送回上下文，处理队列和停止决策，发出生命周期事件（[`agent-loop.ts` 169–330](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L169-L330)）。 |
| Agent 包装器 | 拥有跨运行状态和活动运行，拒绝重入，提供中止（abort）、等待空闲（waitForIdle）、队列和状态查询；按注册顺序等待监听器。 |
| Model | 由注入的模型流函数（StreamFn）提供；Loop 不选择具体模型服务（[`types.ts` 19–37](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L19-L37)）。 |
| Context | 内部使用 AgentMessage[]；每次模型调用前执行上下文转换（transformContext）和模型消息转换（convertToLlm），只在模型边界转成 LLM Message[]（[`agent-loop.ts` 386–417](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L386-L417)）。 |
| Tools | AgentContext 提供可执行工具；Loop 查找、校验参数、调用扩展钩子和执行入口（execute），工具由外部提供。 |
| Session / Runtime | 本范围没有 Session 存储契约；sessionId 只是转发给模型流的标识，持久化不在 Loop 内。 |

## 领域模型

| 概念 | 持有者、生命周期与关系 |
| --- | --- |
| AgentState | 由 Agent 持有，跨多次运行存在；包含系统提示词投影、模型、推理级别、工具、消息、流式状态、待结算工具和最近错误。每次运行复制消息和工具数组形成上下文快照。 |
| Run | 一次低层 agentLoop 或 continue 调用；包装器用 ActiveRun 保存 Promise、完成回调和取消控制器。一个 Run 包含一个或多个 Turn。 |
| Turn | 从 turn_start 到 turn_end，包含一个模型助手响应和零到多个工具结果；完成后保存消息、工具结果、上下文和新增消息供扩展钩子使用。 |
| AgentContext | 一次低层运行的快照，包含 AgentMessage[] 和可执行 AgentTool[]；新输入、模型助手消息、工具结果和排队消息追加到当前上下文。 |
| AgentMessage | 标准 Message 加应用自定义消息的联合类型；标准消息为 system/user/assistant/toolResult。 |
| AssistantMessage / ToolCall | 一次模型响应可含文本、推理内容（thinking）和多个工具调用，并带用量、停止原因、错误信息和耗时等。 |
| AgentToolResult / ToolResultMessage | 工具结果包含模型可见内容、程序使用的详情、是否失败及可选的用量、耗时和终止标记；Loop 规范成 toolResult 消息后回送上下文（[`agent-loop.ts` 922–952](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L922-L952)）。 |
| AgentEvent / EventStream | 一次运行内按 agent/turn/message/tool 生命周期产生；包装器先更新状态再通知监听器，低层流负责观察。 |
| Steering / Follow-up | Agent 持有两个队列，支持一次取出全部（all）或逐条取出（one-at-a-time）；steering 在当前 Turn 的工具结束后注入，follow-up 在自然停止前取出。 |

## 执行流程

### 方案总览：低层消息循环与有状态包装器分离

Pi 把最小模型—工具闭环放在低层 `agentLoop`，把跨运行状态、重入、队列和清理放在 `Agent` 包装器。低层 Loop 的上下文就是本次调用的消息和工具快照，返回本次新增消息；包装器持有 transcript，在调用之间保存状态。由此，不引入 Session 存储或运行时任务系统也能形成完整 Loop。

```text
新 prompt 或已有 AgentContext
  → 开启 Run / Turn
  → prepareNextTurn 调整上下文，注入 steering
  → prepareRequest、transformContext、convertToLlm
  → 调用可替换的 streamFunction，累积并确认最终助手消息
  → 查找、校验并执行本地工具
  → 将工具成功或异常规范化为 toolResult 消息
  → 助手消息和工具结果追加到本次上下文及 newMessages
  → 有工具后续或 steering：进入下一 Turn
  → 自然停止前取出 follow-up；有则继续，无则结束 Run
  → 返回本次新增消息，发出 agent_end
```

有状态 `Agent` 在这条链外保存消息记录、两个输入队列和 ActiveRun。低层事件流用于观察本次运行，包装器再把事件折算到 AgentState。两个层次共用工具闭环，但错误收尾和背压语义并不完全相同，不能只看低层主循环就推断整个包装器行为。

### 闭环如何推进

1. **建立本次运行。** 新 prompt 加入上下文和 newMessages，发出 agent_start、turn_start 和初始 message 事件；继续入口则从已有上下文开始，不重复追加旧消息。
2. **准备下一 Turn 和请求。** 后续 Turn 可经 prepareNextTurn 替换上下文、追加消息、改变模型配置，再注入 steering；每次模型请求前还可经 prepareRequest 调整。随后依次执行 context transform、LLM 转换、规范化和 streamFunction；流事件更新 partial message，最终消息替换 partial 并发出 message_end（[`agent-loop.ts` 390–479](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L390-L479)）。这些转换发生在下一次请求前，已经发出的请求不被运行中输入改写。
3. **处理响应分支。** stopReason 为 error 或 aborted 时，仍发出 turn_end 和 agent_end，但不执行工具或读取 follow-up（[`agent-loop.ts` 250–265](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L250-L265)）。stopReason 为 length 时，本批次所有调用都不执行，而生成错误结果让模型重新发起（[`agent-loop.ts` 267–287](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L267-L287)；[`agent-loop.ts` 481–513](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L481-L513)）。
4. **执行工具并形成反馈。** 工具不存在、参数失败、hook 阻止、执行或 after hook 抛错都转换成 isError 结果，不无声丢失（[`agent-loop.ts` 708–779](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L708-L779)）。工具结果追加到上下文，finishTurn 后发出 turn_end；无工具续跑、排队输入或显式 continue 时发出 agent_end 并退出。
5. **包装器收尾。** 包装器捕获低层异常，构造 error/aborted assistant message 并补齐事件；finally 清理 streamingMessage、pendingToolCalls 和 activeRun（[`agent.ts` 517–566](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L517-L566)）。已读低层 Promise 没有同等的异常到 agent_end 转换，因此不能把包装器的保证归给低层 API。

### 策略放置与方案取舍

低层 Loop 内置消息推进、工具校验、结果规范化和停止判断；工具默认并行，但任何工具声明 sequential 就使整批顺序执行。自动重试、持久化和整体运行超时不在低层 Loop 内，模型服务重试选项只是透传。steering 与 follow-up 提供两种输入生效时机，但不改变请求已经开始后的快照。

以下是从上述源码结构得到的调研分析，不是 Pi 官方设计声明：低层与包装器分离使最小闭环容易用脚本化模型和工具替换，也清楚展示了不依赖持久 Session 的实现；代价是跨运行重入、队列、异常补齐和活动状态清理由包装器另外承担。低层 EventStream 使用无界队列，包装器则逐个等待监听器，两种观察方式在背压和完成语义上不能互相替代。协作取消、无自动重试和无持久恢复也意味着长时或无人值守场景需要额外能力与策略。

## 控制语义

| 主题 | 源码事实 |
| --- | --- |
| 正常停止 | 没有未处理工具、steering、follow-up，且 finishTurn 未要求 continue 时停止。无条件 continue 会造成无限循环。 |
| 工具提前终止 | 只有批次内所有最终结果都为 terminate=true 才跳过自动后续模型请求；混合批次继续（[`agent-loop.ts` 686–692](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L686-L692)）。 |
| 取消 | AbortSignal 传给模型、工具、hooks 和部分准备回调；未执行调用也获得 aborted 错误结果。它是协作式取消，不是强制终止 Promise。 |
| 超时 | Loop 没有整体 Run/Turn/Tool 超时器；ProviderRequestOptions 的 timeoutMs 仅是支持它的 Provider/SDK 的 HTTP 请求超时。 |
| 重试 | Loop 没有自动重试算法；continue 可用于 retries。模型服务选项的 maxRetries 随 config 传给 streamFunction，策略在模型边界之外。 |
| 事件背压 | 低层 EventStream 使用无界先进先出队列（FIFO），异步事件处理不会阻止生产者继续写入；Agent 则逐个等待监听器返回，agent_end 不等于所有监听器已完成（[`README.md` 534–567](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md#L534-L567)；[`agent.ts` 568–622](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L568-L622)）。 |
| 工具并发 | 默认 parallel，但 preflight 顺序执行；任何工具声明 sequential 就使整个批次顺序执行。完成事件按完成顺序，toolResult message 按 assistant 源顺序。 |
| 重入 | 有状态 Agent 在活动运行时拒绝新的 prompt/continue/reset，调用方使用队列或等待完成。 |

## 候选功能需求：调研推断

| 初步分类 | 候选需求 | 依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 能从新输入启动，也能基于已有 AgentContext 消息列表继续；继续时不把该列表中的已有消息再次追加到同一列表，并返回本次新增结果。 | 两种入口及新增消息语义；重入规则仍需跨源核对。 |
| 最小必需候选 | 每次模型请求接受当前上下文和模型能力，在模型边界转换消息，并通过可替换流式边界取得统一响应。 | transform、convert、normalize、stream 顺序。 |
| 最小必需候选 | 识别工具调用，完成查找、参数校验、分发、结果关联和回送；工具错误成为模型可见结果。 | 工具执行和结果规范化实现。 |
| 最小必需候选 | 有明确 Turn 边界和停止规则；工具闭环后续跑，无后续工作时结束，错误或取消具有终态。 | 主控制流和事件契约。 |
| 最小必需候选 | 取消传播到模型和工具，未执行调用也有确定结果，运行结束后清理活动状态。 | 及时性仍需运行验证。 |
| 最小必需候选 | 提供运行、Turn、消息和工具生命周期事件及完成通知；流式增量不能替代最终消息。 | 是否首版支持增量仍待跨源。 |
| 条件可选 | steering、follow-up、prepare/finish hooks 是可插拔调度策略。 | Pi 特定机制。 |
| 条件可选 | 多工具并行需要顺序覆盖，并区分完成事件和持久结果顺序。 | Pi 工具批次实现。 |
| 条件可选 | 自动重试、恢复、模型服务请求超时和整体运行超时应分别界定。 | Loop 只提供 continue 和透传选项；整体超时是待论证需求。 |
| 条件可选 | 若需防无限运行，应另列 Turn、成本或 token 预算及停止语义。 | 文档允许无限 continue，Loop 无通用上限。 |
| 不纳入最小 Loop | Session 持久化、上下文压缩、模型服务具体重试、工具沙箱和接入协议。 | Loop 只暴露直接交界，仍需相邻能力研究。 |

## 候选非功能需求：调研推断

| 初步分类 | 候选需求 | 依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 不依赖具体模型服务和接入端，模型和工具通过能力边界注入。 | StreamFn 和工具契约。 |
| 最小必需候选 | 可用 Mock 模型流和工具做确定性测试，覆盖多 Turn、失败、取消、顺序和重入。 | 测试静态证据，未运行。 |
| 最小必需候选 | 状态迁移可追踪，事件顺序和 Run settlement 有明确契约；最终事件不等于监听器完成。 | Agent 事件折算与监听器实现。 |
| 最小必需候选 | 工具异常与模型/控制异常隔离；运行失败也有一致终态并释放状态。 | 工具错误结果和包装器 catch/finally。 |
| 语义必须明确，策略可选 | 明确事件背压责任：无界队列需考虑内存和慢消费者，等待监听器需考虑延迟和阻塞。 | Pi 两种 API 提供相反语义。 |
| 最小必需候选 | 工具参数应校验，截断或不可信参数不得执行；权限阻止和结果改写责任清晰。 | 参数校验、截断保护和 hooks。 |
| 条件可选 | 并行和进度场景需要可预测的完成顺序、结果顺序及迟到进度规则。 | 工具批次和 update 实现。 |
| 条件可选 | token/cost、模型响应耗时和工具耗时可观察，但字段存在不代表性能达标。 | Usage 和 duration 字段。 |
| 条件可选 | 自定义消息、动态上下文和模型配置切换有扩展价值，也增加兼容与测试成本。 | Pi 特定扩展机制。 |

## Pi 特定机制与证据缺口

- Transcript 同时承载 system prompt 和工具声明，每次请求前做工具声明 diff；TypeScript declaration merging 自定义消息；双队列及 drain 模式；全批次 terminate 规则；多个可替换运行时状态的 hooks。这些都不能直接当成共性需求。
- 低层观察流和有状态 Agent 的背压语义不同，不能笼统描述为同一个 Pi 事件模型。
- 模型服务选项和 sessionId 透传不证明 Loop 自带重试、超时或 Session。
- 低层 agentLoop 的 Promise 只有 `.then`，没有可见的异常到 agent_end 转换；有状态 Agent 另有 catch/finally。提取最小 Loop 时需要专门核对低层异常路径。
- 取消依赖模型流、hook 和工具响应 AbortSignal；永不 settle 的工作无法仅靠 abort 保证及时完成。这是控制流推断，未做故障运行验证。
- 本范围未发现最大 Turn、总成本、总 token、整体 deadline 或工具超时机制，不排除上层包提供限制。
- continue 不等于崩溃恢复；未读取 Durable/Session，不能推断持久化、回放或多实例并发。
- 未执行测试，取消及时性、内存、吞吐、延迟、Provider 重试效果和清理时间均未验证。
