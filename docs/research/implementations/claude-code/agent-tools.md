# Claude Code：Agent Tools 官方资料案例

## 基本信息

- 项目名称：Claude Code / Claude Agent SDK
- 资料入口：[Claude Code 官方文档索引][idx]
- 仓库地址、许可证、commit SHA：不适用。本案例只读取动态官方文档，没有读取或执行私有实现，也没有把文档中提到的公开仓库链接扩展为新的源码来源。
- 调研日期：2026-12-09（所有采用页面的实际读取日期）
- 关联 Topic 与研究计划：[AGENT-003：Agent Tools 需求调研](../../../topics/AGENT-003-TOOLS-REQUIREMENTS/00-research-plan.md)
- source_id：claude-code
- 状态：已完成。这里只表示官方目录筛查、直接相关候选处置和限定阅读已经完成，不表示私有实现或运行时问题都有答案。
- 覆盖结论：`explicit_gap`。公开资料无法证明私有分发实现、实际并发上限、取消及时性、外部资源释放、崩溃恢复和副作用恰好一次等保证。

## 研究问题与范围

本案例回答研究计划中的五类问题：Tools 的领域边界；工具声明、注册、发现、校验和调用；执行生命周期及失效语义；不同场景增加的要求；可供专题综合的功能与非功能需求线索。

允许使用的资料是 Claude Code 和 Claude Agent SDK 官方动态文档及官方文章。本次目录筛查后，直接证据均来自当前官方文档，没有另行增加官方文章、博客、搜索摘要、第三方资料或源码来源。搜索摘要没有作为行为证据。

覆盖方式包括两步：先完整读取官方索引，再按研究问题阅读直接相关正文。阅读重点是：

- 自定义工具的名称、描述、输入 schema、handler、结果和注解。
- 工具注册、延迟加载、模型可见性、调用标识和结果关联。
- 权限、审批、hooks 和 mods 对执行准入及结果的干预。
- MCP 工具的连接状态、schema 交界、错误、超时、重试和长任务。
- 流式输入、取消、并行、进度、可观察性和进程退出边界。
- experimental Code Mode 只作为替代调用路径，不上升为稳定核心契约。

非目标沿用研究计划：不展开具体内置工具生态，不研究完整 MCP 传输、服务发现和客户端生态，不设计完整权限产品，不展开 Loop、Session、Runtime、模型提供方或前端，也不评价内置工具是否好用。文档中的这些领域只在影响内部 Tools 契约时引用。

## 来源与永久链接

本案例没有固定版本源码永久链接。所有正文证据都来自 `https://code.claude.com/docs/` 下的动态页面，统一记录实际读取日期为 2026-12-09。页面没有提供可直接复核的页面级固定快照或统一发布日期，因此文中的版本号只表示页面明确写出的功能引入版本或行为变化，不表示整个页面冻结在该版本。

维护状态按页面记录如下：

