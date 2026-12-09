# Pi Agent：Agent Tools 案例研究

## 基本信息

- 项目名称：Pi Agent
- 仓库地址：https://github.com/earendil-works/pi
- 许可证：MIT，见固定版本 [`LICENSE`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/LICENSE)
- commit SHA：35690c6ded0c2f8bd5d53055694c794efd028dc0
- 核心包：`@earendil-works/pi-agent-core` 1.8.0，见 [`packages/agent/package.json`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/package.json)
- 调研日期：2026-12-09
- 关联 Topic 与研究计划：[AGENT-003：Agent Tools 需求调研](../../../topics/AGENT-003-TOOLS-REQUIREMENTS/00-research-plan.md)
- source_id：pi-agent
- 状态：已完成，保留明确缺口。这里只表示本案例的覆盖动作、候选处置和证据边界已经记录，不代替 Topic 权威状态，也不表示运行验证完成。

## 研究问题与范围

本案例回答已确认计划中的五个研究问题，重点核对工具类型、参数校验、执行入口、执行结果、扩展钩子、并发和取消。覆盖方式是固定版本路径核对加直接相关文件的定向阅读。

计划内范围分两层：

1. `packages/agent/`：低层工具契约、声明与可执行集合的关系、参数校验、批次执行、结果关联、事件、取消和有状态 `Agent` 包装。
2. `packages/coding-agent/`：只读直接影响通用 Tools 契约的注册表、工具有状态包装、曝光策略、扩展准入和嵌套调用交界。

为核对核心实际调用的校验和声明算法，补读了同一固定版本、同一已允许源码与测试资料类别中的 `packages/ai/src/types.ts`、`packages/ai/src/utils/validation.ts`、`packages/ai/src/utils/transcript.ts` 及对应测试。这些文件是核心直接依赖的实现，不因此展开完整 Provider 研究。

非目标保持计划原样：不展开 read、bash、edit 等具体工具生态，不展开完整 MCP、codemode、Provider、Loop、Session、Durable、UI 或权限产品，也不把 coding-agent 的产品策略直接当成低层核心要求。既有 [Loop 案例](README.md) 和 [Session 案例](agent-session.md) 只用于定位入口，本文所有 Tools 行为均重新关联本案例实际阅读的固定版本证据。

本案例没有覆盖模型服务已经执行的工具，也没有展开外部协议工具的服务端执行过程。因此，本地可执行工具的结论不能直接外推到这两类工具。

## 来源与永久链接

源码、测试和随仓库发布的官方文档均固定到 `35690c6ded0c2f8bd5d53055694c794efd028dc0`。正文链接使用以下永久链接基址，具体文件、符号和行范围在各结论处给出：

```text
https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/
```

- 源码事实：固定 commit 的实现正文。
- 测试事实：固定 commit 的测试源码所表达的输入、断言和预期顺序；只表示静态阅读结果，不表示测试已经执行。
- 文档事实：同一 commit 中 README 和 docs 的公开说明；若实现未兑现文档字段所暗示的保证，单独记录差异。
- 调研推断：基于上述事实作的职责划分、代价分析和候选抽象，不作为 Pi 的承诺。
- 运行事实：本案例没有此类事实。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对，随后定向阅读直接相关候选。
- 固定版本核对：本地 `external/pi-mono` 的 HEAD 为 `35690c6ded0c2f8bd5d53055694c794efd028dc0`，`git status --short` 无输出，核对时工作区干净。
- 固定版本目录或树清单：先用 `git ls-files` 核对全仓库树，再分别筛查 `packages/agent/`、`packages/coding-agent/`、`packages/coding-agent/src/core/`、`packages/coding-agent/test/`、`packages/coding-agent/docs/`，并为直接依赖补查 `packages/ai/test/`。
- 官方目录或导航及读取日期：本来源采用固定版本树，不以动态网页目录作为覆盖依据。
- 目录不可用时的发现方法与覆盖限制：目录树可核对；少数已存在路径的 Blob 不在本地稀疏克隆中，按需抓取又因网络失败而未取得正文。下表逐项保留这些缺口，不把抓取失败写成文件不存在。

### 直接相关候选处置

