# Codex：Agent Tools 案例研究

## 基本信息

- 项目名称：Codex
- commit SHA：`bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`
- 调研日期：2026-12-09
- 关联 Topic 与研究计划：[AGENT-003：Agent Tools 需求调研](../../../topics/AGENT-003-TOOLS-REQUIREMENTS/00-research-plan.md)
- `source_id`：`codex`
- 覆盖方式：固定版本路径核对，并按研究问题定向阅读源码与测试。
- 状态：已完成本次取证，保留明确证据缺口。
- 案例结果：`explicit_gap`。来源缺口来自部分克隆缺少固定 blob 且远端取件失败；第三方测试未运行是另一项验证限制。二者不影响已经链接的源码事实，但限制规格规划、MCP 深层调用和运行时保证的结论范围。

## 研究问题与范围

本案例回答研究计划中的五个问题，但只形成 Codex 实现事实、调研推断和候选机制，不代替专题的跨来源综合与正式需求清单。

本次覆盖共享工具契约，Core 中的注册、路由、调用运行时、参数与结果转换、并行、取消、审批交界、外部工具结果归属，以及 Session 和采样循环的直接交界。外部协议只读取调用和结果进入内部契约所需的部分。

不展开具体文件、Shell、浏览器等工具生态，不展开完整 MCP 传输、Code Mode、多代理、权限产品、Loop、Session、Provider 或 UI。测试只作为固定版本静态证据；本次没有执行它们。

## 固定版本树与候选处置

### 本地核对事实

- 本地仓库 `HEAD` 为 `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`，`git status --short` 无输出。
- 已通过 `git ls-files codex-rs/core/src/tools`、`git ls-files codex-rs/core/tests/suite` 及工具测试路径模式核对固定版本文件树。固定树包含 `registry.rs`、`router.rs`、`parallel.rs`、`spec_plan.rs`、`orchestrator.rs`、`approvals.rs`、`executed_tool_calls.rs`、相关 handlers、协议交界和测试。
- 本地仓库采用部分克隆或稀疏工作区：索引中存在的文件不一定在工作区，也不一定已有本地 blob。正文优先用固定 SHA 的 `git show <SHA>:<path>` 或 `git grep <SHA> -- <path>` 阅读，没有修改稀疏配置，没有 `reset` 或 `clean`。
- `spec_plan.rs`、`registry_tests.rs` 和 `mcp_tool_call.rs` 的固定 blob 不在本地；只读 Git 命令尝试从 promisor remote 取件，但网络连接失败。下文不会把相应测试、调用方或旧案例当作这些文件的正文。

### 候选资料处置

下表同时是可供结构化来源记录转写的候选清单。`adopted` 只表示实际阅读范围纳入本案例，不表示整份文件或整个目录已经读完。

| locator（均固定到上述 SHA） | 处置 | reading_ref / reason |
| --- | --- | --- |
| `codex-rs/tools/src/tool_definition.rs`、`codex-rs/tools/src/tool_spec.rs`、`codex-rs/tools/src/tool_executor.rs`、`codex-rs/tools/src/tool_payload.rs`、`codex-rs/tools/src/function_call_error.rs`、`codex-rs/tools/src/tool_output.rs`、`codex-rs/tools/src/dynamic_tool.rs`、`codex-rs/tools/src/mcp_tool.rs`、`codex-rs/tools/src/lib.rs` | adopted | 见实际阅读记录 R01；共享声明、输入、执行、输出和错误契约。 |
| `codex-rs/core/src/tools/mod.rs`、`codex-rs/core/src/tools/registry.rs`、`codex-rs/core/src/tools/router.rs`、`codex-rs/core/src/tools/context.rs`、`codex-rs/core/src/tools/parallel.rs`、`codex-rs/core/src/tools/lifecycle.rs`、`codex-rs/core/src/tools/orchestrator.rs`、`codex-rs/core/src/tools/approvals.rs`、`codex-rs/core/src/tools/sandboxing.rs`、`codex-rs/core/src/tools/executed_tool_calls.rs` | adopted | 见 R02—R10；只采用已登记的模块边界、调用链和结果归属范围。`sandboxing.rs` 仅用于类型定位，不据此展开沙箱语义。 |
| `codex-rs/core/src/tools/handlers/mod.rs`、`codex-rs/core/src/tools/handlers/dynamic.rs`、`codex-rs/core/src/tools/handlers/mcp.rs`、`codex-rs/core/src/tools/handlers/extension_tools.rs` | adopted | 见 R11—R14；参数解析和外部执行器适配的直接交界。 |
| `codex-rs/core/src/function_tool.rs` | adopted | 见 R15；取消到工具错误的转换。 |
| `codex-rs/protocol/src/tool_name.rs`、`codex-rs/protocol/src/models.rs`、`codex-rs/protocol/src/dynamic_tools.rs`、`codex-rs/protocol/src/mcp.rs`、`codex-rs/protocol/src/models/executed_tool_calls.rs` | adopted | 见 R16—R20；调用标识、协议调用和输出形状、外部结果字段。 |
| `codex-rs/core/src/stream_events_utils.rs`、`codex-rs/core/src/session/turn.rs`、`codex-rs/core/src/session/step_context.rs`、`codex-rs/core/src/tasks/mod.rs` | adopted | 见 R21—R23；只读 Tools 与采样、历史和任务取消的交界。 |
| `codex-rs/core/src/tools/router_tests.rs`、`codex-rs/core/src/tools/spec_plan_tests.rs`、`codex-rs/core/src/tools/approvals_tests.rs`、`codex-rs/core/src/tools/parallel.rs`、`codex-rs/core/src/tools/handlers/dynamic_tests.rs`、`codex-rs/core/src/tools/handlers/extension_tools.rs` | adopted | 见 R24—R28；静态测试断言，未运行。`spec_plan_tests.rs` 只采用已列出的定向范围。 |
| `codex-rs/core/tests/suite/tool_parallelism.rs`、`codex-rs/core/tests/suite/dynamic_tool_cancellation.rs`、`codex-rs/core/tests/suite/tool_lifecycle.rs`、`codex-rs/core/tests/suite/tools.rs` | adopted | 见 R29—R32；静态集成测试断言，未运行。`tools.rs` 只读未知 Custom 工具测试。 |
| `codex-rs/core/src/tools/spec_plan.rs` | explicit_gap | 固定树确认存在；blob 取件失败。规格构造只能引用 `router.rs`、调用交界和测试，不能声称读完规格规划实现。 |
| `codex-rs/core/src/tools/registry_tests.rs` | explicit_gap | 固定树确认存在；blob 取件失败。注册行为以 `registry.rs` 正文和其他已读测试为证，不补写该文件的断言。 |
| `codex-rs/core/src/mcp_tool_call.rs` | explicit_gap | `mcp.rs` 的直接下层调用入口；blob 取件失败。MCP 审批、传输、恢复和原始结果处理细节不作正文事实。 |
| `codex-rs/core/src/tools/events.rs` | excluded | 只完成定位，未采用正文。本次结果归属由 `context.rs`、`lifecycle.rs`、协议类型和直接测试回答；完整事件产品不在范围内。 |
| `codex-rs/core/src/tools/parallel_observation_tests.rs`、`codex-rs/core/src/tools/parallel_trace_tests.rs`、`codex-rs/core/src/tools/tool_dispatch_trace_tests.rs`、`codex-rs/core/src/tools/metadata_metrics_tests.rs` | excluded | 遥测和追踪细节不改变本次调用、并行、取消和结果归属模型；未读正文，不声称覆盖可观察性实现。 |
| `codex-rs/core/src/tools/handlers/` 下具体 Shell、文件、计划、用户输入、多代理等实现与测试 | excluded | 属于计划排除的具体工具生态；只保留 `handlers/mod.rs` 的共享参数解析及外部边界。 |
| `codex-rs/core/src/tools/code_mode/`、`codex-rs/core/src/tools/runtimes/`、`codex-rs/core/src/tools/multi_agent*` 及对应 suite 场景 | excluded | 完整 Code Mode、多代理和具体运行时超出范围；只在共享调用来源、结果转换或测试不可避免地提及时记录接口事实。 |
| MCP 传输、服务发现、客户端 SDK、缓存、资源和完整权限产品资料 | excluded | 非目标；本次没有为追求完整协议而扩大范围。 |

