# 取证索引

> 来源笔记写入 `docs/research/`，本文件只登记索引与覆盖情况，不复制来源笔记，不评价方案。覆盖方式与结论边界见 [`../../workflow/evidence.md`](../../workflow/evidence.md)，验收标准见 [`../../rubrics/evidence.md`](../../rubrics/evidence.md)。

## 来源与覆盖

| 来源 | 固定版本或读取日期 | 覆盖方式 | 实际阅读范围 | 未读与排除范围 |
| --- | --- | --- | --- | --- |
| [claude-code](../../../research/implementations/claude-code/agent-context.md) | 官方动态文档，2026-12-10 读取；无固定 commit | 官方目录筛查，加直接相关正文定向选读 | 英文官方目录；Context 窗口、压缩、缓存、监控用量、工具与结果、hooks、子代理、流式输入与中断、checkpointing、skills 等采用页面的正文 | 私有实现；Loop、Session、Tools、Runtime 的完整研究；完整权限与安全资料；SDK 配置、插件与 MCP 配置全集；动态文档与文章不能当作固定源码事实 |
| [codex](../../../research/implementations/codex/agent-context.md) | `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 固定版本路径核对 | `core/src/`、`session/`、`context/`、`context_manager/`、`history/`、`protocol/`、`prompts/` 等直接相关源码、测试源码与仓库文档 | `ContextManager` 实现、指令模板正文、`output-truncation` 与压缩预算算法、部分模型切换测试、完整 Provider 协议、工具执行框架、审批与 UI；未运行测试 |
| [deepseek-harness](../../../research/implementations/deepseek-harness/agent-context.md) | `841f76d3c51966375ebed9b25512ebce4ac02079` | 固定版本完整树筛查，加直接相关候选定向选读 | 完整递归树；`docs/`、`packages/core/`、`packages/context/`、`packages/compaction/`、`packages/spill/`、`packages/llm/` 与评价入口；系统组装、工作区指令、上下文压缩、外化、工具更新与恢复相关源码、测试和文档 | 包内部分测试与 Provider 完整实现；用户界面与外部协议；投影质量人工或模型评价及运行验证；本地复制与原文差异缺口 |
| [opencode](../../../research/implementations/opencode/agent-context.md) | 主版本 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 只核对元数据 | 固定版本路径核对 | `packages/core/src/session/` 与 runner、`packages/core/test/`、`packages/ai/src/` 与 schema、Open Responses 协议和直接相关测试 | 缺失固定 Blob 的规范、压缩实现与部分消息 Schema；补充版本未用于行为证据；完整 Provider 协议、工具执行框架、权限、UI、真实模型与运行验证 |
| [pi-agent](../../../research/implementations/pi-agent/agent-context.md) | `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 固定版本路径核对 | `packages/agent`、`packages/coding-agent`、`packages/durable`、`packages/ai` 与 `packages/evals` 中上下文投影、消息转换、压缩、工具声明变更、请求与恢复相关源码、测试和随仓库文档 | 九份 Blob 缺失；完整 Provider 协议；工具执行框架；Durable 调度与存储算法；`chord`、`codemode`、`mcp`、`tui` 等包；真实模型与投影评价运行验证 |

各来源 README 只用于定位和确认来源版本，不提供事实条目。各笔记中的推断与假设保留在原文“推断与假设”“失败、差异与限制”等小节，不在此重复。

## 事实条目与证据定位

