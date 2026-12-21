# Codex Agent SDK 案例研究

## 基本信息

- 项目名称：OpenAI Codex
- 仓库地址：https://github.com/openai/codex
- 许可证：Apache License 2.0，[固定版本许可证](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/LICENSE)
- commit SHA：`bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`
- 调研日期：2026-12-11
- 关联 Topic 与研究计划：[AGENT-006 Agent SDK 需求调研](../../../topics/AGENT-006-SDK-REQUIREMENTS/00-research-plan.md)
- source_id：`codex`
- 状态：调研中；已完成固定树筛查和可读资料的定向选读，关键 Blob 缺口使本来源不能判定为完成覆盖

## 研究问题与范围

本案例回答计划中的八个问题，重点比较三种交界：直接嵌入 Rust `core`/`core-api`、使用类型化 app-server 客户端，以及 TypeScript SDK 管理本地 Codex CLI 子进程。固定树还存在 Python SDK 和 Python 运行时包，但其正文 Blob 不可用，因此只登记包结构，不写公共 API 或行为结论。

允许使用固定 commit 的源码、直接相关测试源码和仓库内官方文档。app-server 与 protocol 只读解释 SDK 边界所需的部分，不展开完整传输、认证、部署或内部 Agent 算法。既有 [Codex Agent Runtime 案例](agent-runtime.md)只用于定位；本文的事实均重新读取固定版本正文，不继承其覆盖结论。

2026-12-11 核对本地 `external/codex`：`HEAD` 等于固定 SHA，固定对象类型为 `commit`，`git status --short` 无输出。工作树采用稀疏或部分检出，`sdk/` 下目标文件不在工作树中；固定树能列出文件不等于 Blob 正文可读。所有 Git 读取均设置 `GIT_NO_LAZY_FETCH=1`，没有为补取 Blob 改写对象库。

## 来源与永久链接

以下链接均固定到 `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`。正文证据来自实际读取的 Git Blob，而非搜索摘要。