- 除下列特别标记外，采用页均为当前在线、动态维护文档，页面本身未标记 preview、beta 或 experimental；这不构成 API 永不变化的承诺。
- [Code Mode][code] 明确标记 experimental、默认关闭，并说明可能变化或移除。
- [SDK OpenTelemetry][otel] 的 tracing 明确标记 beta，span 名称和属性可能变化；metrics 和 log events 不适用这一 beta 标记。
- [TypeScript SDK V2 session API](https://code.claude.com/docs/en/agent-sdk/typescript-v2-preview.md) 在目录中明确标记 removed，已排除，不与当前 `Query` API 混用。
- [Mods overview][modsover] 没有 preview 标记；页面说明早期访问开关 `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS` 已被当前版本忽略，不能据此把 mods 继续称为 early access。
- 多数页面含有“某版本起”或“某版本前”的说明。本文保留与所引行为直接相关的版本条件；没有逐条建立完整变更史。

## 资料发现与覆盖记录

- 覆盖方式：官方目录筛查加按问题定向阅读。
- 官方目录：[llms.txt][idx]，2026-12-09 完整读取 1—440 行。目录列出 220 个英文页面，并链接其他语言目录。
- 其他语言目录：未继续读取。它们按目录标注覆盖同一组 220 页的翻译，不改变本案例的英文正文证据范围；这是一项覆盖限制，不声称核对了翻译是否同步。
- 固定版本目录或树清单：不适用，本案例未读取源码。
- 目录不可用时的替代发现：不需要，目录成功取得并完整读取。
- 证据边界：下表的“采用”表示实际读取了登记范围，不表示读完全站；“排除”表示经目录标题、摘要和本案例问题判断不需要阅读正文，或已有更直接证据覆盖。

### 直接相关候选处置

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| [官方文档索引][idx] | 全部 | 采用 | 完整筛查 220 个英文页面，作为候选发现和停止条件依据。 |
| [Give Claude custom tools][ct] | 声明、schema、结果、异常、并行、SDK 差异 | 采用 | 自定义工具的主要公开契约；阅读全文。 |
| [TypeScript SDK reference][ts] | 精确类型、权限、hooks、消息、后台任务 | 采用 | 限定读取工具、Query、权限、消息、hook、结果和任务类型段。 |
| [Python SDK reference][py] | 精确类型、取消、hook 和 SDK 差异 | 采用 | 限定读取工具、interrupt、`ToolUseBlock`、`ToolResultBlock` 和 hook 类型段。 |
| [How the agent loop works][loop] | 工具调用与结果回送、并行、错误交界 | 采用 | 只取 Tools 与 Loop 的直接交界；阅读全文。 |
| [Scale to many tools with tool search][search] | 注册、可见性、延迟加载、能力变化 | 采用 | 说明注册不等于完整 schema 已进入模型上下文；阅读全文。 |
| [Connect to external tools with MCP（SDK）][sdkmcp] | 注册、连接状态、schema 和错误交界 | 采用 | 限定读取 145—380、720—905 行，不展开完整传输。 |
| [Connect Claude Code to tools via MCP][mcp] | 动态可用性、超时、重试、长任务、输出限制 | 采用 | 限定读取 303—635、1735—1880 行，不展开安装、认证和服务发现。 |
| [Configure permissions（SDK）][perm] | 执行准入、规则、审批顺序 | 采用 | 权限产品与 Tools 的直接交界；阅读全文。 |
| [Intercept and control agent behavior with hooks][hooks] | 执行前后干预、失败、超时、取消 | 采用 | SDK callback hooks 的主要行为证据；阅读全文。 |
| [Hooks reference][hookref] | 各失败分支、事件字段、defer、异步 hook | 采用 | 限定读取公共输入、Pre/Post/Failure/Batch、PermissionRequest 和异步段。 |
| [Handle approvals and user input][input] | 审批等待、修改输入、拒绝结果、长等待 | 采用 | 区分工具审批与用户澄清；阅读全文。 |
| [Stream responses in real-time][stream] | 工具输入增量、完整性、调用观察 | 采用 | 证明 partial JSON 不是已校验执行请求；阅读全文。 |
| [Observability with OpenTelemetry][otel] | 进度、权限等待与执行耗时、导出限制 | 采用 | 阅读全文；tracing 为 beta。 |
| [Monitoring][mon] | `tool_decision`、`tool_result` 字段和关联 | 采用 | 限定读取 807—1113 行的事件关联与工具事件定义。 |
| [Error reference][err] | 未知工具、schema、长名称、连接中断和未决副作用 | 采用 | 限定读取 2784—2834、4858—4927 行。 |
| [Troubleshoot the Agent SDK][trouble] | 大消息、进程终止、取消与恢复边界 | 采用 | 阅读全文，只采用与 Tools 直接相关部分。 |
| [How Claude Code works][how] | 工具角色、会话事实、取消和 checkpoint 边界 | 采用 | 阅读全文，不继承其中 Loop 结论为私有实现事实。 |
| [Run Claude Code programmatically][headless] | 后台任务退出、SIGTERM、MCP 结果丢失 | 采用 | 限定读取 77—126 行。 |
| [Interactive mode][interactive] | 中断、后台化、排队输入 | 采用 | 限定读取 17—43、305—417 行。 |
| [Configure permissions（CLI）][permref] | rules、hooks、mods 的实际优先级 | 采用 | 限定读取 658—689 行，不展开完整权限产品。 |
| [Run tool calls from code with Code Mode][code] | 实验性批量调用、权限、取消和观察 | 采用 | 阅读全文，只作为 experimental 替代路径。 |
| [Mods overview][modsover] | 进程内扩展边界、信任与部署差异 | 采用 | 阅读全文，只采用工具注册和拦截相关事实。 |
| [React to events with a mod][modsevents] | 中间件、拒绝、重试、只读判定和失败策略 | 采用 | 阅读全文。 |
| [Use the mods API][modsapi] | mod 工具注册、后台工作和 interrupt | 采用 | 阅读全文，排除 UI、模型调用和跨会话产品细节。 |
| [Tools reference](https://code.claude.com/docs/en/tools-reference.md) | 具体内置工具行为 | 排除 | 属于计划明确排除的内置工具生态；跨页链接已足以说明通用交界，不阅读工具清单。 |
| [Hooks guide](https://code.claude.com/docs/en/hooks-guide.md) | hooks 使用示例 | 排除 | SDK hooks 与 Hooks reference 已回答行为问题，使用示例不会增加契约证据。 |
| [Choose a permission mode](https://code.claude.com/docs/en/permission-modes.md) | 完整权限模式产品 | 排除 | 直接交界已由 SDK permissions 和 CLI precedence 段覆盖；分类器产品策略不展开。 |
| [Send messages to a running agent](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode.md) | 运行中输入与 interrupt | 排除 | 当前 TypeScript/Python reference、交互和 headless 页已覆盖 Tools 所需取消边界，不重复阅读输入模式教程。 |
| [Agent SDK sessions](https://code.claude.com/docs/en/agent-sdk/sessions.md) / session storage | Session 持久化 | 排除 | 属 Session 专题范围；本案例只采用 Hooks reference 的 deferred tool 和 MCP 页的任务恢复交界。 |
| [Get structured output from agents](https://code.claude.com/docs/en/agent-sdk/structured-outputs.md) | Agent 最终结构化输出 | 排除 | 不是工具结果 schema；流式页只保留其 unvalidated tool input 提醒。 |
| [Plugins in the SDK](https://code.claude.com/docs/en/agent-sdk/plugins.md) / 插件创建、安装、市场 | 插件分发和加载 | 排除 | 不设计插件平台；仅 mods 的工具注册与调用拦截属于直接交界。 |
| [Mods reference](https://code.claude.com/docs/en/plugins/mods/reference.md) | mods 生成类型与完整限制 | 排除 | overview、events、API 已回答本案例问题；生成类型、UI 属性和完整产品限制不新增内部 Tools 抽象。 |
| [TypeScript SDK V2 session API (removed)](https://code.claude.com/docs/en/agent-sdk/typescript-v2-preview.md) | 已移除 preview API | 排除 | 目录明确标记 removed；使用当前 `Query` 参考，避免混用废弃模型。 |
| [Hosting the Agent SDK](https://code.claude.com/docs/en/agent-sdk/hosting.md) / secure deployment | 部署、隔离和多租户 | 排除 | 属部署能力；子进程交界已由 observability 和 troubleshooting 证明。 |
| [Glossary](https://code.claude.com/docs/en/glossary.md) | 术语 | 排除 | 直接正文已给出本案例所需定义，无需重复术语表。 |
| Agent SDK overview、quickstart、examples、configuration、migration guide | 导航、入门和配置教程 | 排除 | 更直接的专题文档与 SDK reference 已覆盖；不把示例当作额外行为证据。 |
| 其他平台、云、桌面、Remote Control、移动、Chrome、Code Review、PR、CI 页面 | 产品平台与工作流 | 排除（类别归并） | 不回答通用 Tools 契约，且属于计划非目标。 |
| agents、subagents、agent teams、workflows、worktrees、Skills、Artifacts、channels、scheduled tasks、goal 等 | 编排与具体扩展生态 | 排除（类别归并） | 不展开 Loop、Session 或具体工具生态；后台任务只采用 SDK reference 和 MCP 的直接交界。 |
| 完整插件市场、组织管理、安装、认证、云环境、网关、费用、采用、法律与合规 | 管理和部署 | 排除（类别归并） | 不增加内部 Tools 契约信息。 |
| sandboxing、sandbox environments、checkpointing | 隔离与文件回滚产品 | 排除（类别归并） | 不设计沙箱或 checkpoint；只引用 How Claude Code works 中“文件 checkpoint 不能回滚远程副作用”的边界。 |
| 完整 MCP quickstart、managed MCP、组织连接器与传输配置 | 协议部署和服务管理 | 排除（类别归并） | 只保留 MCP 页面中影响工具声明、执行、错误和任务的部分。 |
| Model configuration、fast mode、advisor、output styles、终端与界面设置 | 模型和前端 | 排除（类别归并） | Code Mode 是唯一保留的实验性替代调用模型，其余不展开。 |
| 其他语言目录及页面 | 翻译版本 | 排除（类别归并） | 英文目录与正文已经足够；未核对翻译同步状态。 |

同一来源内补读了 mods、监控、错误参考、交互与 headless 页面，因为它们直接补足工具拦截、可观察性、失败分类、取消和资源边界。这些页面都属于计划允许的官方文档，没有新增来源、资料类别或研究问题。

## 术语与阅读约定

| 术语 | 本案例中的含义与边界 |
| --- | --- |
| 工具声明（tool definition） | 名称、描述、输入 schema、handler 及可选注解的组合。声明存在于宿主或 MCP server，不等于模型已经看到完整定义。[CT][ct] |
| 注册工具 | 已加入 SDK MCP server、远程 MCP server 或 mod 的工具。连接状态、schema 过滤、长名称和 tool search 还会决定它能否进入模型上下文。[SDK MCP][sdkmcp] |
| 工具可见性 | 模型当前能发现或调用工具的状态。`tools` 只控制内置工具是否进入上下文；tool search 可先只给摘要；MCP 工具有独立命名与加载路径。[Permissions][perm] |
| 模型工具调用（`tool_use`） | 模型生成的内容块，至少有 `id`、`name`、`input`。它是调用意图，不证明执行已接受或已发生。[Python reference][py] |
| 调用标识（`tool_use_id`） | 公开消息、hooks、权限事件、后台通知和 OpenTelemetry 用于关联一次调用的标识。权限控制包络另有 `requestId`，不能混为同一字段。[TypeScript reference][ts] |
| 执行请求 | 经过完整性、工具解析和参数校验后，准备进入权限与执行路径的请求。这是本案例的分析术语，不是文档公开的统一类型名。 |
| 执行结果（`tool_result` / `CallToolResult`） | 回送给模型并可同时供程序观察的结果。MCP 自定义结果含 `content`，可选 `structuredContent` 和 `isError`；API 消息块通过 `tool_use_id` 关联调用。[Custom tools][ct] |
| hook | 在生命周期事件上观察或干预调用的扩展。SDK callback、settings command/HTTP hook 与 mod handler 的运行位置和能力不同，不能只按同名事件推断等价。[Hooks][hooks] |
| mod | 在 Claude Code 进程内运行的 JavaScript/TypeScript 插件，能以 middleware 方式观察、改写或直接回答工具事件。它不是 MCP server，也不是 settings hook。[Mods][modsover] |
| 后台任务 | 已脱离前台等待、以任务标识继续跟踪的工作。Claude Code 本地自动后台任务与服务端 MCP task 的所有者和退出后生命周期不同。[MCP][mcp] |
| 工具注解 | `readOnlyHint`、`destructiveHint`、`idempotentHint`、`openWorldHint` 等声明方提示。它们会影响并行、权限或重试策略，但不构成副作用隔离或安全证明。[TypeScript reference][ts] |
| deferred tool call | 非交互单工具调用可被 PreToolUse hook 延迟到后续进程恢复；pending call 保存在 transcript 中。它不等于后台执行，也不等于已经产生结果。[Hooks reference][hookref] |

下文把官方页面直接陈述的行为标为“文档事实”。没有加此标签的机制划分、比较和设计含义均为“调研推断”。“运行事实”只来自实际执行，本案例没有此类事实。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [llms.txt][idx] | 1—440，全文 | 文档事实 | 220 个英文页面的目录、资料类别、页面状态和候选处置基础。 |
| [Custom tools][ct] | 1—924，全文 | 文档事实 | 自定义工具四部分、Zod/JSON Schema、进程内 MCP server、结果块、注解、异常、内容差异和并行提示。 |
| [TypeScript reference][ts] | 207—329、643—960、1382—1900、2321—2400、2658—2817、3183—3355、5523—5550、5694—6003 | 文档事实 | `tool()`、server、权限参数、调用关联、hook 输入输出、interrupt、进度和后台任务公开类型。 |
| [Python reference][py] | 90—304、648—800、1996—2025、2106—2295 | 文档事实 | `@tool`、schema 形式、interrupt 缓冲行为、`ToolUseBlock`、`ToolResultBlock` 和 hook 类型差异。 |
| [Agent loop][loop] | 1—476，全文 | 文档事实 | 模型可产生多个工具调用；SDK 执行并回送结果；权限拒绝成为工具结果；只读/修改状态并行策略。 |
| [Tool search][search] | 1—170，全文 | 文档事实 | 默认延迟加载、摘要、每次最多加载 5 个、compaction 后重载、10,000 工具目录上限和 `alwaysLoad`。 |
| [SDK MCP][sdkmcp] | 145—380、720—905 | 文档事实 | 连接状态、全限定名、工具列表快照、schema 转换失败、连接/执行超时和大输出写文件。 |
| [Claude Code MCP][mcp] | 303—635、1735—1880 | 文档事实 | 动态工具列表、等待路径、超时、本地自动后台、服务端 task、取消、重放、schema 和输出限制。 |
| [SDK permissions][perm] | 1—368，全文 | 文档事实 | 权限评估顺序、可见性与执行准入分离、`canUseTool` 条件、修改输入和拒绝反馈。 |
| [SDK hooks][hooks] | 1—910，全文 | 文档事实 | Pre/Post/Failure/Batch、决策合并、输入输出改写、失败开放/阻断、超时和 pending 调用取消。 |
| [Hooks reference][hookref] | 743—803、1863—2630、4274—4406 | 文档事实 | `tool_use_id`、defer、未知/无效/拒绝/失败/取消的事件差异、批次结算和异步 hook 退出行为。 |
| [User input][input] | 1—838，全文 | 文档事实 | 审批 callback 暂停调用、可无限等待、输入修改、拒绝消息、长等待应使用 defer。 |
| [Streaming output][stream] | 1—335，全文 | 文档事实 | 工具输入增量、完整 AssistantMessage 顺序、截断流中的不完整输入和 UI 观察限制。 |
| [SDK observability][otel] | 1—254，全文 | 文档事实 | CLI 子进程导出 telemetry、tool 子 span、结构信息默认值、静默导出失败和批量丢失窗口。 |
| [Monitoring][mon] | 807—1113 | 文档事实 | `tool_decision` 与 `tool_result` 的字段、拒绝不生成 result 事件、关联键和敏感内容开关。 |
| [Error reference][err] | 2784—2834、4858—4927 | 文档事实 | 无效 schema、128 字符名称、未知工具继续 Turn、连接关闭后结果不确定和重试风险。 |
| [SDK troubleshooting][trouble] | 1—228，全文 | 文档事实 | 大工具消息超过宿主缓冲、已发生修改不回滚、进程/流错误与工具结果错误的分层。 |
| [How Claude Code works][how] | 1—230，全文 | 文档事实 | 工具结果反馈、会话记录、Esc 取消、排队输入和文件 checkpoint 的远程副作用边界。 |
| [Headless][headless] | 77—126 | 文档事实 | 后台工作退出等待、MCP 结果丢失、SIGTERM 无 Turn 结果、进程树终止和恢复边界。 |
| [Interactive mode][interactive] | 17—43、305—417 | 文档事实 | Esc/Ctrl+C、Ctrl+B、后台输出文件、退出清理、排队输入和可后台化工作分支。 |
| [CLI permissions][permref] | 658—689 | 文档事实 | deny/ask rules 不被普通 hook allow 跳过；mods 在不同管理配置下可能改变优先级。 |
| [Code Mode][code] | 1—417，全文 | 文档事实 | experimental 代码内多工具调用、权限和 hook 交界、取消不回滚及独立后台资源检查。 |
| [Mods overview][modsover] | 1—269，全文 | 文档事实 | 进程内 handler、权限信任、运行位置、与 settings hook/MCP 的区别。 |
| [Mods events][modsevents] | 1—501，全文 | 文档事实 | `tool.call` / `tool.check` middleware、短路、结果隐瞒、显式重试、只读提示和失败策略。 |
| [Mods API][modsapi] | 1—472，全文 | 文档事实 | `$.tool.register`、JSON Schema、全限定名、后台工作和中断后调用拒绝。 |

## 运行验证

未运行 Claude Code、Agent SDK、第三方项目、安装命令、网络服务或真实模型，没有产生 API 费用。本任务只允许公开资料取证，研究计划也不默认授权运行第三方项目。下载的页面只作为文本阅读，没有执行其中代码。

因此本文没有运行事实，不能验证实际调度顺序、性能、并发上限、取消延迟、进程或线程是否退出、外部副作用是否停止、资源是否释放以及恢复后是否重复执行。文档中的版本号、默认值和错误文本均按文档事实记录，不写成已在当前机器复现。

## 对研究问题的回答

### 1. Agent Tools 的概念、领域模型和能力边界是什么？

文档事实支持把以下对象分开：

1. **声明与注册**：宿主通过 `tool()` / `@tool` 定义名称、描述、输入 schema 和 handler，再由 `createSdkMcpServer()` / `create_sdk_mcp_server()` 组成进程内 server，传入 `mcpServers`。[Custom tools][ct]
2. **模型可见定义**：tool search 可以先只展示工具摘要，需要时才加载完整定义；连接失败、schema 不可转换或全限定名过长也会使注册工具不进入模型上下文。[Tool search][search] [MCP][mcp]
3. **模型调用**：`ToolUseBlock` 公开为 `id`、`name`、`input`，流式路径则先出现未完成的 JSON 片段。[Python reference][py] [Streaming][stream]
4. **执行准入**：hooks、deny/ask rules、permission mode、allow rules 和 `canUseTool` 决定调用能否执行，与是否可见是不同问题。[Permissions][perm]
5. **执行与结果**：handler 或外部 server 产生结果，SDK/CLI 将结果关联到原调用并作为后续用户消息中的 `tool_result` 回送模型。[Agent loop][loop]
6. **执行资源**：本地进程、远程 server、后台任务和服务端 MCP task 可能在工具结果返回后继续存在，不能用一次 `tool_use` 代表整个资源生命周期。[MCP][mcp]

本地工具与外部协议工具在公开接入上共享 MCP 命名和结果形状，但执行位置不同：SDK MCP handler 在应用进程内，远程 MCP 工具由 server 执行。[Custom tools][ct] 模型服务自己执行的 server tool 又不同；mods 文档明确说明这类调用不由 Claude Code 执行，因此不会触发它的 `tool.call` 或 `tool.check`。[Mods events][modsevents]

调研推断：内部 Tools 契约至少需要区分“声明已注册”“定义对模型可见”“调用已完整且校验通过”“执行已准入”“执行已结束”“结果已关联”“结果已进入后续模型上下文”“外部资源已释放”。这些阶段在公开文档中有不同观察和失败路径，不能合成一个 `completed` 布尔值。

### 2. 工具怎样被声明、注册、发现、校验和调用？

**声明与 schema。** TypeScript `tool()` 接收 Zod raw shape；Python `@tool` 接收简单类型字典、完整 JSON Schema 或 `TypedDict`。文档说明 handler 接收经过校验的参数。[Custom tools][ct] [Python reference][py]

**注册与命名。** SDK 自定义工具放入进程内 MCP server 后，以 `mcp__<server>__<tool>` 全限定名暴露。mod 通过 `$.tool.register` 注册名称、描述和 JSON Schema，并以 `mcp__<plugin>__<tool>` 处理调用。[SDK MCP][sdkmcp] [Mods API][modsapi]

**发现与可见性。** tool search 默认推迟 SDK MCP 等工具的完整 schema；模型先看到可用摘要，需要时搜索，默认每次最多加载 5 个相关工具。已加载定义在相关消息被 compaction 后可能需要重新搜索，`alwaysLoad` 可豁免延迟。[Tool search][search] 远程 server 的 `list_changed` 可刷新列表，刷新失败时继续使用旧列表；连接和重连会改变可用性。[MCP][mcp]

**声明过滤。** TypeScript 中无法转换为 JSON Schema 的工具会被单独排除并产生 `CLAUDE_SDK_MCP_TOOL_SCHEMA_UNCONVERTIBLE` warning，其他工具保留。MCP 全限定名超过 128 字符时不发给模型；不符合 API 规则的 input schema 也可能使单个工具被排除。[SDK MCP][sdkmcp] [MCP][mcp] [Errors][err]

**调用完整性。** 流式 `input_json_delta` 只是片段；若工具块仍 open 就收到 `message_stop`，输入必须视为不完整。完整 `AssistantMessage` 甚至可能先于相应 `content_block_stop` 到达，因此观察者不能只按事件到达先后推断可执行状态。[Streaming][stream]

**解析失败。** 未知名称、schema 或工具特定校验失败会以 `tool_use_error` 结果反馈，文档说明这类执行前拒绝不触发 PreToolUse 或 PostToolUseFailure。未知名称通常使 Turn 继续，而不是直接终止整个 Agent。[Hooks reference][hookref] [Errors][err]

**结果关联。** Python 公开 `ToolResultBlock.tool_use_id`；TypeScript hooks、权限拒绝、后台通知和 telemetry 也使用同一调用标识。审批控制包络的 `requestId` 是另一层请求—响应关联键。[Python reference][py] [TypeScript reference][ts]

### 3. 工具执行需要哪些生命周期与失效语义？

**准入不是执行。** `canUseTool` 只在权限流程需要 prompt 时调用；前序规则或模式已批准的调用不会进入该 callback，因此它不是全量执行审计点。[Permissions][perm] [User input][input]

**拒绝是一种结果。** 权限拒绝会作为工具结果反馈模型，使模型有机会调整；拒绝没有开始执行，应与 handler 已运行后的失败分开。[Agent loop][loop] [Hooks reference][hookref]

**业务失败与系统失败不同。** `isError: true` 让工具作者决定模型看到的业务错误内容；未捕获 handler 异常会转换为带原始异常消息的错误结果，Loop 可继续。[Custom tools][ct] 但 CLI 进程退出、宿主消息缓冲溢出或传输失败可能中断消息流，不能都包装成普通工具失败。[SDK troubleshooting][trouble]

**hooks 有明确时点。** PreToolUse 可允许、拒绝、要求审批、延迟或完整替换输入；PostToolUse 可追加上下文或替换模型看到的输出；PostToolUseFailure 处理已经开始执行后的失败。[Hooks][hooks] [Hooks reference][hookref] 输出改写不能撤销已发生的文件、命令或网络副作用。[Hooks reference][hookref]

**并行只是策略，不是无限制保证。** 文档说只读工具可并行，修改状态的工具顺序执行；自定义工具默认顺序执行，标记 `readOnlyHint: true` 才允许与其他只读工具并行。[Agent loop][loop] [Custom tools][ct] 并行调用的 PostToolUse 可并发执行，PostToolBatch 则在一批调用全部结算后、下一次模型请求前触发。[Hooks reference][hookref] 公开资料没有给出可依赖的并发上限或公平性保证。

**取消不是回滚。** Esc 或 SDK `interrupt()` 可中断当前响应或工具调用，但文档同时保留已经完成的工作；运行中工具被取消时，结果携带中断消息，不触发 PostToolUseFailure。[Interactive][interactive] [Python reference][py] [Hooks reference][hookref] 对 MCP 自动后台任务，取消会告知模型不再有结果，但不保证 server 停止或副作用未发生。[MCP][mcp]

**退出与恢复又不同。** 非交互进程退出时，本地自动后台 MCP 调用的结果会丢失；远程服务端 MCP task 可继续，并在原 Session 恢复后尝试重新跟踪，但要求 server 仍知道该任务。[Headless][headless] [MCP][mcp] SIGTERM 会终止仍在运行的 Bash 进程树且不记录当前 Turn 结果，这不能推广为所有外部资源的清理保证。[Headless][headless]

### 4. 不同使用场景会增加哪些要求？

- **只读与有副作用**：`readOnlyHint` 可影响并行，`readOnlyHint` 或 `idempotentHint` 可影响断线重放，但注解不被强制执行，标记只读的工具仍可能写磁盘。[Custom tools][ct] [MCP][mcp]
- **单个与并行**：并行调用需要独立标识、独立结果和独立结算；PostToolBatch 提供全批结算后的观察点，但不能据此推断事务性。[Hooks reference][hookref]
- **短任务与长任务**：普通 MCP 调用默认两分钟自动后台化后，模型先得到 task ID，真实结果通过通知到达；服务端 MCP task 则由 server 持有任务并可能跨客户端退出运行。[MCP][mcp]
- **本地与远程**：远程连接中断可能使调用结果不确定。文档明确提示“工具可能已经运行”，只允许对声明只读或幂等的调用自动重放一次。[Errors][err] [MCP][mcp]
- **有人监督与无人值守**：`canUseTool` 可无限等待；需要进程退出后等待人工输入时，文档建议使用 PreToolUse `defer`，把 pending call 留在持久 Session 中。[User input][input] [Hooks reference][hookref]
- **单次进程与恢复**：恢复时工具可能尚未连接，调用会形成有限等待后以 `No such tool available` 结束；deferred call 的工具仍不可用时，有独立的 `tool_deferred_unavailable` 路径。[MCP][mcp] [Hooks reference][hookref]
- **大结果与不可信内容**：成功 MCP 结果可能因 token、字符或传输限制被写文件、截断或省略部分结构；程序结果、模型可见文本和原始输出不是同一份事实。[MCP][mcp] [TypeScript reference][ts] telemetry 默认只记录结构信息，参数和输出需要显式开启，导出失败也可静默丢失。[Observability][otel]
- **实验性代码编排**：Code Mode 允许模型在 JavaScript 中组合多个调用，但取消不回滚已完成调用，停止外层 REPL 也不能替代检查其启动的后台资源。[Code Mode][code]

### 5. 对功能和非功能需求有什么证据线索？

文档事实支持专题继续评估以下要求，而不是直接照抄某个 API：

- 声明、注册、可见性和执行准入应分别建模，并提供可观察原因。
- 调用必须有稳定关联标识，流式片段不得提前成为执行请求。
- 参数错误、未知工具、权限拒绝、业务失败、执行异常、取消、超时和协议失败应有不同结算语义。
- 结果应区分程序消费结构、模型可见内容、错误标记、外部资源引用和被截断/省略状态。
- 并行策略应保留逐调用独立结算和批次观察，不把只读注解当成安全证明。
- 重试必须考虑结果不确定和重复副作用；幂等声明不足以证明恰好一次。
- 长任务应有独立任务标识、进度、最终通知和所有者，不能以“已后台化”代替“已完成”。
- 取消、超时、进程退出和恢复应分别说明对调用、结果、外部资源和持久事实的影响。
- 权限与 hook 的修改应留下关联观察；事后改写输出不得被理解为撤销副作用。
- 可观察性应有权限等待与实际执行的区分，并说明内容采集、隐私和丢失窗口。
- 可替换实现需要隔离 MCP 全限定名、SDK 语言差异和 experimental Code Mode，不让外部协议形状直接成为内部领域模型。

这些只是候选机制。正式需求仍需按 Topic 的七列表格写明适用对象、触发条件、行为、结果、依据和限定。

## 技术方案系统分析

### 1. 公开机制定位与分层

| 层 | 文档公开的入口和执行者 | 能证明的边界 |
| --- | --- | --- |
| 宿主应用层 | 应用用 TypeScript/Python SDK 创建工具、权限 callback 和 hooks，并消费消息流。 | 宿主持有自定义 handler 和审批 UI，但不等于宿主执行所有内置或远程工具。[Custom tools][ct] |
| SDK—CLI 交界 | Agent SDK 启动 Claude Code CLI 子进程，通过本地 pipe 通信；CLI 而非 SDK 本身导出 telemetry。 | 公开的是子进程产品架构，不是 Claude Code 内部分发源码。[Observability][otel] |
| 工具声明与发现层 | 内置工具配置、SDK/远程 MCP server、mod 注册和 tool search 共同决定当前工具集合及模型可见定义。 | 注册、连接、schema 合格、名称合格、搜索加载是不同条件。[Tool search][search] |
| 调用干预层 | mod `tool.call` middleware、settings/SDK PreToolUse、权限规则与模式、`canUseTool` 依次参与不同路径。 | mods 与管理配置会改变优先级，不能宣称所有部署只有一条固定权限链。[Mods events][modsevents] [CLI permissions][permref] |
| 执行层 | 内置工具由 Claude Code 执行，SDK MCP handler 在宿主进程，远程 MCP 工具在 server，server-side tool 由模型服务执行。 | 同名 `tool_use` 不代表同一执行所有者。[Mods events][modsevents] |
| 结果与事实层 | `CallToolResult`、消息中的 `tool_result`、hook 输入输出、transcript、后台通知和 telemetry 各保存不同视图。 | 原始输出、模型可见输出、程序结构化输出和遥测输出可能不同。[TypeScript reference][ts] |
| 长任务层 | Claude Code 本地后台任务与 server 持有的 MCP task 分开。 | 任务结果、进程退出和远程工作生命周期不由同一个终态覆盖。[MCP][mcp] |

文档没有公开产品主路径的私有类、函数或调度器实现。上表是对公开机制的分层，不是对私有源码模块的断言。

### 2. 端到端调用与结果流

按公开行为，一次普通自定义或 MCP 工具调用可以还原为以下顺序。可选分支已明确标出：

1. **注册**：宿主或 server 声明工具；SDK 进程内 server、远程 server 或 mod 提供执行入口。[Custom tools][ct] [Mods API][modsapi]
2. **发现与可见性**：CLI 取得当时可用的工具列表，应用 schema 和名称过滤；tool search 还可只展示摘要，待模型搜索后加载定义。[SDK MCP][sdkmcp] [Tool search][search]
3. **模型生成调用**：模型响应可含一个或多个 `tool_use`。流式观察者先收到名称和输入片段，只有完整块才具备继续解析的基础。[Agent loop][loop] [Streaming][stream]
4. **执行前解析**：未知名称、无效 schema 或工具特定校验失败直接形成 `tool_use_error`，不会开始执行，也不触发 PreToolUse/PostToolUseFailure。[Hooks reference][hookref]
5. **可选 mod 外层干预**：`tool.call` 可改写、短路、直接回答或调用 `next` 进入后续权限与执行。若 hook 抛错或超时且没有 `.catch`，默认跳过该 hook。[Mods events][modsevents]
6. **PreToolUse**：hook 可 allow、deny、ask、defer 或用 `updatedInput` 完整替换输入。多个 SDK Pre hooks 并行，决策优先级为 `deny > defer > ask > allow`；deny/ask rules 仍会继续评估。[Hooks][hooks] [CLI permissions][permref]
7. **权限与审批**：SDK 文档顺序为 hooks → deny rules → ask rules → permission mode → allow rules → `canUseTool`。前序已自动批准的调用不会进入 `canUseTool`；callback allow 也可修改输入，deny message 回送模型。[Permissions][perm]
8. **执行**：获准调用交给相应内置实现、宿主 handler 或远程 server。只读调用可并行，状态修改调用按文档策略顺序执行。[Agent loop][loop]
9. **长任务分支**：满足条件的 MCP 调用可自动后台化，前台 `tool_result` 只含占位信息，后续通知通过 `tool_use_id` 关联真实结果；服务端 MCP task 则可在接受任务后先返回。[MCP][mcp] [TypeScript reference][ts]
10. **执行后干预**：成功结果进入 PostToolUse，已开始执行后的失败进入 PostToolUseFailure；PostToolBatch 等待整批结算。Post hook 可改写模型看到的输出，但不能撤销外部行为。[Hooks reference][hookref]
11. **结果回送**：SDK 收集结果，以带相同 `tool_use_id` 的 `tool_result` 内容块回送模型，随后模型决定是否继续。权限拒绝也走结果反馈，而非都变成宿主异常。[Agent loop][loop] [Python reference][py]
12. **终止与清理**：普通错误结果可让 Turn 继续；进程崩溃、宿主缓冲溢出、SIGTERM、远程连接中断等可能越过普通工具结果路径。资源清理由具体执行所有者决定，公开文档没有统一保证。[SDK troubleshooting][trouble] [Headless][headless]

deferred call 是另一条恢复路径：仅限非交互且 Turn 中只有一个工具调用时，PreToolUse `defer` 不执行工具，结果带 `stop_reason: "tool_deferred"`，pending call 留在 transcript；后续 resume 再次触发 PreToolUse，allow 加完整 `updatedInput` 后才执行。[Hooks reference][hookref]

### 3. 状态与事实所有权

| 状态或事实 | 公开所有者与生命周期 | 不能直接推导的内容 |
| --- | --- | --- |
| 工具声明与 handler | 宿主应用、mod 或 MCP server 持有；注册后可在会话中提供工具。 | 不证明声明不可变，也不证明 handler 与调用同生命周期。[Custom tools][ct] |
| 当前工具列表 | CLI 按连接、缓存、动态刷新、schema/名称过滤和 tool search 状态组织。 | 不是永久注册表；失败刷新可继续使用旧列表。[MCP][mcp] |
| 模型调用 | 模型响应持有 `id/name/input`；完整消息和流式事件是两种观察粒度。 | 不证明输入已校验、已准入或已执行。[Streaming][stream] |
| 修改后的输入 | PreToolUse、PermissionRequest 或 `canUseTool` 可完整替换输入，后续权限检查使用修改后的值。 | 原输入与最终执行输入可能不同，不能只记录模型原始参数。[Hooks reference][hookref] |
| 执行状态 | 具体工具、宿主 handler、CLI 或远程 server 持有；长任务另有任务状态和通知。 | 前台返回、后台化和外部资源停止不是同一状态。[MCP][mcp] |
| 原始结果与模型结果 | 工具先产生原始输出；post hook 可替换模型可见输出，大结果还可能写文件或截断。 | 模型看到的文本不必然是完整原始事实。[Hooks reference][hookref] [MCP][mcp] |
| 程序结构结果 | TypeScript `tool_use_result` 可保存工具结构对象、MCP `structuredContent` 或资源链接；部分大小限制会省略结构。 | 不能假设模型文本可无损反解成程序结构。[TypeScript reference][ts] |
| 会话事实 | Claude Code 把消息、工具调用和结果写入会话 JSONL；deferred call 也可留在 transcript。 | transcript 是异步写入且可能落后内存，内部格式不是稳定外部协议。[Hooks reference][hookref] [Monitoring][mon] |
| 后台任务 | SDK 消息以 `task_id`、可选 `run_id`、`tool_use_id` 关联开始、进度、更新和完成；后台集合另有快照消息。 | 单条完成事件不能代替全量状态协调，进程重启后旧任务还可能被关闭。[TypeScript reference][ts] |
| 遥测 | CLI 子进程批量导出决策、结果、span 和事件。 | 遥测可能延迟或丢失，不是执行事实的唯一权威存储。[Observability][otel] |

调研推断：Tools 内部应把“执行事实”“回送模型的表示”“宿主观察表示”“持久记录”和“遥测副本”分开。它们通过调用标识关联，但不应相互冒充。

### 4. 关键策略及归属

**可见性策略。** tool search 属于模型上下文与工具发现交界，不是执行权限；`tools` 控制内置工具可见性，`allowedTools` / `disallowedTools` 主要控制执行准入，MCP 工具有独立路径。[Permissions][perm] [Tool search][search]

**并发策略。** 只读/修改状态分类和自定义工具默认顺序执行属于 Claude Code 调度策略；`readOnlyHint` 由工具作者提供，不是强制隔离。[Agent loop][loop] [Custom tools][ct] mods 暴露的 `isReadOnly` 也只是工具自己的报告，文档特别指出 WebFetch 和 Agent 虽报告只读仍会请求 URL 或启动子 Agent。[Mods events][modsevents]

**重试策略。** MCP 连接关闭时，HTTP/connector 只对标记 `readOnlyHint` 或 `idempotentHint` 的 pending 调用自动重放一次；其他调用返回结果不确定错误。mod middleware 还能显式再次调用 `next(e)`，这是扩展自行承担重复副作用的另一条路径。[MCP][mcp] [Mods events][modsevents]

**超时策略。** MCP 连接超时、工具 wall-clock 超时、首字节计时和 idle timeout 是不同机制；SDK server 也可配置工具超时。[MCP][mcp] [TypeScript reference][ts] PreToolUse 超时默认阻止该工具但 Turn 可继续，PostToolUse 超时保留原结果；hook callback 失败默认继续并产生 warning，`onFailure: "block"` 才能把部分失败改为阻断。[Hooks][hooks]

**输出控制。** 成功且无图像的 MCP 结果超过 25,000 tokens 时可写文件并替换为路径消息；错误文本约超过 11,000 字符时保留首尾并标记省略。HTTP/SSE 单响应和 WebSocket 单消息另有 16 MiB 限制。[MCP][mcp] Python 宿主消息缓冲默认 1,048,576 字符，溢出可导致 `CLIJSONDecodeError`，而工具已做的修改仍保留。[SDK troubleshooting][trouble]

**运行中输入与取消。** 排队消息通常等当前工具结束后在同一 Turn 送达；可后台化工作在立即发送消息时可继续运行，不可后台化工作则中断。[Interactive][interactive] Python `interrupt()` 不清空消息缓冲，调用方必须继续读取被中断任务的剩余消息和 ResultMessage，避免与下一次响应错配。[Python reference][py]

**审批等待与恢复。** `canUseTool` 等待期间工具暂停且权限 prompt 不自动超时；长等待用 defer 可把等待交给持久 Session。[User input][input] [Hooks reference][hookref] 传输间隙后的 reinitialize 可能重发 pending permission request，因此 callback 必须按 request ID 幂等处理；这只说明审批请求重发，不证明工具执行恰好一次。[TypeScript reference][ts]

**可观察性。** `claude_code.tool` 包含权限等待子 span `blocked_on_user` 和执行子 span `execution`；`tool_decision` 记录接受/拒绝，`tool_result` 只在实际执行完成后产生，拒绝不会生成该事件。[Observability][otel] [Monitoring][mon]

### 5. 方案如何维持关键正确性

从公开机制可作以下调研推断：

- **请求一致性**：完整 `tool_use`、参数校验、执行前干预和权限修改形成先后边界，避免把流式片段直接送入 handler。[Streaming][stream] [Hooks reference][hookref]
- **调用关联**：`tool_use_id` 贯穿结果、hooks、拒绝和 telemetry；长任务再增加 `task_id` / `run_id`，避免把任务生命周期硬塞进单次内容块。[TypeScript reference][ts]
- **结果反馈**：业务失败和权限拒绝可作为模型可读结果，使 Loop 能修正，而进程级故障仍由宿主错误路径处理。[Custom tools][ct] [SDK troubleshooting][trouble]
- **独立结算**：并行调用各自有结果和 PostToolUse，批次另有 PostToolBatch；后者提供屏障观察点，不提供事务保证。[Hooks reference][hookref]
- **副作用边界**：事前 deny 能阻止执行，事后 output rewrite 只能改变模型视图；断线错误明确保留“可能已经执行”的不确定性。[Hooks reference][hookref] [Errors][err]
- **长任务可观察性**：前台占位、任务通知、心跳和后台集合快照分别承担继续 Turn、最终结算、存活观察和状态纠正。[TypeScript reference][ts]

这些机制不能证明副作用恰好一次，也不能证明所有错误都会变成工具结果。它们的有效性依赖执行所有者遵守公开协议和部署配置。

### 6. 方案代价、替代路径与边界

- **动态可见性的代价**：注册列表、模型可见列表和实际可执行列表可能不同。宿主需要处理工具消失、延迟加载和恢复时暂不可用，不能缓存一次列表后永久假设有效。[MCP][mcp]
- **权限组合的代价**：规则、模式、hooks、`canUseTool`、mods 和管理配置共同影响结果。普通 SDK 六步顺序不能覆盖所有 mod 部署，审计也不能只挂在 `canUseTool` 上。[CLI permissions][permref]
- **结果多视图的代价**：原始结果、结构化结果、模型文本、hook 改写、大结果文件和 telemetry 可能分叉。消费者必须明确自己读取哪一层。[TypeScript reference][ts] [Monitoring][mon]
- **注解驱动策略的代价**：同一注解同时影响并行、权限和重试时，错误声明会放大风险；文档明确不允许把 hints 当安全边界。[TypeScript reference][ts]
- **两种长任务模型的代价**：本地自动后台任务和服务端 task 在退出、取消和恢复上的语义不同。统一只暴露一个“后台完成”状态会丢失关键事实。[MCP][mcp]
- **扩展 middleware 的代价**：mod 能短路权限前路径、直接伪造结果、显式重试或在事后隐瞒结果，灵活但增加事实来源和失败开放策略的审查成本。[Mods events][modsevents]
- **SDK 双语言差异的代价**：Python 进程内 `@tool` 只转发 `content` 和 `is_error`，需要 `structuredContent` 时使用独立 MCP server；TypeScript 与 Python 对音频、hook 事件和权限 policy 的支持也不同。[Custom tools][ct]
- **遥测运维代价**：导出默认静默失败、批量刷新有界，进程被杀死会丢缓冲数据；tracing 仍为 beta。[Observability][otel]
- **实验性替代路径**：Code Mode 把多次调用组织进 JavaScript，可减少逐次模型往返并支持代码内组合，但引入代码审查粒度、运行时值不可见和外层 REPL 资源清理问题。它默认关闭且可能移除，只适合作为对照。[Code Mode][code]

## 推断与假设

### 调研推断

1. 内部模型宜把注册、可见、准入、执行、结果关联、模型消费和资源释放拆成独立状态，而不是用一个执行布尔值覆盖全部阶段。依据是这些阶段在公开文档中具有不同错误和观察路径。[Tool search][search] [MCP][mcp]
2. 调用标识与审批请求标识应分层保存；后台任务还需要独立任务标识。依据是 `toolUseID`、`requestId`、`task_id` 和 `run_id` 在公开类型中承担不同关联职责。[TypeScript reference][ts]
3. 结果模型宜同时容纳程序结构、模型内容、错误分类和截断/外部化信息，避免把大型或富媒体结果强制压成单一字符串。[Custom tools][ct] [MCP][mcp]
4. 自动重试应以“结果不确定”为独立结局，并要求工具级安全声明或外部对账；不能把返回错误等同于未执行。[Errors][err]
5. 取消应先表示停止请求已被接受，再分别观察调用结算和资源停止；远程任务取消尤其不能保证工作没有完成。[MCP][mcp]

### 未验证假设与所需证据

以下不是文档事实，也不是本案例结论：

- 私有实现是否存在统一的 Tool Dispatcher、执行状态机或事务边界。需要固定版本源码或官方实现说明。
- 实际并发上限、队列公平性、同工具互斥粒度和跨工具资源冲突处理。需要源码、测试或受控运行取证。
- 取消能否及时到达每种 handler，SDK 进程内 handler 是否被强制终止，以及远程 server 是否真正停止。需要分执行类型的源码和运行证据。
- 进程崩溃、网络分区或客户端重连后的恰好一次、去重和资源释放保证。公开文档反而提示可能重复或结果丢失，需要外部执行记录和对账机制才能进一步判断。
- 动态文档所述行为在当前所有 SDK 与 CLI 组合下是否一致。需要固定版本兼容性测试；本案例没有执行。
- 远程 MCP server 对 task、取消和恢复的实际遵守程度。需要具体 server 证据，不能由 Claude Code 客户端文档替代。

## 失败、差异与限制

### 文档差异与版本边界

- 动态页面包含大量版本条件，本文只记录直接相关差异，没有建立完整版本矩阵。旧版本行为不能由当前页面反推。
- TypeScript 与 Python 的结果能力不同：Python 进程内 `@tool` 不转发 `structuredContent`；音频在 TypeScript 中保存为文件并给模型路径，Python 则丢弃并记录 warning。[Custom tools][ct]
- `PostToolBatch` 是 TypeScript-only；Python hook 类型的 `signal` 仍标为未来 abort signal 支持，不能假设两种 SDK 的取消上下文相同。[Hooks][hooks] [Python reference][py]
- SDK MCP server 的 `permission_policy` 是 TypeScript-only，并有 Agent SDK 与 Claude Code 版本要求；旧 CLI 会忽略 policy。[Custom tools][ct] [TypeScript reference][ts]
- `ToolAnnotations` 表列出 `destructiveHint` 默认 true，但同一 reference 说明 `always_ask` 在 auto/plan 的特定路径会把未设置值当作 false。不能脱离调用场景引用一个默认值。[TypeScript reference][ts]
- PostToolUse 通常在成功后运行，但主会话中 managed settings 的 hooks 也会在某些失败后运行；PostToolUseFailure 不覆盖执行前校验拒绝、权限拒绝或运行中取消。[Hooks reference][hookref]
- `SDKPermissionDeniedMessage` 是 best-effort，部分 hook 路径不发送；结果消息中的 `permission_denials` 才是文档指定的权威记录。[TypeScript reference][ts]
- 流式完整 AssistantMessage 可先于 `content_block_stop`，截断流又可能缺 `content_block_stop` 或 `message_delta`，观察者不能依赖单一理想顺序。[Streaming][stream]

### 未覆盖和无法证明的范围

- 未阅读具体内置工具清单和实现，不回答各内置工具的参数、输出和副作用。
- 未展开 MCP 传输、认证、服务发现、完整协议校验或具体 server 实现。
- 未展开完整权限产品、auto 分类器、沙箱、组织管理和插件平台。
- 未读取私有源码，未运行任何行为验证；公开文档事实不能写成私有源码事实或运行事实。
- 未核对其他语言翻译目录和正文。
- 未研究完整 Loop/Session 恢复算法；只保留 deferred tool、后台任务和进程退出对 Tools 的直接影响。
- Code Mode 的证据只适用于 experimental 功能；OTel tracing 的字段只适用于 beta 状态。

### 关键失效模式

| 失效 | 公开行为 | 仍然未知的边界 |
| --- | --- | --- |
| 未知工具或无效参数 | 返回执行前错误结果，通常 Turn 继续，且不触发执行 hooks。[Hooks reference][hookref] | 各版本完整错误分类集合未建立。 |
| 权限拒绝 | 作为工具结果反馈模型，没有开始执行。[Agent loop][loop] | 不同 mod/管理配置下的完整决策来源需按部署核对。 |
| handler 异常 | 转为错误结果并保留原始异常消息，Loop 可继续。[Custom tools][ct] | 是否释放 handler 持有的所有资源未说明。 |
| hook 异常或超时 | 默认可能跳过并继续；特定 Pre 超时阻止工具，Post 超时保留原结果。[Hooks][hooks] | 各种外部 command/HTTP hook 的完整超时矩阵未展开。 |
| 远程连接中断 | 结果不确定；只对只读/幂等声明调用自动重放一次。[Errors][err] | 对账、去重和外部副作用是否发生需查外部系统。 |
| 大结果或宿主缓冲溢出 | 可能写文件、截断或使 SDK 消息解码失败；已发生修改不回滚。[MCP][mcp] [SDK troubleshooting][trouble] | 每类结果、传输和 SDK 版本的统一上限不能假设。 |
| 取消 | 工具结果可携带中断，已完成工作保留；PostToolUseFailure 不因此触发。[Hooks reference][hookref] | 取消及时性和远程资源停止没有统一保证。 |
| 进程退出 | 本地 MCP 后台结果可丢失，远程 task 可继续，SIGTERM 当前 Turn 无结果。[Headless][headless] | 每类外部资源的恢复和清理需单独验证。 |
| telemetry 失败 | 默认静默丢弃，批量缓冲可在进程终止时丢失。[Observability][otel] | 不能把遥测缺失解释为调用未发生。 |

## 范围变化与停止

没有新增来源、资料类别或研究问题。范围变化只发生在已确认的 Claude Code 官方文档内部：

- 从 custom tools、permissions、hooks 和 MCP 的核心页面，补读 TypeScript/Python reference 以核对公开字段和 SDK 差异。
- 补读 streaming、observability、monitoring、errors 和 troubleshooting，以覆盖输入完整性、输出限制、失败分类和可观察性。
- 补读 interactive、headless 和 How Claude Code works，以限定取消、后台任务和进程退出边界。
- 补读 mods 三页，因为它提供另一种工具注册和执行拦截模型，直接影响内部 Tools 与扩展的交界。
- 补读 experimental Code Mode，登记为替代路径，不扩展为稳定需求。

停止时，官方英文目录已完整筛查，直接相关候选均有采用或排除记录，无关类别已归并。继续阅读入门教程、具体内置工具、完整权限产品、MCP 部署或插件生态，不再增加内部 Tools 抽象所需的信息。剩余问题需要私有源码、固定版本运行验证或具体外部 server 证据，均超出本案例授权范围，因此以 `explicit_gap` 停止。

“已完成”只表示本次公开资料覆盖动作完成，不能写成“Claude Code Tools 已全部研究完毕”。

## 汇入专题的候选机制

以下机制可进入 `01-research.md` 综合，均需保留本案例的证据和限定，不直接变成本项目设计：

1. **分离声明、注册、可见与准入**：工具已注册不保证模型可见，模型可见不保证允许执行；工具搜索、schema 过滤和权限链分别提供证据。[Tool search][search] [Permissions][perm]
2. **以完整调用为执行边界**：流式 partial JSON 只用于观察，完整解析和校验后才能形成执行请求；截断流需要显式不完整状态。[Streaming][stream]
3. **稳定调用关联**：以 `tool_use_id` 关联调用、结果、hooks、拒绝和 telemetry，并为审批控制请求保留另一层 ID。[TypeScript reference][ts] [Monitoring][mon]
4. **双通道结果表示**：同时考虑程序结构化结果与模型内容块，保留 `isError`、资源链接、截断和外部化信息，不假设二者可无损互转。[Custom tools][ct] [TypeScript reference][ts]
5. **细分执行结局**：未知工具、无效参数、权限拒绝、业务失败、执行异常、取消、超时、协议/连接失败和宿主进程失败不能只归为一个错误字符串。[Hooks reference][hookref] [SDK troubleshooting][trouble]
6. **事前准入与事后观察分离**：Pre hooks 可阻止或改写输入，Post hooks 只能改变后续表示；事后输出改写不得被当作回滚。[Hooks reference][hookref]
7. **权限审计覆盖全部路径**：`canUseTool` 不是全量审计点，自动批准、规则拒绝和 mod 短路需要独立观察。[Permissions][perm] [Mods events][modsevents]
8. **并行下的逐调用结算与批次观察**：每个调用独立关联结果，同时可提供整批结算后的扩展点；不得据此承诺事务性或固定并发上限。[Hooks reference][hookref]
9. **注解与强制隔离分离**：只读、幂等和破坏性注解可指导策略，但不能作为安全或副作用证明。[TypeScript reference][ts]
10. **结果不确定是独立状态**：断线时调用可能已经执行，自动重放只适用于明确声明安全的场景，并需考虑外部对账。[Errors][err]
11. **长任务独立建模**：任务标识、进度、占位结果、最终通知、全量任务快照和任务所有者应区别于单次工具调用。[TypeScript reference][ts]
12. **区分本地后台与远程任务**：本地自动后台结果可能随非交互退出丢失，远程 MCP task 可继续并依赖 server 恢复跟踪。[Headless][headless] [MCP][mcp]
13. **取消与资源停止分别观察**：中断结果不代表远程工作停止，也不撤销已完成副作用；停止外层执行器后还需检查其启动的资源。[MCP][mcp] [Code Mode][code]
14. **大结果背压与表示外化**：结果可写文件、截断或省略结构，宿主传输也可能有自己的缓冲上限；需要向消费者公开发生了什么。[MCP][mcp] [SDK troubleshooting][trouble]
15. **长等待可恢复审批**：无限 pending callback 与持久 deferred call 是不同机制，跨进程等待应保存 pending 调用和工具不可用结局。[User input][input] [Hooks reference][hookref]
16. **可观察性区分权限等待与执行**：决策、执行结果、心跳和 span 各有用途，同时记录内容采集开关和遥测丢失窗口。[Observability][otel] [Monitoring][mon]
17. **外部协议适配隔离**：MCP 全限定名、连接状态、schema 转换和 SDK 语言差异应留在适配层，不直接决定内部领域类型。[SDK MCP][sdkmcp]
18. **替代调用路径单独定级**：mods middleware 与 experimental Code Mode 可用于比较拦截和代码编排，但不得把其产品特定能力默认为核心 Tools 契约。[Mods events][modsevents] [Code Mode][code]

技术方案的依据、端到端流程、事实所有权和代价见上文[技术方案系统分析](#技术方案系统分析)。本案例不替本项目决定公共接口。

[idx]: https://code.claude.com/docs/llms.txt
[ct]: https://code.claude.com/docs/en/agent-sdk/custom-tools.md
[ts]: https://code.claude.com/docs/en/agent-sdk/typescript.md
[py]: https://code.claude.com/docs/en/agent-sdk/python.md
[loop]: https://code.claude.com/docs/en/agent-sdk/agent-loop.md
[search]: https://code.claude.com/docs/en/agent-sdk/tool-search.md
[sdkmcp]: https://code.claude.com/docs/en/agent-sdk/mcp.md
[mcp]: https://code.claude.com/docs/en/mcp.md
[perm]: https://code.claude.com/docs/en/agent-sdk/permissions.md
[hooks]: https://code.claude.com/docs/en/agent-sdk/hooks.md
[hookref]: https://code.claude.com/docs/en/hooks.md
[input]: https://code.claude.com/docs/en/agent-sdk/user-input.md
[stream]: https://code.claude.com/docs/en/agent-sdk/streaming-output.md
[otel]: https://code.claude.com/docs/en/agent-sdk/observability.md
[mon]: https://code.claude.com/docs/en/monitoring-usage.md
[err]: https://code.claude.com/docs/en/errors.md
[trouble]: https://code.claude.com/docs/en/agent-sdk/troubleshooting.md
[how]: https://code.claude.com/docs/en/how-claude-code-works.md
[headless]: https://code.claude.com/docs/en/headless.md
[interactive]: https://code.claude.com/docs/en/interactive-mode.md
[permref]: https://code.claude.com/docs/en/permissions.md
[code]: https://code.claude.com/docs/en/code-mode.md
[modsover]: https://code.claude.com/docs/en/plugins/mods/overview.md
[modsevents]: https://code.claude.com/docs/en/plugins/mods/events.md
[modsapi]: https://code.claude.com/docs/en/plugins/mods/api.md
