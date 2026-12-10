# OpenCode：Agent Context 源码案例

## 基本信息

- 项目名称：OpenCode
- 仓库地址：[anomalyco/opencode](https://github.com/anomalyco/opencode)
- 许可证：MIT，见固定版本 [`LICENSE`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE#L1-L21)
- commit SHA：主版本 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`，提交时间 `2026-12-04T15:00:53Z`；补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 只核对了提交元数据，未用于行为证据
- 调研日期：2026-12-10
- 关联 Topic 与研究计划：[AGENT-004：Agent Context 需求调研](../../../topics/AGENT-004-CONTEXT-REQUIREMENTS/00-research-plan.md)，`revision=2`
- source_id：`opencode`
- 状态：已完成（只表示本案例的固定版本树筛查、定向阅读、候选处置和缺口登记已完成，不表示整个仓库已覆盖，也不代替 Topic 权威状态）

## 研究问题与范围

本案例对应计划中的七个问题：Context 的领域边界、请求输入与顺序、投影和信息损失、动态一致性、使用场景、功能与非功能需求证据，以及投影效果评价。资料类型限于固定提交中的 `source`、`test` 和 `official_document`。既有 [Loop](README.md)、[Session](agent-session.md) 和 [Tools](agent-tools.md) 案例只用于定位；本案例重新阅读了 Context 直接相关正文，没有继承它们的覆盖结论。

阅读重点是 `packages/core` 的持久 Session Runner 路径，以及 `packages/ai` 的通用内存型模型—工具路径。Provider 只读规范消息与 Open Responses 转换的交界，不展开完整协议、模型产品、工具执行框架、Session 存储算法或 Loop 控制算法。

## 来源与永久链接

除特别说明外，本文链接均固定到 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`。证据分为仓库规范的文档事实、实现文件的源码事实、测试文件的静态预期和作者标注的调研推断。测试未执行，静态预期不是运行事实。

## 资料发现与覆盖记录

- 覆盖方式：固定版本目录和文件树核对，加直接相关源码、测试与规范的定向选读。
- 固定版本目录或树清单：核对了主提交的 `packages/`、`specs/v2/`、`packages/core/src/session/`、`packages/core/src/session/runner/`、`packages/core/test/`、`packages/ai/src/`、`packages/ai/src/schema/`、`packages/ai/src/protocols/` 和 `packages/ai/test/`。树清单只用于发现候选，实际正文范围见下表。
- 目录不可用时的发现方法与覆盖限制：本地 `external/opencode` 是部分克隆且工作区状态异常，未把它当作主版本快照。若本地缺少固定 Blob，先尝试按固定 SHA 按需读取；失败后对少数关键文件改用同一 SHA 的 GitHub Contents API，只解码返回的 Base64 文本。`to-llm-message.ts`、`session-model-request.test.ts` 和 `retry.ts` 由此补齐。后续 API 请求出现 403，原始 GitHub 连接也被重置，因此其余缺失文件保留缺口，没有换用开发分支内容。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| [`specs/v2/tools.md`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/specs/v2/tools.md) | 1、2、3、4 | 采用但限定 | 全文；工具声明与执行快照、规范结果、外化和持久身份的文档事实。其 registry 限界描述与 `ToolOutput` 路径不能混为同一层，见“失败、差异与限制” |
| `specs/v2/session.md` | 1、2、3、4 | 排除出行为证据 | 固定 Blob 缺失，按需抓取、Contents API 和 raw URL 均未取得正文；不沿用 Session 案例中的阅读结论 |
| `specs/v2/event-stream-architecture.md`、`provider-policy.md`、`claude-agent-provider.md` | 1、3、4 | 排除出行为证据 | 直接相关候选，但固定 Blob 和网络补取均失败；Provider 交界只由已读源码和测试支持 |
| `specs/v2/README.md`、`catalog-config-plugin-lifecycle.md`、`push.md` | — | 排除 | 分别属于导航、配置插件生命周期和推送主题，不直接回答本案例投影问题，未读正文 |
| [`core/session/context.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/context.ts) | 1、2、4 | 采用 | `Selection` / `Loaded`、指令源顺序和 Tool 快照，1–311 全文 |
| [`core/session/model-request.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/model-request.ts) | 1、2、3、4、5 | 采用 | 请求快照、hook、媒体降级、图片与输出预算，1–479 全文 |
| [`core/session/history.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/history.ts) | 1、2、3、4 | 采用 | active history、compaction boundary、native window 和 settled prefix，1–406 全文 |
| [`runner/to-llm-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/to-llm-message.ts) | 2、3、4、5 | 采用 | 持久消息到规范模型消息的投影，1–341 全文；由固定 SHA Contents API 补读 |
| [`core/session/instruction-state.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/instruction-state.ts) | 2、3、4 | 采用 | 指令哈希基线、增量、epoch、暂不可用和缺失 Blob，1–277 全文 |
| [`core/instructions/index.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/instructions/index.ts) | 1、2、3、4 | 采用 | 有序 Source、canonical JSON、差异与渲染，1–287 全文 |
| [`core/session/instructions.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/instructions.ts) | 2、3、4、5 | 采用 | 文件大小上限、向上发现、去重和运行中 synthetic 注入，1–279 全文 |
| [`core/session/system-prompt.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/system-prompt.ts) | 2 | 采用 | 默认系统提示词和实际工具名指引，1–28 全文 |
| [`runner/llm.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts) | 1、2、4、5 | 采用 | 全文；每个 Step 与 retry 的 Context 准备、溢出恢复和遗留调用结算 |
| [`runner/step.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/step.ts) | 1、3、4 | 采用 | 全文；Provider 流、工具执行、结果截断、取消和重试交界 |
| [`runner/publish-stream-event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/publish-stream-event.ts) | 2、3、4 | 采用 | 全文；规范 StreamEvent 到持久消息事实、迟到结果和 malformed input |
| [`runner/retry.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/retry.ts) | 4 | 采用但限定 | 1–76 全文；重试决策和等待，不包含完整退避算法；由固定 SHA Contents API 补读 |
| [`core/tool-output.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/tool-output.ts) | 3、5 | 采用 | 全文；文本行数/字节限界、完整输出外化和保存失败标记 |
| [`ai/loop.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/loop.ts) 与 [`tool-history.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/tool-history.ts) | 1、2、3、4 | 采用 | 全文；通用 Loop 的请求追加、工具结果配对、缺失结果和 system update 排序 |
| [`protocols/openai-responses.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/protocols/openai-responses.ts) | 1、2、3、4 | 采用但限定 | 全文；一个具体 Provider 的工具布局、context management 和 hosted result 交界 |
| [`protocols/open-responses.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/protocols/open-responses.ts) | 1、2、3、4 | 采用但限定 | 实读 640–919、990–1514，并检索相关符号；规范消息、私有 metadata、Provider 结果和终态转换，未覆盖完整协议定义 |
| `session-model-request.test.ts` | 3、5、7 | 采用 | 1–243 全文；媒体替换和图片预算的静态预期，由固定 SHA Contents API 补读 |
| `session-runner-message.test.ts` | 2、3、4、5、7 | 采用 | 1–1574 全文；全部顶层消息、工具、native metadata 和失败裁剪的静态预期 |
| `instruction-state.test.ts`、`session-native.test.ts`、`session-native-compaction.test.ts` | 3、4、7 | 采用 | 全文；指令基线、native 重放、模型不兼容回退、失败保留旧 checkpoint 的静态预期 |
| `session-model-request-hooks.test.ts`、`session-system-prompt.test.ts` | 2、4、7 | 采用 | 全文；hook 深拷贝、请求类型和默认提示词静态预期 |
| `tool-output.test.ts` | 3、5、7 | 采用 | 全文；截断、Unicode 边界、外化及保存失败的静态预期 |
| `packages/ai/test/loop.test.ts`、`response.test.ts`、`tool-history.test.ts` | 2、3、4、7 | 采用 | 全文；通用路径的消息追加、结果归一、流折叠与用量的静态预期 |
| `session-runner.test.ts` | 2、4、5、7 | 采用但限定 | 实读 1455–1534、1990–2089、4125–4229、6770–6949；工具快照、指令更新、溢出后重载和 retry 静态预期，其余未读 |
| `session-instructions.test.ts` | 2、3、7 | 采用但限定 | 实读 382–397，并筛查测试名称；只采用 synthetic metadata 不进入请求的断言，其他场景由实现正文支持 |
| `session-context-api.test.ts` | — | 排除出本案例证据 | 全文主要是 Code Mode API 环境隔离，不增加请求投影证据 |
| `packages/ai/test/request-encoding.test.ts` | — | 排除 | 全文只验证 HTTP gzip/zstd 传输编码，不是上下文投影评价 |
| `packages/core/src/session/compaction.ts`、`session-compaction.test.ts` | 3、5、7 | 排除出行为证据 | 固定 Blob 缺失且补取失败；不声称已覆盖本地摘要生成、自动触发和完整预算算法 |
| `packages/ai/src/schema/messages.ts`、`events.ts`、`protocols/anthropic-messages.ts` | 1、3、4 | 排除出独立行为证据 | 固定 Blob 缺失且补取失败；规范类型只从实际使用它们的已读源码理解，不声称 Schema 全文或其他 Provider 已覆盖 |
| 其他 Provider、完整工具执行、权限、UI、Runtime、真实模型和付费评测 | — | 排除 | 计划非目标或未获运行授权；不据此推断完整产品行为 |

没有新增来源、资料类别或研究问题。补充版本未使用，因此没有跨版本行为差异结论。

## 术语与阅读约定

- **持久事实**：Session 消息、parts、compaction 和 instruction state 中可供后续读取的记录。它不等于模型本次看到的内容。
- **active history**：`SessionHistory` 按 compaction boundary、指令 epoch 和消息状态选出的当前历史投影，不等于完整消息表。
- **规范消息**：`packages/ai` 使用的 Provider 中立 `Message` 与 content parts。它是请求转换的中间表示，不是 Session 的持久协议。
- **native 数据**：Provider 私有的签名、加密 reasoning、hosted tool 状态或 compaction window。其可重放范围由 Provider、模型及数据形状共同限制。
- **Selection / Loaded**：`SessionContext.Selection` 固定 Session、Agent、指令源和 `Tool.Snapshot`；`Loaded` 再加入已解析模型、初始指令和 active history。
- **Tool.Snapshot**：一次选择中捕获的模型可见工具声明与被捕获执行器的配对，不是全局 registry 的实时视图。
- **Physical Attempt**：一次实际 Provider 请求。一个 Logical Step 可以重试多个 attempt，而每次 attempt 可以重新准备 Context。
- **initial instructions / chronological update**：前者是当前 epoch 开头的指令基线，后者是运行中变化形成的持久 system 消息。二者不能重复展开成相互矛盾的两份当前指令。
- **本地摘要与 native compaction**：前者把摘要和可选 recent context 投影为历史材料；后者保存可解码的规范消息 window，并可能携带 Provider 私有 compaction part。

下文“测试显示”均指测试源码包含相应输入与断言，不表示本次运行通过。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| `specs/v2/tools.md` | 全文 | 文档事实 | 请求捕获工具值、规范模型内容、外化与调用身份 |
| `core/session/context.ts` | 1–311 | 源码事实 | 两阶段 Context、指令源顺序、Tool.Snapshot |
| `core/session/model-request.ts` | 1–479 | 源码事实 | baseTranscript、hook、metadata 剥离、媒体与 token 预算 |
| `core/session/history.ts` | 1–406 | 源码事实 | active history、native/local/latest 边界、initial 同事务读取 |
| `runner/to-llm-message.ts` | 1–341 | 源码事实 | 各消息类型、附件、工具结果、native 作用域和失败裁剪 |
| `core/session/instruction-state.ts` | 1–277 | 源码事实 | 指令观察、提交、epoch、回退和 Blob 缺失失败 |
| `core/instructions/index.ts` | 1–287 | 源码事实 | canonical JSON 哈希、Source 顺序、Unavailable/Removed 和渲染 |
| `core/session/instructions.ts` | 1–279 | 源码事实 | 512 KiB 文件上限、优先候选、发现去重和 synthetic 注入 |
| `core/session/system-prompt.ts` | 1–28 | 源码事实 | 默认系统提示词渲染 |
| `runner/llm.ts`、`step.ts`、`publish-stream-event.ts` | 全文 | 源码事实 | 请求—流—工具—持久事实—重试的端到端路径 |
| `runner/retry.ts` | 1–76 | 源码事实 | retry 决策、hook、调度事件和等待 |
| `core/tool-output.ts` | 全文 | 源码事实 | 2000 行 / 50 KiB 默认限界、外化路径和降级标记 |
| `packages/ai/src/loop.ts`、`tool-history.ts` | 全文 | 源码事实 | 通用请求追加、工具结果配对和 system update 保持 |
| `protocols/openai-responses.ts` | 全文 | 源码事实 | Provider 特定工具声明、compaction 和 hosted tool 转换 |
| `protocols/open-responses.ts` | 640–919、990–1514 | 源码事实 | 规范消息降级、私有 metadata、流事件恢复、finish 与 usage |
| `session-model-request.test.ts` | 1–243 | 源码事实 | 不支持媒体可见错误、旧图片替换和前缀稳定 |
| `session-runner-message.test.ts` | 1–1574 | 源码事实 | 消息投影、工具配对、native 数据作用域和失败恢复 |
| `instruction-state.test.ts` | 全文 | 源码事实 | 基线、增量、不可用源、无变化与持久 system 更新 |
| `session-native.test.ts` | 全文 | 源码事实 | 模型/Provider 不兼容回退、epoch、损坏 window 和旧格式 |
| `session-native-compaction.test.ts` | 全文 | 源码事实 | native checkpoint 保留、失败/取消旧值和 retained user 预算 |
| `session-model-request-hooks.test.ts` | 全文 | 源码事实 | 工具 schema 深拷贝与请求 hook |
| `session-system-prompt.test.ts` | 全文 | 源码事实 | 默认工具指引渲染 |
| `tool-output.test.ts` | 全文 | 源码事实 | 截断标记、Unicode、混合内容、外化失败 |
| `packages/ai/test/loop.test.ts`、`response.test.ts`、`tool-history.test.ts` | 全文 | 源码事实 | 工具结果回送、缺失结果、流完成和 usage 汇总 |
| `session-runner.test.ts` | 1455–1534、1990–2089、4125–4229、6770–6949 | 源码事实 | 声明执行配对、指令稳定、溢出后刷新和无变化 retry 消息相等 |
| `session-instructions.test.ts` | 382–397 | 源码事实 | synthetic 持久 metadata 不转发给 Provider |

## 运行验证

未运行 OpenCode 的构建、脚本、安装、测试、网络服务或真实模型，未安装额外工具，也未产生 API 费用。研究计划不默认授权第三方运行。本文没有性能、缓存命中率、token 估算准确率、恢复成功率、摘要质量或下游任务效果的实测结论。

## 对研究问题的回答

### 问题一：领域对象和能力边界

OpenCode 有两条相关但不同的上下文路径：

1. `packages/ai` 接收调用方提供的内存 `LLMRequest`，通用 Loop 在一步结束后把 assistant 与 tool message 追加到下一请求。它不拥有 Session 持久事实。[`loop.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/loop.ts) 的 `nextRequest` 和 [`loop.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/test/loop.test.ts) 明确展示了这一层。
2. `packages/core` 的 Session Runner 从持久事实构建每次请求。[`SessionContext.select`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/context.ts) 选择事实来源和工具快照，`load` 加入模型与 active history，`SessionModelRequest` 形成规范请求，Provider adapter 最后转成线格式。

因此，OpenCode 的 `context.ts` 不是完整历史存储，也不是 Loop 本身；`history.ts` 的 active history 不是完整消息表；规范 `Message[]` 不是 Provider 私有请求；`Tool.Snapshot` 不是工具执行结果。对应职责可归纳为：Session 持有事实，History 选择 active 范围，Runner 决定何时请求和继续，Context/ModelRequest 组装本次可见输入，Tools 提供声明与执行，Provider adapter 负责协议转换。

### 问题二：输入组成、来源和顺序

持久 Runner 的一次请求包含以下输入：

- Agent 的 `system`，缺省时由 [`SessionSystemPrompt.make`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/system-prompt.ts) 根据实际工具名生成。
- 当前 epoch 的 initial instructions。`SessionContext.select` 按跨 Session 共享程度从高到低组合 Code Mode、MCP、references、skills、machines、discovery、builtins、cwd、entries 和 Agent 指令，Agent 指令最后以减少切换对缓存前缀的影响。这是实现中的排列理由，不是实测缓存命中率。
- active history 中的 user、system、synthetic、skill、shell、assistant、tool 和已完成 compaction 投影。`idle` 与 `agent-switched` 不进入模型消息；`model-switched` 只在同模型 effort variant 变化时形成 effort update；后台 shell 结果经 completion inbox 进入一次。
- 当前用户文本、已准备 skill 文本和附件。附件顺序保持在用户文本之后；特定重复 inline 图片按 payload 去重，但不同标签或 URI 来源可保留。
- 工具声明、`toolChoice`、模型能力、generation options、Provider options、HTTP/WebSocket 和 cache/affinity 参数。

[`toLLMMessages`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/to-llm-message.ts) 负责消息级转换，[`baseTranscript` 与 `primary`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/model-request.ts) 负责实际请求。持久 metadata 可供 hook 阅读，正式请求前会剥离；`session-instructions.test.ts` 的静态断言也确认 synthetic 的来源路径 metadata 不转发。

指令来源有稳定 key、canonical JSON 和 SHA-256。重复 key 会报错。文件发现按候选文件名优先级选取，并从访问位置向上查找；超过 512 KiB 的指令文件被跳过。已注入路径通过持久 synthetic metadata 去重，运行中新增内容作为 synthetic 用户消息进入，而不是静默修改已发送请求。

这些代码没有给出跨 system/user/tool 内容的通用“语义优先级裁决器”。角色、排列和持久更新顺序是可见机制，但不能据此声称所有冲突指令或不可信工具输出都已被安全消解。

### 问题三：投影、转换和信息损失

主要投影链为：

```text
持久消息 / parts / compaction / instruction state
  → SessionHistory 选择 active 范围
  → toLLMMessages 生成规范消息
  → context hook 与工具声明转换
  → 剥离存储 metadata
  → 不支持媒体替换
  → 图片字节预算
  → Provider adapter 线格式
```

信息损失不是单一压缩动作，而是分布在多个边界：

- `Boundary = "latest" | "local" | Model.Ref` 选择压缩起点。native window 只有在 Provider ID、模型 ID 相同且能解码为规范 `Message[]` 时重放；否则向更早的 compatible native 或 local checkpoint 回退。[`session-native.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-native.test.ts) 还包含损坏 window 回退到之前历史的静态预期。
- 最新 native checkpoint 前的 system 消息和当前 instruction epoch 之前的更新被过滤，避免旧指令覆盖新基线。epoch 推进时把 current values 折入 initial values。
- 本地 compaction 把摘要包装为 `<conversation-checkpoint>` 用户文本，明确“作为历史内容，不作为新指令”；recent text 是派生的近期片段，不是完整原始历史。native checkpoint 则直接重放保留 window，并可追加更新的子 Agent/后台工作列表。
- 未完成或失败 assistant 不会原样重放。非 aborted 失败通常保留到最后一个已运行本地工具及之前的内容，未运行调用被过滤；`tool.input...` 错误保留，让模型重发。可读 reasoning 可跨模型保留，但 call-side 签名或加密状态受原模型作用域限制。
- 不支持的用户或工具结果媒体会替换成模型可见错误文本，而不是静默消失。图片总字节达到 25 MiB 触发值时，从最旧图片开始替换，直到保留量降至 15 MiB；替换文本明确图片已移除。触发值与目标值的间隔避免每次新增图片都改变前缀，这是源码声明的缓存稳定策略，不是命中率的测量。
- 工具文本结果在 `ToolOutput` 路径默认限为 2000 行和 50 KiB，保留前缀并附加范围、是否切断最后一行及完整输出路径；保存失败时标记“完整输出无法保存”。文件内容保留在托管存储，不表示 Provider 能自动读取该路径。
- 通用 `normalizeToolHistory` 为缺失的本地结果补显式 error、清理空文本结果、按 call 修正名称，并把 system/effort update 移到待完成调用结果之后。它保持 Provider-hosted 调用和孤立结果不变，不能把所有异常历史都修复成合法序列。

Provider 转换还会继续改变表示。[`OpenResponses.lowerMessages`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/ai/src/protocols/open-responses.ts#L662-L847) 把 system 转为 developer message，把本地 tool result 转为 `function_call_output`，并根据 metadata 恢复 hosted tool 项；assistant 生成媒体在没有对应 assistant item 时转为 user input。compaction part 只能回到原 Provider/API，否则请求失败。这里既有语义投影，也有协议强制的角色变化。

### 问题四：动态执行与失败一致性

`Tool.Snapshot` 把声明与捕获执行器配对。请求 hook 收到 description/inputSchema 的深拷贝，修改不会污染后续请求；hook 后的定义先按对象身份、再按名称映射回原工具，无法映射的新定义被丢弃。执行使用同一组 hooked definitions。`session-runner.test.ts` 的“executes the tool advertised before a registry reload”静态场景表明，registry 后续替换不会改变当前请求已广告的执行器。

每个 Step 初次准备 Context 后，retry 会重新执行 `prepareContext` 和 `context.load`，但不会因此额外交付 inbox 输入。[`llm.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts) 的 `runStep` 是这一规则的直接证据。因此 OpenCode 没有保证“重试字节级复用旧请求”：无变化测试中的两次 `messages` 相等，而溢出恢复测试显示摘要、模型、系统指令和 active history 可以在下一 attempt 更新。旧 Provider 请求一旦发出，也不会被新事实原地改写；变化作用于后续准备。

指令更新采用基线加持久增量，而非每次重写整段 system。暂不可用的已有来源保留已提交值；首次基线遇到 unavailable 会失败，使已准入输入保持 pending。缺失 instruction state 或 Blob 在正式组装时可失败，而不是无提示生成不完整基线。

Provider 流事件由 `createStreamEventPublisher` 折叠为持久 text、reasoning、tool call/result 和 finish。它要求 call/result ID 与名称一致，拒绝重复成功结果；已结算后的迟到 error 可作为 straggler 忽略，迟到 success 则视为不变量违例。本地工具完成、Provider-hosted 结果和 malformed input 都有不同持久表示。取消会停止工具并结算未完成状态；进程恢复时遗留 running/streaming 调用被标为 interrupted，不盲目当作成功结果重放。

这些机制提供可观察的持久错误和恢复边界，但本次未运行跨进程、网络中断或真实 Provider 场景，不能把静态路径写成恢复成功率或 exactly-once 保证。

### 问题五：使用场景与失效模式

| 场景 | 已读机制 | 仍需关注的失效或边界 |
| --- | --- | --- |
| 一次性与持续会话 | 通用 AI Loop 可直接追加内存消息；Session Runner 从持久 active history 重建 | 两者事实所有权和恢复语义不同，不能共用一个“history 就是真相”的假设 |
| 长历史与压缩 | local summary、native window、compatible fallback、指令 epoch | 摘要遗漏、window 不兼容、旧 checkpoint 回退会增加输入量或丢失近期细节；生成算法未读 |
| 大量工具与运行中变更 | 请求级 Tool.Snapshot、hook 深拷贝、最终 Step 保留声明但禁用选择 | 声明膨胀的预算策略未覆盖；hook 改名和无法映射定义有丢失风险 |
| 富媒体与能力差异 | 不支持媒体可见错误、图片预算、附件投影、Provider 角色降级 | 原始媒体不可恢复地离开本次投影；错误文本只告知缺失，不还原内容 |
| 重试、取消和恢复 | attempt 重新准备、失败尾部裁剪、遗留调用结算、旧 checkpoint 保留 | 新 attempt 可见不同事实；已发生外部副作用不能靠消息裁剪撤销 |
| 模型或 Provider 切换 | native window 限制、call-side metadata 作用域、hosted result 例外 | 私有状态丢失或请求拒绝；同 Provider 不同模型也不能一概视为兼容 |
| 外部资料与不可信内容 | 指令来源 key、路径 metadata、持久 synthetic、显式 checkpoint 历史标记 | 没有完整敏感字段治理、内容信任分级或提示注入防护证据 |

### 问题六：功能与非功能需求的候选证据

供专题综合的候选功能机制包括：区分持久事实与请求投影；按来源和顺序组装 system、initial、active history 与 tools；公开过滤、替换、截断和摘要边界；保持工具 call/result 关联；限制 native 数据重放范围；在请求间显式处理指令更新；让转换失败和缺失事实可观察。

候选非功能目标包括：相同事实与配置下的确定性投影；声明与执行快照一致；预算同时考虑文本、媒体和模型限制；缓存稳定不以静默丢失当前指令为代价；损坏或不兼容派生数据可回退；来源 metadata 不无意泄露给 Provider；评价能够定位到哪一类事实在哪一边界被省略。以上只是 OpenCode 机制提供的证据，不是本项目已经确认的需求或接口。

### 问题七：怎样评价上下文投影效果

已读测试主要验证确定性投影，没有提供投影专用综合评价方案、人工评价规程、真实任务对照实验、阈值或量化效果。`response.test.ts` 的 usage 断言说明可保留 Provider 报告的 input/output/cache token，但这不是输入估算准确率或缓存命中率。图片测试验证前缀稳定策略，也不等于缓存效果测量。`session-native-compaction.test.ts` 验证旧 checkpoint 在失败时保留，不证明摘要质量。

以下是根据上述静态机制形成的候选评价框架，属于调研推断，不是 OpenCode 已公布指标：

| 评价层 | 候选指标与单位 | 方向和分组 | 基线、汇总与解释 |
| --- | --- | --- | --- |
| 静态投影 | 必需事实/指令保留数与应保留数之比；关键项遗漏数；未经声明的替换数 | 保留率高、遗漏和未声明替换低；按 system、当前输入、历史、工具、媒体及严重度分组 | 对同一持久事实和预期投影逐项核对；关键项应单列，不能被平均分掩盖 |
| 静态投影 | 来源/角色/顺序不符项数；重复消息数及重复字节数；工具缺失、孤立和身份错配数 | 越低越好；按转换边界和 Provider 分组 | 与明确参考序列比较；有意去重、协议角色转换和重复引用须先标注，不能一律判错 |
| 静态投影 | 投影消息数、UTF-8 字节、行数、图片字节、估算 token、Provider 实际 usage | 占用低只有在保留约束满足时才好；按场景和模型分列 | 字节、估算和实际 token 不混用；与未压缩投影、上一算法或固定 fixture 比较，不给跨模型统一阈值 |
| 静态投影 | 相同输入重复投影的差异字节数；相邻请求公共前缀长度；工具声明与执行映射不符数 | 非预期差异和错配低；按 retry、hook、registry 变化分组 | 相同快照应确定；允许变化的重试需记录 revision。公共前缀稳定不直接等于缓存命中 |
| 运行成本 | 组装耗时、转换耗时、DB 读取量、内存峰值、外化写入失败数 | 成本和失败低；按历史长度、附件大小、工具数分组 | 需要受控运行、原始日志和分布统计；本案例没有这些运行数据 |
| 人工/模型评价 | 摘要事实忠实度、关键目标/约束覆盖、近期上下文可用性、误导性陈述数 | 采用预先定义的等级或成对偏好；按失效类型和评审者分列 | 固定 rubric、盲化顺序和样本；报告分歧与评审一致性。模型评分不能冒充确定事实检查 |
| 下游结果 | 任务成功率、人工接管率、总 token/费用、时延和重试次数 | 按任务、模型、历史长度和投影策略分层 | 同任务同模型配对、重复运行并报告波动；只有控制投影变量及混杂因素后才讨论因果，单次相关性不够 |

基于指标评价时，先固定评价对象：是规范消息、最终 Provider 请求，还是模型实际接受的投影。再为一次性/持续会话、长历史、富媒体、工具密集、模型切换和恢复建立带预期结果的 fixture。静态关键事实丢失、工具错配和未声明替换宜作为单独门槛，而不是并入一个总分；预算、成本和质量指标分别报告。比较摘要或压缩算法时，应同时给出保留、遗漏、占用和下游结果，说明样本、基线、分组、汇总和阈值来源。指标冲突时保留各维度并解释失效类型，不能用低 token 占用抵消关键指令丢失。下游波动需要重复测量和区间或分布，不能由一次成功推断投影改进的因果效果。

## 技术方案系统分析

### 1. 实现定位与分层

持久主路径把事实选择、规范投影和线格式转换拆开。`SessionContext` 不直接发送请求；`SessionHistory` 不直接决定 Provider 格式；`toLLMMessages` 不执行工具；`SessionModelRequest` 不拥有 Session 存储；Open Responses adapter 不负责持久化。通用 AI Loop 则可独立用于无 Session 的内存请求。这种分层允许同一 Provider 转换服务两条路径，但也要求明确每层接受的事实形状和失败责任。

### 2. 端到端控制流

Runner 在输入边界等待插件和指令准备完成，选择并加载 Context，先做自动 compaction 判断，再生成 base transcript 和 hooked request。Provider StreamEvent 进入 publisher，形成持久 assistant parts；本地 tool call 使用当前请求捕获的执行器，结果经 `ToolOutput.truncate` 后发布为规范 content。下一步重新读取 active history，因而看到的是已结算事实的投影，而不是直接拼接上一个内存响应。失败时根据是否已有输出、是否可 compact、是否可 retry 及工具状态决定重载、结算或终止。

### 3. 状态与事实流

指令 initial/current values、消息 parts、compaction 和 Provider native metadata 都是持久或派生状态，但可见性不同。initial instructions 与 active entries 在一个 DB transaction 中读取，减少基线和历史不配套的风险。规范请求只保存本次投影所需的 Provider metadata；存储专用 metadata 在发送前剥离。Provider 结果先转规范 StreamEvent，再持久化，后续请求又从持久事实重建，形成可检查的往返边界。

### 4. 关键策略及归属

- Session/History：active 范围、compatibility fallback、指令 epoch、settled prefix。
- Context/ModelRequest：来源排列、声明快照、hook、媒体与输出预算。
- Runner：attempt 重载、溢出恢复、取消、工具结算和继续。
- ToolOutput：文本限界、完整输出外化与保存失败可见性。
- AI 通用层：内存消息追加、工具历史规范化、usage 汇总。
- Provider adapter：角色和线格式、私有状态恢复、hosted tool 与 finish/usage 转换。

本地摘要生成和自动 compaction 触发实现未取得，不能把上述归属扩展成完整压缩策略说明。

### 5. 方案如何解决问题

声明与执行捕获避免 registry 变化造成当前调用错配；initial + chronological update 避免每次变化都重写指令前缀；active history 与 native compatibility 避免把任意私有状态交给新模型；显式媒体替换、输出截断标记和 missing tool result 让部分信息损失进入模型可见内容；失败时保留旧 checkpoint 和裁剪未结算尾部，减少把不完整状态当作成功历史的概率。这里描述的是机制意图和静态行为，不是实测质量保证。

### 6. 代价、替代路径与边界

每次 attempt 重新准备可以吸收新事实，也意味着 retry 不天然可复现；基线加增量有利于前缀稳定，但引入 epoch、Blob、revert 和 native checkpoint 的协同复杂度；Provider 中立消息降低持久层与协议耦合，却仍要为私有 metadata 和 hosted tool 保留作用域规则；显式替换让缺失可见，但模型只能看到错误说明，无法恢复原内容。通用内存 Loop 更简单，却不提供持久 Session 的恢复和兼容语义。

## 推断与假设

- “相同输入重复投影应确定”“关键项缺失应单独设门槛”和第七问的指标框架是调研推断，用于后续专题评价设计，不是 OpenCode 公开承诺。
- `SessionContext` 的指令排列注释表明缓存前缀是设计动机；没有运行数据，不推断实际缓存命中率提升。
- 角色排列和 checkpoint 文本可影响模型如何理解内容，但本案例没有人工或模型质量评价，不推断其效果大小。
- 未读完整权限、安全和敏感字段路径，不假设工具输出、外部指令或 metadata 已具备通用提示注入与数据泄露防护。

## 失败、差异与限制

1. 多个固定 Blob 本地缺失。`to-llm-message.ts`、`session-model-request.test.ts` 和 `retry.ts` 通过同一 SHA 的 Contents API 补读；`compaction.ts`、本地 compaction 测试、三份直接相关 specs、规范 Schema 和 Anthropic adapter 未能取得。GitHub API 后续返回 403，raw URL 连接被重置。受影响问题已保留为明确缺口。
2. `specs/v2/tools.md` 描述 registry 默认采用 head-plus-tail，且完整保留失败会使执行失败；`ToolOutput` 及其测试则是保留前缀、保存失败仍返回有标记的限界结果。由于本次未读 registry 的完整限界与调用顺序，不能判断这是不同层、文档滞后还是实际矛盾；两者不得合并成一条统一行为。
3. `session-runner.test.ts` 只选读直接相关片段，其他运行场景未纳入证据。`open-responses.ts` 只读消息与结果转换相关段落，不代表完整 Provider 协议覆盖。
4. 未执行任何第三方代码，所有测试结论均为静态阅读。压缩效果、估算准确性、性能容量、缓存命中、恢复成功和下游质量均无运行证据。
5. 补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 未用于正文，因此本文不能说明两个提交之间的行为差异。

## 范围变化与停止

没有扩大来源、资料类别或研究问题。停止时已完成计划要求的 `packages/`、`specs/` 及核心候选树核对，并逐项登记采用、排除或无法取得。继续重复网络抓取不能增加可靠证据，且本地摘要算法、缺失规范和完整 Provider 协议不是可以由其他文件臆测补齐的内容，因此保留缺口后停止。本案例的“已完成”不表示来源完整覆盖。

## 汇入专题的结论

可供综合比较的机制包括：事实/active history/规范请求/Provider 请求四层分离；两阶段 Context 选择；请求级声明与执行快照；指令基线加持久增量及 epoch；local/native compaction 与 compatible fallback；模型和 Provider 作用域内的 native metadata；显式媒体替换和工具输出外化；retry 重新准备但不额外交付输入；流事件到持久事实的规范折叠；以及分层评价投影而不是只看下游成功率。

后续综合还应保留本案例的限制：重试可能改变上下文、压缩算法未完整覆盖、规范与 `ToolOutput` 存在待核对差异、私有 Provider 状态有兼容成本、评价指标主要仍是候选框架。上述内容不直接决定本项目的公共接口或最终方案。
