# 方案设计独立审查记录（第二轮）

> 独立设计审查（方案设计第 9 步，第二轮）。只读取冻结产物与第一阶段审查记录：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`（revision 35 冻结）、两张图源 `.excalidraw.md` 与导出 `.excalidraw.svg`、`requirements.md` 第 3 版、`contract-verification/AGENT-001-loop/` 代码与用例、第一轮 `design-review.md`，以及 `docs/rubrics/common.md`、`design-process.md`、`design-contract.md`。未读取 `design-revisions.md` 与作者推理。结论以当前正文、图与代码为准，不采信作者回应文字。

## 审查对象

- 方案设计：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`
- 系统总体图：`design-system.excalidraw.md` / `design-system.excalidraw.svg`
- 设计总图：`design-overview.excalidraw.md` / `design-overview.excalidraw.svg`
- 契约验证：`contract-verification/AGENT-001-loop/`（`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs`、`mutation-check.sh`）

## 依据

- `docs/rubrics/common.md`（通用阻断项与可执行证据）
- `docs/rubrics/design-process.md`（R1—R7）
- `docs/rubrics/design-contract.md`（R8、R9、R15—R23）
- 冻结需求基线 `requirements.md` 第 3 版（F01—F08、C01—C03）
- 第一轮独立设计审查记录 `design-review.md`（核对 B1—B3 与 S1—S9）

## 结论

不通过。工具检查（`research-workflow check`，revision 35）与契约验证命令均通过，本轮只判语义与一致性。第一轮的 3 项阻断项中 B1、B2 已消除，B3 在 `max_turns(0)` 有提示的路径上已修复，但同一规则对 `resume()` 引入了新的自相矛盾且无对应用例，构成 1 项阻断项；另有 5 项建议项。

## 第一轮问题复核（以当前正文、图与代码为准）

- B1（DQ12、DQ13 未进设计问题表与追踪表）：已消除。`design.md:202-203` 列出 DQ12、DQ13 并给出服务的需求、合格判据与硬约束；`design.md:685-686` 的 F02、F03 行列出 DQ12、DQ13。
- B2（缺少 `Cancellation::is_cancelled`）：已消除。`design.md:462-465` 声明 `is_cancelled(&self) -> bool`，`design.md:630` 列入公开辅助；`contract.rs:500-504` 定义同名方法；`design-system.excalidraw.md:81`、`design-overview.excalidraw.md:45/61` 与两个 `.svg` 导出均含 `is_cancelled`（SVG 文本各出现 1、2 次）。
- B3（`max_turns(0)` 规则与最简实现相反）：有提示路径已修复。`design.md:571` 写明“n 含 0”，`minimal.rs:268-270` 在 `turn >= max` 时产生零 Step `Limited(MaxTurns)`，`probes.rs:232-241` 新增对应用例；但 `resume()` 路径出现新的矛盾，见本轮 B1。
- S1（证据编号错配）：大部分已改正（DQ2 改 E39、DQ4 改 E16/E21、DQ5 改 E46、DQ10 标注来源笔记未入索引、DQ11/DQ12 标注 opencode 来源笔记），DQ13 仍有一处残留，见本轮 S1。
- S2（用例与覆盖声明）：`design.md:674` 改为 40 个并使用例列举与查询表一致（F07-S3 存在、F05 增 S8、F06 只有 S1—S3、F06-S1 注明由 f01_s2 覆盖）；追踪表 F01 行措辞残留，见本轮 S3。
- S3（推翻断言表）：`design.md:733` 已改为“探针缺项”，与新用例一致。
- S4（“提交”一词）：`design.md:652` 已把 `submit_input` 的用法与事件/尝试提交分开。
- S5（零 Step Turn 结束原因）：`design.md:568` 已限定为“未领取到输入的零 Step Turn”。
- S6（F05-S4 限定）：`design.md:571` 已写明“这是对 F05-S4 的限定”，“未解决限制”亦列长度截断与强制停止分支不适用。
- S7（F02 草图脚本）：`design.md:40` 已补“脚本耗尽后按无工具调用完成下一轮”。
- S8（依据类型标注与假设登记）：只增加了一句声明，未落实标注，且指向不存在的假设条目，见本轮 S2。
- S9（R19 标准库对照范围）：`design.md:656` 已写明对照适用范围为读写能力分开注入的划分方式。

