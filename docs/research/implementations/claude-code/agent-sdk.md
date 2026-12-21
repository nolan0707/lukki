# Claude Code Agent SDK 案例研究

## 基本信息

- 项目名称：Claude Code Agent SDK
- 官方入口：[Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview)
- 仓库地址、许可证、commit SHA：本次只研究官方动态文档和官方文章，没有取得或阅读 SDK、Claude Code 的固定版本源码，因此不填写仓库、许可证和 commit SHA，也不作源码事实声明。
- 调研日期：2026-12-11。
- 关联 Topic 与研究计划：[AGENT-006 Agent SDK 需求调研](../../../topics/AGENT-006-SDK-REQUIREMENTS/00-research-plan.md)。
- source_id：`claude-code`
- 状态：调研中。这里只表示本案例的取证状态，不代替 Topic 权威状态。
- 证据性质：文档调研。公开产品和 SDK 行为只支持调用方可见契约，不能证明 Claude Code 的私有模块、内部调度或存储算法。

## 研究问题与范围

本案例回答研究计划的八个问题，重点是由 SDK 管理本地 Agent 子进程的形态，以及它与进程内 Agent 库、模型 Provider SDK 和远程托管服务的区别。允许使用计划内的官方动态文档和官方文章，只采用与 SDK 边界、公共对象、调用与事件、交互、错误、取消恢复、版本兼容、集成分发、可观察性和效果评价直接相关的内容。

覆盖方式是**官方目录筛查加按研究问题定向选读**。目录用于发现候选，正文才是行为证据。TypeScript 和 Python 参考文档篇幅很大，本案例先读取完整标题索引，再读取与计划问题直接相关的章节；这不等于两份 API 参考已逐行读完，也不等于 Claude Code 全部官方资料已经覆盖。

非目标包括 Loop 控制算法、Session 存储算法、完整 Server 协议、认证授权、多租户、云部署、私有实现推断和任何运行验证。`hosting` 只采用进程、资源、版本和集成分发交界；`plugin-evals` 只借鉴评价方法，不把插件得分当成 Agent SDK 自身效果。

## 来源与永久链接

本次资料均为动态官方页面，实际读取日期均为 **2026-12-11**。官方没有为这些页面提供本次可固定的 commit；页面中的最低 SDK/CLI 版本、迁移说明和“alpha”“deprecated”等标记是当时的维护状态线索，而不是永久版本快照。后续引用具体行为时应重新核对这些页面。

- 官方目录：<https://code.claude.com/docs/llms.txt>。
- Agent SDK 文档根：<https://code.claude.com/docs/en/agent-sdk/overview>。
- TypeScript 参考：<https://code.claude.com/docs/en/agent-sdk/typescript>。
- 评价方法参考：<https://code.claude.com/docs/en/plugins/plugin-evals>。

同来源的 [Agent Runtime 案例](agent-runtime.md)只用于定位页面。本案例没有继承它的阅读日期、覆盖范围或结论。

## 资料发现与覆盖记录

