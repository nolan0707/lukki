# 综合

> 结论链接问题（P01—P11）与 `docs/research/implementations/*/agent-sdk.md` 中的证据；各节括号内的来源小节名或文件名是来源笔记中的定位。条目分别标注来源事实与本质推导；候选机制不写成已确认设计。五个来源均无运行验证，所有“可观察”“完成”“失效”均来自静态源码或文档。

## 共用领域模型

模型概念是综合来源事实得到的本质推导，不直接等同于任一来源的实现；每条给出支持来源与问题编号。各来源的公共对象命名差异很大（Query/Client、Codex/Thread/Turn、DeepSeekHarness/Session/RunResult、OpenCodeClient/session、Agent/AgentSession），下列概念只保留跨来源可比较的语义层。

- **SDK 入口形态（Entry Form）**（本质推导，P01）：调用方取得 Agent 能力的方式，来源中有三种入口形态：进程内库（Pi 低层与高层、OpenCode `OpenCode.create()`、DeepSeek Harness 进程内 Agent 外观）、宿主管理的本地子进程客户端（Claude Code、Codex TypeScript、DeepSeek Harness TypeScript/Python SDK、OpenCode service 管理）、类型化 IPC/远程客户端（Codex app-server-client 与 AppServerClient 委托、OpenCode `OpenCode.make()`）。DeepSeek Harness `sdk-minimal` 是运行时能力组合，不是第四种调用外观。来源事实：Claude Code“1. 调用方与能力边界”；Codex“1. 调用方与能力边界”；DeepSeek Harness“问题 1：调用方、SDK 形态与能力边界”；OpenCode“1. 调用方、SDK 形态与能力边界”；Pi Agent“1. 调用方与能力边界”。
- **客户端与配置（Client and Configuration）**（本质推导，P02、P09）：调用方创建并持有的一方，负责连接、进程或宿主生命周期与全局配置。来源事实：Claude Code `query()`/`ClaudeSDKClient` 与 `Options`（“2. 公共领域对象与操作契约”）；Codex `Codex`（“2. 公开对象和操作契约”）；DeepSeek Harness `DeepSeekHarness`/`HarnessClient`（“问题 2”）；OpenCode `OpenCodeClient` 与 `OpenCode.create`（“2. 公共领域对象和操作契约”）；Pi Agent `createAgentSession()` 与 `Agent`（“2. 公开领域对象与操作”）。
- **会话（Session）**（本质推导，P02、P07）：跨多次输入持续存在的对话与资源关联，可被创建、继续、恢复或 fork；句柄与持久历史不是同一件事。来源事实：Claude Code Session 操作与 `resume`/`forkSession`/`continue`（“2.”）；Codex Thread 与持久化 ID 重建（“6. 使用场景与主要失效模式”）；DeepSeek Harness 惰性 `session(id)` 与 `resumeSession` 分开（“问题 2”）；OpenCode `session.create/get/list/remove/fork/update/move`（“2.”）；Pi Agent `AgentSession` 与 SessionManager、Session 替换（“6.”）。
- **输入与提交（Input Submission）**（本质推导，P03）：调用方向会话送入的一次输入（字符串、内容块、命令或运行中补充输入），提交被接收与执行开始、完成是不同时点；运行中的输入需要明确语义（排队、插入当前工作或引导）。来源事实：Claude Code 字符串输入、streaming input、`priority`（“3. 调用、流式事件与失败路径”）；Codex `run`/`runStreamed` 与 `TurnInputSubmission::{Started,Steered,Accepted,NotSubmitted}`（“2.”“3.”）；DeepSeek Harness `session/prompt` 返回 MessageId、命令与普通输入不同完成条件（“问题 3”）；OpenCode `session.prompt` 返回 inbox 项、`delivery` 区分 steer/queue、`resume`（“2.”“3.”）；Pi Agent `prompt`/`steer`/`followUp` 与 `streamingBehavior`（“3.”）。
- **运行与活动（Run/Activity）**（本质推导，P03、P04）：一次输入所引发、调用方希望观测或等待的 Agent 工作区间。来源对它的建模差异最大：Claude Code 一次 `query()`/一个 turn/一个 result、后台任务 run 分别存在；Codex 的 Thread/Turn 与 Core Event；DeepSeek Harness `run()` 是到下一次 idle 的活动区间，可包含其他工作；OpenCode 没有独立 Run 对象，只有 prompt 消息、执行事件与 wait；Pi Agent 区分低层 run（`agent_end`）、自动活动结算（`agent_settled`）与 idle。来源事实：见各来源“2.”“3.”与 DeepSeek Harness“结果不是排他 Run”。本综合不假设存在统一的 Run 标识。
- **结果（Result）**（本质推导，P03、P08）：调用方最终读到的聚合输出：最终文本、终止原因、用量或结构化结果，也可能是结果内错误。来源事实：Claude Code `ResultMessage` 及 subtype（“3.”）；Codex `Turn { items, finalResponse, usage }`（“2.”）；DeepSeek Harness `RunResult`（含 `sessionId`、`finalResponse`、`finishReason`、根事件 `events` 与会话树 `notifications`，字段为示意）（“问题 2”“问题 3”）；OpenCode 无 RunResult，从消息与执行事件读取（“2.”）；Pi Agent `prompt()` 返回 `Promise<void>`，从事件/`session.messages`/`getLastAssistantText()` 读取（“2.”）。
- **事件流与持久事实（Event Stream and Durable Record）**（本质推导，P04）：调用方可观察的实时通知（事件、delta、状态变化）与可重读的持久记录（会话日志、transcript、消息历史、执行事件）分开建模；两者关联字段与可靠性不同。来源事实：Claude Code 消息流、`session_state_changed`、`background_tasks_changed` 与 transcript（“3.”“6.”）；Codex 事件流/事件生成器与 Session 历史（“3.”“状态与事实持有者”）；DeepSeek Harness 根事件、树通知与持久 inbox/回执/日志（“问题 3”“事实与句柄持有者”）；OpenCode volatile `/api/event`、durable Session log 与 Event ID/序号（“3.”）；Pi Agent `message_end` 通知与 SessionManager（“3.”）。
- **交互请求（Interaction Request）**（本质推导，P05）：Agent 运行中需要调用方或人作出决定或补充信息时由边界向调用方发出的请求（审批、问答、表单等），需要标识、回复路径以及超时/取消/迟到处理。来源事实：Claude Code `canUseTool`（“4.”）、AskUserQuestion 与 Hooks defer（“3.”）；Codex 审批 listener（“6.”）与 app-server 反向请求（“2.”“3.”）；DeepSeek Harness `approval/request`、`user-question/ask`（“审批、问答与等待中的控制”）；OpenCode permission 与 form 回复入口（“2.”）；Pi Agent 扩展 `ctx.ui` 与无 UI 模式（“6.”）。
- **取消与关闭（Cancellation and Shutdown）**（本质推导，P06）：停止某次工作、结束订阅、替换 Session、关闭客户端或宿主进程是不同的操作，各有完成点；信号转发不等于端到端完成。来源事实：Claude Code `interrupt()`、drain、`close()`（“3.”“6.”）；Codex `TurnAborted`、`shutdown_and_wait` 与 abort fallback（“3.”“6.”）；DeepSeek Harness 协议无取消、`close()` 阶梯（“审批、问答与等待中的控制”“恢复与关闭”）；OpenCode `session.interrupt`、订阅结束与 `close`/dispose（“3.”“6.”）；Pi Agent `abort`、`waitForIdle` 与同步 dispose（“3.”“6.”）。
- **恢复与替换（Recovery）**（本质推导，P07）：从持久历史重新得到可用会话，与会话句柄替换（Pi `AgentSessionRuntime`）、活动工作的续跑、外部进程恢复分别不同。来源事实：各来源“2.”“6.”，DeepSeek Harness“恢复与关闭”，Pi Agent“6. 使用场景与主要失效模式”。
- **错误与诊断（Error and Diagnostics）**（本质推导，P08）：结果内错误、结构化错误、传输/协议错误、超时和未知结果分层；调用方需要可诊断信息，但不一定能从边界判定副作用状态。来源事实：Claude Code“3.”“4.”；Codex“4. 配置、扩展、错误与版本演进”；DeepSeek Harness“问题 3”“问题 4”；OpenCode“4.”；Pi Agent“3.”“4.”。
- **兼容与分发（Compatibility and Distribution）**（本质推导，P09、P10）：SDK 包、运行时/CLI 版本、能力集合与协议协商共同构成兼容边界；入口、依赖、构建产物与测试支持构成集成边界。来源事实：Claude Code“4.”“5.”；Codex“4.”“5.”；DeepSeek Harness“问题 4”“问题 5”；OpenCode“4.”“5.”；Pi Agent“4.”“5.”。

