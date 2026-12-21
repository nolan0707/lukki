# Pi Agent SDK 案例研究

## 基本信息

- 项目名称：Pi（低层 `pi-agent-core` 与高层 `pi-coding-agent`）
- 仓库地址：https://github.com/earendil-works/pi
- 许可证：MIT，Copyright (c) 2026 Earendil Inc.，见固定版本 [LICENSE](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/LICENSE)
- commit SHA：`35690c6ded0c2f8bd5d53055694c794efd028dc0`
- 调研日期：2026-12-11
- 关联 Topic 与研究计划：[AGENT-006 Agent SDK 需求调研](../../../topics/AGENT-006-SDK-REQUIREMENTS/00-research-plan.md)
- source_id：`pi-agent`
- 状态：已完成（指本次计划内定向覆盖、候选处置和缺口登记完成，不表示固定树全部可读或来源已完整覆盖）

## 研究问题与范围

本案例回答研究计划的问题 1—8，重点是进程内软件开发工具包（SDK）的公开抽象、调用与事件语义、会话（Session）和运行（Run）的对应关系、扩展与错误、资源释放、测试支持及失效边界。允许使用固定版本的源码、测试和官方文档；不执行第三方构建、脚本、测试、服务或真实模型调用。

计划阅读范围是 `packages/agent` 的低层 Agent、直接控制循环（Loop）入口和公开类型，`packages/coding-agent` 的 SDK 工厂、AgentSession、AgentSessionRuntime、组合服务、公开文档、示例及直接相关测试。模型提供方（Provider）完整协议、Loop 控制算法、Session 存储算法、Context 投影、工具执行算法和 Runtime 内部调度只在解释 SDK 交界时涉及，不单独展开。跨语言或隔离子进程的命令行接口（CLI）集成只记录高层文档给出的入口。

覆盖方式为固定版本路径核对加定向选读。既有 [Agent Runtime 案例](agent-runtime.md)只用于定位，本案例的实际阅读和结论不继承自该文。

## 来源与永久链接

所有源码、测试和文档引用均固定到 `35690c6ded0c2f8bd5d53055694c794efd028dc0`。核心入口如下：

