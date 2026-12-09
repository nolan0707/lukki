# OpenCode：Agent Loop 源码调研

## 基本信息

- source_id：opencode
- 项目：OpenCode
- 当前官方仓库：[anomalyco/opencode](https://github.com/anomalyco/opencode)，旧地址 `sst/opencode` 已迁移
- 许可证：MIT，见 [`LICENSE`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE#L1-L21)
- 主要实际阅读版本：`ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`
- 补充测试版本：`01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd`
- 调研日期：2026-12-04 至 2026-12-05
- 关联计划：[`AGENT-001`](../../../topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/00-research-plan.md)
- 状态：已完成源码阅读，未运行构建或测试

主要源码和测试固定在 `ba9db8e…`；`session-run-coordinator.test.ts` 与 `session-step.test.ts` 的选定段落在 `01c3c3f…` 阅读。版本比较显示，主要 Loop、领域类型和其余引用文件在这两个版本间未变。后来观察到的远端 `d9c34f24e78a2ceb8b437ad4ab46057bcc740921` 没有作为通读版本，本文不把结论改标到该提交。

本地 `external/opencode` 的远程地址和 HEAD 已核对，HEAD 为 `01c3c3f…`。该 blobless sparse clone 当前不是可用的干净工作树：主会话核对到索引中登记了大量删除，且 `ba9db8e…` 不在本地对象库。因此主要正文通过固定 SHA 的 GitHub Contents API 阅读，未把本地工作树描述为完整、干净的源码快照，也未修改或清理该目录。

下文提到测试时指阅读测试源码及断言，不表示本次执行通过。

## 术语与阅读约定

`Session` 指持久会话，`Inbox` 指输入队列，`Execution` 指进程内一段持续处理工作的繁忙期间。`Logical Step` 指逻辑模型迭代，`Physical Attempt` 指一次实际模型请求。`Provider` 指模型服务提供方，fiber 指独立调度的异步执行任务，claim 指执行所有权记录，drain 指持续处理当前可处理的工作。临时事件（ephemeral）只用于即时观察，持久事实（durable）可供后续加载。其他源码名在首次出现处说明用途，不表示其他项目的同名概念具有相同边界。

## 研究范围

研究通用模型—工具 Loop 和持久化会话执行器（Session Runner）的直接控制流，包括输入准入、逻辑模型迭代（Step）、模型流、工具调用、结果回送、停止、错误、重试、取消和事件。只读取解释这些机制所需的 Session、Inbox、Execution、上下文（Context）类型和测试，不展开模型服务协议、工具生态、上下文压缩（Compaction）算法、会话存储投影、插件、用户界面（UI）或接入协议。

## 实际阅读记录

除特别标注外，以下永久链接均使用主要版本 `ba9db8e…`。

| 文件或文档 | 阅读范围 | 证据类型 | 事实 |
| --- | --- | --- | --- |
| [`README.md`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/README.md)、[`LICENSE`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE) | 仓库身份与许可证部分 | 文档事实 | 仓库身份与许可证 |
| [`packages/ai/src/text.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/text.ts) | 219–410 | 源码事实 | 通用 Loop 输入、流式 Step、工具执行、继续与停止 |
| [`packages/ai/src/loop.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/loop.ts) | 20–98、156–258 | 源码事实 | 待处理调用、下一请求消息、Usage 汇总与收集结果 |
| [`packages/ai/src/tool-runtime.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/tool-runtime.ts) | 1–113 | 源码事实 | 工具查找、参数和结果校验、错误结果、并发与结果顺序 |
| [`packages/ai/test/loop.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/test/loop.test.ts) | 38–222、225–367 | 源码事实 | 消息回送、错误、停止和输出上限测试 |
| [`packages/core/src/session/runner/index.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/index.ts) | 12–63 | 源码事实 | drain 契约、Position、DrainResult、RunError |
| [`runner/llm.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts) | 44–237、248–427、429–516 | 源码事实 | 持久化 Session 主 Loop、逻辑 Step、实际请求重试、恢复与清理 |
| [`runner/step.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/step.ts) | 32–178、180–400、420–477 | 源码事实 | 单次模型请求、工具 fiber、错误、取消与工具结算 |
| [`runner/publish-stream-event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/publish-stream-event.ts) | 94–180、451–644 | 源码事实 | 流事件持久化、顺序、继续条件和重复事件防护 |
| [`runner/retry.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/retry.ts)、[`model-retry.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/model-retry.ts) | retry 15–76；model-retry 6–90 | 源码事实 | 重试决策、事件、退避和上限 |
| [`session/execution.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution.ts)、[`session/run-coordinator.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts) | execution 20–237；run-coordinator 7–72、77–207 | 源码事实 | Execution 生命周期、claim、串行执行、取消和空闲等待 |
| Session Schema：[`session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session.ts)、[`session-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-message.ts)、[`session-inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-inbox.ts)、[`session-event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-event.ts) | session 19–63；session-message 136–254、300–338；session-inbox 11–22、48–102；session-event 244–264、333–405、484–610 | 源码事实 | Session、消息、输入和事件 Schema |
| [`session/inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/inbox.ts) | 66–78、493–561 | 源码事实 | Reach、Boundary 和输入提升规则 |
| [`session/context.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/context.ts)、[`session/model-request.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/model-request.ts) | context 45–89、242–260；model-request 68–115、390–459 | 源码事实 | Loop 所需快照、模型请求、chunk timeout 和审批拒绝边界 |
| [`session/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts)、[`session/prompt.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/prompt.ts) | session 36–50、145–206、299–314；prompt 25–93 | 源码事实 | prompt、wake、resume、wait 和 interrupt |
| 主要版本测试，均位于 [`packages/core/test`](https://github.com/anomalyco/opencode/tree/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test) | `session-runner.test.ts` 4433–4568、4844–4953、5686–5707、6330–6403、6845–6920、7478–7527；`session-execution.test.ts` 139–270、462–584；`session-runner-retry.test.ts` 45–137 | 源码事实 | Runner、Execution 和重试测试断言 |
| 补充版本测试：[`session-run-coordinator.test.ts`](https://github.com/anomalyco/opencode/blob/01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd/packages/core/test/session-run-coordinator.test.ts)、[`session-step.test.ts`](https://github.com/anomalyco/opencode/blob/01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd/packages/core/test/session-step.test.ts) | run-coordinator 9–63、161–224、283–341、529–663、690–710；step 345–440、500–635 | 源码事实 | 补充版本中的协调与 Step 测试断言 |

## 两层 Loop 与职责边界

### 通用模型—工具 Loop

`ai.loop` 接收模型、提示词和消息（prompt/messages）、工具及可选停止条件 `until`，输出事件流（StreamEvent）。它反复执行“模型迭代 → 客户端工具 → 把模型助手（assistant）与工具结果（tool）消息追加到下一请求”，在没有客户端调用、达到输出长度上限或 `until` 成立时结束（[`text.ts` 219–269](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/text.ts#L219-L269)；[`text.ts` 364–408](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/text.ts#L364-L408)）。它不负责会话、输入队列、跨进程执行所有权记录或进程恢复。

### 持久化 Session Agent Loop

产品主执行路径不是简单调用上述 `ai.loop`，而是由 `SessionRunnerLLM.drain` 协调模型流、工具异步任务、会话历史和事件。`SessionRunner.drain` 输入会话标识（sessionID）、可选 Position、输入提升范围、中断原因与停止回调；结果为 Complete、Moved 或 Reloaded，错误为 RunError 联合类型（[`runner/index.ts` 12–60](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/index.ts#L12-L60)）。

前者提供最小模型—工具循环概念，后者说明真实编码 Agent 还需要输入准入、状态持久化、执行所有权、取消和恢复。不能把后者的所有产品机制纳入最小 Loop。

| 能力 | 职责分界 |
| --- | --- |
| Loop / Runner | 决定输入提升、Step 推进、工具结算、续跑、停止、重试和恢复交界。 |
| Model | AI.Service.stream 和 SessionModelRequest 提供模型请求与流；具体传输不属于通用 Loop。 |
| Tools | 通用工具运行时负责查找、校验和执行；持久化 Runner 还协调工具异步任务、权限拒绝与事件。 |
| Session / Context | SessionContext.select/load 提供 Session、Agent、Model、历史、指令和 Tool 快照；历史投影和存储不等于 Loop。 |
| Execution / Runtime | Coordinator 管理每个 Session 的串行执行、唤醒合并、取消和静止等待；跨进程执行所有权记录支持进程恢复。 |

## 领域模型

| 概念 | 持有者、生命周期与关系 |
| --- | --- |
| Session | 持久身份，包含可选父 Session/fork、Agent、Model、累计 cost/tokens、最近 Execution outcome 和时间；是执行串行化与历史归属的键。 |
| Inbox Item / Boundary | 工作项为 User、Synthetic、Compaction、Move；steer 在下次模型调用前进入，queue 等当前工作结束。Boundary 决定 Control、Promote、Parked、Empty。 |
| Execution | 进程内一段持续处理工作的繁忙期间。一个 Session 同时只有一个执行 fiber；重复 resume 加入现有执行，wake 在执行期间合并，不同 Session 可并行。 |
| Turn | 由 durable Idle 消息划界：自上一个 Idle 以来的所有 Step 属于同一 Turn，包括执行期间 steer 的 prompt；shutdown 不写 Idle，重启后继续同一 Turn。 |
| Position | Fresh、Continue(step)、BetweenTurns 表达 drain 从哪里继续，同时影响 Step 计数和 Inbox 可达范围。 |
| Logical Step / Physical Attempt | `Logical Step` 是一次逻辑模型迭代，`Physical Attempt` 是一次实际模型请求。runStep 在请求重试循环外创建 assistantMessageID，模型重试不必消耗逻辑 Step 配额；每次请求尝试都可重新加载 Context。 |
| Assistant / Tool | Assistant 保存 Agent、Model、内容、finish、error、retry、用量和时间。Tool 状态为 streaming → running → completed/error。 |
| Context / ModelRequest | 每次准备提供 Session、Agent、Model、指令、历史和 Tool 快照；SessionModelRequest 生成 LLMRequest、流选项、重试 hook 和工具执行器。 |

## 执行流程

### 方案总览：通用闭环与持久化执行器采用不同实现路径

OpenCode 有两条不能混写的技术链。通用 `ai.loop` 在内存消息列表上运行，证明最小模型—工具闭环不需要 Session；产品主路径的 `SessionRunnerLLM.drain` 则从持久化 Inbox、Session 历史和执行所有权出发，在每次请求后重新加载上下文。后者把输入准入、模型迭代、工具结算和进程恢复组织成可持续 drain 的执行器。

通用 Loop 的闭环是：

```text
prompt / messages + tools + until
  → 发起一次模型 Step
  → 收集需要客户端执行的 pendingCalls
  → 执行工具并按调用关联结果
  → assistant 与 tool 消息组成 nextRequest
  → 无客户端调用、length、until 或专用回答工具成功：finish
  → 否则用 nextRequest 进入下一 Step
```

持久化 Session Runner 的完整链路是：

```text
Session.prompt
  → 输入写入 Inbox，execution.wake
  → Coordinator 创建或合并 Session 执行
  → 持久化 claim 与 Execution.Started
  → drain 修复遗留状态，按 Position / Boundary 提升输入
  → SessionContext.select/load 捕获请求所需快照
  → Logical Step 内执行一个或多个 Physical Attempt
  → 持久化模型流事件，本地工具启动独立 fiber
  → 读完模型响应并等待工具结算
  → 重新加载历史投影，计算 needsContinuation
  → 继续下一 Step，或处理下一项可提升输入
  → 发布执行终态、释放 claim、唤醒空闲等待者
```

通用 Loop 由调用方提供消息并接收事件；持久化 Runner 则由 Session 历史决定下一请求。二者都必须在继续前结算本地工具，但只有后者需要处理输入提升、持久事实、执行所有权和重启后续跑。

### 闭环如何推进

1. **输入与执行所有权。** `Session.prompt` 准备输入并写入 Inbox，然后唤醒执行（execution.wake）；`resume=false` 可只登记不启动。resume 启动或加入执行，wait 等待空闲，interrupt 请求中断。Coordinator 创建执行 fiber，SessionExecution 在同一事务中记录持久化执行所有权（durable claim）与 Execution.Started，终态再发布 succeeded/failed/interrupted。
2. **恢复与输入提升。** Drain 先结算上次进程遗留的上下文压缩或工具状态，再循环检查 Inbox、准备 Context 并提升允许的输入。Fresh 无合格工作可直接 Complete；Continue 只接受运行中调整输入或控制输入，排队提示保持等待。这一步决定哪些输入属于当前工作，而不是把所有 Inbox 内容立即拼入请求。
3. **逻辑 Step 与实际请求。** 每次逻辑模型迭代可包含多次实际请求尝试。达到 agent.steps 时，请求保留工具定义，但设置 toolChoice=none 并追加最大 Step 提示，要求模型收尾（[`llm.ts` 248–297](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts#L248-L297)）。模型重试因此不必消耗新的逻辑 Step 配额。
4. **模型流与工具并行。** SessionStep.attempt 调用模型流并顺序消费、持久化模型服务事件。本地工具调用在 Tool.Called 后启动独立 fiber；模型服务自己执行的工具只记录结果。工具可与模型响应流及其他工具并行，但下一模型 Step 前必须读完模型响应流并等待工具结算。
5. **事实回送与继续判断。** Assistant/Tool 事件持久化后，Context 从历史投影重新加载下一请求。测试中的第二请求消息角色为 user → assistant → tool。needsContinuation 根据客户端工具调用、结束 Turn 专用工具和 toolChoice 计算；无继续且无可提升工作时 drain 完成，Coordinator 释放所有权并唤醒等待者。

### 策略放置与方案取舍

通用工具运行时负责查找、参数与结果校验以及错误结果，但并发数不设上限；持久化 Runner 另外实现分类重试、退避、连续截断的有界续写、Step 配额、权限拒绝、协作取消宽限和恢复预算。临时增量事件用于即时观察，完整内容边界与终态成为持久事实；事件只保证每个来源自身顺序，不用跨来源事件先后推导工具与模型的逻辑关系。

以下是从上述源码结构得到的调研分析，不是 OpenCode 官方设计声明：两层结构同时提供了可独立理解的最小闭环和可恢复的持久执行器，避免把部署能力误当成通用 Loop 前提；代价是产品主路径明显更复杂，需要 Effect、Schema、事件发布、历史投影和事务共同维持语义。通用 Loop 的停止与截断策略也不能代替 Runner 的策略。持久 claim 和恢复预算提高了长时运行的可控性，但不能据此承诺所有崩溃窗口或工具副作用恰好一次。

## 控制语义

| 主题 | 源码事实 |
| --- | --- |
| 通用 Loop 停止 | 无待执行客户端调用、输出长度达到上限（length）、until=true 或结构化回答工具成功时停止。长度达到上限时不执行该 Step 的工具，测试确认没有工具结果。 |
| Runner 输出截断 | 与通用 Loop 不同，Runner 会结算未完成工具，并在连续长度截断时尝试继续；最近三条 Assistant 都为 length 后以 output-limit 失败，即最多两次自动续写（continuation）（[`llm.ts` 383–413](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts#L383-L413)）。 |
| 工具结果 | 通用工具运行时将未知工具、缺少 execute 和 Tool.Error 转为模型可见错误结果；测试还确认输出结构（schema）错误成为错误结果，无法解析的工具 JSON 参数也回送错误。结果按调用顺序排列。 |
| 权限与缺陷 | 持久化 Runner 区分普通工具失败、权限或问题拒绝、缺陷和中断；拒绝会停止同批其他工具，不等待它们自然结束。取消和权限拒绝不应伪装成普通工具输出。 |
| 模型服务错误 | AIError 转成 SessionError 和 Step.Failed；不可重试错误直接终态化。未知结束原因、内容过滤（content-filter）、未完成工具结果有显式结算路径。 |
| 重试 | 由错误类型、已有输出和恢复分类决定；等待前发布 RetryScheduled，退避可取消。通用预算为 10 次、2 秒指数退避、单间隔上限 10 秒并加随机抖动（jitter）；模型服务返回的重试等待建议（retry-after）最高 15 分钟，Timeout 最多三次，特定 unreachable 另有最长一小时预算。数值均为项目特定策略。 |
| 定向恢复 | 上下文溢出、续写被拒绝和签名错误各有一次定向恢复机会，均有开关防止无限自恢复。未展开完整恢复算法。 |
| 取消与静止 | interrupt 返回表示中断已接受，不表示清理完成；awaitIdle 才等待收尾器（finalizer）和结算钩子（settled hook）。当前待处理唤醒被清除，清理期间的新唤醒可启动后续执行（[`run-coordinator.ts` 155–184](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts#L155-L184)）。 |
| 工具停止 | 用户停止时，协作取消的工具先收到取消，其余立即中断；等待协作结算最多 5 秒，再强制中断。重试退避中取消不会启动下一次实际模型请求。5 秒不是全局超时。 |
| claim 与恢复 | 用户取消和权限拒绝释放持久化执行所有权记录；shutdown 保留该记录和 running Job 供重启继续。恢复预算耗尽会终态化，不会无限地崩溃后重启。 |
| 超时 | 本次只确认 WebSocket 传输的 model.chunkTimeout 和传输 Timeout 重试预算，未读到整个 Turn/Execution 的统一实际时间截止点。 |
| 事件与顺序 | Execution、Step、Tool、Retry 有生命周期事件；文本和推理增量（delta）与 Tool.Progress 为临时事件，完整内容边界和终态为持久事实。并发发布只保证每个来源自身顺序，不承诺模型服务与工具之间的全局顺序。 |
| 执行并发 | 同一 Session 的 resume 合并，不同 Session 可并行；唤醒在活动 drain 中合并。同步自唤醒通过 yieldNow 先让出执行再调度，避免递归栈随执行次数增长。 |

## 候选功能需求：调研推断

以下分类仍需跨来源复核，不是 OpenCode 官方需求清单，也不是本项目设计。

| 初步分类 | 候选需求 | 依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 接收模型输入和可用工具，执行一次或多次模型 Step，返回最终消息或终态。 | 通用 ai.loop 提供不含 Session 的最小输入、事件流和 finish。 |
| 最小必需候选 | 区分客户端工具与 Provider 已执行工具，只执行前者，并把 assistant/tool 结果完整回送。 | pendingCalls 过滤 providerExecuted，nextRequest 追加 assistant 和 tool 消息。 |
| 最小必需候选 | 每个已接受调用有且仅有一个成功或失败结算；错误不能静默丢失。 | 通用结果关联和 Publisher 的重复、缺失、未完成 input 防护。 |
| 最小必需候选 | 明确正常停止、显式停止、输出限制和错误终止条件。 | 两层 Loop 都显式计算继续条件。具体 length 策略可不同。 |
| 最小必需候选 | 工具错误与系统/控制错误分型；普通工具失败可成为模型输入，取消和权限拒绝不能伪装成普通成功输出。 | 通用 error result 与 Runner 的独立拒绝、取消通道。 |
| 最小必需候选 | 若支持取消，区分已接受与已清理，并结算模型流、工具和等待者。 | Coordinator 与 Step 的两阶段语义。 |
| 最小必需候选 | 并发时按调用 ID 关联结果，不依赖完成顺序或跨来源全局事件顺序。 | 工具结果按调用顺序，Session 只承诺 per-source 顺序。 |
| 条件可选 | 流式增量与进度事件；交互式 Agent 需要，一次性批处理不是最小前提。 | ephemeral delta 与 durable 完整边界可分离，不要求照搬协议。 |
| 条件可选 | Step 配额或 until；不能信任模型及时停止时需要额外预算。 | agent.steps 的提示和 toolChoice=none 是 OpenCode 特定策略。 |
| 条件可选 | 模型重试按错误和输出状态分类，等待可取消；具体次数、退避和上限另行配置。 | Runner retry 与 model-retry。 |
| 条件可选 | 同 Session 串行、跨 Session 并发、resume 加入和 wake 合并。 | 多输入或长运行场景需要，单次独立 Loop 不必内置 Coordinator。 |
| 条件可选 | 持久化输入队列、执行所有权记录、重启恢复和恢复预算。 | 通用 ai.loop 没有这些也能成立。 |
| 条件可选 | 性能与成本观察，包括 Step usage、cost 和 first-output 时间。 | 字段存在不代表性能保证，阈值需要场景。 |
| 不纳入最小 Loop | Compaction 算法、Location move、具体权限规则、Provider 协议、结构化 answer tool、特殊结束 Turn 工具和工具生态。 | 只记录直接交界，不在本专题设计相邻能力。 |

## 候选非功能需求：调研推断

| 初步分类 | 候选需求 | 依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 可用 Mock 模型、故障注入和虚拟时钟确定性测试停止、错误、取消与重试。 | TestLLM、Deferred gate、Effect TestClock 的测试静态证据，未运行。 |
| 最小必需候选 | 状态和事件顺序可解释；跨来源只承诺必要的顺序，结果关联不依赖事件碰巧先后。 | Publisher 的 per-source 顺序和 ID/ordinal 折叠。 |
| 最小必需候选 | 取消接受、执行终态和静止等待有不同语义；finalizer 不得被重复 settle。 | Coordinator 的 interrupt、awaitIdle 和 settle 路径。 |
| 最小必需候选 | 工具失败、Provider 失败、权限拒绝和内部缺陷需要隔离，不得统一吞成同一错误文本。 | 两层错误分型和显式终态。 |
| 条件可选 | 实时事件与可恢复事实可以分离；是否持久化 delta 取决于接入和恢复需求。 | ephemeral/durable 事件分界。 |
| 条件可选 | 有界并发、背压和资源配额需要按工具成本与环境决定，不能照搬 concurrency=unbounded。 | 通用工具批次选择 unbounded，本次无高负载验证。 |
| 条件可选 | 长运行需要 wake 合并、避免递归栈增长和恢复预算，防止同步自唤醒或 crash-loop 失控。 | trampoline 与执行恢复测试。 |

## OpenCode 特定机制与证据缺口

- Effect 服务容器、事件库、Schema 库和数据库事务方式不是领域需求本身。
- agent.steps 的最终提示、连续 length 的两次 continuation、重试数值、结构化 answer tool、特殊结束 Turn 工具、WebSocket chunk timeout 和 Provider native replay 都属于特定策略。
- 未构建、未运行测试、未调用模型，也未测量性能、延迟、资源占用、背压或取消时延；其中 `it.live` 同样未运行。
- dev 在取证期间前进。主要结论固定在 `ba9db8e…`，两个补充测试固定在 `01c3c3f…`；后续 `d9c34f2…` 未通读。
- 本地 sparse clone 状态不适合作为完整阅读快照，主要正文通过相同 SHA 的 Contents API 复核；这不妨碍固定版本源码取证，但构成本地取证方式的限制。
- 未读完整 Provider transport、Tool 实现、SessionRestart、Compaction、Session 存储投影算法、插件、UI 和接入协议。因此“未发现全 Turn 超时”等只限本次范围。
- 已读 claim、终态和部分恢复测试，但未阅读 `session/execution/restart.ts` 的完整算法，不能给出所有崩溃窗口、重复执行或 副作用恰好只执行一次（exactly-once） 保证。
- 源码能证明顺序约束、wake 合并和工具 fiber 组织方式，不能证明高负载下队列大小、内存、事件延迟或工具失控时的整体稳定性。
