# Claude Code：Agent Loop 来源核验

## 基本信息

- source_id：claude-code
- 项目名称：Claude Code
- 仓库地址：[anthropics/claude-code](https://github.com/anthropics/claude-code)
- 许可证：仓库声明 `All rights reserved`，使用受 Anthropic Commercial Terms of Service 约束；未声明标准开源许可证，见 [`LICENSE.md`](https://github.com/anthropics/claude-code/blob/310ef75bcc816862fb61543c309ac7a5ebdb15eb/LICENSE.md)
- commit SHA：`310ef75bcc816862fb61543c309ac7a5ebdb15eb`
- 调研日期：2026-12-04 至 2026-12-05
- 关联 Topic 与研究计划：[`AGENT-001`](../../../topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/00-research-plan.md)
- 状态：已完成（源码适用性核验和官方资料补充筛查均已完成，仍未取得 Loop 源码实现证据）

## 研究问题与范围

本来源原计划用于核对 Claude Code 的 Agent Loop 概念、领域模型和控制流程。源码取证只确认官方公开仓库中是否存在可直接阅读的 Loop 实现；补充取证只阅读与 Loop、工具控制、停止取消和会话继续直接相关的官方文章与文档，不研究完整产品、插件生态或接入端内部设计。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [`README.md`](https://github.com/anthropics/claude-code/blob/310ef75bcc816862fb61543c309ac7a5ebdb15eb/README.md) | 仓库定位和发布入口 | 文档事实 | 用于确认官方仓库，不支持 Loop 实现结论 |
| [`LICENSE.md`](https://github.com/anthropics/claude-code/blob/310ef75bcc816862fb61543c309ac7a5ebdb15eb/LICENSE.md) | 全文 | 文档事实 | 仓库保留所有权利，适用商业服务条款 |
| [`CLAUDE.md`](https://github.com/anthropics/claude-code/blob/310ef75bcc816862fb61543c309ac7a5ebdb15eb/CLAUDE.md) | 仓库维护说明 | 文档事实 | 内容是 GitHub Actions 安全维护说明，不是 Loop 架构说明 |
| [`mods/README.md`](https://github.com/anthropics/claude-code/blob/310ef75bcc816862fb61543c309ac7a5ebdb15eb/mods/README.md) | 全文 | 文档事实 | mods 是挂在引擎事件上的插件；七个内置 mods 的该目录是随二进制构建的插件源码 |
| [固定提交的 recursive Git tree](https://api.github.com/repos/anthropics/claude-code/git/trees/310ef75bcc816862fb61543c309ac7a5ebdb15eb?recursive=1) | 完整路径清单，API 返回 `truncated: false` | 文档事实 | 路径核对未找到核心 Agent Loop 实现或对应工程清单 |

还核对了固定提交下的 `mods/`、`mods/types/`、`mods/agents-md/`、`examples/`、`plugins/` 和 `Script/` 目录清单。源码核验阶段未阅读该提交中的产品文档、示例实现、各 mod 的实现和测试正文，也未展开生成声明 `mods/types/claude-code.d.ts`；这些材料不能替代核心 Loop 实现。

## 来源核验结果

该提交公开了七个内置 mods 的 TypeScript 插件源码、测试和生成声明。官方说明将 mod 定义为通过 `register(on, options)` 挂在引擎事件上的插件，而不是引擎本体（[`mods/README.md` 第 1–20 行](https://github.com/anthropics/claude-code/blob/310ef75bcc816862fb61543c309ac7a5ebdb15eb/mods/README.md#L1-L20)）。

完整路径清单中未找到核心 Agent Loop 实现入口，也未找到 `package.json`、`Cargo.toml`、`pyproject.toml` 或 `go.mod` 等核心工程清单。声明文件公开不等于实现公开。基于这些事实，本来源不能支持 Claude Code Agent Loop 的源码结论。

这是固定提交上的公开范围结论，不表示 Claude Code 没有 Agent Loop，也不表示未来版本不会公开相关实现。

## 源码停止原因

按照研究计划的停止条件，源码取证在未发现适用公开实现后停止，不使用非官方镜像、逆向、产品行为推测或 mods 的 hook 模型代替核心 Loop。

## 官方文章与文档补充

### 补充取证范围与目录筛查

2026-12-04 的首轮阅读只选取了两篇文章，没有对官方文章和文档做完整目录筛查。2026-12-05，用户确认实施补充筛查。本次先通过官方站内检索登记候选，再读取英文官方文档索引，检查是否遗漏与 Loop 直接相关的页面。索引只用于发现资料，行为结论均来自逐份阅读的正文，不采用搜索摘要作为证据。

目录筛查补入 Agent SDK 的 Loop、运行中输入、会话和人工审批四页，并补入现行最佳实践文档。它们都属于已确认的“基本 Loop 与职责边界、工具和控制交界、停止与取消、会话继续与恢复”范围，没有新增来源类别。2025 年的最佳实践文章声明已停止维护，因此只保留历史阅读记录，当前行为改以现行文档为准。

动态官方文档没有可供本次核验的固定 commit，下表记录 2026-12-05 的实际读取日期和 URL。页面中提到的最低产品版本只用于限定该条行为，不代表本次运行过这些版本。

### 实际阅读记录

| 官方资料 | 文章日期或读取日期 | 实际阅读范围 | 采用结论与限制 |
| --- | --- | --- | --- |
| [How Claude Code works](https://code.claude.com/docs/en/how-claude-code-works) | 2026-12-05 | `The agentic loop`、`Work with sessions`、上下文、`Interrupt and steer` | 三阶段反馈 Loop、模型/工具/harness 分工、工具结果反馈、JSONL 会话、resume/fork、Esc 与排队输入、压缩 thrashing 有界停止；均为公开产品行为 |
| [Building agents with the Claude Agent SDK](https://www.anthropic.com/engineering/building-agents-with-the-claude-agent-sdk) | 2025-09-29 | `Giving Claude a computer`、`Building your agent loop`、三类验证、`Testing and improving your agent` | gather context → take action → verify work → repeat，以及规则、视觉和 LLM judge 的反馈方式与取舍；是官方设计指导，不是源码证明 |
| [Claude Code: Best practices for agentic coding](https://www.anthropic.com/research/claude-code-best-practices) | 2025-04-18 | 工具许可、验证工作流、运行中纠正、headless 段落及页面维护声明 | 页面明确声明不再维护并指向现行文档；只作历史使用建议，不用来证明当前产品行为 |
| [Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview) | 2026-12-05 | 产品形态比较、`Capabilities`、`Next steps` | 官方称 SDK 提供 Claude Code 的工具、Loop 和上下文管理，SDK 运行 Claude Code 二进制；该归属陈述未由公开源码独立验证 |
| [How the agent loop works](https://code.claude.com/docs/en/agent-sdk/agent-loop) | 2026-12-05 | Loop、Turn 与消息、工具执行、并行、限制、上下文、会话、结果和 hooks 全部相关正文 | 公开消息流、Turn 定义、无工具调用时结束、结果类型、工具并行条件、预算和拒绝回送；是最直接的公开 Loop 交界证据，仍非私有实现源码 |
| [Send messages to a running agent](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode) | 2026-12-05 | 单次与流式输入、连续消息、响应读取、`Interrupt Claude's response` | 工具结束后的输入生效边界、每响应结果、interrupt 后保留未读消息及会话可继续 |
| [Work with sessions](https://code.claude.com/docs/en/agent-sdk/sessions) | 2026-12-05 | 会话选择、continue/resume/fork、ID 获取、按 ID 恢复、fork、跨主机恢复 | 会话事实范围、同 ID 追加与新 ID 分支、本地文件和外部存储交界；明确会话不等于文件系统快照 |
| [Handle approvals and user input](https://code.claude.com/docs/en/agent-sdk/user-input) | 2026-12-05 | 输入请求检测、工具审批、响应类型、限制、其他输入方式 | 审批回调暂停执行，allow/deny 可回送，拒绝原因可供模型调整；长时间等待可经 defer 转入持久会话 |
| [Best practices for Claude Code](https://code.claude.com/docs/en/best-practices) | 2026-12-05 | `Give Claude a check to run`、`Enforce the check with a Stop hook`、`Steer the session`、无人值守检查清单 | 可验证结果反馈、Stop hook 阻止结束及八次连续阻断上限、Esc 纠正和无人值守限制；属于现行公开使用与控制指导 |
| [Hooks reference](https://code.claude.com/docs/en/hooks) | 2026-12-05 | 生命周期、退出码与决策、UserPromptSubmit、Pre/PostToolUse、工具失败、Stop/StopFailure、SessionEnd、异步 hooks | 工具前后、批次结算、停止和失败的公开事件交界，以及 defer、阻断、反馈、超时和异步限制；不展开其余产品事件 |
| [Run Claude Code programmatically](https://code.claude.com/docs/en/headless) | 2026-12-05 | 退出时后台工作、SIGTERM、API retry 事件、继续会话 | 进程退出与 Turn 结束不同、强制终止的结算边界、公开重试观察字段和继续入口 |
| [CLI reference](https://code.claude.com/docs/en/cli-reference) | 2026-12-05 | continue、resume、fork、session-id、max-turns、max-budget、输入输出与权限相关参数 | 只用于核对公开控制参数及其限定，不展开完整 CLI |
| [Manage sessions](https://code.claude.com/docs/en/sessions) | 2026-12-05 | 恢复入口、恢复内容、需重传配置、派生、并发写入、脚本访问和存储位置 | 持续保存、压缩后恢复内容、后台工作不自动恢复、同会话多写者可能丢消息等重要边界 |
| [Permissions](https://code.claude.com/docs/en/permissions) | 2026-12-05 | 权限系统、规则顺序、权限模式、hooks 交界与优先级 | allow/ask/deny 由 harness 执行，拒绝与反馈进入后续模型过程；不研究完整权限策略和沙箱 |

英文官方文档索引还列出错误参考、交互模式、检查点、SDK 存储和流式输出等页面。本次登记页面已经覆盖当前补充问题，继续展开这些页面只会增加接入端、存储或产品细节，因此按停止条件不再扩展。索引中其余发布、插件、Skills、MCP、多 Agent、定价和工具生态页面均未采用。

### 公开 Loop 与控制流

以下流程是对官方公开接口和产品行为的重组，不是从私有源码还原的状态机。官方将模型定义为推理者、工具定义为行动能力，将 Claude Code 称为管理工具与模型上下文的 agentic harness。概念层的三阶段是 gather context、take action、verify results；SDK 文档进一步给出可观察的消息闭环：

```text
用户输入 + system prompt + 工具声明 + 会话历史
  → 模型评估并产生文本、一个或多个工具调用，或二者兼有
  → SDK 发布 AssistantMessage
  → 工具调用经过 hooks 与权限交界后执行
  → SDK 收集工具结果并发布 UserMessage，结果反馈给模型
  → 模型根据新事实再次评估
  → 响应不再包含工具调用：发布最终 AssistantMessage
  → 发布带成功或限制/失败子类型的 ResultMessage
```

SDK 文档把一个 Turn 定义为一次模型输出及可能的工具执行和结果反馈；Turn 连续推进，直到模型给出无工具调用的响应。`max_turns` 的计数包括每个含工具调用的 Turn 和最后一次纯文本响应。这个公开 Turn 含义不能与其他源码项目的 Turn、Step 直接等同。

公开消息包括 `SystemMessage`、`AssistantMessage`、`UserMessage`、可选 `StreamEvent` 和 `ResultMessage`。`ResultMessage` 标志一次 Loop 结果，但少量系统事件仍可能在其后到达，所以“取得结果”和“整个消息流结束”不是同一观察语义。结果子类型公开为 `success`、`error_max_turns`、`error_max_budget_usd`、`error_during_execution` 和 `error_max_structured_output_retries`；`stop_reason` 另可表达 `end_turn`、`max_tokens` 和 `refusal` 等模型停止原因。

Turn 和预算限制都会产生明确结果。预算在模型响应返回后按实际用量检查，因此达到上限的响应仍会完成，费用可能越过上限。排队输入在达到 max-turns 后留给新 Turn，新 Turn 重新计算次数，但预算继续累计。这些是当前文档公开的策略，不是跨项目通用算法。

正常停止还可被控制交界改变：`Stop` hook 能把原因反馈给模型并要求继续，连续八次由 Stop hook 续跑且中间没有工具调用后，下一次阻断会被覆盖并结束 Turn。用户中断不触发 `Stop`，API 错误改触发 `StopFailure`。`Stop` 输入另含后台任务和计划唤醒信息，文档明确用它们区分“会话完成”和“暂停等待后台工作”。

2025-09-29 的 Agent SDK 文章把验证阶段具体化为规则及失败原因、截图或渲染结果、LLM as a judge 三类反馈，并指出最后一种通常不够稳健且有延迟代价。现行最佳实践文档强调模型说“完成”不等于工作已验证，可把测试、构建、lint、截图或 Stop hook 的结果重新送入 Loop。这些材料支持“验证结果应成为后续反馈”的需求原则，不要求最小 Loop 内置某一种评测器。

### 工具与权限交界

官方文档公开了以下工具执行与控制事实：

- 同一模型响应中的多个工具调用可按工具性质并发或顺序执行。只读工具可并发，修改状态的工具顺序执行；自定义工具默认顺序执行，可通过 `readOnlyHint` 声明只读。该策略属于 Claude Code，不是所有 Loop 的统一答案。
- `PreToolUse` 可返回 allow、deny、ask 或 defer，并可修改输入；deny 会阻止执行并把原因提供给模型。`PostToolUse` 可补充或替换模型看到的工具输出，但工具副作用已经发生，不能由事后改写撤销。
- `PostToolBatch` 在一批并行工具全部结算后、下一模型请求前触发，公开了“结果结算是续跑屏障”的控制交界。
- 未知工具、参数 schema 或工具特定校验失败在执行前形成 `tool_use_error`，不触发 `PreToolUse` 或 `PostToolUseFailure`。权限拒绝经过 `PreToolUse`，但不触发 `PostToolUseFailure`。已经开始执行的工具抛出错误或 MCP 返回错误时才触发 `PostToolUseFailure`。取消运行中工具也不触发该事件，而是由工具结果携带中断信息。
- 权限规则由 Claude Code 而不是模型执行。交互式拒绝可附原因并继续；在主会话中不带评论的“No”会停止当前 Turn。SDK 的 deny 响应则把消息提供给模型，模型可调整方法。两种入口的终态策略不能混写。
- `StopFailure` 公开 `rate_limit`、`authentication_failed`、`invalid_request`、`model_not_found`、`server_error`、`max_output_tokens` 等错误类别，但其 hook 没有决策控制。程序化输出另有 `system/api_retry` 事件，包含 attempt、max_retries、retry_delay_ms、HTTP 状态和错误类别。文档没有公开完整重试算法或证明这些类别与八类通用错误一一对应。

hooks 本身也有生效边界：同步 hook 默认阻塞其控制点，异步 hook 不能再阻断已经发生的动作，结果通常到下一 Turn 才交付；hook 失败或超时默认不一定阻断工具，必须显式配置失败时阻断才能作为强制策略。这些是扩展机制的失败语义，不应被误认为核心 Loop 的统一异常处理。

### 输入、中断与退出

运行中输入和中断在 CLI 与 SDK 中有明确的公开行为：

- 不停止当前工作时提交的纠正消息会排队。若工具仍在执行，消息在工具结束后进入同一 Turn，并影响下一步；若当前 Turn 已先结束，则为它启动新 Turn。达到 max-turns 时仍未读取的消息继续排队。
- CLI 的 Esc 停止当前工作并取消正在运行的工具，随后等待下一条指令。SDK 的 `interrupt()` 让当前响应以 `error_during_execution` 结束；中断前已发送但模型尚未读取的消息仍会在该响应结束后到达，会话可继续接收新输入。
- 对 `claude -p` 发送 SIGTERM 会以 143 退出，当前未完成 Turn 不记录结果；运行中的 Bash 进程树被终止，只运行 `SessionEnd` hooks，不再发起新模型请求或工具调用。默认恢复时保留中断现场，由下一提示驱动；另有显式配置可尝试继续被中断的 Turn。SIGTERM 不同于协作式 `interrupt()`，不能把二者合并成同一种取消保证。
- 非交互进程在模型 Turn 结束后还可能等待后台工作，因此“模型已给出结果”“进程已退出”和“后台工作已清理”是不同状态。后台等待也有默认上限和输出关闭、预算达到等提前结束条件。

这些材料直接补充了 F10 和 F17 所需的文档证据，但只说明公开行为。文档没有给出私有任务状态机、取消竞态的完整协议、事件队列容量或慢消费者背压算法。

### 会话事实与恢复边界

官方文档将会话描述为持续写入本地 JSONL 的对话事实，包含用户输入、模型响应、工具调用和工具结果。`resume` 与 `continue` 在同一 session ID 上追加，fork 复制历史并使用新 ID，原会话保持不变。会话持久化不等于文件系统快照，fork 也不会隔离后续文件修改。

Hooks 文档说明 transcript 异步写入，可能落后于内存对话。Stop 触发时，当前 Turn 的最终助手消息可能尚未写入；需要这段文本的 hook 应读取 Stop 输入的 `last_assistant_message`，而不是直接读取 transcript。持续保存因此不等于生命周期事件发生时持久事实已经同步完成。

恢复不是简单地把所有运行状态重新启动：

- 压缩过的会话恢复时使用最近摘要、未被摘要覆盖的消息和之后的新消息，不重新加载已被摘要替代的全部消息。
- 上一进程结束后，后台子 Agent、Bash 或 workflow 只留下“未完成”记录，不自动恢复执行，也不会仅凭这些记录启动新 Turn；模型在下一次用户输入时读取它们。
- 两个终端或两个非交互运行同时写同一 session ID 时，之后恢复可能缺少其中一路消息。官方建议需要保留两路对话时分别 fork，因此不能把 resume 当成并发执行所有权协议。
- `PreToolUse` 的 defer 在非交互且单个工具调用的限定条件下，可不执行工具而结束 Turn，把 pending 调用留在 transcript。调用方取得 `deferred_tool_use` 后收集答案，再以相同 session ID 恢复，让同一调用重新经过 PreToolUse 并以 allow/deny 结算。恢复时工具不可用还有单独的 `tool_deferred_unavailable` 结果与处理路径。
- 会话文件默认在本机。跨主机恢复需要外部存储镜像或移动 transcript；官方也建议把应用真正需要的结果、决定和 diff 另存为应用状态，而不是把 transcript 当成唯一恢复依据。

这些事实证明 Claude Code 公开了会话继续和一种持久化的延迟工具交界，支持区分对话历史、待结算调用、后续输入与后台执行状态。它们不能证明崩溃窗口中的原子写入、跨进程唯一执行所有权、未知副作用的安全重放或恰好一次执行。

### 公开方案的证据边界

补充资料使 Claude Code 从概念性文章证据扩展为较完整的公开行为与 SDK 交界证据，但仍不进入四个源码实现的实现层比较。官方“SDK 使用同一 Loop”的陈述可以记录为文档事实，不能替代对实际类、函数和状态迁移的源码核验。

本次没有运行 Claude Code、Agent SDK、hooks 或任何示例，也没有调用模型。所有“会触发”“会恢复”“会取消”的表述均为官方文档对当前产品行为的陈述，不是本机运行事实。动态页面之后可能变化，引用时应保留上述读取日期。

### 首轮文章阅读

2026-12-04，用户允许尝试通过官方博客获取信息。以下两篇文章只提供概念、架构背景和需求原则的文档事实，不揭示 Claude Code 核心 Loop 的实现。

| 文章 | 日期 | 实际阅读范围 |
| --- | --- | --- |
| [Building effective agents](https://www.anthropic.com/research/building-effective-agents) | 2024-12-19 | `What are agents?`、`When (and when not) to use agents`、`When and how to use frameworks`、`Agents`、`Summary`、`Appendix 1: Coding agents` |
| [Effective harnesses for long-running agents](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents) | 2025-11-26 | `The long-running agent problem`、`Incremental progress`、`Testing`、`Getting up to speed`、`Agent failure modes and solutions`、`Future work` 及脚注 |

旧 `/engineering/` 链接会跳转到上述 `/research/` 地址。未继续阅读文章链接的产品文档、quickstart、cookbook 或其他仓库。

### Agent 与 Workflow 的概念边界

`Building effective agents` 的 [`What are agents?`](https://www.anthropic.com/research/building-effective-agents#what-are-agents) 将 Workflow 定义为通过预定义代码路径编排 LLM 和工具的系统，将 Agent 定义为 LLM 动态指导自身过程和工具使用、控制任务完成方式的系统。这支持以“模型是否动态决定执行过程”区分 Agent 与固定路径 Workflow，但文章没有定义 Runner、Runtime 或公共接口。

### 基本 Loop 与停止条件

同文 [`Agents`](https://www.anthropic.com/research/building-effective-agents#agents) 将 Agents 概括为“LLMs using tools based on environmental feedback in a loop”。文章描述的基本过程是：

1. 从用户命令或交互开始；
2. 模型规划并行动，工具或代码执行产生环境反馈；
3. 模型根据每步的 ground truth 评估进度并继续；
4. 完成或达到停止条件时终止，也可在 checkpoint 或阻塞处暂停等待人工反馈。

文章把最大迭代次数列为常见的控制性停止条件。它没有定义 pause/resume 协议、事件或状态机，也没有证明规划、记忆必须成为最小 Loop 的独立模块。

### 可观察性、测试与监督

同文 `When and how to use frameworks` 警告过多抽象会遮蔽底层提示词和响应，增加调试难度；`Summary` 建议保持简单、显式展示规划步骤，并通过工具文档和测试完善 agent-computer interface。`Agents` 指出自主性会提高成本并可能累积错误，建议在沙箱中充分测试并设置适当的安全限制（guardrails）。

这些文章支持可解释性、底层提示和响应的可调试性、隔离测试与人工监督等需求方向，但没有给出追踪事件、Mock 契约或测试架构。可观察性要求不等于公开私有推理内容。

### 长时运行与完成判定

`Effective harnesses for long-running agents` 记录了特定 full-stack coding harness 实验：只依赖 compaction 仍会出现一次尝试过多工作、留下不明状态，以及后续 agent 过早宣布完成等失败。文章建议每个 session 取得增量进展，在边界留下清晰产物和可继续工作的状态，并通过实际测试避免只凭模型自述判定完成。

这些是特定实验的文档事实，不是核心 Loop 算法。`initializer agent` 与 `coding agent` 只是初始用户提示不同，system prompt、工具集合和整体 harness 相同，不能据此提炼核心领域模型。文章也说明这些做法能否推广到其他领域仍是开放问题。

## 候选需求：调研推断

以下为首轮文章形成的候选需求。补充文档提供的具体公开行为已在上方分项说明，并在综合文档的对应需求依据中引用；产品参数和扩展机制不直接提升为通用需求。

| 初步分类 | 候选需求 | 文档依据与限定 |
| --- | --- | --- |
| 最小必需候选 | 支持“模型行动—工具或环境执行—结果反馈—模型再评估”的迭代闭环，而不是只封装一次模型调用。 | `Building effective agents` 的 Loop 定义和每步 ground truth 要求。 |
| 最小必需候选 | 工具或代码执行结果可供后续迭代判断进度，并能表达正常完成和停止。 | 基本 Loop 与完成终止描述。 |
| 最小必需候选 | 计划、提示、响应和推进过程具有足够的可观察性与可调试性，不被不必要的抽象遮蔽。 | 框架调试警告和 transparency 原则；具体事件机制未公开。 |
| 最小必需候选 | 可在隔离环境中充分测试，并对自主执行配置与风险相称的 guardrails。 | 沙箱测试与 guardrails 建议；具体机制另案研究。 |
| 条件可选 | 除正常完成外，可配置最大迭代次数等控制性停止条件。 | 文章称常见，不证明所有实现统一必需。 |
| 条件可选 | 在需要人工判断或遇到阻塞时，可暂停并在获得反馈后继续。 | checkpoints/blockers 描述；协议未公开。 |
| 条件可选 | 对可自动验证的任务，把验证结果反馈给后续迭代，避免只凭模型自述判定完成。 | Coding agents 与长时 harness 的测试失败记录。 |
| 条件可选 | 对跨 Context/Session 的长时运行，恢复明确工作状态并在运行边界留下足够进度事实。 | 特定长时实验；不意味着最小 Loop 必须实现持久化或 compaction。 |
| 非功能观察项 | 评估自主性带来的延迟、成本和错误累积，以实际结果决定是否增加复杂度。 | 文章没有给出指标阈值。 |

双角色提示结构、`claude-progress.txt`、JSON feature list、git commit、每次只做一个 feature、浏览器自动化和多 Agent 架构均属于特定 harness 做法，不提炼为通用 Loop 需求。

## 仍未回答的实现问题

即使加入官方文章和动态文档，以下问题仍没有 Claude Code 实现层答案：

- 实际 Loop 入口、算法、领域类型，以及 Turn/Step/Run 的定义、持有者和生命周期；
- 输入输出契约、状态机、模型响应解析、工具分发、异常回送和并行调用语义；
- 失败、重试、取消、超时、资源清理、恢复、并发和重入行为；
- 流式事件类型、顺序、背压、进度查询及 Runtime/接入端边界；
- Session 事实模型、Context 投影和 compaction 内部机制及 Loop 调用契约；
- 确定性 Mock、故障注入、契约测试和事件追踪的实现方式；
- 模型服务提供方无关性、契约兼容性、扩展成本、安全责任边界及量化性能指标。

因此，本来源形成概念、公开产品行为与 SDK 控制交界证据，不形成 Claude Code Loop 的源码事实。

## 运行验证与范围限制

未克隆完整仓库，未运行第三方代码、构建、脚本、Claude Code、Agent SDK 或 hooks，未安装工具，未调用模型。源码核验使用固定提交的 GitHub API、仓库正文和完整路径清单；主要结论已复核 commit、许可证、mods 说明和完整树。官方文章的关键定义、停止条件、测试建议和长时实验限制已按原文复核；补充文档的 Loop、工具、权限、输入、取消、结果和会话边界已按 2026-12-05 读取的正文复核。动态文档结论不是固定 commit 的源码事实，也不是本机运行事实。
