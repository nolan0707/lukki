# OpenCode：Agent Tools 案例研究

## 基本信息

- 项目名称：OpenCode
- 仓库地址：https://github.com/anomalyco/opencode
- 许可证：未核对，不属于本案例的研究问题
- 主要 commit SHA：`ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`
- 补充测试 commit SHA：`01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd`，本次未使用
- 调研日期：2026-12-09
- 关联 Topic 与研究计划：[AGENT-003：Agent Tools 需求调研](../../../topics/AGENT-003-TOOLS-REQUIREMENTS/00-research-plan.md)
- source_id：`opencode`
- 状态：已完成（保留明确缺口；不代替 Topic 权威状态）
- 覆盖结论：`explicit_gap`。计划内固定版本路径核对和直接候选处置已完成；部分固定版本 blob 无法取得，且没有运行验证。

## 研究问题与范围

本案例回答研究计划中的五个问题，重点比较两种工具执行层：`packages/ai` 的通用内存型工具运行时，以及 `packages/core` 与 Session Runner 组成的持久化执行器。后者覆盖请求级工具快照、持久化工具事件、权限拒绝、取消和恢复。旧 [Loop 案例](README.md)与 [Session 案例](agent-session.md)只用于定位文件，不继承其阅读范围或结论。

- 覆盖方式：固定版本路径核对。
- 资料类型：固定提交中的源码、测试和 `specs/v2` 官方文档。
- 固定版本树：核对 `packages/ai/src/`、`packages/ai/test/`、`packages/core/src/tool/`、`packages/core/src/session/`、`packages/core/src/session/runner/`、`packages/core/src/session/execution/`、`packages/core/test/`、`packages/schema/src/`、`packages/plugin/src/effect/` 和 `specs/v2/` 中与工具直接相关的路径。
- 本地仓库状态：`external/opencode` 的工作区存在大量索引删除，不作为干净源码快照；正文均通过主要 commit 的 Git 对象读取，没有 reset、clean、切换版本或修复第三方仓库。
- 非目标：不展开具体内置工具生态、完整 Loop/Session/Provider/UI、权限产品、外部协议传输或模型采样策略。

## 来源与永久链接

