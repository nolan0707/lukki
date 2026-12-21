# 方案设计独立审查记录（第十三轮）

审查对象：`docs/topics/AGENT-006-SDK-REQUIREMENTS/design.md`（冻结版本，revision 7，sha256 `1c4b4a66…8441`）、修订与审查回应记录 `design-revisions.md`（非正式设计正文）、`contract-verification/AGENT-006-sdk/`、两张图源文件与 SVG；对照冻结需求基线 `requirements.md`（第 9 版，revision 9，sha256 `2884bdb6…8d9d3`）、`docs/rubrics/common.md`、`design-process.md`（R1—R7）与 `design-contract.md`（R8、R9、R15—R23）；只读取冻结产物与 rubric，未读取作者推理。

结论：**不通过。** 第十二轮阻断项 B29—B32 与建议项 S49—S53（含维持的 S47）均已闭环；文档拆分本身未造成正式设计内容缺失或引用失效（`research-workflow check` 通过，diagnostics 为空）。本轮新增阻断项 1 项（B33：两张嵌入图仍写着修订前的 `Engine::resume(conversation, sink)` 与 `shutdown()`，与契约和正文的期限参数矛盾），新增建议项 7 项（S54—S60）。变异检查脚本按指令未运行，记为“未复现”，只做静态核对。

## 阻断项

### B33 两张嵌入图的 `Engine` 签名仍是修订前的两参数/无期限形式，与契约和设计正文矛盾

- 引用原文：`design-system.excalidraw.svg`（以及同目录 `design-system.excalidraw.md` 第 50—51 行与第 100 行 Drawing JSON `e025`）写 `open(conversation, sink) → ConversationChannel`、`resume(conversation, sink) → ConversationChannel`、`shutdown() → CloseOutcome`；`design-overview.svg` 第 23—25 行文本与 `design-overview.excalidraw.md` 第 52—56 行写 `open(conversation, sink)`、`resume(conversation, sink)`、`shutdown`。对照：`design.md:265`“`resume(conversation, events, timeout)`、`shutdown(grace)`”，`design.md:441`“原样交给 `Engine::resume(conversation, events, timeout)`”，`design.md:631`“`Engine::shutdown(grace)`”，`design.md:790`“实现 `Engine::resume(conversation, events, timeout)` 时须在 `timeout` 内返回……实现 `Engine::shutdown(grace)` 时须在 `grace` 内返回”；`contract.rs:980-989` 为 `resume(&self, conversation, events: RawEventSink, timeout: Timeout)` 与 `shutdown(&self, grace: Timeout)`。
- 违反的标准：R22“前后一致……同类操作（带期限的、返回回执的、可重复调用的）参数和返回形式一致……契约骨架、用例、图和正文用同一套名称”；`common.md` 通用阻断项第 2 条（证据与结论矛盾）。
- 为何阻断：第十一轮 B24、B25 的核心结论就是关闭期限、恢复期限必须由调用方给出并原样交给运行组件（`Engine::shutdown(grace)`、`Engine::resume(..., timeout)`），而两张图是设计正文嵌入的对外边界总览（`design.md:820-828`），第十一轮 S45/S46 已要求“同步参数名”但只同步了方法名，遗漏了两个期限参数。运行组件实现者按系统总体图实现 `shutdown()` 与 `resume(conversation, sink)` 会直接违反正文与契约的完成点约定；第八轮 B19—B22、第九轮 B23 均以图与正文/契约不一致为阻断，本轮同类。需要把两张图（源文件与 SVG）的 `Engine` 签名改为 `open(conversation, events)`、`resume(conversation, events, timeout)`、`shutdown(grace)`（参数名与 `contract.rs` 一致，见 S55），并重新导出 SVG。

## 建议项

### S54 正式设计开头仍保留反馈与修订叙述

`design.md:3` 用整段记录三轮用户意见与“本轮把观察者改为……”，与同句“本文件只保留正式设计与当前状态”及拆分意图不符。建议把这部分历史移到 `design-revisions.md`，正文只保留输入、边界、代码位置与记录文件链接。

### S55 `Engine` 回传入口参数名在正文中出现 `events` 与 `sink` 两种

`design.md:265`、`441`、`790` 写 `events`（与 `contract.rs:972-989` 一致），`design.md:624`、`629`、`630` 写 `sink`。同一参数两种名称，建议统一为契约里的 `events`；B33 修复图时一并采用。

### S56 使用方代码覆盖说明把四个专职角色函数写成“三个”

`design.md:21` 先列出 `observer_reads_events_and_history`、`observer_sees_close_and_failure_outcomes`、`approver_answers_requests`、`extension_provider_declares_and_reads_effect` 四个函数，随后写“两个应用调用方函数与三个专职角色函数合起来覆盖全部 97 个判定场景”。若意指三个角色（观察与记录方、审批与回答方、扩展提供方）应改为“三个角色的四个函数”，以免与函数计数混淆。

### S57 `design-revisions.md` 的标题层级与重复的“当前状态”

`design-revisions.md` 第 10、22 行是三级标题（`###`），第 40、51 行是二级标题（`##`），层级顺序颠倒；第 48 行又列一遍“当前契约验证数量”，与 `design.md:832`、`836`、`840` 重复，后续易漂移。建议统一层级并只保留指向 `design.md` 的引用。

### S58 `design.md:893` 疑似错字

