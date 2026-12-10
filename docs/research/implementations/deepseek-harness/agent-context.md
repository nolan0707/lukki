# DeepSeek Harness：Agent Context 固定版本案例

## 基本信息

- 项目名称：DeepSeek Harness
- 仓库地址：[deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness)
- 许可证：Apache-2.0（沿用仓库登记，本次未重新展开许可证正文）
- commit SHA：`841f76d3c51966375ebed9b25512ebce4ac02079`
- 调研日期：2026-12-10
- 关联 Topic 与研究计划：[AGENT-004：Agent Context 需求调研](../../../topics/AGENT-004-CONTEXT-REQUIREMENTS/00-research-plan.md)，`revision=2`，`plan_sha256=e3932f4ab3f7332dbc371af46304736e0769998fe4691255b4ccb006933763eb`
- `source_id`：`deepseek-harness`
- 状态：已完成本案例固定版本树筛查和计划内定向阅读，保留投影质量评价、运行验证及部分测试与 Provider 实现缺口；不表示整个仓库已覆盖，也不代替 Topic 权威状态

## 研究问题与范围

本案例覆盖计划中的七个问题：Context 领域对象与职责边界、请求输入和来源、投影与信息损失、动态执行和失败一致性、使用场景、候选功能与非功能需求，以及投影效果评价。重点是原始事实怎样成为模型可见历史，再怎样成为一次 Provider 请求，而不是重复研究 Loop 控制算法、Session 存储算法或 Tools 执行框架。

允许的资料类型为 `source`、`test`、`official_document`。本次先核对固定 commit 的完整递归树，再按问题阅读直接相关源码、测试和中文官方文档。既有 Loop、Session、Tools 案例只用于定位路径；本文的覆盖范围和结论来自本次重新阅读，不能反向扩大既有案例的覆盖结论。

非目标包括完整的模型提供方（Provider）协议、智能体循环（Loop）重试算法全集、会话（Session）恢复算法全集、工具（Tools）权限产品、长期记忆产品、摘要算法选型和本项目接口设计。图片、外部引用、缓存和压缩只在其改变核心上下文章约时记录。

## 来源与永久链接

下文源码、测试和固定文档均使用以下版本的永久链接：

`https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/<path>`

本地第三方工作区的 `.git/HEAD` 也指向同一 SHA。由于该工作区是稀疏检出，落盘文件只用于直接阅读已经物化的路径；固定版本完整候选以 GitHub 官方 recursive tree API 为准，API 返回 `truncated=false`。缺失的本地文件通过同一 commit 的 Contents API 阅读，不把“本地不存在”写成“该版本不存在”。

## 资料发现与覆盖记录

- 覆盖方式：固定版本完整树筛查，加直接相关候选的定向选读。
- 固定版本目录或树清单：完整递归树；重点筛查 `docs/`、`packages/core/`、`packages/context/`、`packages/compaction/`、`packages/spill/`、`packages/llm/` 和根目录评价入口。
- 直接相关目录：`packages/core/system-prompt/`、`packages/core/agent-loop/`、`packages/core/session/`、`packages/context/`、`packages/compaction/`、`packages/spill/`、`packages/llm/llm/`、`packages/llm/token-meter/`。
- 发现限制：搜索摘要只用于定位，未作为行为证据；本地稀疏工作区不能证明完整树覆盖，也不能用来推断未物化路径的内容。
- 运行边界：未执行任何第三方测试、构建、脚本或真实模型调用；测试条目均表示静态阅读测试源码。

| 候选资料或资料类别 | 对应问题 | 处置 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `docs/subsystems/system-prompt.zh.md`、`docs/cookbook/contributing-system-messages.zh.md` | 1—5、7 | 采用 | 系统段、运行时 Context、作用域、准入、退役和重建；全文 |
| `packages/core/system-prompt/src/{index,admission,projection}.ts` | 1—5、7 | 采用 | `PromptAssembly`、来源覆盖、工具 schema、系统更新和 host-only 折叠；全文 |
| `packages/core/agent-loop/src/{agent,runtime-context}.ts` | 1—5 | 采用 | 从 pre-step 到冻结请求的端到端入口，以及运行时快照去重；`agent.ts` 阅读 Context 主流程，`runtime-context.ts` 全文 |
| `packages/core/session/src/surface.ts`、`docs/subsystems/session-projection.zh.md` | 1—5、7 | 采用但限定 | 模型可见 surface 与通用 Session projection 的区别；`surface.ts` 全文，通用投影文档定向阅读 |
| `packages/llm/llm/src/{types,call-config,index,content}.ts` | 1—5、7 | 采用但限定 | Provider 中立请求、配置冻结、文件/图片/工具更新投影；`index.ts` 只读 `prepareCall()`、`adapterStream()` 相关范围，其余全文 |
| `docs/subsystems/compaction.zh.md`、`packages/compaction/compaction/` | 1、3—5、7 | 采用 | 压缩事件、替换结果、选区坐标和恢复交界；全文 |
| `packages/compaction/compaction-basic/` | 3—5、7 | 采用 | 压力阈值、选区事务、摘要请求、溢出恢复和限制；列明源码与 README 全文 |
| `packages/compaction/compaction-tool-result-pruner/` | 3—5、7 | 采用 | 确定性工具结果修剪、字符指标和原文关联；列明源码与 README 全文 |
| `packages/compaction/compaction-image-offload/` | 3—5、7 | 采用但限定 | 图片位置的持久省略和重试交界；README、`index.ts`、`image-offload.ts`、`project-message.ts`，未展开全部投影注册细节 |
| `packages/llm/token-meter/{README.zh.md,src/types.ts}` | 3、5、7 | 采用但限定 | 输入预算、路由估算、固定启发式和 Provider 锚点；未展开全部锚点实现 |
| `docs/subsystems/spill.zh.md`、`packages/spill/spill/` | 1、3—5、7 | 采用 | 大文本外化服务、完整原文、定位符与存储边界；全文 |
| `packages/spill/spill-policy/` | 2—5、7 | 采用 | 图文共享预算、首尾保留、恢复提示和失败回退；README、`index.ts`、`retention.ts` |
| `docs/subsystems/session-reference.zh.md`、`packages/context/session-reference/` | 1—5、7 | 采用但限定 | 跨会话当前 surface 快照、不可信 JSON、字节预算和完整快照外化；阅读 `index/projection/serialization/spill` |
| `packages/context/agent-instructions/` | 2—5、7 | 采用但限定 | 工作区指令来源、顺序、去重、字节预算、变更和信任边界；README、`index.ts`、`render.ts`，未展开全部文件发现和缓存实现 |
| `packages/context/file-reference/`、`file-reference-local/` | 1—3、5 | 采用但限定 | 文件提及只提供路径和读取指引，不把候选发现当成文件正文；阅读两个 `index.ts` |
| `packages/context/time-context/src/index.ts` | 2—5 | 采用 | 时间快照的来源、刷新间隔和持久消息形式；全文 |
| `packages/context/harness-dev-context/README.zh.md` | 2、4、5 | 采用但限定 | 只作为进程相关值改走运行时 Context、保持系统提示稳定的产品实例；不展开 Web 产品 |
| `packages/context/tmux-context/` | 2、5 | 排除出核心机制证据 | 终端产品专用上下文；通用快照机制已由 SystemPrompt 和 RuntimeContext 覆盖，未阅读终端功能全集 |
| `BENCHMARK.md` | 7 | 采用为缺口证据 | 全文仅指向 Python SDK 和独立 benchmark workspace/session，没有 Context 指标、样本、基线或结果 |
| 英文 README、英文子系统文档 | 1—7 | 排除重复 | 中文页面与英文页面是同一固定版本的配对资料；本次以中文正文为证据，未核对全部翻译同步状态 |
| `locale/`、`README.i18n.yaml`、`package.json`、`tsconfig.json`、构建配置 | 1—7 | 排除 | 不直接回答 Context 行为；未执行生成、安装或构建 |
| `.agents/notes/` 历史设计与 Agent Notes | 1—7 | 排除出本案例证据 | 已采用正式文档和固定源码；历史笔记只作为文档中的链接出现，未把设计理由当成当前行为 |
| apps、Web UI、命令展示、Remote/API 产品资料 | 1—7 | 排除出核心证据 | 只在 session-reference 文档中保留一个权限暴露限制；完整 UI 和外部协议不属于本案例 |
| Provider adapter 完整实现 | 1—5 | 排除出完整协议研究 | 只阅读 LLM 边界的路由能力投影；Provider wire 字段全集和内部协议仍是缺口 |