| 编号 | 事实 | 类型 | 来源与证据定位 |
| --- | --- | --- | --- |
| E1 | Claude Code 的公开资料区分 Session 事实、Context 投影、Provider 请求和 SDK 事件流，不能用其中任一个观察面替代其余三者 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-context.md)“汇入专题的结论”1 |
| E2 | Claude Code 的 system prompt 默认在 Session 首次请求时记录并在恢复后复用，直到压缩；`snapshot:false` 可每次重建但会损失稳定记录并可能影响缓存；运行中修改指令的推荐路径是下一条用户消息或 hook 附加内容 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-context.md)“对研究问题的回答·问题四” |
| E3 | Claude Code 中工具执行期间发送的消息在工具调用结束后到达或另起 turn；中断前已发送但模型尚未读取的消息在中断响应结束后仍会送达；延迟工具声明的加载集合保持到相关发现消息被压缩 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-context.md)“对研究问题的回答·问题四”“问题三” |
| E4 | Claude Code 将压缩、定点摘要、外化到文件、路径引用与预览、工具延迟加载、媒体丢弃和子代理摘要区分为不同损失机制；原始 transcript 仍保留，摘要投影不等于完整历史，外化路径不代表模型已读取内容 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-context.md)“对研究问题的回答·问题三”“问题五” |
| E5 | Claude Code 的公开资料只支持分层评价投影：预算与规模变化是近似观察值，不能当作摘要保留率；关键事实保留和摘要质量需要人工或模型 rubric；已读资料没有提供完整指标集、人工评价规程或量化阈值 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-context.md)“对研究问题的回答·问题七” |
| E6 | Claude Code 的精确重试投影、内部 revision、取消快照和迟到结果策略没有公开证据；动态文档与官方文章不能当作固定版本源码事实 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-context.md)“基本信息”“技术方案系统分析” |
| E7 | Codex 把持久 rollout、宿主元数据、`ContextManager` 内存历史、`StepContext` 单次采样计划、`Prompt` 和 Provider 请求分成不同对象；持久化记录不全部成为模型消息，Provider 请求阶段添加的内容也不一定写回原始历史 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-context.md)“研究问题回答·1”“供专题综合的结论” |
| E8 | Codex 的请求输入包括带来源标注的基础指令、开发者与环境片段、用户输入和运行中补充输入、历史响应与工具结果、由当次路由计划决定的工具声明、模型能力与输出约束；模型切换指令在初始上下文组装中被显式优先处理 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-context.md)“研究问题回答·2” |
| E9 | Codex 的请求构造至少有两次投影：历史到模型输入的投影，以及 Provider 请求副本上的去重、移除内部字段和工具序列化；压缩产物是派生 replacement，包含显式保留项和摘要来源元数据，过长时截断并标记来源证据不完整 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-context.md)“研究问题回答·3” |
| E10 | Codex 的 `StepContext` 把模型设置、工具路由、环境等固定为一次采样快照，但普通重试在重试循环内重新捕获历史，因此重试不保证与第一次看到完全相同的历史；内容过滤后的 guidance 等新增事实可能进入后续尝试 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-context.md)“研究问题回答·4” |
| E11 | Codex 的模型切换可能先压缩旧上下文，窗口、模态、指令模板和能力差异都会改变投影；恢复只选最新可用压缩作为重放边界，最新压缩不完整时不能绕过它退回更早检查点 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-context.md)“研究问题回答·4”“5” |
| E12 | Codex 的内存接受、持久化写入和观察者通知可能分别失败或处于不同进度，记录过程不是单个事务；已读源码不能证明摘要语义质量、缓存命中或恢复成功率 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-context.md)“研究问题回答·4”“5”“7” |
| E13 | DeepSeek Harness 区分持久事实、当前可见历史、步骤组装结果、Provider 中立请求和 Provider 路由输入五类对象；`PromptAssembly`、历史替换、冻结请求与适配器投影的生命周期和所有者不同 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-context.md)“对研究问题的回答·问题一” |
| E14 | DeepSeek Harness 的系统指令按来源名称、作用域和稳定顺序组装，支持替换与退役提示；工作区指令另有预算、省略与截断记录，不覆盖系统、开发者和直接用户指令；运行时环境快照变化时追加并显式失效旧值 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-context.md)“对研究问题的回答·问题二”“问题三” |
| E15 | DeepSeek Harness 将过滤、截断、摘要替换、工具结果修剪、外化、跨会话引用保留、图片占位和永久图片省略分别记录，并保留原始结果或来源序号的关联；摘要仅处理文本，排除推理和工具调用 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-context.md)“对研究问题的回答·问题三” |
| E16 | DeepSeek Harness 的普通重试复用本步已捕获的模型选择、工具声明和系统组装，运行期间注入的消息进入下一请求；只有规范化后的上下文超限错误进入压缩恢复路径，且要求历史替换 generation 前进才允许重试 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-context.md)“对研究问题的回答·问题四” |
| E17 | DeepSeek Harness 的自动压缩要求异步摘要期间整个可见历史不变，取消优先且已提交的修剪或图片省略不回滚；模型切换前压缩失败会保留旧请求头并恢复已领取输入；组装遇到重复系统段、非法工具顺序或未定义插值变量时失败 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-context.md)“对研究问题的回答·问题四” |
| E18 | DeepSeek Harness 明确区分 UTF-8 字节、Unicode code point、消息与图片条数、估算 token 和 Provider 报告 token；静态评价对象包括组装前后系统段与工具声明、冻结请求、适配器投影、外化预览、压缩选区与摘要，不能用同一个上下文大小数值混比 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-context.md)“对研究问题的回答·问题七”“问题六” |
| E19 | OpenCode 区分持久事实、活动历史、规范请求和 Provider 请求；本地摘要将摘要包装为 checkpoint 用户文本并标明是历史材料，native compaction 重放保留 window 并可能携带 Provider 私有元数据 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-context.md)“对研究问题的回答·问题一”“问题三” |
| E20 | OpenCode 按来源和顺序组装系统、初始指令、活动历史与工具，使用指令基线与持久增量及 epoch 处理指令更新；工具声明与执行集合是不同对象，工具调用与结果保持关联，缺失或迟到结果有独立结算规则 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-context.md)“对研究问题的回答·问题二”“问题三”“问题四” |
| E21 | OpenCode 的每个 Step 在重试时重新准备上下文，但不额外交付输入；系统指令、模型、摘要和活动历史可能随 attempt 更新，因此不保证重试字节级复用旧请求，已发出的请求也不会被新事实原地改写 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-context.md)“对研究问题的回答·问题四” |
| E22 | OpenCode 的已读测试主要验证确定性投影和结构不变量；已读资料没有投影专用综合评价方案、人工评价规程、真实任务对照实验、阈值或量化效果，且压缩实现与多份规范因 Blob 缺失未覆盖 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-context.md)“对研究问题的回答·问题七”“资料发现与覆盖记录” |
| E23 | Pi Agent 把 Context 抽象为从事实与运行输入到单次模型请求的显式投影链，区分原始历史、运行快照、应用投影和 Provider 请求；编码代理层又在每次请求前从 Session 重新构造上下文 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-context.md)“对研究问题的回答·1”“4”“汇入专题的结论”1 |
| E24 | Pi Agent 把系统提示词和工具声明建模为有序修订而非只保存最终值；声明集合决定模型可见工具，运行时工具集合决定可执行工具，隐藏、强制提示与恢复重放采用不同转换 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-context.md)“对研究问题的回答·2”“4”“汇入专题的结论”2 |
| E25 | Pi Agent 将省略、替换、重排、合成、降级、截断和摘要作为可观察的投影操作；压缩只把摘要和保留后缀放入活动投影，原始条目仍在历史中；摘要输入省略思考内容并截断工具结果，普通重试会持久省略失败尝试 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-context.md)“对研究问题的回答·3”“4”“汇入专题的结论”3 |
| E26 | Pi Agent 区分普通重试、溢出恢复、模型切换和缓存等不同一致性分支；Durable 层通过固定上下文边界读取派生视图，增量视图与整读一致性有测试静态预期，但部分生成与压缩正文缺失，未补齐完整链路 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-context.md)“对研究问题的回答·4”“5” |
| E27 | Pi Agent 区分 Provider 报告用量与字符估算，记录估算锚点和编辑后失效；评价分为确定性结构检查、人工或模型语义评价、下游任务联合结果三层，已读资料缺少第二层和投影专用阈值的证据，下游文档配对评价不能归因为投影的因果效果 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-context.md)“对研究问题的回答·4”“6”“7”“汇入专题的结论”5、6 |

来源笔记中的推断与假设保留在原笔记的“推断与假设”“失败、差异与限制”两节，不在此重复。