## 问题域

### 交互方与场景

交互方是在 SDK 边界上与它发生交互的一方，按“向 SDK 提供什么、从 SDK 得到什么”划分；同一组件可以在不同场景中扮演多个角色。角色名称与归并是本质推导；下表“各来源中的对应方”是来源事实，括号内为各来源 `agent-sdk.md` 的小节或对象名。

| 角色 | 与 SDK 的关系 | 各来源中的对应方 |
| --- | --- | --- |
| 应用调用方 | 创建客户端或会话、提交输入、读取结果与事件、回复交互请求、取消和关闭；承担宿主环境、配置和资源责任 | Claude Code：宿主应用调用 `query()`/`ClaudeSDKClient`（“2.”）；Codex：Node 应用调用 `Codex`/`Thread`，Rust 调用方持有 `CodexThread`，app-server 客户端调用方（“1.”）；DeepSeek Harness：配置 `DeepSeekHarness` 并调用 `run`/`prompt`/`resumeSession` 的宿主（“2.”）；OpenCode：浏览器/Node 远程调用方与嵌入进程内 SDK 的应用（“1.”）；Pi Agent：嵌入低层 `Agent` 或高层 `AgentSession` 的 Node.js/Bun 应用（“1.”） |
| 审批与回答方 | 接收 SDK 转交的审批、问答或表单请求并作出决定；可以是人，也可以是调用方实现的自动处理 | Claude Code：`canUseTool` 回调、AskUserQuestion 的回答者（“4.”）；Codex：审批 listener 与 app-server 反向请求的回应者（“2.”“3.”“6.”）；DeepSeek Harness：启用 `approvalRequests` 后处理请求的客户端/宿主（“审批、问答与等待中的控制”）；OpenCode：permission 与 form 的回复者（“2.”）；Pi Agent：扩展经 `ctx.ui` 请求交互时宿主提供的回答者，无 UI 模式下可能没有（“6.”） |
| 观察与记录方 | 读取事件流、状态通知、后台任务集合、持久日志或 transcript，用于展示、日志、遥测或恢复 | Claude Code：消息流消费者与 telemetry、transcript 读取者（“3.”“6.”）；Codex：事件接收方、Core 历史与 app-server 通知消费者（“3.”）；DeepSeek Harness：通知订阅者、持久 inbox/回执与 Session 日志（“问题 3”）；OpenCode：`/api/event` 订阅者、共享事件订阅与 Session log 读者（“3.”）；Pi Agent：公共监听者、UI 与 SessionManager 持久记录（“3.”） |
| 扩展提供方 | 向 SDK 注入或经由 SDK 注册插件、hooks、工具、中间件、Provider 扩展或 UI 交互，影响 Agent 行为 | Claude Code：Hooks、MCP、工具与 `spawnClaudeCodeProcess`（“2.”）；Codex：codex-rs 扩展类型重导出（“1.”）与 app-server 能力开关（“4.”）；DeepSeek Harness：profile/patch 中的受信任插件与组合（“问题 4”）；OpenCode：插件与按 Session 选择的实例配置（“4.”）；Pi Agent：与进程同权限的扩展与工具前后 hook（“4.”） |
| 运行时提供方 | 提供 SDK 所驱动的 Agent 运行时、子进程、CLI 或服务实现，并决定版本与能力 | Claude Code：随包捆绑的 Claude Code CLI 子进程（“4.”“5.”）；Codex：Core/Codex CLI 与 app-server（“1.”）；DeepSeek Harness：`dsh` 运行时、同版本 wheel 与 profile 组合（“问题 1”“问题 4”）；OpenCode：Server、本地服务 discover/ensure/stop（“1.”）；Pi Agent：进程内 packages 本身，无独立运行时进程（“1.”“5.”） |
| 模型提供方 | 经运行时或调用方配置提供模型请求；位于 SDK 边界之外，只通过配置与凭证交界 | Claude Code：无独立的模型提供方交界，仅配置模型与结果中的 `api_error_status` 等错误字段（“3.”“4.”）；Codex：模型 Provider（“1.”）；DeepSeek Harness：provider/model 路由配置（“问题 4”）；OpenCode：Agent/Model 配置（“2.”）；Pi Agent：Provider 与模型流函数（“4.”“5.”） |