排除表示不作为本案例的行为证据，不表示这些资料没有产品价值。没有新增来源、资料类别或研究问题，因此未触发新的范围确认。

## 术语与阅读约定

- **Session log（会话日志）**：追加式持久事实序列。它保存原始消息、系统更新、请求头、工具结果、压缩记录等，不等于模型每次看到的全部内容。
- **Surface（模型可见表层）**：从 Session log 派生的当前可见位置序列。替换会遮蔽旧位置，但不删除原始事件；surface 也不是完整的人类阅读 transcript。
- **通用 Session projection（会话折叠投影）**：由 `ProjectionDefinition` 对事件做同步 JSON fold 的宿主状态，带 `stateVersion` 和 `asOfSeq`。它与 surface 是两种投影，不能因同名而合并。
- **System prompt assembly（系统提示组装结果）**：`SystemPrompt.assemble()` 捕获的系统段、工具声明、变量和运行时 Context 提供者结果。它是请求准备材料，不是独立持久事实源。
- **Runtime context（运行时上下文）**：以 user-role 消息进入历史的当前环境快照，例如时间、目录和进程相关值。`RuntimeContextProjection` 只提出尚未提交的候选，Session 提交后才成为后续请求事实。
- **Request header（请求头快照）**：`request/header` 事件保存的模型配置、工具声明和系列信息。它与 surface 派生消息共同重建请求。
- **Request series（请求系列）**：一组沿用同一可追加历史前缀的请求。surface replacement 或显式边界会开始新系列，不等于新建 Session。
- **Inbox（待接纳输入队列）**：Loop 在步骤边界领取的用户或插件输入。进入队列不等于已经进入当前模型请求。
- **Provider-neutral request（Provider 中立请求）**：`GenerateOptions` 和 `RequestMessage` 表达的一次模型调用输入。只有 adapter 将它们翻译成具体 Provider wire 协议。
- **Adapter（Provider 适配器）**：把中立请求、模型能力和内容块转换为具体 Provider 协议的实现。不同 adapter 可以支持不同的系统提示和工具更新方式。
- **Compaction（压缩）**：可选的 surface 修复能力。摘要通过 replacement `user/message` 进入模型历史；`compaction/start/summary/end` 本身只留在日志。
- **Spill（外化）**：把完整文本保存到外部存储，并给模型定位符和检索提示。外化不是摘要，也不保证模型已经回读。
- **静态指标**：无需判断语义优劣即可从投影、日志或测试断言计算的指标。它可以证明尺寸、顺序、来源和预算，不自动证明关键事实保留。
- **下游结果指标**：任务成功率、缓存命中或继续运行等结果。它同时受模型、任务、工具和投影影响，不能直接当成投影质量的因果证明。

除明确标为“调研推断”或“候选方法”的内容外，机制描述均来自固定版本文档、源码或测试静态预期。阅读测试不等于执行测试。

## 实际阅读记录

所有路径均固定到 `841f76d3c51966375ebed9b25512ebce4ac02079`。下表的“全文”指该文件本次取得的正文全文；“定向”只覆盖列明符号或章节。

