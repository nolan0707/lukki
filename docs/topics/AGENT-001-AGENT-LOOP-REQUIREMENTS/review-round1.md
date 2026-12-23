# 证伪审查记录

- 审查对象：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/synthesis.md`（冻结 revision 1，sha256 `4a0c998a33eeff1008609cec44ccda51db1c3cd8edfd95943126238e7567ecd0`）
- 判据：`docs/rubrics/common.md`、`docs/rubrics/synthesis.md`
- 核对范围：冻结产物 `synthesis.md`、`evidence.md`、`questions.md`、`direction.md`（均 revision 1）；来源笔记 `docs/research/implementations/claude-code/README.md`、`codex/README.md`、`deepseek-harness/agent-loop.md`、`opencode/README.md`、`pi-agent/README.md`
- 工具检查：`./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS` 返回 `result: ok`，无阻断级诊断；仅一条 Advisory（当前阶段产物 `review.md` 尚未创建，即本文件）。机械项不重复列为阻断项，以下只判语义质量。

## 逐项核对结果

| 判据（synthesis rubric） | 结果 | 说明 |
| --- | --- | --- |
| 结论链接问题与证据 | 部分不满足 | 各节普遍标注 P、E 编号；E1—E48 与五个来源笔记逐条比对，绝大部分与原文一致。但有两处结论与所引证据相反（B1、B2），一处交互方无来源支持（B3），另有若干 E 引用与所述事实不对应（见建议项）。 |
| 共用领域模型的每个对象写明存在理由、必要性、身份与生命周期、关系和命名依据 | 满足 | 循环运行、Turn、Step、模型请求尝试、工具调用批次、循环事件、待处理输入七个对象均含六项字段（另列来源事实）。 |
| 没有以与来源同名或对齐作为设立或命名的理由 | 基本满足 | 设立理由均来自问题与来源缺口；Turn 的命名依据“名称是来源共有的工作单元词”以来源术语覆盖为理由，列为建议项 1。 |
| 问题域与解决方案域分开 | 满足 | 问题域写来源事实、失效与需求线索；解决方案域整节标注条件性，正确性不变量标为候选。 |
| 机制不冒充需求 | 满足 | 需求线索以可观察承诺为主；“功能与非功能需求线索”未引入具体实现结构。 |
| 候选有适用条件、代价与反例 | 满足 | 七行候选均含来源、适用条件、代价与反例，并另设“适用条件、代价与反例”段落。 |
| 交互方角色从来源事实识别，列出各来源对应方与证据定位，缺口照实标出 | 部分不满足 | 六类角色均有各来源对应方与 E 编号，缺口段与笔记一致；逐来源枚举表把 DeepSeek Harness 笔记中不存在的“审批/问题扩展”写成对应方（B3）。两处角色对应方表述不够精确（建议项 5、6）。 |
| 条件性内容按需 | 满足 | 解决方案域、两域评价均标注条件性；未把候选写成已确认设计。 |
| 覆盖范围不虚报 | 满足 | 取证缺口逐来源对应笔记“证据缺口与范围限制”“特定机制与证据缺口”，未把定向选读写成完整覆盖；“五个来源均无运行验证”与笔记一致。 |

逐条证据核对（摘要）：E1—E7 对应 Claude Code 笔记“基本 Loop 与停止条件”“消息与结果”“工具与权限交界”“输入、中断与退出”“公开方案的证据边界”；E8—E16 对应 Codex“定义与职责边界”“领域模型”“执行流程”“控制语义”；E17—E28 对应 DeepSeek Harness“定义与边界”“领域模型”“执行流程”“异常、重试、取消与并发”；E29—E38 对应 OpenCode“两层 Loop 与职责边界”“领域模型”“执行流程”“控制语义”；E39—E48 对应 Pi Agent“定义与职责边界”“领域模型”“执行流程”“控制语义”。除下文所列不对应处外，均与原文一致。

## 阻断项

### B1 “失败或废弃的尝试不进入后续历史”与 E21 相反，且与综合自身第 39 行矛盾

- 引用原文（`synthesis.md` 第 103 行，场景与调用过程第 3 步）：“流式响应以增量事件发布；成功后消息提交到历史，失败或废弃的尝试不进入后续历史（E21）。”
- 引用原文（`synthesis.md` 第 139 行，正确性不变量）：“只有提交成功的尝试内容进入后续历史（E21）。”
- 引用原文（`synthesis.md` 第 39 行，模型请求尝试·必要性）：“DeepSeek Harness 的 Attempt 有 start、chunk、end 事件，只有成功消息或失败 Attempt 先写入 Session 再发布 committed end（E21）。”
- 引用原文（`evidence.md` E21）：“流式 Attempt 发布 start、chunk 和 end；成功消息或失败 Attempt 先追加到 Session 再发布 committed end，无法写入时为 abandoned。”
- 违反的标准：`common.md` 阻断项 1（结论没有证据支持）、阻断项 2（证据与结论矛盾）；`synthesis.md` 阻断项“结论链接问题与证据”。
- 为何阻断：E21 明确把“失败 Attempt”与“成功消息”并列为先追加到 Session、再发布 committed end 的内容，只有无法写入的情况才是 abandoned。DeepSeek 笔记把“追加到 Session”作为“响应已经成为后续事实”的边界。综合第 103、139 行把“失败尝试”和“废弃（abandoned）”合并成“不进入后续历史”，与所引证据相反，也与自身第 39 行的复述相矛盾。综合处于问题域，需求基线会据此把提交边界写成“只有提交成功的内容进入历史”，而来源事实只支持“无法写入的 Attempt 被废弃”；“失败但已提交的 Attempt 是否参与后续模型历史”并未被来源说明。

### B2 “长度上限时是否执行本批工具在各来源不同”与所引三条证据全部相反

- 引用原文（`synthesis.md` 第 111 行，结果·受限结束）：“受限结束：达到最大步数、预算、长度上限或输出长度上限，结果可区分（E2、E6、E23、E36）；长度上限时是否执行本批工具在各来源不同（E23、E36、E42）。”
- 引用原文（`synthesis.md` 第 181 行，追踪与未决问题）：“未决问题：长度上限时是否执行工具各来源不一致（E23、E36、E42），需求阶段登记为口径或待定；……”
- 引用原文（`evidence.md` E23、E36、E42）：E23“max-tokens 在同一 Turn 保持粘性且该 Step 不执行工具”；E36“通用 Loop 在输出长度上限时不执行该 Step 的工具；持久化 Runner 连续截断时尝试续写”；E42“为 length 时本批调用不执行而生成错误结果让模型重新发起”。
- 违反的标准：`common.md` 阻断项 2（证据与结论矛盾）；`synthesis.md` 阻断项“结论链接问题与证据”。
- 为何阻断：三条证据的结论完全一致——长度上限时不执行本批工具。OpenCode 持久化 Runner 的差异是“结算未完成工具”并尝试续写，不是执行本批工具；笔记没有其他来源在执行工具。综合自身第 158 行候选表也写“长度上限时不执行本批工具｜OpenCode、Pi Agent；DeepSeek 粘性 max-tokens”，与之自相矛盾。问题校准 P04 的“改变决策的答案”同样以“对长度截断时是否执行工具处理不同”为前提。把不存在的分歧登记为需求阶段未决问题，会让需求基线据此等待一个没有来源的分歧，或误以为部分来源会执行截断批次。

### B3 逐来源交互方表把 DeepSeek Harness 笔记中不存在的“审批/问题扩展”列为对应方

- 引用原文（`synthesis.md` 第 81 行，交互方与场景表）：“DeepSeek Harness | Agent 工厂与生命周期服务、Session（历史、事件、Inbox）、Tools 调度器、LLM 适配器、request-error 与审批/问题扩展、Assistant 流观察者 | E17、E19、E20、E21、E25、E26、E27”。
- 违反的标准：`common.md` 阻断项 1（结论没有证据支持）；`synthesis.md` 阻断项“交互方角色从来源事实识别，列出各来源对应方与证据定位”。
- 为何阻断：DeepSeek Harness 笔记全文没有出现审批、问题或 approval/question 相关内容，“审批/问题扩展”不属于该来源的事实。表中所列证据 E25 只涉及 `agent/request-error` 扩展，E26 是取消与 Inbox 保留，E17、E19、E20、E21、E27 均无关。该表声明“交互方逐个来源从来源笔记枚举”，这里列入了来源不存在的对应方；有据的“权限/问题”对应方只有 OpenCode（E33）和 Claude Code（权限系统，E3、E4）。应删去“/审批/问题扩展”，只保留“request-error 扩展”。

## 建议项

1. Turn 的命名依据“名称是来源共有的工作单元词”（第 24 行）以来源术语覆盖作为命名理由，接近 rubric 禁止的“以与来源同名或对齐作为命名理由”。建议改为说明语义（同一触发输入引起的一段模型—工具工作单元），来源 Turn 只作对照。
2. 第 21 行用 E30 支持 OpenCode 的 Turn 必要性，但 E30 描述执行 fiber、持久 claim 与唤醒合并，未涉及 Turn；OpenCode 笔记中的 Turn 由 durable Idle 消息划界，`evidence.md` 也没有对应条目。建议补一条 Turn 定义证据或换引。
3. 第 39 行“Pi Agent 没有 Attempt 概念（E45）”中的 E45 只说明无自动重试与整体超时，未提 Attempt；“没有 Attempt 概念”是从笔记领域模型的缺席推出。建议改为“Pi Agent 笔记未出现 Attempt 概念”并注明属笔记范围内未见，或删去 E45。
4. 第 58 行“终态事件后不保证没有迟到事件（E2、E21）”：E2 支持（`ResultMessage` 后仍可能有少量系统事件），E21 未说明终态后存在迟到事件。建议只引 E2。
5. 第 91 行模型提供方“重试与超时多数留在其边界或扩展层”：Codex 重试在采样请求层（E12）、OpenCode 重试在持久化 Runner 的重试模块（E35），按本综合的模型归属都在 Loop 侧，不在模型提供方边界。建议改为“重试策略因来源而异，位置见候选表”，避免与 E12、E35 冲突。
6. 第 95 行取消发起方的 DeepSeek 对应方写“Inbox 清空与 keepInbox”，这是取消后的效果，不是发起方；笔记中发起取消的是调用方的 abort/AbortController。建议写成“调用方 abort（默认清空 Inbox，可保留未开始输入）”。
7. 第 122 行“OpenCode 与 Pi Agent 选择不执行本批工具（E36、E42）”漏了 DeepSeek：E23 同样说明 max-tokens 的 Step 不执行工具。建议补上 E23，与前文口径统一。
8. Claude Code 笔记明确 SDK 的 Turn 是“一次模型输出及可能的工具执行和结果反馈”，并写明“这个公开 Turn 含义不能与其他源码项目的 Turn、Step 直接等同”；综合的 Turn 节没有登记这一口径差异。建议在 Turn 的来源事实或交互方缺口段注明。
9. 第 160 行事件候选的“来源”列包含 Codex，但 Codex 证据（E16）只说明 submission 有界、event 无界与 SSE 空闲超时，没有按来源保序或增量与提交分开的证据。建议核实该来源列，或在候选说明中限定 Codex 只支持终态事件与无界通道。
10. 第 105 行停止条件“步数或预算”中的“步数”只来自 Claude Code 的 `max_turns`（E2、E6），其计数单位是 Turn 而非 Step；综合已把 Turn 与 Step 分开。建议写明该限制计的是 Turn 还是 Step，避免进入需求时把两者混为一谈。

## 可执行证据

不适用。综合产物未引用用例结果、测试通过或变异检查结果，五个来源笔记均声明未运行验证。审查期间只读运行了 `./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS`（`result: ok`，无阻断诊断，仅一条“当前阶段产物 review.md 尚未创建”的 Advisory）和 `shasum -a 256` 核对 `synthesis.md`，sha256 与状态记录 `4a0c998a33eeff1008609cec44ccda51db1c3cd8edfd95943126238e7567ecd0` 一致。

阻断项总数：3
建议项总数：10