边界外的相关方（来源事实）：模型与外部服务不直接与 SDK 交互；SDK 的副作用、外部进程（shell、浏览器等）与会话历史在恢复时的边界由各来源分别声明（DeepSeek Harness“恢复与关闭”：不恢复外部进程；Claude Code“6.”：恢复只恢复对话，不恢复文件系统和进程；Pi Agent“6.”：进程内对象失效；OpenCode“6.”：进程恢复不等于 Session 或事件恢复）。

取证缺口：

- Codex Python SDK 正文不可读，无法判断其调用方形态；Codex TypeScript 的审批回复方法与完整导出未读（Codex“1.”“6.”）。
- DeepSeek Harness TypeScript `api.ts`/`client.ts`、Python `api.py`/`client.py` 正文未读，公共对象以文档为准；OpenCode 直接测试与 permission 参数正文未读（OpenCode“2.”“5.”）；Pi Agent 高层 manifest 与 CLI Integration 未读（Pi Agent“4.”“1.”）；Claude Code 私有实现未读。
- 无人值守场景中“审批与回答方”由谁承担，各来源不一致：Claude Code 有 `dontAsk` 与权限规则，DeepSeek Harness 未启用审批时保留运行时应答链，Pi Agent print/JSON 模式不提供人工回答；本综合不把它们统一成同一角色义务。

