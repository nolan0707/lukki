# 证伪审查记录

- 审查对象：`docs/topics/AGENT-006-SDK-REQUIREMENTS/synthesis.md`（冻结版本）
- 参照：`docs/WORKFLOW.md`（综合 rubric、审查、需求基线）、`direction.md`、`questions.md`、`evidence.md`、`docs/research/implementations/*/agent-sdk.md`
- 方式：静态核对，抽查来源笔记中的章节名、对象名、字段与数值；未接收作者推理过程。

## 阻断项

### B1 测试注入点把 Claude Code 列为来源，与来源笔记和本综合另一处结论矛盾

- 引用原文：`synthesis.md` 第 105 行，“**测试注入点**：模型流函数、内存 SessionManager/Auth、临时设置、模拟服务器（Pi Agent、Codex、Claude Code）。”
- 违反的标准：`docs/WORKFLOW.md`“审查”第 1、2 项（结论没有证据支持；证据与结论矛盾）；综合 rubric“结论链接问题与证据”。
- 为什么阻断：Claude Code 笔记明确说“官方没有在本次已读页面中给出通用 SDK 测试替身；Python Transport 可自定义但被标为不稳定内部 API，不能据此宣布支持稳定的 fake transport”（`claude-code/agent-sdk.md` 第 190 行），未提及任何模拟服务器、模型流函数或内存存储注入点；同页第 94 行也写“Claude Code 无公开测试替身（Python Transport 不稳定）”。把 Claude Code 列入测试注入点既无来源依据，又与本综合自身结论冲突，会让下游误以为该来源提供了可依赖的测试替身。
- 建议处理：括号改为“（Pi Agent、Codex）”；若要保留 Claude Code，另写其实际交界（`spawnClaudeCodeProcess` 自定义进程启动、Python `Transport` 标为不稳定内部 API），并标明它们不构成稳定测试替身。

### B2 “Codex 未读 hook 提供方”在 Codex 来源笔记中不存在

- 引用原文：`synthesis.md` 第 92 行，“Claude Code Hooks 多条并行、按更严格结果合并、`onFailure: "block"` 可配置；Pi Agent 扩展与进程同权限；DeepSeek Harness 组合即信任边界；OpenCode 实例选择器不是授权隔离；**Codex 未读 hook 提供方**。”
- 违反的标准：`docs/WORKFLOW.md`“审查”第 1 项（结论没有证据支持）；综合 rubric“结论链接问题与证据”。
- 为什么阻断：五份来源笔记中只有 Claude Code 与 Pi Agent 出现 hook（检索 `hook` 仅命中这两份）。`codex/agent-sdk.md` 的“问题 4／4. 配置、扩展、错误与版本演进”只写配置覆盖、错误映射、兼容线索与未读的 TypeScript manifest／协议协商，未提到 hook 或 hook 提供方，也未把它列入未读缺口。该句断言 Codex 存在一个“未读的 hook 提供方”，属于没有证据的机制描述；对照来源时容易把不存在的来源做法带进设计阶段的扩展对照表。
- 建议处理：删除该分句，或改写为笔记实际支持的表述，例如“Codex 已读范围未涉及 hook 或扩展执行策略（笔记未提及其存在，不作为未读缺口）”。

## 建议项