## 术语

| 术语 | 本案例中的含义 |
| --- | --- |
| `ToolDefinition` | 可发现的工具描述，含名称、描述、输入 schema、可选输出 schema 和延迟加载标记；不是执行器。 |
| `ToolSpec` | 给模型的声明形状，可为 Function、Namespace、ToolSearch、WebSearch 或 Freeform。`WebSearch` 可以是模型服务托管能力，不因出现在声明里就成为本地注册工具。 |
| `ToolExecutor` / `CoreToolRuntime` | 实际执行契约。Core 在其上增加 hooks、环境、审批交界和生命周期能力；不要把具体执行器与模型声明混为一个对象。 |
| `RegisteredTool` | 注册表中的一个条目，持有执行器、有效暴露方式、每次 Step 的可选模型声明和信任等标志。 |
| `ToolCall` / `ToolInvocation` | `ToolCall` 是从模型响应解析出的名称、调用标识和原始载荷；`ToolInvocation` 再加入 Session、StepContext、取消令牌、来源和环境等执行上下文。 |
| `ToolPayload` | 输入载荷的三种规范形状：JSON 字符串 Function、结构化 ToolSearch、字符串 Custom。 |
| `ToolOutput` | 执行器输出的多视图契约，分别提供日志、模型响应、hooks、Code Mode、MCP 原始结果和元数据；日志文本不是权威结果。 |
| `ToolRegistry` / `ToolRouter` | 前者负责注册和分发，后者把一次采样使用的模型可见声明与可执行注册表组合起来，并解析模型调用。 |
| `ToolCallRuntime` | 一次采样使用的调用运行时，负责分发任务、并行互斥、取消和调用级结果结算。 |
| `ToolOrchestrator` | 特定工具运行时使用的审批、沙箱选择与限定重试编排，不是所有工具都要经过的统一执行器。 |
| `FunctionCallError` | 调用失败的四类内部结果：可回送模型、执行前失败、阻止执行、终止当前处理的 Fatal。 |
| Step / Turn | Codex 的一次采样步骤和较大的会话工作单元。本文只在说明 Codex 所有权时使用，不把名称直接带入本项目领域模型。 |

