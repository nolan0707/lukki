# 方案设计独立审查记录（第十四轮）

审查对象：`docs/topics/AGENT-006-SDK-REQUIREMENTS/design.md`（冻结版本，revision 8，sha256 `30a31a9c…6213`）、修订与审查回应记录 `design-revisions.md`（非正式设计正文，sha256 `d8dd2a08…35e9`）、`design-overview.excalidraw.md` 与 `design-overview.svg`（sha256 `58accd6c…4745`）、`design-system.excalidraw.md` 与 `design-system.excalidraw.svg`（sha256 `658a2022…5481`）、`contract-verification/AGENT-006-sdk/`；对照冻结需求基线 `requirements.md`（第 9 版，revision 9，sha256 `2884bdb6…8d9d3`）、`docs/rubrics/common.md`、`design-process.md`（R1—R7）与 `design-contract.md`（R8、R9、R15—R23）；只读取冻结产物与 rubric，未读取作者推理。

结论：**通过。** 第十三轮阻断项 B33 已闭环：两张图的源文件文本、Drawing JSON 与导出的 SVG 均写 `open(conversation, events)`、`resume(conversation, events, timeout)`、`shutdown(grace)`、`replace(successor, events)`，与 `contract.rs` 和设计正文一致；`design-system` 的措辞在源文件与 SVG 中一致为“承接该会话的操作与事件回传”。建议项 S54—S60 均已处理（S60 按前轮说明维持）。用户要求的两处结构调整已完成：DQ14 位于 DQ13 之后，DQ1—DQ14 编号连续、各小节要素完整；正文中的重复“外部依赖”子节已删除，只在文末保留一处并含原内容。未发现新的阻断项；本轮记录 3 项建议项（S61—S63），均为图源与导出的措辞/脚注差异和两处过程性文字，不影响契约与正文的一致性。`research-workflow check` 通过（result ok，diagnostics 为空）；`mutation-check.sh` 按指令未运行，记为“未复现”，只做静态核对。

## 阻断项

无。

## 建议项

### S61 `design-system` 图源与导出 SVG 有两处不一致：SVG 多一条脚注，一处措辞差一字

- `design-system.excalidraw.svg` 含文本“调用方只依赖对外契约；运行组件一侧只实现 Engine / ConversationChannel；调用方会话与内部会话实例分开”，而 `design-system.excalidraw.md` 的 Text Elements（第 43—85 行）与 Drawing JSON（第 100 行）均无此文本（全文检索 `design.md` 与源文件均无）。
- 源文件 `e007`（第 45 行）写“审批与回答方 / 收请求事件；用 Client/Conversation::respond 回复”，SVG 写“审批与回答方 / 收到请求事件 / 用 Client/Conversation::respond 回复”。
- 两处均与正文名称、语义不矛盾（脚注内容与 `design.md:818`、`:7` 一致），不构成 R22 的名称冲突；但源文件重新导出时会丢失脚注、措辞会回退。建议把脚注写回源文件（或在源文件删去对应理解依赖）并统一为同一措辞后重新导出。`design-overview` 的 77 条文本与 SVG 逐行一致，无此问题。

### S62 `design.md:889` 在正式正文中引用审查建议编号“（S49）”

`design.md:889`“……运行组件返回结构化错误并经公开调用路径保留到调用方的行为需在实现阶段测试（S49）”。内容本身是当前限制，不阻断；但“S49”是审查记录编号，与 `design.md:3`“本文件只保留正式设计与当前状态”的拆分意图略有出入。建议去掉编号，只保留限制陈述（记录位置已在 `design-revisions.md`）。

### S63 `design-revisions.md:127` 场景编号笔误“F05-S4—S06”

“S60：F05-S4—S06 观察侧断言仍在 `approver_answers_requests` 内”中的 `S06` 应为 `S6`。属非正式记录的笔误，不影响设计内容。

## 可执行证据

