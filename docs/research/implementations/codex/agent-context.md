# Codex Agent Context 源码调研

## 基本信息

- `source_id`：`codex`
- 专题：AGENT-004-CONTEXT-REQUIREMENTS
- 仓库：[openai/codex](https://github.com/openai/codex)
- 固定 commit：[`bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`](https://github.com/openai/codex/tree/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05)
- commit 日期：2026-12-04 15:22:21 +0000
- commit 主题：`Skip parent-context checks when restoring independent Guardian reviews (#65712)`
- 实际调研日期：2026-12-10
- 资料类型：固定版本源码、固定版本测试源码、仓库内官方文档
- 覆盖方式：固定树筛查后定向选读；不是 Codex 全仓或 `codex-rs/` 完整覆盖
- 案例关系：既有 [Agent Tools](agent-tools.md)、[Agent Session](agent-session.md) 和 [Agent Loop](README.md) 案例只用于定位路径。本案例的覆盖范围和事实结论来自本次重新阅读，不继承那些案例的覆盖判定。

## 范围、覆盖判定与验证声明

本次先核对固定 commit 的 `codex-rs/` 根目录，再筛查 `core/src/`、`core/src/session/`、`core/src/context/`、`core/src/context_manager/`、`history/src/`、`protocol/src/`、`protocol/src/prompts/`、`prompts/`、`prompts/src/`、`docs/` 和 `core/tests/suite/`。随后按 prompt、context、history、compaction、token、truncation、retry、evaluation、metrics 和 benchmark 等名称定位直接相关候选，阅读上下文入口、历史投影调用点、Prompt 构造、Provider 请求转换、工具声明、压缩恢复、重试及评价候选。

固定 checkout 的 `HEAD` 与上述 commit 一致，读取时 `git status --short` 没有输出。本地仓库是 partial clone；部分对象不在本地。读取时使用 `GIT_NO_LAZY_FETCH=1` 阻止懒加载，没有为补齐对象切换版本或下载其他资料。缺失对象在“候选处置”和“证据缺口”中登记。

**没有运行 Codex 的构建、脚本、测试、安装、网络服务或真实模型，也没有产生 API 费用。** 下文“测试表明”均指阅读固定版本测试源码后得到的静态证据，不表示测试已执行或通过。本案例没有运行事实，也不给出投影质量、性能、缓存命中率、计量准确性或恢复可靠性的实测保证。

覆盖判定为“定向选读，保留关键缺口”。目录筛查和主要调用链可以支持职责边界、组装顺序及部分失败语义的分析；`ContextManager` 核心实现、若干指令生成文件和多个直接相关测试 blob 缺失，因此不能声称完整掌握过滤、规范化、媒体处理、截断或预算算法。

## 候选处置

### 采用

| 候选 | 实际阅读范围 | 采用理由 |
| --- | --- | --- |
| `codex-rs/core/src/client_common.rs` | 全文 | `Prompt` 的字段、历史副本格式化和 Provider 转换前边界 |
| `codex-rs/core/src/session/step_context.rs` | 全文 | 单次采样请求的工具、模型、预算及输入快照 |
| `codex-rs/core/src/session/turn.rs` | 定向阅读约 230–760、1800–1930、2075–2350、3168–3410、3800–3960 行 | 输入记录、模型切换压缩、`build_prompt`、采样重试和输出记录 |
| `codex-rs/core/src/session/mod.rs` | 定向阅读约 1810–2200、4330–4575、5225–5795、5820–5865、5950–6100、6300–6530 行 | 指令来源、事实记录、初始上下文、增量上下文和压缩替换 |
| `codex-rs/core/src/session/turn_context.rs` | 定向阅读约 377–444、908–1049 行 | turn 配置与 step 配置的分层、模型切换后的设置解析 |
| `codex-rs/core/src/session/rollout_reconstruction.rs` | 全文，756 行 | 从持久事实重建模型历史、压缩边界和保留上下文 |
| `codex-rs/core/src/session/compaction_replay_tests.rs` | 全文 | 实时压缩与恢复历史的精确相等检查、replacement history 原样使用 |
| `codex-rs/core/src/session/rollout_reconstruction_tests.rs` | 约 1–210、320–384、1585–1745、2040–2106 行 | 顺序、来源、非模型字段排除、有界与完整重放等价 |
| `codex-rs/core/src/session/context_window.rs` | 全文 | 活跃 token、完整窗口上限和自动压缩阈值的计算范围 |
| `codex-rs/core/src/session/token_budget.rs` | 全文 | token 预算默认值及预算提醒进入上下文的位置 |
| `codex-rs/core/src/compact.rs` | 定向阅读约 268–574、735–865 行 | 压缩请求、溢出重试、替换历史、保留策略及运行遥测字段 |
| `codex-rs/core/src/client.rs` | 定向阅读约 1256–1431 行，并定位流式与重试调用位置 | `ResponsesApiRequest` 构造、Responses Lite 指令前缀和请求副本过滤 |
| `codex-rs/core/src/responses_retry.rs` | 全文 | 终止错误、延迟、重试上限、传输降级及重试前补充输入 |
| `codex-rs/core/src/stream_events_utils.rs` | 全文 | 模型输出与工具调用进入持久及内存历史的时点 |
| `codex-rs/core/src/thread_rollout_truncation.rs` | 全文 | 区分持久 rollout 前缀截取与模型历史 token 截断 |
| `codex-rs/history/src/lib.rs` | 全文，933 行 | `RolloutItem`、宿主元数据、压缩检查点和恢复元数据 |
| `codex-rs/protocol/src/models.rs` | 定向阅读约 915–1000、1139–1428、1820–1844 行及工具输出相关段落 | `ResponseItem`、`BaseInstructions` 及指令来源类型 |
| `codex-rs/protocol/src/openai_models.rs` | 定向阅读约 190–300、375–404、423–593、2212–2253 行 | 模型能力、窗口、压缩阈值、字节或 token 截断配置及静态测试 |
| `codex-rs/tools/src/tool_spec.rs` | 全文 | 工具声明类型及 Responses API、Responses Lite 两种序列化 |
| `codex-rs/core/src/tools/router.rs` | 全文 | 可执行工具与模型可见声明的统一计划及注册遥测 |
| `codex-rs/README.md` | 全文 | 官方文档入口核查；没有据此推断上下文行为 |

### 排除或仅作定位

| 候选 | 处置 | 理由 |
| --- | --- | --- |
| Guardian 审批、UI、账户、完整产品配置 | 排除 | 不直接回答模型上下文组装；只保留调用链中影响是否压缩或是否持久化的交界 |
| 工具执行框架、沙箱和完整 MCP 协议 | 排除 | 属于 Tools 专题；本次只读模型可见声明、路由绑定和结果进入历史的位置 |
| 完整 Responses 流式协议与传输实现 | 排除 | 属于 Model Provider；本次只读请求投影和重试对上下文的影响 |
| `core/tests/suite/retry_after.rs` | 读取并定位断言后排除出主要证据 | 主要证明重试等待和遥测，不增加上下文组成或投影质量证据 |
| `thread_rollout_truncation.rs` 的持久文件布局算法 | 仅用于边界辨析 | 它处理 rollout 前缀与未完成 turn 闭合，不等同于模型历史压缩 |
| `ToolRouter::record_registration_metrics` 和压缩遥测 | 采用为运行指标候选，不采用为质量结论 | 数量、token、缓存和耗时可描述运行状态，不能单独证明语义保留或任务效果 |
| `codex-rs/README.md` 指向的外部公共文档 | 未扩展阅读 | README 本身没有实质上下文行为说明；本次不新增动态资料范围 |
| 既有 Codex Loop、Session、Tools 案例 | 仅定位 | 不继承其阅读范围、覆盖结论或 Context 事实 |

### 直接相关但缺失的固定版本对象

以下路径在固定树中存在或经相关调用定位，但本地 partial clone 缺少 blob，`GIT_NO_LAZY_FETCH=1` 下无法读取。路径清单记录缺口，不把文件名当成行为证据。

- `core/src/context_manager/`：`mod.rs`、`history.rs`、`sampling.rs`、`normalize.rs`、`updates.rs`、`history_tests.rs`、`updates_tests.rs`。
- `core/src/context/`：`base_instructions.rs`、`developer_instructions.rs`、`user_instructions.rs`、`environment_context.rs`、`hook_additional_context.rs`。
- `core/src/`：`responses_retry_tests.rs`、`model_request_tests.rs`、`client_common_tests.rs`、`compact_tests.rs`、`compact_token_budget.rs`、`thread_rollout_truncation_tests.rs`、`compact_model_fallback.rs`。
- `core/tests/suite/`：`additional_context.rs`、`base_instructions.rs`、`model_visible_layout.rs`、`model_request.rs`、`prompt_caching.rs`、`compact.rs`、`compact_resume_fork.rs`、`truncation.rs`、`audio_truncation.rs`、`token_budget.rs`、`token_usage_rollout.rs`、`model_switching.rs`、`model_overrides.rs`。
- `utils/output-truncation/src/`：`lib.rs`、`truncate_tests.rs`。
- `history/src/`：`compaction_checkpoint.rs`、`compaction_resume_metadata.rs`、`tests.rs`。
- `prompts/src/`：`lib.rs`、`model_instructions.rs`、`model_messages.rs`。
- `codex-rs/config.md`、`codex-rs/docs/protocol_v1.md`。

这些缺口主要影响研究问题 2、3、4、5、7：无法完整还原 `ContextManager::for_prompt` 的过滤与规范化规则，无法核验指令模板正文、工具输出截断实现、部分 Provider 测试和压缩 token 预算细节。已有调用点足以证明这些组件的边界和部分输入输出，但不足以补齐其内部算法。

## 术语与分层

本文中的“上下文投影”指从会话事实、当前输入、指令、工具声明和模型能力生成一次模型可见输入的过程。Codex 自己同时用到 context、history、rollout、prompt 和 state，这些词不能按字面互换。

| Codex 对象 | 本案例中的含义 | 不应等同于 |
| --- | --- | --- |
| `RolloutItem` | 可持久化的会话记录，包含响应项、压缩、turn context、world state、token 使用等 | 全部直接发送给模型的消息列表 |
| `ResponseItemEnvelope` | 一个 `ResponseItem` 加宿主专用元数据 | Provider 请求中的单一消息 |
| `CodexHarnessMetadata` | 序号、采样进度、重放来源、保留标记、截断预算、压缩来源和输入顺序等宿主事实 | 模型可见指令 |
| `ContextManager` | 内存模型历史及其请求前投影的持有者 | 完整 Session 存储或 Loop 状态 |
| `TurnContext` | turn 级配置和初始设置 | 每次重试都可变的一次性请求快照 |
| `StepContext` | 一次采样请求使用的模型、工具路由、预算、环境和扩展数据快照 | 全部会话历史 |
| `SamplingInput` | 从 session state 捕获的历史及序号状态 | 已经序列化的 Provider 请求 |
| `Prompt` | `ResponseItem` 输入、工具声明、基础指令、输出 schema 和缓存等设置组成的 Provider 中立中间结构 | 最终线上 JSON，或完整 rollout |
| `ResponsesApiRequest` | Responses API 请求结构 | 可跨 Provider 通用的 Context 公共契约 |
| world state / retained context | 用于生成初始全量上下文、后续差异和恢复的记录 | 原始用户对话的完整副本 |

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R01 [`core/src/client_common.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/client_common.rs) | 全文 | 源码事实 | `Prompt` 字段和输入副本格式化。 |
| R02 [`core/src/session/step_context.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/step_context.rs) | 全文 | 源码事实 | 单次采样的模型、工具、预算和输入快照。 |
| R03 [`core/src/session/turn.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn.rs) | 约 L230-L760、L1800-L1930、L2075-L2350、L3168-L3410、L3800-L3960 | 源码事实 | 输入记录、模型切换压缩、`build_prompt`、采样重试和输出记录。 |
| R04 [`core/src/session/mod.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/mod.rs) | 约 L1810-L2200、L4330-L4575、L5225-L5795、L5820-L5865、L5950-L6100、L6300-L6530 | 源码事实 | 指令来源、事实记录、初始与增量上下文、压缩替换。 |
| R05 [`core/src/session/turn_context.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/turn_context.rs) | 约 L377-L444、L908-L1049 | 源码事实 | turn/step 设置分层和模型切换后的设置解析。 |
| R06 [`core/src/session/rollout_reconstruction.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/rollout_reconstruction.rs) | 全文，756 行 | 源码事实 | 持久事实重建、压缩边界和保留上下文。 |
| R07 [`core/src/session/compaction_replay_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/compaction_replay_tests.rs) | 全文 | 源码事实 | 实时压缩与恢复历史精确相等、replacement history 原样使用。 |
| R08 [`core/src/session/rollout_reconstruction_tests.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/rollout_reconstruction_tests.rs) | 约 L1-L210、L320-L384、L1585-L1745、L2040-L2106 | 源码事实 | 顺序、来源、非模型字段排除、有界与完整重放等价。 |
| R09 [`core/src/session/context_window.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/context_window.rs) | 全文 | 源码事实 | 活跃 token、窗口上限和自动压缩阈值范围。 |
| R10 [`core/src/session/token_budget.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/token_budget.rs) | 全文 | 源码事实 | token 预算默认值、预算提醒进入上下文的位置。 |
| R11 [`core/src/compact.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/compact.rs) | 约 L268-L574、L735-L865 | 源码事实 | 压缩请求、溢出重试、替换历史、保留策略和遥测字段。 |
| R12 [`core/src/client.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/client.rs) | 约 L1256-L1431，另定位流式与重试调用位置 | 源码事实 | Responses 请求、Lite 前缀和请求副本过滤。 |
| R13 [`core/src/responses_retry.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/responses_retry.rs) | 全文 | 源码事实 | 终止错误、延迟、重试上限、降级和重试前补充输入。 |
| R14 [`core/src/stream_events_utils.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/stream_events_utils.rs) | 全文 | 源码事实 | 模型输出与工具调用进入历史的时点。 |
| R15 [`core/src/thread_rollout_truncation.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_rollout_truncation.rs) | 全文 | 源码事实 | 持久 rollout 前缀截取与模型历史 token 截断的区别。 |
| R16 [`history/src/lib.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/history/src/lib.rs) | 全文，933 行 | 源码事实 | `RolloutItem`、宿主元数据、压缩检查点和恢复元数据。 |
| R17 [`protocol/src/models.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/models.rs) | 约 L915-L1000、L1139-L1428、L1820-L1844 及工具输出相关段落 | 源码事实 | `ResponseItem`、`BaseInstructions` 和指令来源类型。 |
| R18 [`protocol/src/openai_models.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/protocol/src/openai_models.rs) | 约 L190-L300、L375-L404、L423-L593、L2212-L2253 | 源码事实 | 模型能力、窗口、压缩阈值、截断配置和静态窗口测试。 |
| R19 [`tools/src/tool_spec.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/tools/src/tool_spec.rs) | 全文 | 源码事实 | 工具声明类型及两种 Responses 序列化。 |
| R20 [`core/src/tools/router.rs`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tools/router.rs) | 全文 | 源码事实 | 可执行工具与模型可见声明的统一计划及注册遥测。 |
| R21 `core/tests/suite/retry_after.rs` | 获取全文并定位测试和断言，未纳入主要行为证据 | 源码事实 | 重试等待和遥测；不用于上下文质量结论。 |
| R22 [`codex-rs/README.md`](https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/README.md) | 全文 | 文档事实 | 公共文档入口；没有实质上下文行为说明。 |

## 研究问题回答

### 1. 领域对象和能力边界

Codex 的调用链把“事实记录”“内存历史”“单次采样计划”“Provider 中立 Prompt”和“Provider 请求”分成不同对象。Loop 侧的 turn/sampling 流程决定何时捕获输入和调用模型；Session 侧接收、记录并重建事实；`ContextManager` 持有内存历史并提供 `for_prompt`；`ToolRouter` 把可执行注册表和模型可见声明绑定为同一个计划；`ModelClient` 再做 Provider 专属转换。

因此，不能把 Context 看成 rollout 的简单读取器，也不能把 Provider 的 `ResponsesApiRequest` 当成通用上下文模型。`RolloutItem` 中有 token 使用、turn 配置、动态工具更新、world state 等记录，它们可以指导恢复或生成新投影，但不会全部逐条成为模型消息。反过来，Responses Lite 在请求阶段添加的开发者前缀可以影响模型实际输入，却不一定作为同形事实写回原始历史。

`ResponseItemEnvelope` 和 `CodexHarnessMetadata` 进一步说明“持久化一项”与“把全部字段暴露给模型”是两件事。序号、保留原因、重放来源和截断预算可以供宿主解释与恢复，而模型只看到投影选择的 `ResponseItem` 内容。

### 2. 一次请求的输入、来源和优先级

已读调用链支持以下输入类别：

1. 基础指令。`BaseInstructions` 同时保存文本和 provenance，区分自定义指令与模型生成的模板。`get_prompt_base_instructions` 保留自定义指令，并可在模型自有模板下针对请求移除 update-plan 指令。模板正文和完整生成规则因 blob 缺失而未读。
2. 开发者、环境、扩展和上下文用户片段。`assemble_initial_context` 收集这些片段，处理模型/world-state 上下文并分组为消息；模型切换指令具有优先位置。Guardian policy 和 managed instructions 可以保持为独立项。
3. 当前用户输入及运行中补充输入。正常 turn 在捕获 `SamplingInput` 前记录初始上下文和已接受的用户输入。token 预算提醒和 fallback prompt 也可以作为 contextual user item 进入历史。内容过滤后的 guidance 会在采样重试前记录，说明后续尝试可以出现新输入。
4. 既有响应、工具调用及工具结果。`ResponseItem` 包括消息、reasoning、function/custom/tool-search 调用与输出、additional tools、compaction、configuration update、媒体和 Provider 专属项。流式处理在完成时记录模型工具调用并排队执行，工具输出保留调用 ID 和结构化或文本形状。
5. 工具声明。`StepContext.tool_router` 是这一次采样请求最终公告并执行的计划；`build_prompt` 从 `model_visible_specs()` 取声明。声明不混在 `Prompt.input` 的会话消息里，而是在 Prompt 层携带，随后由 Provider 转换序列化。
6. 模型能力与输出约束。`ModelInfo` 提供模态、上下文窗口、自动压缩阈值、`comp_hash`、有效窗口百分比和 Responses Lite 能力；Prompt 还携带 output schema、parallel tool calls、缓存设置等。
7. 初始全量状态与后续差异。没有 reference context 时注入完整初始上下文；已有 reference 时记录差异。模型可见更新先于对应 world-state/turn-context 记录持久化。

已读代码没有给出一套适用于所有来源的通用数值优先级表，也不能据此断言所有冲突指令的裁决规则。可以确认的是：不同来源通过不同记录路径进入，模型切换指令在初始上下文组装中被显式优先处理，宿主元数据与模型内容分开，工具声明由当次路由计划决定。不可信工具输出的内容信任分级、重复事实消除和完整指令冲突策略仍是缺口；本次没有看到可把它们概括为通用安全边界的证据。

### 3. 投影、转换与信息损失

端到端主流程如下：

```text
初始/增量指令与 world-state 更新 + 用户输入 + 历史响应和工具项
  → Session 记录 ResponseItemEnvelope / RolloutItem
  → ContextManager 内存历史
  → SamplingInput::capture 捕获历史与序号
  → ContextManager::for_prompt(模型输入模态, image store)
  → build_prompt(StepContext 的模型可见工具 + BaseInstructions + schema 等)
  → ModelClient::build_responses_request
  → Responses API 工具字段 / Responses Lite 开发者前缀及请求副本过滤
  → Provider 传输
```

这里至少有两次投影。第一次是 `history.for_prompt(...)`，但核心实现缺失，不能补写其过滤、媒体转换和规范化算法。第二次是 `build_responses_request`：它克隆并格式化 `Prompt.input`，只在请求副本中移除或去重 `ConfigurationUpdate`，按 Provider 去除部分内部或加密元数据；普通 Responses API 把工具序列化为顶层字段，Responses Lite 则把工具转成 `AdditionalTools` 开发者前缀。基础指令非空时也会在该阶段加入。`Prompt::get_formatted_input_for_request` 同样作用于克隆的输入，不修改规范历史。

压缩是另一种有信息损失的派生投影。本地压缩克隆历史、可加入额外输入并调用 `for_prompt`，使用不带普通工具声明的 Prompt。得到摘要后，`build_compacted_history_with_limit` 组合显式保留项、预算内的近期用户消息和 `CompactionSummary`；过长文本会截断并添加来源元数据，缩短后把 retained-source evidence 标为不完整。`replace_compacted_history` 安装 replacement history，并保留压缩输入之后发生的 goal 编辑。由此可见，压缩历史不是完整原始历史，摘要和保留项需要与原始来源及损失状态区分。

截断还有不同层次。`TruncationPolicyConfig` 能表达字节和 token 限额，工具输出可携带原始历史截断预算；但实际 `output-truncation` 算法未读。`thread_rollout_truncation` 选择持久 rollout 前缀并闭合未完成 turn，不应误写成模型输入 token 截断。上下文窗口计算也区分完整窗口、可用窗口、自动压缩阈值和总 token/body-after-prefix 两种统计范围。

### 4. 动态执行、失败和一致性

`StepContext` 固定一次采样请求的模型设置、MCP 绑定、工具路由、realtime 状态、token 预算、环境和扩展数据。这样，模型看到的工具声明与实际执行计划可以来自同一路由快照，而不是发送前和执行前各自独立发现工具。

历史快照的语义不同。`SamplingInput::capture` 克隆当时的 `ContextManager`。`run_sampling_request` 在重试循环外读取基础指令并确定 incremental-tools 模式，第一次尝试使用调用方捕获的历史；后续传输重试会再次调用 `SamplingInput::capture`。所以旧请求的工具/模型设置可以保持稳定，但普通重试不保证使用与第一次完全相同的历史。内容过滤 guidance 等新增事实可能进入后续尝试。这个行为不能被概括成“整个请求完全不可变”，也不能概括成“每次重试都重新选择工具”。

记录过程也不是单个事务。`record_prepared_items` 先把原始截断预算附到工具输出并写入内存历史，再 best-effort 持久化 rollout，随后通知观察者。内存接受、持久化和通知可能分别失败或处于不同进度，恢复时需要以持久记录和检查点判断可用状态。

重试策略区分终止结果、普通延迟、服务器 `Retry-After`、有界次数、可选的无界连接重试和 WebSocket 到 HTTPS 的降级。压缩遇到 `ContextWindowExceeded` 时移除最旧项并重试，同时重置普通错误重试计数；最终压缩器输入用于 pending-mail 处理，避免溢出重试后又放回已丢弃项。普通错误则按 Provider 限额重试。这里能确认控制逻辑，不能在没有运行证据时保证恢复成功率或耗时。

模型切换可能先压缩旧上下文。`comp_hash` 双方都存在且不同会触发；换到更小窗口模型时还会检查旧窗口、活跃 token 和新模型限制。旧模型负责总结旧窗口，新模型拥有 replacement context，压缩回退还有独立 step。缺少任一 hash 不足以触发 hash-change 分支。`with_model` 重新解析 reasoning effort 和模型设置，但完整模型切换测试缺失。

恢复时只选择最新可用压缩作为重放边界，从 replacement history 加后续 suffix 重建。最新压缩若不完整，不能绕过它退回更早检查点。只有选定的响应项、跨 Agent 通信、部分 realtime carryover 和 retained context 等进入模型历史；turn context、world state、token usage 和动态工具记录用于重建而不是盲目追加。旧式没有 replacement history 的压缩通过 `build_compacted_history` 重建，源码注释明确接受该 legacy 路径暂时出现 out-of-distribution 的 prompt 形状。

### 5. 使用场景、失效和代价

- 一次性与持续会话：持续会话需要区分持久事实、内存接受和模型投影，并处理增量 world-state。只保存最终 Prompt 无法解释后续差异或完整恢复。
- 短历史与长历史：长历史引入窗口阈值、压缩、保留项和摘要来源。收益是缩小活跃输入，代价是丢失细节、摘要偏差和额外模型调用；已读遥测只记录成本与状态，不能证明摘要质量。
- 少量与大量工具：路由把声明和执行绑定，支持直接、延迟、code-mode、隐藏等注册统计。大量工具仍会带来声明预算和发现策略问题，本次没有展开完整工具检索算法。
- 单模态与富媒体：`for_prompt` 接收模型输入模态和 image store，压缩遥测记录保留图片数。具体媒体过滤、降级、图片存储和音频截断实现缺失，不能声称所有模态具有一致保留语义。
- 有人监督与无人值守：失败可观察性、压缩损失和恢复边界对无人值守更重要，但本次不展开审批产品。重试可改变历史这一事实要求外部观察者按 attempt 区分输入，而不是假设所有尝试相同。
- 单模型与模型切换：窗口、模态、指令模板、`comp_hash` 和 Responses Lite 能力都会改变投影。切换可能需要旧模型压缩，不能仅替换模型名。
- 单进程与恢复：压缩检查点、replacement history、resume metadata、窗口 ID 和 response ID 支持重建；不完整最新检查点会阻止使用更旧边界。持久化 best-effort 使崩溃一致性和部分写入成为必须显式处理的状态，而不是默认事务保证。
- 缓存与成本：Prompt 和请求带缓存相关设置，压缩遥测有 cached/cache-write input tokens。未读 prompt caching 测试，也未运行缓存实验，因此不推断命中条件、命中率或成本改善。

这些路径共同指向几类失效：把宿主元数据误发为模型指令；把派生摘要当原始事实；声明与执行工具错配；重试静默看到新事实；压缩或 Provider 转换丢失关键内容；持久化与内存状态分离；预算口径混用；富媒体或 Provider 能力差异未公开。它们是本次从机制和问题推导出的设计风险，不是已在 Codex 运行中复现的故障清单。

### 6. 对功能与非功能需求的证据输入

本案例支持后续专题提炼以下需求方向，但不提前把它们写成已经确认的项目需求：

- 功能上，需要分别表示原始事实、宿主元数据、内存历史、请求快照、模型可见项、工具声明和 Provider 请求；记录每项来源、顺序、派生关系及省略或截断原因。
- 请求前应明确工具声明、模型能力和历史各自快照的边界。若允许重试更新历史，应按 attempt 暴露差异，而不是宣称整个请求不可变。
- 初始全量上下文和后续差异需要可追踪的 reference；压缩 replacement 必须保留摘要来源、保留项、窗口和恢复信息，不能覆盖原始事实的语义。
- Provider 转换应作用于请求副本，避免内部字段删除或工具前缀转换反向污染规范历史。
- 恢复只重放应进入模型的记录，并明确不可用或不完整检查点的失败行为。
- 非功能上，需要可解释的来源与损失记录、确定性投影和恢复测试、按模型口径计算的输入预算、不同模态和 Provider 的兼容边界，以及按采样、重试、压缩和持久化阶段区分的故障观察。
- 容量和性能不能只用历史条数描述。已读代码同时出现 token、字节、窗口百分比、前缀扣除和图片数量等维度；具体项目采用哪些维度仍需设计确认。

### 7. 上下文投影效果的评价证据、候选指标和评价方法

#### 7.1 Codex 已有证据

Codex 已读测试主要提供确定性检查，不提供语义质量总分：

- `reconstruct_history_matches_live_compactions` 比较恢复历史与实时压缩历史是否精确相等。
- `reconstruct_history_uses_replacement_history_verbatim` 要求 replacement history 原样使用，即使其中有“stale developer instructions”。这证明该测试优先保证持久 replacement 的确定性，不证明指令语义正确。
- 有界重放与完整重放测试比较当前和 legacy 压缩路径的结果是否相等。
- 顺序测试覆盖 resume、rollback 后的来源和接受顺序；类型化跨 Agent 消息测试还检查 security-risk score 不进入模型历史。
- `openai_models.rs` 内联测试区分 resolved、usable 和 auto-compaction window，防止预算口径混算。

压缩实现定义了 `active_context_tokens_before`、`active_context_tokens_after`、`compaction_summary_tokens`、`retained_image_count`、cached/cache-write input tokens、状态、错误类别、策略、阶段、原因和耗时。工具路由记录 direct/deferred/code-mode/hidden 注册数。这些是可采集的运行指标，但没有运行数据，也不是语义保留评价。

在本次已读源码、测试和仓库文档中，**没有找到**以下证据：关键事实或指令保留的人工/模型评分 rubric；语义遗漏、重复或摘要质量的标注样本；投影方案与下游任务基线的受控比较；接受投影质量的阈值；把下游变化归因于某一投影变化的实验。`eval`、`metric`、`benchmark` 等目录和名称筛查不能代替正文证据，未读或缺失对象也不能被当作“不存在任何评价”的全仓证明。因此这里登记的是本次覆盖内的评价证据缺口。

#### 7.2 评价对象和基线

以下是依据研究问题作出的候选评价框架，不是 Codex 已实施或已验证的框架。评价至少分三层：

1. 静态投影层：同一事实快照和配置下，比较模型历史、Prompt 和 Provider 请求副本。适合精确相等、字段保留、顺序、重复、来源关联和预算检查。
2. 语义判断层：由人工或模型判断关键事实、指令、工具结果和意图在压缩或转换后是否仍可用。必须保存样本、标注规则、评审条件和分歧，不能伪装成精确字符串检查。
3. 下游结果层：观察任务成功、质量、成本、时延和人工接管等结果。模型、工具环境、任务和随机性共同影响结果；只有控制其他条件并重复实验，才可讨论投影变化的因果效果，单次相关性不够。

基线应按问题选取：恢复评价用完整重放或实时历史；投影变更用同一快照上的变更前实现；压缩评价可同时保留未压缩投影和原始事实作为检查参照；Provider 转换用转换前 Prompt 对照。未压缩输入超出窗口时不能硬当作可执行方案，只能作为信息完整性参照。样本需按模型/Provider、模态、历史长度、工具规模、初始或增量上下文、压缩、重试、模型切换、恢复和失败类型分组，避免汇总结果掩盖某类关键损失。

#### 7.3 候选指标

| 指标 | 定义、单位与方向 | 基线、汇总和比较 | 证据类别与限制 |
| --- | --- | --- | --- |
| 投影精确一致率 | 预期项与实际项完全相等的样本数/总样本数，%；越高越好 | 对固定快照和预期投影逐样本比较；按路径分组，不用平均值抵消失败 | 静态；Codex 有恢复相等测试，未运行 |
| 有界恢复等价率 | 有界重放与完整重放结果相等的样本比例，%；越高越好 | 同一持久输入比较两种重放；当前与 legacy 分开 | 静态；有测试源码，无运行结果 |
| 来源与顺序保真 | 来源标识缺失数、顺序错位数、错误进入模型的宿主字段数；计数，越低越好 | 对照持久事实及允许进入模型的类型白名单；按严重度单列 | 静态；有顺序和字段排除测试 |
| 转换损失可解释覆盖 | 有来源、转换类型和原因记录的省略/替换/截断项数 ÷ 全部此类项数，%；越高越好 | 对照转换前后清单；按过滤、截断、摘要、Provider 转换分组 | 静态候选；本次未见完整覆盖率报告 |
| 关键事实与指令保留 | 被判定保留的必要事实或指令数 ÷ 应保留数，%；同时报告关键项漏失数和严重度 | 对每类样本预建必要项清单；人工/模型独立判断并报告分歧 | 语义候选；本次无 Codex rubric 或结果 |
| 信息遗漏与重复 | 非必要遗漏项数、重复项数及重复 token 数；按类型和严重度计数，通常越低越好 | 与未压缩投影或人工参照比较；必要重复不得与冗余混算 | 静态可发现部分，语义完整性需判断；无实测 |
| 摘要来源可追溯 | 能关联原始项和压缩操作的摘要/保留项比例，%；同时列不完整来源证据数 | 对照 replacement history、压缩检查和原始 rollout | 静态候选；代码有部分元数据，未验证完整覆盖 |
| 输入预算占用 | 总量及各组件 token 或字节数，以及占适用窗口的%；按预算目标判断，不是一律越低越好 | 同一模型计量口径比较变更前后；基础指令、历史、工具、媒体、输出预留分组 | 静态/运行混合；窗口公式有证据，实际 token 需运行 |
| 压缩规模与媒体保留 | 压缩前后活跃 token、摘要 token、保留图片数及压缩比 | 按压缩策略、模型和历史长度分组；与语义保留联合解释 | Codex 有遥测字段；规模下降不等于质量提高 |
| 组装与转换成本 | 各阶段耗时 ms、额外压缩请求数、缓存读写 token 和错误数 | 同硬件、模型和输入分布下比较；报告中位数和尾部而非只报均值 | 运行候选；本次无性能数据 |
| 声明与执行一致性 | 模型可见工具计划与当次可执行计划不一致的项数；越低越好 | 对同一 `StepContext`/路由快照比较声明和执行注册 | 静态/运行候选；路由绑定机制有证据，无错误率 |
| 重试输入差异 | 各 attempt 间新增、删除、修改项数及设置差异数；计数，不预设一律为零 | 以第一次 attempt 为对照，历史与工具/模型设置分开报告 | 静态可检查、运行可采集；代码允许历史重捕 |
| 下游任务结果 | 成功率、任务质量、总 token、费用、时延、接管次数等，单位随任务而定 | 同任务集、模型、工具和预算下做受控对照并重复；报告波动和置信区间 | 结果候选；本次无基线、样本或实验，不能作因果结论 |

不建议把这些指标压成单一总分。精确一致性、关键指令漏失和敏感字段误发可以作为独立门槛；预算和成本只能在语义保留及安全门槛满足后比较。语义指标需要按场景和严重度给出分布，下游指标需要保留模型和任务分组。指标冲突时，先检查是否使用了不同事实快照、模型计量口径或 Provider 转换层，再比较信息损失和预算收益；不能用 token 减少抵消关键指令丢失，也不能用下游一次成功抵消确定性的来源错误。评价波动时报告重复次数、失败样本和分组结果，不把相关性写成因果。

#### 7.4 阈值和决策规则的证据边界

Codex 已读代码给出的是窗口和自动压缩运行阈值，不是“投影质量合格”阈值。后续若建立评价规则，可以把精确恢复、禁止宿主字段进入、声明/执行一致等定义为确定性通过/失败检查；预算阈值必须绑定模型、统计范围和输出预留；语义保留及下游结果的门槛则需要另行标注样本和实验依据。本次没有证据给出通用百分比或总分门槛，也没有量化保证。

## 系统分析

### 事实、投影和策略所有权

| 职责 | 主要持有者 | 关键语义 |
| --- | --- | --- |
| 持久事实 | `RolloutItem`、Session recorder | 保存响应、上下文、压缩和运行记录；不保证全部模型可见 |
| 宿主解释元数据 | `ResponseItemEnvelope`、`CodexHarnessMetadata` | 保存来源、顺序、采样进度、保留和截断信息 |
| 内存模型历史 | `ContextManager` | 接受历史并按模型能力生成 `for_prompt`；内部算法未读 |
| turn 配置 | `TurnContext` | 保存模型、权限、环境和初始/下一步设置 |
| 单次采样配置 | `StepContext` | 对齐模型、工具路由、预算和扩展数据 |
| 请求历史快照 | `SamplingInput` | 捕获历史与序号；普通重试可重新捕获 |
| 中间 Prompt | `build_prompt`、`Prompt` | 组合输入、工具、基础指令、schema 和缓存配置 |
| Provider 投影 | `ModelClient::build_responses_request` | 请求副本过滤、工具序列化、Lite 前缀和 Provider 字段 |
| 压缩派生事实 | `compact.rs`、`CompactedItem` | 生成 replacement、记录来源与恢复信息，不等于完整原始历史 |
| 恢复投影 | `rollout_reconstruction.rs` | 选择检查点和允许重放的记录，生成模型历史 |

### 关键不变量候选

以下是源码机制支持的抽象，不代表 Codex 对所有场景作出正式保证：

- 持久记录、模型可见内容和 Provider 请求必须可以区分。
- 工具声明和执行计划应来自同一采样步骤快照。
- 请求副本上的过滤不能静默改写规范历史。
- replacement history 必须标识为派生结果，并保留恢复所需元数据。
- 恢复不能因存在旧检查点而跳过不完整的最新边界。
- 不同窗口和 token 统计范围不能混用。
- 若重试重新捕获历史，观察与评价必须按 attempt 关联输入，不能假定字节相同。

### 成本与限制

该设计保留了较强可解释性，但对象和记录层次较多：同一逻辑输入可能依次表现为持久项、内存项、Prompt 项和 Provider JSON。每次转换都需要独立测试来源、顺序和损失。压缩能控制活跃窗口，却增加摘要调用、replacement 元数据、恢复分支和语义评价负担。重试重捕历史有利于纳入新事实，也使“重放同一个请求”需要更精确的 attempt 定义。Provider 专属转换支持不同能力，同时扩大模型实际输入与中间 Prompt 的差异。

本次无法评估这些机制在真实负载下的内存、时延、费用、缓存和恢复表现，也无法评价摘要是否保留任务关键信息。缺失的 `ContextManager` 和截断实现是结论边界，不用调用点名称替代内部行为。

## 推断与假设

- **推断：** Context 的公共语义不宜直接等于 `ResponseItem` 或 `ResponsesApiRequest`。依据是 Codex 自身需要多层对象和 Provider 专属二次转换；这仍需与其他来源比较后才能成为项目设计结论。
- **推断：** “事实快照”“采样设置快照”“Provider 请求副本”应分别定义一致性。依据是 Codex 的工具/模型设置与普通重试历史具有不同捕获语义。
- **推断：** 投影评价应先做确定性和损失台账检查，再单独做语义判断和下游实验。依据是已读测试和遥测只能回答前一类及部分运行成本问题，不能证明后两类效果。
- **假设，未验证：** 分层记录可能便于定位信息损失和按 attempt 诊断重试，但本次没有可用性研究或运行数据支持这一效果。
- **未作假设：** 不假设 `for_prompt` 会保留所有输入，不假设压缩摘要正确，不假设所有 Provider 看到相同内容，也不假设测试在固定版本上通过。

## 证据缺口与继续条件

1. `ContextManager` 实现与测试缺失。影响完整过滤、规范化、模态、媒体、增量更新和历史预算结论。继续条件是同版本 blob 可读后补核，而不是换版本推断。
2. 指令生成和 prompts 文件缺失。影响模板正文、冲突优先级和具体更新规则。当前只保留类型、provenance 和调用点事实。
3. 多个请求、压缩、恢复、模型切换和截断测试缺失。影响静态检查覆盖判定；已读测试不能外推到这些路径。
4. `output-truncation` 和 compact token budget 实现缺失。影响截断准确性、预算算法和近似误差结论。
5. 本次覆盖内没有人工/模型语义评价、下游基线、质量阈值或因果实验。若专题需要 Codex 的这些证据，应先登记拟补充的固定版本资料类型、路径和范围影响并取得确认；不能直接编写量化结论。
6. 官方文档只读到 `codex-rs/README.md` 的导航，未扩展外部动态文档；配置和协议说明 blob 也缺失。公开产品行为不能用来补写私有实现。
7. 没有运行取证。所有性能、成本、缓存、恢复成功率和测试通过状态保持未验证。

## 供专题综合的结论

Codex 展示的是一种分层上下文管线：Session 持久事实与宿主元数据分开，`ContextManager` 维护内存历史，`StepContext` 固定当次工具和模型设置，`Prompt` 汇聚历史、声明和指令，`ModelClient` 再生成 Provider 专属请求。压缩生成可恢复的派生 replacement，而不是把摘要冒充完整历史。普通重试可重捕历史，因此一致性必须按历史、设置和 attempt 分别描述。

固定版本测试源码提供恢复相等、replacement 原样使用、有界/完整重放一致、来源顺序和非模型字段排除等静态检查；实现还定义 token、图片、缓存、耗时和状态遥测。它们不足以评价关键事实或指令的语义保留，更不足以证明下游任务效果。后续需求综合可以采用三层评价框架，但必须把后两层标为候选方法和证据缺口，不得借 Codex 源码给出未执行的量化保证。