场景（P 编号表示相关问题）：

- 一次性调用：应用调用方创建客户端、提交一次输入、读到最终结果后释放资源（P02、P03）。
- 持续会话：在同一会话上多次提交输入，读取结果与事件，可能包含后台任务或多 result（P02、P03、P04）。
- 并发输入与运行中补充输入：输入到达时 Agent 正在工作，调用方选择排队或插入当前工作，或由 SDK 拒绝（P03）。
- 流式观察与状态同步：调用方只读取实时事件，或同时读取持久日志/历史，处理重复、迟到、缺失与截断（P04）。
- 运行中交互：Agent 请求审批或问答，调用方等待并回复，可能迟到、取消或失败（P05）。
- 取消与关闭：调用方停止当前工作、结束订阅、关闭客户端或终止子进程，区分各操作的完成点（P06）。
- 恢复与替换：调用方恢复历史会话、重新连接、替换会话句柄或重新启动服务；区分历史恢复与活动工作续跑（P07）。
- 失败与未知结果：启动失败、传输断开、协议违例、超时、结果内错误，以及副作用可能已发生但结果未知（P08）。
- 版本错配与扩展组合：客户端与运行时版本不同、能力不同，或配置了插件/profile/patch/扩展（P09）。
- 集成与分发：安装包、调用最小示例、使用测试替身或测试注入点（P10）。
- 效果评价：衡量契约正确性、集成成本、开发者使用和下游任务结果（P11）。

### 调用过程与结果

来源事实汇总（本质推导的过程分段，各段的命名与归属来自来源）：

