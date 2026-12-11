# Codex Agent Runtime 案例研究

## 基本信息

- 项目名称：OpenAI Codex
- 仓库地址：https://github.com/openai/codex
- 许可证：Apache License 2.0，[固定版本许可证](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/LICENSE#L1-L202)
- commit SHA：`bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`
- 调研日期：2026-12-10
- 关联 Topic 与研究计划：[AGENT-005 Agent Runtime 需求调研](../../../topics/AGENT-005-RUNTIME-REQUIREMENTS/00-research-plan.md)
- source_id：`codex`
- 状态：已完成本次固定版本路径核对和定向选读，保留明确缺口；不表示整个 Codex 来源已覆盖，也不代替 Topic 权威状态

## 研究问题与范围

本案例回答研究计划中的八个问题，重点还原核心 Runtime 外观、命令与事件关联、同一会话的并发协调、审批与补充输入、取消、关闭、恢复和清理。允许资料为固定版本源码、直接测试的静态源码和仓库内官方文档。

实际核验了本地仓库 `HEAD` 等于固定 SHA，固定对象类型为 `commit`，`git status --short` 无输出。工作树采用稀疏或部分检出，多份固定树文件在工作树中不存在；这些文件通过同一 SHA 的 Git Blob 阅读，不把工作树缺失误判为固定版本缺少实现。

只读 app-server 中解释核心与传输适配边界的三个请求处理文件。不展开完整外部协议、认证、多租户、SSE/WebSocket、Provider、Tools/Session 内部算法或分布式调度。不执行第三方构建、脚本、测试、服务或真实模型。

## 来源与永久链接

以下链接全部固定到 `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`。搜索只用于定位，行为结论来自实际阅读的正文。仓库内 `codex-rs/README.md` 和 `docs/protocol_v1.md` 是固定版本官方文档；后者明确提示规范可能与代码不完全一致，因此只用于术语和历史模型对照，当前行为以源码为准。

核心证据入口：

- [core 公共导出](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/lib.rs#L1-L322)
- [core-api 公共外观](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core-api/src/lib.rs#L1-L176)
- [CodexThread](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/codex_thread.rs#L240-L1200)
- [ThreadManager](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_manager.rs#L377-L1907)
- [Submission 与 SessionIo](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/mod.rs#L478-L1435)
- [Op、Event 与 EventMsg](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/protocol.rs#L702-L960)

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对。
- 官方目录或导航及读取日期：2026-12-10 阅读固定树 `codex-rs/README.md`，并筛查 `codex-rs/docs/`；目录中只有 `bazel.md` 与 `protocol_v1.md`。
- 固定版本目录或树清单：`codex-rs/`、`core/src/`、`core/src/session/`、`core/src/tasks/`、`core/src/thread_manager/`、`core/tests/suite/`、`core-api/`、`core-api/src/`、`protocol/src/`、`app-server/src/`、`app-server/src/request_processors/`、`docs/`。
- 目录不可用时的发现方法与覆盖限制：工作树缺文件时读取固定 SHA 的 Blob。`thread_manager/registry.rs` 与 `thread_manager/shutdown.rs` 的 Blob 按需补取失败；其他直接相关证据足够解释注册表和关闭的公共行为，但这两个辅助实现未读。未用动态网页替代固定源码。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `core/src/lib.rs` | 1、2 | 采用 | 公共导出和 core 输出边界；见[实际阅读记录](#实际阅读记录) R1 |
| `core-api/src/lib.rs` | 1、2 | 采用 | 确认其主要是 re-export 外观，不另建调度器；R2 |
| `core/src/codex_thread.rs` | 1—5 | 采用 | 提交、准入、恢复、挂起、事件读取；R3 |
| `core/src/thread_manager.rs` | 1、2、4、6 | 采用 | 组合服务、注册表、冷恢复、移除和有界关闭；R4 |
| `core/src/thread_manager/registry.rs`、`shutdown.rs` | 2、4 | 排除并留缺口 | 固定树已发现，但 Blob 网络补取失败；不据文件名推断内部算法 |
| `core/src/session/submission.rs` | 1、3 | 采用 | `SubmissionOp`、`Submission` 与关联字段；R5 |
| `core/src/session/mod.rs` | 2—5、8 | 采用 | 通道、提交回复、事件持久化、审批和补充输入；R6 |
| `core/src/session/session.rs` | 1、2、3 | 采用 | Session 持有关系和单活动任务约束；R7 |
| `core/src/session/handlers.rs` | 2—5 | 采用 | submission loop、命令分派和关闭清理；R8 |
| `core/src/state/turn.rs` | 1、3、4、5 | 采用 | 活动 Turn、等待者、取消令牌和运行任务；R9 |
| `core/src/tasks/mod.rs` | 2—4、6、8 | 采用 | 任务准入、迟到完成、取消和终态；R10 |
| `protocol/src/protocol.rs`、`turn_input.rs` | 1、3—5 | 采用 | 命令、事件、ID 和准入结果；R11 |
| `app-server/.../turn_processor.rs` | 1、3 | 采用（限边界） | 外部 turn/start 转核心 `start_or_steer_turn`；R12 |
| `app-server/.../thread_lifecycle.rs` | 1、3、4 | 采用（限边界） | `next_event` 消费、终态观察、关闭等待；R12 |
| `app-server/.../thread_input.rs` | 1、3 | 采用（限边界） | direct input ownership 校验；不视为补充输入完整实现；R12 |
| app-server 其余协议、认证、连接和重放实现 | 1、3 | 排除 | 计划非目标；listener 中出现 replay 不等于已覆盖传输恢复 |
| `core/tests/suite/turn_input_submission.rs` | 2、3、4、6 | 采用（静态） | 并发 start/steer、draining 拒绝、恢复 ID、设置原子性；R13 |
| `core/tests/suite/abort_tasks.rs` | 4、6 | 采用（静态） | 中断、挂起、迟到子结果和替换 Runtime 恢复；R14 |
| `core/tests/suite/abort_lifecycle.rs` | 4 | 采用（静态） | abort 回调先于终态、回调一次、ShutdownComplete；R15 |
| `core/tests/suite/approvals.rs` | 5 | 采用（定向静态） | 审批请求、按 ID 回复、继续到 TurnComplete；R16；未读全部工具策略矩阵 |
| `core/tests/suite/request_user_input_async.rs` | 3、5、6 | 采用（定向静态） | 异步消息项不结束 Turn；R17；不代替重复回复测试 |
| `core/tests/suite/startup_cancellation.rs`、`managed_threads_tests.rs` | 4、6 | 采用（定向静态） | 启动取消、失败释放 writer、所有者取消与历史保留；R18 |
| `core/tests/suite/resume.rs` | 4 | 排除 | 主要是模型、指令和平台配置恢复，未增加本次 Runtime 生命周期交界证据 |
| `codex-rs/README.md`、`docs/protocol_v1.md` | 1、3 | 采用（限术语） | 官方导航、SQ/EQ 和非唯一 Event ID；旧规范不覆盖当前源码；R19 |
| `docs/bazel.md` | 无直接对应 | 排除 | 构建说明，不回答 Runtime 行为问题 |
| Model、Tools、Context、rollout 内部算法及完整 Provider 协议 | 非目标 | 排除 | 只保留解释 Runtime 交界所需的调用和持久化顺序 |

## 术语与阅读约定

- **ThreadManager**：线程管理器。持有进程内的 Thread 注册表以及构造 Session 所需的模型、环境、扩展和存储服务。它是组合与生命周期外观，不是语言异步运行时。
- **CodexThread**：一个已加载 Thread 的公共句柄，包装一个 live `Session` 和 `SessionIo`。一个 Thread 可以顺序执行多个 Turn；`Arc<CodexThread>` 的其他持有者可以在注册表移除后继续存在。
- **Session**：当前配置、历史和运行服务的持有者。源码明确限定一个 Session 同时最多一个 running task。
- **Turn**：本次对外可观察的一次运行单元，具有 Turn ID、可选 root Turn ID、`TurnStarted` 和终态事件。不能直接把其他项目的 Run、Task 或模型单次请求等同于它。
- **SessionTask**：驱动 Turn 的后台任务抽象，提供 `run` 和取消后的 `abort` 清理。普通、审查、压缩等任务共享活动槽协调。
- **Submission**：提交到 Session 命令队列的命令信封，含 `id`、`SubmissionOp`、trace、父子 Turn 关联和可选回复通道。
- **Op / Event**：核心输入命令和输出事件。`Event.id` 是关联 ID，不是唯一事件 ID，也不是序号。
- **准入（admission）**：Core 决定输入是否由某个 Turn 接收。`Started`/`Steered` 是准入结果，不等于 Hook、持久化、采样或终态已完成。
- **挂起（suspension）**：为另一个 worker 保留未完成 Turn 的停止与关闭路径，刻意不发普通 `TurnAborted` 或 `TurnComplete`。

旧 `protocol_v1.md` 把 Task 描述为包含多个 Turn；当前代码的公共事件和活动槽以 Turn/Task 关联为中心。本案例不沿用旧文档的基数来描述当前实现。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R1 [`core/src/lib.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/lib.rs#L1-L322) | 1—322 | 源码事实 | 公共外观导出；core 不直接打印用户输出；旧 Conversation 名称为 deprecated alias |
| R2 [`core-api/src/lib.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core-api/src/lib.rs#L1-L176) | 全文 | 源码事实 | re-export `CodexThread`、`ThreadManager`、`Op`、`EventMsg` 等，未见独立运行循环 |
| R3 [`core/src/codex_thread.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/codex_thread.rs#L240-L380) | 240—380、500—724、766—864、983—1020、1182—1200 | 源码事实 | 准入快照、提交、恢复、挂起和唯一事件 reader 约定 |
| R4 [`core/src/thread_manager.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_manager.rs#L666-L809) | 377—460、666—809、1347—1405、1535—1639、1681—1907 | 源码事实 | 依赖注入、注册表、冷恢复、按身份移除和并发有界关闭 |
| R5 [`core/src/session/submission.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/submission.rs#L1-L75) | 全文 | 源码事实 | Submission 信封和命令类别 |
| R6 [`core/src/session/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/mod.rs#L478-L815) | 478—815、1190—1435、2835—3260、3560—3760、3840—4285 | 源码事实 | 有界 Submission、无界 Event、路由回复、事件关联、审批和补充输入 |
| R7 [`core/src/session/session.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/session.rs#L65-L140) | 65—225 | 源码事实 | Session 服务、状态和单 running task |
| R8 [`core/src/session/handlers.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/handlers.rs#L481-L675) | 481—675、715—880、1045—1225 | 源码事实 | biased select、审批分派、Shutdown 清理与完成事件 |
| R9 [`core/src/state/turn.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/state/turn.rs#L35-L180) | 1—300 | 源码事实 | ActiveTurn、RunningTask、一次性等待者、expected Turn 校验 |
| R10 [`core/src/tasks/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs#L190-L380) | 190—575、660—1420 | 源码事实 | 启动替换、身份检查、100ms 宽限、强制 abort、清理和终态 |
| R11 [`protocol/src/protocol.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/protocol.rs#L1537-L1575)、[`turn_input.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/turn_input.rs#L320-L410) | `protocol.rs` 702—960、1537—1760、2491—2545、4764—4825；`turn_input.rs` 320—410 | 源码事实 | Op/Event、Turn 终态、准入与拒绝原因 |
| R12 [`turn_processor.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/turn_processor.rs#L709-L855)、[`thread_lifecycle.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/thread_lifecycle.rs#L525-L649)、[`thread_input.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/thread_input.rs#L1-L80) | turn 709—855；lifecycle 525—664、900—984；thread_input 全文 | 源码事实 | 传输适配调用核心、消费事件、10 秒关闭等待与身份清理 |
| R13 [`turn_input_submission.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/turn_input_submission.rs#L1680-L1975) | 623—748、1110—1190、1680—1975 | 源码事实 | draining 拒绝不记录、恢复保留 ID、并发一例 Started 一例 Steered、拒绝输入不应用设置 |
| R14 [`abort_tasks.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/abort_tasks.rs#L45-L105) | 1—105、240—617、618—825 | 源码事实 | 中断事件、挂起不发根 Turn 普通终态、原 ID 恢复、迟到子结果保存 |
| R15 [`abort_lifecycle.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/abort_lifecycle.rs#L1-L220) | 全文 | 源码事实 | abort 生命周期回调完成后才发 TurnAborted，Shutdown 也等待清理 |
| R16 [`approvals.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/approvals.rs#L1966-L2156) | 783—864、1920—2156 | 源码事实 | 审批事件按有效 approval ID 回复并继续至终态 |
| R17 [`request_user_input_async.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/request_user_input_async.rs#L409-L583) | 1—120、409—583 | 源码事实 | 异步消息产生 ItemStarted/Completed，之后仍等待 TurnComplete |
| R18 [`startup_cancellation.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/startup_cancellation.rs#L45-L160)、[`managed_threads_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/managed_threads_tests.rs#L28-L215) | 启动测试前两项；managed 前三项 | 源码事实 | 启动 Future drop、失败恢复 writer、所有者取消后的注销和历史保留 |
| R19 [`codex-rs/README.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/README.md#L1-L3)、[`docs/protocol_v1.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/docs/protocol_v1.md#L1-L184) | README 全文；protocol 全文 | 文档事实 | 官方文档导航；SQ/EQ、非唯一 Event ID 和旧流程；明确存在规范与代码差异 |

## 运行验证

未运行 Codex 构建、脚本、测试、服务或真实模型，也未安装工具。原因是本任务只授权固定版本静态取证。下文所有“测试预期”都是测试源码中的断言或等待条件，不表示测试通过，不形成取消时延、事件可靠性、恢复一致性、公平性或容量等运行结论。没有运行输出文件。

## 对研究问题的回答

### 1. 领域对象和能力边界

`ThreadManager` 是组合根可持有的多线程外观；`CodexThread` 是单 Thread 的命令、事件和生命周期外观；`Session` 持有运行状态与事实；`SessionTask` 执行活动 Turn。`core-api` 主要重导出这些类型，没有第二套调度器。app-server 将外部请求转换为 `TurnInputRequest`，再调用核心入口，并消费 `next_event`，说明传输适配与核心协调可以分开。[R1—R8、R12]

ID 分层如下：

- Thread ID 标识注册表和持久历史中的 Thread。
- Submission ID 标识一次命令；新建 Turn 的 Submission ID 被 app-server 暴露为公开 Turn ID。
- Turn ID 标识运行；root Turn ID 表达因果根，steer 保留现有 Turn。
- approval ID 或 call ID 关联审批等待者；补充输入按 Turn 的 `sub_id` 关联。
- `Event.id` 只关联 Submission/Turn，多个事件可共享，不能当事件唯一键或顺序号。[R5、R6、R9、R11、R12]

### 2. 能力组合和调度

`ThreadManagerState` 集中持有注册表、模型目录、环境、扩展、MCP、附件和 ThreadStore 等依赖；构造 `Session` 时形成运行服务。核心 Runtime 直接协调 Session 与 SessionTask，模型和工具通过相邻服务进入任务执行，本案例未展开其内部算法。[R4、R7]

同一 Session 最多一个 running task。`ActiveTurn` 还区分槽位预留、执行准入和 finishing，因此“没有 running task”不总等于立即可接受新 Turn。跨 Thread 可有各自 Session；`shutdown_all_threads_bounded` 并发等待多个 Thread，但这不证明所有执行阶段都采用固定并发额度。[R3、R4、R7、R9、R10]

Submission 通道容量为 512，Event 通道无界。submission loop 使用 `tokio::select! { biased; ... }`，优先处理 shutdown、catalog 更新和 Submission，再处理 pending work、admission 与 mailbox 更新。这个顺序是静态优先级，不足以推出全局公平性或严格先来先服务。[R6、R8]

### 3. 命令和事件的可观察语义

必须分开四个阶段：

1. **已接收**：`submit` 的 `tx_sub.send` 成功并返回 Submission ID，只说明已进入有界队列。
2. **已准入**：`start_or_steer_turn` 还等待 Core 的路由回复；`Started`/`Steered` 表示接受输入。拒绝输入不记录、不入 Turn 处理队列，也不应用设置。
3. **已开始**：后续 `TurnStarted` 事件才提供开始可观察点。
4. **已结束**：`TurnComplete` 或 `TurnAborted` 是 Turn 终态；`ShutdownComplete` 是 Session 关闭事件。[R3、R6、R10、R11]

`submit_turn_input` 入队后，即使调用方 drop 回复 waiter，也不会撤回已提交调用。Session loop 退出而未回复时，等待方得到 `InternalAgentDied`。[R6]

`Event` 只有 `id` 和 `msg`，没有序号。普通事件经 `send_event_raw_with_persistence` 先持久化再投递；接收通道关闭时投递端只记录丢弃日志。`queued_event_count` 只是有限 drain 前的快照，要求调用方持有唯一 reader。由这些证据不能承诺消费者侧不丢、不重、严格全序、断线重放或慢消费者有界内存。[R3、R6、R11、R19]

### 4. 失败、取消、关闭和恢复的一致性

正常完成时，`on_task_finished` 先核对活动 Turn 和 `turn_context` 身份，再取走 task、detach JoinHandle、记录输入和指标、发终态、清活动槽并 flush。旧任务迟到完成若身份不匹配，不能走当前 Turn 的正常终态结算。[R10]

中断先取消 `CancellationToken`，最多等待 100ms，超时调用 `JoinHandle::abort`，再执行 `SessionTask::abort` 清理。中断路径还处理待记录输入、审批和补充输入等待者、Hook、历史标记与 flush，之后发布 `TurnAborted`。100ms 是强制中止前的配置，不是实测取消完成时延。[R9、R10、R14、R15]

Shutdown 设置 `shutting_down`，停止 prewarm，中止任务和 realtime，处理延期输入，关闭 Hook、后台进程、code mode、MCP 等服务，等待审批和启动写入，运行 session-end 生命周期，再关闭持久化，最后投递 `ShutdownComplete`。ThreadManager 的全局有界等待把结果分为 completed、submit_failed、timed_out；只有完成的从注册表移除，超时不等于资源已释放。[R4、R8]

冷恢复通过 `InitialHistory` 新建 live Session，不自动恢复旧进程中的 Tokio task。`recover_turn_if_idle` 是显式续跑，保留原 Turn ID，不增加用户输入。挂起路径不发根 Turn 的普通终态，成功只确认根执行停止、历史 flush 和 writer 关闭；调用方还需完成整棵树清理。进程崩溃时哪些命令已持久化、是否自动续跑，本案例没有证据支持统一保证。[R3、R4、R13、R14、R18]

### 5. 审批和补充输入

审批请求先把 oneshot 等待者注册到活动 Turn 的 `TurnState`，再发布请求事件。`PendingApproval` 保存 originating Turn ID；当前 servicing Turn 可以不同。`Op::ExecApproval` 可携带 expected Turn ID，存在时只有匹配才移除等待者；`notify_approval` 无 expected ID 时按 approval ID 在当前活动 Turn 中取出。重复、过期或未知回复找不到等待者，只记录警告，不会再次唤醒已消费的 oneshot。同 ID 新等待者覆盖旧等待者也记录警告。[R6、R8、R9]

补充输入事件带 `turn_id` 和 `call_id`，但当前同步 `prompt_user` 等待者按 Turn 的 `sub_id` 注册；回复一次性移除。未知或重复回复记录警告。审批通过只唤醒对应执行等待点，工具自己的准入和校验仍由执行链负责，Runtime 不直接替工具放行。[R6、R9、R16]

异步用户消息是另一类可观察项：静态测试预期它产生 ItemStarted/ItemCompleted，而 Turn 继续到后续模型请求和 TurnComplete，不能把“发出异步消息”当成 Turn 终态。[R17]

### 6. 场景和失效后果

- 同 Session 并发输入：静态测试允许任意一个 Started、另一个 Steered，两者 Turn ID 相同，最终两次模型请求包含两条消息。该预期不支持固定先来先服务或公平性。[R13]
- draining：直接 start 和 start-if-idle 返回 `ServerDraining`，没有模型请求，拒绝内容不进入后续请求。[R13]
- 慢事件消费者：Submission 背压与 Event 队列是不同通道；慢事件消费者不会经由 Event 队列容量直接阻塞同类的 Submission 有界发送。无界 Event 积压可能增加内存，这是调研推断，不是实测容量结论。[R6]
- 重复或迟到审批/输入：没有等待者时只警告；副作用是否已在更下层发生不能由路由层单独判断。[R6、R9]
- 启动取消：静态测试预期 drop 启动 Future 后清理 writer 和注册表，失败后可以再次恢复；这不等于任意进程崩溃都自动清理。[R18]
- 多 Thread 关闭：并发等待减少串行关闭时间，但超时项保留注册，部署方仍需重试或检查。[R4]

### 7. 可提炼的需求方向，不是本项目已确认需求

该实现提供了以下候选机制证据：分离命令入队和执行准入；为 Session 建立单活动槽；让 Turn、Submission、审批和补充输入使用不同关联维度；让拒绝输入不产生设置或历史副作用；让旧任务完成通过身份检查失效；让关闭包含执行、交互等待者、后台资源和持久化；把冷恢复、显式续跑和挂起移交分开。是否成为本项目需求及其质量目标，留待专题综合。

### 8. 效果评价线索

固定源码提供 `TurnComplete` 的开始/结束时间、持续时间和首 token 时间，任务模块还有 active Turn gauge、Turn E2E duration 等遥测入口；`queued_event_count` 可提供有限事件队列快照。这些是测量点，不是已采集数据。[R3、R10、R11]

| 候选维度 | 指标定义与计算 | 对象、单位、方向 | 基线、样本、分组与汇总 | 成本与候选判定 |
| --- | --- | --- | --- | --- |
| 命令正确性 | 按 Submission/Turn 统计 received、admitted、started、terminal；拒绝输入历史副作用数 | 命令/ Turn，计数，错路由和副作用越低越好 | 对照无准入分层或单一返回值；覆盖并发 start/steer、draining、重复提交，按拒绝原因分组，先报总数再报冲突对 | 需命令日志和历史检查；任何错路由或拒绝输入副作用先阻断效率比较 |
| 事件正确性 | 生产者事件与唯一 reader 消费记录比对丢失、重复、乱序；终态前持久化检查 | Turn/事件流，计数，异常越低越好 | 对照仅内存直发；覆盖慢消费者、receiver 关闭和多次 drain；按 EventMsg 与 Turn 分组 | 需要额外事件封装和受控运行；当前无事件序号，实验必须另加观察标识，不能声称原生支持精确检测 |
| 调度等待与公平性 | admitted 时间减 received 时间；各并发提交者等待分布和最大饥饿 | Submission，ms，尾延迟和饥饿越低越好 | 对照单活动槽无 steer；固定到达率和输入大小，按 Started/Steered 分组，报中位数、P95/P99 和最大值 | 需要时钟和负载生成；一次“一个 Started 一个 Steered”不能评价公平 |
| 取消与终态 | 收到 Interrupt 到 TurnAborted、执行槽释放、资源清理分别计时；检查终态唯一性 | Turn，ms 与计数，时延和重复终态越低越好 | 对照仅 `JoinHandle::abort`；覆盖模型等待、长工具、审批等待和 Hook 清理，按取消阶段汇总 | 需受控阻塞点；100ms 只作配置分组，不能作通过阈值 |
| 清理与恢复 | 关闭后残留 task/process/writer/注册项计数；恢复后 Turn ID、历史和重复副作用比对 | Session/Thread，计数，残留和误恢复越低越好 | 对照无显式 shutdown；覆盖正常、超时、启动 drop、挂起和替换 Runtime，按失败注入点分组 | 需资源清单和持久历史读取；超时项必须继续跟踪，不能记为已清理 |
| 审批路由 | 请求、有效回复、未知/重复回复、错误 Turn 拒绝和取消清理计数 | approval/input waiter，计数，误唤醒越低越好 | 对照只按 call ID 的全局映射；覆盖并发 Turn、迟到和重复回复，按审批类型分组 | 需可控 oneshot 与事件观察；先验证零误唤醒，再比较等待时间 |
| Runtime 附加成本 | 有无事件持久化、准入回复和关闭屏障时的 CPU、内存和时延差 | Turn/Session，ms、字节、CPU 时间，开销越低越好 | 同模型和工具脚本做 A/B；按事件量、队列长度和 Thread 数分组，报告分布 | 测量会改变调度和持久化；无界队列必须同时报告积压峰值 |

这些判定规则是候选评价设计线索，未执行，也没有数值结论。

## 技术方案系统分析

### 实现定位与分层

```text
Composition Root / app-server
  -> ThreadManager：依赖组合、Thread 注册、恢复、批量关闭
    -> CodexThread：单 Thread 公共命令、事件和生命周期外观
      -> SessionIo：Submission/Event 通道、路由回复、loop termination
        -> submission_loop：命令分派、pending work、关闭
          -> Session：配置、历史、活动槽、等待者和服务
            -> SessionTask：Turn 执行、取消清理、完成结算
```

`core-api` 是便利导出层；app-server 是传输适配层。核心闭环在 Session 与 SessionTask，不在 app-server。[R1—R12]

### 端到端命令事件流

```text
调用方提交 TurnInputRequest
  -> SessionIo 生成 Submission ID 并等待有界队列发送
     [发送成功 = 已接收]
  -> submission_loop 取出 Submission，进行 start/steer 路由
     [Started / Steered = 已准入；NotSubmitted = 拒绝]
  -> 建立 ActiveTurn / RunningTask，发布 TurnStarted
     [TurnStarted = 已开始]
  -> SessionTask 调用相邻模型、工具、上下文和事实服务
       -> 需要审批时注册 oneshot，再发 ApprovalRequest
       <- Op::ExecApproval / PatchApproval 按 ID 一次性解决
  -> 完成或取消结算、记录历史、flush
  -> TurnComplete / TurnAborted
     [Turn 已结束]
  -> next_event 将事件交给唯一读者或 app-server listener
```

[R3、R5、R6、R8—R12]

### 状态与事实持有

ThreadManager 持有 live Thread 注册表和共享服务；Session 持有配置、历史、输入队列、活动 Turn 和运行服务；ActiveTurn 持有 Turn ID、admitted/finishing、RunningTask 和 TurnState；RunningTask 持有取消令牌、JoinHandle、TurnContext 和执行 guard；TurnState 持有审批、补充输入、权限和动态工具等待者。[R4、R7、R9]

普通事件在投递前进入持久化路径，后续请求可使用已记录事实；瞬时 Event 本身不是唯一事实索引。终态前 flush 是为了让收到终态的读者能重读历史，但 flush 错误只记录警告的路径仍存在，不能概括成无条件持久化成功保证。[R6、R10]

### 调度、审批和终态的关键策略

- 单活动槽配合 start/steer，将同 Session 并发转化为启动或注入现有 Turn，而不是并行运行两个 SessionTask。
- 有界 Submission 将接收侧背压暴露给提交者；无界 Event 把消费积压风险留在事件侧。
- 审批和输入通过活动 Turn 的等待者表跨执行与外观传递，不涉及终端 I/O。
- 任务终态通过活动槽和 `Arc::ptr_eq` 身份检查防止旧完成结算新 Turn。
- 取消有协作令牌、强制 abort 和任务自定义清理三层；终态等待清理完成，而非收到 Interrupt 就立即发布。
- 挂起与普通中断使用不同终态策略，避免把待移交 Turn 错记为完成或 abort。

以上均为源码机制归纳。[R3、R6、R8—R10、R13—R16]

### 方案如何解决问题

准入回复让调用方不必先读状态再猜是否启动，减少检查与启动之间的竞争；活动槽和任务身份检查限制跨 Turn 干扰；审批 oneshot 使每个有效回复只唤醒一个等待者；终态前清理和持久化屏障把“逻辑结束”和“资源已收尾”连接起来；显式恢复避免把加载历史误当成自动重跑旧任务。[R3、R6、R9、R10、R13—R15]

### 代价、替代路径与边界

**调研推断**：单活动槽简化同 Session 一致性，但把并行需求推向 steer 或多个 Thread；准入状态、finishing 和迟到完成增加状态机复杂度。无界 Event 简化生产者投递，却把慢消费者内存压力留给部署方。100ms 后强制 abort 限制协作取消等待，但任务自定义 `abort`、Hook 和持久化仍可能延长终态。注册表与 `Arc` 所有权分离支持延迟清理，同时要求按对象身份移除，避免误删同 ID 替代 Runtime。支撑事实见 R3、R4、R6、R9、R10。

项目特定选择包括 UUIDv7 Submission/Turn ID、容量 512、100ms 取消宽限、Tokio channel 和具体事件枚举；它们不是跨项目必须复制的接口。可独立成立的机制是准入分层、身份校验、一次性等待者和分阶段清理。

## 推断与假设

1. **调研推断**：无界 Event 队列在持续慢消费者下可能造成内存增长。需要受控生产/消费速率和堆内存测量，当前没有容量结论。
2. **调研推断**：单活动槽有利于避免同 Session 写状态竞争，但不能据此证明所有共享服务都没有跨 Thread 竞争。
3. **未验证假设**：调用方能始终维持唯一事件 reader。接口注释要求这一点，但本案例未审计所有接入端。
4. **未验证假设**：进程崩溃后可由持久历史安全判断每个已接收命令的最终状态。事件先持久化再投递不覆盖所有命令阶段，需要崩溃点注入证据。
5. **未验证假设**：公平性、取消及时性、事件不丢不重和恢复一致性满足任何数值目标。当前只有静态机制和测试预期。

## 失败、差异与限制

- 未执行任何第三方运行验证；所有测试结论仅为静态预期。
- 固定 Blob 的 promisor 网络补取曾失败，`thread_manager/registry.rs` 和 `shutdown.rs` 未读；跨文件搜索也曾因此中止。已成功读取的 `thread_manager.rs` 公共实现不受此缺口替代。
- `protocol_v1.md` 自己声明代码可能不完全匹配规范；其中旧 Task/Turn 基数和 Interrupt 示例不能直接作为当前行为。
- 未展开 app-server 完整外部协议、订阅、重放、断线重连、认证或多客户端语义，因此不能由 listener 的局部代码推出传输可靠投递。
- 未读 Tools、Session 存储、Context 和 Model 内部算法；只确认 Runtime 交界和持久化顺序。
- 未找到可直接支持全局公平性、严格事件全序、消费者不丢不重、取消实测时延、进程崩溃自动恢复或容量上限的证据。
- 审批与补充输入的重复/未知回复有源码警告路径，但本次直接测试未覆盖所有重复、过期和跨 Turn 竞争组合。

## 范围变化与停止

没有新增来源、资料类别或研究问题，也没有进入设计。固定树筛查和直接相关候选处置已登记；在同一来源内补读了 `state/turn.rs`、直接测试和有限的 app-server 适配段，均属于计划允许的资料。

停止原因：核心外观、端到端命令事件流、并发与背压、审批和补充输入、取消、关闭、恢复及清理已有直接证据；继续阅读工具策略矩阵或完整外部协议不会增加本次 Runtime 交界的关键答案。两个辅助 Blob 无法取得和未运行验证保留为明确缺口，因此本案例状态保持“调研中”，不声明整个 Codex 来源已完全覆盖。

## 汇入专题的结论

可供专题综合的候选机制，详细实现链见[技术方案系统分析](#技术方案系统分析)：

1. 将命令入队、路由准入、TurnStarted 和 Turn 终态作为不同可观察阶段。
2. 使用 Session 级活动槽协调 start 与 steer，并让 pending/admitted/finishing 可区分。
3. 分离 Thread、Submission、Turn、root Turn、审批和补充输入的关联 ID；Event.id 不承担唯一事件序号职责。
4. 拒绝输入时不记录、不进入执行队列、不应用设置；已入队命令不因回复 waiter 消失而自动撤销。
5. 使用有界命令通道传播接收背压，同时单独评估无界事件通道的慢消费者代价。
6. 用 originating Turn、可选 expected Turn 和一次性 oneshot 等待者路由审批与补充输入，未知或重复回复不重复解决。
7. 旧任务完成必须通过活动槽和对象身份检查，不能结算替代它的新 Turn。
8. 取消组合协作令牌、有限宽限、强制 abort、自定义清理、等待者清理和终态发布；配置宽限不等于取消时延保证。
9. 关闭区分执行停止、后台资源清理、持久化关闭和 ShutdownComplete；批量关闭超时不等于清理完成。
10. 区分冷加载、显式恢复同 Turn、挂起移交和进程崩溃，不把历史恢复自动等同于任务恢复。
11. 效果评价先检查错路由、重复终态和残留资源，再比较等待、取消时延和 Runtime 附加成本；静态测试不能替代这些运行测量。
