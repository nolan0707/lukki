# Claude Code：Agent Runtime 公开运行行为

## 基本信息

- 项目名称：Claude Code / Claude Agent SDK
- 资料入口：[Claude Code 官方文档目录](https://code.claude.com/docs/llms.txt)、Anthropic 官方工程文章
- 仓库与许可证：本次没有取得 Runtime 私有实现的公开仓库，不使用源码或许可证证据
- 固定版本：不适用。官方文档和文章均为动态资料，没有可用于本案例的 commit SHA 或全站固定版本
- 调研日期：2026-12-10；各页实际范围见[实际阅读记录](#实际阅读记录)
- 关联 Topic 与研究计划：[AGENT-005：Agent Runtime 需求调研](../../../topics/AGENT-005-RUNTIME-REQUIREMENTS/00-research-plan.md)，`revision=2`
- `source_id`：`claude-code`
- 资料类型：`official_document`、`official_article`
- 覆盖方式：先完整筛查官方英文目录，再按 Runtime 问题定向阅读正文
- 状态：已完成本案例计划内公开资料筛查和定向阅读，保留明确缺口；不表示整个 `claude-code` 来源已覆盖，也不代替 Topic 权威状态
- 运行验证：未运行 Claude Code、Agent SDK、第三方项目、真实模型、监控导出或付费评测

本案例只记录公开产品、CLI 和 Agent SDK 的运行交界。公开行为可以说明调用方能观察到什么，不能证明 Claude Code 私有模块、内部状态机或调度算法。既有 Loop、Session、Context、Tools 案例只用于定位，本案例不继承它们的阅读范围和结论。

## 研究范围与证据边界

本案例研究以下问题：公开运行入口和对象；Loop、Session 与工具能力的组合边界；消息排队、合并和优先级；命令与事件关联；中断、结果、后台任务和关闭；审批与补充输入；Session 恢复；可观察性和评价线索。

不展开外部传输协议、认证授权、多租户、云或 IDE 产品、部署产品、完整 Model Provider 协议，以及 Loop、Session、Context、Tools 的内部算法。目录中的相关页面只用于判断边界，不因产品具有某项功能就推断核心 Runtime 已有同样保证。

证据分为三类：

- **文档事实**：2026-12-10 实际读取的官方页面明确写出的行为。文中涉及具体版本的限制以页面为准，不外推到其他版本。
- **官方文章中的实验陈述**：Anthropic 对特定实验和部署经验的陈述，不是本项目复现结果，也不是通用运行保证。
- **推断**：由公开行为归纳出的候选机制或失效后果，均明确标注，不能改写成 Claude Code 私有实现事实。

## 官方目录筛查和候选处置

### 目录覆盖

完整读取了官方英文目录，共 53,837 字符、446 行，其中列出 223 个英文页面及多语言索引。筛查覆盖 Getting started、Build with Claude Code、Plugins、Administration、Configuration、Reference、Agent SDK 和 Resources 的全部目录条目。非英文目录未独立核对翻译同步状态，不作为独立行为证据。

目录是持续维护的动态索引，因此 `coverage=official_catalog` 只表示完成了当日目录筛查和下列候选处置，不表示读完 223 份正文，也不表示整个来源已无缺口。

### 直接候选的采用或排除

| 候选 | 处置 | 理由与范围 |
| --- | --- | --- |
| `agent-sdk/overview.md` | 采用 | SDK 进程形态、公开能力和 CLI 子进程入口 |
| `headless.md` | 采用 | 非交互运行、后台等待、结果、权限 host、SIGTERM 与恢复 |
| `agent-sdk/agent-loop.md` | 采用 | 只读 Runtime 与 Loop 的消息和结果交界 |
| `agent-sdk/streaming-vs-single-mode.md` | 采用 | 持续输入、消息合并、response 和 interrupt |
| `agent-sdk/sessions.md` | 采用 | `continue`、`resume`、`fork`、Session ID 和恢复边界 |
| `sessions.md` | 采用 | 后台工作不恢复、attach 和同 Session 多写者反例 |
| `agent-sdk/user-input.md` | 采用 | `canUseTool`、`AskUserQuestion`、等待和 deferred tool |
| `agent-sdk/permissions.md` | 采用 | 工具权限的公开裁决顺序和模式边界 |
| `agent-sdk/streaming-output.md` | 采用 | 完整消息、原始流事件及截断时的局部顺序 |
| `agent-sdk/typescript.md` | 采用 | 定向读取 Query、回执、优先级、结果、任务、状态和关闭契约 |
| `agent-sdk/python.md` | 采用 | 定向读取客户端、drain、中断、任务和错误类型 |
| `agent-sdk/configuration.md` | 采用 | 定向读取 streaming 中的配置变更和资源限制交界 |
| `hooks.md` | 采用 | 定向读取提示准入、权限、defer、Stop、SessionEnd 和异步 hook |
| `interactive-mode.md` | 采用 | 定向读取 Esc、排队消息和后台任务公开行为 |
| `agent-sdk/observability.md` | 采用 | SDK/CLI 遥测分工、trace 关联和导出丢失限制 |
| `monitoring-usage.md` | 采用 | 定向读取 traces、metrics、events、关联字段和解释限制 |
| `agent-sdk/cost-tracking.md` | 采用 | 结果累计、错误结果和崩溃后的计量缺口 |
| `plugins/plugin-evals.md` | 采用 | 只借用重复运行、基线、grader 和不可比结果处理方法 |
| 两篇指定 Anthropic 官方工程文章 | 采用 | 长时运行、恢复和评价经验；保留特定实验范围 |
| `quickstart.md`、SDK quickstart、migration-guide、examples | 排除 | 入门和迁移材料不增加本次运行语义；未读正文 |
| SDK troubleshooting、CLI reference、commands、env-vars、tools-reference、error reference | 排除 | 采用页面已给出直接契约；命令、参数和故障全集不属于本案例 |
| `how-claude-code-works.md`、glossary、best-practices、common-workflows | 排除 | 概念和使用建议不替代直接运行契约；未复用旧案例覆盖 |
| SDK session-storage、SDK file-checkpointing、CLI checkpointing | 排除 | 外部存储和文件回滚算法属于相邻 Session/Tools 范围 |
| SDK custom-tools、MCP、tool-search、subagents、skills、plugins、todo-tracking、structured-outputs | 排除 | 只保留已读页面中的运行交界，不展开工具、子代理或输出算法 |
| SDK hooks | 排除 | 采用通用 hooks reference 的 Runtime 交界；SDK hook 注册细节不重复展开 |
| agent teams、dynamic workflows、channels、scheduled tasks、goal、cross-session messaging | 排除 | 相邻编排和外部输入产品，不用于证明核心调度算法 |
| SDK hosting、secure-deployment、云、桌面、IDE、远程、网关和自托管环境 | 排除 | 部署、传输、认证和多租户属于计划非目标 |
| 通用 permissions、permission-modes、auto-mode、sandboxing 和组织管理 | 排除 | 采用 SDK 权限页的直接裁决链，不展开完整安全策略 |
| TypeScript V2 removed API | 排除 | 已移除的历史接口不用于证明当前行为 |
| 其他语言目录及页面 | 排除 | 未核对翻译同步状态 |
| 既有 Claude Code Loop、Session、Context、Tools 案例 | 排除 | 只用于定位，不继承覆盖或结论 |

结构化覆盖记录与本表一致，见 [AGENT-005 来源覆盖记录](../../../topics/AGENT-005-RUNTIME-REQUIREMENTS/control/sources.json)。

## 术语

| 术语 | 本案例中的含义与边界 |
| --- | --- |
| Agent SDK `query()` / `Query` | 一次 SDK 调用及其消息流。single-shot 通常对应一个 prompt 和一个结果；streaming input 的一次调用可承载多个用户 turn 和多个结果。不能直接等同于本项目尚未定义的 Run |
| Turn | 一次由用户输入或系统唤醒驱动的工作段。streaming input 中每个 turn 有自己的 `ResultMessage`；后台通知也可开启 turn |
| `ResultMessage` | 一次 loop 或 turn 结束的公开结果。它不是进程退出、`idle` 或所有后台工作结束的同义词 |
| Session | 持久化对话及其相关状态。多个 query 调用可通过 Session ID 连接；Session 恢复不等于进程、后台命令或 Monitor 恢复 |
| 用户消息 | 通过 streaming input 或 prompt 提交的输入，可用 `user_message_uuid` 或合并后的 `user_message_uuids` 关联结果 |
| 审批请求 | 工具调用在权限链中需要宿主或用户决定时产生的等待。权限 callback 的请求 ID、工具调用 `tool_use_id` 和 Session ID 是不同标识 |
| Background task | 主 turn 之外的后台工作。`task_id` 标识任务，`run_id` 区分同一任务的多次运行；该 `run_id` 不是主 query 的通用 Run ID |
| Hook | 在 Session、turn、工具或权限等公开时点执行的扩展。同步 hook 可以控制部分流程，异步 hook 通常不能反向控制已经继续的主流程 |
| Runtime | 本项目的研究对象，指前端无关的应用运行协调层。官方资料没有公开一个可据此还原的同名私有模块 |
| 背压 | 下游处理过慢时限制继续接收或产生的机制。公开资料只有局部输出 drain 和等待行为，没有通用背压契约 |

## 实际阅读记录

所有 URL 均于 2026-12-10 读取。标为“全文”的范围是当日取得的整份 Markdown 正文；标为“定向”的范围只覆盖列出的行附近或章节，未读部分不纳入结论。动态页面的行号只用于本次阅读记录，不是永久引用。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R01 [Documentation Index](https://code.claude.com/docs/llms.txt) | 英文目录全文及多语言索引；446 行 | 文档事实 | 候选发现、语言和页面覆盖范围 |
| R02 [SDK overview](https://code.claude.com/docs/en/agent-sdk/overview.md) | 全文 | 文档事实 | SDK 进程形态和公开能力边界 |
| R03 [Headless mode](https://code.claude.com/docs/en/headless.md) | 全文 | 文档事实 | 非交互运行、后台等待、结果、SIGTERM 和恢复 |
| R04 [SDK agent loop](https://code.claude.com/docs/en/agent-sdk/agent-loop.md) | 全文，只采用 Runtime 与 Loop 交界 | 文档事实 | 公开消息链、结果和 Loop 交界 |
| R05 [Streaming vs single mode](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode.md) | 全文 | 文档事实 | 持续输入、消息合并、response 和 interrupt |
| R06 [SDK sessions](https://code.claude.com/docs/en/agent-sdk/sessions.md) | 全文 | 文档事实 | continue、resume、fork、Session ID 和恢复边界 |
| R07 [SDK user input](https://code.claude.com/docs/en/agent-sdk/user-input.md) | 全文 | 文档事实 | canUseTool、AskUserQuestion、等待和 deferred tool |
| R08 [Streaming output](https://code.claude.com/docs/en/agent-sdk/streaming-output.md) | 全文 | 文档事实 | 完整消息、原始流事件和截断时的局部顺序 |
| R09 [TypeScript SDK reference](https://code.claude.com/docs/en/agent-sdk/typescript.md) | 定向：648–740、888–965、1798–1862、1885–2100、2153–2220、5590–5645、5690–5760、5870–6060 行附近 | 文档事实 | Query、initialize/reinitialize、interrupt、priority、result、task 和 session state |
| R10 [Python SDK reference](https://code.claude.com/docs/en/agent-sdk/python.md) | 定向：21–38、500–690、1695–1765、1860–1957、2020–2095 行附近 | 文档事实 | 客户端、drain、中断、任务和错误类型 |
| R11 [SDK configuration](https://code.claude.com/docs/en/agent-sdk/configuration.md) | 定向：141–258 行 | 文档事实 | streaming 配置变更和 limits 交界 |
| R12 [SDK observability](https://code.claude.com/docs/en/agent-sdk/observability.md) | 定向：SDK/CLI 遥测分工、local pipe、traces、flush 和导出失败段落 | 文档事实 | 遥测归属、关联和导出丢失限制 |
| R13 [Plugin evals](https://code.claude.com/docs/en/plugins/plugin-evals.md) | 定向：25–53、208–245、478–495、753–778 行 | 文档事实 | 运行次数、基线、grader、结果字段和异常处理 |
| R14 [CLI sessions](https://code.claude.com/docs/en/sessions.md) | 定向：resume、后台 Session attach、恢复内容和多写者注意事项 | 文档事实 | 后台工作不恢复和多写者反例 |
| R15 [Interactive mode](https://code.claude.com/docs/en/interactive-mode.md) | 定向：keyboard controls、queued messages 和 background Bash | 文档事实 | Esc、排队和后台任务公开行为 |
| R16 [Hooks reference](https://code.claude.com/docs/en/hooks.md) | 定向：17–67、925–960、1542–1627、2105–2392、2953–3088、3798–3842、4308–4416 行 | 文档事实 | 提示准入、权限、defer、Stop、SessionEnd 和异步 hook |
| R17 [Monitoring usage](https://code.claude.com/docs/en/monitoring-usage.md) | 定向：208–318、634–941、1035–1114、1213–1286、1367–1515、1627–1693 行 | 文档事实 | traces、metrics、events、关联字段和解释限制 |
| R18 [SDK permissions](https://code.claude.com/docs/en/agent-sdk/permissions.md) | 定向：11–78、144–170、271–360 行 | 文档事实 | 权限裁决顺序和模式边界 |
| R19 [SDK cost tracking](https://code.claude.com/docs/en/agent-sdk/cost-tracking.md) | 定向：25–76、218–226、296–326 行 | 文档事实 | 结果累计、错误结果和崩溃计量缺口 |
| R20 [Building agents with the Claude Agent SDK](https://www.anthropic.com/engineering/building-agents-with-the-claude-agent-sdk) | 全文正文；2025-09-29 发布 | 文档事实 | 官方文章中的反馈、验证和评价经验；未复现示例或实验 |
| R21 [Effective harnesses for long-running agents](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents) | 全文正文；2025-11-26 发布 | 文档事实 | 官方文章特定实验中的长时运行失效、跨上下文恢复和验证；未独立复现 |

读取方式限制：WebFetch 对两个官方域名均返回安全验证失败；目录和 Markdown 正文改用只读 `curl` 获取。官方文章需要 HTML 正文提取，但本机没有 `defuddle`，因此未安装新工具，改用 Python 标准库只读解析 HTML 文本。该方式可能丢失文章中的链接目标、代码排版或图片细节，本案例只采用可清楚辨认的正文陈述，不依赖这些缺失部分。

## 运行验证

本次没有运行任何 SDK、CLI Agent、第三方测试、真实模型、OpenTelemetry exporter 或 plugin eval，没有产生 API 费用。下文中的时延、退出码、消息顺序和恢复行为均为官方文档事实，不是本机运行事实；候选评价方法也没有执行结果。

## 按计划八个问题逐项回答

### 问题 1：领域对象和能力边界是什么

#### 公开入口与组合关系

Agent SDK 在用户自己操作的进程中运行 Claude Code binary。TypeScript 和 Python SDK 通过 local pipe 与 CLI 子进程通信；其他语言可以用 CLI subprocess、`-p` 和 JSON 输出接入。SDK 公开了 Claude Code 的 loop、tools、permissions、sessions 和 hooks，宿主负责启动输入流、消费消息、回答权限请求、变更部分配置以及关闭客户端。

这条链只能证明公开外观和子进程形态：

```text
宿主应用
  → SDK query / streaming input，或 claude -p
  → Claude Code CLI 子进程
  → system/init 与能力协商
  → 用户输入及 UserPromptSubmit
  → agent loop：模型响应、工具调用、工具结果
  → ResultMessage
  → 可能的 trailing events、task notification 或后续 turn
  → 输入结束、客户端关闭或进程退出
```

模型、工具、上下文和 Session 的公开能力随 Claude Code binary 进入一次执行。SDK configuration 允许 streaming input 中调用 `setModel` 和 `setPermissionMode`，示例在前一个结果后变更配置，再释放下一条排队消息。这些接口不公开 Context 投影、工具修订或 Provider 内部对象的通用修订契约，也不能证明私有 Runtime 直接持有哪些能力。

#### 对象、标识和基数

| 对象 | 公开所有者或关联 | 标识和基数 | 不能推出的结论 |
| --- | --- | --- | --- |
| SDK 调用 / Query | 宿主创建并消费 | single-shot 一次调用通常一个结果；streaming 一次调用多个 turn、多个结果 | 不等于一个通用 Run 实体，也不等于一个 Session |
| Turn / response | 当前 SDK 消息流 | 每个 turn 可有结果；后台通知可开启新 turn | 第一个结果不代表流或进程结束 |
| Session | Claude Code 持久化，宿主保存或取得 ID | 多个 query 可通过 `resume` 连接同一 Session；`fork` 生成新 Session ID | 不证明同 Session 多写者安全 |
| 用户输入 | 宿主提交，CLI 排队或合并 | 单输入用 `user_message_uuid`；合并结果用最多 64 项的 `user_message_uuids` | UUID 关联不等于通用接收、准入回执 |
| 工具调用与审批 | Loop 发起工具调用，权限链决定是否执行 | 工具和遥测可用 `tool_use_id`；权限 callback 另有请求 ID | 两种 ID 不可混用，审批不是每次工具执行都经过 callback |
| 后台任务 | Claude Code 任务集合 | `task_id` 标识任务，`run_id` 区分同任务多次运行 | 任务的 `run_id` 不是主 Query 或 Session ID |
| 进程与客户端资源 | 宿主启动 SDK/CLI，SDK 提供关闭入口 | 进程退出、消息流结束、Session 结束是不同观察点 | Session 文件存在不证明没有残留进程或任务 |

官方资料没有公开一个统一的 Runtime Run 对象，也没有回答本项目所问的 Run 与 Session 一对一或一对多基数。可确认的是：**Query、turn result、Session 和 background task run 是不同作用域，不能合并为一个标识体系。**

### 问题 2：怎样组合并调度各项 Agent 能力

公开组合边界是宿主配置并启动 SDK/CLI，CLI 提供 loop、Session、工具和权限能力，宿主通过消息和控制请求协调运行。Loop 内部的模型/工具控制算法不在本案例展开。现有资料不能回答私有 Runtime 是否直接持有 Context、Tools 或 Provider，也不能证明某种依赖注入方式。

#### 输入排队、合并和优先级

streaming input 保持 Session 开放，可多次发送消息。文档公开了以下行为：

- 工具执行期间发送的普通消息在工具完成后到达 Claude，可能与先前消息合并为一个 response；turn 已结束时则开启新 turn。
- TypeScript 的 `priority` 缺省为 `next`：工具结束后同 turn 读取，turn 已结束则下一 turn；`later` 强制当前 turn 后的新 turn；`now` 可把可后台化工作移到后台，否则中断当前 turn。
- 交互模式中，普通 queued messages 在工具结束后同 turn 到达，turn 结束后按输入顺序发出；commands 和 shell commands 等 turn 结束后逐个执行。
- 多个后台完成通知可以合并为一个 turn，但仍按顺序各有一个结果；前面的结果可以 `num_turns=0` 且内容为空。
- `queued_turn_count` 只计算 `origin: {kind:"human"}` 的等待消息。它为 0 不代表没有 task notification 后续 turn。

这些是特定输入类型和产品路径的行为，不是通用队列算法。公开资料没有给出多 Query、多 Run 或同 Session 多执行者的统一排队规则，也没有公平性、饥饿避免、容量限制或调度背压保证。

#### 后台工作与资源边界

`Ctrl+B` 可将任务后台化并立即返回 task ID。普通 `-p` 在主 turn 结束且 stdin 关闭后，仍可能等待后台命令、subagents、workflows、Monitor 和 `/loop` wakeup；`--bare` 禁止后台任务。默认连续 idle 等待 10 分钟后停止剩余工作并丢弃部分结果，但主会话启动的后台命令运行期间，这个 10 分钟 cap 不结束等待。

交互模式文档还给出特定后台 Bash 边界：正常退出时自动清理，输出超过 5 GB 会终止，特定内存压力条件下也会停止。它们是有条件的公开产品策略，不能扩展成所有任务的统一资源限制或完整清理证明。

慢读 stdout 时，`-p` 退出前最多等待 30 秒让排队输出 drain。这只是一个局部输出边界，不证明事件订阅、内部队列或所有消费者都有背压。

### 问题 3：命令与事件需要哪些可观察语义

#### 已接收、已准入、已开始、已结束不能合并

| 阶段 | 公开证据 | 仍然缺失的通用语义 |
| --- | --- | --- |
| 已接收 | `UserPromptSubmit` 在 prompt 提交后、Claude 处理前触发；interrupt receipt 可列出 `still_queued`；`user_prompt` 遥测记录提交 | 没有覆盖所有命令的独立、可查询接收回执；提交到 SDK 不等于已持久化或已准入 |
| 已准入 | 未被 `UserPromptSubmit` block 的 prompt 可继续处理；工具权限链可 allow、deny、ask 或 defer | 没有通用 admitted 事件。用户输入准入与工具执行准入是不同检查，不能拼成统一四阶段状态机 |
| 已开始 | `system/init` 证明进程和能力初始化；assistant、tool、hook 等消息证明某些工作已发生 | init 不等于某个 prompt 已开始；并非每个命令都有统一起始事件 |
| 已结束 | `ResultMessage`、错误 subtype、`terminal_reason`、task notification、`SessionEnd` 和进程退出分别提供局部终点 | result、`idle`、后台任务结束和进程退出不是同一终点；SIGTERM 当前 turn 可不记录 result |

无效 CLI flag 可以在运行前报错，运行内失败则以 result 输出。这个差异也说明“调用返回”“运行被接受”和“执行结束”需要分别观察。

#### 关联标识

- `session_id` 关联持久 Session；`/clear` 可更换它。
- 单输入结果用 `user_message_uuid`，多个合并输入用 `user_message_uuids`，后者最多 64 项。
- `result_index` 从 0 记录结果交付顺序；写入失败也占号，因此 gap 能表明结果丢失，但不能证明其他事件都有序号。
- 权限请求重派发可重复使用 request ID，callback 必须幂等。
- 后台任务的相关消息和通知共享 `run_id`，字符串顺序可用于识别旧 run 的迟到消息。
- OpenTelemetry 另有 `prompt.id`、`message.uuid`、`request_id`、`client_request_id` 和 `tool_use_id`。这些是观测关联字段，不是核心消息流的通用可靠投递协议。

#### 顺序、重复、丢失和迟到

公开资料只给出局部保证：

1. 默认输出完整 content block；启用 partial messages 后另有原始 `StreamEvent`。文档给出的顺序中，完整 `AssistantMessage` 可在对应 `content_block_stop` 前到达。
2. 中断、连接断开或 fallback 可切断流。当前版本仍应在 turn 结束前给 `message_stop`，但 `content_block_stop` 和 `message_delta` 可缺失；`message_stop` 时仍开放的 tool call block，其输入应视为不完整。
3. `ResultMessage` 后可有少量 trailing system events，消费者应迭代到流结束。`session_state_changed` 可重复，`idle` 与 `result` 可任意顺序，应读作当前状态而不是唯一迁移。
4. interrupt receipt 是处理中断时的快照，clean interrupt 时先于 interrupted turn 的结果。`still_queued` 只含有 UUID 的主线程消息；空数组不代表没有其他工作。列出的消息若未取消会进入对话，盲目重发会重复投递。
5. Python interrupt 不清空消息 buffer，必须先 drain interrupted task 的旧消息和结果，否则下一次读取会拿到旧 response。TypeScript 最后一个 response 为 error result 时迭代会 throw，Python 则 yield error result；不能跨语言假定同一错误表面。
6. `background_tasks_changed` 携带完整 live set，消费者应替换本地集合，下一次 membership change 可修正漏掉的事件。任务结束时，`task_updated` 和 `task_notification` 先于删除该任务的 `background_tasks_changed`，其他相对顺序未规定。
7. 进程启动或重启时任务集合应重置为空，reinitialize 后可获得当前 live set 快照。全量快照能修复任务成员遗漏，不等于所有事件 exactly-once。
8. 遥测 `event.sequence` 是每进程计数。Session 被另一进程 resume 后，同一 Session 的后续序号可以更小或重复；文档要求按 timestamp 排序，并用 sequence 排列同 timestamp 事件。

因此，全事件丢失、重复和乱序的统一保证仍是缺口。订阅滞后、事件重放、跨进程序列号和所有慢消费者的处理规则不能由上述局部行为拼出。

### 问题 4：失败、取消、关闭和恢复的一致性

| 路径 | 公开行为 | 一致性边界与缺口 |
| --- | --- | --- |
| 正常 turn 完成 | 最终 assistant 后产生 success result；`terminal_reason` 可为 `completed` | result 后仍可能有 trailing events 或 task notification，不能立即判定整个运行实例终态 |
| 执行或限制失败 | result subtypes 包括 `error_max_turns`、`error_max_budget_usd`、`error_during_execution`、`error_max_structured_output_retries`；另有多种 `terminal_reason` | 不同终止字段和 subtype 的完整组合表未公开，不能把列出的值当成所有环境的封闭状态机 |
| max turns / budget | max turns 后排队消息可开启新 turn 并重置 turn count；预算按调用累计，streaming 与 single-shot 后续行为不同 | 一个 error result 不一定使 streaming Session 永久不可用 |
| `interrupt()` | 当前 response 以 `error_during_execution` 结束；可返回 `still_queued` 和可选 `cancelled`；旧消息仍需 drain | 不是立即停止所有工作，也不自动证明外部副作用停止；取消及时性未公开 |
| 取消排队消息 | 直接 control protocol 且 CLI 支持时可使用 `cancel_queued`；SDK `interrupt()` 本身不发送该字段 | 不能把 capability 或 direct protocol 行为当成所有 SDK 调用的默认行为 |
| SDK `close()` | TypeScript 文档描述为强制结束 query、终止底层进程并清理资源；自定义 spawn 先关闭 stdin，约等 2 秒再触发 teardown abort signal | 没有所有崩溃时点、所有子进程和外部副作用的清理证明，也没有统一的关闭完成回执 |
| SIGTERM | `-p` 退出码 143；当前 turn 不完成且不记录 result；终止仍在运行的 Bash 进程树，执行 `SessionEnd`，不发起新 tool/model/hook | 等待中的权限提示可保持未回答；SIGKILL、宿主崩溃和机器重启未覆盖 |
| Session crash | 文档称会发出最终 `error_during_execution` 并退出进程；usage/cost/modelUsage 可能归零 | 不能据此保证任何 crash 都来得及发结果；成本恢复只能使用先前数据且有信息损失 |
| Session resume | `continue` 选当前目录最近 Session，`resume` 按 ID，`fork` 复制历史并生成新 ID；默认保留下一条 prompt 驱动的 interrupted turn | 恢复对话不等于恢复进程或后台工作；连接/进程失败可能没有 result，因而拿不到 Session ID |
| interrupted turn 续跑 | `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` 才继续 interrupted turn | 默认 resume 与该环境变量路径不能混写 |
| 后台工作恢复 | background Bash 和 Monitor 不恢复；旧进程的后台 subagent/Bash/workflow 只留下未完成记录 | 不应把未完成记录误判为已恢复运行 |
| 同 Session 多写者 | 两个 terminal 或两个 `-p` 同时 resume 会共同写一个 transcript，之后恢复时消息可能缺失；建议 fork | resume 不是并发安全或运行隔离保证 |

`SessionEnd` hook 不能阻止结束，默认超时 1.5 秒，可通过配置提高整体预算但有上限。异步 hook 在 `-p` teardown 时仍运行会被 kill，并以 `cancelled` 结算；必须超出 Session 存活的工作需由调用方另行 detach。这个公开例子进一步说明关闭路径存在有界清理和不同类型工作的分别结算，而非无限等待。

### 问题 5：审批和用户补充输入怎样跨层关联

#### 权限裁决先于 callback

SDK 权限页公开的顺序是：

```text
PreToolUse hooks
  → deny rules
  → ask rules 及必须交互的工具
  → permission mode
  → allow rules 或工具自身可批准的安全调用
  → canUseTool callback
```

deny rule 命中时不会调用 `canUseTool`，即使 bypass 模式或 hook 曾返回 allow。`AskUserQuestion` 和要求用户交互的 MCP 工具可落到 callback；`dontAsk` 把需要提示的调用转为 deny。`permissionPrompts: "none"` 也会阻止该步 callback，仍给 `PermissionRequest` hook 决策机会，未解决则 deny。因此 callback 不是所有工具执行的统一入口，Runtime 交界不能绕过前面的执行准入。

`canUseTool` callback pending 时执行暂停。allow 可携带替换整个输入对象的 `updatedInput`，deny 消息返回 Claude。`PermissionRequest` hook 与 permission host 并行运行，先作出决定的一方生效；该 hook 的输入不含 `tool_use_id`，不能假设它与 callback 具有相同关联字段。

#### 等待、重派发与并发决定

TypeScript reinitialize 可在 transport gap 后重新派发 pending permission requests，request ID 可能重复，callback 必须幂等。initialize response 的 `pending_permission_requests` 给出当前进程未解决请求；旧版本缺少该字段不能解释为没有 pending。

无人值守 `-p` 没有可回答的 permission host 时，需要提示的调用会被 deny；`--permission-prompts none` 明确不等待审批 host。遥测把 pending 时中断或输入关闭等路径记为 reject 类决定，但这不补充完整的审批过期协议。

公开资料没有完整说明审批决定的全局去重、过期时间、多个客户端同时回答、迟到回答与工具副作用之间的通用算法。已知的是重复 request ID 必须幂等，以及特定 hook/host 竞争由先决定者生效；其余不能推断。

#### 补充输入与 deferred tool

`PreToolUse` 的 `defer` 只适用于 `-p` 且该 turn 只有单个工具调用的情形。公开往返为：

1. hook 返回 defer，工具不执行，turn 以带 `stop_reason: "tool_deferred"` 的结果结束，pending tool call 留在 transcript。
2. 结果中的 `deferred_tool_use` 携带工具 `id`、`name` 和 `input`，调用方在自有界面等待答案。
3. 调用方以同一 Session 和 permission host 恢复，同一个工具调用再次触发 `PreToolUse`。
4. hook 以 allow 和答案填充后的 `updatedInput` 返回，工具执行并继续。

defer 没有内置 timeout 或 retry limit，Session 默认受 30 天 retention sweep 影响。答案未准备好时可再次 defer；恢复时若附了新 prompt，Claude 可在没有工具结果的情况下回答，且该次不执行工具，因此文档建议恢复等待中的 deferred tool 时不附 prompt。工具在恢复后不可用还有 `tool_deferred_unavailable` 分支。

这是公开的跨进程等待实例，不证明所有审批都能序列化恢复，也不证明恢复过程中权限模式会自动保留。文档明确要求 `-p` 恢复时重新传所需权限配置。

### 问题 6：使用场景和失效后果

| 场景 | 公开行为支持的差异 | 主要失效后果 |
| --- | --- | --- |
| single-shot 与 streaming | 前者一个 prompt 后结束；后者保持 Session 开放并有多个 turn result | 把第一次 result 当成整个流结束会漏掉排队输入、trailing events 或后台唤醒 |
| 短任务与长任务 | compaction、后台工作和跨 Session 恢复可延长工作；长时运行文章显示仅靠 compaction 仍会留下半成品或过早宣布完成 | 状态难以交接、重复修复、错误完成判断；Session 文件不能自动恢复所有资源 |
| 有人监督与无人值守 | callback/permission host 可等待回答；无 host 或 `dontAsk` 将提示转 deny | 永久等待与自动拒绝是不同策略，不能混用；进程退出时 pending 决定还需结算 |
| 单 Session 与并发写同 Session | attach 到运行中的 background Session 与另起进程写同一 transcript 不同；文档明确多写者可能丢消息 | 历史缺失、跨运行干扰、无法稳定重放；fork 可保留分支但不解决原运行协调 |
| 单运行与后台任务 | task notification 可开新 turn；任务 live set 有快照；同 task 多 run 靠 run_id 区分 | 旧 run 迟到消息、任务成员遗漏、把 queued count 为 0 误判为无工作 |
| 中断与继续输入 | interrupt 后旧 buffer、still queued 和当前 result 需要分别处理 | 重发 queued 消息导致重复；未 drain 导致下一 response 读到旧结果；取消不等于外部副作用已停止 |
| 正常关闭与进程异常 | SIGTERM、SDK close 和 crash 的结果、hook、清理路径不同 | 僵尸进程、残留后台任务、结果或成本缺失；异常时点未覆盖处不能声称已清理 |
| deferred approval 与恢复 | pending tool 可持久化并在后续进程重新裁决 | 重复决定、错误权限配置、工具不可用或迟到输入可能改变执行路径 |

**推断**：这些场景要求后续专题分别检查关联、终态和清理，不能只用一次任务成功或平均响应时间评价 Runtime。该判断来自上述失效模式，不是 Claude Code 私有需求清单。

### 问题 7：可提取哪些功能和非功能需求线索

本案例不形成正式需求清单，只提供能带回专题的候选行为和质量目标。它们需与其他固定版本来源和本项目问题不变量交叉验证。

| 候选方向 | 公开依据 | 必须保留的限定 |
| --- | --- | --- |
| 区分 Query/Run、turn、Session、任务运行和审批请求的标识作用域 | 多种公开 ID 不可互换，合并输入另有 UUID 集合 | 不据此预选本项目 Run 与 Session 基数 |
| 分别表达输入提交、准入、执行和结果 | prompt hook、权限链、init、result 和进程退出是不同观察点 | 公开资料没有通用四阶段确认，需要作为设计问题而非现成机制 |
| 明确 result、idle、task completion、stream end 和 process exit 的关系 | 多类终点顺序不固定，result 后仍有事件 | 不设置“一个 result 即全局终态”的假设 |
| 支持重复事件、迟到消息和局部快照修复 | session state 可重复、权限请求可重派发、任务集合可全量替换 | 快照修复不等于全事件可靠投递 |
| 取消后排空旧 response，并显式处理仍在队列的输入 | interrupt receipt 和 Python drain 要求 | 各 SDK 表面不同，取消及时性和副作用停止仍未知 |
| 将 Session 对话恢复与运行资源恢复分开 | 后台 Bash/Monitor 不恢复，多写者可能丢消息 | 不承诺从 transcript 自动重建所有执行资源 |
| 审批路由保留工具调用、请求和 Session 关联，并处理重复决定 | pending request 可重派发，callback 要幂等 | 通用过期、并发决定和迟到决定语义是缺口 |
| 无人值守时显式选择等待、拒绝或持久化等待 | permission host、`dontAsk`、defer 的不同路径 | defer 有条件，不是所有审批的通用方案 |
| 可观察性应能区分每进程顺序与跨 Session 顺序 | telemetry sequence 在 resume 后可重复或倒退 | 遥测导出可丢失，不能充当权威事件日志 |
| 清理应有明确等待边界并检查残留 | stdout drain、SessionEnd timeout、异步 hook teardown 都有局部边界 | 所有异常时点的进程树清理未公开 |

非功能方面，公开资料只支持把正确性、隔离、恢复一致性、清理、测量成本和可观察性列为待评价目标。没有通用公平性、吞吐、容量、取消时延、背压或前端复用的量化保证，不能填写性能阈值。

### 问题 8：怎样评价组合调度效果

#### 来源直接提供的测量线索

- traces 以 `claude_code.interaction` 关联一次 prompt 的 API、工具和 hook；工具 span 分为 `blocked_on_user` 与 `execution`，可分别观察审批等待和执行时间。
- `session.id`、`prompt.id`、`tool_use_id`、`request_id`、`message.uuid` 等可用于关联；但 transcript join 是版本相关的内部格式，不是稳定外部契约。
- `interaction.sequence` 和 `event.sequence` 按进程计数，不是跨恢复的全局序号。结果消息的 `result_index` 可发现结果交付 gap，但只覆盖结果。
- metrics 包括 Session、cost、token、active time 和部分工具决定计数；它们不是完整的 Runtime 调度指标。cost 是估算，崩溃结果可归零，恢复累计会重复计算若直接求和。
- telemetry exporter 默认静默失败，慢 collector、短超时 flush 或进程被 kill 可丢失缓冲 spans。OTel 数据不能单独证明没有事件丢失。
- plugin eval 每个 case 默认运行 3 次，run score 是 grader 通过比例，case score 是多次 run 的均值；有 with/without 两臂和差值 `Δ`。不可比 grader 从两臂同时排除，partial 结果不进入趋势图，API error 和跳过付费 grader 会改变可比性。
- Agent SDK 官方文章建议检查失败输出、建立代表客户使用的测试集，并使用明确规则、文件或视觉反馈。文章同时指出 LLM judge 不够稳健且有时延代价。
- 长时运行官方文章记录了特定 web app 实验中的失效和恢复方法，但没有给出可转化为 Runtime 指标的量化结果。本项目没有复现这些实验。

#### 候选评价框架（推断，未执行）

| 维度与计量对象 | 候选定义和计算 | 分组、基线与判定 | 成本与限制 |
| --- | --- | --- | --- |
| 命令结算完整性 | 对测试驱动已提交的命令按 ID 计数：有明确拒绝、结果或可解释取消的比例；另列无结果和无回执数 | 按 single/streaming、正常/错误/中断分组；先检查无法解释的未结算，再比较时延 | 需要可控宿主和命令日志；公开接口没有通用 admitted 回执，不能伪造该阶段 |
| 路由与关联正确性 | 统计 Session、输入 UUID、工具调用、审批请求或 task run 与不匹配 Run 关联的事件数 | 同 Session 与跨 Session 分开；任何错路由单独报告，不被成功率平均 | 需要保留完整标识；PermissionRequest hook 不含 tool_use_id，某些链只能部分核对 |
| 结果和事件完整性 | 结果检查 `result_index` 缺失、重复和乱序；其他事件按各自 ID 统计重复，并用任务全量快照比较本地集合差异 | 正常、断流、reinitialize、crash 分组；结果 gap 不能外推成全事件丢失率 | 只有结果有公开 delivery index；外部 observer 自身也可能丢数据 |
| 调度等待与饥饿 | 对可追踪输入计算从提交到首次可观察执行的时间，报告中位数、尾部分位数和最大等待；另记始终未执行数 | 按 priority、消息来源、后台/前台和负载分组；比较不同调度策略时保持样本一致 | 首次执行未必有统一事件，需要后续测试插桩；公开资料无公平性阈值 |
| 取消与终态一致性 | 分别测量 interrupt 到回执、到 interrupted result、到 stream end、到 process exit 的时延；统计取消后新工具副作用和旧消息未 drain 数 | SIGTERM、SDK close、interrupt 分开；无 result 的路径不能按成功完成处理 | 外部副作用需要专门工具桩；取消及时性无公开保证 |
| 清理与恢复 | 关闭后统计残留进程、后台任务和 pending 请求；恢复后比较对话事实、pending tool 和预期不恢复的资源 | 正常退出、SIGTERM、crash、resume/fork 分组；把“按设计不恢复”与“异常残留”分开 | 需要进程和文件系统受控观察；crash 注入和清理需单独授权 |
| 资源效率 | 在正常完成样本中比较总 wall time、模型时间、工具执行、审批等待和 Runtime 未归类余量；cost/token 只作辅助 | 先通过正确性和清理检查，再与同任务基线比较；按任务类型和负载分组 | 公开遥测可能丢失，成本是估算；不能把余量全部归因 Runtime |
| 下游任务结果 | 对代表场景重复运行，使用确定性 grader；需要 LLM judge 时单独报告波动和成本；可比较有/无候选机制的 `Δ` | 两臂使用相同样本和可比 grader；partial、API error、缺失 grader 的结果不进入同一趋势比较 | 真实模型和 judge 可能付费；单次成功不能证明调度正确 |

候选评价顺序是：先检查错路由、无法解释的未结算、结果缺口和残留资源，再比较等待、效率和下游结果。阈值、样本量和显著性规则没有来源支持，需后续评价设计确定；本案例不给出任何实测分数或量化保证。

## 公开状态、事件、审批和生命周期的系统分析

### 状态不是一条单一进度线

公开消息同时描述 Session 当前状态、turn 结果、后台任务集合和进程生命周期。`session_state_changed` 是可重复的当前状态通知，`idle` 与结果无固定顺序，任务通知又能唤醒后续 turn。因此，消费者不能把 `init → running → result → idle → exit` 当成所有路径的唯一状态机。

更可靠的公开读法是分别维护：输入及合并关系、当前 turn response、后台任务 live set、pending permission requests、进程/传输状态。这里的“分别维护”是基于公开字段的归纳，不是对私有实现的描述。

### 事件流含有多种修复线索，但没有统一可靠性承诺

结果序号、任务全量快照、权限 pending 列表和重复状态通知分别解决局部观察问题。它们不能组合成全事件 exactly-once：结果有序号不代表 assistant、hook 或 task 全部有序号；任务快照可修复成员不代表历史通知无丢失；权限 request ID 重派发要求幂等，反而说明重复是调用方必须处理的情况。

### 审批是执行准入链的一段

工具是否执行先受 hooks、规则、模式和工具自身约束，只有未解决的调用才到 callback。权限 host 与 PermissionRequest hook 还可竞争决定。审批路由若脱离工具权限链，会把“用户允许”误当成“工具必然执行”，也会漏掉自动 allow/deny 和 defer。

### 生命周期结束需要分别结算

turn result、后台任务停止、pending 审批取消、消息 drain、SessionEnd hook、子进程终止和遥测 flush 各有不同边界。SIGTERM 和 SDK close 的公开路径已经显示结果可能不存在、提示可能未回答、输出只等待有限时间。崩溃和强制终止仍缺少完整证据，因此不能把正常关闭路径当作所有异常路径的保证。

## 官方文章中的长时运行与恢复证据

《Effective harnesses for long-running agents》记录了 Anthropic 在 claude.ai clone web app 实验中的两类失效：一次尝试过多工作，导致上下文耗尽并留下未记录半成品；后续实例看到部分进展后过早宣布完成。即使使用 compaction，下一片段也可能得不到清楚交接。

文章采用 initializer agent 和 coding agent：前者建立 `init.sh`、`claude-progress.txt`、特性列表和初始 git commit；后者每次处理一个特性，读取进展和 git 历史，先运行基本端到端检查，结束时提交代码并更新进展。文章称这些方法减少了猜测历史、修复既有损坏和错误标记完成的情况，并指出浏览器自动化改善了该实验中的端到端验证，但视觉和工具仍有盲区。

这些内容是特定实验陈述。文章没有提供样本量、对照数值或通用成功率，也明确说单 agent 与 multi-agent 的优劣、向其他领域推广仍是开放问题。它支持把“可核对的工作状态、环境可重新启动、进展记录和端到端验证”列为长时运行评价线索，不支持声称 Claude Code Session resume 已自动实现这些机制。

《Building agents with the Claude Agent SDK》提供的是 agent 构建和评价经验：让 agent 能收集上下文、行动、验证并重复；用明确规则、视觉反馈或 LLM judge 检查输出；检查失败案例并从真实使用建立代表性 eval 集。它没有公开 Runtime 状态机或调度效果数据。

## 推断与假设

1. **推断：需要多个终点概念。** 由 result、idle、task notification、stream end 和 process exit 的独立行为可推断，后续研究不应把它们压成一个完成布尔值。
2. **推断：标识作用域是正确性条件。** 由合并输入 UUID、权限 request ID、tool_use_id、task_id/run_id 和 Session ID 的分工可推断，跨层路由必须先定义各 ID 的作用域。
3. **推断：重复和迟到应作为正常输入处理。** 权限重派发、状态重复、旧 task run 和 interrupt 后旧消息都有公开实例，但这不证明所有事件都会重复，也不证明存在统一去重算法。
4. **推断：恢复契约要列出不恢复的资源。** 官方明确列出后台 Bash/Monitor 不恢复和多写者消息缺失，说明“可恢复对话”不足以推导“可恢复运行”。
5. **假设：可用全量快照作为某些观察状态的修复手段。** 后台任务 live set 是直接实例；能否用于 Run、审批或其他对象，公开资料没有回答，不能预先推广。
6. **推断：评价应先验证正确性和清理。** 错路由、重复投递、结果缺失和残留任务会被一次任务成功或平均时延掩盖；这是从失效模式得出的评价原则，不是官方基准结论。

## 限制与证据缺口

1. **私有实现不可见**：没有固定源码、内部模块、状态机、能力依赖、调度算法或资源管理实现。公开 SDK 行为不证明私有 Runtime 结构。
2. **通用命令阶段缺口**：没有覆盖所有命令的已接收、已准入、已开始、已结束确认及持久化边界；局部 hook、init、result 和回执不能拼成通用状态机。
3. **事件可靠性缺口**：全事件丢失、重复、乱序、订阅滞后、重放和慢消费者规则未公开。局部顺序和快照不能提升为 exactly-once。
4. **调度缺口**：多 Query/Run、同 Session 并发、公平性、饥饿避免、容量限制、调度背压和资源配额没有通用公开契约。
5. **取消和副作用缺口**：取消及时性、正在执行的外部副作用是否停止、迟到工具结果如何结算，以及所有排队工作的取消规则未完整公开。
6. **异常清理缺口**：SIGKILL、宿主崩溃、机器重启等时点的进程树清理、资源释放和关闭完成确认没有证据。
7. **审批缺口**：通用审批过期、重复和并发决定、迟到回答、跨进程恢复及工具副作用之间的完整算法未公开；PermissionRequest hook 与 callback 字段也不相同。
8. **恢复缺口**：恢复只覆盖公开对话和部分状态；后台工作、运行资源、多写者一致性和全部 pending 操作没有通用保证。
9. **测量缺口**：OTel exporter 自身可丢失数据，序号只按进程计数，transcript join 随版本变化，崩溃结果的成本字段可归零。
10. **评价缺口**：没有 Runtime 专用效果指标全集、阈值、基线、样本量或实测结果。plugin eval 和官方文章只提供通用方法及特定实验经验。
11. **阅读覆盖限制**：R09–R19 为定向阅读，排除页面及非英文目录未覆盖；动态文档后续可能变化。只有补读相应范围后才能扩大覆盖声明。
12. **运行证据缺口**：本次未执行任何构建、SDK、测试、监控导出、恢复、性能、容量或 eval。任何运行保证都需另行确认受控运行范围并保存环境、命令和原始输出。

## 停止条件

当日官方英文目录已完整筛查，直接相关候选均有采用、排除或明确缺口记录；已读材料足以回答公开入口、局部消息与任务语义、审批交界、取消关闭和恢复边界，并明确哪些问题无法由公开资料回答。

继续阅读同类入门、部署或相邻能力资料，不能补齐私有调度、全事件可靠性、异常清理和 Runtime 专用评价数据。因此按计划在明确缺口处停止。若后续取得可核对的固定实现资料，或另行确认受控运行与评价范围，再针对上述缺口补证；不自动扩大来源或资料类别。

## 汇入专题的候选机制

以下仅是供专题综合比较的候选，不是本项目设计决定：

- 分离 Run/Query、turn、Session、后台任务运行和审批请求的标识与生命周期。
- 将提交、准入、开始、结果、流结束和进程退出作为独立语义核对；未公开处保留设计问题。
- 让事件消费者支持重复状态、迟到任务消息、结果序号检查和特定全量快照修复，同时避免宣称全事件可靠投递。
- 在中断契约中分别表达当前 response、仍排队输入、旧消息 drain、后台工作和外部副作用。
- 将权限前置裁决与宿主审批路由分开，保留重复请求幂等和跨进程 deferred 等待的适用条件。
- 将 Session 事实恢复与进程、后台任务、Monitor 和其他运行资源恢复分开，并显式处理同 Session 多写者。
- 观察性数据同时记录关联 ID、进程作用域和测量缺口；不能用可能丢失的遥测导出替代权威运行事实。
- 评价先检查错路由、未结算、结果缺口和残留资源，再比较调度时延、资源效率与下游任务结果；异常和不可比样本单独报告。
