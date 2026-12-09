# DeepSeek Harness：Agent Loop 源码调研

## 基本信息

- source_id：deepseek-harness
- 仓库：[deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness)
- 许可证：MIT，见 [`LICENSE`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/LICENSE#L1-L21)
- commit SHA：`841f76d3c51966375ebed9b25512ebce4ac02079`
- 调研日期：2026-12-04
- 关联计划：[`AGENT-001`](../../../topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/00-research-plan.md)
- 状态：已完成源码阅读，未运行构建或测试

本地 `external/deepseek-harness` 的 HEAD 已核对为上述 commit，工作区无修改。`packages/core/agent-loop` 的包名为 `@deepseek-ai/dsh-agent-loop`，版本为 `0.2.3-alpha.3`（[`package.json`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/package.json#L1-L42)）。

## 术语与阅读约定

`Session` 指会话，`Turn` 指一件工作，`Step` 指一次模型请求及其工具执行，`Attempt` 指一次实际模型请求尝试；详细边界见“领域模型”。`Provider` 指模型服务提供方，`UI` 指用户界面，`flush` 指数据已经写入物理介质。其他源码名在首次出现处说明用途，不表示其他项目的同名概念具有相同边界。

## 研究范围

只研究 Loop 的概念、领域模型、控制流程、需求及直接交界。读取工具（Tools）批次和会话（Session）修复代码是为了解释 Loop 调用与恢复边界，不展开 Cordis、Session 存储、系统提示词组装（SystemPrompt）、具体模型服务提供方、完整工具生态或产品实现。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 事实 |
| --- | --- | --- | --- |
| [`docs/architecture.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/architecture.zh.md#L55-L144)；[`agent-loop/README.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/README.md#L1-L257) | 官方说明；分别为 55–144、1–257 | 文档事实 | 架构文档和 Loop 包说明中的职责与使用约束 |
| [`packages/core/agent-loop/`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop) 下的 `src/agent.ts`、`index.ts`、`assistant-stream.ts`、`inbox.ts`、`runtime-context.ts`、`constants.ts` | Loop 全部实现；依次为 1–726、1–846、1–141、1–318、1–93、1–6 | 源码事实 | Loop 主流程、事件流、输入队列和运行上下文 |
| `core/agent/src/types.ts`、`runtime-types.ts`、`index.ts` | Agent 直接类型与生命周期；1–123、1–432、1–225 | 源码事实 | Agent 类型和生命周期 |
| `core/session/src/types.ts`、`repair.ts` | Session 直接类型与恢复；200–439、1–212 | 源码事实 | Session 类型与恢复修复 |
| `core/tools/src/step.ts`、`registry.ts`、`batch.ts`、`contracts.ts` | Tools 直接交界；1–47、1–111、1–285、340–434 | 源码事实 | Tools 调用、注册、批次与契约 |
| `packages/llm/llm/src/types.ts`、`call-config.ts`、`index.ts` | LLM 直接交界；types 140–219、450–608，call-config 1–95，index 130–199、940–1029、1155–1217 | 源码事实 | LLM 请求、配置与流交界 |
| `tests/mock-adapter.ts`、`loop.spec.ts`、`request-error.spec.ts` | 主流程与请求测试；mock-adapter 1–140，loop 79–293、456–530、1226–1577、1658–1722、1854–1901，request-error 1–149 | 源码事实 | 主流程、请求错误及其测试断言 |
| `cancel.spec.ts`、`tool-calls.spec.ts` | 取消与工具测试；cancel 168–227、607–712、749–829、1077–1126，tool-calls 124–168、240–412、510–684、685–803、861–934 | 源码事实 | 取消与工具行为测试断言 |
| `properties.spec.ts`、`model.spec.ts`、`resume.spec.ts`、`resource-lifecycle.spec.ts`、`shutdown-drain.spec.ts` | 其他针对测试；依次为 1–197、1–102、520–584、1–178、1–72 | 源码事实 | 属性、模型、恢复和资源清理测试断言 |

测试文件均位于 [`packages/core/agent-loop/tests/`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests)。下文提到测试时指固定源码中的断言，不表示本次执行了测试。

## 定义与边界

### 两个层次

`AgentLoop` 是创建、恢复和销毁 Agent 的工厂及生命周期服务，注册为 `ctx.agents` 的 `AgentFactory`；`ReactLoopAgent` 才是每个 Session 的实际 Turn/Step 驱动器。公共 `Agent` 接口和活跃注册表属于 `core/agent`，默认驱动属于 `core/agent-loop`（[`agent-loop/index.ts` 288–337](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/index.ts#L288-L337)；[`architecture.zh.md` 55–65](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/architecture.zh.md#L55-L65)）。

Loop 负责何时推进：领取输入，固定本 Step 的模型与工具，准备并发起模型调用，处理流式响应，把工具批次交给 Tools，再决定续步或结束。Session 提供追加日志和消息投影，SystemPrompt 负责组装，LLM 负责适配器和流协议，Tools 负责注册、把关、执行及工具日志（[`agent.ts` 285–310](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L285-L310)；[`agent.ts` 567–585](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L567-L585)）。

输入接口 `followup`（后续输入）、`steer`（运行中调整输入）、`inject`（注入输入）返回 `void`，输出通过 Session 事件和进程内模型助手输出流（Assistant stream）观察。`whenIdle()` 等待整个 Agent 静止，不表示某条输入已经完成（[`runtime-types.ts` 215–271](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/runtime-types.ts#L215-L271)）。

## 领域模型

| 术语              | 源码事实                                                                                                                                                                                                                                                                                    |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Agent / Session | `ReactLoopAgent` 驱动一个 Session，两者共用 `SessionId`；实例持有 Session、模型、Inbox、scope 和内部 phase（[`agent.ts` 109–151](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L109-L151)）。                              |
| Turn            | 首次领取输入前写入 `turn/start`，包含零个或多个 Step；不再欠模型响应且没有 next-step 输入时关闭。                                                                                                                                                                                                                         |
| Step            | 一次模型请求及其工具执行；重试留在同一 Step 的循环内，因此一个逻辑 Step 可有多个顺序 Attempt（[`agent.ts` 422–590](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L422-L590)）。                                                          |
| Attempt         | 一次实际模型请求尝试。`AssistantStreamAttempt` 持有 Agent 生命周期内唯一的 attemptId、Turn/Step 位置、递增 revision、累积流和终态（[`assistant-stream.ts` 18–47](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/assistant-stream.ts#L18-L47)）。 |
| Inbox           | `next-turn` 是普通后续轮次，`next-step` 是最近 Step 边界的 steering/inject；首轮和后续 Step 的领取规则不同（[`agent.ts` 167–186](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L167-L186)）。                                   |
| ToolStep        | pre-step 捕获本 Step 可见的工具声明；模型响应期间的注册变化留到下一 Step，重试沿用原捕获（[`tools/step.ts` 7–36](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/step.ts#L7-L36)）。                                                                   |
| Phase           | 内部为 `idle`、`maintenance`、`running`；公共状态只有 `idle/running`，maintenance 对外为 idle，但 `whenIdle()` 会等待它（[`agent.ts` 51–60](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L51-L60)）。本范围没有独立 Run 实体。      |

AgentHandle 的持有调用方和 AgentLoop 的服务注册项（provider）都是结构所有者。销毁先取消并等待静止，再释放资源作用域（scope）、关闭会话写句柄并等待其中数据排空（drain）、移出注册表；各阶段失败被收集，但不跳过其他清理（[`agent-loop/index.ts` 490–555](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/index.ts#L490-L555)）。

## 执行流程

### 方案总览：由会话事实驱动的单 Agent 顺序 Loop

DeepSeek 的核心不是在一个函数里累计局部消息，而是由 `ReactLoopAgent` 驱动 Session、Inbox 和 Tools 协作。Session 保存跨 Step 的输入、助手输出和工具结果，并提供下一次请求所需的历史投影；Inbox 决定哪些输入在当前 Step 或下一 Turn 生效；单个 driver 保证同一 Agent 的 Turn、Step 和 Attempt 顺序推进。Tools 独立负责批次执行，Loop 在结果进入后续历史前等待本批结算。

```text
followup / steer / inject
  → 写入 Inbox，唤醒唯一 driver
  → 开启 Turn，领取本 Step 输入
  → 固定模型、工具声明和请求配置
  → 从 Session 派生并冻结模型请求
  → 发起一个或多个顺序 Attempt，发布流式输出
  → 将成功或失败的 Attempt 追加到 Session
  → 有本地工具调用：交给 Tools 批次执行并等待结算
  → 工具结果进入 Session 历史投影
  → 领取 next-step 输入或继续下一 Step；否则关闭 Turn
  → 没有后续工作：回到 idle，等待新的 Inbox 输入
```

这条实现链把“逻辑推进”和“事实保存”连在了一起：只有追加到 Session 的助手输出和工具结果才参与后续历史投影；瞬时流式事件用于观察，不单独决定下一请求。请求准备固定消息、模型和工具声明，但取消信号保持有效，因此快照稳定不等于取消失效。

### 闭环如何推进

1. **输入与唤醒。** 输入先写 Inbox，再唤醒单个 driver。唤醒时预留 running phase 和 AbortController，`kick()` 顺序执行 Turn（[`agent.ts` 223–283](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L223-L283)）。
2. **Pre-step。** 写 `turn/start` 后领取输入，固定模型选择和 ToolStep，组装 prompt，再经 `agent/pre-step` 得到 reject/enter（[`agent.ts` 285–347](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L285-L347)）。运行中调整输入因此有明确的生效边界，不会改写已经发出的请求。
3. **请求准备。** 写 `step/start`，绑定配置、适配器和 retryPolicy，从 Session 派生并冻结请求，同时保留 live AbortSignal（[`agent.ts` 431–475](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L431-L475)；[`agent.ts` 636–724](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L636-L724)）。
4. **流式响应。** 每次 Attempt 发布 start、带 revision/index 的 chunk 和 end。成功消息或失败 Attempt 先追加到 Session，再发布 committed end；无法写入时为 abandoned（[`assistant-stream.ts` 49–110](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/assistant-stream.ts#L49-L110)）。这把“观察到一个响应”和“响应已经成为后续事实”分成两个阶段。
5. **工具与续步。** 无工具调用时完成 Step；有工具调用时，Loop 将原始批次、ToolStep、Turn signal 和并发上限交给 Tools。结果进入下一次派生历史，`concluded=false` 使 Turn 续步（[`agent.ts` 547–585](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L547-L585)）。工具并发只发生在批次内部，不改变 Turn 和 Step 的顺序归属。
6. **关闭。** `step/end` 在 finally 中写入；当前 Step 给出终止原因且 next-step 为空时，经 `agent/turn-stopping` 后写 `turn/end`（[`agent.ts` 347–419](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L347-L419)）。销毁 Agent 时还要等待工作静止、释放 scope、关闭会话写句柄并排空数据，不能把一个 Turn 结束等同于整个 Agent 已可销毁。

### 策略放置与方案取舍

核心 Loop 内置的是顺序推进、请求快照、流提交、工具批次交界和收尾；是否重试由 `agent/request-error` 扩展决定，预算和实际时间超时也需要外部策略通过扩展或取消实现。普通工具失败进入模型历史，调度或扩展内部失败则使 Step 失败，两条路径共同维持了工具反馈与控制故障的边界。

以下是从上述源码结构得到的调研分析，不是 DeepSeek 官方设计声明：会话日志和提交边界使请求历史、流观察及恢复修复能够围绕同一事实来源协作，扩展点也避免把固定重试算法写死；代价是 Loop 依赖 Session、Inbox、Tools 和扩展容器协同，输入方法只返回 `void`，调用方必须理解事件、流和整体空闲的不同语义。它证明了一种有状态、可扩展的实现方式，不能单独证明持久日志、双 Inbox 或 Cordis 扩展点是最小 Loop 的必要组成。

## 异常、重试、取消与并发

| 主题    | 源码事实                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ----- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 终态    | live Turn 可结束为 `completed`、`blocked`、`aborted`、`error`、`max-tokens`；`interrupted` 和 `forked` 用于恢复/派生日志，不由 live Loop 发出（[`session/types.ts` 208–253](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/types.ts#L208-L253)）。                                                                                                                              |
| 输出上限  | `max-tokens` 在同一 Turn 内保持粘性，该 Step 不执行工具，即使流中出现完整工具块（[`agent.ts` 353–359](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L353-L359)；[`agent.ts` 555–568](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L555-L568)）。                                 |
| 错误边界  | Turn 将错误结构化并发 `agent/error`，finally 写 `turn/end`；driver 容纳错误并回到 idle，后续 Turn 可继续（[`agent.ts` 262–283](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L262-L283)）。                                                                                                                                                                         |
| 工具失败  | 普通工具失败是可进入模型历史的 `isError` 结果；调度器或扩展内部失败使 Step 失败。后者 drain 已启动调用，并为未应答调用补恢复结果（[`tools/batch.ts` 203–233](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L203-L233)；[`session/repair.ts` 100–197](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/repair.ts#L100-L197)）。 |
| 重试    | 只有流终止为 error/aborted 的 Attempt 进入 `agent/request-error`；扩展明确返回 retry 才在原 Step 重试。Loop 自身不执行固定 backoff 或次数策略（[`agent.ts` 470–545](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L470-L545)）。                                                                                                                                              |
| 取消    | 取消穿过模型和工具边界，默认清 Inbox，也可保留未开始输入。流中取消保留安全前缀，半个工具调用不会执行；工具侧停止补充新调用并等待已启动调用收敛（[`agent.ts` 188–198](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L188-L198)；[`tools/batch.ts` 225–280](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L225-L280)）。          |
| 超时与预算 | 已读 Loop 没有内置 实际时间超时（wall-clock timeout）、最大 Turn 或 Step 数；README 明确无内置 Turn 预算，策略需从扩展点取消（[`README.md` 234–247](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/README.md#L234-L247)）。                                                                                                                                                                    |
| 并发    | 一个 Agent 的 Turn、Step 和 Attempt 顺序推进；Tools 批次使用有界滚动池，exclusive 调用形成屏障，结果按模型调用顺序提交（[`tools/batch.ts` 1–149](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L1-L149)）。                                                                                                                                                                            |

## 候选需求：调研推断

以下分类只来自当前来源，需由其他实现交叉核对，不是本项目设计。

### 功能需求

| 初步分类 | 候选需求 | 依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 接收输入并按顺序推进一个 Agent，提供可观察输出和静止状态，不强制采用同步返回值。 | Inbox、Session/stream 和 `whenIdle()` 是一种实现。 |
| 最小必需候选 | 区分 Turn、Step 和模型 Attempt，定义各自边界；重试不得复制用户输入或改变逻辑 Step。 | 源码和同 Step 重试测试直接支持；持久事件不是必需机制。 |
| 最小必需候选 | 每次模型请求使用明确的历史、指令、工具声明和模型选择，并传递取消信号。 | PreparedStep、ToolStep 和 PreparedLlmCall 支持请求一致性。 |
| 最小必需候选 | 处理文本、工具调用、截断、错误和中止；无工具时结束，有工具时回送关联结果，截断时不执行工具。 | 主分支和 max-tokens 测试支持。 |
| 最小必需候选 | 工具执行由独立能力负责，结果与调用对应并可供下一请求使用。 | Loop 与 Tools 的直接契约支持。 |
| 最小必需候选 | 定义完成、拒绝、失败、取消和输出上限等终态；失败应关闭当前工作并报告。 | TurnEndReason 和 driver containment 支持。 |
| 最小必需候选 | 取消穿过异步边界，停止新工作、等待已接纳工作收敛，再释放资源。 | cancel 和 teardown 实现及测试支持。 |
| 条件可选 | 流式输出需要有序 start/chunk/end，并定义中断前缀和提交失败语义。 | AssistantStreamAttempt 支持。 |
| 条件可选 | steering/inject 需要区分下一 Turn 与下一 Step，以及取消时的保留规则。 | 双 Inbox 是项目特定方案。 |
| 条件可选 | 重试、超时和预算需要显式策略，但核心不必须内置固定实现。 | 本实现提供重试扩展点且无内置 Turn 预算。 |
| 条件可选 | 持久恢复需要修复未关闭边界和未应答工具，不能盲目重放未知副作用。 | Session repair 和 resume 测试支持。 |
| 条件可选 | 工具并行需要并发上限、互斥、稳定结果顺序及取消 drain。 | Tools 批次契约支持。 |

### 非功能需求

| 初步分类 | 候选需求 | 依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 状态和事件顺序可解释，边界嵌套、流序号、终态和错误可核对。 | 主流程与 stream 测试支持。 |
| 最小必需候选 | 异步准备不能意外改写模型路由、工具声明或消息，请求输入可重建。 | 本实现使用派生、冻结和准备对象，具体机制不必照搬。 |
| 最小必需候选 | 可用脚本化 Model、可控挂起和故障注入测试主流程、取消及双重失败。 | MockAdapter 和测试静态证据支持，未在本次运行。 |
| 最小必需候选 | Loop 与 Provider、工具执行及接入端解耦，能力替换不改写 Turn/Step 算法。 | LLM、Tools、SystemPrompt 等交界支持。 |
| 最小必需候选 | 资源释放以工作静止为前提；多个清理步骤同时失败时仍完成全部清理并保留错误。 | teardown 和资源测试支持。 |
| 条件可选 | 持久事实与瞬时 UI 事件可分离，逻辑日志提交不等于物理存储 flush。 | 文档和 Session 类型明确区分。 |
| 条件可选 | 可记录 token usage 和输出上限，但不能据此声称已有延迟或成本保证。 | Assistant usage 和配置校验支持。 |
| 证据不足 | 若部署需要背压，应另定 Inbox 容量、慢消费者和模型流生产语义。 | 已读 Inbox 未见容量限制，未阅读事件分发内部，不能推断完整系统行为。 |

## 证据缺口与范围限制

1. 双 Inbox、append-only Session、内嵌原始流、Cordis 扩展点、ToolStep 和崩溃修复先视为项目特定机制，不能由单来源上升为共性。
2. 未执行测试、构建、基准或真实模型调用；取消及时性、资源占用、延迟、吞吐和成本均未测量。
3. 未研究 Cordis internals、Session 存储和投影内部、SystemPrompt、Provider、多 Agent、Workflow 或接入协议。
4. “未见 timeout、重试次数、Inbox 背压”只限本次阅读范围，不是对整个产品的否定。
5. `Session.append()`、写句柄 drain 和 checkpoint flush 属于不同层级；`whenIdle()` 和 committed stream end 不证明物理介质已持久化。
6. 后续交叉核对重点是：Turn/Step/Attempt 是否普遍存在，输出采用返回值还是事件，工具结果顺序与取消 drain，重试和预算归属，流式背压，以及失败工具结果是否必须补齐。
