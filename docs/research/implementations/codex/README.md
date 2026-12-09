# Codex：Agent Loop 源码调研

## 基本信息

- source_id：codex
- 项目：OpenAI Codex
- 仓库：[openai/codex](https://github.com/openai/codex)
- 许可证：Apache License 2.0，见 [`LICENSE`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/LICENSE#L1-L3)
- commit SHA：`bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`
- 调研日期：2026-12-04 至 2026-12-05
- 关联计划：[`AGENT-001`](../../../topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/00-research-plan.md)
- 状态：已完成普通对话 Loop 的源码阅读，未运行构建或测试

本地 `external/codex` 是同一 commit 的稀疏浅克隆，远程地址、HEAD 和干净工作区已核对。主流程、StepContext、重试、工具结果、取消、终态和相关测试断言已在主会话抽查。下文提到测试时指阅读测试源码，不表示本次执行通过。

## 术语与阅读约定

`Turn` 指一次输入准入后的工作单元，`Step` 或 `SamplingRequest` 指一次模型采样请求。`Provider` 指模型服务提供方，pending input 指待处理输入，hook 指扩展钩子，EOF 指响应流提前结束，SSE 指服务器发送事件。其他源码名在首次出现处说明用途，不表示其他项目的同名概念具有相同边界。

## 研究范围

只研究普通对话的输入准入、Turn 内采样循环、模型流、工具调用与结果回送，以及直接相关的停止、错误、重试、取消和事件。Regular/Review/Compact 中只区分普通对话、审查和压缩三种任务类型，不展开后两者算法；不研究模型上下文协议（MCP）、具体工具生态、审批用户界面（UI）、认证、模型服务内部实现、多 Agent、会话存储、压缩算法或完整产品。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 事实 |
| --- | --- | --- | --- |
| [`NOTICE`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/NOTICE)、[`LICENSE`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/LICENSE) | 项目身份与许可证部分 | 文档事实 | 项目身份与许可证 |
| [`tasks/regular.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/regular.rs) | 29–182 | 源码事实 | Regular Task 与 Turn 外层生命周期 |
| [`tasks/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs) | 201–569、673–731、827–1160、1240–1417 | 源码事实 | 任务登记、收尾、取消和清理 |
| [`session/turn.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs) | 214–1081、2115–2350、3131–4115 | 源码事实 | Turn 主循环、采样请求、模型流与工具推进 |
| [`session/turn_input.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn_input.rs)、[`session/submission.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/submission.rs)、[`session/handlers.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/handlers.rs) | turn_input 1–260、300–440、505–640；submission 14–75；handlers 715–874 | 源码事实 | 输入准入和命令分发 |
| [`session/session.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/session.rs)、[`state/turn.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/state/turn.rs) | session 74–131；state/turn 38–143 | 源码事实 | Session、ActiveTurn 和 RunningTask 所有权 |
| [`session/turn_context.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn_context.rs)、[`session/step_context.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/step_context.rs) | turn_context 377–444；step_context 28–78 | 源码事实 | Turn 与单次采样上下文 |
| [`state/session.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/state/session.rs)、[`state/service.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/state/service.rs)、[`session/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/mod.rs) | state/session 74–128；state/service 53–111；session/mod 475–494、623、801–802、1253–1385、2854–2903、3121–3207、4340–4377 | 源码事实 | 历史、服务、队列与事件路径 |
| [`codex_thread.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/codex_thread.rs) | 240–267、331–361、1182–1200 | 源码事实 | Thread 命令和事件边界 |
| [`client_common.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/client_common.rs)、[`client.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/client.rs)、[`codex-api/common.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/codex-api/src/common.rs) | client_common 23–48、154–253；client 381–410、835–852、2907–2967；codex-api/common 199–256 | 源码事实 | Prompt、Turn 级客户端和 ResponseEvent |
| [`stream_events_utils.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs)、[`tools/parallel.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs) | stream_events_utils 238–251、355–512；parallel 54–198、201–486、494–543 | 源码事实 | 工具识别、并发、错误结果与取消 |
| [`responses_retry.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/responses_retry.rs)、[`rollout_budget/work_gate.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/rollout_budget/work_gate.rs)、[`codex-api/sse/responses.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/codex-api/src/sse/responses.rs) | responses_retry 25–203；work_gate 12–117；sse/responses 605–648 | 源码事实 | 重试、预算停止与流空闲超时 |
| [`protocol/turn_input.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/turn_input.rs)、[`protocol/models.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models.rs)、[`protocol/protocol.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/protocol.rs)、[`protocol/error.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/error.rs) | turn_input 28–38、256–268、329–413；models 1139–1330；protocol 697–721、1535–1542、1603–1619、2491–2544、4763–4797；error 96–180 | 源码事实 | 输入、ResponseItem、事件和错误类型 |
| 直接相关测试，均位于 [`core/tests/suite`](https://github.com/openai/codex/tree/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite) | `abort_tasks.rs` 46–89、653–745；`tool_parallelism.rs` 116–173、216–291、294–425；`stream_no_completed.rs` 26–174；`stream_error_allows_next_turn.rs` 112–138；`turn_input_submission.rs` 1700–1864；`turn_state.rs` 23–89 | 源码事实 | 取消、工具并发、流错误、输入和状态测试断言 |

## 定义与职责边界

Codex 没有独立、公开、通用的 `AgentLoop` 类型。普通对话的实际执行链是：

```text
CodexThread / SessionIo
  → TurnInput 准入
  → Session::spawn_task(RegularTask)
  → RegularTask::run_turns
  → Session::run_turn
  → run_sampling_request
  → try_run_sampling_request
```

`run_turn` 的注释给出基本闭环：采样得到函数调用或助手消息；函数调用执行后，结果在下一次采样回送；只有助手消息时记录历史并结束 Turn（[`session/turn.rs` 214–235](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L214-L235)）。实际状态机还处理待处理输入、停止钩子、预算、压缩、取消和多种错误，不能只保留这三条规则。

| 能力 | 职责分界 |
| --- | --- |
| Loop | 决定下一次采样、工具结果或新输入后的续跑、停止、请求重试、取消和收尾。 |
| Model / Provider | 把 Prompt 转成传输请求并产出 ResponseEvent 流；Prompt 包含历史输入、工具声明、基础指令和可选输出结构（schema）。 |
| Tools | ToolRouter 识别模型调用，ToolCallRuntime 负责准入、并发、取消和执行；Loop 把结果纳入后续采样。 |
| Session / Context | Session 持有跨 Turn 的 ContextManager 历史和服务；每次采样捕获历史快照及 StepContext。存储和上下文算法不等于 Loop。 |
| 接入边界 | CodexThread 持有 Session 和 SessionIo，提交命令、读取事件，不是模型—工具循环本身。 |

当前 `run_turn` 只在本 Crate 内可见，并直接消费 Codex 的配置、Responses API、MCP 等具体类型。它适合研究控制流，不能直接当作可抽取的通用 Loop API。

## 领域模型

| 概念 | 持有者、生命周期与关系 |
| --- | --- |
| Thread / Session | 以 thread_id 标识，持有跨 Turn 历史、服务、输入队列和 active_turn；普通路径下一个 Session 同时最多一个正在运行的任务。 |
| Submission / TurnInput | Submission 携带 ID、操作、追踪信息和来源关系。准入结果包括 Started、Steered、Accepted 和 NotSubmitted；接受只表示进入处理，不等待上下文更新、持久化或采样完成（[`protocol/turn_input.rs` 329–355](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/turn_input.rs#L329-L355)）。 |
| SessionTask / RunningTask | Session 拥有的后台工作抽象及其实例；RunningTask 持有任务、取消令牌、Tokio 任务句柄和 TurnContext。Regular、Review、Compact 是不同 TaskKind。 |
| Turn / ActiveTurn / TurnContext | Turn 是一次准入后的工作单元，不等于一次模型请求。ActiveTurn 持有 RunningTask、收尾状态和 TurnState；TurnContext 以 sub_id 标识，保存 Turn 配置、元数据和终止错误。 |
| Step / StepContext | StepContext 是一次模型采样请求（即一次实际模型请求）的快照，包含当次设置、工具路由、环境、扩展数据和抢占取消令牌；一个 Turn 可有多个 Step（[`session/step_context.rs` 36–78](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/step_context.rs#L36-L78)）。 |
| ModelClientSession | Turn 级模型客户端，在同一 Turn 的多个请求及重试间复用连接状态；每个 Turn 新建，不能跨 Turn 重放。 |
| ResponseItem | 历史和模型输入输出共用条目，包括 Message、FunctionCall、FunctionCallOutput、CustomToolCall/Output；调用与输出通过 call_id 对应。 |
| Event | `Event { id, msg }` 以 submission/turn ID 关联。终止词汇包括 TurnStarted、TurnComplete、TurnAborted；Complete 可携带最终消息、错误和耗时。 |

普通 Loop 阅读范围内没有另造独立 Run 实体的必要；实际层级是 Thread/Session → Turn → Step/SamplingRequest → ResponseItem/Event。这里是源码结构描述，不是跨项目统一命名结论。

## 执行流程

### 方案总览：Session 内的任务化 Turn 与采样循环

Codex 把 Loop 嵌在 Session 的任务生命周期中，而不是提供独立的通用 Loop 对象。Session 持有跨 Turn 历史、输入队列和当前活动任务；`RegularTask` 代表普通对话工作；`run_turn` 决定采样、工具和后续输入如何推进；单次 `SamplingRequest` 处理模型流及其内部重试。输入准入、执行和终态观察因此是三个不同阶段，提交成功并不等于工作完成。

```text
Submission / StartOrSteer
  → Session 准入：启动 RegularTask，或 steer 当前 Turn
  → 登记 ActiveTurn、取消令牌和 pending input
  → run_turn 捕获 TurnContext、StepContext 和历史快照
  → 构造 Prompt，经 Turn 级 ModelClientSession 发起采样
  → 消费 ResponseEvent，识别助手输出与工具调用
  → 工具 future 可提前启动，响应结束后统一 drain
  → 工具结果写入 Session 历史
  → 有工具后续或 pending input：再次采样
  → 无后续工作、失败或取消：on_task_finished 统一收尾
  → 发布终态、清理 ActiveTurn，必要时启动 pending work
```

这一结构以 Session 历史连接多次采样。每次新采样从历史形成输入，工具结果必须先进入历史，才会影响后续请求；工具完成事件和模型可见结果顺序由不同机制处理。重试留在单次采样请求内部，不会把一次用户输入重新准入为另一项工作。

### 闭环如何推进

1. **输入准入与任务建立。** 输入经 Submission 队列进入 Session。StartOrSteer 在空闲时启动 RegularTask，有活动 Regular Turn 时尝试 steer；另有 StartIfIdle 和带预期 Turn ID 的 Steer。`start_task` 创建 cancellation token，登记 ActiveTurn 和 pending input，再启动后台 Tokio 任务；活动 slot 的重复登记会被拒绝。
2. **捕获本次采样条件。** `run_turn` 记录输入和上下文更新，捕获 StepContext，再复制当前历史形成 SamplingInput（[`session/turn.rs` 553–671](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L553-L671)）。TurnContext 保存工作级配置和终止错误，StepContext 保存一次采样的环境，两者承担不同生命周期。
3. **模型流与工具识别。** `run_sampling_request` 构造 Prompt，复用 Turn 级 ModelClientSession，调用 `try_run_sampling_request`。OutputItemDone 到达后，ToolRouter 识别调用；Loop 记录调用、创建 tool future，并标记需要后续采样。工具可在整个响应 Completed 前开始执行。
4. **结果回送与续跑。** 工具 future 进入 FuturesOrdered，响应流结束后统一 drain，把结果记录到历史（[`session/turn.rs` 4082–4094](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L4082-L4094)）。有工具后续或 pending input 时继续采样；没有后续工作时进入停止路径。提前启动工具没有跳过下一采样前的结果结算。
5. **统一收尾。** `on_task_finished` 统一处理错误、指标、终态事件和活动 Turn 清理，并可能启动 pending work。普通失败可以写入 terminal_error 后发出带错误的 TurnComplete，取消则走 TurnAborted；两条路径都不能留下陈旧的活动任务。

### 策略放置与方案取舍

采样层内置错误分类、有界重试、退避和响应流空闲超时；工具层用读写锁区分可并行与独占调用，并把非 fatal 工具错误转成带调用 ID 的失败输出；任务层负责分层取消、等待、强制中止 Tokio 任务句柄和清理。工作预算、停止钩子和 pending input 也参与续跑判断，所以真实停止条件不只是“响应里没有工具调用”。

以下是从上述源码结构得到的调研分析，不是 Codex 官方设计声明：任务、Turn 和采样分层让输入准入、请求重试、工具执行和终态清理各有明确归属，适合与持久会话及后台任务协同；代价是普通 Loop 直接消费 Codex 配置、Responses API 和具体工具系统类型，控制流可研究，但不能作为低耦合的通用 Loop 直接抽出。较多产品机制也使“最小闭环”和“完整任务执行器”必须分开分析。

## 控制语义

| 主题 | 源码事实 |
| --- | --- |
| 正常停止 | 没有工具后续、pending input 或其他强制续跑原因时完成。实际停止还受 work budget 和 stop hook 等机制影响。 |
| 提前 EOF | 响应流在 response.completed 前关闭会转成显式 Stream 错误，不作为正常完成。测试源码用提前关闭后接完整响应验证再次请求。 |
| 工具并发 | 可并行工具取读锁，不可并行工具取写锁；不是所有工具无条件并行（[`tools/parallel.rs` 333–360](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L333-L360)）。 |
| 工具错误 | 非 fatal 工具错误转换为带 success=false 的 FunctionCallOutput/CustomToolCallOutput；fatal 错误向 Turn 传播。中止也可形成与 call_id 对应的输出。 |
| 重试 | 位于单次 Step 的采样请求层。首次使用捕获输入，后续尝试重新捕获历史；stream_max_retries 限制普通流重试。终止错误直接返回，可重试错误经过分类、退避和 服务端重试建议，等待时仍响应 preempt/cancel（[`session/turn.rs` 2180–2348](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L2180-L2348)）。 |
| 取消 | Turn、Task、Tool 通过 CancellationToken 分层传播。任务先合作取消，等待 100 毫秒，仍未结束则 abort Tokio handle，再执行自定义 cleanup 和终态处理（[`tasks/mod.rs` 1240–1416](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs#L1240-L1416)）。100 毫秒 是 Codex 特定取值。 |
| 外部资源 | Op::Interrupt 的协议注释明确不终止 background terminal processes；另有 CleanBackgroundTerminals。Turn 取消不等于外部进程全部清理。 |
| 失败终态 | 普通失败不总是 TurnAborted。影响 Turn 状态的 Error 可写入 terminal_error，随后发出带同一错误的 TurnComplete 并释放 Session；相关测试还规定下一 Turn 可继续。 |
| 超时 | 已核对的传输层机制是等待下一个 SSE 事件的 空闲超时，不是整个 Turn 的总 wall-clock deadline。本次未确认统一 Turn 总时限。 |
| 队列 | submission channel 有界，容量 512；event channel 无界。不能概括为所有队列都有背压。 |

## 候选功能需求：调研推断

以下分类仍需跨来源复核，不是 Codex 官方需求清单，也不是本项目接口设计。

| 初步分类       | 候选需求                                                     | 依据与限定                                                                   |
| ---------- | -------------------------------------------------------- | ----------------------------------------------------------------------- |
| 最小必需候选     | 接受输入并明确准入结果和运行标识；准入成功不等于执行完成。                            | Started/Steered/Accepted/NotSubmitted 与终态事件分离。最小实现可只支持启动或拒绝，steer 不是必需。 |
| 最小必需候选     | 区分跨运行状态、一次用户工作单元和单次模型请求；每次请求使用确定的模型与工具快照。                | Session、TurnContext 和 StepContext 的所有权及捕获流程。统一命名仍待跨来源。                  |
| 最小必需候选     | 从历史和当前输入构造模型请求，处理完整输出或流式增量，并要求完成、显式错误或取消之一。              | Prompt、ResponseEvent 和提前 EOF 错误。                                        |
| 最小必需候选     | 识别工具调用，保存 call ID 与参数，分发执行，把成功、失败或中止结果与同一 call ID 关联并回送。 | ToolRouter、ToolCallRuntime 和 ResponseItem。                              |
| 最小必需候选     | 工具调用、助手输出和工具结果进入后续模型可见历史，下一次请求不丢失已完成结果。                  | 工具结果 drain 和下一次历史捕获。持久化强度另论。                                            |
| 最小必需候选     | 有明确停止与终态，终态携带结果或错误并释放活动状态，使 Session 可继续使用。               | TurnComplete/TurnAborted、清理路径和错误后下一 Turn 测试。                            |
| 最小必需候选     | 取消传播到模型、工具和等待点，终态后清理活动状态；外部资源所有权需要另行说明。                  | 分层 token、强制退出路径和 background terminal 的分离语义。                             |
| 最小必需候选     | 区分可重试模型错误、终止模型错误、可回送模型的工具失败、取消和内部 fatal。                 | 采样错误分类及工具 failure_response。                                             |
| 条件可选       | 流式生命周期事件及顺序；采用流式模型契约时需要开始、增量、工具状态和唯一终态。                  | ResponseEvent 与 Event 协议。首版是否必须流式仍待跨来源。                                 |
| 条件可选       | 有界重试按错误类型、次数、退避和 服务端重试建议 执行，等待期间仍可取消。                    | 采样请求重试实现。                                                               |
| 条件可选       | 同 Turn steer/pending input；若支持，必须定义与工具结果、终态和竞态的关系。       | 并发输入状态机。最小 Loop 可排队到下一 Turn。                                            |
| 条件可选       | 工具并行按能力区分并行和独占，并保持结果记录顺序；顺序执行是最小备选。                      | 读写锁和 FuturesOrdered。                                                    |
| 条件可选       | 区分整个 Turn deadline、单请求 timeout、流 空闲超时 和取消宽限期。            | 本案例只直接覆盖后两者中的流 idle 与取消宽限期。                                             |
| 不纳入最小 Loop | 恢复、自动压缩、预算停止、多工作流、Provider 连接状态及具体工具生态。                  | 这些产品机制依赖独立场景和相邻能力研究。                                                    |

## 候选非功能需求：调研推断

| 初步分类   | 候选需求                                                                         | 依据与限定                                       |
| ------ | ---------------------------------------------------------------------------- | ------------------------------------------- |
| 最小必需候选 | Model 和 Tools 可用脚本化响应、可控 stream gate、失败流和阻塞工具替换，以确定性验证多 Step、提前 EOF、工具顺序和取消。 | 测试静态证据，未运行。                                 |
| 最小必需候选 | 启动、steer、完成和取消之间需要原子准入及明确赢家，完成后不得留下陈旧 active task。                           | ActiveTurn 锁、身份检查和并发提交测试。                   |
| 最小必需候选 | 状态迁移可追踪，事件顺序与背压责任分别明确；历史结果顺序不自动决定事件交付语义。                                     | 工具结果 drain、有界 submission 和无界 event channel。 |
| 最小必需候选 | 取消及时性和资源释放可测试，分别覆盖模型等待、工具等待、工具执行、终态发布和外部资源。                                  | 取消实现和测试源码；实际时延未测。                           |
| 最小必需候选 | 日志和事件至少能关联 thread、turn、step/attempt 和 tool call，终态有原因。                       | Turn ID、call ID、task span 和终态字段。            |
| 最小必需候选 | Loop 与 Provider、接入端隔离，避免复制 Codex 对 Responses API、Config 和具体工具系统的直接耦合。        | 这是针对 Codex 结构的反向推断，需结合本项目架构红线。              |
| 条件可选   | 区分内存历史已更新、事实已持久化、事件已交付，并明确终态前是否必须 flush。                                     | send_event 与 flush 路径只提供有限证据，不是强事务保证。       |
| 条件可选   | 可记录首 token、Turn 时长、重试次数、工具耗时和 token usage，不预设未经验证的性能阈值。                      | TurnComplete 和指标字段；本次没有基准数据。                |

## Codex 特定机制与证据缺口

- StartOrSteer、mailbox preempt、同 Turn 重开采样、Regular/Review/Compact、多工作流、stop hooks、Guardian、Plan mode、多 Agent 和记忆机制不能直接列为最小共性。
- Turn 级 sticky-routing/WebSocket 状态、WebSocket→HTTP fallback、Responses 特有 usage accounting、内容过滤重试和 feature-gated 连接重试属于 Provider 或产品策略。
- 固定版本结束后远端分支可能继续前进；本笔记只适用于上述 commit，不代表后续版本逐行核对结果。
- 未执行测试，未测量取消时延、事件顺序、并发竞争、资源释放、性能或成本。
- 已核对 SSE 空闲超时 和取消宽限期，未证明整个产品不存在其他 Turn 级超时机制。
- 未深入所有 ToolRouter 和工具实现，不能断言任何网络故障点都不会重复工具副作用。
- 未展开 ThreadStore/Rollout 实现，不能承诺崩溃恢复、原子性或 exactly-once。
- Review/Compact、其他 Provider 传输、具体工具超时、MCP、审批、配置、多 Agent 和 UI 被有意排除；未覆盖不表示不存在。