1. **创建与配置**：调用方给出配置（home/cwd、模型、权限、扩展、环境）并创建客户端或会话。Claude Code 缺省加载用户/项目/本地设置文件，显式传空才关闭；Codex 配置展平为 CLI 参数与覆盖；DeepSeek Harness 显式 home/workspace/profile，构造后延迟启动；OpenCode `OpenCode.create` 默认内存数据库；Pi Agent 缺省创建文件设置与持久 Session（各来源“4.”与“2.”）。
2. **提交与准入**：输入进入 SDK/运行时后先被接收，再被准入。Codex 区分入队、Core 准入、`Started/Steered` 与 `TurnStarted`；DeepSeek Harness 先有持久 inbox 回执（MessageId）再执行；OpenCode `prompt` 返回 inbox 项、默认唤醒或 `resume:false` 只入队；Pi Agent 运行中输入必须显式选 `steer`/`followUp`，低层同一 Agent 单 active run（各来源“3.”）。
3. **执行与观察**：运行期间产生事件、通知、进度与交互请求。Claude Code 的 `session_state_changed`、后台任务集合、partial messages 和 result 可任意先后；Pi Agent 区分 `agent_end` 与 `agent_settled`；DeepSeek Harness 根事件与树通知分开；OpenCode 实时事件与执行事件分开（各来源“3.”）。
4. **完成与结果**：完成点因操作而不同。Claude Code 一个 streaming 调用可有多个 result，`ResultMessage.subtype=success` 不必然代表模型正常回答；DeepSeek Harness 普通输入以 Agent 下一次 idle 为区间、命令以 `command/run/done` 完成；OpenCode 没有 Run 结果对象；Pi Agent `prompt()` 等待包括自动重试在内的结束但不返回结果对象（各来源“2.”“3.”）。
5. **资源结束**：调用方结束订阅、关闭客户端或终止子进程。Claude Code `close()` 与进程退出；Codex `shutdown_and_wait` 报告 completed/submit_failed/timed_out，`shutdown().await` 成功不等于每个 Turn 正常完成；DeepSeek Harness `close()` 走 protocol shutdown→stdin EOF→SIGTERM→SIGKILL，已关闭客户端不能重启；OpenCode `close` 幂等并等待活动请求后 dispose；Pi Agent 同步 dispose 未等 active work（各来源“6.”）。

结果有多个视图（来源事实）：聚合结果对象（Claude Code `ResultMessage`、Codex `Turn`、DeepSeek Harness `RunResult`）、消息与事件序列（OpenCode、Pi Agent）、应用可另读持久消息历史（各来源“2.”“3.”）。这些视图对错误、关联和完成的信息量不同：Codex `run` 只保留 Turn 失败 message，app-server-client 保留 Transport/Server/Deserialize 三类结构化错误（Codex“3.”“4.”）。

### 失效与缺口

- **完成语义混淆**（P03、P06）：把输入接收、开始、idle、session 结束、后台任务结束、进程退出当成同一“完成”。Claude Code 多 result 与后台任务、DeepSeek Harness 区间可重叠、OpenCode 无 Run、Pi Agent 两级结算（各来源“3.”“6.”）。
- **事件可靠性与背压**（P04）：Claude Code `result_index` 空洞不等于无丢失、流可截断；Codex 事件通道无界与 `Lagged`；DeepSeek Harness malformed line 忽略、背压未读；OpenCode 每订阅者 4096 上限、16 MiB 缓冲与断线丢失；Pi Agent 公共通知不等待慢监听者（各来源“3.”“6.”）。
- **交互与失败**（P05、P06、P08）：Claude Code callback 可无限等待、自动裁决短路 callback、Hook 失败默认仅警告；DeepSeek Harness 协议无取消、本地超时不取消工作、观察回调失败不等于工作停止；OpenCode 没有自动重试、取消 fetch 不等于取消 Agent；Pi Agent 扩展错误处理与无 UI 模式（各来源“3.”“4.”“6.”）。
- **恢复边界**（P07）：只恢复对话不等于恢复外部进程或续跑（Claude Code、DeepSeek Harness、Pi Agent）；OpenCode 重连与日志为局部机制；Codex 恢复历史与 `recover_turn_if_idle` 分开（各来源“6.”）。
- **兼容与分发**（P09、P10）：Claude Code 跨语言环境/错误差异与版本迁移；Codex TypeScript / Python 关键文件缺失、无版本矩阵；DeepSeek Harness 协议无版本协商；OpenCode 版本匹配算法未读；Pi Agent 高层 manifest 缺失（各来源“4.”“5.”“失败、差异与限制”）。
- 五个来源均无运行验证（P11）：以下候选的能力价值、成本与评价指标都缺少实测。

## 解决方案域候选与取舍

各来源对同一问题的不同做法如下（来源事实与候选机制并列出；取舍理由为本综合的本质推导，不写成已确认设计）：

