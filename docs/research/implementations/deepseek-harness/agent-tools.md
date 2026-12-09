# DeepSeek Harness：Agent Tools 案例研究

## 基本信息

- 项目名称：DeepSeek Harness
- 仓库地址：[deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness)
- 许可证：MIT，见固定版本 [`LICENSE`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/LICENSE#L1-L21)
- commit SHA：`841f76d3c51966375ebed9b25512ebce4ac02079`
- 调研日期：2026-12-09
- 关联 Topic 与研究计划：[AGENT-003：Agent Tools 需求调研](../../../topics/AGENT-003-TOOLS-REQUIREMENTS/00-research-plan.md)
- source_id：`deepseek-harness`
- 状态：已完成固定版本路径核对与计划内正文取证，保留明确缺口；不代替 Topic 权威状态

本地仓库的 `HEAD` 已核对为上述提交，工作区无修改。核心包是 `@deepseek-ai/dsh-tools@0.2.3-alpha.3`，公共出口包括包主入口和 `./pipeline`（[`packages/core/tools/package.json` 1–67](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/package.json#L1-L67)）。

## 研究问题与范围

本案例回答计划中的五个问题：Tools 的概念与边界；声明、注册、发现、校验和调用；执行生命周期与失效；场景激活的附加要求；可供综合的功能和非功能需求候选。

实际范围包括 `packages/core/tools/` 的契约、注册组合、声明快照、共享执行流水线、批次调度、结果与直接测试；按需读取 Agent Loop 的调用交界、Session 的缺失结果修复和历史工具声明恢复，以及独立超时策略。官方文档用于核对公共语义，源码用于确定实际行为。

不展开文件、Shell、浏览器等具体工具，不展开完整 Loop、Session、Cordis、权限产品、模型服务提供方、PTC（Programmatic Tool Calling，程序化工具调用）或 MCP（Model Context Protocol，模型上下文协议）。这里只保留它们影响内部 Tools 契约的交界。既有 [Agent Loop 案例](agent-loop.md)和 [Agent Session 案例](agent-session.md)只作定位线索，本文引用的 Tools 行为均重新核对固定版本正文。

## 来源与永久链接

所有源码、测试和文档链接都固定到 `841f76d3c51966375ebed9b25512ebce4ac02079`。目录入口为 [`packages/core/tools/`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools)、[`packages/guard/timeout-policy/`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079/packages/guard/timeout-policy)和 [`docs/subsystems/tools.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/tools.zh.md)。逐文件永久链接见“实际阅读记录”和正文。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对。
- 固定版本目录或树清单：使用固定提交的 `git ls-files` 核对 `packages/core/tools/`、`packages/guard/timeout-policy/`、`docs/subsystems/tools.md`、`docs/subsystems/tools.zh.md`、`docs/tool-execution-pipeline.md` 和 `docs/tool-execution-pipeline.zh.md`；另按 Loop、Session 交界核对 `packages/core/agent-loop/src/agent.ts`、`packages/core/session/src/repair.ts` 和 `tool-history.ts`。
- 核心 Tools 树核对到 `src/` 的 15 份 TypeScript 文件、11 份直接测试或端到端测试、1 份 fixture、包文档、本地化文件及构建配置；超时策略树核对到源码、测试、包文档、本地化文件及构建配置。
- 目录不可用时的发现方法与覆盖限制：固定版本树可用。本地是部分克隆且只稀疏落盘部分文件，已读正文统一按固定 SHA 获取。超时策略的中文 README 和测试 blob 不在本地，Git 尝试取得 promisor 对象时网络失败；未重试，也未改用其他版本。没有声称读完整个仓库。

直接相关候选逐项登记如下；明确重复或无关的类别归并记录。采用不等于逐行读完，精确范围见下一节。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `core/tools/src/contracts.ts` | 1、2、3、5 | 采用 | 工具、执行、结果和扩展决策的核心契约；全文件，见[实际阅读记录](#实际阅读记录) |
| `core/tools/src/registry.ts` | 1、2、3 | 采用 | 注册表和批次输入输出、批次内部错误及根不可用错误；全文件 |
| `core/tools/src/step.ts` | 1、2、3 | 采用 | 模型 Step 的声明快照和对象身份准入；全文件 |
| `core/tools/src/entries.ts` | 2、3 | 采用 | 定义校验、来源合并、同名冲突和作用域查找；全文件 |
| `core/tools/src/index.ts` | 1、2、3、4 | 采用 | `ToolsService` 的作用域、限制、根选择和执行入口；全文件 |
| `core/tools/src/pipeline.ts` | 2、3、4、5 | 采用 | 执行分类、准备、分发、完成、取消和结果规范化；全文件 |
| `core/tools/src/batch.ts` | 3、4、5 | 采用 | 滚动并行、互斥屏障、顺序提交、取消排空和工具事件；全文件 |
| `core/tools/src/schema.ts` | 2、3 | 采用 | `defineTool`、参数 DSL 与校验、模型 schema 投影；1–100、420–650，未逐行阅读类型推导和全部编译器实现 |
| `core/tools/src/json-schema.ts` | 2、3、5 | 采用 | 受支持 JSON Schema 子集和无损 JSON 校验；1–100、370–529、640–657，未读全部中间遍历细节 |
| `core/tools/src/events.ts`、`error-codes.ts` | 1、3、5 | 采用 | 扩展事件词汇和审批等错误身份；全文件 |
| `core/tools/src/native-registry.ts`、`agent-tools.ts` | 1、2 | 采用 | Native 根注册表和按 Agent 限定的工具视图；全文件 |
| `core/tools/src/presentation.ts` | 1、5 | 排除 | 文件头和公共导出表明它定义界面展示词汇；本案例不展开 UI，未把生成过全文件输出计为正文阅读 |
| `core/tools/README.zh.md` | 1、2、3、4、5 | 采用 | 包级公共语义、注册、快照、审批、取消、限制和已知边界；全文件 |
| `docs/subsystems/tools.zh.md` | 1、2、3、4、5 | 采用 | 子系统导航及 Tools 正文；9–139、196–655，未展开后续 UI 词汇和完整框架 API |
| `docs/tool-execution-pipeline.zh.md` | 3、5 | 采用 | 官方执行流程说明；全文件 |
| 上述三份中文文档的英文版 | 1–5 | 排除 | 同固定版本的重复语言版本；中文正文已与源码交叉核对，不声称英文版逐行等价 |
| `core/tools/README.i18n.yaml`、`locale/*.json`，超时策略同类文件 | 无新增计划内问题 | 排除 | 翻译资源，不提供独立执行机制证据 |
| `core/tools/package.json` | 1 | 采用 | 包身份、版本、许可证和公共出口；全文件 |
| `core/tools/tsconfig.json`、`tsdown.config.ts`，超时策略 `tsconfig.json` 和包清单 | 无新增计划内问题 | 排除 | 构建与发布配置，不改变本案例核对的运行契约；未运行构建 |
| `core/tools/tests/execution-mode.spec.ts` | 3、4 | 采用 | 并发安全分类的静态预期；全文件，未执行 |
| `core/tools/tests/registry-composition.spec.ts` | 2、3 | 采用 | 根生命周期、声明身份、组合冲突和 Agent 可见性的静态预期；98–153、318–553、758–812，未执行 |
| `core/tools/tests/tools.spec.ts` | 2、3、4 | 采用 | 输出、错误、审批、取消、参数和原始批次的静态预期；194–389、450–640、740–1017、1253–1333、1488–1578、1728–1848、2757–2887、2925–3055、3142–3194，未执行 |
| `core/tools/tests/json-schema.spec.ts` | 2、3 | 采用 | schema 支持范围和无损 JSON 的静态预期；44–139、289–414，未执行 |
| `core/tools/tests/properties.spec.ts` | 2、5 | 采用 | fast-check 属性测试的声明与构造；全文件，未执行，不能声称随机性质已验证 |
| `core/tools/tests/scoped.spec.ts` | 2、3、5 | 采用 | 作用域策略、单调拒绝、执行令牌和冻结参数的静态预期；279–384、405–495，未执行 |
| `core/tools/tests/execution-signal-types.spec.ts` | 3 | 排除 | 只经名称定位，未读正文；核心信号语义已有契约、流水线和直接测试证据，不声称覆盖其类型级断言 |
| `core/tools/tests/exports.built.e2e.ts`、`fixtures/literal-sdk.ts` | 1 | 排除 | 构建产物出口和 fixture 验证，需构建语境；本案例不运行构建，公共出口由包清单确认 |
| `core/tools/tests/gen-tool-catalog.spec.ts`、`guidance.spec.ts` | 1、2 | 排除 | 工具目录生成和引导文案属于外围产品投影；未读正文，不作为核心执行证据 |
| `core/tools/tests/schema.spec.ts` | 2 | 排除 | 未读正文；`schema.ts`、`json-schema.spec.ts` 和 `properties.spec.ts` 已覆盖本案例所需校验边界，不能据此声称 DSL 全部编译分支已覆盖 |
| `guard/timeout-policy/src/index.ts` | 3、4 | 采用 | 独立的 `tools/execute` 超时包装器；全文件 |
| `guard/timeout-policy/README.zh.md` | 3、4 | 排除（无法取得，保留缺口） | 固定版本路径存在，但本地缺 blob；只读 Git 命令触发 promisor fetch 后网络失败，正文未读 |
| `guard/timeout-policy/tests/timeout-policy.spec.ts` | 3、4 | 排除（无法取得，保留缺口） | 固定版本路径存在，但本地缺 blob；取得对象时网络失败，未读测试标题或正文，不作静态测试结论 |
| 超时策略英文 README | 3、4 | 排除 | 中文补充资料已无法取得，不再为重复语言版本触发额外对象获取；超时行为仅以已读源码为据 |
| PTC、MCP、具体工具、完整 Cordis 和权限产品资料 | 1、3、4 | 排除 | 属计划非目标；只保留核心源码和官方文档已经暴露的内部交界，不推断其完整实现 |

本次没有新增来源、资料类别或研究问题。补读 Loop、Session 和超时策略都属于同一固定来源内、计划明确允许的直接交界。

## 术语与阅读约定

- **ToolDefinition（工具定义）**：模型可见的名称、描述、参数 schema，加上执行函数、强制的输出定义和调度元数据。它同时承担声明与执行入口，不等于某次调用（[`contracts.ts` 18–143](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L18-L143)）。
- **ToolRegistry（工具注册表）**：提供 `register/include/get/getAll` 的注册与查找契约；`ToolsService` 在此基础上增加作用域、限制、根注册表选择和执行服务（[`registry.ts` 17–49](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/registry.ts#L17-L49)；[`index.ts` 113–165](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/index.ts#L113-L165)）。
- **ToolStep（工具声明快照）**：一个模型 Step 所声明工具定义的集合，按对象身份而不是仅按名称判断准入。它由 Loop 捕获、Tools 在执行时检查（[`step.ts` 7–47](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/step.ts#L7-L47)）。
- **ToolExecutionInput / ToolExecution / ToolRunContext**：分别是原始执行输入、带固定调用身份和捕获定义的执行对象、实际运行上下文。执行对象带独立 token、冻结参数和取消信号（[`contracts.ts` 171–277](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L171-L277)）。
- **ToolExecutionResult（工具执行结果）**：成功时含规范 `value`、模型内容 `content` 和可选 `meta`；失败时含 `error` 和 `content`，不能携带成功 `value`（[`contracts.ts` 285–379](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L285-L379)）。
- **prepare / dispatch / complete**：共享执行流水线的准备、分发和完成阶段。准备处理准入，分发执行包装链和工具主体（body），完成处理结果投影、后置策略和最终结果观察（[`pipeline.ts` 261–694](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L261-L694)）。`tools/pre-execute`、`tools/execute`、`tools/post-execute` 分别是执行前决策、环绕执行和执行后决策的扩展点。
- **失败关闭（fail-closed）**：无法确认定义、参数或并发分类安全时拒绝执行或回退到互斥，不以宽松默认值继续。
- **exclusive（互斥执行）**：不能与其他工具主体重叠的批次调度分类。只有 `isConcurrencySafe(args)` 精确返回 `true` 才可并行；未知、无效或分类器失败都回退到互斥（[`pipeline.ts` 169–260](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L169-L260)）。
- **tool/call、tool/result**：Session 中的工具调用开始事实和最终结果事实。后者通过 `sourceEventSeqs` 关联前者，不等于进程内 `ToolExecutionResult` 的完整规范值（[`batch.ts` 237–269](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L237-L269)）。
- **drain（排空）**：停止接收新工作后，等待已经启动的 Promise 都停稳。这里不表示强杀工具，也不证明外部资源已经释放。
- 下文“测试表明”均指固定版本测试源码中的静态预期，不表示本次运行通过。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [`contracts.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts) | 1–434，全文件 | 源码事实 | 工具定义、输出、执行身份、取消、结果、pre/post、restriction 和 guard 契约 |
| [`registry.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/registry.ts) | 1–111，全文件 | 源码事实 | 注册表、批次输入输出、部分结果错误和根不可用 |
| [`step.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/step.ts) | 1–47，全文件 | 源码事实 | 声明捕获和按对象身份判断 `declares` |
| [`entries.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/entries.ts) | 1–267，全文件 | 源码事实 | 注册校验、实时 include、候选合并和冲突解析 |
| [`index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/index.ts) | 1–569，全文件 | 源码事实 | 作用域层、限制、根注册表、模型 schema 投影和批次入口 |
| [`pipeline.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts) | 1–877，全文件 | 源码事实 | 三阶段执行、失败关闭、参数快照、取消融合、输出校验和结果观察 |
| [`batch.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts) | 1–285，全文件 | 源码事实 | 参数文本解析、并行池、互斥屏障、顺序提交、取消和 Session 事件 |
| [`schema.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/schema.ts) | 1–100、420–650 | 源码事实 | DSL 类型入口、`ToolArgsError`、`validateArgs`、`defineTool` 和 schema 投影 |
| [`json-schema.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/json-schema.ts) | 1–100、370–529、640–657 | 源码事实 | 受支持 schema 断言、标量与组合校验入口、违规收集 |
| [`events.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/events.ts)、[`error-codes.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/error-codes.ts) | 全文件 | 源码事实 | `tools/*` 扩展事件、审批错误和上下文不可用错误 |
| [`native-registry.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/native-registry.ts)、[`agent-tools.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/agent-tools.ts) | 分别为 1–35、1–50，全文件 | 源码事实 | Native 注册表包装和按 Agent 的名称集合 |
| [`core/tools/package.json`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/package.json) | 1–67，全文件 | 源码事实 | 包身份、版本、许可证和出口 |
| [`core/tools/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/README.zh.md) | 1–221，全文件 | 文档事实 | 包级使用语义、声明快照、审批、取消、限制和超时非内建说明 |
| [`docs/subsystems/tools.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/tools.zh.md) | 9–139、196–655 | 文档事实 | 公共模型、执行流水线、结果与持久化差异、JSON Schema 子集 |
| [`docs/tool-execution-pipeline.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/tool-execution-pipeline.zh.md) | 1–68，全文件 | 文档事实 | 从 `tool/call` 到批次结束的官方流程描述 |
| [`execution-mode.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/execution-mode.spec.ts) | 1–148，全文件 | 源码事实 | 只有精确 `true` 并行，其余情况互斥 |
| [`registry-composition.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/registry-composition.spec.ts) | 98–153、318–553、758–812 | 源码事实 | 根卸载、快照身份、程序绑定工具、组合冲突和 dispatch 前重解析 |
| [`tools.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/tools.spec.ts) | 194–389、450–640、740–1017、1253–1333、1488–1578、1728–1848、2757–2887、2925–3055、3142–3194 | 源码事实 | 输出投影、错误、审批、取消、参数错误和无 Session 原始批次 |
| [`json-schema.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/json-schema.spec.ts) | 44–139、289–414 | 源码事实 | 支持节点、未知关键字拒绝、无损 JSON、exact-one `oneOf` 和深层遍历构造 |
| [`properties.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/properties.spec.ts) | 1–175，全文件 | 源码事实 | required 映射、转换与 `validateArgs` 对所有输入都有定义（total）等属性测试声明 |
| [`scoped.spec.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/scoped.spec.ts) | 279–384、405–495 | 源码事实 | 作用域 pre/guard、单调拒绝、token 和参数冻结 |
| [`agent-loop/src/agent.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts) | 285–380、547–590 | 源码事实 | Loop 捕获 ToolStep、调用批次、处理附加上下文和批次部分结果 |
| [`session/src/repair.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/repair.ts) | 1–211，全文件 | 源码事实 | 未开始与结果未知的恢复区分及修复文本 |
| [`session/src/tool-history.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/tool-history.ts) | 1–75，全文件 | 源码事实 | 从历史事件恢复工具 schema 和 declaration series |
| [`guard/timeout-policy/src/index.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/guard/timeout-policy/src/index.ts) | 1–81，全文件 | 源码事实 | 超时声明的独立执行策略、派生信号和 `TOOL_TIMEOUT` 替换 |

## 运行验证

未运行第三方构建、脚本、安装、测试、网络服务或真实模型，也没有产生 API 费用。这是任务明确限制的静态取证。本文没有运行事实、性能数据、取消及时性或外部资源清理保证；测试文件只提供固定版本的静态预期。

两次只读 Git 命令因本地部分克隆缺少对象而尝试 promisor fetch，分别针对超时策略中文 README 和测试，均因网络失败没有取得正文。除此之外没有主动访问网络服务。

## 对研究问题的回答

### 1. 概念、领域模型和能力边界

**工具定义把模型声明与执行入口放在一起，但调用、执行对象、结果和持久事实是不同对象。** `ToolDefinition` 必须提供 `output`，执行函数接收 `unknown` 参数和 `ToolRunContext`；一次输入先转成带 token、`callId/rootCallId`、捕获定义、无损冻结参数和信号的执行对象，再产生成功或失败结果（[`contracts.ts` 56–143](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L56-L143)；[`pipeline.ts` 87–168](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L87-L168)）。

**声明快照与当前注册表共同约束准入。** Loop 在 preStep 阶段、系统提示词组装之前调用 `ToolStep.capture()`；本 Step 后续注册变化不会追溯修改声明。`ToolsService.execute()` 又要求当前解析项满足 `toolStep.declares(entry)`，dispatch 前流水线再确认当前来源仍提供同一对象。因此，“模型见过这个名字”和“此刻可执行这个定义”不是同一个判断（[`agent.ts` 285–310](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L285-L310)；[`index.ts` 506–532](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/index.ts#L506-L532)；[`pipeline.ts` 261–424](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L261-L424)）。

**职责分配上，Loop 决定何时发起工具批次，Tools 决定怎样准入、执行和结算，Session 保存事实，具体工具拥有实际副作用。** Context/SystemPrompt 只接收 Tools 投影出的声明；Runtime/框架提供服务组合，不是工具业务执行者。`ToolHistoryProjection` 能按历史请求头和工具增删事件恢复声明序列（declaration series），但它不替代运行时的 ToolStep 对象身份检查（[`tool-history.ts` 1–75](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/tool-history.ts#L1-L75)）。

**本地与外部执行通过根注册表选择隔离。** `ToolsService` 可选择 Native 或 PTC 根，每个作用域只允许一个活根；选中根卸载后保留“不可用”状态，不能悄悄退回另一个根。已接受批次固定使用开始时的根（[`index.ts` 433–532](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/index.ts#L433-L532)；[`registry.ts` 98–111](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/registry.ts#L98-L111)）。本案例没有展开 PTC 的远程分发、MCP 传输或模型服务已执行工具，因而不能由这个本地闭环推断那些路径具有相同的取消、校验或副作用语义。

### 2. 声明、注册、发现、校验和调用

**模型只得到受限 schema，不得到执行元数据。** 系统提示词投影保留 `name/description/parameters/deferLoading`；`timeoutMs`、执行函数和并发分类器不进入模型 schema（[`schema.ts` 644–650](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/schema.ts#L644-L650)；[`index.ts` 371–432](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/index.ts#L371-L432)）。

**注册组合支持遮蔽和实时 include，但同名冲突失败关闭。** 注册前校验输出声明、输出 schema 和正有限 `timeoutMs`；同一位置重名注册失败。同一定义对象经多条路径到达不冲突，不同对象同名会形成 `INVALID_TOOL_COMPOSITION`，只使受影响调用失败并记录部署日志，而不是让整个批次消失（[`entries.ts` 28–158](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/entries.ts#L28-L158)；[`entries.ts` 175–267](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/entries.ts#L175-L267)）。`AgentToolRegistry` 用 `WeakMap` 保存每个 Agent 显式添加的名称集合；带 Agent 的视图只列该集合，未限定作用域的视图仍可列全部注册项（[`agent-tools.ts` 16–50](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/agent-tools.ts#L16-L50)）。

**参数校验分两层，不能混为注册表自动保证。** 批次把空参数文本映射为 `{}`，合法 JSON 解析为值，malformed JSON 保留原始字符串。`defineTool` 包装后的执行体再按参数 schema 校验并抛 `ToolArgsError(INVALID_ARGS)`；直接注册原始 `ToolDefinition` 不会自动获得这层 DSL 校验。因此 pre-execute 和环绕策略可能看到尚未通过业务 schema 校验的调用（[`batch.ts` 99–106](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L99-L106)；[`schema.ts` 462–483](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/schema.ts#L462-L483)；[`schema.ts` 557–643](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/schema.ts#L557-L643)）。

**执行前参数会被无损快照并深冻结，前置策略不能改写。** `PreToolDecision` 只有 `allow/deny/cancel/ask`，不提供替换参数的决策；guard 也只能单调拒绝。这维持日志、审批、展示和实际执行看到同一参数。调用方原对象不被冻结或原地改写，`scoped.spec.ts` 对此有静态预期（[`contracts.ts` 390–434](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L390-L434)；[`pipeline.ts` 87–168](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L87-L168)；[`scoped.spec.ts` 405–495](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/tests/scoped.spec.ts#L405-L495)）。

**JSON Schema 是显式受支持子集，不接受任意关键字。** 已读实现支持任意 JSON 根、标量、对象、数组、标量 `enum/const` 和 exact-one `oneOf`；不支持或位置错误的关键字直接拒绝，值校验返回带路径的全部违规（[`json-schema.ts` 18–88](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/json-schema.ts#L18-L88)；[`json-schema.ts` 385–529](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/json-schema.ts#L385-L529)；[`json-schema.ts` 640–657](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/json-schema.ts#L640-L657)）。未读全部中间遍历代码，不进一步声称每个嵌套分支都已独立核对。

### 3. 生命周期与失效语义

一次调用的可观察顺序是：

```text
原始调用与参数文本
  → 固定根注册表、ToolStep 与执行身份
  → 追加 tool/call（有 Session log 时）
  → prepare：定义解析、pre-execute、审批、guards、取消检查
  → dispatch：execute 环绕链、工具主体、输出规范化
  → complete：projectContent、post-execute、取消替换、最终内容与 meta
  → tools/result 进程内观察
  → 按模型顺序提交 tool/result（有 Session log 时）
  → 批次返回结果、additionalContexts 和 concluded
```

定义在 policy 前捕获，dispatch 开始时再次检查当前来源仍提供同一对象；已开始调用继续使用捕获定义的输出契约。普通未知工具、参数错误、审批拒绝和工具抛错都转成该调用的失败结果，不必中止整个 Turn（[`pipeline.ts` 261–515](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L261-L515)；[`core/tools/README.zh.md`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/README.zh.md)）。

**普通调用失败与批次内部失败不同。** 前者进入 `ToolExecutionResult.error`；批次自己的调度或提交失败会先等待已启动工作停稳，再抛 `ToolBatchExecutionError`，其中 `partial` 保留已提交结果和附加上下文。Loop 捕获后仍把 `partial.additionalContexts` 放入后续输入，再抛出原因；Step 失败时先用 `ToolCallRecovery.results()` 补齐缺失工具结果事实（[`registry.ts` 91–105](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/registry.ts#L91-L105)；[`batch.ts` 219–229](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L219-L229)；[`agent.ts` 547–590](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L547-L590)）。

**取消是协作式结算，不是硬杀。** body 前取消得到 `ABORTED_BEFORE_DISPATCH`；body 已开始后的晚到成功会被替换为 `ABORTED`，但执行器仍等待工具 Promise 停稳。调用方信号和包装器替换信号会重新融合，监听器在 body settle 后清理。已有 `HarnessError` 身份的错误不会被笼统改写成取消。测试静态预期还包括：不配合取消的已启动 body 仍被等待，取消后的领域错误可保留自身身份（[`contracts.ts` 259–282](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L259-L282)；[`pipeline.ts` 375–515](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L375-L515)；[`pipeline.ts` 782–870](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L782-L870)）。

**超时声明与超时执行分开。** `timeoutMs` 只是不进模型 schema 的协作预算声明；核心注册表不自行启动 deadline。独立 `timeout-policy` 作为 `tools/execute` wrapper 读取该声明，派生带 `TOOL_TIMEOUT` 的信号并暂时替换 `exec.signal`。它等待 `next()`，不抛弃工具 Promise；只有自己的计时器触发时才把结果替换为 `TOOL_TIMEOUT`，最后恢复上游信号（[`contracts.ts` 99–119](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/contracts.ts#L99-L119)；[`timeout-policy/src/index.ts` 52–81](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/guard/timeout-policy/src/index.ts#L52-L81)）。

**恢复只依据持久事实，不推定副作用。** 没有 `tool/call` 的 assistant 请求被修复为 `TOOL_NOT_STARTED`；已有 `tool/call` 但没有最终 `tool/result` 的调用是 `TOOL_OUTCOME_UNKNOWN`。后者修复文本要求只在只读或幂等时考虑重试，可能产生副作用时先核查外部状态或询问用户。该机制不能把“无结果”解释成“未执行”或“执行成功”（[`repair.ts` 15–40](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/repair.ts#L15-L40)；[`repair.ts` 105–200](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/repair.ts#L105-L200)）。

### 4. 场景附加要求

- **只读与有副作用工具**：执行并发只接受工具对每个参数显式声明精确 `true`；恢复时不能由框架统一自动重试，因为持久日志不能证明外部副作用是否发生。
- **单调用与并行调用**：批次默认并行上限 10，显式上限必须是正整数；互斥调用形成屏障，后续调用在启动前重新分类。只有 dispatch/body 可重叠，prepare、complete 和结果提交维持模型顺序（[`batch.ts` 24–95](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L24-L95)；[`batch.ts` 138–218](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L138-L218)）。
- **短任务与长任务**：工具必须观察或转发信号，并在自己拥有的工作停稳后 settle。延迟上下文能力可随最终结果返回，Loop 把 `additionalContexts` 加入下一 Step 的输入队列（next-step inbox）；本范围没有独立的进度事件或部分规范输出协议（[`agent.ts` 567–585](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L567-L585)）。
- **有人监督与无人值守**：pre-execute 可返回 `ask`，但审批服务缺失、无 Agent 或审批不可用都拒绝，不把缺少监督通道当作允许。审批等待期间调用方取消会在 body 前终止该调用（[`pipeline.ts` 261–374](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L261-L374)）。
- **单次进程与恢复**：进程内规范 `value` 不直接进入 Session 持久事件；恢复只能使用渲染内容、错误和可选 meta，不能重建规范中间值。结果未知必须显式保留（[`docs/subsystems/tools.zh.md` 327–602](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/tools.zh.md#L327-L602)；[`repair.ts` 157–200](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/repair.ts#L157-L200)）。
- **本地与远程执行**：根注册表选择和批次固定提供了隔离点，但本案例未读远程分发实现，不能把本地的参数冻结、取消等待和顺序提交直接当成远程协议保证。

### 5. 可供综合的需求候选

以下来源行为只作为候选机制，不是本项目已确认需求：

1. 工具声明应区分模型可见 schema 与本地执行元数据，并用强制输出定义连接规范值、模型内容和可选展示元数据。
2. 模型声明需要绑定到明确快照；实际调用还要检查名称当前解析到同一执行定义，避免同名替换混入旧 Step。
3. 调用身份、参数快照和取消信号应在策略、审批、执行和结果观察之间保持一致，前置策略不能静默改写已记录参数。
4. 原始工具定义和带 DSL 校验的工具构造器应明确区分；未知工具、无效参数、无效输出和业务失败要有稳定、可关联的错误结果。
5. 并行只能重叠明确安全的工作，并发分类失败要回退到互斥；策略顺序和结果关联不能因主体并行而变成完成顺序。
6. 取消和超时要区分“已请求停止”“工具已停稳”“结果已持久化”“外部资源已释放”；本实现只直接支持前三者中的协作式语义，不证明第四者。
7. 普通工具失败应能独立反馈，批次基础设施失败则要保留已结算部分，避免重复执行或丢失已经进入历史的结果。
8. 持久化恢复必须区分未开始与结果未知；对可能有副作用的未知调用，不能盲目自动重试。
9. 可替换根注册表需要失败关闭和批次归属固定，不能在执行途中无声明地切换到另一种执行后端。
10. 非功能候选包括：失败关闭的准入、确定性结果顺序、无损 JSON 快照、深冻结、错误身份稳定、监听器故障隔离、显式资源上限和可审计的 Session 关联。它们的运行时强度仍需本项目后续确定性测试验证。

## 技术方案系统分析

### 1. 实现定位与分层

实际低层闭环由 `ToolExecutionPipeline` 和 `executeToolBatch` 组成：前者处理单调用，后者处理同批多个调用及顺序提交。`ToolsService` 是有状态包装和服务入口，负责作用域组合、限制、根选择和 ToolStep 准入；`NativeToolRegistry` 只是 `ToolEntries` 的轻量包装，不拥有批次执行（[`native-registry.ts` 12–35](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/native-registry.ts#L12-L35)；[`index.ts` 506–532](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/index.ts#L506-L532)）。

持久化不是另一套执行器，而是批次的 `BatchSettlement`：有 `log` 时在执行前追加 `tool/call`，结果就绪时追加 `tool/result`；无 `log` 时同一执行闭环仍可返回结果，只是省略根调用和结果事件（[`batch.ts` 232–285](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L232-L285)）。产品主路径由 `ReactLoopAgent` 捕获 ToolStep 并调用 `ctx.tools.execute()`，不是直接逐个调用工具函数（[`agent.ts` 285–310](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L285-L310)；[`agent.ts` 567–585](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L567-L585)）。

### 2. 端到端控制流与结果流

Loop 在 preStep 固定工具声明，再组装模型请求。模型响应没有工具调用时，本 Turn 可以完成；有调用时，Loop 把原始 calls、信号、Agent、Turn/Step 日志位置、并行上限和 ToolStep 一起交给 Tools。Tools 先选择并固定根，再逐调用建立执行对象和 `tool/call` 事实。准备阶段决定能否进入主体，分发阶段执行包装链和工具，完成阶段产生最终结果。批次只提交连续就绪前缀，避免后完成的调用越过前面的模型顺序（[`batch.ts` 138–218](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L138-L218)）。

成功值先经无损 JSON 快照和输出 schema 校验，再由 `render` 生成 `content`，可选 `presentationMeta` 生成 `meta`。`projectContent` 可调整模型内容，`PostToolDecision` 可替换结果；若替换成功值，需要重新校验和投影，替换 content 则保留原 value/meta。失败结果不能被后置策略偷换成成功值（[`pipeline.ts` 425–733](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L425-L733)）。

最终结果先经过 `tools/result` 进程内观察，再实体化为 `tool/result`。观察前执行对象被冻结，观察者异常只记录日志。Loop 收到批次结果后，把附加上下文放入下一 Step 的 inbox，并依据 `concluded` 决定本 Turn 是否结束。于是“工具返回”“进程内观察者看到”“结果追加到 Session”“下一步模型历史可使用”是相继阶段，不是一个瞬时动作（[`events.ts`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/events.ts)；[`agent.ts` 567–590](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L567-L590)）。

### 3. 状态与事实所有权

- **注册事实**：`ToolEntries` 和 `ToolsService` 持有当前注册、include 来源、作用域和限制；`AgentToolRegistry` 持有 Agent 到名称集合的弱引用映射。
- **声明事实**：ToolStep 持有某 Step 捕获的定义对象；Session 历史投影可重建 declaration series，但两者用途不同。
- **调用事实**：执行对象持有 token、调用标识、捕获定义、冻结参数和信号；批次持有本批根、模型顺序、已启动工作和连续提交前缀。
- **结果事实**：进程内成功结果持有规范 `value`；Session 的最终 `tool/result` 持有模型内容、错误和可选 meta，并通过来源事件序号关联 `tool/call`。
- **副作用事实**：由具体工具及外部系统拥有。Tools 的 Promise settle 和 Session 的结果事件都不能单独证明外部副作用已经发生、回滚或释放。
- **后续输入**：Loop 拥有 inbox，Tools 只通过批次结果交付 `additionalContexts`；批次内部错误也把已提交部分交回 Loop 处理。

### 4. 关键策略及归属

| 策略 | 实际归属与边界 |
| --- | --- |
| 并发与互斥 | 核心 `pipeline.executionMode()` 分类，`batch.ts` 实施有界滚动池和互斥屏障；默认上限 10，只有精确 `true` 并行 |
| 顺序与关联 | 核心批次按模型顺序 prepare/complete 和提交；`sourceEventSeqs` 关联 Session 调用与结果 |
| 审批与准入 | `tools/pre-execute`、审批服务和 guards 位于 prepare；缺审批通道失败关闭，pre 不改写参数 |
| 环绕执行 | `tools/execute` 包装链属于核心扩展点；超时策略是独立包中的一个 wrapper |
| 取消 | 核心融合信号、区分 body 前后并等待已启动工作；具体工具负责响应信号和停稳自己拥有的工作 |
| 超时 | 工具只声明预算，独立 timeout-policy 实施；核心注册表不内建 deadline |
| 结果策略 | `projectContent`、`tools/post-execute` 和输出定义在 complete；成功值替换必须重新校验 |
| 恢复 | Session repair 根据事件缺口生成未开始或结果未知结果；是否重试由工具语义和外部核查决定 |
| 重试、截断、预算、运行中输入 | 除上述工具超时预算和 Loop 的 next-step 附加上下文交界外，本案例未展开完整策略，不推断 Tools 内建通用重试或输出截断 |

### 5. 方案如何解决问题

**调研推断：这套结构把一致性放在执行入口和批次结算，而不是依赖每个工具自觉。** 声明快照和 dispatch 前重解析共同防止旧模型响应调用同名新对象；执行 token 和冻结参数让前置策略、审批和结果观察指向同一调用；输出规范化把任意工具返回值收敛为可持久化、可投影的结果；连续前缀提交避免并行完成顺序破坏模型历史。对应源码事实见 [`step.ts` 35–47](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/step.ts#L35-L47)、[`pipeline.ts` 87–168](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/pipeline.ts#L87-L168)和 [`batch.ts` 203–218](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L203-L218)。

**调研推断：普通失败结果化、基础设施失败抛错，是在“让模型处理业务失败”和“让 Loop 处理执行闭环破坏”之间划界。** `ToolBatchExecutionError.partial` 使已经提交的事实不因后续内部异常而丢失；Session 修复再把不可确定的尾部标成未知，而不是伪造成功或失败。这一划分有利于错误隔离，但要求调用方正确处理两条路径（[`batch.ts` 219–229](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/tools/src/batch.ts#L219-L229)；[`agent.ts` 580–590](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L580-L590)）。

### 6. 代价、替代路径与边界

- **对象身份与名称双重解析的代价**：正确性更强，但注册替换、ToolStep 捕获和 dispatch 前检查形成额外状态耦合。仅按名称注册和调用会更简单，却会让旧 Step 的调用落到新实现。
- **严格 JSON 与输出契约的代价**：规范值可校验、可投影，但任意类实例、非有限数值或其他不可无损 JSON 化的值会被拒绝。原始 `ToolDefinition` 的参数校验又不是自动的，集成者必须选对构造层。
- **顺序提交的代价**：模型历史确定，但较早的长调用会挡住后续已就绪结果的提交；并行改善的是主体执行，不是无界流式可见性。
- **协作取消的代价**：不会遗留被后台遗弃的同进程 Promise，但调用方可能等待不配合的工具；强杀需要进程或资源隔离，当前同进程契约不提供这种保证。
- **多根注册表的代价**：Native 与 PTC 可替换且失败关闭，但组合方必须管理根生命周期和选择状态；自动回退虽可能提高可用性，却会改变执行位置与副作用归属。
- **可独立成立的层**：无 Session 的原始批次仍保持结果输入顺序，说明核心执行闭环不依赖持久化。相反，恢复、跨崩溃事实和模型历史投影属于 Session/Loop 组合，不是低层批次单独提供。
- **项目特定选择**：默认并行上限 10、具体事件名、PTC 根、Cordis 服务形态和展示词汇都不是通用 Tools 的最小语义，不能直接搬成本项目要求。

## 推断与假设

1. **调研推断**：ToolStep 与 dispatch 前重解析是一道两阶段准入，而不是重复冗余。前者固定模型声明，后者防止准备期间注册变化替换执行对象。该解释由上述源码共同支持，不是官方单独命名的定理。
2. **调研推断**：把规范 `value` 与持久 `content/error/meta` 分开，允许程序消费结构化值而不承诺恢复后重建同一中间值。这是由类型和文档推导的设计效果，不等于所有调用方都需要该值。
3. **调研推断**：连续前缀提交会让早调用成为结果可见性的队头，但本文没有运行测量，不能量化延迟或吞吐影响。
4. **未验证假设**：具体工具是否都正确转发取消信号、外部进程或连接是否最终释放，取决于各工具实现；本案例没有展开工具生态，不能假设全部满足。
5. **未验证假设**：PTC、MCP 或模型服务已执行工具是否具有同样的结果规范化和取消边界，需要对应实现证据；当前结论只覆盖已读核心交界。
6. **未验证假设**：`schema.ts` 未读段和 `json-schema.ts` 中间遍历段可能包含更多诊断或防护细节；本文只声称已读入口和测试覆盖的子集，不假设其余分支行为。

## 失败、差异与限制

- 没有构建或测试运行事实，不能报告通过率、性能、超时及时性、并行实际上限或资源泄漏情况。
- 本地部分克隆未落盘全部文件。固定版本路径核对证明资料存在，不等于本地工作区都有正文；本文没有把路径存在写成已读。
- `guard/timeout-policy/README.zh.md` 读取时，Git 为缺失 promisor 对象发起请求并收到空响应；`tests/timeout-policy.spec.ts` 随后也因网络连接失败没有取得对象。两份资料均未读，超时结论只来自 `src/index.ts`，不包含其 README 或测试的额外承诺。
- `presentation.ts` 只检查了文件头和公共词汇，未读全文，不作为 UI 行为证据。
- `schema.ts`、`json-schema.ts` 和多份测试采用定向段落阅读；未读范围已在覆盖表和阅读记录列明。搜索和测试名称只用于定位，不作为行为证据。
- 英文重复文档、i18n/locale、构建配置、tool catalog、guidance、构建出口测试和 fixture 未纳入正文证据；这些是明确排除，不是隐含完成覆盖。
- 本案例与旧 Loop/Session 案例的范围不同。这里重新读取了 `agent.ts` 的工具交界、`repair.ts` 和 `tool-history.ts`，但没有继承旧案例的完整 Loop 或 Session 覆盖结论。
- 没有证据表明核心 Tools 提供独立的部分结果或进度事件；`ToolBatchExecutionError.partial` 指已提交批次部分，不是长任务流式进度。

## 范围变化与停止

没有新增来源、资料类别、研究问题或计划外产品范围。补读文件均为同一固定来源内的直接交界，并已先登记候选再采用或排除。

固定版本路径筛查已完成，直接相关候选已有采用、排除或无法取得记录。核心契约、注册、执行、批次、结果、取消、恢复和超时源码已经能回答计划内问题；继续阅读 UI、目录生成或翻译资源不会改变这些抽象判断，因此停止正文扩展。超时 README 和测试的缺失作为明确缺口保留，不用“完成”掩盖。

本案例覆盖结论为 **explicit_gap**：计划要求的目录核对和主要源码取证已完成，但两份直接相关的超时补充资料无法取得，且若干外围或重复资料明确未读。若后续需要证明超时策略的官方使用方式或静态测试预期，继续条件是在不更换固定 SHA 的前提下取得这两份 blob，并补记实际阅读范围；不需要扩大来源。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，完整实现链见[技术方案系统分析](#技术方案系统分析)，不能只摘取特性清单：

1. **声明与执行的一体定义、受限模型投影**：强制输出定义连接结构化值与模型内容，超时和并发等本地元数据不暴露给模型。
2. **按 Step 捕获声明、按对象身份准入、dispatch 前重解析**：用于防止同名替换和旧响应错配，代价是额外的快照与注册生命周期协调。
3. **共享三阶段执行流水线**：把 pre、审批、guard、around、工具主体、输出规范化、post 和最终观察串成统一闭环，同时允许无 Session 运行。
4. **有界滚动并行与互斥屏障**：只对显式安全参数并行，准备、完成和提交保持模型顺序；需要评估队头等待。
5. **结果三分层**：执行本地规范值、模型可见内容和 Session 持久投影分别处理，不把恢复后的内容误当规范中间值。
6. **失败双通道**：普通工具失败结果化，批次内部失败抛出并携带已提交部分；Loop 必须保留部分附加上下文并修复缺失结果。
7. **协作式取消与可插拔超时**：信号融合、body 前后不同错误、等待已启动工作停稳；超时不由核心注册表隐式实施，也不承诺强杀或外部资源释放。
8. **根注册表固定与失败关闭**：执行后端可替换，但选中根不可用时不能静默换根，已接受批次保持原归属。
9. **基于持久事实的恢复分类**：未开始与结果未知分开；有副作用调用的重试必须依赖幂等语义或外部核查。
10. **明确证据边界**：本地闭环不能替代外部协议、模型服务端工具、权限产品和具体工具资源行为的研究；这些边界应进入专题未决问题，而不是由本实现外推。