1. `cargo test -p agent006-sdk-contract --locked`（只读）：全部通过。二进制计数：单元测试 0、`caller_e2e` 1、`caller_roles` 7、`probes` 21、`use_cases_f01_f05` 53、`use_cases_f06_f10` 41、`use_cases_n` 18；场景用例 112，探针 21，与 `design.md:832`、`836`、`840`、`contract-verification/AGENT-006-sdk/README.md`、`contract-review.md` 末行一致。
2. `./target/debug/research-workflow check --topic AGENT-006-SDK-REQUIREMENTS`：`result: ok`，`diagnostics: []`；`design.md` revision 8 sha256 `30a31a9cebd4067030dc1a463695a448276ff534b90467381498f847e4f36213`、`requirements.md` revision 9 sha256 `2884bdb652e09dd06173d2d6cbd2c6388acb10ad1454c0fb031981428bed98d3`，与冻结记录一致。`state/state.json` 的 `freeze-design-8` 为 revision 70，当前 revision 71 由 `record-review-13` 产生，与送审的 revision 70 冻结版对应。结构类检查以工具结果为准，未重复列为阻断。
3. `mutation-check.sh`：**未复现**。按要求不运行（脚本改写 `src/minimal.rs`）。静态核对：按行首匹配 `run_mutation "` 的调用为 46 个（`grep -c` 含函数定义 1 行为 47），最后一条为“无效交互请求不结算为错误结果”；`design.md:828`、`840`、`README.md`、`contract-review.md:36` 均为 46，规则清单含该条。
4. B33 复核：`design-system.excalidraw.md:49-51`、`:58`、`:79` 与 Drawing JSON `e025`（`open(conversation, events) → ConversationChannel`、`resume(conversation, events, timeout) → ConversationChannel`、`shutdown(grace) → CloseOutcome`）、`e027`（`replace(successor, events) → 新通道`）、`e043`（“承接该会话的操作与事件回传”）；`design-system.excalidraw.svg` 各出现 1 次，措辞一致。`design-overview.excalidraw.md:53-57` 及解压后的 `compressed-json` Drawing JSON（77 个文本元素，`replace(successor, events)` 无旧形式，旧参数命中为空）与 `design-overview.svg` 各出现 1 次。四份文件中检索 `open(conversation, sink)`、`resume(conversation, sink)`、`shutdown()`、`replace(successor, sink)` 均无命中；与 `contract.rs:967-1016`（`open(&self, conversation, events)`、`resume(&self, conversation, events, timeout)`、`shutdown(&self, grace)`、`replace(&self, successor, events)`）及 `design.md:265`、`422`、`624`、`629-631`、`786` 一致。B33 闭环。
5. S54—S60 复核：S54 `design.md:3` 只保留输入、验证代码位置与记录文件链接，无用户反馈与修订经过；S55 `design.md` 中 `Engine::open`/`resume`/`replace` 参数均为 `events`（`sink` 只作 `RawEventSink` 通称，出现在 `:343`、`:746-747`、`:782`、`:897`）；S56 `design.md:21` 为“两个应用调用方函数与三个角色的四个专职函数”；S57 `design-revisions.md` 各节均为二级标题（第 11、23、41、46、56 行），无重复的“当前契约验证数量”小节；S58 `design.md:889` 为“经公开调用路径”；S59 `design.md:801` 改为“公开契约的名称未使用队列、steer、Port 等内部或来源词；正文只在说明拒绝理由或来源机制时提及”，与正文出现范围相符；S60 观察侧断言仍在 `approver_answers_requests`，按前轮说明维持。均已闭环。
6. 结构复核：`design.md` 的 DQ 小节为 DQ1—DQ14 连续编号，DQ14 在 DQ13（517—539 行）之后（541—558 行），九个要素（候选、来源对照、候选比较、选择、拒绝理由、假设、后果与风险、推翻条件、实现记录）齐全，无内容丢失；`## 外部依赖` 只在 `design.md:875` 出现一次，`## 领域模型与对外契约` 下不再有该子节，文末一节含契约验证无外部依赖、经 `Engine`/`ConversationChannel` 注入与实现阶段按白名单登记三部分。
7. 使用方代码与覆盖：`design.md:25-165` 的代码块与 `tests/caller_e2e.rs` 逐行相同（仅差 fence，141 行）。按函数抽取 `caller_roles.rs` 场景编号：`app_caller_uses_sdk` 69、`observer_reads_events_and_history` 14（F02-S8、F04-S1—S8、F05-S9、F08-S8、F10-S3、F10-S5、N01-S4）、`observer_sees_close_and_failure_outcomes` 9（F06-S4/S5、F08-S1/S2/S5/S6/S7、N03-S1/S3）、`approver_answers_requests` 10（F05-S1—S8、F05-S10、F08-S5）、`extension_provider_declares_and_reads_effect` 7（F09-S5/S7/S9/S10、F10-S2/S3/S6）、`app_caller_covers_requirement_scenarios_round_nine` 28，与 `design.md:21` 逐项一致；`tests/probes.rs` 21 个 `probe_*` 函数，`design.md:836` 的 21 项描述与之一一对应。
8. 名称检索：`contract-verification/AGENT-006-sdk/src` 与 `tests` 无 `interrupt`（除 `Interrupted`）、`RuntimePort`、`Queue`/`queued`、`steer`、`EventHandler`、`open_session`、`e.session`；两张图的源文件与 SVG 同样无这些旧词；`design.md` 中的旧词只出现在被拒绝的上一版候选、来源机制说明或“不叫 Port”“interrupt 已移除”的说明中（第 243、273、275—277、284、322、376、380、388、547、800—801 行）。
9. 图文本与正文：`design-overview.excalidraw.md` 的 77 条文本全部在 `design-overview.svg` 中，SVG 无以中文构成的多余文本；`design-system.excalidraw.md` 的文本行在 SVG 中按不同断行存在，差异见 S61。

阻断项总数：0
建议项总数：3（S61—S63）；第十三轮 B33 与 S54—S60 已闭环