1. **候选的适用条件不完整**：第 84—94 行多数候选只写“取舍”（代价），只有“入口形态”把适用条件指向来源小节，“取消与关闭”“恢复”用一句“取决于入口形态与协议”“恢复边界必须写明”带过。建议每个候选补一句适用条件（何种入口形态或场景下该做法成立），与代价、反例（第 96 行）并列，便于需求基线按条件取用。
2. **P 编号链接覆盖不全**：共用领域模型（第 9—20 行）与场景（第 47—57 行）逐条链接了 P 编号；但“失效与缺口”（第 71—78 行）、“解决方案域候选与取舍”（第 80—96 行）、“来源接口组织与扩展点”（第 98—105 行）未链接 P 编号。建议为每项失效与候选补上对应 P 编号，使“每项结论能回到问题与证据”可逐行核对。
3. **交互方表两处证据定位缺失或偏弱**：“运行时提供方”行 Pi Agent 写“进程内 packages 本身（无独立运行时进程）”但没有小节定位（其余来源均有）；“模型提供方”行 Claude Code 以 `api_error_status`（“3.”）作为对应方依据，`api_error_status` 是结果字段而非模型提供方交界面，建议改为说明 SDK 边界内与模型相关的配置/错误字段，或注明该来源没有独立的模型提供方交界面。
4. **OpenCode 的 ID 义务表述过强**：第 85 行“OpenCode 要求调用方提供 Session/message ID”。OpenCode 笔记第 142 行写 `session.prompt` 接受 `sessionID` 与**可选**消息 `id`，第 202 行写“无 ID 的相同文本不是幂等请求”。建议改为“Session ID 必需，消息 ID 可选；精确重试或核对准入事实时需调用方提供”。
5. **部分小节定位不精确**：第 16 行把 Claude Code“AskUserQuestion、Hooks defer”标为“4.”，这两项事实在笔记“3.”（第 167 行），“4.”只涉及权限顺序中的 `canUseTool`；第 16 行 Codex“审批 listener 与 app-server 反向请求”标“3.”“6.”，审批事实主要在“6.”（第 182 行）；第 33 行 Codex“扩展类型”标“1.”“4.”，扩展类型重导出在“1.”（第 119 行，依据 R5）。建议核对小节号，避免下游按错误小节回查。
6. **后续待办未按规范逐项写明三项要素**：`docs/WORKFLOW.md` 第 78 行要求后续待办“逐项写明来源（问题、需求限定或设计条目）、当前处置和重新纳入的条件”。现“未决问题与后续待办”（第 124—129 行）以段落列出缺口、链接修正、运行验证和相邻专题，只有部分条目带重新纳入条件（如“若后续获得运行授权”）。建议拆成逐项条目并补齐来源与当前处置。
7. **入口形态把“不构成调用外观”列为形态之一**：第 9 行“来源中出现四种：……以及不构成调用外观的组合包（DeepSeek Harness `sdk-minimal`）”，同一句里把非调用外观算作入口形态，表述自相矛盾。建议改为三种入口形态，另注 `sdk-minimal` 是运行时能力组合而非调用外观。
8. **`RunResult` 字段示意不完整**：第 14 行写 `RunResult { finalResponse, finishReason, events }`；DeepSeek Harness 笔记第 74 行说明它还包括 `sessionId` 与会话树通知（`notifications`）。建议补全或注明为示意字段。
9. **两域评价表的来源与推导边界**：第 109 行已说明 E01—E08 为本质推导（P11），但 E02 口径列写“（OpenCode 口径）”、E01 写“目标可为零”这类来自来源笔记的限定，建议在表中或表下注明哪些口径取自来源评价线索、哪些为综合推导，避免把来源线索读成项目已确认口径。

## 可执行证据

不适用。综合阶段产物未登记验证命令、用例或变异检查结果；本次审查为静态核对，未运行任何命令，未改动任何冻结产物。

## 汇总

- 阻断项：2
- 建议项：9
- 总体结论：综合在问题域与解决方案域分离、机制不冒充需求、交互方角色枚举与缺口标注、两域评价不虚报量化结论、范围与覆盖声明一致等方面基本成立，结论能回到 P01—P11 与来源笔记；但存在两处来源事实错误（测试注入点误列 Claude Code、Codex 不存在的“未读 hook 提供方”），属于“结论没有证据支持／证据与结论矛盾”，需按 B1、B2 修正后由作者逐条回应，阻断项闭环后才能进入需求基线。

## 作者回应与处理（作者：claude-code，2026-12-20）

- **B1 已修正**：`synthesis.md`“来源接口组织与扩展点—测试注入点”删除 Claude Code，改为 Pi Agent 的模型流函数/内存存储/临时设置与 Codex app-server-client 内联测试场景，并明确 Claude Code 没有公开稳定测试替身（`spawnClaudeCodeProcess` 是进程启动，Python `Transport` 是不稳定内部 API）。与第 94 行结论一致。
- **B2 已修正**：`synthesis.md`“扩展与信任”删除“Codex 未读 hook 提供方”，改为“Codex 已读范围未涉及 hook 或扩展执行策略，笔记未提及其存在，不作为未读缺口”。
- **建议项**：第 1、2、3、4、5、6、7、8、9 项均已采纳并在 `synthesis.md` 相应位置修改（候选补适用条件并补 P 编号链接；交互方表补 Pi 运行时定位与 Claude Code 模型提供方说明；OpenCode ID 义务改为 Session ID 必需、消息 ID 可选且用于核对；修正小节定位；后续待办拆成逐项条目并写明来源、当前处置、重新纳入条件；入口形态改为三种并注明 `sdk-minimal` 是组合包；`RunResult` 字段补全并标为示意；评价表注明 E02 口径取自 OpenCode 线索）。

阻断项剩余：0。
