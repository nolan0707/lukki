# Claude Code：Agent Context 官方资料案例

## 基本信息

- 项目名称：Claude Code / Claude Agent SDK
- 资料入口：[Claude Code 官方文档目录](https://code.claude.com/docs/llms.txt)、Anthropic 官方文章
- 仓库与许可证：本次没有取得 Context 私有实现的公开仓库，不使用源码或许可证证据
- 固定版本：不适用。文档为动态页面，官方文章保留各自发布日期；两者都不能当作固定 commit 的源码事实
- 调研日期：2026-12-10
- 关联 Topic 与研究计划：[AGENT-004：Agent Context 需求调研](../../../topics/AGENT-004-CONTEXT-REQUIREMENTS/00-research-plan.md)，`revision=2`，`plan_sha256=e3932f4ab3f7332dbc371af46304736e0769998fe4691255b4ccb006933763eb`
- `source_id`：`claude-code`
- 状态：已完成本案例计划内公开资料筛查和定向阅读；不表示整个 `claude-code` 来源或七个研究问题都已无缺口，也不代替 Topic 权威状态

## 研究问题与范围

本案例覆盖计划中的七个问题：领域对象与边界、请求输入与来源、投影与信息损失、动态执行和失败一致性、使用场景、候选功能与非功能需求，以及投影效果评价。重点是公开资料怎样描述“模型实际看到什么”，以及宿主、Session、Tools 和模型服务之间的交界。

允许的资料类型为 `official_document` 和 `official_article`。本次先完整筛查英文官方目录，再读取直接相关正文；目录中新发现的页面属于已确认来源和资料类型内的覆盖补全。既有 Loop、Session、Tools 案例只用于定位，本案例重新读取了采用页面，不继承它们的覆盖结论。

非目标包括私有实现、Loop 控制算法、Session 存储算法、Tools 执行框架、完整 Provider 协议、压缩算法选型、长期记忆产品和本项目接口设计。公开资料只证明公开行为和文档陈述，不能据此推断私有模块、数据结构、锁、状态机或内部优先级。

## 来源与稳定链接

下文链接使用不带 `.md` 的稳定文档地址；实际取证读取的是对应官方 Markdown 正文。文档目录和正文均于 2026-12-10 取得。目录中每种语言各列出 223 个页面，本次只把英文主目录作为候选发现依据，翻译页面不作为独立行为证据。

这些文档是现行官方动态资料。页面包含版本要求、功能开关和历史变更说明，但没有固定 commit，也没有统一的页面更新时间或目录维护政策声明。因此本文的“文档事实”仅指读取当日的公开描述。两篇官方文章分别标有 2025-09-29 和 2025-11-26 的发布日期，文章内容是作者公开陈述，不是本机复现实验。

## 资料发现与覆盖记录

- 覆盖方式：英文官方目录完整筛查，加直接相关正文全文或定向阅读。
- 官方目录及读取日期：[Documentation Index](https://code.claude.com/docs/llms.txt)，2026-12-10，完整读取英文目录。
- 固定版本目录或树清单：不适用，本次没有公开 Context 实现源码树。
- 发现限制：没有使用搜索摘要代替正文；没有筛查非英文目录，也没有覆盖未公开实现和协议。

| 候选资料或资料类别 | 对应问题 | 处置 | 理由、阅读范围或未读边界 |
| --- | --- | --- | --- |
| [Context window](https://code.claude.com/docs/en/context-window) | 1—5、7 | 采用 | 启动和工作时上下文、压缩后重建、文件与 skill 限额、`/context`；全文 |
| [How Claude Code works](https://code.claude.com/docs/en/how-claude-code-works) | 1—4 | 采用 | harness、Session JSONL、system reminders、排队输入和压缩损失；全文 |
| [SDK: Agent loop](https://code.claude.com/docs/en/agent-sdk/agent-loop) | 1—4、7 | 采用 | 请求组成、工具结果回送、`compact_boundary`、SDK 消息流和用量边界；全文 |
| [SDK: Modifying system prompts](https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts) | 1—5、7 | 采用 | system prompt 起点、snapshot、动态段、system reminders 与原始请求观察；全文 |
| [Memory](https://code.claude.com/docs/en/memory) | 1—5、7 | 采用 | CLAUDE.md、auto memory、imports、按需加载、冲突和截断；全文 |
| [SDK: Work with sessions](https://code.claude.com/docs/en/agent-sdk/sessions) | 1、4、5 | 采用 | 持久历史、continue/resume/fork 和跨主机恢复交界；全文 |
| [SDK: Streaming vs single mode](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode) | 2、4、5 | 采用 | 运行中输入、排队、中断和未读消息；全文 |
| [Hooks reference](https://code.claude.com/docs/en/hooks) | 2—5、7 | 采用 | 定向读取 common input/output、`additionalContext`、SessionStart、InstructionsLoaded、UserPromptSubmit、PostToolUse、FileChanged、PreCompact、PostCompact |
| [SDK: Custom tools](https://code.claude.com/docs/en/agent-sdk/custom-tools) | 2—5 | 采用 | 定向读取工具定义、可见性、权限、错误及结果内容转换 |
| [SDK: Tool search](https://code.claude.com/docs/en/agent-sdk/tool-search) | 2—5 | 采用 | 延迟声明、搜索加载、压缩后重载、阈值与回退；全文 |
| [SDK: MCP](https://code.claude.com/docs/en/agent-sdk/mcp) | 2—5 | 采用 | 定向读取连接时机、工具发现、结果外化和错误 |
| [Sub-agents](https://code.claude.com/docs/en/sub-agents) | 1—5 | 采用 | 定向读取启动上下文、独立窗口、恢复、压缩和 fork |
| [Prompt caching](https://code.claude.com/docs/en/prompt-caching) | 1、3—5、7 | 采用 | 完整前缀重发、缓存层次、失效条件、恢复和缓存指标；全文 |
| [Model configuration](https://code.claude.com/docs/en/model-config) | 2、4、5 | 采用 | 定向读取恢复模型、fallback、effort 生效时点、extended context 和 auto-compaction |
| [Manage costs](https://code.claude.com/docs/en/costs) | 3、5、7 | 采用 | 定向读取长会话 token、缓存与可见内容、压缩和子代理成本 |
| [SDK: Cost tracking](https://code.claude.com/docs/en/agent-sdk/cost-tracking) | 5、7 | 采用 | token 去重、主 Loop 与整棵代理树、缓存计量和结果缺失；全文 |
| [Plugin evals](https://code.claude.com/docs/en/plugins/plugin-evals) | 7 | 采用但限定 | 定向读取 baseline、fixtures、重复运行、确定性/LLM grader、结果和不可比情形；是可迁移评价方法，不是投影专用指标 |
| [Monitoring usage](https://code.claude.com/docs/en/monitoring-usage) | 4、5、7 | 采用 | 定向读取 token counter、API request/error/body、compaction event 和指标解释 |
| [Checkpointing](https://code.claude.com/docs/en/checkpointing) | 3—5 | 采用 | 对话 rewind、定点摘要、原 transcript 保留和保存时点；全文 |
| [Building agents with the Claude Agent SDK](https://www.anthropic.com/engineering/building-agents-with-the-claude-agent-sdk) | 3、5、7 | 采用但限定 | 全文；上下文获取、子代理、压缩、规则/视觉/LLM 评价及代表性测试集；作者经验不是运行复现 |
| [Effective harnesses for long-running agents](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents) | 3、5、7 | 采用但限定 | 全文；跨窗口失效、外部进度事实和恢复步骤；特定 web app 实验，未独立复现 |
| [SDK overview](https://code.claude.com/docs/en/agent-sdk/overview) | 1 | 排除 | 采用页面已给出更具体的 Context 交界，未重复阅读概览 |
| [Skills](https://code.claude.com/docs/en/skills) | 2、3 | 排除出本案例正文证据 | context-window、memory 和 sub-agents 已覆盖描述注入、压缩重建与 fork；skill  authoring 和完整配置超出核心交界，未阅读全文 |
| [Output styles](https://code.claude.com/docs/en/output-styles) | 2、4 | 排除出本案例正文证据 | modifying-system-prompts 和 prompt-caching 已采用其上下文与缓存交界；完整输出风格产品未读 |
| [Best practices](https://code.claude.com/docs/en/best-practices) 与已停止维护的 best-practices 官方文章 | 3、5、7 | 排除 | 使用建议不是新的公开契约；当前行为以已采用文档为准，历史文章不用于证明当前行为 |
| [Building effective agents](https://www.anthropic.com/research/building-effective-agents) | 1、5 | 排除 | 通用 Agent/Workflow 文章不直接说明本案例的请求投影；未把旧 Loop 阅读转作 Context 证据 |
| [Manage sessions](https://code.claude.com/docs/en/sessions) | 1、4 | 排除出本案例正文证据 | SDK sessions、checkpointing、prompt-caching 已覆盖本案例所需恢复与压缩交界；CLI Session 选择细节不重复展开 |
| [SDK: Session storage](https://code.claude.com/docs/en/agent-sdk/session-storage) | 1、4 | 排除 | 外部镜像的存储、重试和并发算法属于 Session 专题；未用其推断 Context 快照 |
| [CLI reference](https://code.claude.com/docs/en/cli-reference)、Commands、Interactive mode | 2—4 | 排除 | `/context`、`/compact`、排队和 rewind 的行为已由专页覆盖；命令参数全集不是本案例目标 |
| [Glossary](https://code.claude.com/docs/en/glossary) | 1 | 排除 | 术语直接由行为页面定义和交叉核对，不单独引用 glossary |
| [Statusline](https://code.claude.com/docs/en/statusline) | 7 | 排除 | 界面展示不能替代模型请求观察；`/context` 和 OTel 证据更直接 |
| [Debug](https://code.claude.com/docs/en/debug)、Troubleshooting、Errors | 4、7 | 排除 | 完整故障索引超出范围；原始请求、重试和错误采用 monitoring-usage 的直接字段说明 |
| SDK configuration、SDK subagents、SDK hooks | 2—5 | 排除出本案例正文证据 | 与 modifying-system-prompts、custom-tools、sub-agents、hooks 的公开行为重复；未读的配置项不能视为已覆盖 |
| Permissions、安全与完整工具权限资料 | 2、5 | 排除出核心权限设计 | 只保留 custom-tools 中“声明可见不等于允许执行”的交界；敏感信息和不可信内容的完整策略仍是缺口 |
| Plugins、MCP 配置、模型和 Provider 全集 | 2—5 | 排除 | 只采用直接改变上下文声明、结果或窗口的页面；完整产品和协议不在范围内 |
| Runtime、IDE、桌面、云、远程和发布资料 | 4、5 | 排除 | 部署产品不直接回答核心投影；恢复交界已由 SDK sessions 覆盖 |

排除表示不作为本案例证据，不表示页面没有产品价值。没有新增来源、资料类别或研究问题，因此未触发新的范围确认。

## 术语与阅读约定

- **Context Window（上下文窗口）**：一次模型请求可用的模型可见工作区。它是持久事实经过选择、转换和压缩后的投影，不等于完整 transcript。
- **Transcript（会话记录）**：Session 保存的消息、工具调用和结果等历史。JSONL 是公开提到的本地形式，但记录格式不是稳定的外部 Context 契约。
- **System prompt（系统提示词）**：SDK 请求中的系统指令起点。CLAUDE.md 被注入 conversation，不是 system prompt 的一部分。
- **System reminder（系统提醒）**：宿主插入模型输入的提醒。原始请求中它可能位于 user message 的 `<system-reminder>` 内，某些模型上表现为独立 `system` role message；SDK 消息流不展示这些提醒。
- **Conversation history（会话历史投影）**：进入后续请求的消息、工具输入和结果。它可以经过压缩或转换，因此不必然等于持久 transcript。
- **Compaction（压缩）**：用摘要替换一段会话上下文，并在之后重建部分启动上下文。`compact_boundary` 是公开的压缩边界事件，不是摘要算法说明。
- **Tool search（工具搜索）**：先提供可用工具摘要，再按需加载工具定义的公开机制。工具是否进入上下文与是否获准执行是不同问题。
- **Projection（投影）**：本文的分析术语，指从持久事实、配置和运行事件生成模型实际输入的过程及结果。它不是已公开的私有类名。
- **Prompt cache（提示词缓存）**：模型服务基础设施按精确前缀复用输入处理结果的能力。它不是本地事实存储，也不减少模型可见内容。
- **Fork subagent（分支子代理）**：继承父 system prompt、tools、model 和完整 message history 的子代理；普通非 fork 子代理使用独立新上下文，两者不能混称。
- **Grader（评价器）**：对评价样本给出通过或失败判定的规则或模型。确定性 grader、LLM grader 和下游任务结果属于不同证据层。

除明确标为“调研推断”的内容外，机制描述均为上述页面的文档事实。跨页面形成的领域划分、候选指标和需求启示不表示官方已经提供同名抽象。

## 实际阅读记录

所有资料均于 2026-12-10 阅读。“全文”指该次取得的正文全文；“定向”只覆盖列明章节，不表示整页完成覆盖。

| 文件或文档 | 实际范围 | 证据类型 | 主要支持内容 |
| --- | --- | --- | --- |
| Documentation Index | 英文目录全文 | 文档事实 | 候选发现、语言与页面范围 |
| Context window | 全文 | 文档事实 | 启动/运行输入、压缩后重建、文件和 skill 限额、用量查看 |
| How Claude Code works | 全文 | 文档事实 | harness、JSONL、提醒、排队与 Esc、压缩损失 |
| SDK: Agent loop | 全文 | 文档事实 | 请求组成、工具结果、公开消息流、压缩与 usage |
| SDK: Modifying system prompts | 全文 | 文档事实 | prompt 类型、动态段、snapshot、恢复、提醒和 raw request |
| Memory | 全文 | 文档事实 | 文件顺序、连接、冲突、imports、加载限制与事件 |
| SDK: Work with sessions | 全文 | 文档事实 | 历史恢复、fork、持久化和跨主机边界 |
| SDK: Streaming vs single mode | 全文 | 文档事实 | 流式输入、排队、中断和未读消息保留 |
| Hooks reference | 定向：公共输入/JSON 输出、`additionalContext`、SessionStart、InstructionsLoaded、UserPromptSubmit、PostToolUse、FileChanged、PreCompact、PostCompact | 文档事实 | 注入、重放、截断、输出替换和压缩失败 |
| SDK: Custom tools | 定向：工具定义、可见性、错误、结果转换 | 文档事实 | 工具声明、权限分离、富媒体与结构化结果转换 |
| SDK: Tool search | 全文 | 文档事实 | 延迟加载、保留与压缩、阈值、平台回退和规模限制 |
| SDK: MCP | 定向：连接、发现、输出限制和错误 | 文档事实 | 迟到工具、缓存列表、大结果外化 |
| Sub-agents | 定向：启动上下文、恢复、压缩、fork | 文档事实 | 独立上下文、继承差异和摘要返回 |
| Prompt caching | 全文 | 文档事实 | 精确前缀、层次、失效、恢复和缓存观察 |
| Model configuration | 定向：恢复模型、fallback、effort、extended context、auto-compaction | 文档事实 | 模型切换、窗口约束和配置生效时点 |
| Manage costs | 定向：减少 token、长会话成本 | 文档事实 | 全历史重发、缓存边界和压缩成本 |
| SDK: Cost tracking | 全文 | 文档事实 | token 去重、主/子代理用量和计量异常 |
| Plugin evals | 定向：运行、baseline、fixtures、结果、grader | 文档事实 | 对照臂、重复运行、评分聚合和不可比条件 |
| Monitoring usage | 定向：634—807、811—1034、1472—1491、1627—1710 行 | 文档事实 | OTel 字段、原始请求体、压缩与缓存计量 |
| Checkpointing | 全文 | 文档事实 | 定点摘要、rewind、原消息保留和保存时点 |
| Building agents with the Claude Agent SDK | 全文 | 文档事实 | 上下文获取、压缩、子代理、三类验证和评价集；仅限官方文章公开陈述 |
| Effective harnesses for long-running agents | 全文 | 文档事实 | 跨窗口失效、进度事实、恢复与测试；仅限官方文章公开陈述 |

## 运行验证

未运行 Claude Code、Claude Agent SDK、第三方脚本、构建或测试，未调用真实模型，未执行付费 grader，也未安装工具。`/context`、OTel、raw request、plugin eval 和文章实验均未在本机执行，因此本文没有运行事实，所有数值限制和效果陈述都只是读取当日的官方公开描述。

## 对研究问题的回答

### 问题一：领域对象和能力边界

公开资料至少区分四个观察面：

1. **持久事实**：Session 保存 prompt、工具调用、工具结果和响应；continue/resume 恢复历史，fork 复制历史并生成新 ID。文件系统不随 Session 持久化。
2. **模型可见投影**：每次请求包含 prompt、system prompt、tool definitions 和 conversation history；turn 之间 context 不清空，而是继续累积工具输入输出等消息。
3. **Provider 请求体**：Messages API 参数可由 `api_request_body` 观察，包含 system prompt、messages 和 tools。它才是核对当次模型实际输入的直接公开观察面。
4. **SDK 外露消息流**：用于观察 Loop，但不包含 system reminders，也不能单独证明完整模型请求。主 Loop `usage` 还不含子代理，整棵树需要 `modelUsage` 或按 `query_source` 汇总。

[How Claude Code works](https://code.claude.com/docs/en/how-claude-code-works) 把 Claude Code 描述为围绕模型的 harness：提供工具并管理模型可见上下文。[Prompt caching](https://code.claude.com/docs/en/prompt-caching) 又公开了 system prompt/tool definitions、project context、conversation 三层缓存组织。这里的层次同时影响内容和缓存，但不能据此推断私有类结构。

CLAUDE.md 和 auto memory 是注入上下文的资料，不是强制配置。它们与当前输入、工具结果和 hook 提醒可以共同进入 conversation；Session 则保存历史事实。模型请求之间没有不透明记忆，Claude Code 每次重发完整上下文，缓存只复用前缀处理结果。由此可作出一条调研推断：Context 的核心问题是事实怎样成为当次模型输入，而不是何时调用模型、怎样执行工具或怎样实现持久化。公开资料没有给出独立的 Context 模块边界。

### 问题二：请求输入、来源和优先级

#### 输入来源和进入条件

| 输入 | 进入条件与公开位置 | 关键边界 |
| --- | --- | --- |
| 系统指令 | SDK 可选择 minimal default、`claude_code` preset 或 custom string | 自定义 system prompt 不会自动移除 CLAUDE.md、hooks、skills、subagents 和 attribution 等 conversation context |
| 项目与用户资料 | 启动加载 managed、user、project、local CLAUDE.md；目录树由高层到当前工作目录，同目录 local 文件在后 | 多份文件是连接进上下文，不是配置式覆盖；冲突时模型可能任意选择 |
| Auto memory | `MEMORY.md` 启动加载，topic files 按需读取 | 启动只取前 200 行或 25KB，以先到者为准 |
| 当前用户输入 | 单次输入或 streaming input 进入 Session；运行中输入按 turn/tool 边界生效 | 排队输入不表示已立即进入当前模型请求 |
| 历史消息 | continue/resume 重发恢复后的会话投影 | 压缩后不是完整原始历史 |
| 工具声明 | `tools` 控制内建工具是否进入上下文；MCP 和 custom tools 提供名称、描述、schema | `allowedTools` 控制权限，不等于声明可见性；schema 无法转换时工具可能从列表省略 |
| 延迟工具声明 | tool search 先给摘要，按需加载最多五个相关工具 | 已加载定义保留到发现消息被压缩；之后需重新搜索 |
| 工具结果 | 工具结果作为 `UserMessage` 回送模型；hook 可改变模型可见输出 | 结果转换、截断或外化可能改变内容，工具副作用不因此撤销 |
| Path rules 和子目录 CLAUDE.md | 匹配文件被读、写、编辑时按需加载 | 压缩后根文件可重建，nested/path rules 等再次触发才加载 |
| Hook 补充 | `additionalContext` 在事件发生位置包成 system reminder，下一请求可见 | 同事件多个 hook 的值都进入；每条上限 10,000 字符 |
| Skill 与 output style | 描述、正文或样式按各自机制进入会话上下文 | invoked skill body 有单项和总量限制；完整 skill 配置未在本案例展开 |
| 外部文件与 import | 文件被读取或 import 时进入；import 最深四跳 | import 不减少上下文成本；项目外部 import 有批准边界 |
| 子代理结果 | 非 fork 子代理只把相关结果交回主编排；fork 的父代理只接收 fork 最终结果 | 子代理内部完整历史不自动进入父上下文 |
| 模型约束 | 模型、effort、fast mode、窗口和工具集合影响请求及缓存 | fallback 和窗口选择有各自条件，不能视为通用优先级 |

#### 顺序、冲突和来源观察

Memory 文档给出了加载顺序，但没有给出能解决所有指令冲突的统一语义优先级。相反，它明确说明多个文件是连接而不是覆盖，冲突时模型可能任意选择。因此不能把“后加载”推断为“必然优先”，也不能把工具结果、外部文件或 hook 文本自动视为可信指令。

`/context all` 可以逐文件查看用量，`InstructionsLoaded` 可记录文件、scope、加载原因、触发文件和 parent import，但不能修改加载。要核对模型实际收到的顺序、role 和提醒，需要 raw request logging 或受控 gateway。这些观察能力支持来源可追踪，但公开资料没有承诺每个派生片段都带稳定来源 ID，也没有给出重复事实的统一去重规则。

### 问题三：投影、转换和信息损失

| 机制 | 文档事实 | 可观察结果与损失边界 |
| --- | --- | --- |
| 自动或手动 compaction | 用结构化摘要替换会话；之后按规则重建根 CLAUDE.md、unscoped rules、auto memory、skill descriptions、git snapshot 和 plan 等 | 早期详细指令可能丢失；`PreCompact` 可归档完整 transcript，`compact_boundary` 标记边界，但摘要不等于完整历史 |
| 压缩后的文件重读 | 最近读取或编辑的文件最多重读五个，按最近修改排序；超过 5,000 tokens 的文件只保留路径引用 | 未入选文件和超限正文不自动回到模型输入 |
| 压缩后的 skill 重建 | invoked skill bodies 每个最多 5,000 tokens、总计 25,000 tokens；超总量最旧先丢弃，截断保留开头 | 丢弃和截断是不同损失；不能把重建描述当成完整正文 |
| 定点摘要 | `/rewind` 可对选定点之前或之后的消息做摘要，原消息仍留在 transcript | 模型上下文缩短但原始事实仍可查；摘要可由用户附加指令引导 |
| 大文件和 memory 截断 | 按需加载文件按窗口和模型有字符上限，超限只发送开头并提示继续 Read；超过 4 MiB 的 CLAUDE.md 跳过 | 文件存在不等于全文可见；超出 MEMORY 启动限制的内容下次加载会丢弃 |
| Tool search | 默认延迟部分工具定义；`auto` 在可延迟定义达到模型窗口 10% 时启用，`auto:N` 可调，`false` 全部预载 | 未加载工具只有摘要可见；不支持的平台回退预载；目录最多 10,000 工具 |
| MCP 大结果外化 | 无图片成功结果超过 25,000 tokens 时保存到文件并用含路径的错误消息替换；文本超过 50,000 字符时默认也会外化，除非工具声明相应上限 | 模型看到路径和替代消息，不是原结果；`MAX_MCP_OUTPUT_TOKENS` 可调 token 限制 |
| Hook 输出处理 | `additionalContext` 超限外化到 Session 文件，只给路径和最多前 2,000 字符预览，且不主动要求模型读取；PreCompact stdout 超 10,000 字符直接截断 | 外化路径不等于内容已被模型读取；压缩指令截断会改变摘要输入 |
| Custom tool 结果转换 | TypeScript structuredContent 发送 JSON 和 image/resource，但 `content` 中 text blocks 不发送；TypeScript audio 转路径文本，Python audio 丢弃并告警；resource_link 扁平化为文本，Python binary resource 丢弃 | SDK 返回结构不等于模型收到全部内容；不支持的图片可保存为文件并只给路径，resource URI 不会由 SDK 主动读取 |
| PostToolUse 输出替换 | `updatedToolOutput` 只改变模型可见结果 | 工具副作用已经发生，遥测可能仍记录原输出；形状不匹配时模型可能仍收到原结果 |
| 子代理隔离 | 非 fork 子代理不继承主历史、已调用 skills、已读文件、主 output style 或主 auto memory；父代理接收相关结果 | 隔离减少主上下文占用，也形成有意信息损失；fork 则继承完整历史并复用父缓存 |
| 长任务跨窗口交接 | 官方长时运行文章使用 progress file、feature list 和 git history 让新窗口恢复工作状态 | 文章明确说 compaction 不总能传递清晰指令；外部事实可以减少猜测，但不证明信息完整 |

这些机制说明“过滤”“摘要”“外化”“路径引用”“格式转换”和“子代理摘要”不能合并成一种无损压缩。调研上应分别记录原始事实是否仍存在、模型看到什么替代物、如何回读、是否主动提示回读，以及转换失败是否可见。本文不据此预选任何摘要算法。

### 问题四：动态执行和失败一致性

**请求与提示词快照。** SDK 默认在 Session 首次请求时记录 system prompt，并在恢复后继续复用，直到 compaction；更换 append/custom prompt 默认不会在下一生效。`snapshot:false` 可每次请求重建，但会损失稳定记录，文档还说明关闭记录会使缓存失效，并可能丢失 preserved thinking。运行中修改指令的推荐路径是下一条 user message 或 hook `additionalContext`。

**运行中输入。** 工具执行期间发送的消息在工具调用结束后到达；若当前 turn 先结束，则另起 turn。`interrupt()` 产生 `error_during_execution`，中断前已发送但模型尚未读取的消息，在中断响应结束后仍会送达。effort 修改从下一条消息或当前工具调用结束后的排队消息开始。

**工具声明变化。** 延迟工具场景下，首个请求的工具列表在会话中保持稳定，后续连接的 server 通过 deferred definitions 提供。预载场景下，新增或主动删除定义会改变后续请求；非主动断开会保留旧定义。MCP init message 中的 tools 只反映当时已连接或有缓存列表的工具，因此公开 init 事件不是完整未来声明集。

**恢复与旧文本。** 恢复时，历史中的 mid-session hook 文本是重放旧值，不是对过去 turn 重跑 hook；时间戳和 SHA 可能陈旧。SessionStart resume/fork 可刷新。`transcript_path` 异步写入，可能落后于内存会话。对话 rewind 后，如果退出前没有发送下一 prompt，被 rewind 的消息可能返回，说明界面动作与持久保存时点不能混同。

**模型切换。** Availability fallback chain 只用于当前 turn，下一条消息先重试 primary；内容分类 automatic fallback 会重跑请求并让 Session 继续使用 fallback model。Compaction fallback 不选择更小窗口模型，第三方内容 fallback 也要求目标窗口至少相同，避免摘要前先截断。

**缓存一致性。** 缓存按精确前缀匹配，任何位置变化都会使之后内容失效。模型、effort、fast mode、预载工具集合、compaction、图片移除和升级都可能引起失效。普通文件编辑、已加载根 CLAUDE.md 的外部修改、output style 和 skill 以会话消息追加，不会 retroactively 改写前缀。Resume 重发完整会话，只复用未变且未过期的前缀。

**失败观察。** UserPromptSubmit 普通 command hook 超时会丢弃输出并放行 prompt，Agent SDK callback 超时却会阻止 prompt。阻止恢复性自动压缩可能使原始 context-limit 错误导致当前请求失败。Raw body 日志按每次请求尝试记录，重试参数调整会产生不同事件；但公开资料没有证明重试一定复用字节级相同投影。

仍未回答的细节包括：取消时请求快照是否冻结、迟到工具结果怎样关联或丢弃、内部声明/事实 revision 怎样表示、所有重试的完整差异规则，以及 Provider 私有转换。它们不能由上述示例补齐。

### 问题五：使用场景和失效模式

| 场景 | 公开机制或文章观察 | 主要失效与边界 |
| --- | --- | --- |
| 一次性与持续会话 | 新 Session 使用新窗口；持续 Session 累积历史并可恢复 | 一次性不等于没有 transcript；持续会话成本和污染随历史增长 |
| 长历史与跨窗口任务 | compaction、定点摘要、外部 progress/feature/git 事实 | 摘要丢失关键指令、过早宣布完成、半完成状态 undocumented；文章方案限于特定实验 |
| 少量与大量工具 | 全量预载或 tool search；MCP 可迟到连接 | 声明占用预算、工具选择下降、压缩后定义消失；官方“50 个工具约 10–20K tokens”等陈述未独立验证 |
| 文本与富媒体 | custom tool 支持多种内容，但按语言和类型转换 | audio/binary 丢弃、图片转路径、文本块省略，调用方返回成功不等于模型看到全部媒体 |
| 有人监督与无人值守 | hooks、运行中输入、interrupt、自动压缩和自动 fallback | 注入失败策略不一致；无人值守时陈旧提醒、丢失指令和恢复错误更难被人工纠正 |
| 单模型与模型切换 | 当前 turn fallback、持续内容 fallback、窗口约束 | 缓存失效、窗口假设错误、模型能力差异；gateway 未知模型 ID 可能需显式纠正窗口 |
| 单进程与恢复/分支 | transcript、fork、resume、system prompt snapshot、缓存前缀复用 | 文件系统不随 Session 恢复，hook 旧值可能陈旧，异步落盘和 rewind 保存时点影响结果 |
| 大输出与敏感外部内容 | 外化、截断、hook 替换、路径回读 | 原结果与模型结果分叉、替代消息被误认为工具失败、敏感内容是否应进入请求缺少统一公开策略 |

原生 1M 模型在 `auto` 窗口下通常使用 400K，文档称实际约 367K 触发；显式 1M 时约 967K。大量 system prompt、工具和指令文件会提高该会话 auto-compact window，避免压缩后立即再满。这些是动态文档中的当前产品数值，不是跨模型保证，也未做运行验证。

### 问题六：功能和非功能需求证据

以下来自文档事实与调研推断，供专题综合使用，不是本项目已确认需求：

- **输入组成可解释**：能区分 system prompt、project context、conversation、工具声明、当前输入和运行中提醒，并说明各自进入条件。
- **事实与投影分离**：恢复、压缩、hook 替换和结果外化时，不把模型可见内容当作完整持久事实，也不把遥测原始输出当作模型实际输出。
- **来源和加载可追踪**：能观察文件、scope、加载原因、触发文件、import 关系和实际请求位置；公开资料尚未提供统一来源 ID 契约。
- **损失显式化**：区分省略、截断、摘要、外化、路径引用、格式转换和媒体丢弃，并公开回读条件及失败。
- **快照与生效时点明确**：system prompt、运行中输入、effort、工具声明和 hook 更新需要说明从哪个请求开始生效，旧请求是否被改写不能只靠推断。
- **声明与权限分离**：工具对模型可见不等于允许执行，声明迟到或压缩后消失需要与执行权限分别处理。
- **预算与容量可观察**：按 token、字符、条目和文件等实际限制观察占用；缓存命中只说明前缀复用，不等于可见内容减少。
- **故障可定位**：区分注入超时、schema 转换省略、结果形状不匹配、压缩失败、context limit、模型 fallback 和计量缺失。
- **场景化评价**：长短历史、工具规模、媒体类型、恢复和模型切换分别检查，不能以总 token 下降代替关键事实保留。
- **兼容与版本边界**：动态文档、模型窗口、OTel 字段和 transcript 内部格式都有版本条件，不能把某次读取的数值写成永久协议。

正式需求仍需在 Topic 综合中按七列结构写明适用对象、触发条件、行为、可观察结果、依据和限定。本案例不提出 Crate 接口或依赖变更。

### 问题七：投影效果评价、指标和评价方法

#### 评价对象与证据层

公开资料支持三类评价，但它们不能互相替代：

1. **静态可检查投影**：用 `/context`、`/context all`、InstructionsLoaded、raw request body、tool/hook 事件检查来源是否加载、实际请求内容、顺序、role、工具集合、结果替换和 token 占用。文件模式 raw body 可保留未截断请求；inline 默认 60KB 截断，且 extended thinking 会脱敏。
2. **人工或模型质量判断**：对关键事实保留、摘要清晰度、指令遵循和语义重复等按明确 rubric 评价。Agent SDK 文章认为规则反馈最直接，LLM judge 对模糊规则有帮助，但“不太稳健”且有延迟代价；plugin eval 的 LLM grader 使用三次投票、至少两次通过。
3. **下游任务结果**：在固定样本和对照臂上比较任务通过率、工具行为和文件结果。Plugin eval 默认每臂三次，单次 run 为加权 grader 通过比例，case 为多次 run 均值，with-plugin 与 no-plugin baseline 形成 `Δ`。

#### 候选指标

下表是由公开观察字段和计划问题形成的候选框架。除特别注明外，指标定义和比较规则属于调研推断，官方资料没有给出通用投影质量阈值。

| 指标 | 定义、单位与方向 | 分组、基线与汇总 | 证据和限制 |
| --- | --- | --- | --- |
| 来源加载符合性 | 应出现且实际出现、应排除且未出现的来源项数或布尔结果；按期望集合判断，不是越高越好 | 按来源、scope、触发原因、场景和请求序号分组；与 fixture manifest 比较 | `/context all`、InstructionsLoaded、raw body 支持静态检查；无官方通过率阈值 |
| 关键事实与指令保留 | 保留的关键项数/关键项总数，比例 0—1，越高越好；逐项记录不可恢复损失 | 按指令、事实、工具约束、场景和压缩前后分组；与原事实清单比较 | 字面一致可确定性检查，语义保留需人工或模型 rubric；官方未给通用指标和阈值 |
| 信息遗漏与重复 | 缺失项、非预期重复项的计数或比例；缺失和重复通常越低越好，但必要重注入不能算错误重复 | 按来源和丢失机制分组；分别报告，不合并为单一“质量分” | 文档证明多种丢失机制，没有提供遗漏率或重复率算法 |
| 来源与顺序保真 | 来源归属错误数、顺序违背数；越低越好 | 对带 fixture ID 的输入做确定性比较；按 role、来源和请求位置分组 | raw body 可检查实际顺序；公开资料没有稳定来源 ID 或通用距离指标 |
| 输入预算占用 | input/cacheRead/cacheCreation tokens、分类 token、字符数、条目数；方向取决于场景，不能一律越少越好 | 按模型、query_source、agent、skill、上下文类别分组；与同任务对照臂比较 | `/context` 和 OTel 支持计量；input 不含 cache read/write，三类需相加才是约定下的总输入 |
| 压缩规模变化 | `pre_tokens`、`post_tokens` 及二者差值或比例；只表示规模，不表示质量 | 按 auto/manual、模型、会话类型分组；保留成功/失败和 duration | OTel 明确 pre/post 是近似值；不能把减少比例当摘要保留率 |
| 转换与外化发生情况 | 截断、外化、媒体丢弃、schema 省略、输出替换的次数及受影响项比例 | 按工具、语言、内容类型和损失机制分组；检查替代物和回读路径 | 机制可由 raw body/hook/tool 事件核对；官方未提供统一综合指标 |
| 缓存复用 | cache read、cache creation、miss count、hit ratio 和 likely cause；命中高不必然代表任务质量好 | 按模型、effort、工具集合、恢复/压缩和变更原因分组；比较相同前缀策略 | prompt-caching 和 OTel 提供字段；cache creation 与 read 必须分开，ratio 的分母需评价者明确 |
| 请求与转换成本 | API duration、TTFT、tool duration、compaction duration（ms），以及请求 body bytes；按场景比较，不预设越低越好 | 按模型、请求类型、工具和压缩触发分组；报告中位或分布前先固定样本 | OTel 有这些字段，但没有覆盖完整 Context 组装耗时的公开专用指标 |
| 下游任务通过率 | grader 加权通过比例、case 多次 run 均值、对照差 `Δ`；越高或正向差值越好仅适用于明确任务目标 | 按任务、场景、模型和配置臂分组；with/no-plugin 或其他固定基线；保留每臂分布 | plugin eval 的方法证据；默认阈值 1.0 是该产品 eval 规则，不是 Context 通用门槛 |
| 结果波动 | 同一 case 多次 run 的分值范围和均值；波动解释需保留原始 run | 每臂独立汇总，再比较差值；失败和部分结果单独标记 | 默认三次是公开产品做法，不保证三次足以覆盖所有波动 |

Token 计量还有几个容易误判的边界：同一 API 响应的多个 assistant messages 共用 message ID，统计时要按响应去重；per-step `output_tokens` 是响应开始时的占位值，应读 result 累计输出；主 Loop `usage` 不含子代理；崩溃结果可能将成本字段置零，预算错误中的 usage 也可能漏掉越界响应。`total_cost_usd` 是客户端估算，不是权威账单。

#### 样本、对照和判定方法

- **固定评价对象**：保存每次尝试的完整请求体，并与 transcript message、request ID 或 request body ID 关联。Transcript join 字段属于版本相关的内部格式，不能当稳定协议。
- **固定样本**：按短/长历史、少/多工具、压缩前后、恢复、模型切换和媒体类型分层。Plugin eval 支持 fixture workspace、`context.history_file`、mock MCP 和固定 replay，可作为构造样本的公开方法。
- **设置对照臂**：至少比较变与不变配置，保持任务、模型、工具和历史尽量一致。Plugin eval 的 with-only 指标在双臂中排除，避免人为放大 `Δ`。
- **优先确定性检查**：来源、文件、工具调用、顺序和字面保留用确定性 grader；短文本的模糊质量才使用具体 rubric 的 LLM grader。结果和过程分别设置 grader。
- **保留关键损失**：预算下降若伴随关键指令丢失，应分别报告并按场景判定，不用加权总分抵消。官方资料没有给关键损失的通用容忍阈值。
- **处理不可比数据**：partial results 不进入趋势图；跳过付费 grader 的 run 与其他 run 不可比。模型、任务和配置变化要单独分组。
- **解释而非夸大因果**：对照和重复运行可以估计特定样本上的结果差异，但下游结果仍受模型、任务、工具和执行共同影响。仅凭相关性或一次 `Δ` 不能证明投影变化是唯一原因。

当前已读资料没有提供完整的 Context 投影质量指标集，也没有给出关键事实保留率、语义重复、顺序保真、摘要质量或人工评价规程的官方阈值。上述框架是可由公开观察字段支持的候选方法，不是已运行评价或量化保证。

## 技术方案系统分析

### 1. 实现定位与分层

文档事实只公开 harness、SDK、Session transcript、raw API body 和模型服务缓存等观察面，没有私有 Context 模块。调研上可区分接入与配置、持久事实、当次投影、Provider 请求和模型服务缓存，但这是分析分层，不是源码结构。

### 2. 端到端上下文流

1. 新 Session 或恢复操作确定历史起点、system prompt snapshot、模型和工具配置。
2. 启动阶段加载系统提示词、auto memory、环境信息、MCP 工具名、skill descriptions 和 CLAUDE.md 等。
3. 当前输入、历史消息和工具声明形成请求；缓存按 system/tool、project、conversation 的精确前缀尝试复用。
4. 模型响应产生文本或工具调用；Tools 在 Context 外执行，结果经内容转换、hook 或外化后作为后续消息回送。
5. 文件读取、path rules、hook 和 skill 等在事件发生时追加或转换模型可见内容，旧前缀不被默认 retroactively 改写。
6. 工具定义可延迟搜索或在连接后进入；排队输入在当前工具结束或下一 turn 生效。
7. 接近窗口或手动触发时，独立摘要请求生成压缩投影，随后按规则重建部分上下文；压缩本身也消耗模型请求和 token。
8. Raw request、transcript、OTel 和 `/context` 分别提供观察面，任何单一观察面都不自动等于完整事实或完整模型输入。

### 3. 状态与事实流

Session 持有可恢复历史，运行实例持有尚未落盘或排队的事件，Context 投影使用这些事实和配置形成请求，模型服务缓存只保存前缀复用能力。Hook 可同时留下原始遥测和修改后的模型结果；外化文件保存大内容而模型只看到引用。子代理有自己的 transcript 和窗口，普通子代理结果返回父代理，fork 则继承父历史。上述“持有者”按公开行为归纳，不指私有对象所有权。

### 4. 关键策略及归属

压缩触发和摘要属于 harness/模型协同，工具执行属于 Tools，历史保存属于 Session，模型 fallback 和窗口约束属于模型配置，缓存位于模型 serving infrastructure。Hook 和 SDK options 把部分注入、可见性和结果转换策略交给宿主。精确重试投影、内部 revision、取消快照和迟到结果策略没有公开证据。

### 5. 方案怎样解决问题

完整历史重发避免依赖模型请求之间的隐藏记忆；快照和前缀缓存提供恢复与复用边界；压缩、工具搜索、子代理和外化控制窗口占用；raw body 和加载事件让宿主核对模型可见性。相应代价是持久事实与投影分叉、缓存失效、摘要损失、多个观察面不一致，以及动态配置生效时点复杂化。

### 6. 代价、替代路径与边界

全量预载工具让声明稳定但占用预算，tool search 降低声明占用却引入搜索和压缩后重载；稳定 system prompt 有利于缓存和恢复，运行中重建则能反映新配置但破坏复用；子代理隔离减少主历史污染，也要求显式交接；外化保留回读可能，却不保证模型会读取。官方文章的外部 progress/git 方案是另一种跨窗口事实交接路径，但其效果来自特定实验，不能替代通用 Context 契约。

## 推断与假设

- “持久事实—模型可见投影—Provider 请求—SDK 消息流”的四层划分是调研推断，用于避免观察面混同，不是官方模块图。
- “每次转换都应记录原事实、替代物、回读条件和失败”是本质推导，官方只分别公开了若干机制。
- 问题七的多数候选指标和分组是调研推断；plugin eval 的聚合方法、OTel 字段和 `/context` 是文档事实。
- 没有采用“重试复用完全相同请求”“后加载指令必然优先”“cache hit 等于上下文质量高”“摘要保留全部关键事实”等假设，因为证据不足或与文档警示冲突。

## 失败、差异与限制

1. **私有实现缺口**：没有源码、内部模块、revision、锁、状态机和完整优先级证据。
2. **动态版本缺口**：文档无固定 commit；页面数值、字段和模型行为可能变化，非英文目录未筛查。
3. **运行验证缺口**：未执行 raw request、压缩、缓存、性能、tool search、fallback 或 eval，文档数值和效果均未独立验证。
4. **失败路径缺口**：重试是否字节级复用、取消时快照、迟到工具结果、请求中途声明变化和完整 Provider 转换未回答。
5. **冲突与信任缺口**：文档明确冲突可能任意选择，没有完整指令优先级、不可信输出隔离或敏感字段通用策略。
6. **评价缺口**：没有官方投影质量专用指标全集、关键损失阈值、人工评价规程或投影因果效果实验；plugin eval 只能提供通用方法。
7. **计量缺口**：OTel 没有覆盖完整 Context 组装耗时的专用指标，pre/post compaction tokens 是近似值，主/子代理和 cache 类型需正确归集。
8. **选读边界**：hooks、custom tools、MCP、sub-agents、model-config、costs、plugin-evals 和 monitoring-usage 是定向阅读；被排除页面的未读内容不能当作已覆盖。
9. **文章外推限制**：长时运行文章针对全栈 web app，Agent SDK 文章是经验建议；均未在本案例复现。

## 范围变化与停止

目录筛查新增了 context-window、prompt-caching、tool-search、plugin-evals、monitoring-usage、checkpointing 等直接相关页面，均属于原计划允许的官方文档。补读两篇已登记官方文章用于长任务失效和评价方法，也属于已允许的 `official_article`。没有新增来源、资料类别或研究问题。

停止时已完成英文目录筛查、直接相关候选处置、七个问题的公开证据整理和缺口登记。继续阅读配置全集或重复产品页面不会补足私有实现和投影质量评价缺口；这些缺口需要另行确认运行取证或新来源，因此保留缺口停止，不声明整个来源完成覆盖。

## 汇入专题的结论

- 将 Session 事实、Context 投影、Provider 请求和 SDK 事件流分开建模，禁止用任一观察面替代其余三者。
- 将来源加载、顺序、role、工具声明和结果转换纳入可检查投影，而不是只比较文本总长度。
- 把压缩、截断、外化、路径引用、媒体丢弃、工具延迟加载和子代理交接列为不同损失机制，分别记录回读和失败语义。
- 为 system prompt、工具集合、排队输入、hook、模型 fallback 和恢复定义明确生效时点；重试和迟到结果保留未决问题。
- 预算、缓存、质量和下游结果分层评价，静态检查优先，人工/模型 rubric 与下游对照分别报告，不用总分掩盖关键损失。
- 长历史场景同时考虑摘要投影和外部事实交接，但不得从单篇文章或单一实现直接选定本项目算法。
- 将冲突指令优先级、不可信内容、敏感字段、完整重试一致性和投影专用评价阈值列为后续综合的显式未决项。