除特别说明外，本文源码、测试和规范链接都固定到 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`。行为结论同时标明文件、符号或行范围。测试内容只是静态测试事实，不代表本次执行过测试。

核心入口包括：

- 通用工具类型与分发：[`packages/ai/src/tool.ts` 40–319][ai-tool]、[`packages/ai/src/tool-runtime.ts` 1–113][ai-runtime]。
- Core 注册表、快照与执行：[`packages/core/src/tool.ts` 55–184、200–759、785–904][core-tool]、[`packages/core/src/tool/runtime.ts` 1–180][core-runtime]。
- 公共结果和执行上下文：[`packages/schema/src/tool.ts` 1–236][schema-tool]。
- Runner 执行与持久化：[`packages/core/src/session/runner/step.ts` 1–477][step]、[`packages/core/src/session/runner/publish-stream-event.ts` 85–174、260–658][publisher]。
- 权限、恢复和输出：[`packages/core/src/session/model-request.ts` 250–479][model-request]、[`packages/core/src/session/execution/restart.ts` 439–564、807–877][restart]、[`packages/core/src/tool-output.ts` 1–216][tool-output]。
- 固定版本规范：[`specs/v2/tools.md` 1–177][spec-tools]。

## 资料发现与覆盖记录

固定版本目录或树清单已经核对。下表只登记直接相关候选和按类排除项；采用项的实际范围以“实际阅读记录”为准，搜索索引不代替正文。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `specs/v2/tools.md` | 问题 1、2、3、5 | 采用 | 工具公共契约、事件和失败语义的文档事实；见[实际阅读记录](#实际阅读记录) |
| `packages/ai/src/tool.ts` | 问题 1、2 | 采用 | 通用工具类型、codec、definition 和可选执行器 |
| `packages/ai/src/tool-runtime.ts` | 问题 1、2、3、4 | 采用 | 查找、输入输出校验、预期错误和批次并发 |
| `packages/ai/src/loop.ts` | 问题 1、2、3 | 采用 | 只读工具与模型历史交界：pending call、Provider 已执行过滤和结果回写 |
| `packages/ai/test/tool-runtime.test.ts` | 问题 2、3 | 采用 | 直接相关测试段落，验证测试设计覆盖的调用身份、结果投影和动态工具场景；未运行 |
| `packages/ai/test/tool-standard-schema.test.ts` | 问题 2 | 采用 | Standard Schema 输入输出、异步校验和定义转换场景；未运行 |
| `packages/ai/test/tool-schema-projection.test.ts` | 问题 2 | 排除（无法取得） | 固定版本 blob 缺失，未将其用于 Schema 投影行为证据 |
| `packages/ai/test/tool-stream.test.ts`、`tool-history.test.ts` | 问题 2、3 | 排除（无法取得） | 固定版本 blob 缺失；流式与历史结论只引用已读源码和其他测试 |
| `packages/core/src/tool.ts` | 问题 1、2、3、4 | 采用 | 可变注册表、请求快照、hooks、Durable 三阶段和调用上下文 |
| `packages/core/src/tool/runtime.ts` | 问题 2、3 | 采用 | definition、decode、settle 和结果规范化的直接实现 |
| `packages/plugin/src/effect/tool.ts` | 问题 2、3 | 采用 | `execute.before` / `execute.after` 的公共 hook 形状 |
| `packages/schema/src/tool.ts` | 问题 1、2、3 | 采用 | `Tool.Context`、`Tool.Result`、`DurableOptions` |
| `packages/schema/src/session-message.ts` | 问题 1、3 | 采用 | streaming/running/completed/error 工具状态字段 |
| `packages/schema/src/session-event.ts` | 问题 1、3 | 采用 | durable 与 ephemeral 工具事件及成功、失败终态 |
| `packages/core/src/session/model-request.ts` | 问题 2、3 | 采用 | 请求 definition 变换、工具映射、请求快照执行和拒绝恢复 |
| `packages/core/src/session/runner/step.ts` | 问题 1、3、4 | 采用 | 本地 Fiber、成功与失败结算、协作取消、兄弟停止和 handoff |
| `packages/core/src/session/runner/publish-stream-event.ts` | 问题 1、3 | 采用 | 调用、进度、本地结果和 Provider 已执行结果的持久化边界 |
| `packages/core/src/session/runner/llm.ts` | 问题 3、4 | 采用 | 遗留 streaming/running 工具的通用 aborted 清理 |
| `packages/core/src/session/execution/restart.ts` | 问题 3、4 | 采用 | Durable 接管顺序、后台任务、通知和 at-least-once 限制 |
| `packages/core/src/tool-output.ts` | 问题 3、5 | 采用 | 成功输出的行数、字节和全文保留策略 |
| `packages/core/test/tool-registry.test.ts` | 问题 2、3、4 | 采用 | 选读错误分类、身份、hooks、codec 和请求快照场景；未运行 |
| `packages/core/test/tool-schema.test.ts` | 问题 2 | 采用 | Effect、Standard Schema、Zod 和原始 JSON Schema 的定义与校验场景；未运行 |
| `packages/core/test/session-runner-tool-events.test.ts` | 问题 1、3 | 采用 | 本地与 Provider 已执行结果、输入边界、失败快照和重复输入场景；未运行 |
| `packages/core/test/session-tool-progress.test.ts` | 问题 3 | 采用 | 临时进度与持久终态的区分；未运行 |
| `packages/core/test/session-step.test.ts` | 问题 3、4 | 采用 | 权限拒绝、取消、defect、兄弟中断和 handoff 场景；未运行 |
| `packages/core/test/session-permission-decline.test.ts` | 问题 3 | 采用 | 权限拒绝的用户中断、claim 释放和重启行为场景；未运行 |
| `packages/core/test/durable-tool-restart.test.ts` | 问题 3、4 | 采用 | start/wait/cancel、跨进程接管和能力条件场景；未运行 |
| `packages/core/test/session-step-duplicate-tool-id.test.ts` | 问题 3、5 | 采用 | 重复调用 ID 的 defect 和 Step 失败清理场景；未运行 |
| `packages/core/test/tool-output.test.ts` | 问题 3、5 | 排除（补充覆盖未读） | 输出限界已由实现源码直接支持；未声称覆盖该测试的全部边界 |
| `packages/core/src/session/projector.ts`、`to-llm-message.ts`、`history.ts` | 问题 1、3 | 排除（无法取得） | Git 缺少 promisor blob，未联网补取；不登记投影和模型历史转换的内部实现事实 |
| Provider 专属实现和测试 | 问题 1、2 | 排除 | 完整 Provider 是非目标；只保留通用 `providerExecuted` 和 hosted result 交界 |
| `packages/core/src/tool/` 中文件、Shell、搜索等具体工具及其测试 | 问题 4 | 排除 | 具体工具生态属于计划非目标，只使用框架入口和跨工具测试 |
| 完整 MCP、权限产品、UI 和部署资料 | 问题 1、3、4 | 排除 | 超出已确认范围，不自动扩大研究问题 |
| 补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` | 全部 | 排除（本次不需要） | 主要版本已有权限、取消和恢复的直接测试，不混合两个版本的事实 |

本次只在同一固定来源内补读了计划允许的源码、测试和规范，没有新增来源、资料类别或研究问题。

## 术语与阅读约定