## 阻断项

### B1（R22、R9、common 第 2 条）`max_turns(0)` 与 `resume()` 的规则自相矛盾且与最简实现相反

引用原文：

- `design.md:571`：“最大 Turn 数在准备开始一个 Turn 且已有该 Turn 的输入（提示、next-turn 输入或恢复请求）时检查：若已完成 Turn 数已达上限（`max_turns(n)` 的 n 含 0），新增一个零 Step 的 Turn 并以 `Limited(MaxTurns)` 结束，Run 随之结束；没有输入时不新建 Turn，首个 Turn 无输入时以 `Completed(NoWork)` 结束，否则 Run 保持前一 Turn 的 `Completed`。”
- 同句把“恢复请求”列为“该 Turn 的输入”，而 `design.md:568` 写“Turn 开始于领取到输入或恢复请求”，`design.md:35-37` 的 F01-S5 使用 `RunRequest::resume()` 得到零 Step `Completed(NoWork)`。`RunRequest` 只有 `new(prompt)` 与 `resume()` 两种构造，因此“首个 Turn 无输入”只可能是 `resume()`；同一句既把恢复请求算作输入，又说首个 Turn 无输入时以 `Completed(NoWork)` 结束，二者不能同时成立。
- `contract.rs:30-38`：`RunRequest::resume()` 的 `prompt` 为 `None`，`max_turns` 只在显式调用后为 `Some`。
- `minimal.rs:223-267`：`inputs.is_empty()` 分支（第 234-266 行）先于 `max_turns` 检查（第 268-270 行）返回 `Completed(NoWork)`。因此 `RunRequest::resume().max_turns(0)` 在最简实现下得到 `TurnEnd::Completed(NoWork)`，而按 `design.md:571` 首句（恢复请求属于“已有该 Turn 的输入”）应得到零 Step 的 `TurnEnd::Limited(MaxTurns)` 与 `RunEnd::Limited(MaxTurns)`。
- `tests/probes.rs:232-241` 只覆盖 `RunRequest::new("x").max_turns(0)`（有提示）；`tests/use_cases.rs:141` 的 `f01_s5` 用 `RunRequest::resume()` 但不设 `max_turns`；没有 `max_turns(0)` 与 `resume()` 组合的用例。只读总图 `design-overview.excalidraw.md:65` 也只写“最大 Turn 数在准备开始下一 Turn 且该 Turn 有输入时检查”，未给出恢复请求与无输入情况的先后关系。

违反的标准：`design-contract.md` R22“前后一致”（同一概念在同一规则内两种读法、正文与最简实现给出不同的可观察终态）；R9“领域模型、对外契约、类型与状态……相互一致，足以指导实现”；`common.md` 通用阻断项第 2 条“证据与结论矛盾”。

为何阻断：`max_turns(0).resume()` 是调用方可构造的输入，正文的两条子句给出相反的预期（`Limited(MaxTurns)` 与 `Completed(NoWork)`），作为验证证据的最简实现取 `Completed(NoWork)`，且没有用例固定该行为。实现方按正文第一句或按第二句实现会得到不同的 `TurnEnd`/`RunEnd`，观察者与驱动方的撤销条件也随之不同（`TurnEnd::Limited` vs `Completed(NoWork)`）。这是第一轮 B3 修法的同一处规则引入的新矛盾，需明确“无输入的首个恢复 Turn”与最大 Turn 数检查的先后（例如最大 Turn 数只在有提示或 next-turn 输入时检查，或恢复请求也计入并让最简实现与用例一致），并同步正文、总图与用例。

## 建议项