下表的“实际阅读记录”均指本文同名章节。排除只说明不用于回答本案例问题，不表示文件没有价值。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/agent/src/types.ts` | 问题1、2、3、5 | 采用 | 工具、结果、hooks、状态和事件契约；见实际阅读记录 |
| `packages/agent/src/agent-loop.ts` | 问题2、3、4、5 | 采用 | 声明变化、参数准备、批次执行、取消、结果与继续判断；见实际阅读记录 |
| `packages/agent/src/agent.ts` | 问题1、3、5 | 采用 | 跨运行状态、活动 Run、取消和事件折算；见实际阅读记录 |
| `packages/agent/src/index.ts` | 问题1、2 | 采用 | 只核对公共导出入口，不把导出列表当作行为证明 |
| `packages/agent/README.md` | 问题1、2、3 | 采用 | 核心工具定义、声明与 loadout 分工、hooks 和并发说明；见实际阅读记录 |
| `packages/agent/package.json` | 基本信息 | 采用 | 核心包名、版本和许可证元数据 |
| `packages/agent/test/agent-loop.test.ts` | 问题2、3、4 | 采用 | 参数、hooks、结果、顺序、取消和 terminate 的静态预期；未执行 |
| `packages/agent/test/agent.test.ts` | 问题1、3 | 采用 | 动态 loadout 和迟到 update 的静态预期；未执行 |
| `packages/agent/test/agent-tool-typebox.test.ts` | 问题2、5 | 采用 | TypeBox 常见 schema 的静态参数类型推导；不证明运行时结果校验 |
| `packages/ai/src/types.ts` | 问题1、2、3 | 采用 | `Tool`、`ToolCall`、`ToolResultMessage` 的字段边界 |
| `packages/ai/src/utils/validation.ts` | 问题2、5 | 采用 | validator 缓存、 coercion、参数副本和 `argumentsError` |
| `packages/ai/src/utils/transcript.ts` | 问题1、2 | 采用 | 当前声明重放、声明投影和增删差异；Provider 专项分支不作本案例结论 |
| `packages/ai/test/validation.test.ts` | 问题2、5 | 采用 | coercion、非法输入、错误路径、参数副本的静态预期；未执行 |
| `packages/ai/test/transcript-tool-changes.test.ts` | 问题2 | 采用 | 声明增删、重放和解析的静态预期；未执行，不展开 Provider 行为 |
| `packages/coding-agent/src/core/agent-session.ts` | 问题1、2、3 | 采用 | 注册表、active/callable/all 集合、hooks 转发和嵌套调用组合 |
| `packages/coding-agent/src/core/extensions/types.ts` | 问题1、2、3 | 采用 | `ToolDefinition`、曝光、注册和扩展事件契约 |
| `packages/coding-agent/src/core/extensions/loader.ts` | 问题2、3 | 采用 | 扩展工具注册时的参数 schema 形状检查和刷新入口 |
| `packages/coding-agent/src/core/extensions/runner.ts` | 问题2、3、5 | 采用 | 顺序拦截、结果链式修改、扩展错误和嵌套调用上下文 |
| `packages/coding-agent/src/core/extensions/wrapper.ts` | 问题1、2 | 采用 | 扩展执行上下文适配；确认拦截不由 wrapper 自己完成 |
| `packages/coding-agent/src/core/tools/tool-definition-wrapper.ts` | 问题1、2 | 采用 | `ToolDefinition` 到低层 `AgentTool` 的字段适配 |
| `packages/coding-agent/docs/extensions.md` | 问题2、3、5 | 采用 | hooks 顺序、动态注册、曝光、嵌套调用和错误说明 |
| `packages/coding-agent/docs/sdk.md` | 问题1、2 | 采用 | Session 所有权、工具集合配置和声明时机 |
| `packages/coding-agent/docs/how-pi-works.md` | 问题1、3、5 | 采用 | 产品调用流及扩展与工具的进程权限边界 |
| `LICENSE` | 基本信息 | 采用 | 许可证事实 |
| `packages/agent/src/proxy.ts`、`stream-fn.ts` | 问题1、2 | 排除 | 模型传输与代理不增加本案例通用 Tools 执行语义；已从调用入口确认交界 |
| `packages/agent/examples/mcp-codemode/` | 问题1、2 | 排除 | 完整外部协议和 codemode 生态属于非目标；通用 `runToolCall` 本体已直接阅读 |
| `packages/agent/test/e2e.test.ts`、`proxy.test.ts` | 问题3、4 | 排除 | Provider、端到端和代理专项超出范围，且本案例不运行真实模型 |
| `packages/coding-agent/src/core/tools/index.ts` | 问题1、2 | 排除 | 只用于筛查工厂和导出入口，不作为通用行为证据 |
| `packages/coding-agent/src/core/tools/` 下 bash、read、edit、write、grep、find、ls 等具体实现 | 问题1、4 | 排除 | 具体内置工具生态属于计划非目标 |
| 完整 MCP、codemode、Session/Durable/Provider/UI 和权限产品资料 | 问题1、3、4 | 排除 | 只保留已读文件中直接影响内部 Tools 契约的交界，不扩大到计划非目标 |
| `packages/coding-agent/src/core/nested-tool-calls.ts` | 问题2、3 | 排除，保留缺口 | 固定版本路径存在，但本地缺 Blob，按需抓取网络失败；未读正文，不能声称核对了底层 ID、记录上限和取消实现 |
| `packages/coding-agent/test/nested-tool-calls.test.ts` | 问题2、3 | 排除，保留缺口 | 固定版本路径存在，但本地缺 Blob，按需抓取网络失败；未读测试正文 |
| `packages/coding-agent/test/agent-session-dynamic-tools.test.ts` | 问题2、3 | 排除，保留缺口 | 固定版本路径存在，但本地缺 Blob，按需抓取网络失败；动态工具结论只依据已读实现和文档 |
| `packages/coding-agent/test/tools-manager.test.ts` | 问题2 | 排除，保留缺口 | 固定版本路径存在，但本地缺 Blob，按需抓取网络失败；未读测试正文 |
| `packages/coding-agent/package.json` | 基本信息 | 排除，保留缺口 | 固定版本路径存在，但本地缺 Blob，按需抓取网络失败；不从旧 Session 案例继承包版本事实 |

补读 `packages/ai` 的校验与 transcript 文件只填补核心直接调用的实现证据，没有新增来源、资料类别或研究问题。无法取得的五份文件仍属于同一固定来源，恢复条件是在不改写固定 SHA 的前提下取得对应 Blob，再补充阅读记录；不能通过切换最新版本代替。

## 术语与阅读约定

- 工具声明 `Tool`：给模型看的名称、描述、JSON Schema 参数和可选 constrained sampling 信息。声明不等于可执行实例。
- 可执行工具 `AgentTool`：在 `Tool` 上增加 `execute`、UI 标签、参数兼容转换、执行模式和结果相关字段的运行时对象。
- 工具调用 `ToolCall`：assistant 消息中的一个调用块，含 `id`、`name`、`arguments`，还可携带解析阶段形成的 `argumentsError`。
- 执行请求：本案例对 `prepareToolCall` 成功产出的内部分析用语，源码类型名是 `PreparedToolCall`。它把原调用、解析到的工具和校验后的参数绑定起来，尚不表示副作用已经发生。
- 工具结果 `AgentToolResult`：工具或 hooks 形成的执行返回值。`content` 面向模型，`details` 面向 UI 和日志，`structuredContent` 面向程序调用者。
- 工具结果消息 `ToolResultMessage`：写入 transcript 的持久消息，按 `toolCallId` 关联调用。它不等于完整 `AgentToolResult`。
- 工具装载 `ToolLoadout`：coding-agent 对一组 active、callable、registered 工具及声明调整的组合。`active` 是向模型声明的集合，`callable` 还包括可由 codemode 或 deferred 路径调用的集合，`registered` 是注册表全集。
- 曝光 `ToolExposure`：coding-agent 的 `direct`、`model-only`、`codemode`、`deferred`、`hidden` 策略。它决定声明或调用入口，不是操作系统权限。
- 执行前后钩子：`beforeToolCall` 在参数校验后决定阻止或放行，`afterToolCall` 在执行后部分替换结果。coding-agent 将它们接到扩展的 `tool_call` 和 `tool_result` 事件。
- 协作式取消：核心传递 `AbortSignal` 并在若干边界检查，但工具、hooks 和外部资源需要自行响应；收到取消信号不等于 Promise 已停止或资源已释放。
- 批次终止提示 `terminate`：工具结果上的调度提示，只有当前批次所有最终结果都为 `true` 才跳过自动的工具后续模型请求，不是强制结束整个进程或 Run。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [`packages/agent/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L38-L105) | `ToolExecutionMode`、hook 结果和上下文 | 源码事实 | 并行与顺序模式、block/reason/terminate、after 结果的逐字段替换语义 |
| [`packages/agent/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L302-L342) | `AgentLoopConfig` 的工具配置与 hooks | 源码事实 | 默认并行、before 在校验后、after 在结束事件前、hooks 接收 signal |
| [`packages/agent/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L382-L417) | `AgentState` | 源码事实 | 可执行 tools 与 transcript 声明分离，messages/tools 数组快照和 pending 调用集合 |
| [`packages/agent/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L424-L543) | `AgentToolResult`、`AgentToolCallOutcome`、`AgentTool`、`AgentContext`、工具事件 | 源码事实 | 三类结果通道、execute 签名、update 生命周期、outputSchema/replay/executionMode 和事件字段 |
| [`packages/agent/src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L102-L153) | `runAgentLoop`、`runAgentLoopContinue` | 源码事实 | 低层执行入口和初始声明变化进入 context 的方式 |
| [`packages/agent/src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L255-L335) | assistant 响应后的工具批次与继续判断 | 源码事实 | length 响应整批不执行、结果进入 context、terminate 只影响自动后续请求 |
| [`packages/agent/src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L342-L390) | `declareToolChanges` | 源码事实 | 请求前比较 transcript 当前声明与可执行 tools，并形成 system message 增删记录 |
| [`packages/agent/src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L461-L687) | 截断失败、顺序与并行批次执行 | 源码事实 | 单项 sequential 使整批顺序、并行预检、完成事件与结果消息的不同顺序 |
| [`packages/agent/src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L690-L821) | 参数准备、`prepareToolCall`、`runToolCall` | 源码事实 | abort、按名解析、prepareArguments、校验、before hook 的顺序及嵌套入口复用 |
| [`packages/agent/src/agent-loop.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L824-L954) | 执行、after hook、错误结果、结果消息 | 源码事实 | 异常转错误结果、迟到 update 屏蔽、execute 时长、结果投影及 structuredContent/terminate 不入消息 |
| [`packages/agent/src/agent.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L61-L126) | 内部状态、构造与数组 setter | 源码事实 | Agent 持有消息和工具顶层数组副本、pending 集合和活动状态 |
| [`packages/agent/src/agent.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L340-L379) | `abort()`、`waitForIdle()`、清理辅助 | 源码事实 | abort 触发活动 AbortController，idle 等待与取消不是同一操作 |
| [`packages/agent/src/agent.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L517-L607) | `runWithLifecycle` 和事件折算 | 源码事实 | Run 的 AbortController、结束清理，以及 start/end 事件维护 pendingToolCalls |
| [`packages/agent/src/index.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/index.ts) | 全文件导出 | 源码事实 | agent、agent-loop 和 types 是公开入口 |
| [`packages/agent/README.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md#L116-L122) | 工具批次说明 | 文档事实 | 并发模式、hooks 和 terminate 的公开概述 |
| [`packages/agent/README.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md#L296-L307) | transcript 与 tools | 文档事实 | transcript 持有声明，state.tools 持有可执行 loadout |
| [`packages/agent/README.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/README.md#L456-L515) | 自定义工具定义与结果 | 文档事实 | execute、错误、details、structuredContent 和 terminate 的公开用法 |
| [`packages/agent/package.json`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/package.json) | 包元数据 | 源码事实 | 包名、1.8.0 版本和 MIT 许可字段 |
| [`packages/agent/test/agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts#L358-L813) | 结果、时长、截断、hooks、参数和顺序测试 | 源码事实 | usage、durationMs 只计 execute、length 整批失败、before 改参后不重校验、prepareArguments 先运行及两种结果顺序 |
| [`packages/agent/test/agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts#L920-L1070) | 顺序覆盖和中途取消测试 | 源码事实 | 批次顺序控制和所有调用均得到结果的静态预期 |
| [`packages/agent/test/agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts#L1855-L2135) | terminate 测试 | 源码事实 | 只有全批 terminate 才跳过自动后续模型请求，混合批继续 |
| [`packages/agent/test/agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts#L2256-L2357) | `runToolCall` 测试 | 源码事实 | 直接调用的错误 outcome 和 structuredContent 合并规则 |
| [`packages/agent/test/agent.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent.test.ts#L144-L280) | 初始与动态工具测试 | 源码事实 | 可执行 loadout 变化形成后续声明变化 |
| [`packages/agent/test/agent.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent.test.ts#L473-L612) | 工具 update 生命周期测试 | 源码事实 | 已 settle 工具的迟到 update 被忽略，包括其他并行工具仍运行时 |
| [`packages/agent/test/agent-tool-typebox.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-tool-typebox.test.ts) | 全文件 | 源码事实 | 常见 TypeBox schema 的静态参数类型推导，不是输出运行时校验证据 |
| [`packages/ai/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/types.ts#L466-L479) | `ToolCall` | 源码事实 | id、name、arguments 和 argumentsError |
| [`packages/ai/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/types.ts#L668-L685) | `ToolResultMessage` | 源码事实 | 调用关联、content/details/usage/nestedCalls、错误、时间和时长字段 |
| [`packages/ai/src/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/types.ts#L804-L809) | `Tool` | 源码事实 | 声明的 name、description、parameters 和 constrainedSampling |
| [`packages/ai/src/utils/validation.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/validation.ts#L1-L72) | 全文件 | 源码事实 | 每 schema 对象 WeakMap 缓存、compile coercion、argumentsError、structuredClone 校验副本和错误路径 |
| [`packages/ai/src/utils/transcript.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/transcript.ts#L58-L183) | 当前声明、声明投影和状态差异 | 源码事实 | getCurrentTools、toToolDeclaration、同名变化形成 removal+addition；未展开 Provider 专项分支 |
| [`packages/ai/test/validation.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/test/validation.test.ts) | 参数校验相关测试 | 源码事实 | coercion、非法输入、错误路径、argumentsError 和原参数不被修改的静态预期 |
| [`packages/ai/test/transcript-tool-changes.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/test/transcript-tool-changes.test.ts) | 全文件 | 源码事实 | 声明重放和增删变化的静态预期；Provider 专项行为不纳入结论 |
| [`packages/coding-agent/src/core/tools/tool-definition-wrapper.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/tools/tool-definition-wrapper.ts) | `wrapToolDefinition` | 源码事实 | 复制声明和执行字段并补 ExtensionToolContext；未复制 replay |
| [`packages/coding-agent/src/core/extensions/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/types.ts#L528-L695) | 曝光、annotations、loadout 和 ToolDefinition | 源码事实 | 五类曝光、工具定义和声明调整入口 |
| [`packages/coding-agent/src/core/extensions/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/types.ts#L1223-L1313) | `tool_call`、`tool_result` 事件 | 源码事实 | 顺序 handler、input 原地可变、修改后不重新校验、结果上下文 |
| [`packages/coding-agent/src/core/extensions/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/types.ts#L1484-L1519) | 扩展事件结果类型 | 源码事实 | block/terminate 和结果部分替换字段 |
| [`packages/coding-agent/src/core/extensions/types.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/types.ts#L1725-L1842) | registerTool 与 active 集合 API | 源码事实 | 扩展注册、读取和设置 active tools 的接口 |
| [`packages/coding-agent/src/core/extensions/loader.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/loader.ts) | `registerTool` 实现 | 源码事实 | 注册时显式检查 parameter schema 为非 null、非数组 object，保存后刷新 runtime 工具 |
| [`packages/coding-agent/src/core/extensions/wrapper.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/wrapper.ts) | 扩展工具 wrapper | 源码事实 | 适配执行上下文，扩展拦截由 AgentSession 的核心 hooks 完成 |
| [`packages/coding-agent/src/core/extensions/runner.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/runner.ts#L946-L1005) | 扩展上下文和嵌套工具上下文 | 源码事实 | 暴露当前 signal/abort、tools/executeTool，嵌套调用默认继承父 signal |
| [`packages/coding-agent/src/core/extensions/runner.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/runner.ts#L1203-L1280) | `emitToolResult`、`emitToolCall` | 源码事实 | 结果链式修改、扩展异常记录后继续、tool_call 顺序执行及 block 短路 |
| [`packages/coding-agent/src/core/agent-session.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L431-L536) | 工具相关状态字段 | 源码事实 | 注册表、定义、pending/restored loadout 和隐藏声明等由 AgentSession 持有 |
| [`packages/coding-agent/src/core/agent-session.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L731-L850) | 核心 hooks 和嵌套 `runToolCall` 组合 | 源码事实 | 扩展事件接入核心准入和结果管线，嵌套调用复用同一低层管线 |
| [`packages/coding-agent/src/core/agent-session.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1589-L1739) | active/all/callable 与 `_applyToolLoadout` | 源码事实 | callable 包含 active direct 与 codemode/deferred，保留顺序并应用 prepareLoadout |
| [`packages/coding-agent/src/core/agent-session.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1930-L1967) | transcript 恢复 loadout 的直接路径 | 源码事实 | 从声明恢复 active 集，未注册名称可暂存 pending |
| [`packages/coding-agent/src/core/agent-session.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L3718-L3827) | 注册表刷新 | 源码事实 | 合并 built-in/custom registry，刷新并重建 active loadout |
| [`packages/coding-agent/docs/extensions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L361-L425) | 工具 hooks | 文档事实 | hook 顺序、组合方式以及未执行调用也有结束事件 |
| [`packages/coding-agent/docs/extensions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L973-L1052) | tool_call/tool_result | 文档事实 | 扩展拦截和结果修改的公开契约 |
| [`packages/coding-agent/docs/extensions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L1582-L1594) | 动态注册 | 文档事实 | 注册后立即刷新工具 |
| [`packages/coding-agent/docs/extensions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L2197-L2335) | 自定义工具 | 文档事实 | 参数、错误、structured output 和 executionMode 用法 |
| [`packages/coding-agent/docs/extensions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L2668-L2815) | 动态 loadout、曝光和嵌套调用 | 文档事实 | active 与曝光策略、annotations 和嵌套工具入口 |
| [`packages/coding-agent/docs/extensions.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/extensions.md#L3277-L3282) | 错误边界 | 文档事实 | tool_call 错误 fail-safe 阻止，工具异常转为模型错误结果 |
| [`packages/coding-agent/docs/sdk.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sdk.md) | Session 所有权、工具配置和变化声明 | 文档事实 | Session 拥有工具与扩展 runtime，tools/noTools/excludeTools/customTools 控制 active 集，变化在下一请求前声明 |
| [`packages/coding-agent/docs/how-pi-works.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/how-pi-works.md#L7-L49) | 产品流与权限边界 | 文档事实 | 模型—工具—结果—后续 Turn 的产品流；工具和扩展使用进程 OS 权限 |
| [`LICENSE`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/LICENSE) | 全文件 | 文档事实 | MIT，Copyright (c) 2026 Earendil Inc. |

## 运行验证

未运行第三方构建、脚本、安装、测试、网络服务或真实模型，也没有产生 API 费用。原因是已确认计划默认不允许这些操作，本任务只授权固定版本静态取证。

因此，本文不把测试源码写成“测试通过”，也不对实际并发度、取消及时性、外部进程停止、资源释放、性能、恢复或副作用恰好一次作运行时保证。测试文件只用于说明固定版本作者写入的静态预期。

## 对研究问题的回答

### 问题1：概念、领域模型和能力边界

**声明与实例分离。** `Tool` 只有模型声明所需字段；`AgentTool` 继承它并增加 `execute`、标签、参数准备和调度字段。`ToolCall` 是 assistant 消息中的命名调用，`PreparedToolCall` 才把该调用与当前可执行实例及校验后参数绑定。执行结果先以 `AgentToolResult` 存在，随后才投影为 transcript 中的 `ToolResultMessage`。证据见 [`Tool`/`ToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/types.ts#L466-L479)、[`AgentTool` 与结果类型](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L424-L543) 和 [`prepareToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L708-L786)。

**模型可见集合与可执行集合也分离。** `AgentContext.tools` 是本次运行可执行的工具；模型可见声明由 transcript 的 system messages 重放得到。请求前，`declareToolChanges` 比较两者并记录 `toolsAdded`/`toolsRemoved`，所以“实例已注册”“声明对模型可见”“某个入口可调用”不是同一个状态。证据见 [`AgentState`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L382-L417)、[`declareToolChanges`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L342-L390) 和 [`toToolDeclaration`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/transcript.ts#L123-L173)。

**执行资源显式进入调用，但不由核心统一拥有。** `execute` 接收调用 ID、参数、可选 `AbortSignal` 和 update 回调。核心管理事件关联和迟到 update 屏蔽，不知道工具内部打开了哪些进程、连接或文件，也不能从这些字段推出资源已经释放。证据见 [`AgentTool.execute`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L478-L515)。

**分层职责。** `agent-loop.ts` 负责低层声明差异、解析、校验、hooks、批次执行、结果关联和自动后续请求判断；`Agent` 在此之上持有跨运行消息、工具数组、活动 Run、取消和 pending 调用；`AgentSession` 再持有注册表、loadout、扩展和产品曝光策略。具体 `execute` 才是工具实现，扩展提供可信进程内准入和结果改写。Model 只产生调用块并接收结果消息，Loop 不替工具实现副作用，Session 也不替低层核心做参数校验。证据见 [`Agent.runWithLifecycle`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L517-L607) 与 [`AgentSession` 工具状态](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L431-L536)。

本案例直接证明的是本地 `AgentTool` 和扩展适配交界。模型服务已执行工具不在已读路径中；外部协议工具只保留“适配后仍进入内部调用和结果契约”的候选抽象，不对 MCP 服务端生命周期作结论。

### 问题2：声明、注册、发现、校验和调用

**声明变化。** 低层核心不另设模型声明注册表，而是从 transcript 得到当前声明，再与 `context.tools` 的声明投影比较。相同工具名但声明内容变化会形成 removal 和 addition。动态修改可执行 tools 后，差异在下一次请求前形成 system message；这不是立即修改已经发出的请求。证据见 [`declareToolChanges`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L342-L390) 和 [`getToolStateChanges`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/transcript.ts#L150-L183)。

**解析与参数管线。** 一次模型调用进入执行的固定顺序是：

1. 若 signal 已取消，直接形成 aborted 错误结果，不运行解析后的 hooks。
2. 按 `name` 从当前 tools 查找；低层使用 `find`，因此其核心语义是取第一个同名实例。
3. 若工具提供 `prepareArguments`，先对原参数作兼容转换。
4. `validateToolArguments` 检查 `argumentsError`，在 `structuredClone` 的参数副本上执行带 coercion 的 JSON Schema 校验，避免工具后续改参直接修改 transcript 原参数。
5. 调用 `beforeToolCall`，允许阻止并给出 reason/terminate；hook 后再次检查 signal。
6. 形成 `PreparedToolCall`，交给 `execute`。

证据见 [`prepareToolCallArguments` 与 `prepareToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L696-L786) 和 [`validateToolArguments`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/validation.ts#L1-L72)。validator 按 schema 对象用 `WeakMap` 缓存，编译选项包含 `coerce: true` 和 `unresolvedRefs: "reject"`。

未知工具、参数解析错误、schema 校验错误和 before 阻止都形成带 `isError` 的结果，不进入 `execute`。assistant 响应若因输出长度限制结束，核心认为该响应中的所有调用参数都可能被截断，整批不执行并分别返回错误。证据见 [`stopReason === "length"` 分支](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L255-L286) 和 [`failToolCallsFromTruncatedMessage`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L461-L500)。

**结果校验边界。** `AgentTool.outputSchema` 的注释把它描述为 successful results 中 `structuredContent` 的 schema，但已读核心执行路径没有按它做运行时校验，也没有在 schema 不匹配时自动转错误。故当前只能确认声明字段和结果通道，不能确认核心实施了输出校验。证据见 [`outputSchema`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L478-L501) 与未包含输出校验的 [`executePreparedToolCall`/`finalizeExecutedToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L824-L914)。

**coding-agent 的注册和曝光。** 扩展 `registerTool` 显式检查 parameter schema 必须是非 null、非数组 object，然后保存定义并刷新工具。`AgentSession` 合并 built-in/custom registry，并分别计算 registered、active/declared 和 callable：callable 包含 active direct 以及 codemode/deferred 工具。`prepareLoadout` 可改声明描述或隐藏声明，不改变低层按名执行的基本管线。证据见 [`ToolDefinition` 与曝光](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/types.ts#L528-L695) 和 [`_getCallableTools`/`_applyToolLoadout`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1677-L1739)。

**嵌套调用复用准入。** `runToolCall` 让程序或工具发起的调用走与模型调用相同的参数准备、schema 校验、before、execute、after 管线，但自身不发 Agent 事件、不追加消息，工具失败以 outcome 返回。`AgentSession` 将 callable 工具、当前上下文和扩展 hooks 接入它，扩展上下文默认传递父 signal。证据见 [`runToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L791-L821) 和 [`AgentSession` 嵌套组合](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L814-L850)。底层嵌套 ID 分配、记录上限及完整取消传播因 `nested-tool-calls.ts` 未读而保留缺口。

### 问题3：执行生命周期与失效语义

**生命周期不是单个布尔值。** 可观察顺序包括 `tool_execution_start`、零个或多个 `tool_execution_update`、`tool_execution_end`，以及随后进入 transcript 的 toolResult 消息。`execute` settle 后不再接受该调用的 update；结果消息追加到 context 后，后续模型请求才能看到它。即使工具因未知、校验、阻止或取消而未执行，也有结束结果。证据见 [`AgentEvent`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L520-L543) 和 [`executePreparedToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L824-L860)。

这些状态不能相互替代：执行开始不代表副作用完成，`tool_execution_end` 不代表结果消息已追加，结果消息已追加也不代表外部资源已释放。当前类型和事件没有独立的“资源已释放”确认。

**错误路径统一变成结果，但分类较薄。** 工具可返回 `isError: true` 并保留 details/structuredContent，也可抛异常；核心把异常文本转为错误 content。参数、未知工具、阻止、取消和 after hook 异常也形成错误结果。`isError` 能区分成功与失败，却没有在核心结果类型中细分业务拒绝、权限拒绝、参数错误、系统错误和可重试错误。证据见 [`AgentToolResult`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L424-L447) 和 [`finalizeExecutedToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L862-L914)。

**结果有三个消费者通道。** `content` 给模型，`details` 给 UI、日志和持久消息，`structuredContent` 给程序调用者。`createToolResultMessage` 只投影 content/details/usage/isError/durationMs 等消息字段，不带 `structuredContent` 和 `terminate`。after hook 若替换 content 而未同时给 structuredContent，会丢弃旧 structuredContent，避免两者继续不匹配。证据见 [`finalizeExecutedToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L862-L914) 和 [`createToolResultMessage`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L933-L948)。

**并发与关联。** 默认并行模式仍按 assistant 源顺序逐项预检；允许执行的项用 `Promise.all` 等待全部结算。任一已解析工具的 `executionMode: "sequential"` 或全局 sequential 配置都会让整批顺序执行。并行时，`tool_execution_end` 按完成先后发出，最终 toolResult 消息按 assistant 源顺序发出。这样既允许完成事件及时反映执行，也让后续上下文保持确定顺序。证据见 [`executeToolCalls`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L518-L537) 和 [`executeToolCallsParallel`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L592-L647)。

`durationMs` 只测 `execute()`，不含 before/after hooks；没有实际执行时可为空。它是观察字段，不是总准入时延或端到端时延。证据见 [`executePreparedToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L824-L860)。

**取消与超时。** `Agent.abort()` 只调用活动 Run 的 `AbortController.abort()`；核心在准备前、before 后和并行执行前检查 signal，并把 signal 传给工具与 hooks。已读核心没有工具超时器，也没有强制终止任意 Promise 的机制。工具和 hooks 必须自行响应，核心可以保证未开始调用形成取消结果，却不能据此保证已运行外部资源停止。`waitForIdle()` 是另一项等待操作，不等于 abort。证据见 [`Agent.abort/waitForIdle`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L340-L369) 和 [`prepareToolCall`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L708-L786)。

**终止提示与恢复。** `terminate` 只有当前批次所有最终结果都为 `true` 时才让自动工具后续请求停止；混合批仍继续，排队输入或显式继续策略也不因此失效。`replay?: "never" | "safe"` 的注释提到 durable intent 和未知结果恢复，但在已读低层执行路径没有消费它，coding-agent 的 `wrapToolDefinition` 也未复制该字段。因此不能把字段存在写成恢复或重放已经实现。证据见 [`shouldTerminateToolBatch`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L690-L693)、[`AgentTool.replay`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L493-L510) 和 [`wrapToolDefinition`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/tools/tool-definition-wrapper.ts)。

**权限交界不是沙箱。** coding-agent 的扩展 `tool_call` 可阻止或原地修改已校验输入，后续 handler 看到变更，但修改后不重新校验。`tool_result` 按 handler 顺序部分替换结果；结果 handler 异常被记录后继续，tool_call handler 错误按官方文档 fail-safe 阻止。扩展和工具与宿主同进程、同 OS 权限运行，annotations 是作者声明的提示，不是经验证的权限事实。证据见 [`tool_call` 修改约定](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/types.ts#L1280-L1313)、[`emitToolCall/emitToolResult`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/extensions/runner.ts#L1203-L1280) 和 [`how-pi-works.md`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/how-pi-works.md#L47-L49)。

### 问题4：使用场景增加的要求与失效后果

| 场景 | 固定版本已显示的机制 | 不能由此推出的保证 |
| --- | --- | --- |
| 只读工具 | 可与副作用工具共用声明、校验、结果和并发管线 | 核心没有从 `execute` 类型证明工具确实只读；annotations 也不是验证结果 |
| 有副作用工具 | `replay` 提供作者意图字段，`terminate` 提供批次调度提示，错误可带 details | 没有已读实现证明 durable intent、幂等、去重、恰好一次或崩溃恢复；异常文本也不等于外部状态未改变 |
| 单个与并行调用 | 默认并行、顺序预检、逐项结果、单项 sequential 整批覆盖、消息按源顺序关联 | 没有统一并发上限、互斥资源模型或公平性证据；静态源码不证明实际性能 |
| 短任务与长任务 | update 回调提供部分结果，signal 贯穿工具和 hooks，Agent 跟踪 pending IDs | 没有核心超时、心跳租约或强制 Promise 终止；迟到 update 被忽略也不表示后台工作已停止 |
| 本地与远程执行 | 内部 execute 契约可适配不同实现，signal 和结果通道保持一致 | 本案例未展开远程断线、服务端任务状态、重连和传输去重，不能承诺远程资源清理 |
| 有人监督 | before/tool_call 可阻止，reason 可反馈模型，扩展可修改结果供 UI 观察 | 可信扩展修改校验后参数且不重校验，扩大准入方责任；同进程权限不是隔离边界 |
| 无人值守 | 所有已识别失败尽量转为关联结果，并行批等待全部结算 | 业务失败、权限失败和系统失败缺少统一机器分类，不能仅凭 content 安全自动重试 |
| 单次进程与恢复 | transcript 可重放工具声明，AgentSession 可恢复 active loadout并暂存未注册名称 | 声明恢复不是副作用恢复；`replay` 未在已读执行路径消费，结果不确定时的对账仍未解决 |
| 不可信工具输出 | content、details、structuredContent 分通道，after/tool_result 可统一改写 | 没有证据表明内容被转义、净化或按信任级别消费；结构化字段存在也不等于已校验 |

表中“不能推出”是本案例的证据边界，不是断言 Pi 所有其他模块都没有相应机制。

### 问题5：可汇入功能与非功能需求的候选方向

从该实现可提取、但仍需跨来源综合的候选方向如下。它们不是本项目已经确认的需求。

1. 工具声明、可执行实例、调用块、准备后执行请求、执行返回值和持久结果消息应是不同概念；关联至少依赖稳定调用 ID 与工具名。
2. 模型可见声明、已注册实例和程序可调用集合需要分别可观察；能力变化应有明确的下一请求生效边界。
3. 参数进入执行前应有确定顺序：取消检查、名称解析、兼容转换、schema 校验、执行准入。若准入钩子可以改参，必须明确是否重新校验以及由谁承担一致性责任。
4. 未知工具、截断参数、无效参数、准入拒绝、工具返回失败、工具异常和取消都应形成可关联结果，避免静默丢失；是否需要更细机器错误分类仍待综合。
5. 结果应区分模型内容、UI/日志详情和程序结构化结果，并明确哪些字段进入持久消息及后续模型上下文。声明 output schema 与实际运行时校验必须分开核对。
6. 并行执行要逐项结算并保持确定的结果关联；完成事件顺序和上下文消息顺序可以不同，但两者都应有明确契约。顺序要求的作用域需说明是单工具还是整批。
7. 进度更新只归属于当前执行，settle 后应能拒绝迟到更新；执行结束、结果入上下文和资源释放需要分别表达，不能合并为一个“完成”。
8. 取消至少要有协作式信号和未执行调用的确定结果；若需求包括外部资源停止、超时或强制终止，必须另设机制与验证，不能只传递 signal。
9. 扩展拦截应明确顺序、阻止、结果合并和 handler 异常策略。进程内扩展不能当作安全沙箱，修改后的参数与输出仍需信任边界说明。
10. 恢复场景需要单独证明 durable intent、结果不确定处理、幂等或去重；仅有 replay 字段、transcript 或 loadout 恢复不足以支持副作用恢复保证。
11. 非功能验证应覆盖确定性顺序、参数副本不被执行方污染、迟到 update、未知与无效调用、部分取消、混合 terminate、扩展异常及不同结果通道的一致性。
12. 运行时的取消及时性、资源清理、并发上限、性能和故障恢复需要独立运行证据；本案例只支持静态机制与测试预期。

## 技术方案系统分析

### 1. 实现定位与分层

实际低层入口是 `agentLoop`/`runAgentLoop` 和供直接嵌套调用的 `runToolCall`，实际工具执行者是各 `AgentTool.execute`。低层闭环不依赖 coding-agent 产品注册表，可以独立接收 context.tools 和 hooks。

`Agent` 是有状态包装器：保存跨运行消息和工具、把低层事件折算为公开状态、维护 pendingToolCalls，并用 AbortController 管理活动 Run。coding-agent 的 `AgentSession` 是更高层组合器：合并注册表、计算 loadout、把扩展事件接到核心 hooks，并提供嵌套调用上下文。产品主路径使用这一组合，但通用参数校验、执行和结果投影仍在 `packages/agent`。证据见 [`Agent`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L517-L607) 和 [`AgentSession` hooks](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L731-L850)。

本案例未发现另一个已核对的持久化工具执行器。`replay` 字段不能用来推断存在这样的执行器。

### 2. 端到端控制流

一次模型发起调用的完整链条如下：

1. **声明准备**：请求前比较 transcript 声明与 context.tools，将差异写入待追加 system message，使本次请求看到确定的声明历史。
2. **模型响应**：assistant 消息给出若干带 ID 的 ToolCall。若 stopReason 为 error/aborted，走 Run 退出；若为 length，则所有调用不执行并分别形成错误结果。
3. **批次模式选择**：全局 sequential 或任一目标工具 sequential 使整批顺序，否则进入默认并行路径。
4. **逐项预检**：发出 start，检查取消，按名解析，prepareArguments，校验副本，执行 before，再次检查取消。失败项立即形成结果；通过项形成 PreparedToolCall。
5. **执行**：调用 execute，传入 ID、校验后参数、signal 和 update sink。异常转为错误结果；execute settle 后等待已接受 update 的通知，并屏蔽后续 update。
6. **结果定稿**：after hook 可逐字段替换 content/details/usage/isError/terminate/structuredContent；hook 异常改为错误结果。
7. **事件与消息**：发出带调用 ID 的 end。并行批的 end 按完成序；等待整批结算后，toolResult 消息按 assistant 源顺序创建并发出。
8. **进入后续上下文**：结果消息追加到 currentContext.messages 和 newMessages。若全批 terminate，则不因这些工具结果自动发起下一次模型请求；否则工具结果驱动后续 Turn。其他排队或显式策略仍可能让 Loop 继续。
9. **Run 清理**：Agent 在生命周期结束清理 streaming、pending 调用和 active run。这个清理是包装器状态清理，不是工具外部资源清理证明。

证据集中在 [`runLoop`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L157-L335)、[`executeToolCallsParallel`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L592-L647) 和 [`executePreparedToolCall` 至结果消息](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L824-L954)。

程序嵌套调用复用第4至第6步，但 `runToolCall` 本身不发事件、不追加消息；coding-agent 可在外层扩展事件中另行观察。它返回 outcome 给调用方，不会自动成为模型 transcript 事实。

### 3. 状态与事实流

- **输入与配置**：低层 `AgentContext` 持有消息和可执行 tools；`AgentLoopConfig` 持有执行模式和 hooks。coding-agent 的注册表与曝光配置在 AgentSession，不属于工具函数内部隐式全局状态。
- **消息事实**：assistant ToolCall 和 toolResult 都进入 transcript。参数校验使用副本，避免执行方原地修改 transcript 的调用参数。before/tool_call 接收的校验后 args 仍可变，因此“原 transcript 不被校验器修改”不等于“所有 hooks 都不可改执行参数”。
- **声明事实**：system messages 的 toolsAdded/toolsRemoved 是模型可见声明的历史；context.tools 是当前可执行集合。下一次请求通过重放和差异计算对齐二者。
- **结果事实**：AgentToolResult 是执行和 hooks 的完整结果；ToolResultMessage 是持久投影。structuredContent 和 terminate 留在程序/调度通道，不能从持久消息还原完整 outcome。
- **瞬时状态**：Agent 的 streamingMessage、pendingToolCalls 和 activeRun 描述当前活动工作。start/end 事件增删 pending ID，Run 结束清空这些状态；它们不是跨恢复的执行账本。
- **数组快照边界**：Agent 对 messages/tools 的赋值复制顶层数组，降低外部替换数组的直接影响，但不是对消息对象、工具实例或参数的深度不可变保证。证据见 [`Agent` setter](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L80-L112)。

### 4. 关键策略及归属

| 策略 | 归属与已核对行为 | 边界 |
| --- | --- | --- |
| 并发与互斥 | 核心批次默认并行；全局或任一工具 sequential 使整批顺序 | 没有已读资源级锁或并发上限证据 |
| 重试 | 本案例工具核心未实现自动重试 | 不由 isError 或 replay 字段推断重试策略 |
| 截断 | 模型输出 length 时整批调用不执行 | 不是对工具输出长度的截断策略 |
| 预算 | 工具 usage 可随结果返回，但不用于主 LLM context 记账 | 没有统一工具时间或资源预算证据 |
| 运行中输入 | Loop 的 steering/follow-up 在工具批次后参与继续判断 | terminate 不取消这些外部输入策略 |
| 取消 | Agent 持有 AbortController，核心传 signal 并检查若干边界 | 协作式，不保证外部资源停止 |
| 超时 | 已读核心没有工具超时器 | 不能从 durationMs 推出超时控制 |
| 权限与审批 | coding-agent 扩展 tool_call 可 block/改参，reason 进入错误结果 | 同进程可信代码，不是沙箱；完整权限产品未研究 |
| 进度 | execute 的 onUpdate 映射 tool_execution_update | settle 后忽略，不是持久任务日志 |
| 恢复 | transcript 声明和 AgentSession loadout 有恢复路径 | 工具副作用恢复未证明，replay 未消费 |
| 输出校验 | 有 outputSchema 字段 | 已读执行路径没有运行时校验 |
| 错误隔离 | 单个准备、执行或 after 失败转为该调用结果，并行批等待全部结算 | 进程级崩溃、资源泄漏和远程故障未验证 |

### 5. 方案如何解决问题

这套组合用调用 ID 贯穿 start/update/end 和 ToolResultMessage，用 assistant 源顺序固定最终消息顺序，避免并行完成先后改变后续上下文。所有已识别的调用失败都尽量形成结果，使模型能够收到失败反馈，也避免并行批因单项异常而丢掉其他结果。

声明与执行集合分离，使运行时可以调整可执行 loadout，同时把模型可见变化保留在 transcript。结果分通道则让模型内容、UI 详情和程序结构化结果不必共用一个序列化格式。before/after hooks 给准入、审批和结果净化留下统一交界，嵌套 `runToolCall` 复用它们，减少程序调用绕过权限检查的可能。

这些机制只维持其明确覆盖的不变量：调用关联、参数执行前校验、逐项结果、确定消息顺序、结果投影和协作式取消。它们不自动维持副作用恰好一次、修改后参数仍符合 schema、结构化输出符合 outputSchema、外部资源已释放或崩溃后可恢复。上述区分来自源码路径的调研推断，不是 Pi 的额外保证。

### 6. 代价、替代路径与边界

**调研推断：状态分解增加理解成本。** 同一个“工具可用”至少可能指 registered、active/declared 或 callable；同一个“执行完成”又可能指 execute settle、end 事件、结果消息入 transcript 或资源释放。分解避免了错误等价，但消费者必须选择正确状态和事件。

**调研推断：整批顺序覆盖简单但保守。** 任一工具声明 sequential 就序列化整个 assistant 批次，易于避免该工具与其他调用并发，却也可能让本可并行的其他工具等待。没有依赖图或资源级互斥时，这是粗粒度但确定的选择，依据是 [`executeToolCalls`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts#L518-L537)。

**调研推断：双顺序需要消费者理解。** 完成事件按完成序有利实时观察，消息按源顺序有利确定上下文；若消费者把 end 事件数组直接当成后续 transcript，就会破坏源顺序。两类顺序都有静态测试预期，但本案例未运行验证，见 [`agent-loop.test.ts`](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/test/agent-loop.test.ts#L721-L813)。

**调研推断：可信 hooks 用灵活性换一致性责任。** before/tool_call 在校验后可改参且不重新校验，让扩展能完成兼容和授权填充，也允许它制造不符合声明的执行输入。after/tool_result 可改模型内容与详情，同样需要维护 content、structuredContent 和 details 的一致性。核心只在 after 替换 content 时主动处理 structuredContent 的保留问题。

**调研推断：结果投影需要显式文档。** structuredContent 和 terminate 不进入 ToolResultMessage，减少模型上下文和调度字段耦合，但持久化消费者若只保存消息，就无法恢复这两个通道。是否另存 outcome 是部署层选择，本案例没有核对其完整持久化方案。

**替代路径。** 低层可直接使用 context.tools 和 hooks，不必采用 coding-agent 注册表；产品层则可用曝光和 loadout 隐藏声明、保留程序 callable 工具。`runToolCall` 提供不发核心消息的直接调用路径。它们共享参数与 hooks 管线，但观察、持久化和恢复责任不同，不能互换后仍假设语义完全相同。

## 推断与假设

1. **调研推断**：把声明、注册、callable、执行请求、执行返回值和持久结果分开，有助于避免把模型可见性误当执行权限。依据是核心和 AgentSession 的分离实现；是否成为本项目公共模型仍需专题综合。
2. **调研推断**：完成事件与结果消息的双顺序是在实时观察和确定上下文之间的折中，不是全局因果排序保证。
3. **调研推断**：协作式 signal 适合作为最小取消契约，但若需要强制停止、超时或远程资源释放，必须增加执行器或资源层协议。当前没有这些机制已经存在的证据。
4. **调研推断**：`outputSchema` 和 `replay` 更像为工具作者或上层能力保留的契约字段，不能仅凭字段注释推断核心行为。这里不假设某个未读模块一定实现了它们。
5. **假设，未验证**：外部协议工具可以先适配为 AgentTool，再复用内部管线。这个方向符合 wrapper 分层，但本案例未展开 MCP 适配和远程失败语义，不能作为已经验证的兼容性结论。
6. **假设，未验证**：业务失败、权限拒绝和系统错误可能需要比 isError 更细的机器分类，才能支持无人值守重试。该判断来自失效分析问题，不是 Pi 已有分类的事实。

若要把这些推断升级为设计结论，需要跨来源比较，并分别补充输出校验、恢复、远程执行、权限强度和运行故障证据。

## 失败、差异与限制

### 固定版本 Blob 抓取失败

本地稀疏过滤克隆能核对固定树，但以下路径的 Blob 不在本地；Git 按需抓取出现连接超时、HTTP/2 framing 或 SSL 等网络失败，读取命令以 128 退出：

- `packages/coding-agent/src/core/nested-tool-calls.ts`
- `packages/coding-agent/test/nested-tool-calls.test.ts`
- `packages/coding-agent/test/agent-session-dynamic-tools.test.ts`
- `packages/coding-agent/test/tools-manager.test.ts`
- `packages/coding-agent/package.json`

没有 reset、clean、重新配置或修复第三方仓库，也没有改用其他版本正文。受影响的是嵌套调用底层记录、动态工具的补充测试、coding-agent 包版本元数据。已读 AgentSession、runner 和官方文档仍可支持本文明确引用的组合层事实，但不能声称覆盖未读文件。

### 文档字段与已读实现的差异

- `outputSchema` 注释描述 structuredContent 应匹配的结构，但已读核心执行路径没有运行时结果校验。结论限于该固定版本的已读路径。
- `replay` 注释涉及 durable intent 和未知结果恢复，但已读低层执行没有消费它，coding-agent wrapper 也未复制它。不能据此宣称恢复策略可用。
- `terminate` 容易被理解为强制终止，实际是全批一致时才跳过自动工具后续模型请求的提示，不等于 Run abort。
- `durationMs` 只包括 execute，不包括 hooks，也不是端到端耗时。

### 未运行和未展开范围

未运行导致实际并发、取消及时性、资源释放、性能和故障行为未验证。具体工具实现、完整权限、MCP、Provider、Session/Durable 和 UI 均为非目标。模型服务已执行工具及远程任务恢复没有足够证据。即使静态测试写了预期，本案例也不声称其通过。

## 范围变化与停止

没有新增来源、资料类别或研究问题。新增阅读仅限同一固定来源中直接实现核心校验和声明差异的 `packages/ai` 文件，以及计划允许的 coding-agent 扩展和组合层文件，已在本案例登记。既有 Loop/Session 案例没有被继承为 Tools 证据。

停止前已核对固定 HEAD、工作区和相关文件树，直接相关可取得候选均有采用或排除记录。继续阅读具体工具和 Provider 不会回答当前通用 Tools 问题，反而进入非目标。五份直接候选因 Blob 与网络限制无法取得，按停止条件保留明确缺口后停止。

本案例结构化覆盖结论建议为 `outcome: explicit_gap`：核心工具契约、参数校验、执行、结果、并发、取消和扩展交界已有可核查证据；缺口集中在五份无法取得的补充文件、未运行验证以及计划本就未展开的远程和恢复语义。这里的“已完成”只指本案例规定的覆盖动作已完成，不表示来源所有资料已读完。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制及其实现链如下，完整分析见本文[技术方案系统分析](#技术方案系统分析)：

1. **声明与执行实例分离**：`Tool`、`AgentTool`、`context.tools`、transcript system messages 和 `declareToolChanges` 共同提供模型声明历史与当前 loadout 的明确边界。
2. **三集合工具可见性**：coding-agent 的 registered、active/declared、callable 以及五类 ToolExposure 提供产品层对照，不能把隐藏声明等同不可调用或没有权限。
3. **确定的调用准入管线**：取消检查、按名解析、prepareArguments、schema 校验、before、再次取消检查形成可复用顺序；runToolCall 让嵌套调用复用同一管线。
4. **参数副本与兼容转换**：structuredClone、coercion、argumentsError 和 validator 缓存提供输入一致性机制；before/tool_call 改参后不重校验是必须同时保留的反例边界。
5. **逐项失败结果化**：未知、无效、截断、阻止、异常和取消都关联到调用结果，减少静默丢失；是否增加机器错误分类留给专题综合。
6. **三通道结果与持久投影**：content/details/structuredContent 面向不同消费者，ToolResultMessage 只保存选定字段；after 对 content 和 structuredContent 的合并规则提供一致性案例。
7. **并行结算与确定关联**：默认并行、顺序预检、整批 sequential 覆盖、完成事件按完成序、结果消息按源顺序，为并发与确定性不变量提供直接实现证据。
8. **进度与状态分层**：start/update/end、pendingToolCalls、结果消息和 activeRun 分别描述不同生命周期；迟到 update 屏蔽不代表外部工作停止。
9. **协作式取消边界**：AbortController 与 AbortSignal 提供最小机制，没有核心超时或强制资源终止保证，需要把“取消请求”“执行结束”“资源释放”分开写需求。
10. **可信扩展拦截**：tool_call/tool_result 的顺序、阻止、改参、结果 patch 和异常策略提供权限与审批交界；同进程 OS 权限说明它不是沙箱。
11. **终止提示不是恢复**：全批 terminate 规则和未消费的 replay 字段共同说明调度停止、持久声明恢复与副作用恢复必须分开研究。
12. **非功能验证重点**：确定性测试、调用关联、参数污染、更新生命周期、错误隔离、扩展信任、输出校验、超时取消、资源释放和恢复需要分别列验证目标，不能由静态字段或测试源码替代运行证据。

这些候选机制不替本项目作最终设计。正式需求还需与其他来源比较，区分来源事实、本质推导和项目约束，并在七列需求清单中独立写明适用对象、触发条件、处理行为、可观察结果和限定。