- **工具声明（`Tool` / definition）**：向运行时表示名称、描述、输入和可选输出结构的值。Core 还会把它投影为模型请求的 definition。声明可以没有本地 `execute`，因此声明存在不等于本进程负责执行。[`packages/ai/src/tool.ts`：Tool/definition，80–222][ai-tool]
- **工具调用（tool call）**：模型产生的调用标识、名称和输入。它不是已经获准执行的请求，也不是执行结果。[`packages/schema/src/tool.ts`：CallID/Context，27–95][schema-tool]
- **执行请求**：Core 在请求快照中把调用、会话身份、进度、取消和本次可用 definitions 组合后交给执行器的输入。[`packages/core/src/tool.ts`：Snapshot/ExecuteInput，55–184][core-tool]
- **`ToolSettlement` 与 `Tool.Result`**：通用 AI 层区分模型可见 `result` 和可选结构化 `output`；Core 公共结果使用 `output`、`content`、`metadata`。二者所处层次不同，不能只凭同名字段互换。[`packages/ai/src/tool-runtime.ts`：DispatchResult/ToolSettlement，12–68][ai-runtime] [`packages/schema/src/tool.ts`：Result，96–130][schema-tool]
- **Provider 已执行工具**：模型服务已经执行并返回结果的工具。它仍形成 Session 工具事实，但不进入本地 `ToolRuntime.dispatch` 或 Core 本地 Fiber。[`packages/ai/src/loop.ts`：pendingCalls，176–220][ai-loop] [`packages/core/src/session/runner/step.ts`：tool-call 分支，126–193][step]
- **请求快照（`Tool.Snapshot`）**：一次模型请求捕获的 definitions 与执行器组合。后续注册表变化不改写这次请求已经配对的声明和执行工具。[`packages/core/src/tool.ts`：Snapshot 与 snapshot，55–184、566–690][core-tool] [`packages/core/test/tool-registry.test.ts` 1842–1853][test-registry]
- **Durable 工具**：把 `start`、保存的 JSON `data`、`wait` 和 `cancel` 分开的工具执行形式。它允许符合条件的跨进程接管，不表示任意外部副作用恰好发生一次。[`packages/schema/src/tool.ts`：DurableOptions，158–236][schema-tool] [`packages/core/src/session/execution/restart.ts` 128–143][restart-boundary]
- **durable / ephemeral 事件**：本文沿用源码字段名。durable 表示可持久化并参与 Session 事实重建的事件；ephemeral 表示临时流事件。输入 delta 和 Progress 属于后者，Called、Durable、Success、Failed 等属于前者。[`packages/schema/src/session-event.ts` 484–597][session-event]

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [`specs/v2/tools.md`][spec-tools] | 1–177 全文 | 文档事实 | 工具声明、结果字段、请求快照、失败和持久终态的规范承诺 |
| [`packages/ai/src/tool.ts`][ai-tool] | 40–319 的直接相关段落 | 源码事实 | Tool、CompiledTool、codec、definition、可选 execute 和 WeakMap 缓存 |
| [`packages/ai/src/tool-runtime.ts`][ai-runtime] | 1–113 全文 | 源码事实 | dispatch、runTools、错误转换、输出 encode 和无上限并发 |
| [`packages/ai/src/loop.ts`][ai-loop] | 20–99、176–258 | 源码事实 | pendingCalls、Provider 已执行过滤、非法 JSON 预结算和结果历史顺序 |
| [`packages/ai/test/tool-runtime.test.ts`][test-ai-runtime] | 25–484 的直接相关场景 | 源码事实 | namespaced 分发、调用身份、output/result 投影、动态工具；未读其余场景 |
| [`packages/ai/test/tool-standard-schema.test.ts`][test-ai-standard] | 1–183 全文 | 源码事实 | Zod、Valibot、异步校验、默认值和输出校验场景 |
| [`packages/core/src/tool.ts`][core-tool] | 55–184、200–759、785–904 的直接相关段落 | 源码事实 | 注册表、请求快照、executeTool、hooks、Durable 和嵌套调用交界 |
| [`packages/core/src/tool/runtime.ts`][core-runtime] | 1–180 | 源码事实 | definition、decode、execute、settle、content 规范化和原始 JSON Schema codec |
| [`packages/plugin/src/effect/tool.ts`][plugin-tool] | 1–69 全文 | 源码事实 | ToolEditor 与 execute.before/after hook 类型 |
| [`packages/schema/src/tool.ts`][schema-tool] | 1–236 全文 | 源码事实 | Context、Result、DurableOptions 和 idempotent 声明 |
| [`packages/schema/src/session-message.ts`][session-message] | 136–186 | 源码事实 | streaming、running、completed、error 状态字段 |
| [`packages/schema/src/session-event.ts`][session-event] | 484–597 | 源码事实 | 工具输入、调用、Durable、Progress、Success、Failed 事件 |
| [`packages/core/src/session/model-request.ts`][model-request] | 250–479 | 源码事实 | definition 深拷贝、hook 映射、快照执行和拒绝 Cause 恢复 |
| [`packages/core/src/session/runner/step.ts`][step] | 1–477 全文 | 源码事实 | 本地 Fiber、成功截断、失败分类、停止兄弟、5 秒协作取消和 handoff |
| [`packages/core/src/session/runner/publish-stream-event.ts`][publisher] | 85–174、260–658 的工具相关段落 | 源码事实 | 并发发布约束、调用去重、进度、Success/Failed 和 hosted result |
| [`packages/core/src/session/runner/llm.ts`][llm] | 425–489 | 源码事实 | settleStaleToolCalls 对遗留调用的 aborted 结算 |
| [`packages/core/src/session/execution/restart.ts`][restart] | 85–234、249–288、375–564、625–896 的直接相关段落 | 源码事实 | DurableTools、接管、后台通知、恢复顺序和 at-least-once 限定 |
| [`packages/core/src/tool-output.ts`][tool-output] | 1–216 的常量、截断、保存和清理段落 | 源码事实 | 2000 行、50 KiB、7 天保留和保存失败回退 |
| [`packages/core/test/tool-registry.test.ts`][test-registry] | 1160–1279、1365–1574、1710–1874 | 源码事实 | 错误/defect、身份、hook 归一化、codec、Zod 和快照执行场景 |
| [`packages/core/test/tool-schema.test.ts`][test-tool-schema] | 1–419 | 源码事实 | 结构投影、空输入、Standard Schema 和 Zod 场景 |
| [`packages/core/test/session-runner-tool-events.test.ts`][test-runner-events] | 1–335、491–574 | 源码事实 | 输入边界、本地/hosted 成功、失败快照和重复输入场景 |
| [`packages/core/test/session-tool-progress.test.ts`][test-progress] | 1–159 全文 | 源码事实 | Progress 不持久化，Success/Failed 持久化终态 metadata |
| [`packages/core/test/session-step.test.ts`][test-step] | 280–644 | 源码事实 | 协作停止、权限拒绝、defect、兄弟中断和 handoff 场景 |
| [`packages/core/test/session-permission-decline.test.ts`][test-decline] | 120–248 | 源码事实 | 用户中断、claim 释放、不进入 suspended 列表和 parked 输入场景 |
| [`packages/core/test/durable-tool-restart.test.ts`][test-durable] | 1–323、370–560 | 源码事实 | start 一次、wait 接管、能力关闭、嵌套调用和 cancel 场景；未读 324–369 对应场景 |
| [`packages/core/test/session-step-duplicate-tool-id.test.ts`][test-duplicate] | 65–140 | 源码事实 | 重复 ID defect、工具 error 和 Step failed 场景 |

## 运行验证

