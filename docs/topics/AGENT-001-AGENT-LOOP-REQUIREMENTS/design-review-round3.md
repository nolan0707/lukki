# 方案设计独立审查记录（第三轮）

> 独立设计审查（方案设计第 9 步，第三轮）。只读取冻结产物与前两轮审查记录：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`（revision 36 冻结）、两张图源 `.excalidraw.md` 与导出 `.excalidraw.svg`、`requirements.md` 第 3 版、`contract-verification/AGENT-001-loop/` 代码与用例、`design-review.md` 与 `design-review-round2.md`，以及 `docs/rubrics/common.md`、`design-process.md`、`design-contract.md`。未读取 `design-revisions.md` 与作者推理。结论以当前正文、图与代码为准，不采信作者回应文字。

## 审查对象

- 方案设计：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`（revision 36）
- 系统总体图：`design-system.excalidraw.md` / `design-system.excalidraw.svg`
- 设计总图：`design-overview.excalidraw.md` / `design-overview.excalidraw.svg`
- 契约验证：`contract-verification/AGENT-001-loop/`（`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs`、`mutation-check.sh`、`README.md`）

## 依据

- `docs/rubrics/common.md`（通用阻断项与可执行证据）
- `docs/rubrics/design-process.md`（R1—R7）
- `docs/rubrics/design-contract.md`（R8、R9、R15—R23）
- 冻结需求基线 `requirements.md` 第 3 版（F01—F08、C01—C03）
- 第一轮 `design-review.md` 与第二轮 `design-review-round2.md`

## 结论

通过。工具检查（`research-workflow check`，revision 36）、`cargo test` 与 `cargo clippy` 均通过；第二轮 1 项阻断项与 5 项建议项已消除；本轮按 `common.md` 与两个 rubric 逐项尝试证伪，未发现阻断项，记录 2 项建议项。

## 前两轮问题复核（以当前正文、图与代码为准）

- 第二轮 B1（`max_turns(0)` 与 `resume()` 规则矛盾）：已消除。`design.md:571` 把检查条件改为“该 Turn 已有输入（初始提示或 next-turn 输入）”，不再把恢复请求算作输入；“没有输入时不新建 Turn、不检查该限制：`resume()` 且无后续输入时首个 Turn 以 `Completed(NoWork)` 结束”与 `minimal.rs:223-267`（无输入分支先于 `max_turns` 检查）一致，`tests/probes.rs:244-256` 的 `probe_resume_with_max_turns_zero_still_no_work` 固定该行为，`probe_max_turns_zero_with_input_limits_immediately`（`probes.rs:232-241`）固定有输入分支。总图 `design-overview.excalidraw.md:65` 与 SVG 导出同为“该 Turn 有输入时检查”。
- 第二轮 S1（DQ13 证据编号）：已改为“来源笔记，未入证据索引”（`design.md:385`）。
- 第二轮 S2（假设登记）：`design.md:709` 列出三条假设，`design.md:207` 的指向成立。
- 第二轮 S3（F01 追踪措辞）：`design.md:684` 已为“F01-S1—S3、S5（F01-S4 不单列）”。
- 第二轮 S4（最大 Turn 数触发时已领取输入的去向）：`design.md:571` 已写明“已领取的该 Turn 输入不进入任何请求、不写入历史，也不在 `RunOutcome` 中报告”，与 `minimal.rs:268-299` 一致。
- 第二轮 S5（DQ1/DQ2 证据对应）：`design.md:217` 改为“Turn 由任务执行链驱动（E8）”，`design.md:231` 改为“Inbox 区分 next-turn 与 next-step（E19）”，与 `evidence.md` 条目对应。
- 第一轮 3 项阻断项在第二轮已复核消除，本轮抽查未回退：DQ12/DQ13 仍在设计问题表（`design.md:202-203`）与追踪表（`design.md:685-686`）；`Cancellation::is_cancelled` 在正文（`design.md:464`）、两图源与两个 SVG 中均存在。

## 阻断项

阻断项：无。

逐项证伪要点：

