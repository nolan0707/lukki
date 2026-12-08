# Claude Code：Agent Session 官方资料案例

## 基本信息

- 项目名称：Claude Code / Claude Agent SDK
- 仓库地址：本次没有取得公开的 Session 私有实现仓库；资料入口为 [Claude Code 官方文档](https://code.claude.com/docs/llms.txt)
- 许可证：不适用于本次官方文档阅读；未据此推断实现代码的许可证
- commit SHA：不适用。官方文档是动态页面，不能当作固定 commit 的源码事实
- 调研日期：2026-12-06
- 关联 Topic 与研究计划：[AGENT-002：Agent Session 需求调研](../../../topics/AGENT-002-SESSION-REQUIREMENTS/00-research-plan.md)
- source_id：`claude-code`
- 状态：已完成（仅表示本案例已完成已确认官方公开资料范围的筛查、阅读和记录，不代替 Topic 权威状态）

## 研究问题与范围

本案例回答研究计划中的三个问题：Session 的公开概念、边界及相邻概念；创建、追加输入、继续、恢复、分支、结束、持久化与并发访问；以及这些行为能为后续功能和非功能需求提供哪些证据。

允许使用的资料只有 Claude Code 与 Claude Agent SDK 官方文档、官方文章。本次先筛查官方英文目录，再阅读与 Session 直接相关的正文。目录筛查新发现的直接相关页面属于原计划已确认资料类别内的覆盖补全，均已登记，不代表新增来源或资料类别。

非目标是完整产品、权限系统、Agent Loop、Context、Tools、Runtime、部署拓扑和私有实现研究。本文只保留这些领域与 Session 的交界。例如，Loop 只用于说明 Turn 与结果事件，文件 checkpoint 只用于说明它不是会话历史，远程接入只用于说明运行实例与持久事实的区别。

既有 `claude-code` README 属于 AGENT-001 的 Loop 调研，只用作定位线索。本案例重新读取了所采用页面，不沿用其中的阅读范围或把 Loop 结论直接转换成 Session 事实。

## 来源与永久链接

本次证据均来自 2026-12-06 实际读取的官方动态正文，没有固定版本永久链接或 commit SHA。普通采用页面当时未标注停止维护；`Channels` 与 `agent view` 标为 research preview，其接口和行为可能变化；TypeScript SDK V2 Session API 已在 Agent SDK 0.3.142 移除，只用于登记历史差异，不作为当前行为证据。

动态文档只能支持“读取当日官方公开描述”，不能证明私有类、函数、锁、事务或状态机实现，也不是本机运行结果。下文的“文档事实”均受此限制。

## 资料发现与覆盖记录

- 覆盖方式：官方目录筛查，加直接相关正文的定向选读。
- 官方目录及读取日期：[Documentation Index](https://code.claude.com/docs/llms.txt)，2026-12-06，完整读取目录条目。
- 固定版本目录或树清单：不适用，本次没有公开 Session 实现源码树。
- 目录不可用时的发现方法与覆盖限制：官方目录可取得，未使用搜索摘要替代正文。覆盖限于目录公开页面，未声称覆盖私有实现或未公开协议。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| [Manage sessions](https://code.claude.com/docs/en/sessions.md) | 1、2、3 | 采用 | Session、transcript、continue、resume、fork、持久化与多写者风险的主证据；全文 |
| [SDK: Work with sessions](https://code.claude.com/docs/en/agent-sdk/sessions.md) | 1、2、3 | 采用 | SDK 创建、续接、恢复、分支、ID 获取和跨主机限制；全文 |
| [SDK: Persist sessions to external storage](https://code.claude.com/docs/en/agent-sdk/session-storage.md) | 2、3 | 采用 | 目录筛查新增；`SessionStore`、顺序、重试、重复、丢失和 sidecar 并发；全文 |
| [How Claude Code works](https://code.claude.com/docs/en/how-claude-code-works.md) | 1、2 | 采用 | Session、Context、Turn 和 checkpoint 的交界；全文，正文只引用相关部分 |
| [SDK: Send messages to a running agent](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode.md) | 2、3 | 采用 | streaming input、排队输入、结果关联和中断；全文 |
| [Run Claude Code programmatically](https://code.claude.com/docs/en/headless.md) | 2、3 | 采用 | headless 续接、结果与进程退出、终止信号和中断现场；全文 |
| [CLI reference](https://code.claude.com/docs/en/cli-reference.md) | 2 | 采用 | Session 相关参数及组合入口；全文，正文只引用相关参数 |
| [Interactive mode](https://code.claude.com/docs/en/interactive-mode.md) | 1、2 | 采用 | 排队输入、`/clear`、`/btw` 和后台工作的反例；全文，正文只引用相关段落 |
| [Checkpointing](https://code.claude.com/docs/en/checkpointing.md) | 1、2 | 采用 | 文件恢复点、对话 rewind 与 fork 的边界；全文 |
| [Hooks reference](https://code.claude.com/docs/en/hooks.md) | 2、3 | 采用 | `SessionStart`、`SessionEnd`、`Stop`、关联 ID 与异步落盘；定向读取相关段落 |
| [Glossary](https://code.claude.com/docs/en/glossary.md) | 1 | 采用 | Session、Transcript、Turn、Context Window 等官方术语；定向读取术语条目 |
| [Hosting the Agent SDK](https://code.claude.com/docs/en/agent-sdk/hosting.md) | 2、3 | 采用 | 一活跃 Session 一子进程、持久化与跨进程部署边界；全文 |
| [Remote Control](https://code.claude.com/docs/en/remote-control.md) | 1、2 | 采用 | 同一本地运行会话的远程视图、接管和 fork 条件；全文 |
| [Use Claude Code in the cloud](https://code.claude.com/docs/en/claude-code-on-the-web.md) | 2、3 | 采用 | 云 Session、跨机输入、teleport 复制及恢复边界；全文 |
| [Message your other Claude Code sessions](https://code.claude.com/docs/en/cross-session-messaging.md) | 2、3 | 采用 | 跨 Session 文本输入的交付、held、refused 与容量边界；全文 |
| [Push events into a running session with channels](https://code.claude.com/docs/en/channels.md) | 2 | 采用但限定 | research preview；只采用“事件进入仍打开的 Session”这一交界，全文 |
| [TypeScript SDK reference](https://code.claude.com/docs/en/agent-sdk/typescript.md) | 1、2 | 采用 | 当前 `query()`、管理操作、fork 和 Options；定向读取相关 API |
| [Python SDK reference](https://code.claude.com/docs/en/agent-sdk/python.md) | 1、2 | 采用 | 当前 `query()`、`ClaudeSDKClient`、fork 和 Options；定向读取相关 API |
| [TypeScript SDK V2 session API (removed)](https://code.claude.com/docs/en/agent-sdk/typescript-v2-preview.md) | 1、2 | 排除出当前行为证据 | 页面明确 V2 已移除；只读取移除声明和历史接口，用于版本差异 |
| [SDK: Agent Loop](https://code.claude.com/docs/en/agent-sdk/agent-loop.md) | 1、2 | 采用但限定 | 只读取 Session、Turn、ResultMessage、compaction 和 crash 的交界，不展开 Loop |
| [agent view](https://code.claude.com/docs/en/agent-view.md) | 2、3 | 采用但限定 | 目录筛查新增；research preview；定向读取 attach、后台托管、重启、故障和限制 |
| Commands | 2 | 排除 | 与 sessions、interactive mode、CLI reference 中已采用的 Session 命令行为重复 |
| Context Window 专页 | 1、2 | 排除 | 本案例只需 compaction 与恢复投影的交界，已由 sessions、glossary 和 agent loop 覆盖 |
| Streaming output | 2 | 排除 | 输出渲染不直接回答 Session 输入、事实和恢复问题 |
| SDK user input、permissions 等权限资料 | 1—3 | 排除 | 权限系统是非目标；未用其推导 Session 需求 |
| SDK file checkpointing | 1、2 | 排除 | 文件快照不是 Session 事实；边界已由 checkpointing 和 SDK fork 参考覆盖 |
| Share sessions | 2 | 排除 | 分享与访问控制不是核心恢复机制 |
| Worktrees、agents、agent teams、projects、桌面和 IDE 产品资料 | 1—3 | 排除 | 完整并行产品或界面细节超出范围；agent view 仅保留运行实例交界 |
| Channels reference | 2、3 | 排除 | research preview 的协议细节不是核心 Session 需求；保留 channels 概览中的直接交界 |
| 环境变量、settings reference、errors、troubleshooting | 2、3 | 排除 | 作为参数或故障索引，不重复扩展；采用页面已记录直接相关行为 |
| AGENT-001 使用的通用 Agent / Loop 官方文章 | 1—3 | 排除 | 不是 Session 公开 API 的直接证据，避免无关扩展 |

没有新增来源、资料类别或研究问题，因此没有触发新的范围确认。排除表示不作为本案例证据，不表示这些页面没有产品价值。

## 术语与阅读约定

- **Session（会话）**：绑定当前或项目目录、拥有独立 Context Window 的已保存对话。一个 Session 可包含多个 Turn，并由稳定 session ID 关联后续追加和恢复。
- **Transcript（会话记录）**：Session 的存储记录。默认本地形式是 JSONL（逐行 JSON），记录消息、工具调用和结果等事实。它不是文件系统快照，JSONL entry 格式也不是稳定外部协议。
- **Turn（轮次）**：Session 内对输入的一次完整响应或工作推进。Turn 结束不等于进程退出，也不等于 Session 永久关闭。
- **Agent Loop**：Turn 内模型响应、工具调用和后续模型请求的推进机制。Loop 不是 Session 本身。
- **Context Window（上下文窗口）**：发送给模型的工作记忆。它是 Session 历史的一种使用投影，不等于完整 transcript。
- **Compaction（压缩）**：用摘要替代较早上下文的过程。压缩后恢复使用摘要、未被摘要覆盖的消息及之后的新消息，不等于向模型重放全部原始历史。
- **continue**：在当前目录选择最近 Session 并继续追加，不是创建新 ID。
- **resume**：按明确 ID、名称或 transcript 路径选择已有 Session 并继续追加；交互式无参数形式可打开选择器。
- **fork**：复制选定历史并生成新 session ID，原 Session 的 ID 和历史保持不变。fork 与 rewind、文件 checkpoint 不是同一机制。
- **ResultMessage**：一次响应或 Loop 结果的公开事件。它携带 session ID 等结果信息，但不单独证明进程已退出或所有后台工作已结束。
- **SessionStore**：SDK 提供的外部持久化镜像接口。它镜像 transcript entries，不替代子进程的本地写入，也不自动保存工作目录和文件 checkpoint。
- **运行实例**：当前推进 Session 的进程及其瞬时资源。它与可持久化的 Session 事实相关但不等价；终端 detach、远程视图和进程重启可能不改变会话 ID。

下文把来源直接陈述写为“文档事实”；跨页面组合出的模型、权衡或需求启示写为“调研推断”；无法从公开资料确认的内容列入证据缺口。

## 实际阅读记录

所有页面均于 2026-12-06 读取。表中的“全文”指该次取得的官方 Markdown 正文全文；“定向”只声明列明范围，不表示整页已覆盖。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| Documentation Index | 完整目录，441 行 | 文档事实 | 发现全部直接相关候选，登记新增和排除项 |
| Manage sessions | 全文，314 行 | 文档事实 | 本地 JSONL、选择规则、压缩恢复、配置与后台边界、多写者风险 |
| SDK: Work with sessions | 全文，414 行 | 文档事实 | SDK 生命周期、ID、自动持久化、fork、跨主机限制和 Session 操作 |
| SDK: Persist sessions to external storage | 全文，354 行 | 文档事实 | `SessionKey`、`SessionStore`、append/load、重试、去重、失败和并发 sidecar |
| How Claude Code works | 全文，233 行 | 文档事实 | 独立 Context、追加与 fork、checkpoint 区分、运行中输入 |
| SDK: Send messages to a running agent | 全文，326 行 | 文档事实 | streaming input、Turn 边界、ResultMessage、UUID 关联和 interrupt |
| Run Claude Code programmatically | 全文，441 行 | 文档事实 | headless 续接、SIGTERM、result 与进程退出、stream-json 终止边界 |
| CLI reference | 全文，190 行 | 文档事实 | Session 参数、UUID、禁用持久化和输出格式 |
| Interactive mode | 全文，882 行 | 文档事实 | 排队输入、`/clear`、侧问题不进入主历史、后台任务边界 |
| Checkpointing | 全文，111 行 | 文档事实 | 文件恢复点、conversation rewind 和 transcript 保留 |
| Hooks reference | 定向：common input 745–794；SessionStart 1285–1384；Stop 2938–3017；SessionEnd 3758–3841 | 文档事实 | ID 字段、启动来源、结束原因、异步 transcript 和后台等待 |
| Glossary | 定向：100–140、284–375 | 文档事实 | Session、Transcript、Turn、Context Window、Teleport 定义 |
| Hosting the Agent SDK | 全文，358 行 | 文档事实 | 子进程托管、每活跃 Session 一进程、容器与本地状态边界 |
| Remote Control | 全文，573 行 | 文档事实 | 本地执行、多设备视图、进程依赖、接管和远程 fork 条件 |
| Use Claude Code in the cloud | 全文，530 行 | 文档事实 | 云 Session、跨机排队输入、teleport 副本和后台恢复限制 |
| Cross-session messaging | 全文，353 行 | 文档事实 | 文本交付、活跃或 idle 接收、离线与队列边界 |
| Channels | 全文，373 行 | 文档事实 | research preview；只向仍打开的 Session 推送事件 |
| TypeScript SDK reference | 定向：20–119、278–497、540–629 | 文档事实 | 当前 `query()`、管理 API、`forkSession` 和 Session Options |
| Python SDK reference | 定向：260–497、500–689、805–919 | 文档事实 | 独立 `query()`、`ClaudeSDKClient`、fork 和 Session Options |
| TypeScript SDK V2 session API (removed) | 1–25，并核对移除声明和历史 API 标题 | 文档事实 | V2 于 0.3.142 移除；不采用为当前 API |
| SDK: Agent Loop | 定向核对 Loop、Turn、Session continuity、result、compaction、crash 相关段落 | 文档事实 | Turn/Session 交界、结果事件、普通错误后续接与 crash 区别 |
| agent view | 定向：203–313、420–492、731–870、908–945、1018–1032 | 文档事实 | attach、后台进程、重启持久事实、拒绝重复打开和 transcript 缺失 |

## 运行验证

未运行 Claude Code、Claude Agent SDK、第三方脚本、构建或测试，也未调用真实模型服务。研究计划不默认授权这些操作，本案例只需公开文档证据。未安装额外工具，未产生 API 费用。因此本文没有运行事实，示例代码也未执行。

## 对研究问题的回答

### 问题一：概念、能力边界与领域模型

官方公开模型把 Session 定义为绑定目录、有独立 Context Window 的已保存对话；Transcript 是其存储记录，Turn 是其中一次完整响应，Loop 是 Turn 内的推进机制，Context Window 是模型实际看到的工作记忆。Runtime 或 hosting 负责运行进程和资源，不是对话事实本身。Remote Control、cloud、agent view 等是产品层运行或接入方式，可以改变进程位置和观察入口，但不能据此把所有产品状态都并入核心 Session。

Session 管理对话事实及其连续性，不管理完整工作现场。文件修改、文件 checkpoint、后台 shell、monitor、动态 workflow、终端滚动内容和某些侧问题线程具有各自生命周期。尤其 `/btw` 的问答不进入主 conversation history，终端内该线程只保存在内存中，说明“产品中发生的交互”不必然是 Session 持久事实。

一次性运行和持续会话可以共用同一事实模型：SDK 每次 `query()` 可创建新 Session，持续会话通过同一 ID 续接。一次性任务不要求调用方显式管理 Session，并不表示底层没有 Session 或 transcript。这是文档事实与调研推断的组合，不是私有类结构证据。

### 问题二：事实与生命周期

创建时，SDK 或 CLI 建立新 session ID 和独立上下文。TypeScript 可从 init `SystemMessage` 或 `ResultMessage.session_id` 取得 ID，Python 对应字段位于消息数据中；调用方也可提供有效 UUID。连接或进程在初始化结果前失败时，可能没有 `ResultMessage`，调用方因此可能取不到 ID。

追加输入时，普通单次输入在响应后结束该次调用；之后通过 `continue` 或 `resume` 在同一 Session 上开始新的调用。streaming input 允许一个活跃 Session 接收多条输入：工具执行期间输入可在工具结束后生效，Turn 已结束时可启动新 Turn。若需要每条输入对应独立响应，调用方应等前一 `ResultMessage` 后再发送下一条。TypeScript 可用输入 `uuid` 与结果的 `user_message_uuids` 关联。

`continue` 与 `resume` 都保持 ID 并追加，差别在选择策略。`continue` 选择当前目录最近 Session；`resume` 由调用方明确选择。恢复使用消息、工具调用和结果等记录；发生 compaction 后，模型继续使用的是摘要和剩余消息投影，而不是完整原始上下文。部分启动配置需要在普通恢复时重新传入，后台 agent view 的托管路径另有配置保留规则，不能把其中一种推广到所有入口。

fork 从历史复制出独立 ID，可指定截止到某条消息 UUID。外部 store 文档还说明 fork 会重写 session ID 并 remap message UUID，不是字节级复制。fork 不包含原 Session 的文件 checkpoints，也不让两个分支之后自动同步。

结束至少有四种不同观察面：Turn 产生结果、进程退出、运行实例停止、Session 被清理或不可恢复。`ResultMessage` 后进程可能仍等待后台工作或输出事件；SIGTERM 可终止进程而不记录未完成 Turn 的 result；`/clear` 开始新 Session 但保留旧 Session；`SessionEnd` hook 不能阻止结束。transcript 还受保留期和清理影响，运行记录消失与“任务完成”不是同一状态。

持久化默认持续写入本地 JSONL。Hook 文档明确写入是异步的，Stop 时最后助手消息可能尚未落盘。可以关闭持久化，但之后不能恢复。跨进程恢复依赖已保存 transcript 和兼容的项目定位；跨主机恢复还需要移动 transcript 或使用 `SessionStore`。云 teleport 是另一路径：它复制云 Session 到本地，compaction 摘要替代早期消息，复制后的本地工作不会自动回写原云 Session。

并发方面，同一 session ID 的两个独立终端或两个 `claude -p` 共同写一个 transcript 没有安全追加保证，之后恢复可能缺少一路消息。运行中的 background session 在符合条件下通过 resume/attach 接入现有实例，重复打开会被拒绝；这与两个独立写者共同恢复不是同一场景。`SessionStore.append` 的并发还可能竞争 summary sidecar，适配器需要事务、CAS 或每会话锁串行化 read-fold-write，但这不是主 transcript 多写者安全性的证明。

### 问题三：功能与非功能需求的证据

官方案例支持后续综合讨论以下能力，但不替本项目作最终决定：

- 标识和选择：创建后公开稳定 ID；continue 与显式 resume 的选择语义分开；初始化失败时 ID 可能不可取得。
- 事实追加与恢复：同一 ID 的后续输入追加到同一历史；恢复构造模型可用投影，同时保留“完整记录”和“压缩后上下文”的区别。
- 分支：fork 产生新身份并隔离后续追加；只复制对话并不自动复制文件系统或运行中工作。
- 运行中输入：定义输入生效时点、输入与结果关联、interrupt 后未读输入如何处理，避免把排队示例误当作私有队列实现。
- 持久化与失败观察：写入顺序、异步落盘、镜像重试、重复交付和最终丢弃都需要可观察语义。外部 store 的 `mirror_error` 是一种公开失败通知，不是通用接口必须照搬的事件名。
- 并发所有权：同 ID 独立写者可能丢历史；接入现有运行实例与新建写者必须区分。sidecar 串行化不能代替主历史并发规则。
- 生命周期区分：Turn 完成、进程退出、后台工作完成、Session 可恢复和记录被清理应分别观察。
- 可移植性与保留：跨机恢复需要持久记录可取得且项目定位匹配；保留期、禁用持久化、cloud copy 和外部镜像具有不同边界。

这些是案例候选，不是 AGENT-002 已确认需求。正式需求还需要在专题综合中写明适用对象、触发条件、处理行为、可观察结果和边界，并与其他固定版本来源比较。

## 技术方案系统分析

### 1. 实现定位与分层

公开入口包括 CLI、SDK `query()`、Python `ClaudeSDKClient` 以及 headless 模式。SDK hosting 文档描述每次 `query()` 启动并监督 `claude` 子进程，通过 stdio 通信；一个活跃 Session 对应一个子进程。`ClaudeSDKClient` 是同一进程内自动维护 session ID 的有状态包装，独立 `query()` 则默认新建或按 Options 续接。TypeScript V2 的 `createSession/send/stream` 包装已移除，不能当成当前产品主路径。

公开资料由此显示三层交界：接入层负责选择新会话、continue、resume 或 fork；运行层推进 Turn 并产生消息和结果；持久层持续保存 transcript。这里的分层是调研推断，公开文档没有给出私有模块名或类图。

### 2. 端到端控制流

文档事实可组成以下公开控制流，但不揭示内部实现：

1. 调用方提供单次 prompt 或 streaming input，并选择新建、continue、resume、fork、持久化和外部 store 等选项。
2. 新会话建立独立 ID 和 Context；续接在子进程启动前加载已有记录，压缩恢复先形成摘要与剩余消息的上下文投影。
3. 运行实例推进 Turn，消息、工具调用和结果持续进入 transcript。运行中输入在当前工具结束后进入当前 Turn，或在 Turn 结束后启动新 Turn。
4. 一次响应以 `ResultMessage` 等结果事件向调用方报告，并携带 session ID。普通错误结果后 streaming session 可能继续；session crash 则会导致进程退出。
5. Turn 结束后，进程可能仍存活以等待输入、后台工作、远程接入或输出 drain。interrupt、SIGTERM、detach、supervisor 停止和 SessionEnd 各有不同语义。
6. 本地写入与可选外部镜像分开进行。进程或终端消失后，只要所需 transcript 仍在且满足定位条件，之后可再次 resume；记录被清理或持久化被关闭时则没有同样的恢复保证。

### 3. 状态与事实流

Session 的公开持久事实包括用户输入、助手消息、工具调用和工具结果，以及模型请求记录和元数据。session ID、项目目录或 `projectKey`、transcript 路径是关联这些事实的重要定位信息。SDK 管理 API 还公开标题、创建与修改时间、cwd、git branch、tag 等元数据，但这些字段不证明它们全部属于核心恢复必需事实。

每次模型请求使用 Context Window 投影，不直接等于完整 transcript。compaction 改变后续请求所见内容；`getSessionMessages` / `get_session_messages` 返回恢复时使用的压缩后消息链，若需原始完整记录则要读取 store 或 transcript。summarize 可以保留原始消息，conversation rewind 与下一 prompt 一起保存，进一步说明原始事实、当前投影和文件状态需要分别处理。

文件系统不由 Session 自动持久化。后台进程、工作目录产物、CLAUDE.md、文件 checkpoint、动态 workflow 和 monitor 也不会仅因 transcript 存在而恢复。官方建议应用把自己真正需要的结果、决定和 diff 另存为应用状态，不把 transcript 当成唯一恢复依据。

### 4. 关键策略及归属

- 选择策略：CLI 的最近会话选择、显式 ID/名称/路径选择和 SDK Options 属于接入层；不等于核心事实模型有三种历史。
- 恢复策略：普通 resume、运行实例 attach、cloud teleport、外部 store load 是不同路径，不能合并为同一种“加载全部历史”。
- 并发策略：官方对独立同 ID 写者给出丢失警告；background hosting 和 agent view 通过现有实例 attach 或拒绝重复打开减少冲突。`SessionStore` 只要求适配器处理自身 sidecar 竞争。
- 重试策略：外部 store 的 `append` 失败最多再试两次，总计三次；超时不重试，因为原调用可能已落库。重试可能重复交付，应按 `entry.uuid` 去重，没有 UUID 的 entry 仍保留。
- 失败策略：最终镜像失败发出 `{ type: "system", subtype: "mirror_error" }`，丢弃该批次并继续 query。对从 store 恢复、运行结束删除本地副本的运行，丢弃批次可能没有幸存副本。
- 取消与终止：interrupt 让当前响应以 `error_during_execution` 结束，之前已发送但未读的消息之后仍可能到达；SIGTERM 是进程级终止，不等于正常 Turn 完成。
- 保留和资源策略：transcript 可配置保留期和增长限制；后台 supervisor 可停止闲置进程而保留磁盘对话；外部 store 不自动负责 retention。顶层 Session 没有文档所述的自动超时保证，长会话内存增长仍需部署方处理。

除上述公开策略外，私有写入批处理、锁实现、崩溃一致性协议、schema 迁移和完整背压机制均未核对。

### 5. 方案如何解决问题

这套公开行为通过稳定 ID、有序 transcript 和上下文投影维持跨 Turn、跨调用的连续性；通过 fork 新 ID 避免分支相互追加；通过 ResultMessage 与输入 UUID 提供一次响应的关联；通过 attach、拒绝重复打开和多写者警告暴露运行所有权边界；通过镜像错误和恢复限制让部分持久化失败可被观察。

它同时把“对话仍在”“进程仍在”“后台工作仍在”和“文件现场仍在”拆开，避免一个终态承担所有含义。不过，文档没有证明所有入口都提供同等强的原子性、完整性或跨机一致性保证。

### 6. 代价、替代路径与边界

**调研推断：** 持续记录原始事实而按需提供压缩投影，可以兼顾审计记录与有限 Context，但也引入两种读取结果、异步落盘和恢复语义差异。本地持续写入简单直接，却把跨机迁移、容器重建和存储失败交给外部机制。`SessionStore` 提供移植路径，但双写、重试和最终丢批次意味着它不是无条件强一致存储。

一活跃 Session 一子进程便于隔离运行资源，N 个并发 Session 也需要 N 个子进程和各自 transcript。长会话部署按 session ID consistent hashing 固定到同一容器，有助于持续命中同一运行进程；这是官方部署建议，不是核心 Session 必须采用的技术。

同 ID 多写者风险说明调用方不能假设“有同一 ID 就能安全并发追加”。替代路径包括分别 fork、attach 到现有实例或由托管方串行化，但公开文档没有给出通用分布式 Session 锁协议。Remote Control 只是本地运行 Session 的远程窗口；cloud teleport 产生独立副本；cross-session messaging 只传文本。这些都不能替代历史迁移或合并协议。

## 推断与假设

1. **调研推断：稳定身份与历史所有权应分开。** 同一 session ID 标识逻辑对话，但当前写者所有权需要额外约束。依据是同 ID 多写者可能丢失一路消息，以及 background attach 和重复打开拒绝。需要源码或运行取证才能确认具体所有权实现。
2. **调研推断：恢复应读取投影而非假定全量重放。** compaction、压缩消息读取 API 和 cloud teleport 共同支持这一边界。完整投影算法、摘要版本兼容规则未公开。
3. **调研推断：持久化完成需要独立可观察性。** transcript 异步写入、store 重试和 `mirror_error` 表明 Turn 结果不能代替存储确认。是否有统一持久化 barrier、确认事件或事务边界仍未知。
4. **调研推断：一次性与持续运行可以共用事实模型。** SDK 的一次性调用也有 session ID 和默认可持久化记录，差别主要在调用方是否继续引用。私有实现是否复用同一代码路径未公开。
5. **未验证假设：同 ID 独立写者的丢失不是可依赖的确定性结果。** 文档只说之后恢复可能缺少一路消息，没有给出交错、覆盖或检测规则。本案例不假设最后写入者获胜，也不假设进程锁必然存在。
6. **未验证假设：外部镜像不保证主历史强一致。** 重试、去重和丢批次语义只覆盖公开 `SessionStore` 合约，不能推断本地与远端具有分布式事务。

这些推断用于提出设计问题，不是本项目已确认架构。

## 失败、差异与限制

- 没有公开 Session 私有实现源码、固定 commit、测试或本机运行结果，无法核验原子写入、锁、事务、恢复状态机和崩溃一致性。
- 普通恢复要求重新传入若干启动配置；background session 的托管路径会保留部分配置。这是入口差异，不应写成所有恢复都继承或都不继承配置。
- 普通 sessions 文档描述后台 Bash 和 monitor 不随 transcript 恢复；agent view 的 supervisor 又描述部分后台 shell 和 subagent 可跨进程 handoff。这反映运行托管能力，不与“transcript 本身不恢复进程现场”等价，也未证明所有后台工作都可恢复。
- `ResultMessage`、进程退出和后台工作完成不同。stream-json 在 result 后仍可能有事件；headless 慢消费者只有文档所述的退出前输出 drain 等待，不能推广为完整背压协议。
- TypeScript V2 Session API 已在 0.3.142 移除；当前证据采用 `query()` 与 streaming input。历史 V2 行为不参与当前需求归纳。
- Channels 与 agent view 是 research preview。其推送、supervisor 和故障行为可能变化，不宜直接上升为稳定核心契约。
- JSONL entry、`~/.claude/jobs/<id>/` 下状态文件等被官方标为不稳定接口，不应作为本项目外部协议依据。
- 外部 store 从 store 恢复的运行可能使用临时 config dir，并在结束时删除本地副本；fresh session 通常保留本地副本。两种路径的幸存副本不同，不能笼统声称“总有一份本地备份”。
- Cloud teleport 不复制被 compaction 摘要替代的早期消息，复制后本地新工作不回写原云 Session；它不是双向同步。
- Cross-session messaging 只传文本，不发送完整历史或文件；accepted queue、held、大小和重复限制属于该产品接入机制，未展开为核心 Session 通用需求。
- 未覆盖权限、账户、多租户、数据库选型、完整 Loop、完整 Context 和前端产品细节；这些均按计划排除。

## 范围变化与停止

2026-12-06 完整筛查官方英文目录后，补读了直接相关的 `Persist sessions to external storage`、Hosting、Remote Control、cloud、cross-session messaging、Channels 和 agent view。这些均属于原计划允许的 Claude Code / Agent SDK 官方文档，补充的是外部持久化、运行实例、跨机和输入边界，没有新增来源、资料类别或研究问题。

本案例在官方公开资料范围内停止：目录筛查已完成，直接相关候选均已采用、排除或标明维护状态与未读边界；继续阅读同类接入产品页面不再增加核心抽象、不变量或恢复边界。私有实现仍不可见，作为明确证据缺口保留，而不是用推测补齐。

“已完成”只表示本案例的覆盖动作、证据和缺口可以核查，不表示读完 Claude Code 全部资料，也不表示 Session 的所有实现问题都有答案。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制及其证据链如下：

1. **身份、选择与所有权分离**：新建、最近继续、显式恢复共用稳定 ID，fork 更换 ID；同 ID 独立写者与 attach 现有实例是不同场景。见[端到端控制流](#2-端到端控制流)和[关键策略及归属](#4-关键策略及归属)。
2. **原始事实与恢复投影分离**：transcript 保存对话事实，Context Window 使用压缩后投影；文件系统和后台进程不属于同一份事实。见[状态与事实流](#3-状态与事实流)。
3. **生命周期分层**：Turn 结果、进程退出、后台工作、SessionEnd、可恢复性和记录清理分别观察。见[问题二回答](#问题二事实与生命周期)。
4. **运行中输入的明确交界**：输入生效时点、结果关联、interrupt 后未读输入和普通错误后的续接需要独立语义。见[端到端控制流](#2-端到端控制流)。
5. **持久化失败的显式语义**：异步写入、镜像重试、幂等去重、最终丢批次和幸存副本差异都应进入失效分析。见[关键策略及归属](#4-关键策略及归属)。
6. **恢复路径不可混同**：本地 resume、运行实例 attach、外部 store load、cloud teleport 和远程视图具有不同事实范围与一致性边界。见[代价、替代路径与边界](#6-代价替代路径与边界)。
7. **非功能边界**：同 ID 多写者可能丢历史，跨机可用性依赖记录和项目定位，保留期影响可恢复性，长会话和每 Session 一进程带来资源成本。这些适合作为后续正确性、可观察性和资源治理问题，不直接指定实现。

专题综合应保留上述事实流和限制，与其他固定版本源码案例比较后再形成正式需求。本案例不建议直接复制 Claude Code 的 JSONL 格式、事件名、子进程托管或产品命令作为本项目公共接口。