本次没有执行第三方构建、脚本、安装、测试、网络服务或真实模型，也没有产生 API 费用。所有测试结论仅表示固定版本测试源码声明了相应场景和断言，不表示这些测试在本机通过。取消及时性、实际外部资源停止、并发性能、崩溃恢复和副作用次数均无运行事实支持。

## 对研究问题的回答

### 问题 1：概念、领域模型和能力边界

OpenCode 至少有三个不能合并的层次。通用 AI 层接收工具数组和调用，完成查找、decode、可选执行、encode 与模型结果构造；Core 注册表保存可变工具集合，并为一次模型请求固定 definitions 与执行器；Session Runner 把调用、执行和终态写成持久事件。[`tool-runtime.ts`：dispatch/runTools，20–113][ai-runtime] [`tool.ts`：Snapshot，55–184][core-tool] [`step.ts`：本地执行与发布，126–330][step]

工具声明、调用、执行请求、执行结果和持久事实分别由不同对象承载。特别是 Core `Tool.Result.output` 是程序消费的结构化值，`content` 是模型可见内容；规范化 `SessionEvent.Tool.Success` 保存 `content` 和可选 `metadata`，不保存通用结构化 `output` 字段。[`schema/src/tool.ts`：Result，96–130][schema-tool] [`schema/src/session-event.ts`：Success，548–578][session-event] [`session-runner-tool-events.test.ts` 127–176][test-runner-events]

本地工具与 Provider 已执行工具共用调用和终态事实，但执行路径不同。通用 `pendingCalls` 过滤 `providerExecuted === true`；Step 也只给非 Provider 已执行的 `tool-call` 创建本地 Fiber。Provider 的 `tool-result` 由 Publisher 规范化后持久化，不能描述成再次调用本地工具。[`loop.ts` 176–220][ai-loop] [`step.ts` 126–193][step] [`publish-stream-event.ts`：tool-result 分支，361–477][publisher]

### 问题 2：声明、注册、发现、校验和调用

通用 AI 层支持 Effect Schema、Standard Schema/Standard JSON Schema 和原始 JSON Schema 三类输入。Effect 与 Standard Schema 经过 decode/encode；原始 JSON Schema 在通用层的输入 decode 直接成功返回原值。Core 另有 `codecFor`，会尝试为原始 JSON Schema 构造校验 codec，但构造失败的代码路径回退为原值传递。因此不能把“所有原始 JSON Schema 输入都经过严格校验”写成该版本的统一源码事实。[`ai/src/tool.ts`：codecFor，101–222][ai-tool] [`core/src/tool/runtime.ts`：codecFor/decode，29–116][core-runtime]

Core 注册表负责名称规范化、保留名、作用域注册和覆盖；无效注册记录错误并跳过，不删除其他健康工具。请求产生时捕获 Snapshot，模型所见 definition 与实际执行工具在该快照中配对。静态测试还设计了“注册表后来替换同名工具，旧请求仍执行旧工具”的场景。[`core/src/tool.ts`：transform/snapshot，200–690][core-tool] [`tool-registry.test.ts` 1406–1419、1842–1853][test-registry]

请求 hook 先得到 description 和 inputSchema 的深拷贝。Hook 后定义先按对象身份、再按名称映射回原工具；重命名因此仍能执行原工具，新发明且无法映射的定义被丢弃。执行时同一份 Hook 后 definitions 被传回 `tools.execute`，未在该请求提供的工具不能借注册表中的新值绕过请求边界。[`model-request.ts` 250–420][model-request] [`core/src/tool.ts`：executeTool/definitions，566–759][core-tool]

输入 decode 失败不会调用执行器，输出 encode/settle 失败不会形成成功结果。未知工具、请求未提供工具和缺少本地执行器都有错误反馈；`execute.before` 可以修改或拒绝调用，`execute.after` 可以观察并转换结算结果，最终结果还会再规范化。[`tool-runtime.ts` 20–86][ai-runtime] [`core/src/tool/runtime.ts` 67–180][core-runtime] [`plugin/src/effect/tool.ts` 20–69][plugin-tool] [`tool-registry.test.ts` 1171–1233、1421–1498、1718–1806][test-registry]

调用上下文包含 `sessionID`、`agent`、`messageID`、调用 `id`、进度函数和嵌套调用入口；可选字段还承载取消和部署能力。通用 AI 层的 `ToolExecuteContext` 更窄，只有调用 `id/name/namespace`，不能把 Core 的会话上下文当成通用层必需字段。[`ai/src/tool.ts`：ToolExecuteContext，40–55][ai-tool] [`schema/src/tool.ts`：Context，53–95][schema-tool] [`tool-registry.test.ts` 1372–1405][test-registry]

### 问题 3：生命周期与失效语义

通用 `dispatch` 只把明确的 `Tool.Error` / `ToolFailure` 转成模型可见失败，不广泛吞掉中断和 defect。Core 同样区分预期 `Tool.Error`、权限拒绝、取消和实现缺陷；Step 在各自工具 Fiber 内结算普通 `Tool.Error`，把拒绝、interrupt 和 die 留给 Step 分类。[`tool-runtime.ts` 20–86][ai-runtime] [`step.ts`：runTool/classifyToolExits，194–330、371–424][step] [`tool-registry.test.ts` 1171–1233][test-registry]

权限拒绝在底层可作为 defect 传播，避免具体工具把它捕获成普通业务结果。`model-request.ts` 只从 Cause 中恢复明确的 `Permission.DeclinedError` 或 `QuestionTool.CancelledError`，包括包装在 `Tool.Error` 中的拒绝原因。Step 收到首个权限拒绝或其他需停止的失败后会停止仍在运行的兄弟工具，而不是等待全部自然结束；拒绝调用写成 aborted 错误，整个 Step 标记 interrupted。静态端到端测试还声明拒绝会释放执行 claim、不进入 suspended 列表，并且只发出一次模型请求。[`model-request.ts` 421–479][model-request] [`step.ts` 280–424][step] [`session-permission-decline.test.ts` 120–248][test-decline]