“运行组件返回结构化错误并经开调用路径保留到调用方”——应为“经公开调用路径”。

### S59 R16 自检结论与正文中“队列”的出现范围不符

`design.md:805` 结论写“未出现队列、steer、Port 等内部或来源词（旧名只在‘上一版’候选与审查记录中）”，但 `design.md:279`“不暴露区间或队列结构”、`282`“内部有没有队列”、`284`“必须有队列”、`338`“自己的队列或异步通道”、`573`“不叫 Port”仍在正文与领域模型表出现。这些都在说明“不是什么”，不构成公开命名问题，但括号里的限定不准确；建议改为“公开契约的名称未使用……；正文仅在说明拒绝的理由或来源机制时提及”。

### S60 观察与记录方的几个旧场景断言仍在审批与回答方函数里

`requirements.md` 中 F05-S4、F05-S5、F05-S6 含观察与记录方的结果，对应的观察侧断言写在 `caller_roles.rs` 的 `approver_answers_requests`（如 1858—1960 行共用订阅 `store`），观察函数里没有这些场景编号；这与第十二轮对新增场景的 B32 判据同类，但属前几轮已接受的写法。若下次改动，可把观察侧断言复制到 `observer_*` 函数并在 `design.md:21` 标明。

## 可执行证据

1. `cargo test -p agent006-sdk-contract --locked`（只读）：全部通过。二进制计数：`caller_e2e` 1、`caller_roles` 7、`probes` 21、`use_cases_f01_f05` 53、`use_cases_f06_f10` 41、`use_cases_n` 18；场景用例 112，探针 21，与 `design.md:832`、`836`、`840` 及 `README.md:19`、`41` 一致。
2. `./target/debug/research-workflow check --topic AGENT-006-SDK-REQUIREMENTS`：`result: ok`，`diagnostics: []`；状态版本 69，`design.md` revision 7 sha256 `1c4b4a665f3c83be65e3f3c1bbb563d7da32868a4a32e7ed485e4aaf1e508441`，`requirements.md` revision 9 sha256 `2884bdb652e09dd06173d2d6cbd2c6388acb10ad1454c0fb031981428bed98d3`，与冻结记录一致。拆分后正式设计的内容契约小节齐全，机制检查项以工具通过为准，未重复列为阻断。
3. `mutation-check.sh`：**未复现**。按要求不运行（脚本改写 `src/minimal.rs`）。静态核对：`run_mutation` 调用 46 个（`grep -c` 为 46），最后一条在 `mutation-check.sh:290`“无效交互请求不结算为错误结果”；`design.md:832`、`844`、`1011` 对应行已统一为 46 且规则清单含该条，`README.md:41`、`contract-review.md:36` 同为 46。B29 闭环。
4. B30 复核：`design.md:285`、`360` 均为 `Rejected{kind: Unsupported, reason}`；`design.md:290`、`726` 与 `contract.rs:448-463` 的 `RejectedKind::Unsupported` 注释一致。闭环。
5. B31 复核：`design.md:750` 的 `RawEventKind` 行含 `InvalidInteractionRequest{request, reason}` 及结算规则，与 `contract.rs:892-913` 的枚举变体和 `design.md:383`、`733` 一致。闭环。
6. B32 复核：按函数抽取场景编号，`observer_reads_events_and_history` 含 F02-S8、F04-S1—S8、F05-S9、F08-S8、F10-S3、F10-S5、N01-S4；`observer_sees_close_and_failure_outcomes` 含 F06-S4、F06-S5、F08-S1、F08-S2、F08-S5—S7、N03-S1、N03-S3；`approver_answers_requests` 含 F05-S1—S8、F05-S10、F08-S5；`extension_provider_declares_and_reads_effect` 含 F09-S5、F09-S7、F09-S9、F09-S10、F10-S2、F10-S3、F10-S6；`app_caller_uses_sdk` 69 个、`app_caller_covers_requirement_scenarios_round_nine` 28 个，与 `design.md:21` 的覆盖清单逐项一致；F08-S8 观察侧改为经订阅事件断言（`caller_roles.rs:1638-1656`）。闭环。
7. S49—S53、S47 复核：S49 写明于 `design.md:893` 与 `design-revisions.md:49`；S50 的“排队”已改为“等待”（`design.md:836`、`911`），R16 措辞遗留见 S59；S51 测试与桩中无 `queue`/`steer`/`queued` 与桩参数 `session` 残留（仅 `Interrupted` 非旧词）；S52 的 `NewWork` 不支持分支见 `use_cases_n.rs:474-487`；S53 的契约修订汇总见 `contract-review.md:29-36`；S47 两种形态循环注释见 `use_cases_n.rs:439`。均已闭环。
8. `design.md:24-166` 的使用方代码块与 `tests/caller_e2e.rs` 逐行比对：141 行完全一致。
9. 图与源文件：`design-overview.excalidraw.md` 的 74 条文本在 `design-overview.svg` 全部存在；`design-system.excalidraw.md` 文本在 SVG 中按行折行均存在，但参数签名存在 B33 所述矛盾；另有一处措辞差异，图源为“承接操作与事件回传”（`design-system.excalidraw.md:79`、`:100` e043），SVG 为“承接该会话的操作与事件回传”。

阻断项总数：1（B33）
建议项总数：7（S54—S60）；第十二轮 B29—B32 与 S49—S53（含 S47）已闭环