- **入口形态**（P01）：单一进程内库（Pi 高低两层）、宿主管理本地子进程（Claude Code、Codex TypeScript、DeepSeek Harness SDK）、类型化 IPC/远程客户端（Codex app-server-client、OpenCode 远程客户端）、同一外观多形态复用（OpenCode 进程内复用远程客户端外观与 Protocol；DeepSeek Harness TypeScript/Python 共用 JSON-RPC）。取舍：进程内复用外部外观减少语义漂移但依赖较重（OpenCode `@opencode/sdk` 依赖 Core/Effect；远程客户端只依赖 schema/protocol）；多语言共用协议使语义一致但协议限制会成为共同上限（DeepSeek Harness 协议无取消）；独立进程便于隔离但需额外处理启动、stderr、传输断开与包版本（Claude Code）。适用条件：需要进程内零传输开销时用进程内库；需要隔离或语言边界时用子进程客户端；需要复用既有服务时用远程客户端。代价见各来源“问题 1”“1.”“实现定位与分层”。
- **公共对象**（P02）：Claude Code 以入口、配置、消息流和控制句柄组合，不压平成单一 Session；Codex 是 Codex/Thread/Turn（Rust 侧 Thread/Op/Event 与 submission 结果）；DeepSeek Harness 是客户端、Session 句柄、RunResult、通知与持久回执；OpenCode 以 Session 为聚合句柄、无 Run 对象；Pi Agent 低层 Agent 与高层 AgentSession/AgentSessionRuntime。取舍：是否显式建模“运行/调用”对象决定调用方能否做请求级因果关联；没有 Run 对象时需另建关联或依赖调用方 ID（OpenCode 的 Session ID 必需、消息 ID 可选；需要精确重试或核对准入事实时由调用方提供消息 ID；DeepSeek Harness 指出 `run()` 不是排他 Run）。适用条件：调用方需要请求级因果关联时显式建模运行对象；以会话为唯一句柄时须由调用方维护关联 ID。
- **完成定义**（P03）：一次输入一个结果（Claude Code 单次字符串 `query()`、Codex `run`）与多阶段结算（Claude Code streaming 多 result；Pi Agent `agent_end`→`agent_settled`；DeepSeek Harness 持久回执→idle）并存。取舍：可判定的完成点越细，调用方越能区分“已接收”“工作已结束”“资源已释放”，但公共对象增多；粗略完成点简单但容易让调用方误读状态。适用条件：持续会话、并发输入或后台任务存在时需要分离多个完成点；单次同步调用可只暴露最终结果。
- **命令与补充输入**（P03）：DeepSeek Harness 普通输入与原生命令完成条件不同；Pi Agent 要求显式 `steer`/`followUp`，不猜测；Claude Code `priority`（`next/later/now`，有 CLI 版本条件）；Codex 并发输入 `Started/Steered` 不承诺谁先启动；OpenCode `delivery: steer|queue` 与 `resume:false`。取舍：隐式猜测会掩盖并发输入语义，显式选择增加调用方负担。适用条件：调用方会在运行中提交输入或混合普通输入与命令时适用。
- **事件与持久事实**（P04）：Claude Code 消息流与 transcript 分开读取；Codex 聚合与流式共享事件源但聚合会丢字段；DeepSeek Harness 根事件与树通知分列；OpenCode volatile 流与 durable log 分开；Pi Agent `message_end` 先于持久化。取舍：共用事件源减少实现差异，但聚合结果会损失关联与错误字段；分开则需定义两者关联。适用条件：调用方需要实时展示与事后查询两种视图时适用；只有最终结果需求时可只保留聚合结果。
- **审批与交互**（P05）：同步回调（Claude Code `canUseTool`，可无限等待，自动裁决可短路）、一次性服务端请求（Codex approval ID、DeepSeek Harness `approval/request` 与问答）、公共回复入口（OpenCode permission/form）、扩展 UI 交界（Pi Agent 经扩展 `ctx.ui`，SDK 本身不提供审批）。取舍：SDK 把审批建模为公共能力还是留给扩展/运行时决定交互契约是否存在；一次性请求带标识和迟到处理，强同步回调易受宿主阻塞影响。适用条件：运行中需要人工或宿主决策时适用；无人值守场景需要预先配置自动裁决或明确拒绝路径。
- **取消与关闭**（P06）：只有信号转发（Pi Agent AbortSignal 传到执行器，等待 idle 与 dispose 分开）；或协议/核心中断路径（Codex Turn 取消）；或显式业务中断与订阅/关闭分离（OpenCode `session.interrupt`、订阅结束、`close`）；或协议根本没有取消、只能关闭整个 harness（DeepSeek Harness 协议无取消）。取舍：取消承诺的能力范围取决于入口形态与协议；无取消时需向调用方公开影响范围。适用条件：工作可能长时间运行或持有进程、连接等资源时适用；短时同步调用可只提供关闭。
- **恢复**（P07）：Claude Code `resume`/`continue`/`fork` 只恢复对话，`defer` 的权限请求可重派发但需去重；Codex 恢复历史与续跑分开；DeepSeek Harness 惰性句柄、持久恢复、权限覆盖分开，不恢复外部进程；OpenCode 持久 message ID 核对与实验日志；Pi Agent 历史恢复与活动 Run 恢复分开、替换后旧句柄失效。取舍：恢复边界必须写明，否则调用方会误以为副作用续跑或去重。适用条件：调用方需要跨调用或跨进程保留会话时适用；一次性内存会话可只提供历史读取。
- **扩展与信任**（P09）：Claude Code Hooks 多条并行、按更严格结果合并、`onFailure: "block"` 可配置；Pi Agent 扩展与进程同权限；DeepSeek Harness 组合即信任边界；OpenCode 实例选择器不是授权隔离。Codex 已读范围未涉及 hook 或扩展执行策略，笔记未提及其存在，不作为未读缺口。取舍：扩展提供方的能力与失败策略直接影响安全与可判定性。适用条件：SDK 允许调用方或第三方注入扩展时适用；不开放扩展时可只定义配置边界。
- **版本与兼容**（P09）：Claude Code 需同时记录 SDK 与 CLI 版本、能力开放集合 feature-detect；Codex 别名、序列化标签、可选字段与初始化能力；DeepSeek Harness 协议无版本协商；OpenCode ServerInfo version/capabilities 与版本匹配；Pi Agent 未读到兼容规则。取舍：semver 或版本号不能替代能力发现与兼容用例。适用条件：客户端与运行时或协议独立演进时适用；同版本捆绑分发时可只保留版本标识。
- **测试与分发**（P10）：Pi Agent 提供可控模型流与内存存储注入点；Codex app-server-client 内联测试有模拟服务器/容量 1 队列/反向请求/断线/Lagged；Claude Code 无公开测试替身（Python Transport 不稳定）；DeepSeek Harness 测试替身未读；OpenCode 测试正文未取得。取舍：测试替身是调用方可测试性的关键，但多数来源未提供稳定公开替身。适用条件：调用方需要自动化验证自己的集成或 SDK 提供可注入替身时适用。