- 低层包：[package.json](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/package.json)、[公开导出](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/index.ts#L1-L5)、[README](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md)。
- 低层实现：[Agent](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L115-L224)、[公共类型与事件](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L33-L55)。
- 高层包：[公开导出](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/index.ts)、[SDK 工厂](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L48-L115)、[AgentSession](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L210-L343)。
- 高层组合与替换：[AgentSessionRuntime](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L74-L211)、[cwd 绑定服务](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-services.ts#L25-L79)。
- 官方文档：[SDK](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md)、[Sessions and Context](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sessions.md)、[Extensions](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md)。

计划范围不等于实际范围。`packages/coding-agent/package.json`、CLI Integration、已尝试的 SDK 示例和若干测试因本地 partial clone 缺 Blob 而未读，具体影响见“失败、差异与限制”。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对、直接相关文件定向选读。
- 官方目录或导航及读取日期：文档随固定源码树维护，不使用动态网页目录；2026-12-11 核对固定树中的 `docs/` 与 `examples/sdk/`。
- 固定版本目录或树清单：2026-12-11 用 `git show` 核对 commit 和 `packages/`。顶层包含 `agent/`、`ai/`、`chord/`、`codemode/`、`coding-agent/`、`durable/`、`env/`、`evals/`、`mcp/`、`schema/`、`telemetry/`、`tui/`；本次只展开 `agent/` 与 `coding-agent/` 的 `src/`、`test/`、`docs/`、`examples/sdk/` 及包说明。
- 目录不可用时的发现方法与覆盖限制：固定树可列出，但本地部分克隆（partial clone）的部分文件内容对象（Blob）未物化。保持 `GIT_NO_LAZY_FETCH=1`，未联网抓取；树中存在不能解释为正文已读。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/agent/package.json` | 1、5 | 采用 | 全文；包名、版本、ECMAScript 模块（ESM）导出、Node 要求、依赖和发布文件。 |
| `packages/agent/src/index.ts` | 1、2 | 采用 | 全文；确认根入口导出 Agent、Loop、proxy、类型和默认 stream 函数设置器。 |
| `packages/agent/src/types.ts` | 2、3、4 | 采用 | 全文；状态、事件、工具和请求扩展交界。 |
| `packages/agent/src/agent.ts` | 2、3、4、6 | 采用 | 全文；有状态外观、并发准入、监听者结算、失败和取消。 |
| `packages/agent/README.md` | 1—6 | 采用 | 全文；公开用法、事件顺序、队列、取消和直接 Loop 的观察语义。 |
| `packages/agent/src/agent-loop.ts` | 3 | 排除 | 不展开 Loop 算法；只采用公开导出、类型和 README 中的直接 Loop 契约。 |
| `packages/agent/src/proxy.ts` 及传输实现 | 1、4 | 排除 | 与本次 Session 外观比较无直接增量，不展开代理或 Provider 协议。 |
| `packages/coding-agent/package.json` | 1、5 | 排除（无法取得） | 固定树存在，但重复 `git show` 均为 `fatal: bad object`；高层包版本、engines、依赖和 exports/files 保留缺口。 |
| `packages/coding-agent/src/index.ts` | 1、2、4、5 | 采用 | 全文；实际公共导出远大于最小 Session 工厂。 |
| `packages/coding-agent/src/core/sdk.ts` | 1—4 | 采用 | 全文；默认组合、注入点、历史恢复、模型回退和 Provider 扩展安装。 |
| `packages/coding-agent/src/core/agent-session.ts` | 2—6 | 采用（定向） | 阅读公开事件与配置、构造、订阅、事件转发、输入、运行、取消、释放、扩展绑定和结果访问区段；未声称全文覆盖。 |
| `packages/coding-agent/src/core/agent-session-runtime.ts` | 2、3、6 | 采用 | 全文；当前 Session 替换、取消、重绑定和退出顺序。 |
| `packages/coding-agent/src/core/agent-session-services.ts` | 1、2、4、5 | 采用 | 全文；cwd 绑定服务、Session 创建分离和结构化诊断。 |
| `packages/coding-agent/docs/sdk.md` | 1—8 | 采用 | 全文；进程内定位、最小调用、事实持有者、事件、配置、示例和 CLI 替代入口。 |
| `packages/coding-agent/docs/sessions.md` | 2、3、6 | 采用 | 全文；持久 Session、分支、ephemeral 和导出敏感性。 |
| `packages/coding-agent/docs/extensions.md` | 4、6 | 采用（定向） | 阅读 1—140、252—256、971—1052、3277—3296 行；只支持信任、安全、资源清理、工具交界和错误语义，不是全文覆盖。 |
| `packages/coding-agent/docs/cli-integration.md` | 1、4 | 排除（无法取得） | 固定树存在但 Blob 缺失；只保留 `sdk.md` 对替代入口的说明，不补写 print/JSON/RPC 细节。 |
| `examples/sdk/README.md`、`01-minimal.ts`、`05-tools.ts`、`06-extensions.ts`、`11-sessions.ts`、`12-full-control.ts`、`13-session-runtime.ts` | 2、5、6 | 排除（无法取得） | 已逐项尝试，均因 Blob 缺失未读。 |
| 其余 `02`—`04`、`07`—`10`、`14-codemode-mcp.ts` 示例 | 5、6 | 排除 | 目录筛查后未选读；已读 SDK 文档足以支持本次交界结论，但示例代码细节未覆盖。 |
| `packages/agent/test/agent.test.ts` | 3、5、6 | 采用（定向） | 阅读 331—360、362—433、435—471、473—536、710—784、1109—1153、1177—1228 行正文。 |
| `packages/coding-agent/test/agent-session-concurrent.test.ts` | 3、5、6 | 采用（定向） | 阅读 1—175、429—481、483—629 行正文，覆盖运行中输入和持久化顺序预期。 |
| `packages/coding-agent/test/agent-session-retry.test.ts` | 3、5、6 | 采用（定向） | 阅读 162—323 行正文，覆盖延迟监听者、自动重试和工具调用后的结算预期。 |
| `packages/coding-agent/test/agent-session-runtime-events.test.ts` | 3、4、5、6 | 采用（定向） | 阅读 29—220 行正文，覆盖替换事件、取消和旧扩展上下文失效预期。 |
| `sdk-session-manager.test.ts`、`sdk-stream-options.test.ts`、`sdk-client-identity.test.ts` | 2、4、5 | 排除（无法取得） | Blob 缺失，未以测试名代替正文证据。 |
| `model-runtime-test-utils.ts`、`utilities.ts` | 5 | 排除（无法取得） | Blob 缺失；faux provider 和共享测试资源加载器的具体实现未覆盖。 |
| 其他包、完整 Provider、Session 存储、Context、Tools 和 Durable 资料 | 非目标 | 排除 | 与 SDK 公共契约无直接增量，或属于明确非目标。 |

本次只在同一来源、已确认的资料类型内补读直接相关文件，没有新增来源、资料类别或研究问题。

## 术语与阅读约定

- **低层 Agent**：`@earendil-works/pi-agent-core` 中的 `Agent`，持有内存消息、工具、当前模型、队列和活动运行。它是有状态控制对象，不负责持久 Session。
- **直接 Loop**：`agentLoop()` / `agentLoopContinue()` 返回的事件流。它让调用方自行组织闭环；事件流是观察通道，不提供 `Agent` 的异步监听者结算屏障。
- **Turn**：低层一次 assistant 响应及由它引起的工具处理。一个低层 run 可以有多个 Turn。
- **低层 run**：从 `Agent.prompt()` 或 `continue()` 启动，到 `agent_end` 及其异步监听者结算结束的一次活动。
- **高层 Run**：本文为方便比较使用的称呼，对应 `AgentSession._startRun()` 到 `agent_settled` 的活动区间。它可包含重试、压缩恢复、队列续跑和多个低层 run，不是源码中独立的公共 `Run` 类。
- **SessionManager**：高层持久或内存条目树（entry tree）及当前叶节点（active leaf）的管理者，也是已最终确定的模型上下文（finalized model context）的权威持有者。
- **AgentSessionRuntime**：当前 `AgentSession` 与当前工作目录（cwd）绑定服务的替换层，负责切换、恢复、分叉和安全拆除；不是跨 Session 调度器。
- **扩展（extension）**：装入 Pi 进程的 TypeScript 模块，可监听生命周期、注册工具和命令、修改请求或结果、调用宿主用户界面（UI）。它与宿主同权限，不是沙箱插件。
- **settled**：本文译为“自动活动已结算”。高层 `agent_settled` 表示 Pi 不会因当前 Run 自动继续，不等于进程资源已经释放。

测试部分只记录固定版本测试正文表达的静态预期。没有执行测试，因此下文不写“测试通过”或“实测发生”。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| `LICENSE` | 全文 | 文档事实 | MIT 许可证和版权行。 |
| `packages/agent/package.json` | 全文 | 文档事实 | `1.8.0`、ESM、根导出、Node `>=22.19.0`、两个同版本内部依赖。 |
| `packages/agent/src/index.ts` | 全文 | 源码事实 | 低层公开导出入口。 |
| `packages/agent/src/types.ts` | 全文 | 源码事实 | `StreamFn`、`AgentState`、`AgentEvent`、工具 hook 和请求扩展类型。 |
| `packages/agent/src/agent.ts` | 全文 | 源码事实 | 配置、内存状态、单活动 run、订阅背压、失败、取消和 reset。 |
| `packages/agent/README.md` | 全文 | 文档事实 | 三种使用层级、事件顺序、异步监听者屏障、队列和取消示例。 |
| `packages/coding-agent/src/index.ts` | 全文 | 源码事实 | 高层公开导出覆盖 Session、Runtime、配置、资源、工具、扩展、模式和 UI。 |
| `packages/coding-agent/src/core/sdk.ts` | 全文 | 源码事实 | 默认服务、历史恢复、模型回退、低层 Agent 组装和扩展请求交界。 |
| `packages/coding-agent/src/core/agent-session.ts` | 210—343、431—590、1126—1290、1479—1539、1570—1578、1980—2030、2200—2455、2664—2690、3476 起的绑定区段、4564 起的结果访问区段 | 源码事实 | 高层事件、运行准入、通知与持久化顺序、取消、释放和文本结果读取。 |
| `packages/coding-agent/src/core/agent-session-runtime.ts` | 全文 | 源码事实 | Session 替换、取消、shutdown、invalidate、rebind 和凭证写入结算。 |
| `packages/coding-agent/src/core/agent-session-services.ts` | 全文 | 源码事实 | 服务创建与 Session 创建分离，诊断返回，内部模型刷新禁用网络。 |
| `packages/coding-agent/docs/sdk.md` | 全文 | 文档事实 | Node.js/Bun 进程内定位、最小生命周期、事件边界、配置和示例索引。 |
| `packages/coding-agent/docs/sessions.md` | 全文 | 文档事实 | Session 持久化、分支和敏感导出边界。 |
| `packages/coding-agent/docs/extensions.md` | 候选表所列四个区段 | 文档事实 | 同进程权限、工具阻断、资源关闭和扩展错误策略。 |
| 四个已采用测试文件 | 候选表所列行段 | 源码事实 | 静态测试预期：错误事件、监听者屏障、取消、迟到更新、并发拒绝、重试、持久化和替换顺序。 |

## 运行验证

未运行。研究计划不授权第三方构建、脚本、测试、网络服务或真实模型调用；本案例只执行固定 commit 的只读 Git 检查。没有安装依赖，没有产生 API 费用，也没有测试原始输出。

因此，文档中“示例随仓库做类型检查”的陈述只作为文档事实保留，不能转换为本研究的类型检查或运行结论。事件顺序、重试、取消和替换行为均来自实现与测试正文的静态阅读。

## 对研究问题的回答

### 1. 调用方与能力边界

Pi 在本固定版本中提供两种进程内 TypeScript 抽象。低层包面向需要自行持有上下文、工具、事件处理和持久化的嵌入方；高层包面向希望复用 Pi 产品能力的 Node.js/Bun 应用，直接访问 agent、sessions、tools、models 和 resources。跨语言或隔离子进程被文档引向 CLI Integration，而非这个 TypeScript SDK（[sdk.md 1—20](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md#L1-L20)）。

`AgentSessionRuntime` 仍属于进程内组合层。它替换当前 Session 及其 cwd 服务，不提供远程客户端、跨进程句柄或跨 Session 容量调度。CLI Integration 正文未读，不能进一步判断其协议或进程语义。

### 2. 公开领域对象与操作

低层公开 `Agent`、`AgentState`、`AgentMessage`、`AgentEvent`、`AgentTool`、`AgentLoopConfig` 和直接 Loop 函数。核心操作是 `prompt`、`continue`、`steer`、`followUp`、`subscribe`、`abort`、`waitForIdle`、状态与队列访问、模型和工具修改；完整文件中没有持久 Session 恢复或专门 dispose/close 契约（[agent.ts 194—224](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L194-L224)、[index.ts 1—5](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/index.ts#L1-L5)）。

高层公开 `createAgentSession()`，返回 `{ session, extensionsResult, modelFallbackMessage? }`。配置可以注入 cwd、agentDir、ModelRuntime、模型、thinking level、工具、ResourceLoader、SessionManager 和 SettingsManager；缺省时创建文件设置、持久 Session、默认资源和默认工具（[sdk.ts 48—115](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L48-L115)、[sdk.ts 191—215](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L191-L215)）。

高层没有独立公共 `Run` 句柄或结构化 `RunResult`。`prompt()` 返回 `Promise<void>`，结果通过事件、`session.messages` 或 `getLastAssistantText()` 读取。`PromptDisposition` 的 `handled | queued | started`（已处理、已排队、已开始）经 `preflightResult` 回调提供给远程过程调用（RPC）内部接入，不是 `prompt()` 返回值，也未携带公共请求 ID（[agent-session.ts 325—340](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L325-L340)、[agent-session.ts 2200—2249](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2200-L2249)）。

公共面也没有与内部模型隔离：`AgentSession` 暴露 `readonly agent`、`sessionManager`、`settingsManager`，包根还导出大量工具、配置、Provider、模式和 UI 类型。这是宽泛的产品内嵌 API，不是稳定子集或版本化外部协议的证据（[index.ts 6—25](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/index.ts#L6-L25)、[index.ts 256—330](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/index.ts#L256-L330)）。

### 3. 调用、事件和失败语义

低层同一 `Agent` 只允许一个 active run；活动中再次 `prompt()` 或 `continue()` 会拒绝。`subscribe()` 监听者按注册顺序逐个 `await`，所以 `agent_end` 虽是最后一个 Loop 事件，`prompt()` 和 `waitForIdle()` 仍等待该事件的异步监听者（[agent.ts 275—285](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L275-L285)、[agent.ts 517—565](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L517-L565)、[README 185—200](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md#L185-L200)）。慢监听者因此形成背压，也会推迟整个 run 的完成。

高层把结算拆成两个可观察点：`agent_end` 只结束一个低层 run，后续仍可能自动恢复或处理队列；`agent_settled` 才表示当前自动活动停止（[sdk.md 72—94](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md#L72-L94)）。`prompt()` 对已接受的运行等待包括自动重试在内的结束，但不返回结果对象。

运行中输入必须显式选择 `streamingBehavior: "steer" | "followUp"`；未选择时拒绝，而不是猜测顺序。直接 `steer()` / `followUp()` 可返回 `handled | queued`。文档还明确同一 tick 的两个 prompt 在后一个准备期间可能遇到前一个已启动，仍按这条规则处理（[sdk.md 62—66](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md#L62-L66)、[agent-session.ts 2310—2455](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2310-L2455)）。

高层公共监听者类型返回 `void`，`_emit()` 同步通知，不等待公共 Promise。内部 AgentSession 监听者则先等待扩展处理，再发公共通知，最后在 `message_end` 分支写入 SessionManager。因此，公共监听者看到 `message_end` 时不能据此断言持久化已完成（[agent-session.ts 254—254](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L254-L254)、[agent-session.ts 1126—1178](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1126-L1178)、[agent-session.ts 1190—1260](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1190-L1260)）。

低层执行器异常由 `runWithLifecycle()` 捕获，`handleRunFailure()` 生成失败 assistant 消息并走完终态事件，再清理 active run；这不同于简单地把模型错误作为 `prompt()` rejection 暴露。直接准入错误仍会拒绝。固定测试 331—360 行的静态预期也是最终 assistant `stopReason="error"`、`errorMessage="provider exploded"`（[agent.ts 517—565](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L517-L565)、[agent.test.ts 331—360](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent.test.ts#L331-L360)）。

已读证据没有公共请求去重、事件重放、断线重连或 exactly-once 契约。Session 历史恢复也不等于中断 Run 自动续跑；不能把二者合并。

### 4. 配置、扩展、错误和版本演进

低层提供 `transformContext`、`convertToLlm`、`prepareRequest`、`prepareNextTurn`、`finishTurn`、工具前后 hook 和动态 `getApiKey` 等交界。`beforeToolCall` 可阻断，`afterToolCall` 可改写结果；`terminate` 只有当前批次所有最终结果都要求终止时才提前停止（[types.ts 66—193](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L66-L193)）。

高层工厂在此基础上安装 Provider payload、header、response 和 stream-event 扩展，包装上下文转换与图片过滤，并传入 Session ID、重试和缓存预热（cache warming）。文件顶部调用 `setDefaultStreamFn(streamSimple)`，保留旧扩展省略 streamFn 的运行时兼容路径；低层包本身不导入这个高层兼容入口（[sdk.ts 46—46](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L46-L46)、[sdk.ts 296—455](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L296-L455)）。

扩展与 Pi 同进程、同操作系统权限，可读取 prompts、tool calls、文件、凭证和 Session 历史，只能加载可信来源。`tool_call` 可修改输入或阻断；扩展修改输入后不会重新验证。一般扩展错误记录后继续，`tool_call` 错误按失败即阻断（fail-safe）处理，工具执行异常转成给模型的错误结果（[extensions.md 3—19](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L3-L19)、[extensions.md 973—988](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L973-L988)、[extensions.md 3277—3282](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L3277-L3282)）。

低层 manifest 给出包版本 `1.8.0` 和 Node 要求，但本次未读到 SDK 弃用政策、协议版本协商或旧 SDK 与新 Server 的组合规则。高层 manifest 和 CLI Integration 缺失，不能补写这些兼容语义。

### 5. 集成、分发和验证支持

低层包是 ESM，发布 `dist` 与 README，根入口指向生成的 JS 和声明文件；依赖固定到同版本 `pi-ai`、`pi-schema`，Node 要求 `>=22.19.0`。高层文档支持 Node.js/Bun，并提供最小示例和示例索引，但高层包分发字段未读。

测试替身主要通过注入模型流函数（`streamFn`）或可控 assistant 事件流、内存 SessionManager/AuthStorage、临时 SettingsManager、可控的伪 Provider（faux provider）和可控延迟屏障（deferred barrier）构造。低层测试正文表达了异步监听者屏障、AbortSignal、迟到工具 update 忽略和单 active run 的预期；高层测试表达了慢扩展下的持久化顺序、重试后等待工具结束和 Runtime 替换事件的预期（[agent.test.ts 362—536](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent.test.ts#L362-L536)、[agent-session-concurrent.test.ts 483—629](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/agent-session-concurrent.test.ts#L483-L629)、[agent-session-retry.test.ts 237—323](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/agent-session-retry.test.ts#L237-L323)）。

共享测试工具 Blob 缺失，不能说明 faux provider 的完整能力。上述测试均未执行，也没有跨语言契约测试、性能或真实 Provider 验证结论。

### 6. 使用场景与主要失效模式

- **一次性任务**：最小路径是创建、订阅、await prompt、读取最后文本、finally dispose。`getLastAssistantText()` 会跳过没有文本的失败、中止或纯工具回复，因此调用方不能只凭返回值区分所有失败（[agent-session.ts 4564 起](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L4564-L4585)）。
- **持续会话**：SessionManager 默认持久保存 entry 树和 active branch，切换分支不删除旧分支。`--no-session` 的 ephemeral 模式退出后不可恢复。导出或分享可能包含提示词、模型响应、工具参数、命令输出、文件内容和扩展消息，需要调用方审查敏感信息（[sessions.md 64—76](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sessions.md#L64-L76)）。
- **交互与无人值守**：扩展可请求 `ctx.ui` 交互；print/JSON 模式没有 UI，相关方法不会提供人工回答。无人值守宿主必须提供适合模式的交互策略，不能把终端审批当成核心 SDK 自带能力（[extensions.md 3287—3296](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L3287-L3296)）。
- **多调用方**：单 Session 的单活动 Run 和显式队列规则避免本地并发准入含混，但没有跨 Session 公平性、全局容量或多租户证据。
- **进程与恢复**：进程内对象失效、旧订阅未重绑、同步 dispose 未等 active work、扩展同权限读取敏感数据，是已读机制直接可见的失效面。断线重连和远程重复副作用不属于当前已读 SDK 契约。

### 7. 可汇入需求分析的机制

本来源支持后续讨论这些需求方向，而不是替本项目确定 API：区分低层执行与产品 Session 外观；区分请求准入、低层结束、自动活动结算和资源释放；让运行中输入显式选择语义；把瞬时通知与持久事实分开；为 Session 替换定义旧句柄失效和重绑定；让宿主注入交互、资源和持久化实现；提供可控模型流和内存存储测试替身；明确扩展信任与敏感信息边界。

正式需求还需结合其他来源和项目约束，不能由 Pi 的 TypeScript 方法集直接推出本项目必须有同名对象。

### 8. 效果评价证据

本来源没有 SDK 性能、兼容性、开发者易用性或下游任务效果的量化结果。可以静态检查的候选项包括：公开导出是否与文档入口一致、关键生命周期是否有可观察事件、运行中输入是否拒绝含混调用、替换后旧上下文是否失效，以及是否提供可控模型流和内存存储等注入点。这些注入点能否驱动关键路径，需要运行契约测试验证。文档最小示例和示例索引可作为集成实验样本，而不是已验证效果。

若后续评价，应分别记录契约测试通过率、集成任务完成情况、错误诊断充分性和开发者评价，不能用 API 数量、示例数量或一次下游任务成功推断 SDK 质量。本案例不提供阈值或因果结论。

## 技术方案系统分析

### 1. 实现定位与分层

低层实际上有三个使用层级：直接 `agentLoop` / `agentLoopContinue`、有状态 `Agent`、由 coding-agent 提供的 `AgentSession`。前两者属于通用包，第三者把模型、认证、设置、资源、持久 Session、扩展和交互组合为产品外观。`AgentSessionRuntime` 再负责“当前 AgentSession + cwd 服务”的整体替换。

直接 Loop 的事件流只保证观察顺序，不等待调用方异步处理；需要消息处理屏障时使用 `Agent`。这使低层闭环可以独立成立，同时把持久化、恢复和资源所有权留给上层（[README 534—567](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md#L534-L567)）。

### 2. 端到端控制流

高层主路径可按以下顺序还原：

```text
createAgentSession(options)
  → 创建或注入 ModelRuntime / SettingsManager / SessionManager / ResourceLoader
  → 从 SessionManager.buildSessionContext() 恢复消息，选择模型与 thinking level
  → 创建低层 Agent，安装上下文转换和 Provider 扩展
  → 创建 AgentSession，并注册内部异步 Agent 监听者

session.subscribe(publicListener)
session.prompt(text, options)
  → 识别扩展命令，执行 input hooks、skill/template expansion、认证与 busy 准入
  → 忙时按 streamingBehavior 拒绝或进入 steer/followUp 队列
  → _startRun() 先把高层 Run 标为活动，再执行 before_agent_start 等准备
  → agent.prompt(messages)
  → 模型流事件、工具事件、message_end
  → 内部等待扩展处理 → 同步公共通知 → SessionManager 持久化完成消息
  → agent_end（带 willRetry）
  → 按需自动重试、压缩恢复、低层 continue、队列续跑、before-settle 续跑
  → agent_settled：等待扩展 → 公共通知 → deferred actions → 解除 idle waiter
  → prompt() 返回；调用方读取消息或最后文本
```

工厂恢复历史时把 `buildSessionContext()` 的消息放入 `Agent.initialState.messages`，尝试恢复模型和 thinking level，失败可返回 `modelFallbackMessage`。`SessionManager.sessionId` 同时传给低层 Agent 作 Provider 缓存关联（[sdk.ts 198—249](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L198-L249)、[sdk.ts 403—479](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L403-L479)）。

`_startRun()` 的活动标记覆盖准备阶段，准备失败会清 busy 并重抛。最后 busy 检查到置位之间没有 `await`，配合运行中输入规则处理同 tick 双启动（[agent-session.ts 1980—2030](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1980-L2030)、[agent-session.ts 2200—2249](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2200-L2249)）。

### 3. 状态与事实流

| 对象或事实 | 持有者 | 生命周期与边界 |
| --- | --- | --- |
| 当前模型、工具、内存 messages、流式消息、pending tool calls、errorMessage | 低层 `Agent.state` | 随 Agent 存在；每次 run 从当前状态建立上下文快照和 Loop 配置。 |
| steering / follow-up 队列 | 低层 Agent；高层另维护可观察队列状态 | 真正入队时两侧同步更新；低层继续策略决定何时消费。 |
| finalized model context、entry 树、active leaf | `SessionManager` | 默认持久，也可注入内存实现；直接写 `agent.state.messages` 不替换持久上下文。 |
| 当前高层 Run、重试、压缩、队列续跑、扩展运行时 | `AgentSession` | 从 `_startRun` 到 `agent_settled`；可嵌套多个低层 run。 |
| 模型、认证和待写凭证 | `ModelRuntime` | Runtime 退出时等待 credential writes，避免 refresh token 已用而新凭证未保存。 |
| 设置与资源发现 | `SettingsManager`、`ResourceLoader` | 可由宿主注入；默认实现读取 cwd/agentDir 相关文件与资源。 |
| 当前 Session 和 cwd 绑定服务 | `AgentSessionRuntime` | 替换时拆除旧对象、创建新对象并重绑；不是全局 Session 注册表。 |
| 公共瞬时事件 | 当前订阅者 | 没有已读的重放日志契约；持久事实应从 SessionManager 读取。 |

低层 `createContextSnapshot()` 对 messages/tools 做顶层数组复制，`createLoopConfig()` 在每次运行时读取当前模型、工具、identity、sessionId 和回调。这是进程内快照，不是不可变持久版本（[agent.ts 469—515](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L469-L515)）。

公共 SDK 没有把内部类型序列化成独立外部协议。高层的 `convertToLlm` 是把 Agent 消息投影为模型请求消息，并可过滤图片；Provider payload/header 扩展也是模型请求交界，不等于对外 SDK 类型转换（[sdk.ts 296—403](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/sdk.ts#L296-L403)）。

### 4. 关键策略及归属

- **并发准入**：低层由 `activeRun` 拒绝第二个 run；高层在准备和启动阶段维护 busy，并要求运行中输入选择 steer/followUp。
- **事件背压**：低层等待所有异步监听者；高层内部扩展监听者进入运行和持久化顺序，公共监听者只同步通知。
- **重试与恢复**：高层 AgentSession 负责自动重试、压缩恢复和 before-settle 续跑；低层只执行当前 run。历史恢复由工厂和 SessionManager 完成。
- **工具策略**：低层提供顺序或并行执行、工具 hook 和队列；高层扩展可审批、修改或阻断。具体工具算法不在本案例范围。
- **取消**：低层 `abort()` 只触发当前 AbortController，调用方另等 `waitForIdle()`。高层 `abort()` 同时取消 retry、compaction、branch summary、before-settle 和低层 Agent，再等待 idle（[agent.ts 346—360](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L346-L360)、[agent-session.ts 2664—2690](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2664-L2690)）。
- **替换**：Runtime 在 before_switch/before_fork 允许取消；未取消时按 abort → `session_shutdown` → beforeSessionInvalidate → dispose 拆除旧 Session，再创建新实例、rebind 和执行 withSession（[agent-session-runtime.ts 152—211](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L152-L211)、[agent-session-runtime.ts 215—281](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L215-L281)）。
- **超时与预算**：本次只读取了直接 SDK 交界，没有核对完整超时、费用预算或跨 Session 调度策略，不能作肯定结论。

### 5. 方案如何解决问题

单 active run 和显式运行中输入让同一 Session 的消息顺序不依赖调用方猜测。低层异步监听者屏障让上层能在工具预检和 run 完成前处理消息；高层再利用这个屏障，让扩展处理和 SessionManager 写入进入同一有序路径。固定测试的静态预期还覆盖了慢 `emitMessageEnd` 下 system/user/assistant/toolResult/system/assistant 的 entry 顺序。

`agent_end` 与 `agent_settled` 分离，避免把一次模型循环结束误当成所有自动工作结束。Runtime 把替换过程中的取消、扩展 shutdown、上下文失效和重绑定集中起来，减少宿主只替换对象而留下旧订阅或后台工作的机会。服务创建返回 `{ type, message }` 诊断，而不是由核心能力打印或退出（[agent-session-services.ts 21—27](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-services.ts#L21-L27)）。

### 6. 代价、替代路径与边界

**调研推断：**低层等待监听者换来有序结算，代价是一个慢监听者可以拖住 prompt、idle 和工具后续阶段。直接 Loop 是替代路径，它去掉这层背压，但要求调用方自行建立消息处理和持久化屏障。

**调研推断：**高层内部扩展等待有利于一致持久化，却把扩展延迟纳入 Run 结算；公共监听者不等待，又使“看到事件”和“事实已保存”成为两个不同观察面。宿主若需要持久化确认，不能只依赖公共 `message_end`。

**调研推断：**宽泛导出和直接暴露内部对象降低产品功能复用成本，也扩大兼容面和宿主耦合。它适合同仓库、同语言、同进程集成，不足以证明这些类型适合作为远程稳定协议。

**源码事实：**`AgentSession.dispose()` 是同步清理，会发起 abort、失效扩展上下文、断开 Agent、清监听者和资源，但不等待 active run。`AgentSessionRuntime.dispose()` 是异步 teardown，并额外等待 `settleCredentialWrites()`。直接 dispose 与 Runtime 安全退出不能混作同一保证（[agent-session.ts 1503—1539](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1503-L1539)、[agent-session-runtime.ts 443—456](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L443-L456)）。

**源码事实：**替换在旧 Session 拆除后创建新实例，创建失败会向上传播；已读代码没有旧 Session 自动恢复承诺。替换后旧订阅和旧扩展 context 属于旧实例。**调研推断：**宿主必须重绑，这降低状态混用的可能，也增加了替换失败和重绑定遗漏的处理成本。

**文档事实：**SDK 默认不加载 CLI 的 codemode、tool_search 和模型上下文协议（MCP）内建扩展，需要显式加入 ResourceLoader；MCP 在 `session_start` 连接，因此还要调用 `bindExtensions()`（[sdk.md 96—116](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md#L96-L116)）。**调研推断：**默认文件配置、凭证和资源发现减少样板，也把宿主环境、信任与敏感数据边界带入 SDK。

## 推断与假设

1. **推断：**低层适合作为本项目研究“能力库”和“产品外观”分离的对照，因为持久化与 Session 生命周期确实位于高层；但不能据此认定所有项目都应拆成两个包。
2. **推断：**公共 SDK 若没有独立 Run 句柄，必须用清晰的调用 Promise、事件和查询组合补足状态观察；Pi 的做法是一种可行路径，也暴露了结果关联和错误读取需要额外约定的问题。
3. **推断：**公共同步事件与内部异步持久化分离时，外部协议需要另行定义确认点，否则调用方容易把通知误当持久事实。
4. **假设，未验证：**慢公共监听者若在回调内自行启动异步工作，其实际背压和异常表现取决于宿主调度；本研究没有运行实验，不给出时序保证。
5. **假设，未验证：**真实 Provider、文件系统和 OAuth 环境下的失败与清理顺序需要受控集成测试；静态源码不能证明所有外部资源都能及时停止。

## 失败、差异与限制

1. 本地仓库是 partial clone。`packages/coding-agent/package.json`、`docs/cli-integration.md`、七个已尝试示例、三个 sdk 测试和两个共享测试工具返回 `fatal: bad object`。固定树路径可确认存在，正文不可确认。
2. 因高层 manifest 缺失，不能给出高层包版本、engines、依赖、exports/files；因 CLI Integration 缺失，不能描述本地子进程或 RPC 的具体契约。
3. `AgentSession` 和 `extensions.md` 是定向区段阅读，不是全文覆盖；未读部分可能包含更多配置、错误分支和模式差异。
4. 未读直接 Loop 和 Provider 实现，未展开 Session 存储、压缩、工具、认证或凭证算法。这里只记录它们与 SDK 的交界。
5. 没有执行构建、测试、示例或真实模型，没有运行时性能、兼容性、资源回收或恢复结论。
6. 没有读到公共请求 ID、重复请求去重、事件重放、断线重连、跨进程恢复、协议版本协商或 exactly-once 证据。这表示当前覆盖无法支持这些保证，不是证明整个项目绝无相关机制。
7. 已读源码支持历史 Session 恢复，不支持把它写成中断 Run 的自动恢复。进程崩溃后的未知结果和副作用边界仍未解决。
8. 固定版本只代表该 commit；不能与最新文档或其他版本混用。

## 范围变化与停止

没有新增来源、资料类别或研究问题。补读的 services、sessions 和 extensions 区段都属于原计划内同一来源的直接相关资料，只用于补齐组合、事实持有和扩展边界。

停止理由：固定 `packages/` 树和计划内直接候选已筛查；采用、排除与 Blob 缺口均可核查；低层与高层入口、端到端调用、事件与事实流、失败、取消、替换、释放和测试替身已有能支持专题比较的证据。继续阅读同类工具或 Provider 细节不会改变本次抽象分层和生命周期结论，且会进入非目标。缺失 Blob 保持明确缺口，因此 outcome 应是 `explicit_gap`，不是完整覆盖。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，完整实现链见“技术方案系统分析”：

1. **按调用方分层而非只按功能拆包**：比较低层直接 Loop、有状态 Agent、产品 AgentSession 和 Session 替换层，分别记录调用方承担的状态与资源责任。
2. **明确逻辑阶段**：区分请求 handled/queued/started、低层 `agent_end`、高层 `agent_settled`、idle 和 dispose，避免用一个“完成”覆盖不同保证。
3. **显式运行中输入**：忙时要求调用方选择 steer 或 followUp；不选择就拒绝，避免并发输入被隐式重排。
4. **区分观察与事实**：公共 `message_end` 通知先于持久化完成，SessionManager 才是 finalized context 权威；综合时需要定义结果查询和持久确认边界。
5. **把背压作为契约选择**：低层等待异步监听者，高层公共通知不等待；两种路径在有序性、延迟和宿主责任上不同。
6. **分别定义取消和释放**：AbortSignal、等待 idle、同步 dispose、Runtime 异步 teardown 和凭证写入结算是不同步骤。
7. **为替换定义句柄失效与重绑定**：旧订阅、旧扩展上下文和 cwd 服务不能自动视为新 Session 的有效句柄；替换取消与创建失败也需单独处理。
8. **区分历史恢复和活动 Run 恢复**：恢复持久消息不自动推出中断工作的续跑、事件重放或副作用去重。
9. **把扩展信任和宿主交互纳入 SDK 边界**：同进程扩展具有同权限；工具阻断、UI 能力、模式差异和资源 shutdown 需要显式交界。
10. **提供可控测试替身**：可控 stream、内存 Session/Auth、临时设置和 deferred barrier 可以确定性表达事件与生命周期预期，但仍需运行契约测试验证真实实现。
11. **不要把进程内产品导出直接当远程协议**：Pi 高层直接暴露内部对象和 Provider 类型，适合作为公共面耦合与信息转换边界的对照，不是本项目外部协议方案。
12. **评价保持分层**：静态契约检查、集成任务、开发者评价和下游效果分别计量；本来源只能支持前两类测试设计线索，不能提供量化质量承诺。