用户停止区分协作取消和立即中断。正在等待 `cancel` 的工具先收到协作停止信号，未等待的工具立即中断；协作工具最多等待 5 秒，之后也强制中断。协作工具可以用自己的 `Tool.Error` 和部分进度 metadata 结算，其他未结算工具由 Step 补写 interrupted。这里的静态机制不证明外部进程或远程资源已经停止。[`step.ts`：makeCancel/stopTools，20–99、331–424][step] [`session-step.test.ts` 280–430][test-step]

工具状态为 `streaming → running → completed/error`。完整输入边界、调用、Durable 阶段数据和终态是 durable 事件；输入 delta 和 Progress 是临时事件。Progress 不直接改写持久 running metadata，Publisher 在内存中保留当前进度快照，失败时与失败 metadata 合并后写出一个自包含 Failed 终态，因此读取终态不需要重放全部临时 Progress。[`session-message.ts` 136–186][session-message] [`session-event.ts` 484–597][session-event] [`publish-stream-event.ts` 478–658][publisher] [`session-tool-progress.test.ts` 1–159][test-progress] [`session-runner-tool-events.test.ts` 261–335][test-runner-events]

普通恢复会把遗留 streaming/running 工具补写为 aborted `Tool.Failed`。Durable 是另一条有条件的恢复路径：`start` 返回 JSON data 后发布 `SessionEvent.Tool.Durable`，handoff 时保留 running 和 data；新进程只对允许接管的工具集合、running 且已有 data 的调用重新执行 `wait`，不重新 `start`。[`llm.ts`：settleStaleToolCalls，425–489][llm] [`core/src/tool.ts`：runDurable/durableRunner，700–904][core-tool] [`restart.ts`：recoverDurableCalls，513–564][restart]

Restart 在启动普通直接恢复之前处理 Durable 调用。接管时，原工具调用先以“移到后台”的 `Tool.Success` 结算，实际 wait 结果随后通过 `source=durable` 的 synthetic notice 回到会话。接管的 wait 在 turn 外运行，不能嵌套调用其他工具。功能开关关闭、第二进程不具备能力、工具不在允许集合或调用属于嵌套路径时，不能套用顶层 Durable 接管语义。[`restart.ts` 439–510、807–877][restart] [`durable-tool-restart.test.ts` 1–323、370–560][test-durable]

源码明确把恢复描述为 at-least-once，并指出本地协调不能防止崩溃后的重复外部副作用。`Tool.idempotent` 只是工具作者对可安全重复执行的声明，不是注册表自动证明；Durable 接管也不等于 exactly-once。[`restart.ts` 128–143][restart-boundary] [`schema/src/tool.ts`：Info.idempotent，131–157][schema-tool]

### 问题 4：使用场景增加的要求

- **单个与并行调用**：通用 `runTools` 使用 `concurrency: "unbounded"`，结果仍按调用顺序写回模型历史；Core 为每个本地调用建立独立 Fiber，权限拒绝等失败可以停止兄弟调用。该版本没有在已读通用入口中给出统一并发上限或互斥策略，资源约束不能从“支持并行”推导出来。[`tool-runtime.ts` 88–113][ai-runtime] [`loop.ts` 221–258][ai-loop] [`step.ts` 126–330][step]
- **短任务与长任务**：短调用可直接在 Fiber 内结算；长任务可以使用进度、协作取消和符合条件的 Durable 接管。三者的观察事实和资源保证不同，进度发出、调用终态和外部资源释放不能合并为同一个完成信号。[`session-event.ts` 484–597][session-event] [`step.ts` 331–424][step] [`restart.ts` 439–510][restart]
- **本地与模型服务已执行**：本地结果经过 Core settle、输出限界和 `toolExecution`；Provider 已执行结果由 Publisher 的 `tool-result` 分支形成规范内容并标记 `executed=true`。两条路径可以共用持久状态，但不能共用“本地已执行”的解释。[`step.ts` 126–330][step] [`publisher` 361–477][publisher] [`session-runner-tool-events.test.ts` 127–176][test-runner-events]
- **有人监督与无人值守**：有人监督时，权限拒绝是独立控制结果，并会停止兄弟调用；无人值守或跨进程场景需要显式恢复策略、能力协商和重复副作用边界，不能只依赖进程内取消。[`step.ts` 280–424][step] [`restart.ts` 128–143、513–564][restart-boundary]
- **只读与有副作用工具**：框架提供相同的声明和执行入口，但没有从已读公共类型自动证明一个工具只读或幂等。副作用安全需要工具作者声明、执行协议和部署共同支撑，不能由 schema 校验代替。[`schema/src/tool.ts` 96–236][schema-tool] [`restart.ts` 128–143][restart-boundary]

### 问题 5：可汇入功能与非功能需求的证据

固定版本证据支持后续综合讨论以下能力，但不替本项目直接作需求决策：