这些候选有明确反例：并非所有来源都有公共 Run 对象（OpenCode、Pi Agent 高层）；并非所有 SDK 都支持取消（DeepSeek Harness 协议）；并非所有 SDK 都暴露审批（Pi Agent 低层与高层公共面）；并非所有客户端与运行时都同版本分发（Codex、Claude Code 跨语言）。

## 来源接口组织与扩展点

- **声明与公开面**（P02、P10）：公共导出与入口（TypeScript `/core`、`OpenCodeClient` 资源组、`createAgentSession()`、Python 包根导出列表）；各来源“2.”“5.”。
- **配置与扩展**（P09）：Claude Code `Options`、settings sources、Hooks、MCP、`spawnClaudeCodeProcess`；Codex 三层配置与能力开关；DeepSeek Harness profile/home/patch 组合与受信任插件；OpenCode 插件与按 Session 实例配置；Pi Agent `createAgentSession` 注入与 Provider/工具扩展。
- **交互请求与回复**（P05）：审批、问答、表单、UI 交界（见上候选）。
- **事件与订阅**（P04）：订阅/迭代器、通知回调、状态通知、持久日志读取（各来源“3.”）。
- **状态归属**（P02、P04、P07）：客户端持有的进程/连接/订阅与运行时持有的会话事实、队列、日志分开（Claude Code `Query` 与子进程；DeepSeek Harness“事实与句柄持有者”；OpenCode“类型、状态与事实持有者”；Pi Agent“3. 状态与事实流”；Codex“状态与事实持有者”）。
- **测试注入点**（P10）：模型流函数、内存 SessionManager/Auth、临时设置（Pi Agent）；模拟服务器、容量 1 队列、服务器反向请求、断线与 Lagged 场景（Codex app-server-client 内联测试）。Claude Code 没有公开的稳定测试替身：`spawnClaudeCodeProcess` 是自定义进程启动，Python `Transport` 被标为可能变化的内部 API，二者不构成测试替身。