- 覆盖方式：官方目录筛查；正文按八个研究问题定向选读。
- 官方目录及读取日期：2026-12-11 完整取得并读取 `llms.txt`。其中英文 Agent SDK 条目位于工具输出的第 363—424 行，目录还列出其他语言索引。
- 目录边界：目录能证明页面存在和官方分类，不能证明页面中的行为。非英文页面没有独立核对翻译同步状态，不作为独立证据。
- 搜索摘要：未用于证明行为。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `overview` | 1、2、5 | 采用 | SDK、Client SDK、Managed Agents 和 CLI 接入边界；见[实际阅读记录](#实际阅读记录) |
| `quickstart` | 1、2、5 | 采用 | 安装、最小调用、单次和持续输入入口 |
| `migration-guide` | 4、5 | 采用 | 包名、类型名、V2 实验 API 移除和迁移边界 |
| `typescript` | 2、3、4、5、6 | 采用，定向阅读 | 先读完整标题索引，再读入口、Options、Query、Session、消息、结果、状态、任务、Hook、进度和错误相关章节；未逐行阅读全部类型 |
| `python` | 2、3、4、5、6 | 采用，定向阅读 | 先读完整标题索引，再读入口、Client、Transport、Options、权限、消息、结果、任务、错误和持续会话章节；未逐行阅读全部类型 |
| `configuration` | 2、4、5 | 采用 | 配置来源、环境、模型、工具、权限和运行要求的 SDK 交界 |
| `sessions` | 2、3、6 | 采用 | `continue`、`resume`、fork、Session ID、持久化边界和恢复限制 |
| `streaming-vs-single-mode` | 2、3、6 | 采用 | 单次与流式输入、多个 result、运行中输入和资源生命周期 |
| `user-input` | 2、3、6 | 采用 | `canUseTool`、`AskUserQuestion`、允许/拒绝、输入改写和 defer |
| `streaming-output` | 3、6 | 采用 | 完整消息、原始流事件、截断和缺失终止事件的边界 |
| `troubleshooting` | 3、4、5、6 | 采用 | 启动、进程、缓冲、输入生成器、取消和调试失败路径 |
| `examples` | 2、5、6 | 采用 | 官方示例展示的集成方式；示例未运行，不能作为效果证据 |
| `permissions` | 2、3、4、6 | 采用 | 权限裁决顺序、模式、自动批准短路及版本条件 |
| `hooks` | 2、3、4、6 | 采用 | 同步/异步 Hook、决策合并、错误、超时和 defer 的公开交界 |
| `cost-tracking` | 3、5、8 | 采用 | 成本估算、跨 turn/恢复累计、崩溃后零值和账单边界 |
| `observability` | 5、8 | 采用 | CLI 导出 OpenTelemetry、独立开关、静默失败、flush 和内容敏感性 |
| `hosting` | 1、5、6 | 部分采用 | 只采用一 Session 一子进程、资源起点、bundled binary 和版本分发；部署拓扑、认证和多租户不进入行为结论 |
| `plugin-evals` | 8 | 采用，仅限方法 | 重复运行、with/without 基线、grader、阈值、波动和不可比结果处理；不是 SDK 实测 |
| `typescript-v2-preview` | 4 | 排除正文，保留迁移事实 | 当前迁移文档说明实验 V2 session API 已在 Agent SDK 0.3.142 移除；不把历史 API 当成当前契约 |
| `agent-loop` | 2、3 | 未单独补读，保留缺口 | 已读参考中的 turn、result、budget 链接足以回答 SDK 交界；不展开 Loop 算法，turn 精确定义仍应以该页复核 |
| `session-storage`、`file-checkpointing` | 2、3、6 | 未单独补读，保留交界 | 只记录参考页公开的 `SessionStore`、checkpoint/fork 限制；不声称覆盖外部存储和回滚算法 |
| `custom-tools`、MCP、subagents、structured outputs 等 | 2、4 | 部分采用参考页交界，排除内部展开 | 只保留 Options、事件、关联字段及版本条件；未阅读完整工具、MCP 或子代理专题 |
| `secure-deployment` 及 hosting 的部署认证部分 | 非目标 | 排除 | 不用于回答公共 SDK 行为，避免扩大到部署、认证和多租户 |
| 官方文章 `building-agents-with-the-claude-agent-sdk` | 8 | 排除为证据 | 已只读取得 HTML，但未完成可核查的正文提取；本案例不引用其陈述。评价方法已有 `plugin-evals` 正文支持 |
| 其他语言目录和页面 | 4、5 | 排除为独立证据 | 未核对翻译与英文页的同步状态；TypeScript/Python 英文参考已覆盖本次问题 |

## 术语与阅读约定

- **Agent SDK**：供宿主应用以编程方式驱动 Claude Code 的库。本案例中的 TypeScript/Python SDK 启动并监督 Claude Code CLI 子进程，通过本地进程通信交换消息；它不是模型 Provider SDK，也不是在宿主进程内运行完整 Agent Loop 的库。
- **Client SDK**：直接调用 Claude API 的客户端。工具循环由调用方或相应 beta tool runner 负责，不等同于复用 Claude Code 的工具、权限和 Session。
- **Managed Agents**：由 Anthropic 托管 Agent harness 的形态，不等同于调用方机器上的 Agent SDK 子进程。
- **`query()`**：主要调用入口。TypeScript 返回同时可迭代和可控制的 `Query`；Python 的顶层 `query()` 返回普通消息异步迭代器，持续控制使用 `ClaudeSDKClient`。
- **turn**：围绕一次响应及其后续工作形成的执行轮次。它小于或等于一次持续 `query()` 调用的生命周期；streaming input 的一次调用可产生多个 `ResultMessage`。本案例不据此定义本项目 Run。
- **Session**：可持久化和恢复的对话历史及其标识。恢复 Session 不等于恢复文件系统、进程或所有运行资源。
- **background task / run**：在主 turn 之外跟踪的任务；同一 `task_id` 可以有多次运行，以 `run_id` 区分。任务结束、turn result 和进程退出是不同事实。
- **原始流事件**：开启 partial messages 后额外出现的 `SDKPartialAssistantMessage`（TypeScript）或 `StreamEvent`（Python），承载原始 API 流事件；文本增量需要调用方累计。
- **Hook**：在公开事件点运行的扩展回调。同步输出可以参与控制，异步输出只适合通知等副作用，不能反向改变已经继续的主流程。
- **文档事实 / 推断**：下文明确陈述的公开 API 和行为是动态文档事实；对本项目的抽象、权衡和验证建议均标为调研推断，不是官方承诺。

## 实际阅读记录

下表中的“全文”指该次取得的页面 Markdown 正文全文；TypeScript/Python 参考按列出的原页面行范围阅读，目录和标题索引不计作行为证据。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [官方目录](https://code.claude.com/docs/llms.txt) | 全文；英文 Agent SDK 条目在工具输出 363—424 行 | 文档事实 | 仅用于发现：候选页面及官方分类，不作为行为证据 |
| [overview.md](https://code.claude.com/docs/en/agent-sdk/overview.md) | 全文 | 文档事实 | SDK 形态、与 Client SDK/Managed Agents/CLI 的边界、核心消息模型 |
| [quickstart.md](https://code.claude.com/docs/en/agent-sdk/quickstart.md) | 全文 | 文档事实 | Node.js 18.14+、Python 3.10+、包安装和最小调用 |
| [migration-guide.md](https://code.claude.com/docs/en/agent-sdk/migration-guide.md) | 全文 | 文档事实 | 包和类型迁移、V2 API 移除 |
| [configuration.md](https://code.claude.com/docs/en/agent-sdk/configuration.md) | 全文 | 文档事实 | 配置、环境、模型和工具交界 |
| [sessions.md](https://code.claude.com/docs/en/agent-sdk/sessions.md) | 全文 | 文档事实 | 继续、按 ID 恢复、fork、transcript 位置及持久化边界 |
| [streaming-vs-single-mode.md](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode.md) | 全文 | 文档事实 | 输入模式、持续会话、多 result 和运行中消息 |
| [user-input.md](https://code.claude.com/docs/en/agent-sdk/user-input.md) | 全文，共 847 行工具输出 | 文档事实 | 审批回调、AskUserQuestion、allow/deny、输入改写和 defer |
| [streaming-output.md](https://code.claude.com/docs/en/agent-sdk/streaming-output.md) | 全文 | 文档事实 | 完整 block 消息、delta、流截断和版本修复边界 |
| [troubleshooting.md](https://code.claude.com/docs/en/agent-sdk/troubleshooting.md) | 全文 | 文档事实 | 连接、进程、JSON 缓冲、生成器异常、stderr 和调试 |
| [examples.md](https://code.claude.com/docs/en/agent-sdk/examples.md) | 全文 | 文档事实 | 集成示例和公共入口用法；未执行 |
| [permissions.md](https://code.claude.com/docs/en/agent-sdk/permissions.md) | 全文，共 377 行工具输出 | 文档事实 | 权限顺序、模式、allow/deny 与 callback 短路 |
| [hooks.md](https://code.claude.com/docs/en/agent-sdk/hooks.md) | 全文，共 920 行工具输出 | 文档事实 | 注册、同步/异步、匹配合并、错误、超时和 defer |
| [cost-tracking.md](https://code.claude.com/docs/en/agent-sdk/cost-tracking.md) | 全文 | 文档事实 | usage/modelUsage、累计与重置、估算、崩溃恢复 |
| [observability.md](https://code.claude.com/docs/en/agent-sdk/observability.md) | 全文 | 文档事实 | OpenTelemetry 配置、导出、丢失和敏感内容开关 |
| [hosting.md](https://code.claude.com/docs/en/agent-sdk/hosting.md) | 全文；只采用 SDK 进程、资源、版本和分发章节 | 文档事实 | 一 Session 一子进程、资源起点、CLI 捆绑和 semver 说明 |
| [typescript.md](https://code.claude.com/docs/en/agent-sdk/typescript.md) | 完整标题索引；原页面 1—219、297—538、551—978、1341—1493、1699—2257、2275—2328、2559—2636、5624—5652、5720—5760、5791—5889、5905—6224 行 | 文档事实 | 安装、`query`/startup/prewarm、Session 函数、Options、Query 控制、消息/结果/系统类型、SpawnedProcess、状态/任务/Hook/进度和 AbortError |
| [python.md](https://code.claude.com/docs/en/agent-sdk/python.md) | 完整标题索引；原页面 1—98、264—506、508—748、777—959、1029—1135、1207—1309、1599—1965、2028—2113、3456—3581 行 | 文档事实 | 安装、query/client 对比、Session 函数、Client 控制、Transport、Options、权限、消息/任务/错误及持续会话 |
| [plugin-evals.md](https://code.claude.com/docs/en/plugins/plugin-evals.md) | 全文，共 794 行工具输出 | 文档事实 | 评价样本、重复运行、基线、grader、阈值、JSON 结果、异常和不可比结果 |

## 运行验证

**未运行。** 本次没有安装 Agent SDK 或 Claude Code CLI，没有运行官方示例、插件 eval、构建或测试，没有连接真实模型，没有导出遥测，没有开展付费评测，也没有产生 API 费用。所有运行要求、资源数字、错误行为和评价输出均为官方文档事实，不是本仓库的运行事实。

## 对研究问题的回答

### 1. 调用方与能力边界

[overview](https://code.claude.com/docs/en/agent-sdk/overview) 将 Agent SDK 定位为在应用中构建 Agent 的入口。TypeScript/Python 库在调用方操作的环境中启动 Claude Code binary，并复用 Claude Code 的工具、权限、Session 和 Hooks。其他语言可以通过 CLI subprocess、`claude -p` 和 JSON 输出接入。它因此是“宿主管理本地 Agent 进程”的 SDK，不是进程内 AgentRuntime 库。

三个相邻形态不能混用：

| 形态 | 执行与责任边界 | 本案例证据 |
| --- | --- | --- |
| Agent SDK | 宿主创建并监督本地 Claude Code 子进程，消费消息并处理控制请求 | [overview](https://code.claude.com/docs/en/agent-sdk/overview)、[TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript#query)、[Python](https://code.claude.com/docs/en/agent-sdk/python#claudesdkclient) |
| Client SDK | 调用方直接请求模型 API，并自行组织工具循环或使用单独的 tool runner | [overview](https://code.claude.com/docs/en/agent-sdk/overview) |
| Managed Agents | Agent harness 由 Anthropic 托管 | [overview](https://code.claude.com/docs/en/agent-sdk/overview) |

对本项目的调研推断是：本地进程管理 SDK 可以复用 Runtime 的准入、审批和生命周期语义，却仍需独立表达进程句柄、传输断开、stderr、CLI 能力和包版本。它不能证明进程内 SDK 或远程 SDK 必须采用同一对象模型。

### 2. 公共领域对象与操作契约

主要对象不是单一 `Session` 类，而是入口、配置、消息流和控制句柄的组合：

- TypeScript [`query()`](https://code.claude.com/docs/en/agent-sdk/typescript#query) 接收字符串或 `AsyncIterable<SDKUserMessage>`，返回扩展 `AsyncGenerator<SDKMessage, void>` 的 [`Query`](https://code.claude.com/docs/en/agent-sdk/typescript#query-object)。它既能迭代消息，也能 `interrupt()`、`setModel()`、`setPermissionMode()`、`reinitialize()`、`streamInput()`、`stopTask()` 和 `close()`。
- Python 顶层 [`query()`](https://code.claude.com/docs/en/agent-sdk/python#query) 适合单次调用；[`ClaudeSDKClient`](https://code.claude.com/docs/en/agent-sdk/python#claudesdkclient) 负责持续连接、连续 `query()`、`receive_response()` / `receive_messages()`、`interrupt()` 和 `disconnect()`。
- 配置分别为 TypeScript [`Options`](https://code.claude.com/docs/en/agent-sdk/typescript#options) 和 Python [`ClaudeAgentOptions`](https://code.claude.com/docs/en/agent-sdk/python#claudeagentoptions)。输入是 `SDKUserMessage` 或 Python 用户消息字典。
- 输出至少有 init `SystemMessage`、`AssistantMessage`、`ResultMessage`，以及可选的原始流事件。TypeScript 的 `SDKMessage` 联合还公开 Hook、任务、状态、重试和通知等更多事件；Python 的部分事件通过 `SystemMessage.subtype` 和 `data` 保留。
- Session 操作包括 `continue` / `continue_conversation`、`resume`、`forkSession` / `fork_session`，以及列举、读取和 fork 的辅助函数。TypeScript 的 `forkSession()` 还可按消息 UUID 截断复制。
- 扩展交界包括 `canUseTool` / `can_use_tool`、Hooks、MCP、工具和结构化输出配置。Python [`Transport`](https://code.claude.com/docs/en/agent-sdk/python#transport) 是明确的低层内部 API，未来可能变化；TypeScript `spawnClaudeCodeProcess` 和 `SpawnedProcess` 用于自定义进程启动。

这些对象不能压平成同一生命周期。一次 `query()`、一次模型响应、streaming input 中的一个用户 turn、Session 对话、后台任务的一次 run、客户端和子进程都可分别结束或失效。公共设计必须分别命名和关联，不能把每个 `ResultMessage` 当成整个 Session 或进程的唯一终态。

### 3. 调用、流式事件与失败路径

单次字符串输入适合一问一答；流式输入通过 async generator 或持续 Client 发送多条用户消息。[streaming-vs-single-mode](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode) 明确说明一个 streaming 调用可有多个 result。工具执行期间到达的消息通常等工具完成后进入当前 turn，也可能与前一输入合并；turn 已结束时则开启新 turn。TypeScript 的 `priority` 还可选择 `next`、`later` 或 `now`，其具体效果有 CLI 版本条件。

输出顺序也不是简单的“若干 assistant 后一个 result 即全部结束”：

- 默认 `AssistantMessage` 携带完整的非空 content block；开启 partial messages 后才额外出现原始 delta。完整消息可能先于对应的 `content_block_stop` 到达，调用方不能靠假定排序重复拼接文本。[streaming-output](https://code.claude.com/docs/en/agent-sdk/streaming-output)
- `session_state_changed` 可重复，`idle` 与 `result` 可任意先后；它是当前状态通知，不是唯一状态迁移日志。[TypeScript 状态事件](https://code.claude.com/docs/en/agent-sdk/typescript#sdksessionstatechangedmessage)
- `background_tasks_changed` 携带完整 live set，消费方应替换本地集合，进程启动或重启时先重置为空。重初始化后的任务快照不证明此前每个事件都可靠送达。[TypeScript 任务事件](https://code.claude.com/docs/en/agent-sdk/typescript#sdkbackgroundtaskschangedmessage)
- TypeScript `result_index` 能暴露结果写入序号中的空洞，但序号存在不等于没有丢失，更不提供 exactly-once。[ResultMessage](https://code.claude.com/docs/en/agent-sdk/typescript#sdkresultmessage)

失败路径分为结果内错误和调用/传输异常。`ResultMessage.subtype` 包括 `success`、`error_during_execution`、`error_max_turns`、`error_max_budget_usd` 和 `error_max_structured_output_retries`。`success` 也不必然代表模型正常回答，需结合 `is_error`、`stop_reason`、`terminal_reason`、`api_error_status` 和 `errors` 判断。[TypeScript result](https://code.claude.com/docs/en/agent-sdk/typescript#sdkresultmessage)、[Python result](https://code.claude.com/docs/en/agent-sdk/python#resultmessage)

语言表面的错误处理不同：TypeScript 在最终 response 为错误结果时可先 yield result 再 throw；Python 持续 Client 的 `receive_response()` 可 yield 错误 result，而顶层单次 `query()` 在 Python SDK 0.2.140 起会把错误 result 转为带结构化字段的 `ResultError`。启动、连接和进程失败还可能完全没有 result，因此连 Session ID 也无法取得。[Python errors](https://code.claude.com/docs/en/agent-sdk/python#error-types)、[troubleshooting](https://code.claude.com/docs/en/agent-sdk/troubleshooting)

取消也不是事务回滚。Python `interrupt()` 不清空消息 buffer，读取下一响应前必须先 drain 被中断响应的旧消息和 result；当前响应通常以 `error_during_execution` 结束，已排队输入仍可能继续。TypeScript 新 CLI 的 interrupt receipt 列出 `still_queued`，但只覆盖有 UUID 的主线程消息，且只是处理中断时的快照；列出的消息若不取消，重发会造成重复输入。[TypeScript interrupt receipt](https://code.claude.com/docs/en/agent-sdk/typescript#sdkcontrolinterruptresponse)、[Python Client](https://code.claude.com/docs/en/agent-sdk/python#claudesdkclient)

断线重连后，`reinitialize()` 可重发未解决权限请求，request ID 需要去重。这支持“可重派发”，不支持“审批恰好执行一次”。超大消息、输入生成器异常、进程崩溃或强制关闭都可能让调用方无法知道最后副作用；本案例没有找到通用自动恢复或 exactly-once 承诺。

### 4. 配置、扩展、错误与版本演进

默认配置并不等同于空白隔离环境。TypeScript `settingSources` 和 Python `setting_sources` 缺省时加载 user、project、local 文件；传 `[]` 才关闭这些文件系统来源，managed policy 仍可能加载。Python SDK 0.1.59 及更早版本把空列表当成未设置，依赖隔离前必须升级。[TypeScript SettingSource](https://code.claude.com/docs/en/agent-sdk/typescript#settingsource)、[Python SettingSource](https://code.claude.com/docs/en/agent-sdk/python#settingsource)

跨语言差异还包括：TypeScript 的 `env` **替换**子进程环境，Python 的 `env` **合并**到继承环境；Python 的 `ToolPermissionContext.signal` 仍是未来保留字段，不能与 TypeScript 的 `AbortSignal` 能力等同。Python 对 CLI 未建模的错误字符串和部分字段采用透传，消费者必须把未知值按 `unknown` 或通用失败处理，而不是依赖封闭枚举。

权限顺序为 Hooks → deny rules → ask rules 或必须交互的工具 → permission mode → allow rules 或工具自批准 → `canUseTool`。已被自动批准或拒绝的调用不会进入 `canUseTool`；要观察所有调用需使用相应 `PreToolUse` Hook。[permissions](https://code.claude.com/docs/en/agent-sdk/permissions)

`canUseTool` 同时承载工具审批和 `AskUserQuestion`，可无限等待，执行在返回前暂停。allow 可用 `updatedInput` / `updated_input` 替换整个工具输入，deny 的 message 会反馈给 Claude。[user-input](https://code.claude.com/docs/en/agent-sdk/user-input) 长时间等待可通过 `PreToolUse` 的 `defer` 让进程退出后从持久 Session 恢复，但有工具仍可用等条件，不是通用审批恢复保证。

Hook 的失败也不是统一中断：默认 callback 抛错或输出校验失败通常只产生 `hook_callback_failed` 警告并继续正常权限流程；可配置 `onFailure: "block"`，但有版本和事件例外。匹配同一事件的多个 Hooks 并行执行，权限决策按更严格结果合并，不能依赖完成顺序；超时输出会被丢弃，不同事件的后续行为不同。[hooks](https://code.claude.com/docs/en/agent-sdk/hooks)

版本证据至少需要同时记录 SDK 与 CLI：

- TypeScript 包从 `@anthropic-ai/claude-code` 迁移到 `@anthropic-ai/claude-agent-sdk`；Python 从 `claude-code-sdk` / `claude_code_sdk` 迁移到 `claude-agent-sdk` / `claude_agent_sdk`，`ClaudeCodeOptions` 改为 `ClaudeAgentOptions`。[migration-guide](https://code.claude.com/docs/en/agent-sdk/migration-guide)
- TypeScript 实验 V2 session API 已在 Agent SDK 0.3.142 移除，当前入口是 `query()` 和 Session options。
- 多数安装捆绑与 SDK 版本对应的原生 CLI。TypeScript 参考举例 SDK v0.3.191 捆绑 Claude Code v2.1.191；hosting 说明 bundled binary 与 package version 固定对应，SDK 遵循 semver，patch 可持续采用，minor 前检查 changelog。[TypeScript installation](https://code.claude.com/docs/en/agent-sdk/typescript#installation)、[hosting](https://code.claude.com/docs/en/agent-sdk/hosting)
- init 的 `capabilities` 是开放集合，应针对具体能力 feature-detect，而不是只比较版本字符串；未知能力值应忽略。[SDKSystemMessage](https://code.claude.com/docs/en/agent-sdk/typescript#sdksystemmessage)

### 5. 集成、分发与验证支持

官方包为 `@anthropic-ai/claude-agent-sdk` 和 `claude-agent-sdk`，要求 Node.js 18.14+ 或 Python 3.10+。多数安装捆绑原生 CLI；跳过 npm optional dependencies、使用 Python source distribution、平台不受支持或打包成单文件可执行程序时，需要单独处理 CLI 路径。`.env` 不会自动加载。[quickstart](https://code.claude.com/docs/en/agent-sdk/quickstart)、[troubleshooting](https://code.claude.com/docs/en/agent-sdk/troubleshooting)

TypeScript `/core` 入口用于减少打包依赖重复，但有最低版本和导出差异；root 与 `/core` 不能在同一进程混用，否则会产生两份类和状态。这些属于分发与组合边界，不是核心 Agent 行为。[TypeScript installation](https://code.claude.com/docs/en/agent-sdk/typescript#installation)

验证支持分为几层：

1. 类型、配置解析、消息判别、未知枚举和版本门槛可做静态或确定性契约检查。
2. 子进程启动、权限短路、取消后排空、断线重派发、流截断和资源清理需要受控集成测试。
3. 官方 `examples` 提供用法样本，但没有运行就不能证明示例有效或易用。
4. SDK 没有绕过审批的证明不能只靠“设置了 callback”，必须构造 allow/deny、permission mode 和 Hook 的组合，观察哪些调用实际到达 callback。
5. 官方没有在本次已读页面中给出通用 SDK 测试替身；Python Transport 可自定义但被标为不稳定内部 API，不能据此宣布支持稳定的 fake transport。

### 6. 使用场景、失效模式与方案代价

| 场景 | 公开机制 | 主要失效与边界 |
| --- | --- | --- |
| 一次性任务 | 字符串 `query()`，迭代到 result | 启动失败可能无 result；turn/budget 限制是逻辑错误，不是进程清理证明 |
| 持续会话 | async input 或 `ClaudeSDKClient` | 多 result、输入合并、后台通知 turn、旧 buffer 和断线使关联复杂 |
| 交互审批 | `canUseTool`、AskUserQuestion、同步 Hooks | 无限等待阻塞执行；自动裁决可短路 callback；callback 异常默认可能仅警告 |
| 无人值守 | `dontAsk`、权限规则、预算和 turn 上限 | 未覆盖动作可能被拒绝；客户端预算估算可越界；没有顶层 Session 总超时 |
| 长任务/后台任务 | task 事件、notification、`stopTask` | task、run、turn 和 result 不同步结束；迟到消息需按 run 关联 |
| 恢复 | `resume`、`continue`、fork、transcript 读取 | 只恢复对话，不恢复文件系统和进程；崩溃后成本和队列字段可能缺失或归零 |
| 多 Session | 每 Session 一个 CLI 子进程 | N 个并发 Session 需要 N 个子进程及各自进程树和 transcript，资源随数量增长 |

[hosting](https://code.claude.com/docs/en/agent-sdk/hosting) 给出的 1 GiB RAM、5 GiB disk、1 CPU 只是新实例起点，不是实测上限或通用性能保证。TypeScript `prewarm()` 文档另称每个等待中的 spare 约占 230—260 MB；这是特定 alpha 机制的文档估计，不能外推到所有 Session。长 Session 的内存增长、每 Session 进程数和 transcript 都是方案代价。

流式输出还存在截断：中断、断线或 fallback 可能让 `content_block_stop` 和 `message_delta` 缺失；`message_stop` 到达时仍开放的 tool call 输入必须视为不完整。Claude Code v2.1.290 前截断流甚至可能没有 `message_stop`，TypeScript SDK v0.3.290、Python SDK v0.2.164 起捆绑修复版本。[streaming-output](https://code.claude.com/docs/en/agent-sdk/streaming-output)

### 7. 可汇入需求分析的功能与质量目标

本案例只提供候选，不替 Topic 写正式需求：

- 功能上需要分别表达创建/配置、持续输入、turn result、Session 恢复、事件关联、审批/补充输入、取消、重连、后台任务和关闭；不能把内部 Loop、Provider 原始消息或某个语言的 `Query` 直接当成统一外部协议。
- 可观察结果应区分输入已排队、turn 已结算、Session 当前 idle、后台任务仍存活和进程已退出。错误契约需同时容纳结果内失败、无 result 的进程失败、未知枚举和迟到事件。
- 兼容性目标需要覆盖 SDK 包、Runtime/CLI、能力集合和跨语言信息损失；不能只靠 semver 或字段存在推断行为。
- 安全目标需要覆盖默认文件配置、环境继承、权限短路、Hook 失败策略和遥测内容 opt-in。
- 资源目标需要把进程数、子进程树、长 Session 内存、transcript 和 telemetry buffer 纳入生命周期，不把 `close()` 或 result 单独当作全部清理证据。
- 可测试性目标需要确定性契约测试与故障注入集成测试分开；官方示例和 API 数量不构成质量证明。

### 8. SDK 效果评价与指标解释

已读资料没有给出 Agent SDK 自身的量化效果结果。[plugin-evals](https://code.claude.com/docs/en/plugins/plugin-evals) 提供的是可迁移的方法，不是本 SDK 的实测：

- 一次非确定性 Agent 运行信息量不足，插件 eval 默认每 case 每 arm 运行三次；run score 是 grader 通过比例的加权值，case score 是多次运行的均值，阈值默认 1.0。
- with/without 两臂用于分离被测能力的贡献，差值 `Δ = WITH - W/OUT`。若两臂都为 1.0，不能把通过归因于插件。只在无插件臂必然失败的 grader 会在两臂同时排除，避免人为放大 `Δ`。
- grader 包括确定性的 `regex`、`tool_used`、`tool_order`、`file_exists`，以及有波动的 `llm` 和 `baseline` judge。CI 应固定 Agent model 和 judge model，避免把模型升级误当成 SDK 回归。
- `partial`、成本上限、认证失败、中断、跳过付费 grader 和不可比 arms 必须保留；这些结果不应直接进入趋势图。API error 的运行可记 0 且不评分，命令还可因基线臂错误而整体非零退出。
- 阈值控制 case 是否通过，`Δ` 只报告而不决定退出码。这提示评价不能把多个目标压成一个总分。

对本项目的调研推断是建立四组指标，分别报告而不互相替代：

| 评价组 | 候选指标与方向 | 基线、样本和解释 |
| --- | --- | --- |
| 确定性契约 | 契约用例通过率、错误/事件可诊断覆盖率、未知字段兼容用例通过率，越高越好 | 固定 SDK/CLI/Runtime 版本，按输入模式和失效类型分组；不调用模型 |
| 集成实验 | 启动/首消息/结算延迟、进程与内存占用、清理成功率、断线后关联恢复率 | 与直接 CLI/Runtime 调用或上一版本比较，重复运行并报告分布；本案例无数值 |
| 开发者评价 | 完成集成任务的时间、错误定位成功率、文档任务完成率、迁移所需修改点 | 按语言和开发者经验分层，保留任务 rubric；不能由 API 外观直接推断 |
| 下游任务结果 | 任务通过率、人工/模型 grader 结果、成本和时延 | 设 without-SDK 或旧接入方式基线，多次运行并固定模型；结果受 Agent、模型、工具和 SDK 共同影响，只能谨慎作因果解释 |

指标冲突应按场景和安全门槛解释。例如更低延迟不能抵消审批绕过，较高任务分不能抵消兼容性或事件丢失；部分失败、异常运行和不可比样本应单列，不用均值掩盖。没有运行证据时只能提出定义和测量方案，不能给阈值达成或量化收益保证。

## 技术方案系统分析

### 1. 实现定位与分层

公开结构是“宿主语言外观 + 本地 Claude Code 子进程 + 持久 Session transcript”。TypeScript 用 `Query` 把消息迭代和控制面合并；Python 把简单迭代器与有状态 `ClaudeSDKClient` 分开。自定义进程启动或 Transport 位于更低层，且 Python 明确不保证稳定。

这是文档可支持的公开分层，不是私有代码模块图。SDK 包负责进程和监督交界，Claude Code 承担产品 Agent 行为，宿主负责 UI、审批呈现、消息关联和资源策略。

### 2. 端到端公开调用、事件与资源流

```text
宿主构造 Options / ClaudeAgentOptions
  → 选择字符串输入或持续用户消息流
  → SDK 解析 bundled CLI（或显式路径），启动子进程并完成 initialize
  → init 提供 session_id、模型、工具、权限模式、CLI 版本和部分 capabilities
  → CLI 产生 assistant / 可选 stream_event / Hook / task / state 等消息
  → 需要交互时，控制请求进入 canUseTool 或 Hook；宿主返回 allow/deny/输入改写
  → 工具结果进入对话，Agent 可继续后续模型请求
  → 一个 turn 产生 ResultMessage；持续输入可继续产生更多 turn 和 result
  → 后台任务可在 result 后继续通知，并触发 synthetic follow-up turn
  → interrupt 只中断当前工作；disconnect/close 处理客户端和进程资源
  → 持久 transcript 可供以后 resume/fork，但不恢复进程和文件系统
```

异常路径不汇入同一终点：初始化拒绝可有 `startup_failure_reason`，早期进程失败可无 result，流可截断，崩溃后的合成 result 可把 usage/cost 置零，超大 CLI 消息可触发 `CLIJSONDecodeError`。因此“收到 result”“流结束”“idle”“所有任务结束”“进程退出”必须分别观察。

### 3. 状态、事实和句柄持有者

| 事实或资源 | 公开可见持有者与读取方式 | 边界 |
| --- | --- | --- |
| 当前客户端/进程句柄 | TypeScript `Query`、Python `ClaudeSDKClient` | 句柄失效不等于 Session 消失 |
| 初始化能力和版本 | init `SystemMessage`、`initializationResult()` | 字段和 capabilities 有 CLI 最低版本 |
| 当前 turn 结果 | `ResultMessage` 及其 UUID、origin、terminal reason、usage | streaming 中有多个 result；不是 Session 总结算 |
| 对话历史 | 本地 transcript，默认 `~/.claude/projects/<encoded-cwd>/*.jsonl`；Session 查询函数 | 可禁用持久化；磁盘满可丢 transcript 写入；不含文件系统状态 |
| 实时流文本 | 宿主累计 delta，或消费完整 AssistantMessage | 截断时终止事件可缺失；不能重复拼接完整消息和 delta |
| 当前任务集合 | `background_tasks_changed` 全量快照及 task 事件 | 重启先清空本地集合；同 task 多 run 用 `run_id` |
| 待审批请求 | callback 的 request/tool IDs，重初始化后的 pending requests | 可重派发，需幂等；不是持久审批通用保证 |
| 成本和 usage | result 中客户端估算值 | 非权威账单；恢复和累计可能重复，崩溃可能归零 |
| 遥测 | CLI 直接导出 OpenTelemetry | SDK 本身不生成遥测；buffer 和进程终止可丢数据 |

### 4. 关键策略及归属

- **权限和 Hook 策略**由 Claude Code 的公开裁决流程执行，宿主通过 callback 提供决策；配置可让请求在进入宿主前短路。
- **取消与队列**由 CLI 和 SDK 控制面共同暴露。receipt 只是快照，Python buffer drain 是宿主必须完成的客户端协议步骤。
- **恢复**以持久 Session 对话为入口；宿主选择 `continue`、ID resume、截断或 fork。没有证据支持进程、文件和副作用的统一恢复。
- **重试、流 watchdog 和 API 超时**主要由子进程环境变量配置；单次 response header 超时不等于整个流或 Session 总超时。
- **背压与慢消费者**：已读页面说明持续迭代和 buffer 的若干行为，但没有形成通用队列容量、丢弃或背压保证，保留为证据缺口。
- **版本策略**由包捆绑、changelog、最低版本和 capabilities 共同承担；跨语言字段透传要求开放枚举处理。

### 5. 方案解决的问题与代价

调研推断：复用成熟 CLI 让 SDK 不必重新实现工具、权限和 Session，并用统一消息面覆盖多种宿主语言；代价是把分布式系统常见的断线、重复、迟到和未知结果引入本地调用。`Query` 或 Client 看似普通异步迭代器，实际上同时关联进程、turn、对话、任务和外部副作用。

这种形态适合希望复用 Claude Code 产品能力、能接受子进程资源的宿主。它不直接回答进程内 Rust SDK 是否应暴露相同接口，也不证明远程客户端可以无损复制本地控制面。远程化时，callback 等待、重连重派发、stderr、进程所有权和 transcript 位置都需要新的协议与部署决策。

## 推断与假设

1. **调研推断**：本项目若采用进程管理 SDK，应把进程句柄、调用/turn、Session、task run 分成不同公共概念。依据是[状态与事实持有者](#3-状态事实和句柄持有者)，不是官方对本项目的建议。
2. **调研推断**：稳定公共协议不应直接暴露 Provider 原始事件为唯一输出；可同时提供完整消息和可选增量，但需明确截断及去重规则。
3. **调研推断**：事件去重键、重连游标、慢消费者策略和副作用协调仍需本项目设计。本案例没有证明任何全局 exactly-once。
4. **假设**：契约测试替身可以在不启动真实模型的情况下覆盖消息、错误和控制面。已读官方资料没有提供稳定通用替身，需其他来源或后续设计验证。
5. **假设**：with/without 方法可用于比较 SDK 接入方案。只有在任务、模型、工具、样本和 grader 可控时才成立；不能把插件 eval 的 `Δ` 直接改名为 SDK 因果效果。

## 失败、差异与限制

- 动态文档没有固定 commit，页面中的最新版本和最低版本会继续变化；本案例只对 2026-12-11 实际正文负责。
- 没有源码、构建或运行证据。私有实现、实际时序稳定性、性能、资源上限和故障恢复效果均未验证。
- TypeScript/Python 参考为定向阅读，未覆盖每个类型和每个扩展页面；`agent-loop`、`session-storage`、`file-checkpointing` 等只保留已读参考中的交界。
- 两种语言并不对称：控制句柄、错误异常、环境合并、字段建模和实验功能均可能不同，不能把 TypeScript 事件联合当成 Python 的完整静态类型承诺。
- 官方 `AbortError` 是 TypeScript 公开类型化 API 中明确的 SDK error class，但启动/进程失败仍可只是普通 `Error`；Python 另有异常层级。跨语言错误映射会损失信息。
- 成本、OpenTelemetry 和下游任务得分都不是权威事实日志：成本是客户端估算，遥测可能静默丢失，任务得分受 Agent 与模型共同影响。
- 官方文章 HTML 已取得但未提取正文，未采用；没有以此为缺口扩大来源。
- 本案例没有读取非英文翻译，不判断其同步或一致性。

## 范围变化与停止

没有新增来源、资料类别或研究问题。`plugin-evals` 属于同一官方来源内、计划允许且直接回答评价问题的文档，只登记为覆盖补全。官方文章未取得可核查正文，因此排除而不是扩大处理。

停止理由：官方目录筛查已完成，计划点名的直接相关页面均已采用、部分采用或记录排除/缺口；八个问题已有足以支持方案比较的公开契约证据。继续阅读工具、部署或 Loop 细节只会进入非目标，不能补足未运行的效果和实现证据。本案例完成的是**本次定向取证动作**，不是官方来源的全量覆盖。

## 汇入专题的结论

### 候选机制

1. 以“宿主外观管理本地 Agent 子进程”为独立 SDK 形态，与进程内 Runtime 和远程客户端比较，不预设最终形态。
2. 公共对象至少区分客户端/进程、调用、turn result、Session 和 task run；TypeScript `Query` 与 Python Client 提供两种外观组织对照。
3. 结果内错误与无 result 的启动/进程异常分层建模；保留 `stop_reason`、`terminal_reason`、原始错误和未知值。
4. 流式事件与持久事实分开读取；以 UUID、request ID、tool use ID、task/run ID 关联，明确重复、迟到和缺失处理。
5. 权限 callback 不是全量观察点；契约测试需覆盖规则和模式的短路、Hook 合并及失败策略。
6. 取消、重连和恢复分别定义，不合并成“取消后可自动续跑”；重派发需幂等，恢复对话不承诺恢复副作用。
7. 包版本、CLI/Runtime 版本和开放 capabilities 共同构成兼容边界；跨语言绑定需要最小公共语义和语言特定扩展。
8. 进程、transcript、遥测 buffer 和长 Session 内存纳入资源模型；关闭和逻辑结算分别验证。
9. 评价采用确定性契约、集成实验、开发者评价、下游任务结果四组证据，重复运行、设置基线、固定模型并排除不可比结果。

这些机制的公开依据和代价见[技术方案系统分析](#技术方案系统分析)。Topic 综合还需与其他固定版本源码来源交叉验证，不能直接把 Claude Code 的产品机制写成普遍需求或本项目已确认设计。

### 评价线索与后续证据需求

- 可先定义无需模型的契约测试矩阵：单次/持续输入、结果/异常、未知事件、取消 drain、权限短路、版本能力和关闭清理。
- 后续若获运行授权，再测量启动和首消息延迟、进程/内存、断线关联、流截断诊断及迁移成本；本次不提供量化值。
- 下游效果评价需明确 without-SDK 或旧接入基线、样本、重复次数、grader、模型版本、成本与异常样本规则；不能复用插件得分替代。
- 主要待补证据：稳定测试替身、慢消费者/背压、精确 turn 边界、跨进程协议细节、外部 SessionStore 一致性，以及源码或其他 SDK 形态对这些候选机制的反例。