1. 把声明、调用、执行请求、执行结果和持久事实分开，并为每次请求固定声明与执行器的对应关系。[`core/src/tool.ts` 55–184、566–690][core-tool]
2. 分别校验输入和输出；无效输入不得执行，无效输出不得形成成功结果，同时保留原始 JSON Schema 回退这一实现限制。[`core/src/tool/runtime.ts` 29–180][core-runtime] [`specs/v2/tools.md` 54–103][spec-tools]
3. 同时承载程序消费的结构化值和模型可见内容，并明确 Session 终态实际持久化哪些字段。[`schema/src/tool.ts` 96–130][schema-tool] [`session-event.ts` 548–597][session-event]
4. 区分预期失败、权限拒绝、取消和 defect；并行调用需要独立结算和确定的调用 ID 关联，拒绝不能静默降级成普通业务失败。[`step.ts` 194–424][step] [`session-step-duplicate-tool-id.test.ts` 77–140][test-duplicate]
5. 区分临时进度、持久终态、结果进入模型历史和外部资源释放；失败终态应能自包含恢复所需的错误和最终进度快照。[`publisher` 478–658][publisher]
6. 对长任务把协作取消、强制中断和跨进程接管作为不同机制；只有具备保存数据、允许工具集合和部署能力时才激活 Durable 接管。[`step.ts` 331–424][step] [`restart.ts` 439–564][restart]
7. 成功输出需要有界模型预览和明确的全文保留策略。OpenCode 默认限 2000 行、50 KiB，全文默认保留 7 天；全文保存失败仍返回有界预览，并在提示文本中说明未保存。[`tool-output.ts` 1–216][tool-output]
8. 对恢复和重试公开 at-least-once 等真实边界，不把 `idempotent` 字段或 Durable 名称解释为系统自动保证。[`restart.ts` 128–143][restart-boundary] [`schema/src/tool.ts` 131–157][schema-tool]

## 技术方案系统分析

### 1. 实现定位与分层

通用 AI 层是可独立使用的低层工具闭环：工具值编译为 definition 和 codec，`dispatch` 执行单次调用，`runTools` 处理一批 pending calls，Loop 把结果写回消息历史。它没有 Session 持久事件和跨进程恢复职责。[`ai/src/tool.ts` 80–319][ai-tool] [`ai/src/tool-runtime.ts` 1–113][ai-runtime] [`ai/src/loop.ts` 176–258][ai-loop]

Core 工具服务是在其上的有状态注册与策略层：注册表可以变化，Snapshot 固定单次请求，hooks 调整定义和调用，Durable 把执行拆为可保存阶段。Session Runner 则是持久化执行器，负责 Fiber、事件、取消和恢复。产品主路径不能把这三层压缩成一个“工具函数调用”。[`core/src/tool.ts` 55–184、200–904][core-tool] [`step.ts` 1–477][step]

### 2. 端到端控制流

本地调用的主路径如下：

```text
Core 捕获工具 Snapshot
  → model-request 复制并变换 definitions，保留定义到原工具的映射
  → Provider 产生完整 tool-call
  → Publisher 检查调用 ID、名称和输入，发布 durable Tool.Called
  → 非 providerExecuted 调用创建独立 Fiber 和 Cancel
  → 请求快照 executeTool：before hook → decode → execute/Durable → settle → after hook
  → 成功结果经 ToolOutput.truncate
  → Publisher.toolExecution 发布 durable Tool.Success
     或普通 Tool.Error → Publisher.failTool 发布 durable Tool.Failed
  → Session 投影为 completed/error，后续模型历史使用规范化 content
```

各步分别由 [`model-request.ts` 250–420][model-request]、[`step.ts` 126–330][step]、[`core/src/tool.ts` 566–759][core-tool] 和 [`publisher` 260–658][publisher] 支持。投影内部实现因 blob 缺失未读，所以最后一步只引用事件 schema、Runner 测试和公开状态字段，不声称掌握投影算法。

Provider 已执行调用的分支是：

```text
providerExecuted tool-call
  → durable Tool.Called，但不创建本地 Fiber
  → Provider tool-result
  → Publisher 规范化 content/native metadata
  → durable Tool.Success 或 Tool.Failed，executed=true
```

证据见 [`loop.ts` 176–220][ai-loop]、[`step.ts` 126–193][step] 和 [`publisher` 361–477][publisher]。

权限拒绝、用户停止和 handoff 是另外三条控制路径，不是普通成功路径的字符串变体：拒绝会停止兄弟并形成用户中断；停止会按协作能力取消或中断；已准备 handoff 且非用户原因时可以保留未结算 running 调用，让下一进程处理。[`step.ts` 280–477][step]

### 3. 状态与事实流

- **声明和编译缓存**：通用 AI 层以 `WeakMap<Tool, CompiledTool>` 按工具对象缓存 codec 和 definition；Core 注册表持有当前可变集合，请求 Snapshot 持有当次配对。[`ai/src/tool.ts` 80–222][ai-tool] [`core/src/tool.ts` 200–690][core-tool]
- **当前调用状态**：Publisher 在 Provider 循环和多个工具 Fiber 的并发调用下维护调用是否已存在、是否已结算及当前进度快照。源码注释要求状态标记在首个 await 前同步完成，并提醒事件消费按 ID/ordinal 折叠，不能假定跨来源全局顺序。[`publisher` 85–174、260–361][publisher]
- **持久工具事实**：Called 固定完整对象输入，Durable 固定阶段 data，Success/Failed 固定终态；Success 保存非空 content 和可选 metadata，Failed 保存错误及可选 content/metadata。[`session-event.ts` 484–597][session-event] [`session-message.ts` 136–186][session-message]
- **临时观察**：Input.Delta 和 Progress 用于流式观察，不承担完整输入或最终 metadata 的持久事实职责。[`session-event.ts` 484–597][session-event] [`session-tool-progress.test.ts` 1–159][test-progress]
- **恢复事实**：普通遗留调用由 `settleStaleToolCalls` 补写 aborted；Durable data 留在 running 状态中，Restart 据此重新 wait。原调用的“已转后台”和后续实际结果通知是两个事实，不应合并为一次执行终态。[`llm.ts` 425–489][llm] [`restart.ts` 439–510][restart]

### 4. 关键策略及归属

