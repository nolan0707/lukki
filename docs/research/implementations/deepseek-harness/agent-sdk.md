# deepseek-harness：Agent SDK 案例

## 基本信息

- 项目名称：DeepSeek Harness。
- 仓库地址：`deepseek-ai/deepseek-harness`。
- 许可证：固定版本的 [`LICENSE`][license] 为 MIT License，Copyright (c) 2026 DeepSeek。
- commit SHA：[`841f76d3c51966375ebed9b25512ebce4ac02079`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079)。
- 调研日期：2026-12-11。
- 关联 Topic 与研究计划：[AGENT-006 研究计划](../../../topics/AGENT-006-SDK-REQUIREMENTS/00-research-plan.md)。
- source_id：`deepseek-harness`
- 状态：调研中。本次停止在带明确缺口的定向选读，不表示整个来源或任一 SDK 包已完整覆盖。
- 固定树核验：本地 HEAD 等于固定提交，提交对象类型为 `commit`，`git status --short` 无输出。本地是稀疏的 partial clone（只保留部分对象的克隆），目录树可枚举，但不少正文 blob（Git 文件内容对象）不在本地。
- 取证方式：本地固定树与已取得 blob 只读核对；缺失正文通过同一 commit 的 GitHub Raw 或 GitHub Contents API 原始媒体类型读取。Raw 连接随后持续失败，匿名 API 额度又耗尽，因此未取得的文件逐项列为缺口。没有切换版本，也没有用搜索摘要或既有 Runtime 案例代替正文。
- 运行状态：**未运行**。没有执行第三方构建、脚本、测试、示例、网络服务或真实模型，没有安装工具，也没有修改第三方仓库。下文“静态测试预期”只指测试源码的静态阅读结果。

本案例研究供应用开发者使用 Agent（智能体）能力的软件开发工具包（SDK），不把模型 Provider SDK、Loop 内部算法或完整 Server 协议当作研究对象。既有 [`agent-runtime.md`](agent-runtime.md) 只用于定位；这里的覆盖、事实与结论均重新关联到本案例实际读取的位置。

## 研究问题与范围

本案例对应计划中的八个问题，重点回答：

1. 进程内公开 Agent 外观、由 SDK 管理本地子进程的客户端、共享外部协议与组合包之间怎样分工。
2. 客户端、Session、输入、结果、事件、审批、恢复和关闭等公共对象与操作。
3. 请求接收、活动结束、事件顺序、并发、超时、失败和取消的可观察语义。
4. profile 配置、扩展、结构化错误、版本与兼容边界。
5. 包分发、依赖、运行时解析、诊断、凭证与测试支持。
6. 持续会话、并发调用、无人值守、恢复和进程退出等场景的失效模式。
7. 可汇入专题的功能与非功能需求证据。
8. 可测量的契约与生命周期指标，以及来源没有提供的评价证据。

允许的资料类型为固定版本源码、测试与官方文档。固定树筛查从根目录进入 `packages/sdk/`、`packages/bundle/`、`packages/core/agent/`、`python/sdk/`、`python/sdk-runtime/`、`docs/` 和 `BENCHMARK.md`。TypeScript 与 Python 客户端共用协议，是本次发现的主线；`sdk-minimal` 是它们可以选择的一种运行时组合，而不是另一套 Python 或 TypeScript 调用 API。

非目标是完整 Provider、Loop、Session 存储、Tools、Context、subagent 算法，以及 CLI/HTTP 的全部外部协议。为说明 SDK 与内部能力的差异，只读取公开 Agent、Registry、输入和实时事件契约。Office 文件操作虽由 Python 包附带，但不需要 Agent、Session 或模型请求，故不纳入 Agent SDK 主流程。

## 固定树筛查与候选处置

覆盖方式为**固定版本路径核对加定向选读**。已核对的目录包括根树、`packages/`、`packages/sdk/{client,protocol,server}/` 及其 `src`、`tests`，`packages/bundle/{sdk-minimal,sdk-app,headless}/` 及其主要子目录，`python/sdk/` 的 `src`、`examples`、`tests`，`python/sdk-runtime/src/`，以及 `docs/`、`docs/user/` 和其开发、指南子目录。目录存在只证明固定树包含候选，不证明正文已经阅读。

