# Pi Agent：Agent Context 案例研究

## 基本信息

- 项目名称：Pi Agent（仓库名 `pi`，本地目录名 `pi-mono`）
- 仓库地址：https://github.com/earendil-works/pi
- 许可证：MIT
- commit SHA：`35690c6ded0c2f8bd5d53055694c794efd028dc0`
- 调研日期：2026-12-10
- 关联 Topic 与研究计划：[AGENT-004 Context 需求调研](../../../topics/AGENT-004-CONTEXT-REQUIREMENTS/00-research-plan.md)，已确认 `revision=2`
- `source_id`：`pi-agent`
- 状态：已完成本次固定树核对和定向选读，保留明确缺口；不表示整个仓库已覆盖

## 研究问题与范围

本案例回答计划中的七个问题，重点是：上下文与 transcript、Session 事实和 Provider 请求的边界；系统指令、工具声明与历史怎样进入请求；投影造成哪些信息损失；重试、模型切换和恢复怎样改变请求；以及现有测试和评价代码能够支持哪些投影评价方法。

允许的资料类型为固定版本源码、测试和官方文档。既有 Loop、Session、Tools 案例只用于定位，本案例的行为结论均来自下列实际阅读位置。没有展开完整 Provider 协议、工具执行框架、Session 存储算法、Durable 调度或通用模型质量评测。

## 来源与永久链接

所有源码、测试和随仓库发布的文档均固定在上述 commit。正文使用文件永久链接和符号名定位；测试只表示静态阅读了测试预期，不表示测试已经执行。