| 策略 | 实际归属 | 机制与边界 |
| --- | --- | --- |
| 并发与结果顺序 | 通用 `runTools`、Core Step | 通用批次无上限并发且保持结果顺序；Core 每调用一个 Fiber，拒绝可停止兄弟。未读证据不支持统一并发上限或互斥保证。[`tool-runtime.ts` 88–113][ai-runtime] [`step.ts` 126–424][step] |
| 调用准入与变换 | Core model-request、hooks、Snapshot | Hook 后 definitions 同时约束模型可见集合与实际执行集合；新定义不能凭空获得执行器。[`model-request.ts` 250–420][model-request] |
| 错误隔离 | 通用 dispatch、Core settle、Step | 普通 Tool.Error 模型可见；interrupt/defect 不被广泛吞掉；权限拒绝单独恢复和分类。[`tool-runtime.ts` 20–86][ai-runtime] [`step.ts` 194–424][step] |
| 取消与超时 | Core Step、具体工具的 cancel 等待 | 用户停止提供协作信号，5 秒后强制中断；这不是所有工具通用业务超时，也不证明外部资源停止。[`step.ts` 20–99、331–424][step] |
| 输出限界 | Runner 成功结算前、`tool-output.ts` | 默认 2000 行、50 KiB；全文文件保留 7 天，成功事件保留有界预览和截断 metadata。[`tool-output.ts` 1–216][tool-output] [`step.ts` 194–280][step] |
| 恢复 | Runner llm、Session Restart、Durable 工具 | 普通遗留调用补写 aborted；符合条件的 Durable 调用先接管再恢复，整体为 at-least-once。[`llm.ts` 425–489][llm] [`restart.ts` 128–143、807–877][restart-boundary] |
| 重试、背压和互斥 | 未形成本案例结论 | 已读直接工具入口没有给出可推广的通用策略；完整 Loop/Provider 重试和背压属于非目标，不推测。 |

### 5. 方案如何解决问题

请求 Snapshot 解决注册表变化与模型已见声明不一致的问题；definition 对象身份映射又允许 hook 重命名而不丢失执行器。Publisher 把完整调用和终态作为持久事实，避免恢复依赖临时 delta。独立 Fiber 让并行工具分别结算，首个权限拒绝再作为批次级控制信号停止兄弟。[`model-request.ts` 250–420][model-request] [`publisher` 85–174、260–658][publisher] [`step.ts` 126–424][step]

结果双通道让程序值和模型内容不必互相序列化猜测；输出限界把模型上下文成本与全文保留分开。普通失败、中断、权限拒绝和 Durable 转后台分别留下不同事实，使后续模型和恢复器不必仅从错误文本推断执行阶段。[`schema/src/tool.ts` 96–130][schema-tool] [`tool-output.ts` 1–216][tool-output] [`session-event.ts` 484–597][session-event] [`restart.ts` 439–510][restart]

### 6. 代价、替代路径与边界

以下为调研推断，依据是上述源码结构，不是 OpenCode 文档中的自我评价：

- 两层工具运行时和 Core 的再次 codec/settle 增加了语义对齐成本。原始 JSON Schema 在通用层直接传递、Core 构造失败又回退，说明“声明可投影”和“输入严格校验”必须分别核对。[`ai/src/tool.ts` 101–222][ai-tool] [`core/src/tool/runtime.ts` 29–116][core-runtime]
- Snapshot、深拷贝和对象身份映射维持请求一致性，但 hook 可以重命名和替换结果，增加调试与兼容矩阵。新定义被静默丢弃也要求可观察性，否则扩展作者可能误以为它已经可执行。[`model-request.ts` 250–420][model-request]
- Publisher 的同步状态标记、调用去重和终态检查反映并发事件协议本身较复杂。没有全局跨来源顺序这一前提，消费者必须按事件标识和版本处理，而不能依赖回调到达先后。[`publisher` 85–174][publisher]
- 无上限并发把资源压力留给工具或外部策略；每工具 Fiber 和兄弟停止改善隔离，却不自动提供公平性、限流或互斥。[`tool-runtime.ts` 88–113][ai-runtime] [`step.ts` 126–424][step]
- Durable 接管把原调用结果与实际后台结果拆成两个通知阶段，能支持进程交接，但消费者需要理解“ moved to background ”不是实际任务成功。能力开关、允许工具集合和 turn 外禁止嵌套调用也限制了可迁移性。[`restart.ts` 439–564][restart]
- 全文输出文件引入文件系统生命周期和保留成本；保存失败仍返回成功预览有利于保留工具结果，但消费者必须读取提示和 metadata，不能假定 `outputPath` 必然存在。[`tool-output.ts` 1–216][tool-output]

## 推断与假设

1. **调研推断**：可跨项目讨论的最小抽象应分离定义、调用、执行请求、结果和持久事实；OpenCode 的三层结构证明这些概念可以具有不同生命周期，但不证明所有项目都需要三层模块。
2. **调研推断**：请求级声明与执行器配对是避免“模型看到 A、实际执行 B”的直接机制；其他实现也可以用不可变注册表或请求版本号达到同一不变量，不能限定为对象身份映射。
3. **调研推断**：权限拒绝应作为控制结果而不是普通工具业务失败，否则具体工具的广泛错误捕获可能吞掉拒绝，兄弟工具也无法及时停止。OpenCode 的 defect/Cause 路径是一个实现选择，不是唯一方案。
4. **调研推断**：长任务恢复至少需要持久关联数据、重新等待或查询协议和结果通知路径；`start/wait/cancel` 是候选分解，不是已确认的公共接口。
5. **未验证假设**：没有运行证据，不能假设 5 秒协作停止覆盖所有外部资源、无上限并发在实际部署安全、Durable 接管不会重复副作用，或全文文件清理一定按 7 天执行。
6. **待补证据**：投影和模型历史转换的内部实现、部分 Schema 投影测试、通用互斥与业务超时策略仍未覆盖；如这些边界影响后续需求，需要登记补证，而不是从相邻文件推测。