- R1—R7：引用需求编号均为冻结第 3 版；DQ1—DQ13 均有服务需求、合格判据、候选与比较、后果风险与推翻条件；`F05-S4` 的限定（无后续输入不出现 `Limited(MaxTurns)`）在 `design.md:571` 明示并已登记为对需求的限定，未改写需求基线。各 DQ 来源对照的 E 编号与 `evidence.md` 抽样核对一致（E2、E6、E8、E9、E11—E14、E16—E27、E30—E37、E39—E47、E49）。
- R8、R9、R15—R23：`design.md:409-563` 的公开类型与 `contract.rs` 逐项同名同形；`design.md:571`（最大 Turn 数规则）与 `minimal.rs:223-299` 及两个探针一致；`design.md:674-675` 的 40 个场景用例、12 个探针用例与 `tests/use_cases.rs`、`tests/probes.rs` 实际数量与组成一致（含 F05-S7、F07-S3 的分支说明）；`design.md:676` 的 9 项变异与脚本中 9 个 `run_mutation` 调用一致；两张图源与 SVG 导出中的 `is_cancelled`、最大 Turn 数措辞、状态与事件名称与正文一致。
- R23：使用方代码六段中的构造器、`events()` 的 `Option`、`TurnEnd::Cancelled(CancelReport)`、`CallOutcome::Rejected`、`ModelResult::Finished(ModelResponse)` 与骨架逐项对应，`tests/caller_roles.rs` 已按角色编译运行。

## 建议项

- **S1（R22，验证目录说明与用例数量不一致）** `contract-verification/AGENT-001-loop/README.md:22` 写“探针用例 11 个”，而 `tests/probes.rs` 实际 12 个、`design.md:675` 写“12 个”；同一行的描述已包含新增的 `resume()` 零输入探针，只是计数未更新。另 `design.md:675` 写“探针用例：12 个”后用 11 个短语列举，其中“结算缺项与重复结果转为工具失败”一项覆盖两个探针，建议拆成两项或注明合并，便于逐条对账。
- **S2（R22，措辞张力）** `design.md:571` 的“没有输入时不新建 Turn、不检查该限制：`resume()` 且无后续输入时首个 Turn 以 `Completed(NoWork)` 结束，其余情况 Run 保持前一 Turn 的 `Completed`”中，“不新建 Turn”按字面与紧随其后的“首个 Turn 以 `Completed(NoWork)` 结束”（`minimal.rs:234-265` 会发出 `TurnStarted`/`TurnFinished` 并记录一个 `TurnOutcome`）不完全一致；冒号后的分句已给出两种情形，行为无歧义。建议改为“没有输入时不检查该限制：无前置 Turn 时以零 Step 的 `Completed(NoWork)` 结束，否则不新建 Turn、保持前一 Turn 的 `Completed`”。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。lib 单元测试 0 + `caller_roles` 1 + `probes` 12 + `use_cases` 40，共 53 个测试全部通过，另有 0 doc-tests。与 `design.md:674-675` 记录的“40 个场景用例、12 个探针用例”数量一致；探针包含 `probe_max_turns_zero_with_input_limits_immediately` 与 `probe_resume_with_max_turns_zero_still_no_work`，场景用例组成与 `design.md:674` 的列举一致（含 `f05_s7_length_limit_continue_branch_not_provided`、`f07_s3_cleanup_after_started_call_converges`、`f01_s2_retry_stays_in_same_step`，无 F06-S1 单独用例）。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告；与 `design.md:692` 将 `cargo clippy` 列为 C01 验证手段一致。
- `./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS`：`result: ok`，`diagnostics: []`，`revision: 36`，`review: {blocking: 0, resolved: 0}`，`design.md` 处于“方案设计中”且 `stale: false`。工具的结构与关联检查已通过，本记录不把机械项重复列为阻断项。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：**未复现**。本轮只被允许运行 `cargo test`、`cargo clippy`、`research-workflow check` 三条只读命令；该脚本会临时改写 `src/minimal.rs` 并依赖看门狗，不在允许范围内，因此不声称已核实 `design.md:676`“9 项变异全部被用例发现”。静态核对脚本确有 9 个 `run_mutation` 调用（另有 1 处函数定义）。
- 其余为只读核对：`design.md:409-563` 与 `contract.rs` 的公开类型逐项比对；`design.md:571` 与 `minimal.rs:223-299` 比对；`tests/use_cases.rs`、`tests/probes.rs` 的用例名与 `design.md:674-675、684-694` 的覆盖声明比对；`evidence.md` 的 E1—E49 与 `design.md` 中引用的 E 编号核对；两张图源与 SVG 导出的关键标签（`is_cancelled`、最大 Turn 数、`RunEnd`/`TurnEnd`、端口签名）与正文核对。

阻断项总数：0；建议项总数：2。