术语依据见共享契约 [`tool_definition.rs` L7-L26](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_definition.rs#L7-L26)、[`tool_spec.rs` L21-L35](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_spec.rs#L21-L35)、[`tool_executor.rs` L51-L157](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_executor.rs#L51-L157)、[`router.rs` L51-L167](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs#L51-L167) 和 [`context.rs` L53-L186](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/context.rs#L53-L186)。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R01 [`tools/src/tool_executor.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_executor.rs)、`tool_payload.rs`、`function_call_error.rs`、`tool_definition.rs`、`tool_spec.rs`、`tool_output.rs`、`dynamic_tool.rs`、`mcp_tool.rs`、`lib.rs` | 各文件公共契约与转换实现；重点为 executor L51-L157、payload L7-L17、error L5-L24、output L16-L113 和 L184-L284 | 源码事实 | 声明与执行分离；暴露分支；输入形状；错误分类；输出多视图；外部声明 schema 转换。 |
| R02 [`core/src/tools/registry.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs) | L68-L192、L194-L346、L428-L773、L779-L1218；另定位不支持调用的消息辅助 | 源码事实 | 注册与冲突、分发、hooks、执行、结果接受、输出转换和终态通知。 |
| R03 [`core/src/tools/router.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs) | L51-L377；`mod.rs` 只核对模块边界 | 源码事实 | 每次采样的声明与注册表组合；Function、ToolSearch、Custom 调用解析；并行能力查询。 |
| R04 [`core/src/tools/context.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/context.rs) | 全文，重点 L53-L186、L337-L475、L656-L716 | 源码事实 | 调用状态、调用上下文、来源、函数与 MCP 输出及 call id 保留。 |
| R05 [`core/src/tools/parallel.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs) | 全文，重点 L55-L543 和 L653-L1206 | 源码事实 | 读写锁、Tokio 分发任务、取消结算、失败输出、生命周期测试。 |
| R06 [`core/src/tools/lifecycle.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/lifecycle.rs) | 全文 | 源码事实 | start、finish、abort 通知的输入和统一 finish 路径。 |
| R07 [`core/src/tools/orchestrator.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/orchestrator.rs) | 全文 | 源码事实 | 审批、首次沙箱尝试、特定拒绝后的二次审批和重试。 |
| R08 [`core/src/tools/approvals.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals.rs) | L420-L1010，重点 L461-L523、L551-L707、L789-L1005；`sandboxing.rs` 只做类型定位 | 源码事实 | reviewer 来源、拒绝/超时/Abort 映射、hook 与人工或自动 review 的顺序。 |
| R09 [`core/src/tools/executed_tool_calls.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/executed_tool_calls.rs) | L1-L105、L620-L860、L1050-L1125 | 源码事实 | best-effort 记录、容量限制、调用与结果关联、非分发调用观察。 |
| R10 `core/src/tools/mod.rs` | 模块声明和名称、输出辅助入口 | 源码事实 | 只用于确认模块边界，不作为具体工具功能证据。 |
| R11 [`core/src/tools/handlers/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mod.rs#L90-L97) | L90-L97 及相邻辅助定位 | 源码事实 | 通用参数辅助只做 Serde 反序列化并映射错误。 |
| R12 [`core/src/tools/handlers/dynamic.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs) | 全文 | 源码事实 | 客户端执行动态工具、pending response、取消时终态、输出映射。 |
| R13 [`core/src/tools/handlers/mcp.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mcp.rs) | L235-L455、L630-L721 | 源码事实 | MCP handler 的 payload 检查、下层调用、结果包装、接受结果记录和声明构造。 |
| R14 [`core/src/tools/handlers/extension_tools.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/extension_tools.rs) | 全文，含内联测试 | 源码事实 | 扩展执行器适配、payload 类型兼容、历史和环境传递。 |
| R15 [`core/src/function_tool.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/function_tool.rs#L7-L24) | L7-L24 | 源码事实 | 等待准入时的取消可映射为 `RespondToModel("tool call cancelled")`。 |
| R16 [`protocol/src/tool_name.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/tool_name.rs) | 全文 | 源码事实 | 名称和 namespace 的身份结构及默认 namespace 归一化。 |
| R17 [`protocol/src/models.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models.rs) | L917-L951、L1141-L1361、L2353-L2438 | 源码事实 | 模型调用和结果条目、call id、原始参数、文本或内容项输出及 success 元数据。 |
| R18 [`protocol/src/dynamic_tools.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/dynamic_tools.rs) | L1-L112，另读规格归一化实现 | 源码事实 | 动态工具声明、请求和三种结果形状。 |
| R19 [`protocol/src/mcp.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/mcp.rs#L273-L287) | L273-L341 | 源码事实 | `CallToolResult` 的 content、structuredContent、isError 和 `_meta`。 |
| R20 [`protocol/src/models/executed_tool_calls.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models/executed_tool_calls.rs) | L402-L503、L700-L795 | 源码事实 | 主机记录的调用与结果元数据，以及不信任调用方证据的字段约束。 |
| R21 [`core/src/stream_events_utils.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs) | L355-L542 | 源码事实 | 模型调用记录、child token、工具 future、失败输出、Fatal 和 hosted 响应分支。 |
| R22 [`core/src/session/turn.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs)、`session/step_context.rs` | turn L2075-L2216、L3131-L3158；StepContext 的 router 字段定位 | 源码事实 | Prompt 声明、并行提示、每次采样的运行时、按序 drain 并写入历史。 |
| R23 [`core/src/tasks/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs) | L87、L201-L249、L1240-L1416 | 源码事实 | SessionTask 合作取消契约、100ms 等待、强制 abort 和清理回调。 |
| R24 [`core/src/tools/router_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router_tests.rs) | 全文 | 源码事实 | namespace、并行能力、延迟声明、扩展工具分发和输出关联的静态断言。 |
| R25 [`core/src/tools/spec_plan_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/spec_plan_tests.rs) | L1061-L1086、L1255-L1381、L1734-L1800、L3294-L3321 | 源码事实 | 保留名、直接与延迟暴露、namespace 冲突、hosted WebSearch 声明的静态断言。 |
| R26 `core/src/tools/parallel.rs` 内联测试 | L653-L1206 | 源码事实 | 取消、预算停止、锁和各自 lifecycle outcome 的静态断言。 |
| R27 [`core/src/tools/approvals_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals_tests.rs) | 全文 | 源码事实 | 审批拒绝、超时、Abort 和 reviewer 路由断言。 |
| R28 [`core/src/tools/handlers/dynamic_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic_tests.rs) | 全文 | 源码事实 | 响应与取消竞争时只完成一次，以及结构化结果的 hooks/Code Mode 视图。 |
| R29 [`core/tests/suite/tool_parallelism.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/tool_parallelism.rs) | 全文 | 源码事实 | 并行执行、结果按调用顺序分组、流未结束时启动工具的测试意图。 |
| R30 [`core/tests/suite/dynamic_tool_cancellation.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/dynamic_tool_cancellation.rs) | 全文 | 源码事实 | 取消时事件、lifecycle、持久化历史和迟到回复隔离的测试意图。 |
| R31 [`core/tests/suite/tool_lifecycle.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/tool_lifecycle.rs) | 全文 | 源码事实 | start 历史、PreToolUse 阻止、MCP 结果处理先于完成等断言。 |
| R32 [`core/tests/suite/tools.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/tools.rs#L326-L376) | L326-L376 | 源码事实 | 未知 Custom 工具形成同 call id 的错误输出。 |

## 未运行声明

本次没有执行 Codex 构建、脚本、测试、安装、网络服务或真实模型，没有产生 API 费用，也没有修改第三方仓库。所有“测试表明”均只指固定版本测试源码中的断言和测试意图，不表示测试通过。

只读 `git show` 和 `git grep` 在本地缺少 blob 时触发了部分克隆的自动取件尝试；远端连接失败。没有因此改读其他版本。本文没有关于实际时延、取消及时性、外部进程是否停止、沙箱强度、恢复后副作用是否重复或并发上限的运行事实。

## 按研究问题的回答

### 1. 概念、领域模型和能力边界

Codex 把“工具”拆成声明、注册条目、调用、执行上下文、执行结果和模型历史条目。`ToolDefinition` 和 `ToolSpec` 负责描述；`ToolExecutor` 负责执行；`RegisteredTool` 把执行器和本次暴露策略放在一起；`ToolRouter` 固定一次采样所用的声明和注册表；`ToolCallRuntime` 负责一次调用的任务与结算；`ToolOutput` 再投影为不同消费者需要的形式（[executor 契约 L119-L157](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_executor.rs#L119-L157)、[RegisteredTool L428-L452](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L428-L452)、[ToolOutput L16-L88](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_output.rs#L16-L88)）。

模型可见不等于本地可调用。`ToolSpec::WebSearch` 是声明的一种，但流处理把 `WebSearchCall` 作为非本地分发响应记录；只有 `FunctionCall`、符合条件的客户端 `ToolSearchCall` 和 `CustomToolCall` 被 `build_tool_call` 转成本地 `ToolCall`（[tool_spec.rs L21-L35](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_spec.rs#L21-L35)、[router.rs L283-L374](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs#L283-L374)、[stream_events_utils.rs L526-L540](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L526-L540)）。

Loop/Session 负责把声明放进 Prompt、记录模型调用、启动工具 future、收集结果并写入历史；Tools 负责解析、准入、执行和结果转换；具体 handler 才执行实际动作。这个分界可从 [`turn.rs` L2075-L2216](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L2075-L2216)、[`turn.rs` L3131-L3158](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L3131-L3158) 与 [`registry.rs` L779-L1212](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L779-L1212) 直接核对。

### 2. 声明、注册、发现、校验和调用

`build_prompt` 把 `step_context.tool_router.model_visible_specs()` 写入 `Prompt.tools`，并设置 `parallel_tool_calls: true`。这只是请求模型可以发出并行调用，不是对每个执行器的并行承诺（[`turn.rs` L2075-L2111](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L2075-L2111)）。

`ToolExposure` 区分 Direct、Deferred、DeferredModelOnly、DirectModelOnly、CodeModeOnly 和 Hidden。`into_deferred()` 会把声明改为延迟加载并清除输出 schema。测试静态断言还区分直接声明、通过 `tool_search` 发现但仍保留注册、Hidden，以及 hosted WebSearch 与本地 namespace 共存（[`tool_executor.rs` L51-L64](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_executor.rs#L51-L64)、[`tool_definition.rs` L7-L26](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_definition.rs#L7-L26)、[`spec_plan_tests.rs` L1255-L1381](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/spec_plan_tests.rs#L1255-L1381)、[`spec_plan_tests.rs` L3294-L3321](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/spec_plan_tests.rs#L3294-L3321)）。由于 `spec_plan.rs` 正文缺失，这些测试不能用来补写完整规格构造算法。

注册条目按 `ToolName { namespace, name }` 识别，默认函数 namespace 会归一化。可信工具的重名进入错误处理；外部工具重名默认跳过并保留先注册者，`exec_command` 和 `shell_command` 还有外部工具保留名保护。严格 namespace 冲突行为另有测试分支，但不同配置不能混为同一策略（[`tool_name.rs` L7-L55](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/tool_name.rs#L7-L55)、[`registry.rs` L540-L653](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L540-L653)、[`spec_plan_tests.rs` L1061-L1086](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/spec_plan_tests.rs#L1061-L1086)）。

Function 参数在协议和路由阶段仍是字符串；`build_tool_call` 不先查注册表，也不先反序列化 JSON。未知工具在 registry 分发阶段变成 `RespondToModel`，已注册但 payload 类型不兼容则是 `Fatal`（[`models.rs` L1218-L1243](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models.rs#L1218-L1243)、[`router.rs` L283-L374](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs#L283-L374)、[`registry.rs` L779-L872](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L779-L872)）。未知 Custom 工具测试静态断言会生成相同 call id 的 `CustomToolCallOutput`，文本为不支持调用（[`tools.rs` L327-L375](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/tools.rs#L327-L375)）。

共享 `parse_arguments<T>` 只是 `serde_json::from_str`，失败变成可回送模型的参数解析错误；动态工具也把 JSON 解析为 `Value` 后交给客户端。MCP 和动态声明转换会解析输入 schema，MCP 声明可保留输出 schema 包装，但本次所读调用路径没有证明所有工具在每次执行前后统一做 JSON Schema 校验。正确结论是“声明 schema、Serde 参数解析和结果协议分别存在”，而不是“已有统一参数与结果校验”（[`handlers/mod.rs` L90-L97](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mod.rs#L90-L97)、[`dynamic.rs` L129-L168](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L129-L168)、[`dynamic_tool.rs` L6-L17](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/dynamic_tool.rs#L6-L17)、[`mcp_tool.rs` L45-L73](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/mcp_tool.rs#L45-L73)）。

### 3. 生命周期与失效语义

一次调用至少有以下不同事实：模型调用已记录、分发任务已建立、准入等待已结束、handler 已开始、handler 已返回、PostToolUse 已接受结果、模型响应条目已生成、结果已写入 Session 历史、下一次采样已包含该历史。`drain_in_flight` 在后续阶段按 future 输入顺序取结果并写入会话历史，因此 handler 返回不等于结果已进入模型上下文（[`stream_events_utils.rs` L365-L426](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L365-L426)、[`turn.rs` L3131-L3158](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L3131-L3158)）。

`FunctionCallError` 把可回送模型的失败、执行前失败、阻止执行和 Fatal 分开。流处理前三类形成模型可见失败输出，Fatal 转为 `CodexErr::Fatal`；正常 `ToolCallRuntime` 路径保留原 call id，而 build 阶段的特定失败分支会构造空 call id 的输出，不能把两条路径的关联行为混写（[`function_call_error.rs` L5-L24](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/function_call_error.rs#L5-L24)、[`stream_events_utils.rs` L474-L508](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L474-L508)、[`parallel.rs` L148-L200](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L148-L200) 和 [`parallel.rs` L494-L543](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L494-L543)）。

每个 `ToolCallRuntime` 持有一个 `Arc<RwLock<()>>`。支持并行的工具取读锁，不支持的工具取写锁；锁覆盖 readiness 之后的准入、registry 分发、handler 和结果处理，直到这些工作结束才释放。它提供同一次采样内“共享执行”与“互斥执行”的区分，但不是全局并发数值上限，也不跨不同运行时自动生效（[`parallel.rs` L55-L60](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L55-L60)、[`parallel.rs` L300-L403](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L300-L403)）。`ToolExecutor::supports_parallel_tool_calls()` 默认 false，registry 对 Hidden 工具也返回 false；router 对未知工具默认不可并行（[`tool_executor.rs` L119-L157](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_executor.rs#L119-L157)、[`registry.rs` L770-L773](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L770-L773)、[`router.rs` L275-L281](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs#L275-L281)）。

取消不是单一保证。默认 `finishes_on_cancellation()` 为 false 时，外层运行时可在取消后 abort 分发任务并生成 abort 输出；若该标志为 true，或已有终态、任务已结束，则等待分发任务自行完成。动态工具将该标志设为 true，并通过取消等待、发出失败终态来结清自身生命周期（[`registry.rs` L72-L82](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L72-L82)、[`parallel.rs` L405-L488](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L405-L488)、[`dynamic.rs` L303-L421](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L303-L421)）。Tokio 任务被 abort 不能证明子进程、远端请求或其他外部资源已经停止。

SessionTask 层还有另一道边界：取消 token 后等待 100ms，未结束则 abort Tokio handle，再调用任务的 `abort` 清理回调。这是宿主任务拆除策略，不是每个工具的资源释放保证（[`tasks/mod.rs` L87](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs#L87)、[`tasks/mod.rs` L201-L249](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs#L201-L249)、[`tasks/mod.rs` L1240-L1324](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs#L1240-L1324)）。

PreToolUse 可在 handler 开始前阻止执行；PostToolUse 可阻止或替换已经产生的模型可见结果，但不能撤销已发生的副作用。`terminal_outcome` 使用 `OnceLock`，防止同一调用重复发出 finish 终态（[`registry.rs` L905-L1061](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L905-L1061)、[`registry.rs` L1074-L1174](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L1074-L1174)）。

### 4. 使用场景增加的机制

- **有副作用工具与重试**：`ToolOrchestrator` 先审批，再做首次沙箱尝试；只有特定 `SandboxErr::Denied`、工具允许升级且策略允许时，才进行新的审批和第二次尝试。它不是通用的失败重试，也不能据此推断副作用幂等（[`orchestrator.rs` L114-L230](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/orchestrator.rs#L114-L230)、[`orchestrator.rs` L359-L552](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/orchestrator.rs#L359-L552)）。
- **有人监督与自动 review**：hook 拒绝优先；必须人工的检查点不能被 hook 或自动 review 代替。Denied 和 TimedOut 映射为 `ToolError::Rejected`，`ReviewDecision::Abort` 映射为 `CodexErr::TurnAborted`，同时保留审批来源（[`approvals.rs` L461-L523](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals.rs#L461-L523)、[`approvals.rs` L551-L687](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals.rs#L551-L687)）。
- **长等待客户端工具**：动态工具按 call id 在 ActiveTurn 注册 oneshot response，客户端结果分为内容项、结构化内容和错误；取消会产生失败终态。该 handler 声明支持并行，因此它的等待不自动排斥其他共享工具（[`dynamic.rs` L97-L101](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L97-L101)、[`dynamic.rs` L324-L421](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L324-L421)、[`dynamic_tools.rs` L47-L91](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/dynamic_tools.rs#L47-L91)）。
- **远程 MCP 工具**：Core handler 固定本次调用的准备结果，检查 Function payload，调用下层 `handle_mcp_tool_call`，再包装成 `McpToolOutput`。`CallToolResult` 保留 content、structuredContent、isError 和 `_meta`，而模型、hooks 和元数据记录使用不同投影（[`mcp.rs` L253-L359](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mcp.rs#L253-L359)、[`protocol/mcp.rs` L273-L287](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/mcp.rs#L273-L287)）。下层文件未读到，不能进一步断言传输取消或恢复。
- **跨进程恢复**：`ExecutedToolCalls` 明确是 best-effort 观察器，不分发、不等待工具；有 256 个 pending 调用和 1MiB 元数据等上限，缺失证据保持 incomplete，重复 ID 可使记录失效。它不是 exactly-once 执行账本，也不证明恢复后能安全重放副作用（[`executed_tool_calls.rs` L1-L73](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/executed_tool_calls.rs#L1-L73)、[`executed_tool_calls.rs` L653-L839](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/executed_tool_calls.rs#L653-L839)）。

### 5. 对功能与非功能需求的直接启示

以下来源事实支持专题后续提出需求，但不按 Codex 的功能多少投票：

1. 声明、注册、调用身份、执行上下文和结果投影需要分别建模，否则 hosted 工具、延迟发现和外部执行器会被错误地压成一个本地 handler 接口。
2. 调用解析、名称解析、payload 兼容、参数反序列化和业务执行是不同失败点，需要分别保持可观察结果与调用关联。
3. 并行能力需要工具级声明和运行时准入共同决定；模型侧的并行许可不能替代互斥约束。
4. 取消需要明确“停止等待”“停止分发任务”“handler 自行结清”“外部资源已释放”分别承诺什么。
5. 结果接受、历史持久化和下一次模型可见是不同阶段；hooks 拒绝结果不等于回滚副作用。
6. 外部协议结果需要适配层保留原始结构与内部多视图，但不能把协议类型直接当内部唯一结果类型。
7. 元数据记录的有界、可缺失语义不能冒充执行事实或恢复保证。

其中第 1—6 项是上述源码机制支持的调研推断；第 7 项还涉及恢复正确性，应由专题从失效模型独立论证。正式需求仍需跨来源比较，并标明本质推导和项目约束。

## 实现分层

| 层 | 实际对象 | 承担的职责 | 明确不负责的事项 |
| --- | --- | --- | --- |
| 共享契约 | `codex-tools` 的 `ToolDefinition`、`ToolSpec`、`ToolExecutor`、`ToolPayload`、`ToolOutput` | 提供声明、执行和输出的共同词汇（[R01](#实际阅读记录)） | 不拥有 Session 历史，不决定完整 Loop。 |
| 注册与每次采样路由 | `ToolRegistry`、`RegisteredTool`、`ToolRouter` | 解决名称、冲突、暴露策略和调用解析（[router L101-L167](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs#L101-L167)） | 路由阶段不执行 handler，不提前证明参数有效。 |
| 调用运行时 | `ToolCallRuntime`、`ToolCallState` | 建立任务、并行互斥、取消和失败结算（[parallel L148-L543](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L148-L543)） | 不选择具体业务工具，不保证外部资源消失。 |
| Core 分发与生命周期 | `dispatch_any_with_state`、hooks、lifecycle | 环境解析、执行前后 hooks、handler 调用、结果接受和终态通知（[registry L779-L1212](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L779-L1212)） | PostToolUse 不回滚副作用。 |
| 具体执行与外部适配 | 各 handler、`DynamicToolHandler`、`McpHandler`、`ExtensionToolAdapter` | 解析各自参数，执行本地动作或把请求交给客户端、MCP、扩展执行器 | 不统一决定何时再次采样。 |
| 审批和沙箱编排 | `ToolOrchestrator`、`request_approval` | 对适用工具处理审批、沙箱与限定重试 | 不是所有工具通用的重试或权限产品。 |
| Session / Loop 交界 | `build_prompt`、流事件处理、`drain_in_flight` | 提供声明，记录调用和结果，组织后续采样 | 不把工具完成、结果接受和历史可见压缩成一个状态。 |
| 观察元数据 | `ExecutedToolCalls` | 在现有执行边界记录有界、可缺失的调用和结果证据 | 不执行工具，不提供 exactly-once 或恢复账本。 |

## 端到端调用与结果流

### 本地 Function / Custom / 客户端 ToolSearch

1. **声明进入采样**：`build_prompt` 使用当前 Step 的 `model_visible_specs`，同时设置模型并行调用提示（[`turn.rs` L2075-L2111](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L2075-L2111)）。
2. **模型调用先成为历史事实**：流处理调用 `build_tool_call`，成功后先记录模型调用条目，再创建 Turn 取消令牌的 child token 和工具 future，并标记需要后续采样。工具可在完整响应结束前启动（[`stream_events_utils.rs` L365-L426](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L365-L426)）。
3. **解析但不执行**：`ToolRouter` 保留工具名、namespace、call id 和原始参数；Function 与 Custom 的原始字符串不在这里解析成业务对象，非本地条目返回 `Ok(None)`（[`router.rs` L283-L374](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs#L283-L374)）。
4. **运行时接管**：`ToolCallRuntime` 预留调用身份、记录尝试、查询单个工具的并行能力，并启动可中止的 Tokio 分发任务（[`parallel.rs` L148-L323](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L148-L323)）。
5. **准入与互斥**：任务等待工具 readiness，再按能力获取读锁或写锁；等待本身可取消，获得槽位后还检查是否已禁止开始新工具（[`parallel.rs` L324-L379](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L324-L379)）。
6. **registry 分发**：名称未知形成可回送模型的失败；payload 类型不兼容为 Fatal。已知调用经过环境解析、PreToolUse、开始观察者和 handler（[`registry.rs` L779-L1061](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L779-L1061)）。
7. **结果接受**：handler 返回后，PostToolUse 可拒绝或改写模型可见输出；`AnyToolResult` 仍保存 call id、原 payload 和输出，并通过 `ToolOutput::to_response_item` 形成协议结果（[`registry.rs` L1074-L1212](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L1074-L1212)、[`registry.rs` L308-L338](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L308-L338)）。
8. **失败和取消结算**：非 Fatal 错误转为对应 Function、Custom 或 ToolSearch 的失败输出；Fatal 继续向上。取消按执行器契约等待自行结清或 abort 分发任务，形成 aborted 输出（[`parallel.rs` L148-L200](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L148-L200)、[`parallel.rs` L405-L543](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L405-L543)）。
9. **结果进入历史**：`drain_in_flight` 按工具 future 在输入流中的顺序收集结果，并写入 Session 历史。测试源码还断言下一次请求中所有 FunctionCall 在输出之前，输出顺序与调用顺序一致；这是静态测试意图，不是本次运行观察（[`turn.rs` L3131-L3158](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L3131-L3158)、[`tool_parallelism.rs` 的 `tool_results_grouped`，L217-L293](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/tool_parallelism.rs#L217-L293)）。

### 动态客户端工具

`DynamicToolHandler` 接收 Function JSON，向 Session 的 ActiveTurn 注册 call id 对应的 oneshot 等待，并发出进行中的动态工具条目。客户端回复被转换为内容项、结构化内容或错误结果；取消或通道未得到成功回复时，handler 自己发出失败终态，再让运行时完成统一结算（[`dynamic.rs` L129-L168](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L129-L168)、[`dynamic.rs` L324-L421](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L324-L421)）。测试源码分别覆盖“回复与取消竞争只完成一次”和“迟到回复不进入后续模型上下文”的断言，但本次没有运行这些测试（[`dynamic_tests.rs` 的 `response_cancel_race_completes_once`，L30-L76](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic_tests.rs#L30-L76)、[`dynamic_tool_cancellation.rs` 的 `terminated_cell_persists_failure_and_excludes_late_reply_from_context`，L175-L258](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/dynamic_tool_cancellation.rs#L175-L258)）。

### MCP 与托管工具

MCP 调用在本地注册和路由中可见，但实际工作由 MCP 下层执行；handler 把结果包装成 `McpToolOutput`，结果被接受后再记录相应元数据（[`mcp.rs` L253-L359](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mcp.rs#L253-L359)、[`mcp.rs` L423-L428](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mcp.rs#L423-L428)）。`WebSearchCall` 则作为模型服务已经执行的响应项记录，不进入本地 `ToolRouter` 分发（[`stream_events_utils.rs` L526-L540](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L526-L540)）。

## 状态与事实所有权

| 状态或事实 | 持有者 | 生命周期与边界 |
| --- | --- | --- |
| 本次模型可见声明 | `StepContext` 中的 `ToolRouter` | 运行时保留宣告该调用的 Step，后续执行不随意换用另一份声明（[`parallel.rs` L55-L60](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L55-L60)）。 |
| 注册执行器与有效暴露 | `ToolRegistry` / `RegisteredTool` | 每次 Step 可覆盖模型声明，但不写回共享执行器（[`registry.rs` L428-L452](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L428-L452)）。 |
| 并行互斥 | 每次采样的 `ToolCallRuntime` | 读锁和写锁在运行时内共享；不是全局资源限额。 |
| 单次调用状态 | `ToolCallState` | 位于可中止 dispatch 任务之外，保存预留、开始时间和 `terminal_outcome`；结果交付本身不结束 PostToolUse（[`context.rs` L45-L59](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/context.rs#L45-L59)）。 |
| 调用与输出的协议关联 | `ToolCall`、`AnyToolResult`、协议输出条目 | 正常路径用原 call id 和 payload 形成对应输出；协议同时保留原始模型调用历史（[`context.rs` L656-L716](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/context.rs#L656-L716)、[`models.rs` L917-L951](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models.rs#L917-L951)）。 |
| 结果是否已被 hooks 接受 | registry 分发路径 | PostToolUse 之后才进入响应转换；拒绝的是结果，不是撤销执行。 |
| 结果是否进入会话历史 | Session 的 drain 与记录路径 | 由 `drain_in_flight` 后续写入，而不是 handler 自己直接代表完整历史提交。 |
| 动态工具等待回复 | ActiveTurn 的 pending dynamic call | call id 关联 oneshot；handler 负责取消时的动态条目终态。 |
| 审批决定与来源 | `ApprovalResult` / `ApprovalResolution` | reviewer 来源和取消原因独立于最终决定保留；Abort 与普通拒绝不同。 |
| 调用观察元数据 | `ExecutedToolCalls` | 有界、best-effort、可缺失；不是副作用执行权威。 |
| 外部副作用 | 具体工具、客户端或远端服务 | 本文没有统一事务、回滚或恰好一次证据；取消和结果拒绝都不能自动收回它们。 |

## 关键策略与方案代价

| 策略 | 解决的问题 | 主要代价或限制 |
| --- | --- | --- |
| 声明与执行器分离，再由每次采样的 Router 组合 | 支持直接、延迟、隐藏、托管和外部工具，不让模型声明决定执行实现 | 需要保持声明快照、注册身份和调用来源一致；规格规划正文缺口限制完整复刻。 |
| 原始载荷延迟到具体 handler 解析 | 允许 Function、Custom、ToolSearch 和不同执行器共存 | 参数错误发生较晚；不能把一个 Serde helper 当成统一 schema 校验。 |
| 四类 `FunctionCallError` | 区分可反馈失败、执行前失败、阻止和 Fatal | 各交界必须正确映射；build 阶段与正常运行时的 call id 行为还有差异。 |
| 工具级并行能力加读写锁 | 共享执行与互斥执行可以并存，独立调用仍有确定结果关联 | 写锁可能等待多个读锁及 hooks；没有数值并发上限和跨运行时互斥保证。 |
| 可 abort 分发任务加 `finishes_on_cancellation` 例外 | 普通调用可及时停止等待，动态调用可先结清自己的终态 | 实现者必须正确选择取消契约；Tokio abort 不等于外部资源清理。 |
| PreToolUse 与 PostToolUse 分阶段 | 分别控制是否开始和什么结果可交付 | PostToolUse 不能撤销副作用，且 hooks 本身也处在取消路径中。 |
| 审批来源保留，沙箱拒绝限定重试 | 区分用户、hook、自动 review，避免把所有失败都无差别重试 | 编排复杂，重试仍需审查副作用；Guardian 与人/策略批准的适用范围不同。 |
| `ToolOutput` 多视图 | 模型、日志、hooks、MCP 和元数据不必共享一个有损字符串 | 每个适配器要维护投影一致性；结构化内容和私有元数据需明确边界。 |
| best-effort 调用记录及容量退避 | 避免无界保存原始调用和结果元数据 | 记录可缺失、失效或被截断，不能用于恰好一次恢复。 |

## 调研推断与假设

### 调研推断

1. **需要显式的调用阶段模型。** 从调用记录、handler 返回、PostToolUse、响应转换和 Session drain 分属不同代码路径可推断，单一“已完成”布尔值不足以表达 Codex 的实际交界（[`stream_events_utils.rs` L365-L426](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L365-L426)、[`registry.rs` L1074-L1212](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L1074-L1212)、[`turn.rs` L3131-L3158](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L3131-L3158)）。
2. **不能把声明 schema 推断为统一运行时校验。** 已读代码证明 schema 转换和 Serde 解析存在，但未证明所有 handler 统一验证输入或输出。这个结论仅限本次阅读范围，不断言 Codex 其他路径绝不做校验（[`dynamic_tool.rs` L6-L17](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/dynamic_tool.rs#L6-L17)、[`mcp_tool.rs` L45-L73](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/mcp_tool.rs#L45-L73)、[`handlers/mod.rs` L90-L97](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mod.rs#L90-L97)）。
3. **并行与结果是两个独立问题。** 读锁允许执行重叠，`drain_in_flight` 又按输入顺序收集；因此结果顺序确定不代表执行串行，执行并行也不代表完成顺序就是历史顺序（[`parallel.rs` L324-L379](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L324-L379)、[`turn.rs` L3131-L3158](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs#L3131-L3158)）。
4. **恢复需要另一套执行事实。** best-effort 元数据无法回答副作用是否已发生、能否重试或是否重复，恢复设计不能只依赖这份记录（[`executed_tool_calls.rs` L1-L73](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/executed_tool_calls.rs#L1-L73)、[`executed_tool_calls.rs` L653-L839](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/executed_tool_calls.rs#L653-L839)）。
5. **适配层是外部协议隔离点。** 动态、MCP 和扩展执行器都被转成 Core 调用与输出，再进入统一 hooks 和历史路径；这比让外部协议直接操纵 Session 更符合已读结构（[`dynamic.rs` L178-L270](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L178-L270)、[`mcp.rs` L253-L359](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mcp.rs#L253-L359)、[`extension_tools.rs` L159-L244](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/extension_tools.rs#L159-L244)）。

### 假设

- 假设后续设计需要支持有副作用调用，则应额外定义幂等键、重试授权和恢复后的结果核对；这些不是 Codex 在本案例中提供的通用保证。
- 假设本项目需要真正停止外部进程或远端工作，则必须为具体执行资源增加取消回执或清理协议；不能从 Tokio token 推导此能力。
- 假设统一输出契约需要程序消费结构化结果，则应在模型文本投影之外保留结构化结果和成功状态，并明确哪些字段可信、哪些只是外部输入。

这些假设是供专题讨论的候选问题，不是来源事实，也不是已确认设计。

## 失败差异与限制

| 情况 | 固定版本中的处理 | 不能推出的保证 | 证据 |
| --- | --- | --- | --- |
| 未知名称 | registry 返回 `RespondToModel`，运行时形成对应失败输出 | 不表示所有协议分支的 call id 都完全相同。 | [`registry.rs` L779-L857](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L779-L857)、[`parallel.rs` L498-L543](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L498-L543) |
| Function JSON 无法反序列化 | 使用 helper 的 handler 返回参数解析错误 | 不证明每个 handler 都调用同一 helper 或做 schema 校验。 | [`handlers/mod.rs` L90-L97](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/mod.rs#L90-L97) |
| 已注册但 payload 类型不兼容 | registry 返回 `Fatal`；扩展适配器另按 spec 判断兼容类型 | 不应当作普通未知工具或业务失败。 | [`registry.rs` L779-L905](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L779-L905)、[`extension_tools.rs` L159-L227](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/extension_tools.rs#L159-L227) |
| PreToolUse 拒绝 | handler 未开始，形成可反馈错误和 Blocked 生命周期 | 不表示权限系统所有拒绝都走同一 hook。 | [`registry.rs` L905-L1061](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L905-L1061) |
| 工具业务失败 | 可由输出中的 success/isError 或 `FunctionCallError` 表达 | 不必然终止 Turn，也不自动重试。 | [`function_call_error.rs` L5-L24](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/function_call_error.rs#L5-L24)、[`models.rs` L2358-L2368](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models.rs#L2358-L2368)、[`protocol/mcp.rs` L276-L287](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/mcp.rs#L276-L287) |
| PostToolUse 拒绝或改写 | 阻止或替换模型可见结果，保留原始输出用于日志 | 不回滚副作用，不等于 handler 未执行。 | [`registry.rs` L1074-L1174](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/registry.rs#L1074-L1174) |
| 普通取消 | 可停止准入等待或 abort 分发任务，形成 aborted 输出 | 不证明外部进程、网络请求或服务端动作已停止。 | [`parallel.rs` L324-L543](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L324-L543) |
| 动态工具取消 | handler 观察 token，发出失败终态，运行时等待其结清 | 迟到客户端结果是否被实际客户端丢弃，仍取决于客户端；静态测试只覆盖 Codex 侧隔离意图。 | [`dynamic.rs` L311-L421](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/handlers/dynamic.rs#L311-L421)、[`dynamic_tool_cancellation.rs` L175-L258](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/dynamic_tool_cancellation.rs#L175-L258) |
| 审批 Denied / TimedOut | 映射为 `ToolError::Rejected` | 不等于用户主动中止整个 Turn。 | [`approvals.rs` L492-L523](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals.rs#L492-L523) |
| 审批 Abort | 映射为 `CodexErr::TurnAborted` | 不与普通业务失败混为一类。 | [`approvals.rs` L492-L523](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals.rs#L492-L523) |
| 特定沙箱 Denied | 满足工具和策略条件时重新审批并再试一次 | 不是所有错误的通用重试，不证明操作幂等。 | [`orchestrator.rs` L359-L552](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/orchestrator.rs#L359-L552) |
| Fatal | 向采样交界传播 `CodexErr::Fatal`，不生成普通工具结果 | 不把 Fatal 当作可让模型自行修正的普通输出。 | [`stream_events_utils.rs` L474-L508](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs#L474-L508) |

测试源码为这些差异提供了部分静态回归意图，尤其是 [`parallel.rs` L1063-L1206](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/parallel.rs#L1063-L1206)、[`approvals_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/approvals_tests.rs) 和 [`dynamic_tool_cancellation.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/tests/suite/dynamic_tool_cancellation.rs)。没有运行事实，所以时序竞争、强制拆除后的资源状态和平台差异仍需另行验证。

## 范围变化与停止

本次只在已确认的 Codex 来源内补充了直接相关的共享 `codex-tools` 契约、protocol 类型、`stream_events_utils`、`session/turn`、`tasks/mod`、审批和测试，均服务于原计划的路由、执行、取消、结果归属和交界问题。没有新增来源、资料类别或研究问题，没有进入完整 MCP、权限产品、Code Mode 或具体工具生态。

停止理由：固定版本的相关树已核对，直接候选已采用、排除或登记缺口；现有证据足以建立 Codex 的实现分层、端到端结果流和关键失效边界。继续阅读同类具体工具不会改变这些抽象判断。

保留缺口及继续条件：

1. 若要完整说明模型声明的构造、严格冲突和 hosted spec 规划，需要先在固定 SHA 取得并阅读 `spec_plan.rs`，再核对 `spec_plan_tests.rs` 的相应完整分支。
2. 若要补齐注册表专门测试覆盖，需要取得 `registry_tests.rs`；目前只能引用实现和其他已读测试。
3. 若要说明 MCP 参数进入传输、审批细节、取消、恢复和原始结果处理，需要取得 `mcp_tool_call.rs`，但仍只读影响内部契约的部分。
4. 若要把任何静态机制提升为运行时保证，需要另行确认第三方运行取证的环境、命令、费用和清理范围。

因此本案例以 `explicit_gap` 结束，而不是把定向选读写成整个 Codex Tools 生态已经覆盖。

## 汇入专题的候选机制

| 候选机制 | 可解决的问题 | 采用时必须守住的边界 |
| --- | --- | --- |
| 分离工具声明、注册条目、调用、执行请求、执行结果和模型历史条目 | 避免 hosted、延迟发现和外部工具与本地执行器混淆 | 明确每个对象的生命周期和所有者，不要求声明与执行器同生同灭。 |
| 每次采样固定声明与路由快照，调用保留名称、namespace、call id、原始载荷和来源 | 让迟到执行仍能回到宣告它的规格，并保持结果关联 | 规格变化和恢复场景需要额外核对；正常路径与解析失败路径都要定义关联行为。 |
| 把名称解析、payload 兼容、参数解析、准入、业务执行和结果接受分成不同失败点 | 给模型、调用方和宿主提供准确反馈 | 不把所有错误压成一个字符串；Fatal 与普通工具失败分开。 |
| 工具级并行能力配合运行时互斥，结果独立结算后按确定规则关联 | 支持并行而不牺牲互斥工具和历史确定性 | 模型并行许可不是执行保证；还需单独设计并发上限和跨调用资源约束。 |
| 取消契约区分等待解除、任务中止、handler 自行结清和资源释放 | 避免把 token 取消误当外部资源停止 | 需要说明每阶段的返回时序、终态和清理责任。 |
| PreToolUse 控制开始，PostToolUse 控制结果接受 | 权限拒绝、结果过滤和改写不再混为一个执行状态 | PostToolUse 不回滚副作用，结果接受与历史提交仍是不同阶段。 |
| 输出同时提供模型、程序、日志和外部协议视图 | 避免为了模型文本丢失结构化结果或把日志当权威结果 | 私有元数据、成功状态和不可信外部内容需要明确传播规则。 |
| 审批决定保留来源，重试按失败类型和副作用风险单独授权 | 防止自动 review、人工拒绝和业务失败被无差别处理 | 不把沙箱专用重试当通用机制；恢复与重复副作用另行论证。 |
| 外部工具通过适配器进入统一调用与结果路径 | 隔离动态客户端、MCP、扩展执行器和内部 Session | 不在核心领域协议中泄露完整外部传输细节；保留原始结果所需边界。 |
| 观察元数据采用有界、可缺失语义，并与执行事实分开 | 控制资源占用，避免把遥测当恢复账本 | exactly-once、幂等和恢复需要独立执行记录与核对机制。 |

这些机制是供 `01-research.md` 比较和推导的素材，不代表本项目已经选择 Codex 的类型命名、Tokio 锁、hooks 或审批产品。