| 文件或文档 | 实际范围 | 证据类型 | 主要支持内容 |
| --- | --- | --- | --- |
| [`docs/subsystems/system-prompt.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/system-prompt.zh.md) | 全文 | 文档事实 | 系统段、Context、工具提供方、作用域和重建 |
| [`docs/cookbook/contributing-system-messages.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/cookbook/contributing-system-messages.zh.md) | 全文 | 文档事实 | 注册、更新、释放、准入和验证建议 |
| [`packages/core/system-prompt/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/system-prompt/src/index.ts) | 全文 | 源码事实 | `assemble()`、`refreshContext()`、`systemUpdates()`、工具顺序与插值 |
| [`packages/core/system-prompt/src/admission.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/system-prompt/src/admission.ts) | 全文 | 源码事实 | `assembleSystemAdmission()` 的 append/rebuild 判定 |
| [`packages/core/system-prompt/src/projection.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/system-prompt/src/projection.ts) | 全文 | 源码事实 | `SectionAdmissions` 从日志折叠已提交系统状态，仅供宿主使用 |
| [`packages/core/agent-loop/src/agent.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts) | Context 主流程 | 源码事实 | pre-step、Attempt、请求构建、冻结、工具增删和迟到输入 |
| [`packages/core/agent-loop/src/runtime-context.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/runtime-context.ts) | 全文 | 源码事实 | 运行时快照去重、替换、清空、转义和恢复 |
| [`packages/core/session/src/surface.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/surface.ts) | 全文 | 源码事实 | surface 投影、replacement、`sourceEventSeqs`、`contentGeneration` |
| [`docs/subsystems/session-projection.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/session-projection.zh.md) | 定向：定义、snapshot、checkpoint、注册表 | 文档事实 | 通用 JSON fold 与 surface 的区别 |
| [`packages/llm/llm/src/types.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm/src/types.ts) | 全文 | 源码事实 | `GenerateOptions`、内容块、模型能力和工具 schema |
| [`packages/llm/llm/src/call-config.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm/src/call-config.ts) | 全文 | 源码事实 | 请求配置与 adapter 默认值冻结 |
| [`packages/llm/llm/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm/src/index.ts) | 定向：`prepareCall()`、`adapterStream()` 及 dispatch 边界 | 源码事实 | `PreparedLlmCall`、单次 dispatch 和最终投影顺序 |
| [`packages/llm/llm/src/content.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm/src/content.ts) | 全文 | 源码事实 | 文件句柄、图片占位和 `projectToolUpdates()` |
| [`docs/subsystems/compaction.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/compaction.zh.md) | 全文 | 文档事实 | 压缩日志、可见摘要、触发和选区 |
| [`packages/compaction/compaction/src/types.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction/src/types.ts)、[`src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction/src/index.ts) | 全文 | 源码事实 | `CompactionResult`、shadowed range 和能力边界 |
| [`packages/compaction/compaction-basic/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-basic/src/index.ts) | 全文 | 源码事实 | 压力、手动、溢出恢复、模型切换失败和重试门槛 |
| [`packages/compaction/compaction-basic/src/config.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-basic/src/config.ts)、[`src/types.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-basic/src/types.ts) | 全文 | 源码事实 | 默认阈值、保留、预算、路由覆盖和配置失败 |
| [`packages/compaction/compaction-basic/src/region.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-basic/src/region.ts) | 全文 | 源码事实 | 选区稳定性、事务、提交和缩减检查 |
| [`packages/compaction/compaction-basic/src/summarizer.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-basic/src/summarizer.ts) | 全文 | 源码事实 | 摘要回放、排除内容、原始输出和失败条件 |
| [`packages/compaction/compaction-basic/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-basic/README.zh.md) | 全文 | 文档事实 | 完整请求不保证缩小、缓存失效、调用成本和策略限制 |
| [`packages/compaction/compaction-tool-result-pruner/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-tool-result-pruner/src/index.ts)、[`src/types.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-tool-result-pruner/src/types.ts) | 全文 | 源码事实 | code point 修剪、原文保留、统计和部分进展 |
| [`packages/compaction/compaction-tool-result-pruner/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-tool-result-pruner/README.zh.md) | 全文 | 文档事实 | 修剪预算、模型可见结果和已知限制 |
| [`packages/compaction/compaction-image-offload/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-image-offload/src/index.ts)、[`src/image-offload.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-image-offload/src/image-offload.ts)、[`src/project-message.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-image-offload/src/project-message.ts) | 全文 | 源码事实 | 最旧图片选择和永久标记 |
| [`packages/compaction/compaction-image-offload/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/compaction/compaction-image-offload/README.zh.md) | 全文 | 文档事实 | 图片省略重试、token 和缓存边界 |
| [`packages/llm/token-meter/src/types.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/token-meter/src/types.ts) | 全文 | 源码事实 | `TokenMeasurement` 和逐节点两种计量 |
| [`packages/llm/token-meter/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/token-meter/README.zh.md) | 全文 | 文档事实 | 计量锚点、估算限制和 O(surface) 成本 |
| [`packages/spill/spill/src/types.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/spill/spill/src/types.ts)、[`src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/spill/spill/src/index.ts) | 全文 | 源码事实 | 完整文本保存、定位符、精确字节数和存储失败 |
| [`docs/subsystems/spill.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/spill.zh.md) | 全文 | 文档事实 | Spill 能力边界、后端约定和清理限制 |
| [`packages/spill/spill-policy/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/spill/spill-policy/src/index.ts)、[`src/retention.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/spill/spill-policy/src/retention.ts) | 全文 | 源码事实 | 图文预算、保留与省略统计和原样回退 |
| [`packages/spill/spill-policy/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/spill/spill-policy/README.zh.md) | 全文 | 文档事实 | 恢复提示、模型可见结果和故障行为 |
| [`packages/context/session-reference/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/session-reference/src/index.ts) | 全文 | 源码事实 | 引用准入、来源坐标、取消和预算 |
| [`docs/subsystems/session-reference.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/session-reference.zh.md) | 全文 | 文档事实 | 准备后的消息、稳定错误和 LiveShare 暴露限制 |
| [`packages/context/session-reference/src/projection.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/session-reference/src/projection.ts)、[`src/serialization.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/session-reference/src/serialization.ts)、[`src/spill.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/session-reference/src/spill.ts) | 全文 | 源码事实 | 当前会话投影、保留统计、标签安全和完整快照外化 |
| [`packages/context/agent-instructions/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/agent-instructions/src/index.ts)、[`src/render.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/agent-instructions/src/render.ts) | 全文 | 源码事实 | 指令链顺序、digest 去重、UTF-8 预算和 touch 刷新 |
| [`packages/context/agent-instructions/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/agent-instructions/README.zh.md) | 全文 | 文档事实 | 指令加载、模型可见结果和 symlink 风险 |
| [`packages/context/file-reference/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/file-reference/src/index.ts)、[`packages/context/file-reference-local/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/file-reference-local/src/index.ts) | 全文 | 源码事实 | 路径候选、文件读取提示和系统段注册 |
| [`packages/context/time-context/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/time-context/src/index.ts) | 全文 | 源码事实 | 时间采样、刷新间隔、来源和持久注入 |
| [`packages/context/harness-dev-context/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/context/harness-dev-context/README.zh.md) | 全文 | 文档事实 | 进程值与稳定系统提示分离的实例 |
| [`BENCHMARK.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/BENCHMARK.md) | 全文 | 文档事实 | 只提供独立 benchmark 入口，未提供 Context 评价资料 |
| [`packages/core/agent-loop/tests/request-freeze.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/request-freeze.spec.ts) | 全文 | 源码事实 | 请求深冻结、恢复身份、配置冻结和 live signal |
| [`packages/core/agent-loop/tests/runtime-context.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/runtime-context.spec.ts) | 全文 | 源码事实 | 快照去重、压缩后替换、清空和标签转义 |
| [`packages/core/agent-loop/tests/tool-updates.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/tool-updates.spec.ts) | 全文 | 源码事实 | 工具声明捕获、增删历史、重试一致性和执行错配拒绝 |
| [`packages/core/agent-loop/tests/tool-order.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/tool-order.spec.ts) | 全文 | 源码事实 | 注册顺序不进入请求、规范工具顺序和非法配置失败 |
| [`packages/core/agent-loop/tests/request-reconstruction.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/request-reconstruction.spec.ts) | 定向：89—181、499—635、684—910 行附近测试 | 源码事实 | 前缀扩展、压缩重试、迟到输入、日志重建和不可变请求 |
| [`packages/core/agent-loop/tests/system-prompt-admission.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/system-prompt-admission.spec.ts) | 定向：120—380、430—686 行附近测试 | 源码事实 | 系统更新、退役、压缩、恢复、取消和模型选择一致性 |
| [`packages/core/agent-loop/tests/request-cache.e2e.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/request-cache.e2e.ts) | 全文 | 源码事实 | 真实 API 缓存测试设计、`cacheReadTokens` 阈值和最终值检查 |

## 运行验证

未运行 DeepSeek Harness 的构建、测试、脚本、安装、网络服务或真实模型，未产生 API 费用，也未安装额外工具。`request-cache.e2e.ts` 在没有 `DEEPSEEK_API_KEY` 时静态声明跳过，本次没有读取或使用密钥，因此不能报告其中的缓存命中或最终回答已经通过。

本地受控 Hook 不接受 `git -C` 和复合 Git 命令，本次没有用其他方式绕过，也未能独立复核第三方工作区是否洁净。固定版本判断来自本地 `.git/HEAD` 与官方固定 SHA 树、正文 API 的一致，而不是一次工作区状态检查。

## 技术方案系统分析

### 实现定位与分层

这个实现没有把所有工作塞进一个名为 Context 的模块。实际职责分为六层：

1. **事实层**：Session log 持有已提交事件；文件、附件和 spill 存储持有各自原始资料。
2. **可见历史层**：Session surface 选择当前模型可见的事件位置，并处理 replacement、来源 seq 和 generation。
3. **步骤组装层**：Loop 在 pre-step 固定模型选择和 `ToolStep`，SystemPrompt 捕获系统段、工具声明、变量和运行时 Context。
4. **请求快照层**：`request/header`、surface 派生消息和 `toolHistory` 合成 `GenerateOptions`，随后深冻结。
5. **路由投影层**：`PreparedLlmCall` 绑定 adapter、模型能力和配置，在 dispatch 前转换文件、图片和工具更新。
6. **可选修复层**：compaction、工具结果 pruner、spill-policy 和 image-offload 修改可见投影或结果，不取代 Loop 或 Session。

调研推断：这套边界说明“Context”至少同时包含组装输入、可见历史投影和路由请求投影三种对象。只用 `messages` 一个概念覆盖它们，会丢失来源、修订、恢复和 Provider 能力差异。

### 端到端上下文组装与转换流

1. Loop 领取 Inbox 输入，固定本步模型选择，并调用 `ToolStep.capture()` 捕获可声明、可执行的工具集合。
2. `systemPrompt.assemble()` 渲染有效系统段，处理作用域覆盖、顺序、变量插值和工具 schema；被拒绝的步骤可以产生组装结果，但不会提交它的系统事实。
3. `agent/pre-step` 监听器补充工作区指令、会话引用和时间等输入。Loop 再加入当前 runtime context。
4. 每个 Attempt 先准备路由和配置，再调用 `refreshContext()`。普通重试不重新运行 sections、tools、变量 provider 或 waterfall；只有运行时快照按已捕获贡献者刷新。
5. 首次 Attempt 提交必要的系统更新和本步用户输入；重试不重复接纳同一输入。工具增删以 developer message 记录，路由和工具配置以 `request/header` 记录。
6. `session.deriveMessages()` 从当前 surface 派生消息，结合最新请求头、工具历史和当前工具声明形成请求。`request/context` 记录模型容量，模型切换还可加入提示消息。
7. 请求深冻结后进入 LLM。`PreparedLlmCall` 固定 adapter registration、模型能力和配置，且只能 dispatch 一次。
8. LLM dispatch 边界依次把文件引用转成文本句柄、为文本模型转换图片、按路由能力投影工具增删，并清理不属于当前 adapter 的历史 replayState；具体 adapter 再把已记录的图片省略渲染为占位文本，之后才进入 Provider wire 协议。
9. 工具结果进入后续 Session 事实；`additionalContexts` 进入 next-step inbox，不回写已经发出的请求。新输入、工具变化和模型选择通常从下一步或下一请求边界生效。

这条链由 [`agent.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts)、[`surface.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/surface.ts)、[`llm/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm/src/index.ts) 和 [`content.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/llm/llm/src/content.ts) 共同支持。

### 状态与事实所有权

| 对象 | 权威持有者 | 投影或记录方式 | 不能误写成 |
| --- | --- | --- | --- |
| 原始对话、工具结果、系统更新 | Session append-only log | 事件带 seq、source、surfaceOp | 当前模型看到的完整内容 |
| 当前模型可见消息 | Session surface | 位置序列、replacement、`sourceEventSeqs` | 独立可修改的第二份历史 |
| 已提交系统段 | Session log；`SectionAdmissions` 只做供宿主持有的折叠 | append 或 replacement/rebuild | 当前进程注册表本身 |
| 当前运行时环境 | 各 Context producer 提供当前值；Session 保存已接纳快照 | named sections 比较后生成 user-role 候选 | 会 retroactively 改写旧请求的全局变量 |
| 工具声明 | Tools 当前注册与 `ToolStep` 捕获；请求头和 developer 事件保存历史 | 当前 schemas 加 `toolHistory` | 声明可见等于执行仍可用 |
| 请求配置和模型能力 | Loop/LLM 准备边界 | 冻结配置、`PreparedLlmCall` | 异步准备期间仍可漂移的全局配置 |
| 压缩摘要 | Session log 保存原始输出和记录；surface 保存安全摘要 replacement | `compaction/*` 加 `sourceEventSeqs` | 完整原始历史或无损摘要 |
| 外化原文 | SpillStore、附件或文件后端 | 模型看到定位符、预览和检索提示 | 模型已读取全部原文 |
| 跨会话引用 | 源 Session 的当前 surface 快照；目标 Session 保存带来源 Context | `capturedFormatVersion` 记录源格式 generation，`capturedThroughSeq` 保留该 generation 中的坐标 | 目标 Session 自己的 seq 或实时同步视图 |

### 关键策略及归属

- **SystemPrompt**：负责来源名称、作用域覆盖、稳定排序、插值、工具 schema 净化、替换提示、退役提示和压缩后重建。
- **Loop**：负责何时组装、何时接纳、何时冻结、普通重试复用什么，以及迟到输入从哪个边界生效。
- **Session**：负责事实持久化、surface 投影、replacement 校验、来源 seq 和请求可从日志重建的基础。
- **Tools**：负责步骤声明捕获和执行身份校验；注册在模型响应期间被移除或替换时，旧调用不会静默落到新实现。
- **LLM/adapter**：负责模型能力相关的文件、图片和工具更新转换，不把某个 Provider 的消息类型变成核心历史格式。
- **Compaction 策略**：负责压力阈值、选区、摘要、溢出恢复和部分进展；这些不是 Loop 主干的必带算法。
- **Context producers**：负责工作区指令、时间、文件提及和外部会话快照的特定领域规则。
- **Spill 与 pruner**：分别负责可恢复外化和确定性尺寸修剪，两者都不判断中间内容的语义重要性。

## 对研究问题的回答

### 问题一：领域对象和能力边界

至少需要区分五类对象：持久事实、当前 surface、步骤组装结果、Provider 中立请求和 Provider wire 输入。它们的生命周期和所有者不同。`PromptAssembly` 可以被拒绝步骤丢弃；surface replacement 可以保留原事件但改变后续模型历史；冻结请求不会被之后的新事实改写；adapter 投影可以因路由能力而不同。Loop 请求不使用一次性 `system` 字段，系统提示词位于派生消息序列中。

`context` 在该仓库中也不是单一术语：`PromptContext` 是系统组装时的运行时上下文贡献；`AssembleContext` 是组装输入；`request/context` 是模型容量记录；通用 Session projection 是宿主状态折叠；surface 才是当前模型历史位置。`history`、`transcript`、`state` 和 `memory` 不能按名字直接互换。

Loop 决定调用时机和 Attempt，Session 决定事实和可见历史，Tools 决定声明与执行身份，Model/adapter 决定最终协议转换，Runtime/宿主提供当前环境值。可选 compaction 和 spill 修改或外化上下文，但不拥有 Loop。

### 问题二：请求输入、来源和优先级

| 输入 | 进入条件和顺序 | 来源、去重与信任边界 |
| --- | --- | --- |
| 系统与开发者指令 | `PromptSection` 按 `order` 升序，同序按名称 code-unit 排序；完整段可抑制普通 waterfall | 同名由最近作用域覆盖，同作用域最后注册生效；文本变化发替换提示，注册消失发退役提示 |
| 当前用户输入和运行中输入 | Inbox 在 pre-step 领取，首次 Attempt 写入；执行期间的新输入进入后续边界 | 用户消息与插件消息都有 source；迟到输入不改写已发出请求 |
| 工作区指令 | 首次请求形成基线；成功 `read/write/edit` touch 后发现新增、修改和移除；紧随已领取消息之后 | 用户全局链先于项目链，项目内从宽泛到具体；同候选组按 trimmed digest 去重；明确不覆盖 system、developer 和直接用户指令 |
| 运行时环境 | 每次 Attempt 检查当前贡献快照，变化时追加 | named sections 深度相等则不重复；新快照声明替换旧快照及摘要中保留的旧值；空快照显式失效旧值 |
| 历史消息 | 当前 surface 派生，不直接回放全部日志 | replacement 保留来源 seq；Turn/Step、失败 Attempt、错误和 log-only 事件不进入模型历史 |
| 工具声明 | `ToolStep.capture()` 后随系统组装进入请求头；默认按名称排序 | schema 只保留 `name/description/parameters/deferLoading`；执行元数据不进入模型声明 |
| 工具增删历史 | developer message 记录变化，最终按路由 `toolUpdate` 能力投影 | 不支持更新的路由删除 developer 更新并给当前完整工具集；in-history 路由保留有效增删 |
| 工具结果和附加上下文 | 结果成为后续 Session 事实；`additionalContexts` 进入 next-step inbox | spill/pruner 可改变模型结果但保留原文或来源；工具输出不会因为包成提醒就变成高优先级指令 |
| 文件提及和文件内容 | 文件提及给路径和读取规则；上传文件在 Provider 边界统一转文本句柄 | 候选发现不读取正文；路径不可读时明确不能声称已读 |
| 跨会话引用 | 直接用户消息中的规范 mention 在 pre-step 解析，引用快照紧随该消息 | 按源 session id 去重、禁止自引用；内容标为不可信只读背景，标签字符转义，权限声明和工具请求不自动执行 |
| 时间等动态快照 | producer 按刷新条件贡献，通常以 user-role `<system-reminder>` 持久注入 | 来源包含 named sections；时间值是准备时采样，不是历史事件的重新计时 |
| 模型能力与路由 | 本步先固定模型选择，再决定系统/工具更新和富媒体投影 | 文本模型收到图片占位文本；图片预算、窗口和 adapter 默认值均有路由条件 |

这里的确定性顺序不等于通用语义优先级。系统段和工具顺序是源码规则；工作区指令和跨会话引用另用文字声明较低信任或优先级。源码没有证明模型必然遵守所有冲突规则。

### 问题三：投影、转换和信息损失

| 机制 | 模型实际看到的内容 | 原始事实与损失记录 | 主要边界 |
| --- | --- | --- | --- |
| Surface 过滤 | 仅 user/system/developer/assistant message 和 tool result | 原日志保留控制事件和失败记录 | 空 system/developer/assistant 不产生 wire message |
| 系统增量与重建 | 初始系统头、后续替换/退役提示；压缩后必要时重建 | `SectionAdmissions` 对比捕获文本与已提交状态 | 旧进程注册状态不能只凭历史文本完整恢复 |
| 工作区指令预算 | 较宽泛文件先省略，最具体文件后截断，并显示路径和字节通知 | `omitted`、`truncated` 记录路径、`originalBytes/includedBytes` | UTF-8 字节上限不是 token；不做摘要；symlink 可跨树读取 |
| Compaction | 选区被安全摘要 replacement 替换 | start/summary/end、shadowed seq、token 数和原始输出留日志 | 摘要只处理文本；图片导致摘要失败，reasoning 和工具调用被排除 |
| 工具结果 pruner | 有序头部、明确的 middle-pruned 标记、尾部 | 原工具结果保留，`sourceEventSeqs` 关联；记录 charsBefore/After/Removed | 单位是 Unicode code point；非文本块计零；不判断中间语义 |
| Spill policy | 图文首尾预览、省略字节/图片数和完整结果定位符 | 完整格式化文本保存；`SpillRef.bytes` 是精确 UTF-8 字节数 | 保存或计量失败保留原结果；定位符可因保留期清理失效；`hasSpillNotice` 的文本识别不认证来源 |
| 跨会话引用保留 | 先丢弃较旧非 checkpoint 消息，再对最长消息做首尾截断 | `originalMessages/retainedMessages/omittedMessages/omittedBytes/truncated`；完整投影可外化 | 只取直接 user/assistant 文本和压缩 checkpoint，排除工具、reasoning、系统与注入 Context |
| 文件转换 | 文件名、字节数、digest、只读路径和按需读取说明 | 原附件引用仍在领域消息中 | Provider 永不原生收到 file block；不可读时只说明限制 |
| 文本模型图片转换 | 稳定的“模型只接受文本”占位和附件 digest | 原图片引用仍保留 | 视觉信息不进入该路由 |
| 图片 offload | 被选图片位置永久变为只读路径占位 | `image/offload` 记录消息 seq 和深度优先图片序号 | 每次先由路由失败触发；更大预算不会自动恢复旧位置 |
| 工具更新投影 | 依路由保留增删块、重建声明或给完整当前工具集 | Session 保存原始更新历史 | 历史不完整时回退当前 schemas；不会捏造缺失定义 |

压缩默认值为 `thresholdRatio=0.8`、`headroomTokens=65536`、`retainRatio=0.16`、`maxTokens=headroomTokens`、`compactionRetries=1`、`maxOverflowRetries=1`。压力阈值为：

`floor(min(W × thresholdRatio, W − O − headroomTokens))`

其中 `W` 是模型窗口，`O` 是输出预留。它们是本项目策略选择，README 没有给出基于语料的理想比例。选区保留近期尾部，不拆工具调用/结果对，也不包含初始系统头。`shadowedRange` 是 surface 位置边界，不是数值 seq 区间，因此 replacement 后 start 可能大于 end。摘要请求回放系统头、选中消息和工具声明，最后追加压缩指令，以尽量复用前缀；`max-tokens` 被视为不完整摘要并失败。摘要提交要求摘要路由估算严格小于被替换范围，但这个比较不包括之后的系统头重建，所以不能推出完整下一请求必然更小。

### 问题四：动态执行和失败一致性

**请求冻结与重试。** 普通重试复用本步已捕获模型选择、工具声明和系统组装，不重复 pre-step 准入。配置和 adapter 默认值在异步准备前冻结；dispatch 前还检查配置未变。请求深冻结使 listener 的原地修改显式失败，`signal` 保持 live 以传递取消。测试静态预期还检查从日志重建的消息和请求头与实际请求相等。

**运行时变化。** `refreshContext()` 只刷新运行时 Context，不重新运行系统 sections 或工具提供方。请求 waterfall 期间注入的消息进入下一请求；工具响应期间发生的注册移除或替换不会让旧调用静默执行新实现；模型选择 pending change 从下一步生效。

**压缩和溢出。** 只有 Provider 规范化为 `CONTEXT_WINDOW_EXCEEDED` 的错误进入该恢复路径。只有 surface replacement generation 前进才允许重试，防止反复发送同一溢出请求。自动压缩要求整个 surface 在异步摘要期间不变；手动压缩只要求选区稳定。取消优先，已提交的修剪或图片省略不会因后续失败而回滚。

**系统重建。** 压缩移除系统头、遇到压缩摘要或旧格式无 `source.sections` 时，需要 rebuild。重试若没有 rebuild，就不重复追加系统输入。恢复测试静态预期覆盖空尾部清理和系统头替换，但本文没有执行这些测试。

**模型切换。** 普通步前压缩失败通常警告并继续；模型切换前压缩失败抛 `MODEL_SWITCH_COMPACTION_FAILED`，保留旧请求头并恢复已领取输入。路由变化会影响系统更新、工具更新、图片和缓存前缀，不能只换模型 ID。

**外部引用和存储。** 会话引用在读取、预算或外化期间响应取消；存储完成后若已取消，也不发布 Context。spill-policy 保存失败则保留原内联结果；如果定位提示本身超过极小预算，可能留下未被引用的外化文件，同时原结果仍内联。

**组装和转换失败。** 多个 `complete` 系统段、非法自定义工具顺序、未知工具名，以及格式错误、未知或未定义的插值变量都会使组装失败；非法预算和容量配置按各自策略失败关闭。图片 offload 是持久 surface 修复，不消耗 Provider 重试预算；没有可省略位置时继续委派其他恢复或普通错误处理。

**缓存。** 仅追加的消息保留已有前缀；surface replacement、图片省略和系统头重建会从首个变化位置破坏缓存复用。测试中存在真实 API `cacheReadTokens > 0` 的设计，但本次没有运行，不能报告命中率或性能收益。

### 问题五：使用场景和失效模式

| 场景 | 该实现的条件机制 | 主要失效与后果 |
| --- | --- | --- |
| 一次性与持续会话 | 系统段和运行时快照都落入持久历史；恢复可从日志重建请求 | 把当前进程值误当历史会重写旧提示；把摘要当完整历史会丢失事实 |
| 短历史与长历史 | TokenMeter、压力阈值、保留尾部、摘要和 pruner | 关键目标或待办被摘要遗漏；过大不可分单元、系统/工具/envelope 溢出不能靠 surface compaction 修复 |
| 少量与大量工具 | 规范工具顺序、步骤声明快照、增删历史和路由投影 | 声明占用窗口；工具变化与执行身份错配；不完整历史无法重建增删 |
| 文本与富媒体 | 文件句柄、文本模型占位、图文 spill、图片 offload | 视觉信息丢失、路径不可读、临时小预算造成永久图片省略 |
| 有人监督与无人值守 | 显式替换/退役/省略通知、错误事件和可恢复路径 | 无人值守时陈旧快照、未回读外化内容和部分压缩进展更难被人工发现 |
| 单模型与模型切换 | 本步固定路由、容量记录、切换提示、路由能力投影 | 缓存失效、窗口或图片能力变化、旧请求头被误改 |
| 单进程与恢复 | surface、请求头、来源 seq、通用 projection checkpoint | 当前注册表和未提交状态不随日志自动恢复；外部 spill/附件生命周期独立 |
| 大型输出与外部资料 | pruner、spill、引用预算和完整快照外化 | 预览遗漏关键中段；恢复提示过长；存储失败或清理使引用不可用 |
| 不可信工作区与跨会话内容 | 低优先级说明、tag-safe JSON、闭合标签转义 | 工作区 symlink 可读取树外内容；LiveShare 候选和 prepare 暴露源会话元数据及快照，不能当成授权边界 |

### 问题六：功能和非功能需求证据

以下是供 Topic 综合的候选方向，不是本项目已确认需求：

**功能方向**

- 区分并关联持久事实、当前可见历史、步骤组装结果和路由请求，不能把任一投影当成完整事实源。
- 为系统指令、运行时快照、工作区指令、当前输入、工具声明与结果、文件和外部引用记录来源及进入边界。
- 对替换、退役、省略、截断、摘要、外化和媒体转换给出可观察记录，并保留可用的来源 seq、路径或原文关联。
- 在步骤开始时固定模型、工具和系统组装；普通重试避免重复准入，新事实从明确边界生效。
- 根据路由能力转换文件、图片和工具更新；无法安全转换时失败、回退或显式省略，而不是静默改变执行身份。
- 支持从日志和已记录配置重建请求，区分追加、替换和新 request series。
- 为长历史、大输出和外部引用提供预算及失败状态；压缩不能承诺修复所有溢出。
- 对不可信引用和生产者文本保持包装边界，不把定位提示或文本样式当成来源认证。

**非功能方向**

- **确定性**：相同输入和配置产生稳定系统段、工具顺序、修剪和占位文本。
- **可解释性**：能回答某段内容从哪个事件、文件、快照或工具声明进入，以及哪些内容被省略。
- **一致性**：已发出请求不被新事实原地改写；取消、重试、模型切换和压缩有明确生效点。
- **预算可观察**：同时保留字节、code point、估算 token、Provider token、消息数和图片数的单位差异。
- **容量与成本透明**：记录 O(surface) 计量、额外摘要调用、外化存储和缓存失效等代价，不把静态复杂度当成实测性能。
- **恢复与兼容**：格式 generation、来源 seq、请求头和 surface replacement 支持恢复；未提交的进程状态不假装可恢复。
- **信任与隐私**：外部快照和文件引用不自动获得指令权限，宿主授权和敏感字段策略不能被提示词包装替代。
- **可测试性**：静态测试可检查顺序、来源、冻结、回退和损失记录；语义质量与下游效果需另一层评价。

### 问题七：投影效果评价、指标和评价方法

#### 评价对象与基线

本仓库可观察的对象至少有：原始日志与当前 surface 的差异、组装前后系统段和工具声明、冻结 `GenerateOptions`、adapter 投影后的消息、外化预览与完整原文、压缩选区与摘要、Provider 报告的 usage。不同对象不能使用同一个“上下文大小”数值混比。

静态比较应采用同一输入事实、同一路由和同一策略版本的投影前后对：完整工作区指令对预算渲染、完整工具结果对 pruned/spilled 结果、源 Session 当前 surface 对引用预览、shadowed range 对摘要、未转换领域消息对路由消息。缓存评价还需要按请求序列比较前缀。上述是可从实现确定的评价对象；本来源没有提供一套完整评价样本集。

#### 静态可检查指标

| 指标 | 定义、单位和方向 | 基线、阈值或比较 | 能说明什么，不能说明什么 |
| --- | --- | --- | --- |
| 来源与顺序保真 | 检查 source、`order`、消息序列、工具顺序、`sourceEventSeqs`、shadowed seq；布尔或逐项差异，错误越少越好 | 对固定 fixture 比较投影前后和恢复后结果 | 可证明结构保持，不能证明模型理解了来源或优先级 |
| 去重与重复准入 | 相同 named sections、digest、session id 或系统文本是否重复；重复条数，越少越好 | 未变化输入应无新增；变化输入应恰好产生预期更新 | 可发现冗余和重复事实，不能判断两份不同文本是否语义重复 |
| 工作区指令省略与截断 | 省略路径数；`originalBytes/includedBytes`，UTF-8 字节；保留比例越高通常损失越少 | 基线为完整指令链，预算为每链 `maxBytes` | 可检查预算和具体路径，不能证明留下的指令更重要 |
| 引用保留统计 | `originalMessages`、`retainedMessages`、`omittedMessages`、`omittedBytes`、`truncated`、`compacted`；条数和 UTF-8 字节 | 基线为源 Session 的当前 surface 投影，不是完整原始日志 | 可公开预览损失和外化条件，不能证明被保留消息覆盖关键事实 |
| Pruner 字符统计 | `charsBefore/charsAfter/charsRemoved`，Unicode code point；删除越少通常保留越多 | 基线为原工具结果；默认阈值 8192、头 4096、尾 1024 | 可确定尺寸和位置策略，不能评价中段语义价值；非文本块计零 |
| Spill 省略与存储 | `omittedBytes`、`omittedImages`、`SpillRef.bytes`；UTF-8 字节和整张图片数 | 基线为完整格式化结果；成功替换不超过 `maxInlineTokens` 的估算 | 可检查预算与可恢复句柄，不能证明模型会回读或理解原文 |
| TokenMeasurement | `logRevision`、`baseline`、`surfaceDeltaTokens`、`totalTokens`、`surfaceTokens` 和逐节点 `tokens/heuristicTokens`；token | 同一路由比较投影前后；Provider 锚点只在规范 envelope 一致时复用 | 可支持输入预算；固定启发式会低估 CJK 和 JSON Schema，近似 `contextBreakdown` 不是计费值，也不等于 `projectedTokens` |
| 压缩选区缩减 | `shadowedTokenCount` 与摘要 framing 后的路由估算 token；越小越短 | 提交要求摘要严格小于 shadowed range | 只证明选区缩短，不证明完整下一请求更小或摘要语义合格 |
| 请求稳定性 | 冻结检查、追加前缀检查、日志重建结构相等、重试消息相等；布尔通过/失败 | 同一步普通重试、下一追加请求、恢复后重建分别比较 | 可检查一致性和可复现结构，不能证明 Provider wire 或语义效果 |
| 缓存复用 | Provider `cacheReadTokens`，token；大于零表示报告了缓存读取 | 测试设计以第一请求为无命中起点，后续要求 `>0` | 只说明前缀处理复用，不说明内容更少、质量更高或延迟必然下降；本次未执行 |
| 成本观测量 | TokenMeter 每次 O(surface)；摘要调用次数、外化字节、图片转换和缓存失效位置 | 比较策略时记录额外调用和修改位置 | 可形成成本候选维度；源码复杂度不是实测延迟，当前没有运行数据 |

这些指标应保留各自单位、路由、计量来源和适用范围。不能将 code point、UTF-8 字节、固定启发式 token、路由估算 token 和 Provider usage 直接相加，也不能把 token 减少解释成关键事实保留。

#### 人工或模型评价

目前只发现摘要提示词要求保留目标、技术概念、文件、错误、待办、当前工作、下一步和关键上下文，以及外部引用的不可信说明。这些是生成要求，不是评价结果。已读资料没有提供人工标注、评分 rubric、模型 judge、关键事实样本集、语义保留阈值或评价报告，不能据此声称“无损”“关键事实保留率达到某值”或“摘要质量更好”。

候选方法（调研推断，不是来源已有评价规程）：先为每个 fixture 列出不可省略的事实、指令、来源和顺序关系，再由盲评人员或独立模型逐项判断保留、遗漏、错误替换和重复。关键事实保留率可定义为“保留的必需项数/必需项总数”，方向为越高越好；同时单列关键指令违背数和严重遗漏数，不能用平均分抵消。应按长历史、工具结果、富媒体、恢复、模型切换和不可信引用分组，报告每组样本、评分规则和分歧。来源没有给出阈值，任何通过线都需另行确认，不能从默认压缩比例反推。

#### 下游任务结果

`request-cache.e2e.ts` 设计了真实 Provider 缓存读取和最终固定工具值检查，但它主要用于验证缓存前缀，且本次未执行。`BENCHMARK.md` 只指向独立 benchmark 入口。已读资料没有提供受控投影对照、任务样本、成功率、重复运行、波动、分组汇总或投影因果分析。继续越过原溢出位置、测试中的最终文本或一次成功恢复，都不能直接证明投影质量。

候选方法（调研推断）：在同一模型、工具、任务和随机条件下，只改变投影策略，设置未压缩或另一明确策略为基线，按场景重复运行并分别报告任务成功率、严重事实错误、输入 token、缓存 token、延迟和费用。保留每次运行结果，报告样本数和波动区间，不只挑单次最好结果。只有控制其他变量时，才可讨论投影对结果的因果影响；否则只报告相关性。任务成功率不能替代关键事实检查，缓存命中也不能替代任务成功。

#### 指标冲突与评价结论

本实现直接呈现了几组冲突：更小输入可能丢失关键中段；保留旧前缀有利缓存，却可能保留陈旧运行时值；外化减少内联预算，但增加回读和存储依赖；永久图片省略帮助当前请求恢复，却可能影响之后更大预算的路由。因而候选评价顺序应是先检查关键事实、指令和信任边界是否越过不可接受损失，再检查硬预算，最后比较 token、缓存、调用和存储成本，而不是合成单一总分。这一顺序是调研推断，来源没有提供统一权重或总分公式。

本来源足以支持静态指标和部分测试设计，不能支持人工/模型质量结论或下游任务效果结论。问题七保留明确证据缺口。

## 推断与假设

- **调研推断**：本项目可以把 Context 输出建模为“可追踪的请求投影”，而不是直接复制 DeepSeek Harness 的 Loop/Session 结构。需要保留的是事实、surface、组装和路由投影之间的区别，不是其具体类名。
- **调研推断**：指标应先按静态结构、语义判断和下游结果分层，再按场景比较；不能用 token 缩减或缓存命中替代质量评价。
- **调研推断**：外部引用和 spill 的“可恢复”只表示存在定位符和检索路径，不等于在当前执行环境一定可读，也不等于模型已经读取。
- **未验证假设**：没有运行证据来验证默认阈值、真实 token 估算偏差、缓存收益、摘要质量、恢复成功率、性能或容量。
- **设计边界**：上述机制不预设本项目采用 Cordis 插件、append-only JSON 事件、某种压缩算法或某种 Provider 协议。

## 失败、差异与限制

1. 本次没有运行任何测试或真实模型，所有测试结论都是静态预期；真实缓存 e2e 没有结果。
2. 固定树筛查完整，但正文是定向选读，不能声明整个仓库或所有 Context 产品包已经覆盖。SystemPrompt、compaction、pruner、spill 和各 Context producer 的包内测试未系统补读；已读 Loop 测试不能代替这些包的全部静态预期。
3. 后续尝试补读终端 Context 说明和测试树时，GitHub 匿名 API 返回 403 且 `x-ratelimit-remaining: 0`，raw 入口也发生连接重置。没有通过其他主机镜像替代固定官方证据；后续补读需要额度恢复或另一可核对的固定版本读取方式。
4. `llm/src/index.ts` 只读请求准备和 dispatch 范围，Provider adapter wire 协议、完整图片定价和 replayState 细节未展开。
5. TokenMeter 只读类型和官方说明，Provider 用量锚点实现未逐行核对；估算准确性没有实测。
6. Compaction 默认比例没有基于语料的理想值证据；摘要请求本身过大、图片输入、不可分单元和 envelope 溢出均有边界。
7. 摘要原始输出虽留在日志，模型只看到摘要 replacement；不能把日志可审计误写成模型仍可访问全部细节。
8. 工作区指令跟随 symlink，不可信仓库可能引入树外内容；需要文件系统策略或 OS 沙箱，提示词优先级不是访问控制。
9. Session reference 文档明确记录 LiveShare 暴露：候选列表和 prepare 不按调用者身份缩小源 Session 范围。这是限制，不是授权许可。
10. Spill 定位符可能因保留期清理失效，附件持久化又独立于 spill 文件清理；恢复能力依赖部署生命周期。
11. 本地工作区洁净状态未能通过受控 Git 命令独立复核；版本核对依赖 HEAD 和官方固定 SHA 内容。
12. 已读资料没有给出通用敏感字段脱敏、授权或跨源访问策略；标签转义和不可信提示只保护包装与指令边界，不能替代数据访问控制。

## 范围变化与停止

没有新增来源、资料类别或研究问题。已确认资料类型内的新路径均先登记在候选表，再补读直接正文。停止条件是固定树筛查完成、主要端到端链和各可选修复机制已有直接证据、直接候选已有采用或排除记录，继续阅读产品专用 Context 不再增加核心抽象信息。

问题七的人工/模型评价和下游任务结果没有足够资料，按停止条件保留缺口，不自动扩展到新的 benchmark 源码、真实模型或付费评价。本文不写成完整来源覆盖，也不把未执行测试当成完成运行验证。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，均须连同本文的端到端链和限定阅读：

- 将持久事实、当前可见历史、步骤组装结果、冻结请求和 Provider 路由投影分层，而不是用一个 transcript 同时承担全部职责。
- 以来源名称、作用域、稳定顺序、替换/退役提示和运行时快照处理动态指令，区分普通重试与新步骤准入。
- 让工具声明捕获与执行身份共享步骤快照，工具增删历史再按路由能力投影。
- 将过滤、截断、摘要、外化、路径引用、媒体转换和永久图片省略分别记录，公开损失和恢复条件。
- 用 `sourceEventSeqs`、格式 generation、来源统计和冻结快照支持可解释性、恢复和确定性检查。
- 将预算计量按 UTF-8 字节、Unicode code point、消息/图片条数、估算 token 和 Provider token 分开。
- 把投影评价分为静态检查、人工/模型语义判断和受控下游结果；本来源只充分支持第一类及少量测试设计，后两类保留缺口。
- 把缓存复用、摘要调用、O(surface) 计量、外化存储和回读依赖作为成本维度，不以单一 token 总分决定方案。