## 两域评价

来源均没有 SDK 自身的量化效果结果，只提供评价线索（各来源“8.”“问题 8”）。以下为候选维度与指标（本质推导，P11）；测量对象覆盖问题域（调用方能否可靠获得上述能力）与解决方案域（入口形态、事件与存储方案的成本）。

| 编号 | 维度 | 候选指标与方向 | 口径与限定 |
| --- | --- | --- | --- |
| E01 | 契约正确性 | 确定性契约用例通过率；请求/消息关联错配数、缺失完成通知数、错误归属数，目标可为零 | 先于时延与成本比较；固定 SDK/运行时版本；不调用模型 |
| E02 | 事件与持久事实 | 事件丢失、重复、错序数；Lagged/溢出/截断可诊断率；实时流与持久日志关联字段缺失数 | 按正常、断线、慢消费者、关闭分组；实时流历史缺失不判为实现缺陷，此口径取自 OpenCode 评价线索 |
| E03 | 失败可诊断性 | 各失败分支保留结构化字段的通过/失败与缺失字段数；未知结果是否与确定失败区分 | 按结果内错误、启动/进程失败、协议违例、超时、传输关闭分组 |
| E04 | 取消与关闭 | 挂起请求、订阅、回调与进程残留数；关闭时延；interrupt 接受、执行终态、wait 返回、close 完成分别记录 | 不把转发信号或 HTTP 返回当作业务清理完成 |
| E05 | 恢复 | 历史恢复可用率；旧句柄/旧问题 ID 误用数；外部进程误报恢复数；活动工作续跑与历史恢复混淆数 | 按缺失、损坏、中断、版本错配分组；需要故障注入 |
| E06 | 兼容与迁移 | 固定客户端/运行时组合用例通过率；废弃别名、实验接口、能力发现、版本错配用例结果；迁移修改点数 | 按同版本与刻意错配分组分别报告；不承诺未测组合 |
| E07 | 集成与资源 | 安装到首次成功调用的步骤；依赖包数与构建产物；启动/首消息/结算时延；进程与内存占用；资源随 Session 数增长 | 与直接 CLI/Runtime 调用或上一版本比较，重复运行并报告分布；来源只有文档估计或配置上限 |
| E08 | 开发者与下游效果 | 集成任务完成时间、错误定位成功率、文档任务完成率；下游任务通过率、人工接管次数、重复副作用数 | 设 without-SDK 或旧接入方式基线，固定模型与工具，多次运行；不能由 API 外观或一次成功推断因果 |

指标冲突按场景与安全门槛解释：更低延迟或更少依赖不能抵消审批绕过、事件丢失或默认开放权限（Claude Code、DeepSeek Harness 的默认组合与权限事实）。来源没有样本、基线或阈值；在取得运行证据前，需求基线只写评价口径，不写量化承诺。

## 未决问题与后续待办

- **来源正文缺口**：来源为问题 P01—P10 的证据依据与 `evidence.md`“未读与缺口汇总”；当前处置为在需求基线对受影响条目加限定，不补证；重新纳入条件为需求基线或审查判断某条承诺必须依赖缺失正文时，退回取证补读。
- **来源笔记旧链接**：来源为 `evidence.md`“未读与缺口汇总”；当前处置为不影响事实定位，后续维护来源笔记时修正；重新纳入条件为维护来源笔记时。
- **无运行验证**：来源为问题 P11；当前处置为评价维度只保留口径，不写量化承诺；重新纳入条件为获得运行授权后按 E01—E08 设计与执行。
- **相邻专题对齐**：来源为方向“初始边界”与 `evidence.md`；当前处置为不从相邻专题反推 SDK 角色，不复制 AGENT-003 已确认的工具契约；重新纳入条件为设计阶段对照 AGENT-003 等已冻结契约时。
- **不纳入的来源项**：来源为 `direction.md`“初始边界”（Loop/Session/Context/Tools/Runtime 内部算法、完整协议与传输、认证部署等）；当前处置为不作为本专题证据要求；重新纳入条件为方向范围修订并重新确认后。