核心证据包括 [低层 Loop][agent-loop]、[有状态 Agent][agent]、[transcript 重放][transcript]、[跨模型消息转换][transform-messages]、[coding-agent 消息转换][messages]、[压缩实现][compaction]、[AgentSession][agent-session]、[Durable 上下文派生][durable-context] 和 [评价说明][evals-readme]。完整清单见“实际阅读记录”。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对加直接相关候选的定向选读。
- 固定版本核对：本地 HEAD 为 `35690c6ded0c2f8bd5d53055694c794efd028dc0`，对象类型为 `commit`，核对时工作区干净。
- 固定 `packages/` 顶层树：`agent`、`ai`、`chord`、`codemode`、`coding-agent`、`durable`、`env`、`evals`、`mcp`、`schema`、`telemetry`、`tui`。
- 已筛查子树：`packages/agent` 全树；`packages/ai/src`、`packages/ai/test` 全树；`packages/coding-agent/src/core`、`test`、`docs`；`packages/durable/src/harness`、测试、文档和 README 路径；`packages/evals` 全树。
- 发现限制：本地稀疏克隆缺少部分 Blob。按需读取会尝试从 promisor remote 抓取，但 GitHub 连接失败；这些路径在固定树中存在，不能写成文件不存在。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/agent/src/agent-loop.ts`、`agent.ts`、`types.ts` | 1、2、4 | 采用 | 低层请求链、消息与工具快照、声明差异、运行中输入和失败消息；阅读范围见下表 |
| `packages/agent/src/stream-fn.ts` | 1、2 | 无法取得 | 固定树存在，本地 Blob 缺失；不把低层默认 Provider 适配细节写成已读 |
| `packages/agent/README.md` | 1 | 排除为独立证据 | 已定位并捕获，未据此形成独立结论；核心行为以源码为准 |
| `packages/ai/src/utils/transcript.ts`、`api/transform-messages.ts` | 1、2、3、4 | 采用 | system message 与工具声明重放、Provider 中立转换和信息损失 |
| `packages/ai/src/utils/estimate.ts`、`overflow.ts` | 3、4、7 | 采用 | token 估算和 overflow 识别边界；未把估算当实际计量 |
| `packages/ai/test/transcript-tool-changes.test.ts`、`transform-messages-cross-model-thinking.test.ts` | 2、3、4、7 | 采用 | 静态核对声明传输、缓存前缀和跨模型 thinking 的确定性预期 |
| `system-message-replay.test.ts`、`context-estimate.test.ts`、`context-overflow.test.ts` | 2、3、4、7 | 无法取得 | 固定树存在，本地 Blob 缺失，按需抓取失败 |
| 其余 Provider 专用协议、e2e、认证和重试测试 | 非目标 | 排除 | 只保留跨 Provider 投影所需路径，不展开完整协议和真实模型测试 |
| `coding-agent/src/core/system-prompt.ts`、`messages.ts`、`prompt-templates.ts` | 1、2、3 | 采用 | 系统提示词组成、应用消息到模型消息的转换、模板进入 agent 前的边界 |
| `coding-agent/src/core/compaction/compaction.ts`、`utils.ts` 及压缩测试 | 3、4、7 | 采用 | 切点、摘要输入、预算估算、摘要失败和确定性序列化预期 |
| `coding-agent/src/core/agent-session.ts` | 1、2、4 | 采用，定向范围 | 请求投影、虚拟模型路由、自动压缩、普通重试和 overflow recovery；未读完整文件 |
| `coding-agent/src/core/session-manager.ts` | 1、3、4 | 无法取得 | 固定树存在，本地 Blob 缺失；投影实现只由调用方、官方文档和测试交叉核对 |
| `session-context-edit.test.ts`、`agent-session-retry.test.ts` | 3、4、7 | 采用 | 原始 Entry 与投影差异、编辑优先级、重试生命周期等静态预期 |
| `coding-agent/docs/message-types.md`、`session-format.md`、`compaction.md`、`prompt-templates.md` | 1、2、3、4 | 采用 | 随固定版本发布的公开结构和恢复顺序；与源码、测试分开标注 |
| `packages/durable/src/harness/context.ts`、`test/harness-context.test.ts` | 1、3、4、5、7 | 采用 | 独立持久上下文派生、增量读取、工具结果修复和确定性等价检查 |
| `packages/durable/src/harness/generation.ts`、`compaction.ts` | 3、4 | 无法取得 | 固定树存在，本地 Blob 缺失；未补齐 Durable 从派生视图到模型请求及压缩的完整调用链 |
| Durable 其他调度、存储、任务和真实模型资料 | 非目标 | 排除 | 只读取解释 Context 派生与恢复交界所需路径 |
| `packages/evals/README.md`、`test/comparison.test.ts` | 7 | 采用 | 配对基线、eligible pair、pass-rate lift、效率差值和缺失数据处理 |
| `packages/evals/src/plan.ts`、`report.ts` | 7 | 无法取得 | 固定树存在，本地 Blob 缺失；报告规则只引用 README 和测试静态预期，不断言实现已验证 |
| `packages/evals/evals/documentation-audit.eval.ts` | 7 | 采用为对照 | 说明宿主行为审计的评分对象，不是投影保留或摘要质量指标 |
| 其他 `*.docs.eval.ts` 与 smoke suite | 7 | 排除 | 路径筛查后未展开；它们评价文档变体或宿主行为，不直接回答投影质量 |
| `chord`、`codemode`、`mcp`、`tui` 等其他包 | 非目标或证据不足 | 排除 | 本次树筛查未发现必须进入其核心实现才能解释上述请求投影的证据；不作全包覆盖声明 |

## 术语与阅读约定

- **Transcript**：本案例按所在层区分。低层 `AgentContext.messages` 是交给一次运行的消息序列，`Agent.state.messages` 是进程内跨运行状态；coding-agent 的 Entry 树及其活动分支是持久事实；`llmContext` 是转换后交给 Provider 的请求上下文。四者不能互换。
- **投影（projection）**：从持久 Entry、运行状态或应用自定义消息派生出的模型可见序列。投影可以省略、替换、重排或合成内容，不等于原始历史。
- **System message replay**：按 transcript 顺序重放 system message 的正文、section 和工具增删，得到当前系统提示词与声明。`Agent.state.systemPrompt` 是这个重放结果的只读视图，不是独立可随意改写的第二份事实。
- **Compaction**：coding-agent 将较早投影概括为 summary，并从 `firstKeptEntryId` 保留较新的 Entry。原始 Entry 不因压缩而从历史中删除。
- **`context_edit`**：针对某个先前 Entry 的 omit 或 replacement，只改变后续模型投影；原始 Entry、界面展示和导出事实不被改写。
- **Durable head/edit**：实验性持久执行层用 head marker 选定活动范围，再在范围内应用 edit 并派生消息。它与 coding-agent 的 SessionManager 是不同实现。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [agent-loop.ts][agent-loop] | 全文 1–953 行 | 源码事实 | `runLoop`、`prepareNextTurn`、`prepareRequest`、`declareToolChanges`、转换与 `streamFunction` 请求边界 |
| [types.ts][agent-types] | 1–420 行 | 源码事实 | `AgentMessage`、`AgentContext`、`transformContext`、`convertToLlm`、只读 system prompt 视图 |
| [agent.ts][agent] | 55–324、420–623 行 | 源码事实 | 初始状态、消息与工具 setter、`createContextSnapshot()`、运行生命周期 |
| [transcript.ts][transcript] | 全文 1–263 行 | 源码事实 | `normalizeContext`、`getCurrentSystemMessage`、`resolveTranscriptTools` |
| [transform-messages.ts][transform-messages] | 全文 1–256 行 | 源码事实 | `transformMessages` 的过滤、图片降级、thinking 丢弃、工具结果合成和顺序处理 |
| [estimate.ts][estimate] | 全文 1–117 行 | 源码事实 | 约 3.5 字符/token、图片估算及最近有效 usage 锚点 |
| [overflow.ts][overflow] | 全文 1–198 行 | 源码事实 | Provider 错误、usage、stopReason 和排除规则组合识别 overflow |
| [system-prompt.ts][system-prompt] | 全文 1–228 行 | 源码事实 | 默认 preamble、自定义提示词、sections、工具说明、上下文文件与 skills 输入 |
| [messages.ts][messages] | 全文 1–205 行 | 源码事实 | coding-agent `convertToLlm` 对 bash、custom、summary 和标准消息的处理 |
| [prompt-templates.ts][prompt-templates] | 全文 | 源码事实 | 模板在文本进入 agent 前展开，项目模板有 trust 条件 |
| [prompt-templates.md][prompt-templates-doc] | 全文 | 文档事实 | 模板来源、展开时机和 trust 的公开说明 |
| [compaction.ts][compaction] | 全文 1–1106 行 | 源码事实 | 阈值、切点、摘要生成、split turn、重试与 cache retention |
| [compaction/utils.ts][compaction-utils] | 全文 1–164 行 | 源码事实 | 会话序列化、2000 字符工具结果截断、摘要指令 |
| [agent-session.ts][agent-session] | 835–1064、1880–2129、3140–3499、3840–4099 行 | 源码事实 | 请求投影、hidden/forced prompt transform、运行准备、自动压缩、重试和 overflow recovery |
| [message-types.md][message-types-doc] | 全文 | 文档事实 | system message replay、扩展消息及 details 的模型可见性 |
| [session-format.md][session-format-doc] | 全文 | 文档事实 | Entry 树、compaction、context_edit 与投影的公开语义 |
| [compaction.md][compaction-doc] | 全文 | 文档事实 | 自动/手动压缩、模型切换、split turn 和恢复顺序 |
| [durable/context.ts][durable-context] | 全文 | 源码事实 | bounds、head、edit、range 派生、baseline system 和工具结果重排 |
| [transcript-tool-changes.test.ts][tool-changes-test] | 全文 | 源码事实 | 不同传输能力的声明重放、前缀保持及 removal/redefinition 预期 |
| [transform-messages-cross-model-thinking.test.ts][thinking-test] | 全文 | 源码事实 | 只保留目标模型 thinking 的精确消息预期 |
| [compaction-serialization.test.ts][serialization-test] | 全文 | 源码事实 | 工具结果截断、thinking 省略、普通文本不截断的测试预期 |
| [session-context-edit.test.ts][context-edit-test] | 全文 | 源码事实 | omit/replacement、最新编辑、分支、重复压缩及 usage 失效预期 |
| [agent-session-retry.test.ts][retry-test] | 全文 | 源码事实 | 重试次数、事件、退避及重试后工具 Loop 的测试预期 |
| [durable harness-context.test.ts][durable-context-test] | 全文 1–983 行 | 源码事实 | 原始 Entry 保留、投影顺序、缺失结果、整读/增量等价和扫描行数预期 |
| [evals/README.md][evals-readme] | 全文 | 文档事实 | with/without docs 配对、重复、blocked pair、报告解释 |
| [evals comparison.test.ts][comparison-test] | 全文 | 源码事实 | pass-rate lift、效率均值差、重复/错误/缺失观察处理 |
| [documentation-audit.eval.ts][audit-eval] | 全文 | 源码事实 | 文档与实现一致性审计的宿主任务和断言，不是投影质量评测 |

## 运行验证

未运行第三方构建、脚本、测试、网络服务或真实模型，也未安装工具。原因是本任务只授权固定版本静态取证，且明确禁止第三方运行。下文所有“测试表明”均指测试源码中的静态预期，不是测试通过记录；没有性能、缓存命中率、token 估算准确率、摘要质量或恢复成功率数据。

## 对研究问题的回答

### 1. 领域对象和能力边界

Pi Agent 不是由一个 `Context` 对象统一持有所有状态，而是至少有三条投影路径：

1. **低层 `packages/agent`**：`Agent` 持有当前消息、工具、模型和生命周期；每次运行用 `createContextSnapshot()` 对消息与工具数组分别 `.slice()`，再把 `AgentContext` 交给 Loop。Loop 决定何时请求模型和执行工具，不属于 Context 本身。[源码][agent]
2. **coding-agent 产品/SDK 路径**：SessionManager 的 Entry 树保存持久事实，`AgentSession.prepareRequest` 每次重新调用 `buildSessionProjection()`，用投影消息替换 request context 的消息；`context.tools` 则保留当前可执行实现。注释明确区分“消息声明模型可见 loadout”和“context.tools 提供可执行实现”。[源码][agent-session]
3. **Experimental Durable**：从 committed Entry 范围、head 和 edit 派生 `ContextView`，可增量扩展读取。这条路径不能直接套用 coding-agent 的 compaction Entry 语义。[源码][durable-context]

`packages/ai` 负责 Provider 中立的消息重放与转换，不拥有 coding-agent 的持久历史。Model 最终收到的是 `normalizeContext({ messages: llmMessages })` 后的 `llmContext`，不是原始 Entry 树。[源码][agent-loop]

### 2. 请求输入、顺序、来源和信任边界

低层端到端顺序为：

`AgentMessage[]` → 可选 `transformContext` → `convertToLlm` → `normalizeContext` → `streamFunction`。

在进入这条转换链之前，Loop 会根据 transcript 中已声明的工具与当前可执行工具计算增删差异，必要时写入 system message。`prepareRequest` 和 `prepareNextTurn` 可以替换本次或后续请求的 context、model 和 thinking level。[源码][agent-loop]

系统提示词不是单一字符串。coding-agent 的 `buildSystemPrompt` 可组合 custom prompt、默认 preamble、工具片段与规则、prompt guidelines、追加文本、sections、cwd、context files 和 skills。`customPrompt` 替换默认 preamble；`forceSystemPrompt` 走 opaque content。后续变化通过带 section diff 的 system message 进入 transcript，消失的 section 用 `null` 表示删除。[源码][system-prompt]

`normalizeContext` 可把旧式 `systemPrompt` 与 `tools` 折叠成 leading system message；`getCurrentSystemMessage` 则按消息顺序连接正文、更新或删除 sections，并重放工具状态。不同 Provider 对中途声明的支持分为 `none`、`additions`、`changes`，所以同一 transcript 的线上请求形态并不相同。[源码][transcript] [测试静态预期][tool-changes-test]

应用自定义消息的模型可见性由 coding-agent 的 `convertToLlm` 决定：

- `bashExecution` 转为 user 文本，`excludeFromContext` 时整条排除。
- `custom` 转为 user，保留 content，但不发送 `details`。
- `branchSummary` 与 `compactionSummary` 包装成带说明和 `<summary>` 标签的 user 文本。
- 标准 system、user、assistant、toolResult 消息继续传递。[源码][messages]

这些 role、`customType`、Entry ID 和 summary 包装提供了结构来源线索，但已读实现没有建立通用的“可信/不可信”污点跟踪或指令冲突裁决器。工具输出仍以工具结果进入模型路径；不能从 role 分离推断出提示注入防护。项目模板有 trust 门槛，但这只覆盖模板来源，不是所有外部内容的通用安全策略。[源码][prompt-templates]

### 3. 投影、转换与信息损失

已读路径包含以下明确损失或修复：

- 跨模型转换丢弃其他模型的 thinking；测试静态预期只保留目标模型 thinking。[源码][transform-messages] [测试][thinking-test]
- 模型不支持图片时，图片改为占位文本。
- 缺少工具结果时可合成 `"No result provided"` 错误结果；error/aborted assistant 在通用转换中被排除。
- coding-agent 的 `custom.details` 不发送给模型，`bashExecution.excludeFromContext` 可直接排除消息。
- `context_edit` 可 omit 或替换目标 Entry 的未来模型贡献，原始 Entry 保持不变；最新编辑生效，分支只应用本分支可见编辑。[文档][session-format-doc] [测试静态预期][context-edit-test]
- compaction 只把摘要和保留后缀放入活动投影，被摘要的原始 Entry 仍保留在历史中。

长历史压缩默认 `enabled=true`、`reserveTokens=16384`、`keepRecentTokens=20000`，触发条件为 `contextTokens > contextWindow - reserveTokens`。切点从最新投影向前累计估算 token，不能在 toolResult 处切开；split turn 可分别摘要 history 和 turn prefix。[源码][compaction]

摘要并不是无损压缩。生成摘要前先 `convertToLlm`，再序列化为文本：thinking 不进入摘要输入，工具结果文本最多保留 2000 字符并附截断标记。提示词要求 Goal、Constraints & Preferences、Progress、Key Decisions、Next Steps、Critical Context，并附加读写文件列表；迭代摘要还接收 previous summary。提示词要求保留旧信息，不等于关键事实保留效果已经得到验证。[源码][compaction-utils] [测试静态预期][serialization-test]

token 估算有两套直接相关实现，不能混写：`packages/ai/src/utils/estimate.ts` 使用约 3.5 字符/token，coding-agent compaction 内部使用约 4 字符/token；两者都对图片采用固定估算。最近有效 assistant usage 可作为锚点，但 context_edit 或 compaction 后，旧 usage 可能不再代表当前投影，相关测试专门要求失效处理。[源码][estimate] [测试静态预期][context-edit-test]

Durable 采用另一套修复规则：排除 `aborted`、`error`、`deferred` assistant；按 assistant tool call 顺序重排结果；缺失结果合成为 `"Tool result unavailable: history ends before this call completed."`，并标记 `isError=true`、`details.reason="missing_result"`；无法匹配的结果被丢弃。baseline system 可以移到开头，后续 positional system message 不任意重排。[源码][durable-context] [测试静态预期][durable-context-test]

### 4. 动态执行、重试、模型切换、缓存和恢复

**请求快照与运行中变化。** `Agent` 的运行快照只复制消息和工具的顶层数组，并未证明深复制每条消息。低层 Loop 的 prepare hook 可以影响后续请求，已经发出的请求不会被后续 steering/follow-up 输入回写。coding-agent 又在 `prepareRequest` 从 SessionManager 重新构造 canonical context，因此请求采用当时最新投影，而不是简单复用启动 run 时的消息数组。[源码][agent] [源码][agent-session]

**工具声明与执行集合。** transcript system messages 决定模型当前看到的声明，`context.tools` 决定运行时可执行集合。coding-agent 的 hidden declaration transform 会从 system message 的增删列表中过滤隐藏工具；恢复时可从整个分支的 system messages 重放 loadout，并处理尚未注册的 pending 工具。forced prompt transform 则生成只含 forced content 的 leading system message，并过滤其他 system messages，同时保留当前 `toolsAdded`。[源码][agent-session]

**普通重试。** 可重试的 transient error 与 context overflow 分开处理。普通重试在退避前调用 `_omitRecoveryAttempt(message)`，把失败 assistant 留在 raw history，但从后续模型投影中持久省略。因此重试不保证看到与失败请求完全相同的消息序列；这是源码明确选择的恢复语义。[源码][agent-session]

**Overflow 与压缩恢复。** overflow 或可恢复 length stop 会省略失败尝试、压缩并最多内部重试一次；已经成功但 usage 显示 overflow 的响应只压缩，不续写。压缩失败或取消时保留已提交的 omission edits，不追加 compaction，也不安排内部 retry。coding-agent 文档给出的顺序是：持久化最终 assistant response → `turn_end` → `agent_end` → context_edit omissions → 成功后的 compaction → fresh retry。[源码][agent-session] [文档][compaction-doc]

**模型切换。** `transformMessages` 会丢失其他模型 thinking。虚拟模型路由只改变本次请求使用的物理模型，路由状态 Entry 不直接改变投影；如果路由模型的窗口触发阈值压缩，`AgentSession` 会压缩后重新 prepare。后处理 overflow 检查还会避免用旧模型的错误触发新模型压缩。[源码][agent-session]

**缓存。** 摘要请求设置 `cacheRetention: "none"`。工具声明测试静态检查了 OpenAI 等传输在 additions、removal 和 redefinition 下的前缀保持或重写预期，说明声明投影需要考虑缓存边界；这些测试不是缓存命中率测量。[源码][compaction] [测试静态预期][tool-changes-test]

**Durable 恢复边界。** `captureContextBounds` 固定 head 与 tail，`readContextFrom` 可在同一 head 下增量扩展；新 head 或相关 edit 会改变派生范围。测试静态预期要求增量视图与整读深度相等，并检查迟到读取不被保留、保留范围与返回视图隔离。由于 `generation.ts` 与 `compaction.ts` 正文缺失，本案例没有补齐 Durable 从视图到每次模型请求、压缩和重试的完整链路。[源码][durable-context] [测试静态预期][durable-context-test]

### 5. 使用场景新增的失效与能力要求

- **持续会话与长历史**：raw Entry 可以持续增长，活动投影靠 context_edit 和 compaction 控制；摘要信息损失、旧 usage 失效和切点破坏工具调用关联是主要风险。
- **大量或动态工具**：声明重放和实际执行集合必须同时一致；不同 Provider 的增量声明能力会改变顺序与缓存前缀，不能只维护一个工具数组。
- **模型切换**：thinking、图片能力、context window 和 overflow 判断都随目标模型变化，历史消息不能假设跨模型原样有效。
- **富媒体**：不支持图片时存在文本降级；coding-agent 还在 prompt 前按所选模型规范化图片。已读路径不能证明视觉信息无损。
- **无人值守与恢复**：普通重试和 overflow recovery 会改变投影，Durable 还需要从 committed Entry 重建等价视图。恢复成功率和长时间运行资源占用未验证。
- **敏感内容与外部资料**：`details` 排除和 `excludeFromContext` 能减少特定字段进入模型，但原始事实仍可能保留，不能当作通用脱敏或删除机制。外部记忆、检索引用和按需加载不在本次已读实现范围内。

### 6. 功能与非功能需求证据

可汇入专题的候选需求证据如下，不在本案例中替项目确定正式需求编号：

- 区分原始事实、运行快照、应用投影和 Provider 请求，并保留它们之间的可追踪关系。
- 明确每类输入进入、替换、省略、重排或合成的条件，不能把压缩投影当完整历史。
- 工具声明与可执行工具分别持有，并在每次请求前处理差异和恢复。
- 重试是否复用或修订投影必须显式定义；失败尝试的原始事实与模型可见性可以不同。
- 预算同时需要 usage 与估算的来源标识、失效条件和误差边界，不能把字符估算写成实际 token 计量。
- 投影应能对固定输入做确定性检查，包括消息顺序、工具调用关联、raw Entry 保留、编辑优先级和整读/增量等价。
- 摘要质量、缓存效果、性能和恢复效果需要独立运行评价；静态机制本身不足以提供量化保证。

### 7. 投影效果评价、候选指标和评价方法

#### 7.1 已读资料能直接支持的评价对象

**确定性投影检查。** 现有测试把固定消息或 Entry 序列作为输入，对角色、正文、顺序、工具结果、raw Entry 和派生视图作精确断言。Durable 还在确定性伪随机 transcript 上比较增量读取与整读是否深度相等，并用扫描行数检查特定 fixture 的增量读取行为。这些是静态测试设计证据，不是本次运行结果。[测试][durable-context-test]

**摘要输入的静态可检查性质。** `compaction-serialization.test.ts` 检查工具结果截断和 thinking 省略；`session-context-edit.test.ts` 检查编辑后的摘要输入不包含已省略内容、切点不越过未发送输入。这些测试能发现既定转换规则回归，不能判断摘要是否保留关键事实。[测试][serialization-test] [测试][context-edit-test]

**下游文档变体评价。** `packages/evals` 的 `*.docs.eval.ts` 使用 `without_docs` 与 `with_docs` 两个隔离臂，计划单位是 `(case, variant, repetition)`，重复次序交替。只有两臂各产生恰好一个 score 的 pair 才计入 pass-rate lift；缺失、重复、跳过、pending、未评分或错误臂会阻塞 pair。存在 blocked pair 时不给 headline pass rates。[文档][evals-readme]

**宿主行为审计。** `documentation-audit.eval.ts` 让 agent 阅读文档和实现，提交 `match`、`mismatch` 或 `inconclusive`，并断言读取路径和最终提交调用。这是由模型执行审计的下游任务结果，不是人工或模型对上下文投影逐条打分的框架。[源码][audit-eval]

#### 7.2 指标定义、单位、方向和汇总

| 指标 | 定义与单位 | 基线、分组与汇总 | 方向、阈值和限制 |
| --- | --- | --- | --- |
| 投影精确相等 | 对固定输入比较实际与期望消息/Entry/贡献序列，布尔值 | 每个测试 fixture 独立；Durable 可按消息、edit、head、工具结果等场景分组 | 相等为通过；已读测试没有跨样本聚合率或发布阈值 |
| 原始事实保留与编辑生效 | raw Entry 数量、目标原文、投影 omit/replacement 后内容 | 与编辑前 raw history 及预期活动分支比较 | 必须同时满足 raw 不变和投影符合最新编辑，不能只看消息变少 |
| 工具调用关联与顺序保真 | tool call/result ID 匹配、结果顺序、缺失结果合成和孤立结果丢弃，逐条精确比较 | 按正常、fork、head 截断、迟到或缺失结果分组 | 不是“错误越少越好”的单一分数；每种修复都要符合明确预期 |
| 整读与增量派生等价 | 同一 committed 状态下两种读取视图深度相等，布尔值 | Durable 固定伪随机序列逐步比较，并覆盖 fork、edit、head 和 system 顺序 | 每次都应相等；扫描行数只在特定 fixture 中有精确预期，不能外推为通用复杂度或延迟保证 |
| 投影 token 估算 | `tokensBefore`、`estimatedTokensAfter` 等估算 token 数 | 可按模型、压缩前后和是否有 usage 锚点分组 | 通常希望预算下降，但更低不代表质量更好；缺少实际 tokenizer 对照、准确率和可接受误差阈值 |
| 文档任务 pass-rate lift | 每个 eligible pair 的 score 形成两臂 pass rate，`lift = treatment - control`；比例或百分点 | 基线 `without_docs`，处理 `with_docs`，按 eval set 汇总 eligible pairs | 越大表示该任务上的配对结果差越大；有 blocked pair 时 withheld，不能归因到 Context 投影 |
| 配对效率差值 | `totalTokens`、`toolCalls`、`totalMs`、`estimatedCostUsd` 的两臂均值及 `meanDelta` | 只在 eligible pairs 内比较；测试静态预期使用算术平均 | 负差通常表示处理臂用量较低，但实现没有据此设通过阈值；缺失 telemetry 不按零处理 |
| 文档审计 verdict | `match`/`mismatch`/`inconclusive` 及调用、读取路径约束 | 每个文档页一个宿主任务 | 评价文档与实现一致性，不度量关键上下文保留，也不证明投影因果效果 |

配对报告的测试静态预期还规定：重复观察会阻塞 pair；缺失 token 与真实 0 分开；operational totals 只按有该指标的 run 计数。[测试][comparison-test]

#### 7.3 尚未由本来源回答的指标

已读资料没有给出以下投影专用指标的正式定义、标注规程、样本集、汇总阈值或实测结果：关键事实与指令保留率、语义遗漏率、重复率、来源可追踪率、一般化的顺序保真得分、摘要质量人工评分、模型 judge 的一致性、投影组装延迟分布和缓存命中率。

**调研推断：**后续评价可以把固定 raw transcript 和请求条件作为样本，将未压缩投影、编辑后投影、压缩投影及 Provider 转换结果分层比较。确定性指标先检查结构与来源不变量；关键事实保留和摘要质量另设人工或模型 rubric；下游任务只作联合结果指标。应按长历史、模型切换、工具缺失结果、恢复和富媒体等失效场景分别报告，不能用单一总分抵消关键指令丢失，也不能把 with/without docs 的相关差值直接解释为某个投影机制的因果效果。这是由研究问题推导的方法建议，不是 Pi Agent 已实现的评价系统。

## 技术方案系统分析

### 实现定位与分层

低层 Loop 可以独立运行，`Agent` 在其上增加进程内状态和运行控制；coding-agent 再把持久 Entry 投影、系统提示词、工具注册、压缩和恢复接入同一低层请求边界。Durable 没有复用 coding-agent 的全部 SessionManager 语义，而是从自己的 committed Entry 范围派生视图。这种分层使“何时继续”留在 Loop，“历史事实”留在 Session/Durable，“本次模型看到什么”落在请求前的投影与转换链。

### 端到端控制流

coding-agent 的主路径可还原为：

1. `_prepareRun` 先检查上一响应是否需要压缩，再运行 `before_agent_start`、规范化当前输入与图片、收集 pending/extension 消息，并生成系统提示词或工具 loadout 更新。
2. `Agent.prompt` 启动低层运行；每次 `prepareRequest` 从 SessionManager 取得最新投影，并允许先前 hook 或虚拟模型路由调整请求。
3. 低层 Loop 依序执行 context transform、应用消息到 LLM 消息的转换、Context normalize 和 `streamFunction`。
4. assistant 完成后，消息与工具结果持久化为 Entry；后续请求重新投影，而不是把 Entry 树直接发给 Provider。
5. post-run 先处理普通 transient retry，再检查 overflow 或阈值压缩；需要恢复时通过 omission edit 和 compaction 改变下一次投影。

### 状态与事实流

`Agent.state.messages` 的 setter 和运行快照复制顶层数组；streaming partial message 与已持久消息分离。coding-agent 的原始 Entry、活动投影和模型转换结果依次派生，context_edit 只改变派生层。Durable 测试进一步要求保留范围与返回视图隔离、内部 Entry 深冻结，防止消费者修改派生视图后污染后续读取。[源码][agent] [测试静态预期][durable-context-test]

### 关键策略及归属

- Loop：请求时机、工具执行、运行中队列、终止。
- Agent：进程内状态、顶层数组快照、生命周期。
- AgentSession/SessionManager：持久投影、context_edit、自动压缩、普通重试与 overflow recovery。
- `packages/ai`：system/tool replay、跨模型转换、token 估算与 overflow 识别。
- Durable：committed 范围、增量派生、工具结果修复和恢复时的视图等价。
- Evals：文档变体与宿主行为评价，不属于核心 Context 运行时。

### 方案如何解决问题

请求前重建投影使 context_edit、压缩和恢复编辑能进入下一次请求，而不篡改原始历史。system message replay 把系统提示词和工具声明作为有序修订处理，避免只保存最后一次字符串而丢失中途语义。Provider 中立转换集中处理跨模型不兼容和工具结果修复。Durable 的整读/增量等价检查则把恢复性能优化与正确性 oracle 放在同一测试对象上。

### 代价、替代路径与边界

**调研推断：**这套设计的代价是多个“消息数组”同时存在，调用者必须明确自己拿到的是 raw Entry、运行状态、活动投影还是 Provider 消息。每次请求重新投影有利于反映最新事实，也意味着普通重试并不天然复现失败请求。压缩保留 raw history 有利于审计和重新派生，但存储增长、摘要损失和估算误差需要另行治理。工具声明的传输能力分支提高 Provider 兼容性，也增加顺序和缓存正确性的测试矩阵。顶层数组 `.slice()` 不是深不可变保证；Durable 的深冻结策略不能自动套到低层 Agent。

## 推断与假设

- “Context 是独立投影能力而非消息容器”是对多层源码的研究归纳，不是仓库中已存在的统一公共接口。
- 请求前重建投影可能提高事实新鲜度，但本案例没有测量其延迟、分配成本或与提前冻结快照方案的效果差异。
- raw Entry 保留为重新评价和审计提供条件，不代表已经实现任意历史重放、脱敏删除或完整来源可视化。
- 评价框架一节中的关键事实标注、分层报告和指标冲突处理属于本质推导，需后续专题综合确认，不是 Pi Agent 的现有功能。

## 失败、差异与限制

1. 以下固定树路径因本地 Blob 缺失且按需抓取失败而未读：`packages/agent/src/stream-fn.ts`、`packages/ai/test/context-estimate.test.ts`、`context-overflow.test.ts`、`system-message-replay.test.ts`、`packages/coding-agent/src/core/session-manager.ts`、`packages/durable/src/harness/generation.ts`、`compaction.ts`、`packages/evals/src/plan.ts`、`report.ts`。曾出现 HTTP2 framing 或 GitHub 443 连接失败，未反复无意义重试。
2. SessionManager 的投影实现正文缺失，因此 Entry 树到投影的内部算法只由固定文档、调用方和测试静态预期交叉支持，不能写成完整源码覆盖。
3. Durable 的 generation/compaction 调用链缺失，不能把 `context.ts` 的派生规则扩展成完整持久请求与压缩恢复保证。
4. `AgentSession` 只读与 Context 直接相关的四段范围，未覆盖全部扩展、UI、RPC、资源和权限逻辑。
5. 评价实现的 `plan.ts`、`report.ts` 正文缺失；配对指标来自官方 README 与测试静态预期。没有执行 eval，也没有形成实测分数。
6. 没有通用指令冲突、不可信内容隔离、敏感字段治理和外部记忆证据；role 与 details 过滤不能替代这些能力。
7. 没有真实 tokenizer、缓存、性能、摘要质量、恢复成功率或下游任务结果验证，不给量化保证。

## 范围变化与停止

没有新增来源、资料类别或研究问题。补读的 Durable context、直接测试和 evals 均属于已确认 pi-agent 来源内的 `source`、`test`、`official_document`，只用于回答原计划问题。

停止原因是：固定树与相关子树已筛查，核心低层、coding-agent、Durable 派生和评价候选已取得足以支持方案比较的证据；继续阅读同类 Provider 协议或宿主 eval 不会直接增加 Context 核心抽象信息。缺失 Blob 已记录受影响问题和继续条件，因此本案例是带明确缺口的定向选读，不声明整个来源完成覆盖。

## 汇入专题的结论

1. 将 Context 抽象为从事实与运行输入到单次模型请求的显式投影链，至少区分 raw history、运行快照、应用投影和 Provider 请求。
2. 将 system prompt 与工具声明建模为有序修订，而不是只保存最终字符串或最终工具数组；同时保留声明与执行集合的区别。
3. 把省略、替换、重排、合成、降级、截断和摘要作为可观察的投影操作，保留原始事实与派生结果的关联。
4. 把普通重试、overflow recovery、模型切换和缓存作为不同一致性分支设计，不默认重试复用完全相同的上下文。
5. 预算契约应区分 Provider usage 与字符估算，记录锚点、编辑后失效和误差未知，不以估算值作准确性承诺。
6. 投影评价分三层：确定性结构检查、人工或模型的语义质量评价、下游任务联合结果。Pi Agent 对第一层有丰富测试 oracle，对第二层和投影专用阈值证据不足，对第三层提供文档配对评价方法但不能作投影因果归因。
7. 后续综合可直接引用本案例的“端到端控制流”“状态与事实流”和“指标定义、单位、方向和汇总”，避免只摘取需求而丢失实现链。

[agent-loop]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent-loop.ts
[agent-types]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts
[agent]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts
[transcript]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/transcript.ts
[transform-messages]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/api/transform-messages.ts
[estimate]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/estimate.ts
[overflow]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/src/utils/overflow.ts
[system-prompt]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/system-prompt.ts
[messages]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/messages.ts
[prompt-templates]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/prompt-templates.ts
[prompt-templates-doc]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/prompt-templates.md
[compaction]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/compaction/compaction.ts
[compaction-utils]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/compaction/utils.ts
[agent-session]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts
[message-types-doc]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/message-types.md
[session-format-doc]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/session-format.md
[compaction-doc]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/compaction.md
[durable-context]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/context.ts
[tool-changes-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/test/transcript-tool-changes.test.ts
[thinking-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/ai/test/transform-messages-cross-model-thinking.test.ts
[serialization-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/compaction-serialization.test.ts
[context-edit-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/session-context-edit.test.ts
[retry-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/agent-session-retry.test.ts
[durable-context-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/harness-context.test.ts
[evals-readme]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/evals/README.md
[comparison-test]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/evals/test/comparison.test.ts
[audit-eval]: https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/evals/evals/documentation-audit.eval.ts