| 候选资料或资料类别 | 对应问题 | 处置 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/sdk/README.zh.md` | 1、4 | 采用 | 全文；确认 SDK 家族由协议、TypeScript 客户端和 stdio 服务端组成，Python 使用同一协议。见[实际阅读记录](#实际阅读记录)。 |
| `packages/sdk/client/README.zh.md` | 1—8 | 采用 | 全文；两层客户端、活动区间、审批、恢复、错误、关闭和限制。文档事实不冒充客户端源码事实。 |
| `packages/sdk/protocol/README.zh.md` | 2—4、6 | 采用 | 全文；方法、通知、载荷、错误、无版本协商及无取消/Session 关闭方法。 |
| `packages/sdk/client/src/{index,api,client,dispose,launch,types}.ts` 与 `package.json` | 2—6 | 未读，明确缺口 | 固定树已定位；本地 blob 缺失，远程读取受连接与 API 额度限制。除公开 README 外，不补写其实现细节。 |
| `packages/sdk/protocol/src/{index,transport,types}.ts`、`tests/transport.spec.ts` | 3—5 | 未读，明确缺口 | 固定树已定位；正文未取得，不能以协议 README 推断分帧和慢消费者的全部实现。 |
| `packages/sdk/server/` README、源码与测试 | 2—6 | 未读，限定范围 | 只从客户端和协议文档采用服务端交界；未展开完整命令、权限、目标、计划或服务端内部转换。精确转换实现保留缺口。 |
| `packages/bundle/sdk-minimal/{package.json,src/index.ts,cordis.patch.yml,README.zh.md}` | 1、2、4—6 | 采用 | 全文；实际包入口、完整独立组合树、依赖、工具、安全与持久化边界。 |
| `packages/bundle/sdk-minimal/tests/sdk-minimal.spec.ts` | 5、7、8 | 采用 | 1—92 行全文静态阅读；精确组合、依赖清单一致性与平台选择预期，未执行。 |
| `packages/bundle/sdk-app/` | 1、4、5 | 定向排除并留缺口 | 固定树和组合清单证明它负责 SDK 应用启动；其 README、源码、manifest 和测试正文未读，不补写启动算法。 |
| `packages/bundle/headless/` | 1 | 排除 | 在发现专用 SDK 客户端后，不再展开另一套 headless CLI 运行器；其 JSON 流与终端协议不属于本案例主线。 |
| `python/sdk/README.zh.md`、`docs/user/guide/python-sdk.zh.md` | 1—8 | 采用 | 返回全文；Python 子进程 SDK、生命周期、输入、结果、交互、配置、诊断、安全和限制。 |
| `python/sdk/pyproject.toml` | 4、5 | 采用 | 全文；Python 版本、Pydantic 依赖、同版本运行时 wheel 和打包范围。 |
| `python/sdk/src/deepseek_harness/{__init__,errors,models}.py` | 2—4 | 采用 | 全文；包根导出、错误类型、通知、请求、审批和问答模型。 |
| `python/sdk/src/deepseek_harness/{api,client}.py` | 2—6 | 未读，明确缺口 | 固定树已定位；本地 blob 缺失且远程正文未取得。高层流程只按官方文档记录，不声称核对其 Python 实现。 |
| `python/sdk/src/deepseek_harness/office.py`、`python/sdk-runtime/` 内部 | 1、5 | 排除为主 | Office 是无 Agent 的独立本地文件 API；运行时下载和平台打包只采用 Python 文档中的 SDK 交界，不展开内部实现。 |
| `python/sdk/examples/` 与 `python/sdk/tests/` | 3—6、8 | 排除，保留测试缺口 | 目录筛查后未选读示例和客户端、运行、恢复、审批等测试，文件名不作为行为证据；Python 是否有稳定公开测试替身未确认。 |
| `packages/core/agent/src/{index,runtime-types,types,dispatch}.ts` | 1—3、6 | 采用，限定范围 | 进程内公开 Agent/Registry/Handle、输入、取消和实时事件；不展开 Loop 算法。逐文件范围见实际阅读记录。 |
| `BENCHMARK.md` | 8 | 采用 | 全文；只链接 Python SDK 指南并要求独立 workspace/session ID，没有 SDK 评价结果。 |
| 英文配对 README 与英文指南 | 全部 | 排除 | 中文正文已提供固定版本证据，未核对翻译同步状态，不把配对页面计作独立覆盖。 |
| 完整 Provider、Loop、Session、Tools、Context、Team、MCP 与部署算法 | 非目标 | 排除 | 只保留已读资料中的 SDK 交界，不扩大到相邻能力的完整实现。 |

本次从计划点名的 `sdk-minimal` 补到同一固定来源内的 `packages/sdk/` 与 `python/sdk/`，仍属于已确认的源码、测试和官方文档类型，直接回答同一组 SDK 问题，不构成新增来源或研究问题。

## 术语与阅读约定

- **SDK**：供应用代码调用 Agent 能力的软件开发工具包。本来源的主要 SDK 不是进程内 Rust 式库，而是启动并管理本地 `dsh` 子进程的 TypeScript 或 Python 客户端。
- **profile**：一组具名运行时组合配置。`sdk` 是完整组合，`sdk-minimal` 是独立最小组合；它们不是客户端类，也不是模型 Provider。
- **Cordis**：该项目使用的插件与服务组合框架。`cordis.patch.yml` 描述要插入或修改的配置项；行顺序本身不等于本次要证明的运行时启动算法。
- **stdio JSON-RPC**：通过子进程标准输入输出传输、按换行分帧的 JSON-RPC 2.0 消息。它是本地进程间协议，不是本案例已经证明的远程网络协议。
- **`AgentRegistry` / `ctx.agents`**：进程内活 Agent 注册表和创建、恢复入口。**`AgentHandle`** 是创建者持有的拆除能力；普通 `get()` 只返回裸 Agent。
- **`DeepSeekHarness`**：高层次 SDK 外观，拥有并复用运行时客户端。**`HarnessClient`**：低层协议客户端，公开启动、握手、请求、订阅和关闭。TypeScript 的 `HarnessSession` 与 Python 的 `Session` 是 Session 句柄。
- **Session**：持久会话及其当前活运行关联。**Session 树**指根 Session 与运行中发现的 subagent（子智能体）后代；该血缘过滤在客户端完成。
- **`RunResult`**：高层 `run()` 的活动区间结果，不是拥有独立 Run ID 的持久执行句柄。它包含 `sessionId/session_id`、最终文本、结束原因、根 Session 事件和会话树通知。
- **MessageId**：已排队用户消息的标识。它不等于助手消息、turn、整个 Agent 静止或 `RunResult`。
- **事件与通知**：协议文档把持久 Session 事件封装为 `session.event`，把 Agent 状态等变化作为通知发送。高层结果又把根事件和会话树通知分成两个字段，两者不能混为同一事件日志。
- **审批与原生用户问答**：审批是单次工具操作决定；用户问答是带请求 ID 的一批问题及答案。两者使用不同的服务端到客户端请求，不能共用一个简化生命周期。
- **Harness home / `dshHome`**：profile、插件、凭据、设置和会话等持久资源的显式根目录。SDK 不会静默发现 `~/.dsh`。
- **patch**：在 profile 与 home 配置之上按顺序应用的可信组合变更。它能改变工具和权限，也可能破坏 stdio 协议分帧。

证据类型按“文档事实”“源码事实”“静态测试预期”“调研推断”分别表述。没有运行事实。固定版本文档说明公开契约，但不能自动证明对应实现已在本次逐行核对。

## 实际阅读记录

| 文件或文档 | 阅读范围与取得方式 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| 固定提交根树及以下目录 | 本地 `git show <commit>:<tree>` 筛查；目录清单见候选表 | 源码事实 | 固定提交、包位置、源码/测试/示例候选存在；不代表正文覆盖。 |
| `packages/sdk/README.zh.md` | 固定 commit API 原始正文，返回全文 | 文档事实 | SDK 家族、进程外定位、协议/客户端/服务端分工。 |
| [`packages/sdk/client/README.zh.md`][ts-client-doc] | 固定 commit API 原始正文，返回全文 | 文档事实 | TypeScript 两层客户端、启动、运行、通知、审批、恢复、错误和关闭。 |
| [`packages/sdk/protocol/README.zh.md`][protocol-doc] | 固定 commit API 原始正文，返回全文 | 文档事实 | 线协议方法、通知、载荷、问题取消、无版本协商和无取消方法。 |
| [`python/sdk/README.zh.md`][python-doc] | 固定 commit API 原始正文，返回全文 | 文档事实 | Python 公共用法、运行/命令、活动区间、交互、诊断、恢复、目录与配置。 |
| [`docs/user/guide/python-sdk.zh.md`][python-guide] | 固定 commit API 原始正文，返回全文 | 文档事实 | 安装、最小示例、profile/patch、隔离、安全、运行时和会话资源。 |
| [`packages/bundle/sdk-minimal/README.zh.md`][minimal-doc] | 固定 commit API 原始正文，返回全文 | 文档事实 | 独立组合、工具、持久化、检查点、限制和 stdout 信任边界。 |
| [`packages/bundle/sdk-minimal/package.json`][minimal-manifest] | 固定 commit Raw，返回全文 | 源码事实 | 包版本、发布导出、空运行入口对应的 bundle 字段及完整直接依赖清单。 |
| [`packages/bundle/sdk-minimal/src/index.ts`][minimal-entry] | 本地固定 blob，全文 | 源码事实 | 包根只有 `export {}`，没有运行 API；实质由 manifest 指向组合清单。 |
| [`packages/bundle/sdk-minimal/cordis.patch.yml`][minimal-patch] | 本地固定 blob，全文 | 源码事实 | SDK 启动、JSON-RPC、模型、Agent/Loop、工具、Session 与本地资源的显式组合。 |
| [`packages/bundle/sdk-minimal/tests/sdk-minimal.spec.ts`][minimal-test] | 固定 commit API 原始正文，1—92 行全文 | 源码事实 | 静态测试预期：单棵独立树、精确行序列、依赖与组合行一致、平台和关键配置检查。 |
| [`python/sdk/pyproject.toml`][python-pyproject] | 固定 commit API 原始正文，返回全文 | 源码事实 | Python >=3.10、Pydantic >=2.12,<3、同版本 runtime-bin 和 wheel 包路径。 |
| [`python/sdk/src/deepseek_harness/__init__.py`][python-init] | 固定 commit API 原始正文，1—29 行全文 | 源码事实 | 包根导出的两层客户端、Session、RunResult、通知、审批与问答类型。 |
| [`python/sdk/src/deepseek_harness/errors.py`][python-errors] | 固定 commit API 原始正文，1—23 行全文 | 源码事实 | HarnessError、TransportClosedError、SdkProtocolError、JsonRpcError 及 code/message/data。 |
| [`python/sdk/src/deepseek_harness/models.py`][python-models] | 固定 commit API 原始正文，1—113 行全文 | 源码事实 | Notification、IncomingRequest、ServerInfo、命令结果、审批和问答模型校验。 |
| [`packages/core/agent/src/index.ts`][agent-index] | 本地固定 blob；1—460、540—620 行，未读完全文 | 源码事实 | 公开导出、Create/ResumeAgentOptions、AgentHandle/Factory、Registry 创建恢复委托。 |
| [`packages/core/agent/src/index.ts` 的精确 entry 清理][agent-entry] | 本地固定 blob；460—545 行 | 源码事实 | Agent/Session 同 ID、同 ID 准入、公告边界和捕获精确 entry 的拆除。 |
| [`packages/core/agent/src/runtime-types.ts`][agent-runtime-types] | 本地固定 blob；1—432 行全文 | 源码事实 | AgentOptions、Inbox、状态、取消、输入、whenIdle 和实时事件。 |
| [`packages/core/agent/src/types.ts`][agent-types] | 本地固定 blob，全文 | 源码事实 | Agent 以 SessionId 为标识，持久 inbox 与 turn 投影类型。 |
| [`packages/core/agent/src/dispatch.ts`][agent-dispatch] | 本地固定 blob，全文 | 源码事实 | emit/serial/waterfall 的进程内分发及 emit 异常隔离。 |
| [`BENCHMARK.md`][benchmark] | 本地固定 blob，全文 | 文档事实 | 只有 SDK 指南链接和独立 workspace/session ID 建议，无评价数据。 |
| [`LICENSE`][license] | 本地固定 blob，全文 | 源码事实 | MIT License 与版权声明。 |

## 运行验证

未运行任何第三方命令、构建、测试或示例，未启动 `dsh`，未访问真实模型，也未产生 API 费用。固定版本是 `841f76d3c51966375ebed9b25512ebce4ac02079`；没有可供记录的运行环境、命令输出或运行结果。本文不能据此断言测试通过、进程在实际负载下一定退出、事件不丢失，或 SDK 有某种性能和兼容性收益。

## 对研究问题的回答

### 问题 1：调用方、SDK 形态与能力边界

**文档事实：本来源的主 SDK 是“管理本地 Agent 子进程”的客户端，不是远程网络客户端。** [`packages/sdk/README.zh.md`][sdk-group] 将 SDK 家族定义为从另一进程经 stdio JSON-RPC 驱动运行时：协议包定义公开消息，TypeScript 客户端启动 `dsh`，服务端插件接受请求，Python 复现同一协议。TypeScript 客户端可以解析同版本 `@deepseek-ai/dsh` 或接受 `dshBin`；Python 安装同版本运行时 wheel，普通运行不需要系统 Node.js。[TypeScript 客户端文档][ts-client-doc] [Python 文档][python-doc]

**源码事实：组合包不是调用外观。** `sdk-minimal/src/index.ts` 只有空导出；`package.json` 的 `dsh.bundle.patch` 指向 `cordis.patch.yml`。后者把 SDK 应用启动、JSON-RPC 服务、Agent/Loop、模型、工具和持久化挂成一棵独立树。因此，“选择 `sdk-minimal`”是在选择子进程内的能力集合，不是在 TypeScript/Python 中导入另一套 Agent API。[包入口][minimal-entry] [组合清单][minimal-patch]

**源码事实：进程内外观与进程外 SDK 不等价。** `AgentRegistry.create/resume` 通过 `AgentFactory` 委托具体 Loop，返回带 `dispose()` 的 `AgentHandle`；`Agent` 直接公开 `followup/steer/inject/cancel/whenIdle`。进程外协议文档则明确没有取消与单 Session 关闭方法。SDK 没有简单把内部 Agent 类型原样导出，而是以客户端、Session 句柄、JSON 载荷和通知重新表示能力。[Registry/Handle][agent-index] [Agent 操作][agent-runtime-types] [协议限制][protocol-doc]

本次没有发现一个不管理本地进程、直接访问远程 Server 的官方客户端实现证据；这只限本案例已读范围，不证明仓库其他接入端不存在远程协议。

### 问题 2：公开领域对象与操作契约

Python 包根的实际导出包括 `DeepSeekHarness`、`DeepSeekHarnessConfig`、`Session`、`RunResult`、`HarnessClient`、`HarnessConfig`、恢复选项、通知、初始化信息、审批和问答类型；包根只直接导出 `SdkProtocolError`，其他错误类位于 `errors.py`，不能把它们都写成包根导出。[Python 导出][python-init] [错误定义][python-errors]

| 公共对象或操作 | 固定版本契约 | 明确边界 |
| --- | --- | --- |
| `DeepSeekHarness` 配置与创建 | 显式 home/cwd，选择 profile、provider、model，可选推理强度、max tokens、patch 与运行时路径 | 构造后延迟启动；配置不是全局 `~/.dsh` 自动发现。 |
| `HarnessClient` | 低层 `start/initialize/prompt/request/subscribe/close`，TypeScript 另有 `session/wait` 等协议访问 | `prompt()` 只返回已排队 MessageId，不等待 Agent 活动。 |
| `session(id)` / `start_session(id)` | 打开当前进程内惰性 Session 句柄 | 不请求持久化恢复，不等于 `resumeSession/resume_session`。 |
| `run(input)` | 字符串和内容块共用入口，经 `session/query` 路由普通提示词或原生命令，返回 `RunResult` | 结果是活动区间投影，不是排他的逐请求模型响应。 |
| `session/prompt` | 绕过 slash 命令路由，直接排队内容块 | 仍可能进行运行时 skill 识别；调用方自行管理后续活动。 |
| 通知订阅 | 发送前建立，结束或异常时释放；可按 Session 树过滤 | 本地等待超时不取消工作，也不关闭订阅。 |
| `resumeSession/resume_session` | 从原 home 恢复持久 Session，可覆盖权限预设，不发送新输入 | 不恢复 shell、浏览器等外部进程；失败时不创建替代 Session。 |
| 工作目录 get/set | 读取或修改有效目录，返回校验后的绝对路径 | 可对未知 Session 建立状态而不运行模型；不迁移已存在的外部进程。 |
| 审批与问答 | 显式握手能力后，由服务端向客户端发请求 | 只批准单次操作；问题 ID 只对当前进程等待有效。 |
| `close()` / 上下文管理器退出 | 释放客户端拥有的运行时与订阅等资源 | 不是只关闭某一个 Session；已关闭客户端不能重启。 |

以上客户端操作来自[TypeScript 客户端文档][ts-client-doc]、[Python 文档][python-doc]与[协议文档][protocol-doc]；对应的 `api.ts`、`client.ts`、`api.py`、`client.py` 正文本次未读。

### 问题 3：调用、事件和失败路径

**接收、执行与结果是三个时点。** 普通输入先经持久 inbox 接收，`session/prompt` 返回 MessageId；高层 `run()` 等待该 ID 出现在持久 `agent/inbox/spliced` 回执中，再收集到整个 Agent 下一次 `idle`。`finalResponse/final_response` 取区间内根 Session 最后提交的助手文本，`finishReason/finish_reason` 取最后一个根 `turn/end` 的 kind。steering、注入和其他排队工作可在同一区间参与，所以最终文本不能因果排他地归属于本次输入。[TypeScript 活动区间][ts-client-doc] [Python 结果说明][python-doc]

**命令与普通提示词有不同完成条件。** `session/query` 对普通输入返回 `{ kind: "prompt", messageId }`，对命令返回 `{ kind: "command", execution }`。命令生命周期通知先于 handler 响应；状态命令可无需 turn 或 idle 即完成。高层结果仍保留 `command/run`、`command/done` 的 commandId 和原生结果，缺少匹配生命周期事件时按文档抛出 `SdkProtocolError`。因此不能把“所有输入都必须等到 idle”当成统一协议不变量。[协议方法与载荷][protocol-doc]

**根事件与会话树通知分开。** `RunResult.events` 只含根 Session 事件，`notifications` 与回调按传输顺序接收根和已知后代通知。后代输出因此不会替换根响应。运行时对上下文内每个 Session 发通知，客户端依据 `subagent.started` 血缘边过滤；TypeScript 文档还说明客户端在进程整个生命周期保留已发现谱系。[TypeScript 客户端文档][ts-client-doc] [Python 文档][python-doc]

| 失败或操作 | 调用方能观察到什么 | 不能据此推断什么 |
| --- | --- | --- |
| 原生拒绝 | `finishReason/finish_reason === "error"`，或命令错误结果 | 不等于所有失败都抛传输异常。 |
| JSON-RPC 错误响应 | 类型化错误保留 code，Python 还可保留 data | 不等于跨语言错误字段完全一致。 |
| 协议违例 | `SdkProtocolError`，例如结果字段或命令生命周期不完整 | 不应返回看似成功的不完整结果。 |
| 传输关闭 | `TransportClosedError`；TypeScript 文档说明包含退出码和有界 stderr 尾部 | 不等于已经知道运行时工作是否产生副作用。 |
| 请求超时 | 本地请求等待失败；TypeScript 有 `RequestTimeoutError` | 不取消、回滚或自动重试 Agent 工作。 |
| 观察回调失败 | 本次高层调用失败并释放订阅 | 运行时工作仍可继续，不能授权重放。 |
| 取消当前工作 | 进程内 Agent 有 `cancel()`；本 SDK 协议无取消方法 | 不能把 RPC 超时当取消，也不能只取消一个外部 Session。 |
| 断线或进程退出 | 挂起请求失败，待决审批拒绝放行，问题回调收到取消 | 没有自动重连、事件回放或 exactly-once（恰好一次）保证。 |

协议文档还说明 malformed line（格式错误的行）会被忽略、无处理器请求得到 `-32601`、处理器失败得到 `-32603`；这是文档事实。传输源码与测试未读，慢消费者缓冲上限、背压和实际丢弃行为不能进一步断言。[协议文档][protocol-doc]

### 问题 4：配置、扩展、错误和版本演进

**配置由组合层负责，客户端只传递显式入口。** profile、home patch 和有序 `patches` 共同决定运行时；另一个 profile 必须保留 SDK 应用或 JSON-RPC server 配置项。配置错误、插件无法解析或非法 patch 会在启动/初始化时失败，不回退到另一套组合。`dshBin` 只替换符合相同 profile 语法的可执行程序；Python 文档明确任意 argv 替换只是内部测试适配器，不是公共 API。[Python 指南][python-guide] [Python 文档][python-doc]

**扩展是受信任的应用组合。** `dsh plugin` 管理持久外部 bundle，单次 patch 可添加工具或修改权限。`sdk-minimal` 默认采用 `danger-full-access`，持久 shell 可修改进程可访问的路径；官方要求隔离 workspace/home。可信插件若向 stdout 写普通文本会破坏 JSON-RPC 分帧。默认组合还包含 DeepSeek Session 日志贡献器；Python 指南说明默认上传未接受日志事件、每次请求最多 8 MiB，可用 `session-log-deepseek.enabled: false` 关闭。这些都不是“最小依赖等于安全沙箱”的证据。[最小组合文档][minimal-doc] [Python 指南][python-guide]

**错误词汇有类型化分界，但跨语言公开面不同。** Python `JsonRpcError` 源码保留 `code/message/data`，`TransportClosedError` 与 `SdkProtocolError` 分别覆盖传输和协议；TypeScript 文档另公开 `RequestTimeoutError` 与 `JsonRpcResponseError`。Python 包根 `__all__` 只列 `SdkProtocolError`，所以综合时不能假设两种语言有同样导入路径或错误类名。[Python 错误源码][python-errors] [TypeScript 客户端文档][ts-client-doc]

**版本机制目前很弱。** 协议文档明确“无协议版本协商”：握手只携带 `serverInfo.version`（文档值 `0.0.1`），客户端不校验，预发布阶段无兼容承诺。Python 包通过依赖 `deepseek-harness-runtime-bin==<同版本>` 保持客户端与运行时一致；TypeScript 默认解析同版本 `@deepseek-ai/dsh`，但没有捆绑运行时解析。固定源码中的版本号分别属于不同包，不能合成一个统一 SDK 协议版本。[协议文档][protocol-doc] [Python manifest][python-pyproject] [TypeScript 客户端文档][ts-client-doc]

### 问题 5：集成、分发和验证支持

- **Python 分发：** 固定版 `pyproject.toml` 将包版本写为 `0.0.0.dev0`，要求 Python 3.10+，依赖 Pydantic 2.12 以上且低于 3，以及完全同版本的运行时 wheel；wheel 只打包 `src/deepseek_harness`。文档说明普通 SDK 运行不需要系统 Node.js，只有插件包管理等操作需要 pnpm。[Python manifest][python-pyproject] [Python 指南][python-guide]
- **TypeScript 分发：** 文档公开 `@deepseek-ai/dsh-sdk-client`、同版本 `@deepseek-ai/dsh` 解析和 `dshBin` 覆盖；没有捆绑运行时解析。其 manifest 正文未读，本次不列出未核对的 engines、dependencies 或 exports。[TypeScript 客户端文档][ts-client-doc]
- **最小组合依赖：** `sdk-minimal` manifest 公开版本 `0.2.3-alpha.3`、MIT、公开 npm 发布和 bundle 导出，同时列出 Agent、Loop、Session、Tools、DeepSeek 适配器、本地执行等直接 workspace 依赖。“minimal”指显式能力组合，不等于没有依赖。[最小组合 manifest][minimal-manifest]
- **诊断：** Python 将子进程 stderr 每行以 INFO 级别写入 `deepseek_harness.runtime` logger，并带 PID 前缀；宿主需配置日志才能看到这些低于 WARNING 的行。TypeScript 传输错误包含有界 stderr 尾部。没有证据表明这些日志会自动脱敏，不能把日志机制写成凭证保护保证。[Python 文档][python-doc] [TypeScript 客户端文档][ts-client-doc]
- **凭证边界：** Python 的 `base_url/api_key` 显式覆盖子进程环境中的对应变量；TypeScript 的 `env` 给定时整体替换子进程环境，未给定时继承父环境。凭证选择由调用方负责。[Python 文档][python-doc] [TypeScript 客户端文档][ts-client-doc]
- **静态测试：** 最小组合测试逐项检查组合行、manifest 依赖集合、profile 名、JSON-RPC 配置、模型环境、平台 shell、工具和持久化配置。这是组合一致性预期，不是客户端端到端行为已通过。[最小组合测试][minimal-test]
- **测试替身：** 固定树存在客户端测试目录和 fake runtime 候选，但正文未读；不能宣称有稳定、公开、跨语言的测试替身或契约测试套件。

### 问题 6：使用场景与主要失效模式

| 场景 | 来源机制 | 主要失效与后果（调研推断） |
| --- | --- | --- |
| 一次性任务 | 高层 `run()` 聚合从持久回执到 idle 的活动 | 把区间内最后文本当排他答案，可能混入其他已排队工作。 |
| 持续 Session | 复用 harness、home 与 Session ID 延续对话和资源 | 错复用 home/ID 会接续不希望共享的历史、权限和附件。 |
| 并发调用 | 每次调用独立订阅并保留各自结果，区间可重叠 | 调用方若需要请求级因果关联，不能只靠 idle 或最后 assistant 文本。 |
| 原生命令 | 命令 ID 和 `command/run/done` 保留原生结算 | 错把命令完成条件套成普通 prompt 的 idle 条件，会误等待或误解释结果。 |
| 有人监督 | 审批单次决定、问答回调与取消信号分离 | 未安装审批处理器、答案无效或回调不响应取消，会拒绝、报错或遗留宿主资源。 |
| 无人值守 | 未启用客户端审批时保留运行时应答链；SDK 不代替用户选答案 | 若组合没有合适回答方，工作可能等待或以 NO_PROVIDER 失败。 |
| 超时与本地回调失败 | 只结束本地等待，运行时继续 | 自动重试可能重复副作用；当前文档没有授权这种重试。 |
| 需要停止单次工作 | 协议没有取消或单 Session 关闭 | 只能关闭整个 harness 来停止，会影响同进程其他 Session 与待决交互。 |
| 崩溃后恢复 | 原 home/ID 恢复持久历史并修复中断轮次 | 外部进程不恢复；实时问题 ID 失效，不能把恢复理解为续接旧等待。 |
| 正常关闭 | 客户端拥有子进程并执行关闭 | 若绕过关闭或强制终止，最终事件与外部副作用状态可能不明。 |
| 自定义 profile/patch | 显式组合可扩展能力 | 缺 server 会启动失败；可信插件可扩大权限或破坏 stdout 协议。 |
| 版本错配 | Python 同版本 wheel，TypeScript 同版本默认解析 | 协议无协商与兼容承诺，旧客户端与新运行时组合行为未获保证。 |

这些后果是依据公共契约作出的失效分析，不是本次运行中观察到的事故。

### 问题 7：可汇入需求的功能与质量证据

以下只是候选需求方向，不是本项目正式需求或公共接口决定。

**功能候选：**

1. SDK 应区分进程内 Agent 外观、管理本地子进程的客户端与外部协议，不将内部 `AgentHandle`、Agent 或 Context 直接当成跨进程协议。依据：Registry 源码和 SDK 家族文档。
2. 高层运行与低层提交应分开：低层返回 MessageId，高层明确活动区间、结果字段和结束条件。依据：TypeScript/Python 客户端文档。
3. 输入契约应区分普通 prompt 与原生命令，并保留内容块顺序、命令 ID 和原生结果。依据：协议文档。
4. 事件契约应分别表达根 Session 事件、会话树通知、Agent 状态和持久回执，不把 idle 当逐请求成功。依据：客户端与协议文档。
5. 审批与用户问题需要独立请求标识、能力握手、取消和迟到答案处理。依据：协议文档与 Python 模型源码。
6. 恢复应与惰性 Session 句柄分开，要求原持久资源，并明确外部进程与当前进程交互不恢复。依据：客户端文档。
7. 关闭应释放客户端拥有的进程、订阅与回调资源；若不支持单 Run 取消，必须公开其影响范围。依据：TypeScript 关闭文档和协议限制。
8. 配置与扩展应明确 profile、home、patch 顺序、server 必要项和失败不回退。依据：Python 指南与最小组合源码。

**非功能候选：**

- **正确性：** MessageId 回执、命令 ID 配对、根/后代事件归属、审批一次决定、精确 Agent entry 清理是可静态或受控检查的不变量。
- **失败可诊断性：** 错误应区分原生命中、协议错误响应、协议违例、传输关闭和本地超时；未知副作用不能隐藏成可安全重试。
- **兼容性：** 客户端与运行时版本关系、协议版本能力和预发布限制必须可观察；本来源没有跨版本兼容保证。
- **资源清理：** 关闭应覆盖进程、挂起请求、订阅和交互回调；初始化失败后的重试必须先证明旧进程清理完成。
- **安全：** 显式 home/workspace、环境传递、可信 patch、stdout 协议和日志上传应作为同一信任边界审查，不能只检查 API key。
- **可测试性：** 组合 manifest 可由确定性测试核对；客户端行为还需要本次未读/未运行的协议与端到端测试，不能以组合测试替代。
- **依赖与开销：** 应分别度量客户端包、运行时 wheel/可执行文件和所选 profile 的依赖与资源，不把 `sdk-minimal` 名称当成实测轻量结论。

### 问题 8：SDK 效果怎样评价，现有证据缺什么

**文档事实：来源没有给出 SDK 专用评价结果。** `BENCHMARK.md` 只要求按 Python SDK 指南安装、运行最小变体，并为独立 benchmark 任务使用独立 workspace 和 Session ID；没有样本规模、基线、指标公式、阈值、运行结果或统计波动。[BENCHMARK][benchmark]

**调研推断：可先从契约正确性设门槛，再比较集成成本与任务结果。** 下列不是来源已实施的评价方案：

| 评价维度 | 候选指标与单位 | 分组和判定顺序 | 当前证据缺口 |
| --- | --- | --- | --- |
| 请求与结果关联 | 错配 MessageId/commandId、缺失完成通知、错误归属的数量，目标可设为零 | 按 prompt/命令、并发、重叠区间分组；先于时延比较 | 无客户端测试正文或运行数据 |
| 事件观察 | 丢失、重复、错序数量；根事件与树通知分别计数 | 按正常、关闭、断线、慢消费者分组，不合并成单一“成功率” | 无背压、缓冲或重放实现证据 |
| 失败可诊断性 | 各失败分支能否保留规定 code/data/退出信息，以通过/失败及缺失字段数计 | 按原生拒绝、JSON-RPC、协议违例、超时、传输关闭分组 | 跨语言一致性未运行 |
| 取消与关闭 | 挂起请求、订阅、回调和子进程残留数量；关闭时延以毫秒计 | 按正常、初始化失败、清理失败、回调忽略取消分组 | 只有文档和组合静态测试，无进程实验 |
| 恢复 | 错误替代 Session、旧问题 ID 误用、外部进程误报恢复的数量 | 按缺失、损坏、占用、中断轮次和权限覆盖分组 | 未读恢复测试，未做故障注入 |
| 兼容性 | 固定客户端/运行时组合中握手与契约用例通过数/总数 | 按同版本与刻意错配版本分组，分别报告，不承诺未测组合 | 协议无协商，官方无兼容矩阵 |
| 集成与依赖 | 安装步骤数、公开导入面覆盖、依赖包数、运行时字节数和启动时延 | 按语言、profile、是否管理插件分组；先满足正确性与安全门槛 | TypeScript manifest 未读，无实测 |
| 下游任务结果 | 预定义任务成功率、人工接管次数、重复副作用数；重复采样报告波动 | 固定模型/工具与独立 workspace/session，比较 SDK 路径与明确基线 | 来源无基线、样本或结果，不能作因果声明 |

指标冲突时不能用单一总分掩盖安全问题。例如启动更快但错误关联丢失，或依赖更少但默认开放全文件系统，都不应判为更优。下游任务成功率同时受 Agent、模型、工具和任务影响，只能在与 SDK 变量受控的对照中讨论，不能从相关关系直接推出 SDK 因果效果。

## 端到端 SDK 调用与事件/资源流

### 组合与启动

1. 调用方构造 `DeepSeekHarness`，显式提供 home、workspace、profile 和模型路由。按文档，此时尚未必启动进程。
2. 首次使用时，客户端启动 `dsh --profile <name>`。若选 `sdk-minimal`，包根本身没有运行 API；profile composer 读取 manifest 指向的完整 `cordis.patch.yml`。[最小包入口][minimal-entry] [组合清单][minimal-patch]
3. 组合树提供 SDK 应用启动和 JSON-RPC server，再提供 Agent、Loop、Session、模型、工具与本地持久化。缺失 server 或非法 patch 按文档直接失败，不回退。[Python 指南][python-guide]
4. 初始化握手传递 cwd、provider/model、可选 reasoning effort、max tokens 与交互能力。普通活动在协议响应后没有统一任务时限；初始化与请求响应超时是独立边界。[TypeScript 客户端文档][ts-client-doc] [Python 文档][python-doc]

### 普通输入到结果

1. 高层 `Session.run()` 在发送前建立订阅，避免漏掉本次输入后的通知。
2. 字符串规范化为文本块，或保留调用方的内容块顺序，经 `session/query` 进入服务端。普通提示词走持久 inbox；底层 `session/prompt` 可绕过 slash 命令路由。
3. 持久 `agent/inbox/spliced` 回执包含 MessageId，证明输入已被接收；它不是模型开始或完成证明。
4. 客户端收集 `session.event`、`session.status`、完成通知及 subagent 血缘通知。根事件写入 `RunResult.events`，根和已知后代通知进入 `notifications/onNotification`。
5. 普通高层调用以整个 Agent 下一次 idle 为活动区间终点；根最后 assistant 文本形成 final response，最后根 turn/end kind 形成 finish reason。该区间可包含其他工作。
6. 返回或抛错前释放本次订阅。低层调用者若只用 `prompt()`，必须自行决定后续等待与事件边界。

以上流程是[TypeScript 客户端文档][ts-client-doc]、[Python 文档][python-doc]和[协议文档][protocol-doc]共同描述的文档事实。对应的客户端实现正文未读，因此这里不把它写成源码调用栈。

### 审批、问答与等待中的控制

- 启用 `approvalRequests` 后，服务端在等待 Agent 工作期间向客户端发送 `approval/request`；只有 `allowed-once` 放行单次操作。处理器失败、断连或取消不会成为隐式批准。
- 声明用户问答能力后，`user-question/ask` 带 requestId、sessionId 和原始问题批次；答案必须恰好覆盖原问题 ID。`user-question.cancelled` 让宿主释放工作，晚到答案被忽略。
- 高层等待期间必须继续读取并回答这些服务端请求。Python 文档说明问答回调在独立线程执行，关闭时给待决回调工作线程总计 0.5 秒 join 窗口；忽略取消的宿主工作可能继续存在，但晚到答案不发送到新进程。[Python 文档][python-doc]
- 协议没有运行时取消请求。结束本地等待、取消交互回调和停止整个 Agent 是三种不同动作。[协议限制][protocol-doc]

### 恢复与关闭

恢复使用原 home、Session ID 和工作区，读取持久历史、修复中断轮次并返回可继续 `run()` 的 Session；它不发送新输入，也不复活 shell、浏览器或旧问题等待。惰性 `session(id)` 不做这些持久恢复动作。[TypeScript 客户端文档][ts-client-doc] [Python 文档][python-doc]

TypeScript `close()` 按文档先请求受 `shutdownTimeoutMs` 限制的协议 shutdown，默认 1000 毫秒，再依次走 stdin EOF、SIGTERM、SIGKILL，直到进程实际退出；操作幂等，已关闭客户端不能重启。初始化握手失败且清理成功时可换入全新客户端；若初始化与清理都失败，则返回有序 AggregateError 并保留失败客户端，避免旧进程退出未明时再启动一个。Python 的精确信号阶梯本次没有源码或同等文档证据，不能直接复制过去。[TypeScript 客户端文档][ts-client-doc]

## 事实与句柄持有者

| 事实或句柄 | 持有者 | 生命周期与边界 |
| --- | --- | --- |
| 启动配置与凭证选择 | 应用调用方 | 构造客户端时提供；home/workspace 隔离与环境传递是调用方责任。 |
| 子进程与低层协议状态 | `DeepSeekHarness` 拥有的 `HarnessClient` | 延迟启动、跨调用复用、最终 close；已关闭客户端不能重启。 |
| 当前进程内 Session 句柄 | `HarnessSession` / Python `Session` | 可由 `session(id)` 惰性打开；持久恢复必须走单独 resume。 |
| 单次活动结果 | 高层 `run()` 调用 | 订阅在发送前建立、结束释放；没有独立持久 Run ID。 |
| MessageId 与 inbox 事实 | 运行时 Agent/Session 持久日志 | MessageId 标识输入；持久 splice 是接收事实。 |
| 根 Session 历史 | 运行时 Session 存储 | resume 后历史仍由存储持有；通知只报告新提交事件。 |
| 根/后代通知关联 | 客户端的 Session 树过滤与谱系记录 | TypeScript 文档说明谱系保留到运行时进程生命周期结束。 |
| 活 Agent 注册关系 | 进程内 `AgentRegistry` | 同 ID 至多一个精确 entry；`get/list` 不授予拆除能力。 |
| Agent 拆除能力 | 创建者的 `AgentHandle` 与结构性 Factory/Loop 所有者 | 普通消费者只持裸 Agent；进程外协议没有直接导出此 handle。 |
| 审批等待 | 运行时审批服务与客户端请求处理器 | 单次操作决定；断连/取消失败关闭，迟到响应不批准。 |
| 用户问题等待 | 当前运行时进程与宿主回调 | requestId 不跨重启继续使用；宿主需响应取消并清理自己的工作。 |
| 持久 home 资源 | 所选 profile 与存储插件 | profile、插件、凭据、设置、Session、附件等按组合保存，不是客户端内存的全部投影。 |

## 关键策略与代价

1. **子进程隔离换取明确边界，也带来生命周期成本。** 客户端与运行时可以用不同语言，但必须管理握手、stdio、stderr、进程退出和资源回收；这不是无部署成本的进程内调用。
2. **两层 API 同时服务简单调用与精确控制。** 高层 `run()` 提供结果聚合，低层 `prompt/request/subscribe` 保留协议控制；代价是调用方必须理解 MessageId、idle、命令完成和 RunResult 的不同语义。
3. **活动区间不是排他 Run。** 这种设计能覆盖持续 Session 与重叠工作，却不能提供严格的输入到响应因果归属。需要逐 Run 语义时必须另建关联，这是调研推断，不是来源已有功能。
4. **客户端过滤 Session 树简化服务端广播。** 根事件和后代通知可分别消费；代价是客户端要维护血缘，进程关闭前保留已发现谱系，慢消费者与内存上界本次未证实。
5. **无外部取消方法缩小协议，也扩大停止影响面。** 本地超时不停止工作，关闭 harness 又会影响整个子进程；这是长任务和多 Session 场景的重要限制。
6. **显式 profile/patch 提供可裁剪组合。** `sdk-minimal` 不继承 base，可避免共享组合后续变化隐式增加工具；代价是每项能力及依赖都要显式维护，且可信 patch 可改变安全边界或破坏协议。
7. **同版本分发降低错配，但不等于协议兼容。** Python wheel 与 TypeScript 默认解析都强调同版本；协议没有协商，预发布阶段没有旧新组合承诺。
8. **恢复只覆盖持久 Agent 事实。** 这避免把外部进程假装成可恢复状态，但调用方仍需处理外部副作用、旧交互失效和未明结果。
9. **最小组合仍需安全审查。** 持久 shell、全访问策略、附件、自动压缩和默认日志上传同时存在；“minimal”不能解释为低权限或无数据外发。

## 推断与假设

- “本来源主要提供子进程管理 SDK”是根据 SDK 家族、TypeScript/Python 文档作出的归纳；不是对仓库所有接入方式的完整否定。
- “没有远程客户端”只表示本次已读 SDK 主线不是远程网络客户端，未覆盖全部 HTTP/ACP/Web 入口。
- “没有独立 Run 句柄”限于已读客户端、协议与公开 Agent 契约；`RunResult` 这个名字不能证明存在持久 Run ID。
- 客户端行为大多是固定版本**文档事实**，不是本次逐行核对的客户端**源码事实**。高层实现、传输背压、错误映射完整分支和资源清理顺序仍需对应源码与测试。
- TypeScript 的关闭阶梯、初始化失败重试和错误类公开面不能直接推广到 Python；两种 SDK 共享协议不等于所有宿主语义一致。
- 没有从局部 API 推断自动重连、事件回放、请求去重、幂等、公平性、背压或 exactly-once。是否在其他未读层存在这些机制，本案例不作否定结论。
- 固定树中的 fake runtime 和丰富测试文件名只说明候选存在；是否构成可复用测试替身、契约覆盖是否充分，需要实际正文。
- 若正式设计需要逐请求取消、稳定版本协商、远程重连或跨语言错误等价，本来源只能提供反例和边界，不能直接提供完整机制。

## 失败、差异与覆盖限制

1. **本地正文不完整。** 固定树可核对，但 sparse/partial checkout 当前只保留少量目录。`GIT_NO_LAZY_FETCH=1` 下，Python 与多数 SDK 客户端 blob 不能从本地读取；没有为取证修改第三方仓库或隐式联网抓取对象。
2. **远程取得中途受限。** 固定 commit 的 GitHub Raw 曾成功读取 `sdk-minimal/package.json`，随后持续连接重置；GitHub Contents API 成功读取上述文档和 Python 小文件后，匿名额度耗尽。未读的高价值正文包括：
   - `packages/sdk/client/package.json` 与全部 `src/*.ts`；
   - `packages/sdk/protocol/src/*.ts` 与 `tests/transport.spec.ts`；
   - `packages/sdk/server/README.zh.md`、`src/*.ts` 与直接测试；
   - `python/sdk/src/deepseek_harness/{api,client}.py`；
   - `python/sdk/tests/` 的客户端、运行、恢复、审批、问答、关闭和 runtime 测试；
   - `packages/bundle/sdk-app/` 的正文与测试。
   这些缺口影响源码级调用流、跨语言一致性、背压、测试替身和关闭实现的判断。
3. **测试覆盖有限。** 实际只读 `sdk-minimal.spec.ts` 一份直接 SDK 测试，且未执行。其他测试名和目录只用于发现，不支持行为结论。
4. **文档与源码的证据强度不同。** 客户端与协议文档足以记录公开约定，但不能证明实现满足约定，也不能替代失败路径、并发和平台运行验证。
5. **组合范围有限。** `sdk-minimal` 的 manifest、入口、组合清单和静态测试已读；`sdk` 完整 profile、`sdk-app` 启动算法及服务端转换未展开。
6. **无运行事实。** 未验证安装、真实进程启动、stdio 分帧、取消、关闭、恢复、慢消费者、并发、资源占用、凭证处理或日志上传行为。
7. **无效果评价。** 没有 SDK 性能、兼容性、易用性、文档有效性或下游任务量化数据；候选指标不是实测结果。
8. **无版本演进结论。** 本案例只描述固定 commit，未研究其他版本、发布包实际内容、当前上游维护状态或英文翻译同步状态。

## 范围变化与停止

没有新增来源、资料类别或研究问题。阅读从 `sdk-minimal` 延伸到同一固定提交中的专用 TypeScript/Python SDK、协议包、公开 Agent 外观和 Python 官方指南，均在已确认范围内。

停止理由是：八个问题已有可区分的公共机制回答，直接相关候选已采用、排除或登记缺口；继续阅读相邻 Loop、Provider、Tools 或完整 Server 算法不能弥补客户端 blob 和运行证据缺口。远程正文访问限制与匿名 API 额度也不能通过扩大本地阅读范围消除。因此以 `explicit_gap` 性质的定向选读停止，不声明来源已完成覆盖。若后续需要源码级公共契约或测试结论，继续条件是先取得**同一固定 commit** 的上述文件正文；若需要效果或运行时保证，则另行确认受控运行环境、命令、费用和清理范围。

## 汇入专题的候选机制

1. **三种边界分开：** 进程内 `AgentRegistry/Agent/AgentHandle`、管理本地子进程的两层 SDK、共享 JSON-RPC 协议分别建模；组合 profile 不是公共调用对象。依据见[问题 1](#问题-1调用方sdk-形态与能力边界)。
2. **高层活动与低层提交并存：** `run()` 聚合活动，`prompt()` 只给 MessageId；公共文档必须分开接收、开始、结束和资源清理。依据见[普通输入到结果](#普通输入到结果)。
3. **结果不是排他 Run：** RunResult 的 idle 区间、根最后响应和最后 turn 终态可重叠包含其他工作；若需要逐 Run 语义，应另建关联。依据见[问题 3](#问题-3调用事件和失败路径)。
4. **普通输入与原生命令分型：** 同一输入外观下仍保留不同回执、命令 ID 和完成条件，不强行统一成“都等 idle”。依据见[问题 3](#问题-3调用事件和失败路径)。
5. **根事件和会话树通知分列：** 客户端血缘过滤、根事件结果和树通知各自定义；不能把实时通知直接当可回放日志。依据见[事实与句柄持有者](#事实与句柄持有者)。
6. **取消能力必须显式设计：** 内部 Agent.cancel、RPC 超时、交互取消和整个 harness 关闭不是同一能力；外部协议缺取消时应公开影响范围。依据见[审批、问答与等待中的控制](#审批问答与等待中的控制)。
7. **失败不自动授权重试：** 结构化错误、协议违例、传输关闭、本地超时和观察回调失败应与运行时副作用未明分开。依据见[问题 3](#问题-3调用事件和失败路径)。
8. **恢复不是句柄别名：** 惰性 Session、持久恢复、权限覆盖、外部进程不恢复和旧交互 ID 失效需要独立语义。依据见[恢复与关闭](#恢复与关闭)。
9. **清理先于重建：** 初始化失败后只有在旧进程清理成功时才换客户端重试；关闭需覆盖进程、订阅与回调。该具体策略来自 TypeScript 文档，跨语言推广属于候选而非事实。依据见[恢复与关闭](#恢复与关闭)。
10. **版本分发与协议协商分开：** 同版本运行时依赖可减少错配，但不能替代能力发现、版本协商和兼容矩阵。依据见[问题 4](#问题-4配置扩展错误和版本演进)。
11. **组合即信任边界：** profile、home、patch、环境、stdout、权限和日志上传共同决定安全与协议完整性；最小组合也需要审查。依据见[问题 5](#问题-5集成分发和验证支持)。
12. **评价先正确后效率：** 先检查请求/事件关联、失败分类、恢复和清理，再比较启动时延、依赖、资源与下游任务结果；无运行证据时只保留指标定义。依据见[问题 8](#问题-8sdk-效果怎样评价现有证据缺什么)。

这些机制供 AGENT-006 综合比较，不是本项目已确认的 SDK 形态、公共接口、Crate 划分或实现方案。

[sdk-group]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/sdk/README.zh.md
[ts-client-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/sdk/client/README.zh.md
[protocol-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/sdk/protocol/README.zh.md
[python-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/python/sdk/README.zh.md
[python-guide]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/user/guide/python-sdk.zh.md
[minimal-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/sdk-minimal/README.zh.md
[minimal-manifest]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/sdk-minimal/package.json
[minimal-entry]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/sdk-minimal/src/index.ts
[minimal-patch]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/sdk-minimal/cordis.patch.yml
[minimal-test]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/sdk-minimal/tests/sdk-minimal.spec.ts#L13-L92
[python-pyproject]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/python/sdk/pyproject.toml
[python-init]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/python/sdk/src/deepseek_harness/__init__.py#L1-L29
[python-errors]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/python/sdk/src/deepseek_harness/errors.py#L4-L23
[python-models]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/python/sdk/src/deepseek_harness/models.py#L8-L113
[agent-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/index.ts#L20-L460
[agent-entry]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/index.ts#L460-L545
[agent-runtime-types]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/runtime-types.ts#L20-L432
[agent-types]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/types.ts
[agent-dispatch]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/dispatch.ts
[benchmark]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/BENCHMARK.md
[license]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/LICENSE