## 失败、差异与限制

- **规范与 Schema 命名差异**：固定版本 `specs/v2/tools.md` 示例使用 `callID`，实际 Session 工具事件和消息字段使用 `id`。后续综合应保留这一版本差异，不把示例字段名当作源码协议。[`specs/v2/tools.md` 54–132][spec-tools] [`session-event.ts` 500–597][session-event]
- **原始 JSON Schema 校验边界**：规范要求无效输入不执行；通用 AI 层对原始 JSON Schema 输入直接传递，Core 的 codec 构造失败路径也回退为原值。这一实现细节限制了对所有 Schema 形式统一保证的表述。[`ai/src/tool.ts` 101–222][ai-tool] [`core/src/tool/runtime.ts` 29–116][core-runtime] [`specs/v2/tools.md` 54–103][spec-tools]
- **固定版本 blob 缺失**：`projector.ts`、`to-llm-message.ts`、`history.ts`、`tool-schema-projection.test.ts`、`tool-stream.test.ts`、`tool-history.test.ts` 读取时缺少 promisor blob；Git 尝试访问远端失败。本次没有继续联网获取，也没有把这些文件登记为已读。
- **本地工作区异常**：工作区存在大量索引删除，因此只使用固定 SHA 对象；这不影响已读取对象的版本归属，但不能把当前工作区当作该 commit 的干净检出。
- **恢复能力边界**：Durable 接管要求 `full_codemode`、允许接管工具集合、running data 和第二进程能力；普通调用、嵌套调用或功能关闭时行为不同。[`restart.ts` 513–564][restart] [`durable-tool-restart.test.ts` 370–560][test-durable]
- **无运行保证**：测试未运行，无法确认实际取消时延、资源清理、崩溃恢复、输出文件清理、性能或副作用次数。
- **范围限制**：没有展开具体工具、完整 Provider、权限产品、MCP、Loop/Session/UI，也没有回答通用互斥、业务超时、重试和背压的完整策略。

## 范围变化与停止

计划要求的固定版本树核对已完成，直接相关候选均有采用、排除或无法取得记录。`execution/restart.ts`、必要的 schema、hook 类型和直接测试属于同一固定来源内的计划内补读，没有新增来源、资料类别或研究问题。

主要版本已经能回答通用工具运行时、请求快照、持久事件、权限拒绝、取消和恢复之间的关键差异，因此未使用补充测试版本。继续阅读具体工具或 Provider 只会扩大非目标范围，不能补足当前缺口。缺失 blob 需要能够取得同一 commit 的对象后再补；运行保证需要另行确认环境、命令和故障注入范围。基于这些明确缺口，本案例以 `explicit_gap` 完成当前覆盖动作，不声明 OpenCode 全仓库或全部 Tools 问题已经覆盖。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，完整实现链见[技术方案系统分析](#技术方案系统分析)：

1. 用请求级不可变快照配对模型声明与实际执行器，并把 hooks 后的可见集合同时用于执行准入。
2. 将输入 decode、执行、输出 settle 和结果规范化分为独立边界；对原始 JSON Schema 等不支持完整 codec 的形式公开降级行为。
3. 结果同时保留程序值与模型内容，但由持久层明确选择需要重建的字段，避免把内部结构化值直接当外部协议。
4. 本地执行与 Provider 已执行结果分别进入持久化路径，共用调用身份和规范终态，不虚构一次本地执行。
5. 预期失败、权限拒绝、取消、defect 和进程交接分别建模；并行调用独立结算，拒绝可以停止兄弟调用。
6. 临时进度与持久终态分离，失败终态携带错误和最终进度快照；输出预览限界与全文保留分开。
7. 协作取消、强制中断和 Durable 接管按场景激活；跨进程恢复公开 at-least-once 和能力条件，不承诺外部副作用 exactly-once。
8. 通用工具闭环、请求策略和持久化执行器可以独立分层；后续设计应决定本项目需要哪一层，而不是复制 OpenCode 的全部产品机制。

[ai-tool]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/tool.ts#L40-L319
[ai-runtime]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/tool-runtime.ts#L1-L113
[ai-loop]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/loop.ts#L20-L258
[test-ai-runtime]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/test/tool-runtime.test.ts#L25-L484
[test-ai-standard]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/test/tool-standard-schema.test.ts#L1-L183
[core-tool]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/tool.ts#L55-L904
[core-runtime]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/tool/runtime.ts#L1-L180
[plugin-tool]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/plugin/src/effect/tool.ts#L1-L69
[schema-tool]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/tool.ts#L1-L236
[session-message]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-message.ts#L136-L186
[session-event]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-event.ts#L484-L597
[model-request]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/model-request.ts#L250-L479
[step]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/step.ts#L1-L477
[publisher]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/publish-stream-event.ts#L85-L658
[llm]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts#L425-L489
[restart]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts#L439-L896
[restart-boundary]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts#L96-L143
[tool-output]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/tool-output.ts#L1-L216
[spec-tools]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/specs/v2/tools.md#L1-L177
[test-registry]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/tool-registry.test.ts#L1160-L1874
[test-tool-schema]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/tool-schema.test.ts#L1-L419
[test-runner-events]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-runner-tool-events.test.ts#L1-L574
[test-progress]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-tool-progress.test.ts#L1-L159
[test-step]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-step.test.ts#L280-L644
[test-decline]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-permission-decline.test.ts#L120-L248
[test-durable]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/durable-tool-restart.test.ts#L1-L560
[test-duplicate]: https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-step-duplicate-tool-id.test.ts#L65-L140