- TypeScript：[README](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/README.md)、[`Codex`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/src/codex.ts#L11-L39)、[`Thread`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/src/thread.ts)。
- Rust 核心：[`core` 导出](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/lib.rs#L1-L322)、[`core-api` 外观](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core-api/src/lib.rs#L1-L176)、[`CodexThread`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/codex_thread.rs#L240-L380)、[`ThreadManager`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_manager.rs#L190-L292)。
- 核心协议：[`Op`、`Event` 与 `EventMsg`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/protocol.rs#L702-L850)、[`TurnInputSubmission`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/turn_input.rs#L320-L410)。
- app-server 交界：[客户端 README](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server-client/README.md)、[客户端实现](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server-client/src/lib.rs#L100-L320)、[turn/start 转换](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/turn_processor.rs#L709-L855)。
- 文档：[Rust 导航](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/README.md)、[旧协议说明](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/docs/protocol_v1.md)。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对，加定向选读；不是完整来源覆盖。
- 固定树读取日期：2026-12-11。
- 固定版本目录或树清单：仓库根目录、`sdk/`、`sdk/typescript/` 及其 `src/`、`tests/`、`samples/`；`sdk/python/` 及其 `src/openai_codex/`、`generated/`、`docs/`、`examples/`、`tests/`；`sdk/python-runtime/` 及其包目录；`codex-rs/`、`core/src/`、`core-api/`、`protocol/src/`、`exec/`、`app-server-client/`、`app-server-remote-client/`、`app-server-protocol/` 及 `protocol/v2/`、`app-server/src/request_processors/`、`thread-manager-sample/`、`docs/`、根 `docs/`。
- 目录不可用时的发现方法与覆盖限制：通过固定 SHA 的 tree 对象筛查，再逐文件读取 Blob。大量 Blob 不在本地；禁用延迟抓取后返回 `bad object` 或 `unable to read`。尝试用 WebFetch 和只输出到标准输出的 `curl` 读取同一固定 commit 的 GitHub 正文，分别因网络限制和连接重置失败。没有切换版本，也没有把文件名当作实现证据。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `sdk/` 固定树 | 1、5 | 采用（目录事实） | 存在 `typescript/`、`python/`、`python-runtime/`；只证明包布局 |
| TypeScript `README.md` | 1—6 | 采用 | 安装、Node.js 要求、CLI 子进程与 JSONL、运行、恢复、配置；R1 |
| TypeScript `codex.ts`、`thread.ts` | 1—6 | 采用 | 可读的外观、输入、事件聚合、失败与资源清理入口；R2、R3 |
| TypeScript `index.ts`、`exec.ts`、`events.ts`、`items.ts`、各 options 文件、`outputSchemaFile.ts` | 1—6 | 排除并留缺口 | 固定树存在，所试 Blob 均不可用；无法确认完整导出、进程生命周期、事件字段和取消实现 |
| TypeScript `package.json`、`tsup.config.ts`、`tsconfig.json` | 4、5 | 排除并留缺口 | Blob 不可用；包版本、依赖、发布文件和构建入口未验证 |
| TypeScript `tests/` | 3—6、8 | 排除并留缺口 | `runStreamed.test.ts`、`run.test.ts`、`abort.test.ts`、`exec.test.ts`、`codexExecSpy.ts` 的 Blob 不可用；其余测试未读，不能登记测试预期 |
| TypeScript `samples/` | 2、3、5 | 排除并留缺口 | `basic_streaming.ts` Blob 不可用；其余示例未读。README 示例可读，但不等于示例文件已覆盖 |
| Python `pyproject.toml`、README、`src/openai_codex/` 与 `generated/` | 1—6 | 排除并留缺口 | 所试 manifest、公共入口、同步/异步客户端、模型、错误、运行、路由、重试、生成绑定等 Blob 均不可用；只保留文件名线索 |
| Python `docs/`、`examples/` | 2—6、8 | 排除并留缺口 | 三份 docs 和 examples README 的 Blob 不可用；示例目录树存在，但正文未读 |
| Python `tests/` | 3—6、8 | 排除并留缺口 | 公共签名、异步行为、契约生成测试的 Blob 不可用；其余文件名不构成测试覆盖 |
| `sdk/python-runtime/` | 1、5 | 排除并留缺口 | manifest、README、构建脚本和包入口未读；所试 README 与包入口 Blob 不可用，不推断二进制分发机制 |
| `core/src/lib.rs`、`core-api/src/lib.rs` | 1、2、4、5 | 采用 | 进程内 Rust 公共导出与重导出外观；R4、R5 |
| `core-api/Cargo.toml` 及 SDK 相关 Rust manifest | 5 | 排除并留缺口 | `core-api/Cargo.toml` Blob 不可用；未由 Workspace 依赖表推定独立发布方式 |
| `core/src/codex_thread.rs` | 2—6 | 采用（定向） | 提交、准入、恢复、挂起、事件读取与关闭；R6 |
| `core/src/thread_manager.rs` | 1、2、4—6 | 采用（定向） | 构造参数、创建结果、恢复、按身份移除和批量关闭；R7 |
| `core/src/session/submission.rs`、`session/mod.rs` | 2—6 | 采用（定向） | 命令信封、回复通道、队列所有权、审批等待者；R8、R9 |
| `protocol/src/protocol.rs`、`turn_input.rs` | 2—6 | 采用（定向） | 命令、事件、关联 ID、终态、准入和兼容别名；R10 |
| `app-server-client/README.md`、`src/lib.rs` | 1—6、8 | 采用（限 SDK 边界） | 进程内、远程和 Cloud 外观，请求、事件、服务器请求回复、错误和关闭；R11、R12、R16 |
| `app-server-remote-client/src/` | 1、3—6 | 排除并留缺口 | 固定树存在但所试 Blob 不可用；仅使用 app-server-client 中直接可见的委托与测试，不展开传输实现 |
| `app-server-protocol/src/` 与 `protocol/v2/` | 2—5 | 排除并留缺口 | 已筛查目录；所试公共导出和类型 Blob 不可用。app-server 处理器中实际出现的类型可作局部事实，不能代替完整协议定义 |
| app-server `turn_processor.rs`、`thread_lifecycle.rs`、`thread_input.rs` | 1—6 | 采用（限转换边界） | 外部输入到 Core、事件监听、终态、关闭与输入所有权；R13—R15 |
| app-server 其余认证、连接、重放、部署和内部算法 | 1、3、6 | 排除 | 非目标；监听器局部出现 replay 不等于已经研究重放或断线恢复 |
| `exec/src/`、`thread-manager-sample/` | 1—6 | 排除并留缺口 | 固定树存在；所试 JSONL 事件、exec 实现和 Rust 示例 Blob 不可用，无法补齐 TypeScript 到 Core 的完整转换 |
| Core 直接测试 | 3—6、8 | 采用（静态、定向） | 准入、并发、审批、中断、启动取消和所有者取消；R17—R20；未执行 |
| `codex-rs/docs/protocol_v1.md` | 1—4 | 采用（限术语与兼容线索） | 文档明确提示代码可能不完全匹配；当前行为以源码为准；R21 |
| 根 `docs/` 的 CLI、认证、安装等文档 | 无直接新增证据 | 排除 | 已筛查目录；本案例已有 SDK README 和固定源码，未扩展到完整产品文档 |
| Model、Tools、Context、Session 存储算法及完整 Provider 协议 | 非目标 | 排除 | 只保留解释 SDK 调用、事件和资源边界所需的内容 |

没有新增来源、资料类别或研究问题。补读的 app-server-client 与直接 Core 测试均属于计划允许的固定源码和测试资料。

## 术语与阅读约定

- **SDK（软件开发工具包）**：这里指应用以编程方式驱动 Codex Agent 的外观。TypeScript `Codex`/`Thread`、Rust `core-api` 和 app-server-client 属于不同层，不因同仓库就拥有相同契约。
- **Thread**：一次可持续对话的标识与调用上下文。TypeScript `Thread` 是调用方内存对象；Rust `CodexThread` 还包装 live Session 和 I/O；二者不能直接等同。
- **Turn**：一次由输入触发、具有开始和终态的运行单元。TypeScript `Turn` 是已完成的聚合结果，Rust 的 Turn 还出现在准入与事件中；本案例不把 Turn 改名为 Run。
- **准入（admission）**：Core 决定输入是启动新 Turn、注入活动 Turn，还是拒绝。`Started`/`Steered` 不表示模型采样或整次 Turn 已完成。
- **JSONL**：每行一个 JSON 值的文本格式。TypeScript README 说明它经 CLI 的 stdin/stdout 交换事件；具体进程启动和读循环源码未读。
- **app-server**：把核心能力适配为请求、通知和服务器反向请求的服务层。`InProcessAppServerClient` 在同一进程内保留这套语义，不直接暴露 `CodexThread`。
- **ServerRequest**：服务端发给客户端、要求客户端回复的请求，例如静态测试中的补充输入。它与只播通知的 `ServerNotification` 不同。
- **Lagged**：事件类型中的滞后标记，携带跳过量。本地消费队列无界不代表上游所有阶段都绝不跳过事件。
- **运行事实**：实际构建或执行得到的观察。本案例没有运行事实；下文“测试显示”均指测试源码中的断言和等待条件。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R1 [`sdk/typescript/README.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/README.md) | 全文 | 文档事实 | 包安装、Node.js 18+、CLI 子进程与 JSONL、连续 Turn、流式事件、恢复、环境与配置覆盖 |
| R2 [`sdk/typescript/src/codex.ts`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/src/codex.ts#L11-L39) | 全文 | 源码事实 | `Codex` 持有 `CodexExec` 和选项；`startThread`/`resumeThread` 创建 `Thread` |
| R3 [`sdk/typescript/src/thread.ts`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/src/thread.ts#L10-L145) | 全文 | 源码事实 | 输入规范化、逐行 JSON 解析、Thread ID 更新、事件聚合、普通 `Error` 和 schema 清理 |
| R4 [`core/src/lib.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/lib.rs#L1-L322) | 1—322 | 源码事实 | Rust 核心导出；禁止库代码直接打印 stdout/stderr；旧 Conversation 名称为 deprecated alias |
| R5 [`core-api/src/lib.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core-api/src/lib.rs#L1-L176) | 全文 | 源码事实 | 重导出 `CodexThread`、`ThreadManager`、`Op`、`EventMsg` 等，并导出配置、认证和扩展类型 |
| R6 [`core/src/codex_thread.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/codex_thread.rs#L500-L724) | 240—380、500—724、766—864、983—1020、1182—1200 | 源码事实 | 单 Thread 公共命令、输入准入、显式恢复、挂起、事件 reader 和关闭 |
| R7 [`core/src/thread_manager.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_manager.rs#L1840-L1907) | 190—292、377—460、1520—1585、1681—1785、1840—1907 | 源码事实 | `NewThread`、启动选项、冷恢复、注册项身份与关闭报告 |
| R8 [`core/src/session/submission.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/submission.rs#L1-L75) | 全文 | 源码事实 | `Submission` 信封、命令类别、Turn 输入回复通道和追踪字段 |
| R9 [`core/src/session/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/mod.rs#L1280-L1400) | 478—530、1280—1400、3600—3750；另用定位结果核对 801—802 与 3239—3240 | 源码事实 | 有界 Submission、无界 Event、已入队命令不随 waiter 撤销、审批等待者先注册再发事件 |
| R10 [`protocol/src/protocol.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/protocol.rs#L1537-L1625)、[`turn_input.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/turn_input.rs#L320-L410) | `protocol.rs` 702—850、1537—1625、2491—2545、4764—4825；`turn_input.rs` 320—410 | 源码事实 | 命令、事件信封、开始/完成/中止负载、审批命令、准入结果与 serde 别名 |
| R11 [`app-server-client/README.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server-client/README.md) | 全文 | 文档事实 | 进程内 app-server 外观、初始化、类型化通道、背压和有界关闭 |
| R12 [`app-server-client/src/lib.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server-client/src/lib.rs#L100-L320) | 100—320、421—580、580—820 | 源码事实 | 启动能力、三种客户端变体、请求与通知、服务器请求回复、事件读取和关闭 fallback |
| R13 [`turn_processor.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/turn_processor.rs#L709-L855) | 709—855 | 源码事实 | 外部输入和设置转 `TurnInputRequest`，调用 Core，返回 `TurnStatus::InProgress` |
| R14 [`thread_lifecycle.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/thread_lifecycle.rs#L525-L664) | 525—664、900—984 | 源码事实 | 消费 Core 事件、终态摘要、10 秒关闭等待、延迟卸载与按身份清理 |
| R15 [`thread_input.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/thread_input.rs) | 全文 | 源码事实 | 对特定子 Agent 拒绝直接 app-server 输入，说明 SDK 边界仍受 Core 所有权约束 |
| R16 [`app-server-client/src/lib.rs` 内联测试](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server-client/src/lib.rs#L1740-L1865) | 1340—1395、1740—1900、1900—2135 | 源码事实 | 通知排队、远程 transcript 保留与 Lagged、服务器请求回复、断线事件、三类类型化错误 |
| R17 [`turn_input_submission.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/turn_input_submission.rs#L1680-L1975) | 623—748、1680—1975 | 源码事实 | draining 拒绝不产生模型请求或历史内容；并发 start/steer 关联同一 Turn；拒绝不应用设置 |
| R18 [`approvals.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/approvals.rs#L1966-L2156) | 1966—2156 | 源码事实 | 审批事件按 ID 回复后继续到完成；未读完整工具策略矩阵 |
| R19 [`abort_lifecycle.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/abort_lifecycle.rs#L1-L187)、[`abort_tasks.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/abort_tasks.rs#L1-L105) | abort_lifecycle 全文；abort_tasks 1—105、618—825 | 源码事实 | 中断事件、清理回调先于终态、回调一次、挂起树保留未完成 Turn |
| R20 [`startup_cancellation.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/startup_cancellation.rs#L45-L160)、[`managed_threads_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/managed_threads_tests.rs#L28-L215) | 启动测试前两项；managed 前三项 | 源码事实 | 启动 Future drop、失败释放 writer、所有者取消与历史保留 |
| R21 [`codex-rs/README.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/README.md)、[`docs/protocol_v1.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/docs/protocol_v1.md) | 两份全文 | 文档事实 | 官方导航、SQ/EQ、非唯一 Event ID、旧 Task/Turn 模型、v1 标签别名；规范可能与代码有差异 |

## 运行验证

未运行 Codex 构建、脚本、测试、示例、服务或真实模型，也未安装工具。原因是本任务只授权固定版本静态取证。测试源码中的断言不表示测试已通过，也不形成事件可靠性、取消时延、恢复一致性、性能、兼容性或资源上限的运行结论。没有运行输出文件。

## 对研究问题的回答

### 1. 调用方与能力边界

固定版本同时提供多条编程入口：

1. Rust 调用方可由 `ThreadManager` 创建并持有 `CodexThread`，直接提交 `Op` 或 `TurnInputRequest`，再读取 `Event`。`core-api` 主要重导出 core、protocol、配置、认证和扩展类型，没有另建一套调度外观。[R4—R10]
2. `InProcessAppServerClient` 在进程内启动 app-server，保留 `ClientRequest`、`ClientNotification`、`ServerRequest` 和 `ServerNotification` 语义。上层 `AppServerClient` 还统一委托 InProcess、Remote 和 Cloud 三种变体；本案例只核对了公共委托和有限测试，没有展开后两者的传输或部署。[R11、R12、R16]
3. TypeScript `Codex` 面向 Node.js 应用，README 明确说它启动 Codex CLI，并经 stdin/stdout 交换 JSONL。调用方不接触 Rust `Session`、`Op` 或 oneshot 回复通道，而接触 `Thread`、`Turn` 和异步事件流。[R1—R3]
4. Python 包在固定树中存在，但正文不可读，不能判断它属于本地进程管理、远程客户端还是其他形态。[资料发现与覆盖记录](#资料发现与覆盖记录)

这些入口都指向既有 Agent 能力，而不是让 SDK 重新实现模型或工具闭环。Rust `core` 明确禁止直接输出到 stdout/stderr；TypeScript 的终端 I/O 位于 CLI 适配边界。app-server 的 `turn/start` 也调用 `CodexThread::start_or_steer_turn`，没有绕过 Core 准入。[R4、R13]

### 2. 公开对象和操作契约

TypeScript 可读外观以两个类组织：

- `Codex` 保存进程适配器和全局选项，提供 `startThread` 与 `resumeThread`。
- `Thread` 保存可空 Thread ID、客户端选项和线程选项，提供 `run` 与 `runStreamed`。新 Thread 的 ID 在收到 `thread.started` 后填入；恢复路径则从给定 ID 构造。
- 输入是字符串，或 `text`/`local_image` 项组成的数组。文本用两个换行连接，图片路径另交给进程适配器。
- `run` 返回 `Turn { items, finalResponse, usage }`；`runStreamed` 返回包含 `AsyncGenerator<ThreadEvent>` 的对象。没有独立的 Run 句柄出现在已读 TypeScript 外观中。[R2、R3]

Rust 直接入口的对象更细：`ThreadManager` 管创建与注册，`NewThread` 同时返回 Thread ID、`Arc<CodexThread>` 和首个 `SessionConfiguredEvent`，`CodexThread` 提供提交、准入、恢复、关闭和事件读取，`TurnInputSubmission` 区分 `Started`、`Steered`、`Accepted` 与 `NotSubmitted`。[R6—R10]

app-server-client 则选择通用请求外观：`request` 返回原始结果信封，`request_typed<T>` 解码成功响应，`notify` 发通知，`next_event` 读取事件，`resolve_server_request`/`reject_server_request` 回应服务端请求。它让进程内调用仍服从 app-server 契约，而不是把 Core 类型原样交给上层。[R11、R12]

### 3. 调用、事件和失败的可观察语义

TypeScript 的两种结果读取方式共享同一事件生成器：

- `runStreamed` 让调用方逐个消费事件；每条文本经 `JSON.parse` 后用 TypeScript 类型断言视为 `ThreadEvent`，已读代码没有运行时 schema 校验。解析失败会抛出包含原始行的 `Error`。
- `run` 消费到结束，收集 `item.completed`，以最后一个已完成 `agent_message` 的文本作为 `finalResponse`，保存 `turn.completed` 的 usage。收到 `turn.failed` 后停止聚合并抛出只含 message 的新 `Error`，已读代码没有保留原始错误对象或结构字段。
- `thread.started` 同时是对外事件和 Thread 内存状态的来源；`turn.completed` 中缺失的 `cache_write_input_tokens` 被补为 0。这个默认补齐是 SDK 表示层的转换，不应反推 Core 始终产生该字段。
- 输出 schema 的 `cleanup` 放在事件生成的 `finally` 中，因此正常结束和异常退出都会进入该清理回调；临时文件如何创建、底层进程何时销毁取决于未读的 `outputSchemaFile.ts` 与 `exec.ts`。[R3]

Core 和 app-server 暴露了更细的阶段。Submission 成功发送只说明进入有界队列；`Started`/`Steered` 只说明 Core 接受输入；`TurnStarted`、`TurnComplete`/`TurnAborted` 是后续事件。已入队的 Turn 输入不会因调用方 drop 回复 waiter 而撤回，Session loop 退出而未回复时返回 `InternalAgentDied`。app-server 把这些准入结果转成 `TurnStartResponse`，其中新 Turn 的初始状态为 `InProgress`。[R6、R8—R10、R13]

不能把任何一层概括为 exactly-once 或完整重放保证：

- Core `Event.id` 是与 Submission 关联的 ID，不是唯一事件 ID 或序号；`EventMsg` 使用可扩展枚举。[R10、R21]
- Core 的 Submission 通道有界，Event 通道无界；事件接收端关闭时发送路径记录丢弃日志。慢消费者内存增长是风险推断，不是实测结论。[R9]
- app-server-client 的调用方事件队列无界，以免未读通知阻塞请求响应；但事件模型仍有 `Lagged { skipped }`。远程背压测试的源码预期允许一个命令输出增量由 Lagged 表示，同时按顺序保留 agent message delta、item completed 和 turn completed。这个静态预期只适用于所读客户端路径，不能推广到 TypeScript JSONL。[R11、R12、R16]
- 远程客户端测试包含显式 `Disconnected` 事件；本次没有读到自动重连、请求重试或结果恢复承诺。[R16]

### 4. 配置、扩展、错误与版本演进

TypeScript README 说明三层配置关系：默认继承 Node.js 环境，调用方可用 `env` 完全控制传入环境，SDK 再注入自身需要的变量；`baseUrl` 转成 CLI 配置覆盖。结构化 `config` 展平为点路径和 TOML 字面值，原始 `configOverrides` 原样追加且优先于结构化配置，SDK 管理项与线程选项最后应用。这里的优先级是固定版本文档事实；参数序列化和 CLI 实际接收未由源码或运行复核。[R1]

错误表达随边界变化：

- TypeScript 已读代码把 JSON 解析失败和 Turn 失败都变成普通 `Error`，Turn 失败只保留 message。[R3]
- app-server 将 Core 的 `InvalidRequest` 映射为 invalid request，将其他提交错误映射为 internal error；`ServerDraining` 有专门错误路径。[R13]
- app-server-client 内联测试构造并核对 `TypedRequestError::Transport`、`Server`、`Deserialize`：分别关联传输 I/O、带 method/code/data 的服务端错误和响应反序列化错误。类型定义所在 Blob 未读，因此只确认测试展示的变体字段和格式，不补写完整错误枚举。[R16]
- Core 直接接口使用 `CodexResult`，审批、取消和拒绝原因仍有独立类型；把这些类型压缩为字符串会丢失调用方可处理的语义。[R6—R10]

兼容线索包括：旧 Conversation 名称保留为 deprecated alias；`EventMsg::TurnStarted` 和 `TurnComplete` 在 v1 序列化为 `task_started`/`task_complete`，同时接受 turn 标签；`TurnCompleteEvent`、`TurnStartedEvent` 和 `TurnAbortedEvent` 的若干新增字段可选。app-server 初始化携带客户端名称、版本、实验能力开关和通知 opt-out，远程平台元数据允许缺失。上述机制说明局部演进策略，不构成旧 SDK 与新 Server 任意组合均兼容的保证。TypeScript manifest、完整 app-server v2 类型和协议协商正文未读，版本矩阵仍是缺口。[R4、R10、R12、R16、R21]

### 5. 集成、分发与验证支持

TypeScript README 给出 npm 包名 `@openai/codex-sdk`、Node.js 18+、快速开始、流式、结构化输出、图片、恢复和配置示例。固定树还包含四份 samples 和完整测试目录，但正文 Blob 不可用，不能据此声称示例已验证或测试覆盖哪些行为。`package.json` 与构建配置不可读，因此依赖、版本、导出映射和发布产物未核对。[R1；覆盖记录](#资料发现与覆盖记录)

Python 固定树包含 `pyproject.toml`、`uv.lock`、docs、16 个编号示例目录、同步/异步客户端、生成绑定和公共 API 测试等候选，但所试正文全部不可读。这些文件名只说明后续补证位置，不支持包依赖、公共签名或契约生成已经可用的结论。

Rust app-server-client 的内联测试提供可静态核对的测试替身场景，包括模拟远程服务器、容量为 1 的队列、服务器反向请求、断线和 Lagged。这些可作为后续契约测试设计线索，但本案例未执行，也没有验证 SDK 与真实 Server 的版本组合。[R16]

### 6. 使用场景与主要失效模式

- **连续会话**：TypeScript README 支持在同一个 `Thread` 上重复 `run`，也可凭持久化 ID 重建对象。内存对象丢失不等于历史丢失，但恢复后是否续跑未完成 Turn 是另一件事；Core 的冷加载和 `recover_turn_if_idle` 明确分开。[R1、R6、R7]
- **并发输入**：Core 静态测试预期两个并发输入一个 `Started`、一个 `Steered`，共享 Turn ID；它不承诺固定谁先启动。TypeScript 层是否序列化同一 Thread 的并发调用，已读源码没有相关保护，进程适配器又未读，不能给出线程安全保证。[R3、R17]
- **审批**：Core 先注册一次性等待者再发审批事件，调用方按 approval ID 提交决定。app-server-client 用请求 ID 回复或拒绝服务器反向请求。已读 TypeScript `Codex`/`Thread` 没有审批回复方法，但完整导出和事件定义未读，因此不能断言 SDK 不支持审批。[R9、R10、R12、R16、R18]
- **取消**：TypeScript `thread.ts` 将 `turnOptions.signal` 传给 `CodexExec.run`，但 AbortSignal 类型声明、进程终止和迟到事件处理所在文件未读。Core 测试只证明核心中断路径的静态预期，不能代替 TypeScript 取消语义。[R3、R19]
- **断线和背压**：app-server-client 可观察 Disconnected 与 Lagged；本地无界队列避免未读通知卡住请求，却把积压内存成本留给宿主。没有自动重连、去重或断点续传证据。[R11、R12、R16]
- **启动失败和调用方消失**：Core 测试预期 drop 启动 Future 后清理 writer 和注册项，所有者取消后保留历史；这不能推出任意进程崩溃都自动清理。[R20]
- **关闭**：`CodexThread::shutdown_and_wait` 等待 Session loop 终止，批量关闭报告 completed、submit_failed、timed_out，并保留未完成项供重试或检查。app-server-client 消费自身，停止事件接收，等待关闭后在超时路径 abort worker；已读实现没有把 abort fallback 单独映射为一种公开错误，所以 `shutdown().await` 成功不等于每个 Turn 正常完成。[R6、R7、R12]

### 7. 可汇入需求讨论的候选方向

本案例支持讨论以下机制，不直接形成正式需求：外部 SDK 应选择适合调用方的外观，同时保留 Thread、Turn、准入、审批和关闭的必要关联；流式事件与聚合结果可以使用同一事件源；进程内与跨进程表示应分别标注错误、ID 和可选字段的信息损失；背压需要说明队列边界及 Lagged；恢复历史、续跑 Turn 和释放进程资源不能合并成一个模糊操作；公共契约测试应覆盖并发、拒绝、迟到回复、断线和关闭，而不只核对方法签名。

### 8. SDK 效果评价线索

固定资料没有提供 SDK 易用性、集成时间、性能开销、版本迁移成本或下游任务效果的实测数据。可建立的只有评价对象和静态检查线索：

| 评价对象 | 候选检查或指标 | 当前证据与限制 |
| --- | --- | --- |
| 公共契约一致性 | 按入口核对创建、输入、事件、审批、取消、恢复、关闭的覆盖数；对照 Core 语义检查丢失的关联与错误字段 | 可静态核对，但 TypeScript 和 Python 关键文件缺失，不能给出完整覆盖率 |
| 事件正确性 | 按场景记录有序通知、Lagged/skipped、Disconnected、终态和重复事件；分别报告各 SDK 形态 | app-server-client 有静态测试场景；未运行，TypeScript JSONL 无对应可读测试 |
| 错误可诊断性 | 检查调用方能否取得 method、结构化 code/data、反序列化原因和 Turn 关联 | app-server-client 测试展示三类错误；TypeScript `run` 只保留 message 是已读源码事实 |
| 生命周期与资源 | 统计启动取消、关闭超时、残留进程/worker/writer、恢复后重复副作用 | Core 有静态测试入口；子进程和包级资源路径未读，未测量时延或内存 |
| 兼容性 | 用固定请求/响应样本检查别名、可选字段、能力协商和版本错配；按 SDK/Server 版本组合报告 | 只有局部源码机制，没有版本矩阵和运行结果 |
| 集成与分发 | 记录安装到首个成功调用的步骤、依赖和平台要求，并用公开 API/契约测试复核 | README 提供安装与示例；manifest、示例和 SDK 测试未读，不能评价完成率或易用性 |

这些检查需要另设基线、样本、分组和通过阈值。本案例不提出数值保证，也不把下游 Agent 结果直接归因于 SDK。

## 技术方案系统分析

### 实现定位与分层

```text
路径 A：TypeScript 本地进程管理
应用 -> Codex -> Thread -> CodexExec -> Codex CLI -> JSONL 事件 -> ThreadEvent
                         [CLI 进程与 Core 的具体接线未读]

路径 B：Rust 直接进程内
组合方 -> ThreadManager -> NewThread / CodexThread -> SessionIo -> Session / Turn 执行

路径 C：保留 app-server 契约的客户端
调用方 -> AppServerClient
           -> InProcess -> 进程内 app-server -> CodexThread
           -> Remote / Cloud -> 对应客户端 [内部未展开]
```

`core-api` 是 Rust 便利导出面；app-server-client 是请求、事件和生命周期外观；TypeScript SDK 是更窄的 Thread/Turn 产品外观。三者的公共对象、错误和资源所有权不同。[R1—R16]

### TypeScript 端到端调用与资源流

```text
new Codex(options)
  -> 保存 options，构造 CodexExec
startThread / resumeThread
  -> 创建内存 Thread；新 Thread ID 初始为 null，恢复 Thread 使用给定 ID
run / runStreamed(input, turnOptions)
  -> 准备 output schema 与 cleanup
  -> 文本合并，本地图片路径分离
  -> CodexExec.run(..., threadId, signal, thread/turn 选项)
  -> README 所述 CLI 子进程与 stdin/stdout JSONL
  -> 每行 JSON.parse，类型断言为 ThreadEvent
       -> thread.started：写回 Thread.id
       -> 其他事件：交给流式调用方，或由 run 聚合
  -> turn.completed：形成 usage / Turn
  -> turn.failed：抛出普通 Error(message)
  -> finally：执行 output schema cleanup
```

`run` 聚合只读取 `item.completed`、`turn.completed` 和 `turn.failed`；流式调用方能看到已定义的其他事件。事件完整字段、进程启动时点、进程退出、AbortSignal 联动和迟到事件处理无法从现有 Blob 核对。[R1—R3]

### Rust/app-server 调用与事件流

```text
ThreadManager.start_thread(StartThreadOptions)
  -> NewThread { thread_id, thread, session_configured }
CodexThread.start_or_steer_turn(TurnInputRequest)
  -> Submission 进入有界命令队列       [已接收]
  -> Core 路由回复 Started / Steered / NotSubmitted
                                      [已准入或已拒绝]
  -> TurnStarted                     [已开始]
  -> 需要审批时先注册 oneshot，再发 ApprovalRequest
       <- ExecApproval / PatchApproval 按 ID 回复
  -> TurnComplete / TurnAborted      [Turn 终态]
  -> CodexThread.next_event 交给唯一读者或 app-server listener
CodexThread.shutdown_and_wait
  -> 等待 Session loop 终止
```

app-server 的 `turn/start` 将外部输入、工作目录、审批、沙箱、模型、输出 schema 等转成 Core 请求，把 Started/Steered 折成外部 Turn 的 `started` 布尔值，并立即返回 `InProgress` 快照。事件监听器再把 Core 事件转成外部通知，终态前发布对应的持久事实摘要；这里只确认局部顺序，不覆盖完整订阅和重放协议。[R6—R15]

### 状态与事实持有者

| 层 | 持有者 | 状态、事实与资源 | 边界 |
| --- | --- | --- | --- |
| TypeScript 客户端 | `Codex` | 全局选项与共享 `CodexExec` | 未见整个客户端的 close/dispose 方法；进程细节未读 |
| TypeScript 会话 | `Thread` | 可空 ID、线程选项、客户端选项 | ID 由 `thread.started` 或恢复参数提供；对象不是持久历史本身 |
| TypeScript 单次调用 | `runStreamedInternal` / 调用方 | 事件生成器、聚合数组、usage、schema cleanup | 慢消费与生成器取消的底层效果未读 |
| TypeScript 持久历史 | Codex CLI | README 指向 `~/.codex/sessions` | 存储算法不属于本案例 |
| Rust 核心 | `ThreadManager` | live Thread 注册表、共享服务、关闭报告 | 移除注册项不必然销毁其他 `Arc` 持有者 |
| Rust 会话 | `CodexThread` / `SessionIo` | Session、Submission/Event 通道、关闭完成 Future | Event ID 是关联字段，不是持久游标 |
| Rust 准入 | `Submission` / `TurnInputSubmission` | 命令 ID、追踪、父子 Turn、一次性路由回复 | 已入队与已执行必须分开 |
| app-server-client | `InProcessAppServerClient` | 有界命令 sender、无界事件 receiver、worker JoinHandle | `next_event` 需要可变接收者；关闭消费整个客户端 |
| app-server 转换 | request processor / listener | 外部 Turn 快照、连接订阅、终态摘要、待卸载状态 | 完整多连接和重放事实未读 |

### 内部 Rust 类型与外部 SDK 表示

| 语义 | Rust 进程内表示 | 外部或高层表示 | 转换与信息损失 |
| --- | --- | --- | --- |
| 会话 | `ThreadManager`、`NewThread`、`Arc<CodexThread>` | TypeScript `Codex`、`Thread` | 高层隐藏 Session 服务和首个 Core 事件，只保留 ID 与调用选项 |
| 输入 | `Op`、`TurnInputRequest`、`TurnInput` | 字符串或 text/local_image 数组；app-server 参数 | TypeScript 把文本与图片拆成 CLI 参数；完整 Rust 输入类别没有投影证据 |
| 准入 | `Started`/`Steered`/`Accepted`/`NotSubmitted` 及原因 | app-server Turn 快照与响应错误 | app-server 保留 started 布尔值和部分错误分类；TypeScript 是否暴露准入原因未读 |
| 运行 | Core Turn ID、root Turn ID、TurnStarted/Complete/Aborted | TypeScript `Turn` 聚合结果与 `ThreadEvent` | `run` 只保留 items、最后 agent message 和 usage；完整事件字段未读 |
| 审批 | `Op::*Approval`、EventMsg 请求、oneshot | app-server ServerRequest/RequestId；TypeScript 未知 | 高层是否提供审批回复不能由缺失文件推断 |
| 错误 | `CodexErr`、`NotSubmittedReason`、终态 error | JSON-RPC/TypedRequestError；TypeScript `Error` | TypeScript `run` 明确只保留 Turn 失败 message |
| 关闭 | `CodexResult<()>`、逐项 `ThreadShutdownReport` | app-server-client `IoResult<()>`；TypeScript 未见公开关闭入口 | abort fallback 与逻辑 Turn 终态不能混为同一结果 |

### 关键策略及归属

- Core 负责输入准入、Turn 关联、审批等待者、取消、恢复与 Session 关闭；SDK 不应绕过这些语义另建执行循环。[R6—R10、R13、R17—R20]
- app-server 负责外部词汇与 Core 请求的转换，并处理连接监听、终态摘要和延迟卸载；它不是 TypeScript JSONL 已证实的直接底层，两条路径不能混写。[R13—R15]
- app-server-client 负责初始化能力、请求关联、服务器反向请求回复、事件排队和 worker 关闭；命令有界而本地事件无界是避免请求被未读通知阻塞的具体策略。[R11、R12]
- TypeScript SDK 负责把连续会话包装成 Codex/Thread，把 JSONL 转成事件，把事件折成 Turn，并清理输出 schema 资源。取消和子进程策略必须由 `exec.ts` 补证。[R1—R3]
- 重试策略、断线重连、事件去重、完整协议版本协商和包级遥测没有足够正文证据，均不归给某一层。

### 方案如何解决问题

**调研推断**：TypeScript 的窄外观降低一次性任务和连续对话的集成概念数量，调用方无需理解 Core 的 Op/Event 和异步通道；代价是准入、结构化错误、运行中交互和资源生命周期可能在聚合时丢失。流式与聚合共用事件源，避免两套结果解释，但要求调用方选择立即处理事件还是等待最终对象。[R1—R3]

**调研推断**：app-server-client 在进程内仍使用外部协议语义，使 TUI、exec 与远程调用共享请求和事件模型；保留 JSON-RPC 结果信封又支持 typed decode，减少进程内外行为分叉。代价是进程内也承担序列化/反序列化和协议类型转换，并且无界事件队列把背压转移到内存。[R11、R12、R16]

**源码机制归纳**：Core 把接收、准入、开始和终态分开，使调用方可以区分排队失败、拒绝和执行失败；一次性审批等待者避免同一回复重复解决；关闭报告保留超时项，避免把超时误报为资源已释放。这些机制能否完整穿过某个 SDK，需要逐层核对，不能由 Core 能力直接推出。[R6—R10、R17—R20]

### 代价、替代路径与边界

- Codex/Thread 产品外观适合连续对话，但不同于通用 Client/Session/Run 外观；是否值得复制到本项目属于后续方案选择。
- 直接复用 Rust 类型能保留最多语义，也把配置、认证、扩展和 Tokio 所有权暴露给嵌入方。core-api 的大量 re-export 是便利，不等于稳定且精简的外部协议。[R5]
- app-server 外观提供进程内外一致性，但需要维护协议转换和兼容策略；TypeScript CLI JSONL 外观更隔离，却增加子进程与文本解析边界。[R1—R3、R11—R16]
- 无界队列减少生产者或请求路径阻塞，但慢消费者可能增加内存占用；这是机制推断，未测量。Lagged 使部分跳过可观察，但不等同于不丢事件。[R9、R11、R12、R16]
- UUIDv7、具体事件标签、45 秒客户端关闭等待和 10 秒线程关闭等待都是项目特定选择，不是通用 SDK 必须复制的参数。[R9、R12、R14]

## 推断与假设

1. **调研推断**：TypeScript `run` 只保留 message 会降低调用方区分失败原因的能力；这是接口信息损失分析，不是实测故障率。
2. **调研推断**：无界事件队列在持续慢消费者下可能造成内存增长；需要生产/消费速率和堆内存测量。
3. **调研推断**：共享 app-server 语义可能降低进程内与远程接入的行为分叉；仍需同一契约样本在两种形态上的运行对照。
4. **未验证假设**：TypeScript AbortSignal 会及时终止 CLI 且不会让调用方误收后续 Turn 结果。必须补读 `exec.ts`、`turnOptions.ts` 和 abort 测试，必要时再单独申请运行。
5. **未验证假设**：TypeScript 同一 `Thread` 可安全并发调用。已读代码没有串行化保护，但没有完整进程适配器证据，不能判定其实际竞争结果。
6. **未验证假设**：旧 TypeScript SDK 能与新 CLI 或 app-server 无缝组合。当前没有 manifest 版本、协商矩阵或运行证据。
7. **未验证假设**：进程崩溃后调用方总能判断已提交输入的终态。冷恢复和显式续跑机制不提供 exactly-once 结论。

## 失败、差异与限制

- 未执行任何第三方构建、脚本、测试、示例、服务或真实模型；所有测试内容均为静态阅读。
- 工作树缺少 `sdk/` 目标文件。固定树存在但本地 Blob 不可用的关键范围包括：TypeScript manifest、入口、进程适配器、事件/Item/options 定义、schema 文件实现、所试测试与示例；Python manifest、README、客户端、模型、错误、运行、路由、重试、生成绑定、docs、示例和所试测试；Python 运行时说明与入口；`core-api/Cargo.toml`；exec JSONL 实现；thread-manager 示例；app-server-protocol 定义；app-server-remote-client 实现。
- 跨 `app-server-protocol/src/` 的一次 `git grep` 因多个 Blob 缺失而列出错误，未把该次搜索当作正文证据。后续只使用实际可读文件和局部处理器代码。
- WebFetch 对固定 GitHub/raw URL 的读取因网络安全验证失败；`curl` 只读回退因连接重置失败。没有切换 commit 或启用 Git 隐式抓取。
- Python 只能登记目录和候选，不能回答其公共 API、错误、重试、取消、关闭、生成代码或分发行为。
- TypeScript 的 CLI 进程创建、命令参数、关闭、取消、慢消费、迟到事件和完整事件 schema 未读；README 的进程说明不能代替这些实现细节。
- 未获得 TypeScript SDK 测试与 Rust exec 转换的可读正文，因此无法给出从 Core `EventMsg` 到 JSONL `ThreadEvent` 的完整字段映射。
- app-server 只读有限交界。完整外部协议、连接重放、断线重连、认证、多客户端、Cloud 和远程部署均未覆盖。
- `protocol_v1.md` 自己声明代码可能不完全匹配；旧 Task/Turn 基数和示例不能覆盖当前源码事实。
- 没有证据支持全局公平性、严格事件全序、消费者不丢不重、自动恢复、取消实测时延、包开销或版本兼容保证。

## 范围变化与停止

没有新增来源、资料类别或研究问题，也没有进入本项目设计。计划要求的 `sdk/`、`codex-rs/`、`docs/` 固定树及直接相关子目录已筛查；候选的采用、排除与 Blob 缺口已登记。

停止原因：可读资料已能比较 Rust 直接外观、app-server-client 和 TypeScript Thread/Turn 外观，并还原 TypeScript 可读部分的事件聚合与资源清理、Core 的准入和生命周期、app-server 的局部转换。继续重复请求同类不可用 Blob 不会增加证据。TypeScript 进程与测试、Python 全部正文、协议定义和运行验证仍是关键缺口，因此案例保持“调研中”，结构化结论登记为 `explicit_gap`，不声明 Codex 来源已完成覆盖。

恢复补证的最小条件是：在保持同一 commit 的前提下取得所列 Blob，优先顺序为 TypeScript `exec.ts`、事件与 options、manifest、run/abort/exec 测试，其次 Python manifest/README/公共入口与客户端、app-server-protocol 的 v2 turn/thread/notification 类型及 Rust exec JSONL 转换。是否需要运行验证须另行确认。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下；完整实现链和限制见[技术方案系统分析](#技术方案系统分析)：

1. 将直接 Rust 外观、保留 app-server 语义的进程内/远程客户端、管理 CLI 子进程的语言 SDK 分开比较，不预设单一 SDK 形态。
2. 用 Codex/Thread/Turn 组织连续对话，同时承认它与 Client/Session/Run 或 Core Op/Event 是不同的公共模型。
3. 让聚合结果和流式调用共享事件源，并明确聚合时丢弃的错误、准入、运行中交互和事件字段。
4. 分开命令入队、Core 准入、TurnStarted、Turn 终态和资源清理；恢复历史、显式续跑和进程退出后的状态不得合并。
5. 外部协议与内部 Rust 类型分别持有事实；记录 ID、错误、可选字段和服务器反向请求在转换中的损失，而非直接暴露所有内部类型。
6. 审批和补充输入使用可关联、一次性的回复路径；SDK 是否暴露这些能力要逐层验证。
7. 背压契约需说明哪些队列有界、哪些无界、是否产生 Lagged/skipped，以及慢消费者的内存代价；不能笼统承诺不丢不重。
8. 取消需要关联到具体执行与进程资源；仅转发 AbortSignal 或 Core Interrupt 不能证明端到端取消已完成。
9. 关闭需要区分正常 Turn 结算、Session 终止、worker abort fallback、writer/注册项清理；超时不应伪装成资源已释放。
10. 兼容评价覆盖废弃别名、序列化标签、可选新增字段、初始化能力和版本错配，不能用单一版本号代替行为契约。
11. 分发和评价分别核对 manifest、依赖、公开入口、示例、契约测试和运行结果；目录存在、测试源码存在或 README 示例存在都不等于实测有效。
