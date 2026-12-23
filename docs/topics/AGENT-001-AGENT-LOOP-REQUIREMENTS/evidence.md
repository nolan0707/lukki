# 取证索引

> 来源笔记写入 `docs/research/`，本文件只登记索引与覆盖情况，不复制来源笔记，不评价方案。覆盖方式与结论边界见 [`../../workflow/evidence.md`](../../workflow/evidence.md)，验收标准见 [`../../rubrics/evidence.md`](../../rubrics/evidence.md)。

## 来源与覆盖

| 来源 | 固定版本或读取日期 | 覆盖方式 | 实际阅读范围 | 未读与排除范围 |
| --- | --- | --- | --- | --- |
| [claude-code](../../../research/implementations/claude-code/README.md) | 公开仓库 `310ef75bcc816862fb61543c309ac7a5ebdb15eb`；官方文档与文章为动态资料，2026-12-04 至 2026-12-05 读取 | 固定版本路径核对（未找到 Loop 实现），加官方文档与文章定向选读 | 固定提交的完整路径清单；`mods/README.md` 与目录定位；官方 SDK/headless/hooks/interactive-mode 等文档中与 Loop、工具权限、输入中断、会话恢复直接相关的公开行为；两篇官方工程文章的指定段落 | 未取得 Loop 源码实现；其余产品文档、示例实现与 mod 实现只做目录定位；未运行产品、SDK 或模型 |
| [codex](../../../research/implementations/codex/README.md) | `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 固定版本路径核对，直接相关文件定向选读 | `codex-rs/core/src/` 的会话、任务、采样请求、工具路由、取消与清理相关文件及测试断言；`tools/parallel.rs`；`protocol/turn_input.rs` | 未读全部工具实现、ThreadStore/Rollout、Review/Compact、MCP、审批与 UI、其他 Provider 传输；测试只作静态阅读，未执行 |
| [deepseek-harness](../../../research/implementations/deepseek-harness/agent-loop.md) | `841f76d3c51966375ebed9b25512ebce4ac02079` | 固定版本路径核对，直接相关文件定向选读 | `packages/core/agent-loop/` 全部实现与测试；`core/agent`、`core/session`、`core/tools` 与 LLM 的直接交界；`agent-loop/README.md` 与架构文档的 Loop 说明 | Cordis 扩展容器内部、Session 存储与投影算法、SystemPrompt、Provider 适配器、多 Agent、Workflow 与接入协议；测试未执行 |
| [opencode](../../../research/implementations/opencode/README.md) | 主版本 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充测试版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd`；2026-12-04 至 2026-12-05 读取 | 固定版本路径核对，直接相关文件定向选读 | `packages/ai/src/{text,loop,tool-runtime}.ts` 与 `loop.test.ts`；`packages/core/src/session/runner/`、`run-coordinator.ts`、执行类型与相关测试；Session 存储投影只读交界 | 完整 Provider transport、工具实现、SessionRestart 算法、Compaction、插件、UI、接入协议；后续 `d9c34f2…` 未通读；测试未执行 |
| [pi-agent](../../../research/implementations/pi-agent/README.md) | `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 固定版本路径核对，直接相关文件定向选读 | `packages/agent/src/{index,agent-loop,agent,stream-fn,types}.ts` 与 `agent-loop.test.ts`、`agent.test.ts` 的相关断言；`packages/ai` 的 Loop 直接类型与事件流 | MCP、codemode、coding-agent、TUI、具体模型服务、Session/Durable、扩展系统与工具生态；测试未执行 |

各笔记的“候选需求：调研推断”与“特定机制与证据缺口”小节保留在来源笔记中，本索引只登记来源事实。五份 Loop 笔记为旧研究计划遗留，2026-12-23 已按 v5 把指向旧研究计划的链接改为指向 `direction.md`，正文事实与范围未改写。

## 事实条目与证据定位

| 编号 | 事实 | 类型 | 来源与证据定位 |
| --- | --- | --- | --- |
| E1 | 官方文章把 Agent 定义为 LLM 动态指导自身过程和工具使用的系统，并以“模型行动—工具或环境反馈—模型再评估”的循环描述基本过程，最大迭代次数列为常见停止条件 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“基本 Loop 与停止条件” |
| E2 | `ResultMessage` 标志一次 Loop 结果，少量系统事件仍可能在其后到达；公开结果子类型有 success、error_max_turns、error_max_budget_usd、error_during_execution 与结构化输出重试上限 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“公开 Loop 与控制流” |
| E3 | 同一模型响应中的工具只读并发、修改状态顺序执行，自定义工具默认顺序；未知工具与参数校验失败在执行前形成 `tool_use_error` | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“工具与权限交界” |
| E4 | `PostToolBatch` 在一批并行工具全部结算后、下一模型请求前触发；权限拒绝、工具失败和取消有不同的 hook 与结果路径 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“工具与权限交界” |
| E5 | 运行中输入会排队，工具仍在执行时在工具结束后进入同一 Turn；`interrupt()` 使当前响应以 error_during_execution 结束，中断前已发而模型未读的消息仍会到达 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“输入、中断与退出” |
| E6 | `Stop` hook 可要求模型继续，连续八次无工具续跑后下一次阻断被覆盖结束；预算在模型响应返回后按实际用量检查，达到上限的响应仍会完成 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“公开 Loop 与控制流”“工具与权限交界” |
| E7 | 官方文档公开了 Loop 的停止、续跑、中断与工具结果行为，但没有公开私有任务状态机、取消竞态协议、事件队列容量或慢消费者背压算法 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/README.md)“公开方案的证据边界” |
| E8 | Codex 没有独立公开的通用 AgentLoop 类型；普通对话执行链是 Session 准入 → RegularTask → `run_turn` → 采样请求 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“定义与职责边界” |
| E9 | Turn 是一次准入后的工作单元，不等于一次模型请求；Step/StepContext 是一次采样请求的快照，一个 Turn 可包含多个 Step | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“领域模型” |
| E10 | 工具结果必须先进入历史才影响后续采样；有工具后续或 pending input 时再次采样，无后续工作、失败或取消时统一收尾 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“执行流程” |
| E11 | 工具可在模型响应完成前开始执行，响应结束后统一 drain；可并行工具取读锁，不可并行工具取写锁 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“执行流程”“控制语义” |
| E12 | 重试位于单次 Step 的采样请求层，可重试错误经分类、退避并在等待时仍响应取消 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“控制语义” |
| E13 | 取消经 CancellationToken 在 Turn、Task、Tool 间分层传播，先合作取消、等待 100 毫秒再强制 abort 并清理；Turn 取消不等于外部进程全部清理 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“控制语义” |
| E14 | 普通失败写入 terminal_error 后发出带同一错误的 TurnComplete，取消则走 TurnAborted；响应流在完成前关闭转成显式 Stream 错误 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“执行流程”“控制语义” |
| E15 | 非 fatal 工具错误转为带调用 ID 的失败输出，fatal 错误向 Turn 传播；中止也可形成与调用 ID 对应的输出 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“控制语义” |
| E16 | submission 通道有界（容量 512），event 通道无界；已确认的是 SSE 空闲超时，不是整个 Turn 的实际时间截止点 | 来源事实 | [codex 笔记](../../../research/implementations/codex/README.md)“控制语义” |
| E17 | DeepSeek Harness 的 `AgentLoop` 是创建、恢复和销毁 Agent 的工厂及生命周期服务，`ReactLoopAgent` 是每个 Session 的实际 Turn/Step 驱动器；Loop 决定何时推进，Session、Tools、LLM 各自负责事实、执行与适配 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“定义与边界” |
| E18 | Turn 包含零个或多个 Step；Step 是一次模型请求及其工具执行，重试留在同一 Step 内，因此一个逻辑 Step 可有多个顺序 Attempt | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“领域模型” |
| E19 | Inbox 区分 next-turn 与 next-step（steering/inject），首轮与后续 Step 的领取规则不同；输入接口返回 void，观察经 Session 事件与 Assistant stream，`whenIdle()` 不表示某条输入已完成 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“领域模型”“执行流程” |
| E20 | Pre-step 固定模型、工具声明并冻结请求，但取消信号保持有效；已发出的请求不被运行中输入改写 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“执行流程” |
| E21 | 流式 Attempt 发布 start、chunk 和 end；成功消息或失败 Attempt 先追加到 Session 再发布 committed end，无法写入时为 abandoned | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“执行流程” |
| E22 | 有工具调用时 Loop 把批次交给 Tools 并等待结算，结果进入下一派生历史后续步；无工具调用时完成 Step | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“执行流程” |
| E23 | live Turn 可结束为 completed、blocked、aborted、error、max-tokens；max-tokens 在同一 Turn 保持粘性且该 Step 不执行工具 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“异常、重试、取消与并发” |
| E24 | 普通工具失败是可进入模型历史的 isError 结果；调度器或扩展内部失败使 Step 失败，并 drain 已启动调用、为未应答调用补恢复结果 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“异常、重试、取消与并发” |
| E25 | 只有流终止为 error/aborted 的 Attempt 进入 request-error 扩展，扩展明确返回 retry 才在原 Step 重试，Loop 不内置固定退避或次数 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“异常、重试、取消与并发” |
| E26 | 取消默认清空 Inbox，也可保留未开始输入；流中取消保留安全前缀，半个工具调用不会执行；工具侧停止新调用并等待已启动调用收敛 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“异常、重试、取消与并发” |
| E27 | 一个 Agent 的 Turn、Step、Attempt 顺序推进；Tools 批次使用有界滚动池，exclusive 调用形成屏障，结果按模型调用顺序提交 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“异常、重试、取消与并发” |
| E28 | 已读 Loop 没有内置 Turn 预算、最大 Step 数或整体超时；销毁先取消并等待静止，再释放资源作用域、关闭会话写句柄并排空 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-loop.md)“执行流程”“异常、重试、取消与并发” |
| E29 | OpenCode 通用 `ai.loop` 在内存消息列表上反复执行模型迭代、客户端工具执行和 assistant/tool 消息回送，在无客户端调用、输出长度上限、until 成立或回答工具成功时结束；不含会话、输入队列、所有权或恢复 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“两层 Loop 与职责边界”“控制语义” |
| E30 | 持久化 SessionRunner 另外处理输入提升、Context 重新加载、持久 claim 与执行所有权；同一 Session 同时只有一个执行 fiber，不同 Session 可并行，唤醒在活动执行中合并 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“领域模型”“执行流程” |
| E31 | Logical Step 是逻辑模型迭代，Physical Attempt 是实际模型请求；重试循环在逻辑 Step 配额之外，不消耗新的逻辑 Step | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“领域模型”“执行流程” |
| E32 | 本地工具在模型流期间启动独立 fiber，可与响应流及其他工具并行，但下一模型 Step 前必须读完响应流并等待工具结算；结果按调用顺序排列 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“执行流程”“控制语义” |
| E33 | 工具运行时把未知工具、缺少 execute、schema 错误和无法解析的参数转为模型可见错误结果；权限或问题拒绝会停止同批其他工具，不伪装为普通工具输出 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“控制语义” |
| E34 | `interrupt` 返回表示中断已接受，不表示清理完成；`awaitIdle` 才等待收尾器和结算钩子；工具停止时协作取消最多等待 5 秒再强制中断 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“控制语义” |
| E35 | OpenCode 模型重试按错误类型、已有输出和恢复分类决定，退避等待可取消；具体次数、退避与上限数值是项目特定策略 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“控制语义” |
| E36 | 通用 Loop 在输出长度上限时不执行该 Step 的工具；持久化 Runner 与通用 Loop 不同，会结算未完成工具，并在连续长度截断时尝试续写，最近三条 Assistant 都为 length 后以 output-limit 失败 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“控制语义” |
| E37 | Execution、Step、Tool、Retry 有生命周期事件，增量文本与进度为临时事件；并发发布只保证每个来源自身顺序，不承诺模型服务与工具之间的全局顺序 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“控制语义” |
| E38 | OpenCode 已确认 WebSocket 的 chunkTimeout 与传输 Timeout 重试预算，未读到整个 Turn 或 Execution 的统一时间截止点 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“控制语义” |
| E39 | Pi Agent 有低层 `agentLoop`/`agentLoopContinue`（返回事件流，结果是本次新增消息）与有状态 `Agent` 包装器（持有消息、工具、两个输入队列、监听器与 ActiveRun） | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“定义与职责边界” |
| E40 | Pi Agent 公共事件契约把 Turn 定义为一次模型助手响应及其工具调用和结果，没有独立 Step 公共类型；Run 由一次低层调用和包装器 ActiveRun 表达 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“定义与职责边界”“领域模型” |
| E41 | 后续 Turn 前可执行 prepareNextTurn（替换上下文、追加消息、改变模型配置）并注入 steering；每次模型请求前可执行 prepareRequest、上下文转换与模型消息转换；转换发生在请求前，已发出的请求不被运行中输入改写 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“执行流程” |
| E42 | stopReason 为 error 或 aborted 时不执行工具也不读取 follow-up，仍发 turn_end 与 agent_end；为 length 时本批调用不执行而生成错误结果让模型重新发起 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“执行流程” |
| E43 | 工具不存在、参数失败、hook 阻止、执行或 after hook 抛错都转成 isError 结果；只有整批最终结果都为 terminate 才跳过自动后续模型请求 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“执行流程”“控制语义” |
| E44 | Pi Agent 的取消是协作式 AbortSignal，传给模型、工具和 hooks，未执行调用也获得 aborted 错误结果，不是强制终止 Promise | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“控制语义” |
| E45 | Pi Agent 低层 Loop 没有自动重试算法和整体 Run/Turn/Tool 超时；maxRetries 透传给模型边界，timeoutMs 是 Provider/SDK 的 HTTP 请求超时 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“控制语义” |
| E46 | Pi Agent 工具默认并行，但任何工具声明 sequential 使整批顺序执行；完成事件按完成顺序，toolResult 消息按 assistant 源顺序 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“控制语义” |
| E47 | 有状态 Agent 在活动运行中拒绝新的 prompt/continue/reset；低层 EventStream 使用无界队列，Agent 逐个等待监听器，agent_end 不等于所有监听器完成 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“控制语义” |
| E48 | Pi Agent 包装器捕获低层异常，构造 error/aborted assistant message 并清理活动状态；低层循环没有同等的异常到 agent_end 转换 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/README.md)“执行流程” |
| E49 | OpenCode 持久化 Runner 的 Turn 由 durable Idle 消息划界：自上一个 Idle 以来的所有 Step 属于同一 Turn，包括执行期间 steer 的 prompt；shutdown 不写 Idle，重启后继续同一 Turn | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/README.md)“领域模型” |