- **S1（R5，证据编号残留）** `design.md:385`（DQ13 来源对照）仍写“opencode 每尝试重载历史（E31）”，而 `evidence.md:51` 的 E31 只说明 Logical Step 与 Physical Attempt 的关系，不含重载事实；重载在 opencode 来源笔记 `agent-session.md:252` / `agent-context.md:227`，未进入证据索引。DQ11（`design.md:357`）与 DQ12（`design.md:371`）已改为“来源笔记……；E31 只作逻辑/物理尝试区分”，DQ13 漏改，建议同一措辞。
- **S2（R6，依据与假设声明不实）** `design.md:207` 写“假设登记在‘未解决限制’”，但“未解决限制”（`design.md:707-714`）没有任何假设条目；各 DQ 的候选比较也没有逐项标明依据属于需求、来源事实、推导还是假设。第一轮 S8 只加了一句声明。建议要么在“未解决限制”列出实际假设（例如 DQ12“提供方选择提交与不提交”的前提），要么删除该指向并改为在比较中标注依据类型。
- **S3（R22，追踪表措辞）** `design.md:684` F01 行写“场景 F01-S1—S5”，但 `tests/use_cases.rs` 没有 F01-S4 用例（只有 `use_cases.rs:136` 的注释），`design.md:674` 已说明 F01-S4 是设计选择不单列用例。建议追踪表改成“F01-S1—S3、S5（F01-S4 为设计选择）”，避免覆盖声明与 `design.md:674` 不一致。
- **S4（R17/R22，最大 Turn 数触发时输入的去向未写明）** `design.md:571` 未说明：当最大 Turn 数检查触发零 Step 的 `Limited(MaxTurns)` Turn 时，已领取的 next-turn 输入（或初始提示）是留在 inbox 还是被消费。`minimal.rs:223-231` 在检查前已从 `Inbox::take(Boundary::Turn)` 领取并随后直接结束 Run，这些输入既未进入任何请求、历史，也不在 `CancelReport.pending_inputs` 中；`design.md:618` 只说明“运行正常结束时 inbox 中未读的输入……仍留在提供方的队列中”。建议写明该路径下输入的处置，便于历史与输入提供方按 F02-S3 核对。
- **S5（R5，证据对应偏松）** `design.md:231`（DQ2）“deepseek-harness 的 Inbox 在驱动器（E17）”：E17（`evidence.md:37`）只说 `ReactLoopAgent` 是 Turn/Step 驱动器，Inbox 由该实例持有的事实见 deepseek 笔记 `agent-loop.md:53`，未单列证据。`design.md:217`（DQ1）“codex 用后台任务（E8）”：E8（`evidence.md:28`）只列 Session 准入 → RegularTask → `run_turn` 链，未写“后台任务”。结论有来源支撑，但引用条目与所述事实不完全对应，建议补来源笔记标注或调整措辞。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。lib 0 + `caller_roles` 1 + `probes` 11 + `use_cases` 40，共 52 个测试全部通过，另有 0 doc-tests。与 `design.md:674` 的“40 个场景用例”和 `design.md:675` 的“11 个探针用例”数量一致；用例组成与 `design.md:674` 的列举一致（含 `f05_s7_length_limit_continue_branch_not_provided`、`f07_s4_pending_input_disposed_by_rule`、`f07_s3_cleanup_after_started_call_converges`、`probe_max_turns_zero_with_input_limits_immediately`），但无 `max_turns` 与 `resume()` 组合的用例（见 B1）。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告；与 `design.md:692` 将 `cargo clippy` 列为 C01 验证手段一致。
- `./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS`：`result: ok`，`diagnostics: []`，`review: {blocking: 0, resolved: 0}`，`revision: 35`，`design.md` 处于“方案设计中”且 `stale: false`。工具的结构与关联检查已通过，本记录不把机械项重复列为阻断项。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：**未复现**。本次只被允许运行 `cargo test`、`cargo clippy`、`research-workflow check` 三条只读命令；该脚本会临时改写 `src/minimal.rs` 并依赖 Python/Perl 看门狗，不在允许范围内，因此不声称已核实 `design.md:676`“9 项变异全部被用例发现”；静态核对脚本确有 9 个 `run_mutation` 调用。
- 其余为只读核对：`design.md:409-556` 的公开类型与 `contract.rs` 逐项比对（`Cancellation::is_cancelled` 已一致，其余同名同形）；`design.md:571` 与 `minimal.rs:223-270` 比对（见 B1）；两张图源文本与 SVG 标签对照 `design.md` 的领域模型、公开类型、事件与端口（`is_cancelled` 已在两图与 SVG 中出现，无 `ToolFailure` 等旧名称）；`design.md` 中引用的 E 编号与 `evidence.md` 条目抽样核对（错配见 S1、S5）；`tests/use_cases.rs`、`tests/probes.rs` 的用例名与 `design.md:674-675、684-690` 的覆盖声明比对（见 S3、B1）。

阻断项总数：1；建议项总数：5。
