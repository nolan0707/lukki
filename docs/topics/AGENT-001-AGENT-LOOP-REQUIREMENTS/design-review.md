# 方案设计独立审查记录

> 独立设计审查（方案设计第 9 步）。只读取冻结产物：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`（含两张图源 `.excalidraw.md` 与导出 `.excalidraw.svg`）、`requirements.md` 第 3 版、`contract-verification/AGENT-001-loop/` 代码与用例、`contract-review-round7.md`（契约评审已通过，本轮不重复契约评审），以及 `docs/rubrics/common.md`、`design-process.md`、`design-contract.md`。未读取 `design-revisions.md` 与作者推理。

## 审查对象

- 方案设计：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md`（冻结版本）
- 系统总体图：`design-system.excalidraw.md` / `design-system.excalidraw.svg`
- 设计总图：`design-overview.excalidraw.md` / `design-overview.excalidraw.svg`
- 契约验证：`contract-verification/AGENT-001-loop/`（`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs`、`mutation-check.sh`）

## 依据

- `docs/rubrics/common.md`
- `docs/rubrics/design-process.md`（R1—R7）
- `docs/rubrics/design-contract.md`（R8、R9、R15—R23）
- 冻结需求基线 `requirements.md` 第 3 版（F01—F08、C01—C03）
- 冻结合同评审记录 `contract-review-round7.md`

## 结论

不通过。工具检查（`research-workflow check`）与契约评审（第七轮）均已通过，本轮只判语义与一致性；发现 3 项阻断项、9 项建议项。

## 阻断项

### B1（R3）DQ12、DQ13 未进入设计问题表与需求追踪表

引用原文：

- `design.md:189-201`“设计问题”表只有 DQ1—DQ11，列头为“问题 / 服务的需求 / 合格判据 / 硬约束 / 可自由选择”。
- `design.md:361-387` 另有“DQ12 已提交失败尝试是否进入后续请求”与“DQ13 用户输入进入历史的时机”两节决策记录。
- `design.md:674-686`“需求覆盖与追踪”表的“满足的设计问题”列只出现 DQ1、DQ2、DQ3、DQ4、DQ5、DQ6、DQ7、DQ8、DQ9、DQ10、DQ11，F02、F03 两行也未列出 DQ12、DQ13。

违反的标准：`design-process.md` R3“每个设计问题写明服务的需求编号、合格判据和硬约束”；“每条需求、设计约束和不变量都有对应设计要求”。

为何阻断：DQ12、DQ13 分别决定 F03-S2（失败尝试提交并进入后续请求）与 F02（用户输入写入历史时机）的下一次请求内容，是影响调用方可观察结果的设计问题，却没有合格判据与硬约束，也不在需求追踪表中。交接后既无法按表中判据判定它们是否满足，追踪表也声称覆盖了全部设计问题而实际遗漏两项。

### B2（R22、R9、R23）正文与图缺少 `Cancellation::is_cancelled`

引用原文：

- `design.md:409-461`“对外能力”代码块声明了 `Loop`、`Run`、`RunRequest`、`Events`、结果类型、`Cancellation` 的回执类型等，但没有任何 `Cancellation` 的方法声明，全文只有 `design.md:82` 的使用方代码调用 `cancel.is_cancelled()`（`Text(t) => { if cancel.is_cancelled() { return ModelResult::Cancelled }`）。
- `design.md:622` 的“公开类型”段列举“构造器与查询辅助”，列出 `ModelRequest::last_role/contains`、`TranscriptItem::text`、`CallOutcome::call`、`AttemptDraft::new` 等，也未提 `is_cancelled`，因此它不属于“骨架另定义”的辅助集合。
- 契约骨架 `contract.rs:496-505` 定义了 `Cancellation::cancel(&self) -> CancelReceipt` 与 `Cancellation::is_cancelled(&self) -> bool` 两个公开方法。
- 两张图同样只写 `cancel() → CancelReceipt::{Accepted, AlreadyFinished}`：`design-system.excalidraw.md:79-81`、`design-overview.excalidraw.md:45`、`design-overview.excalidraw.md:61`；SVG 文本中亦无 `is_cancelled`。

违反的标准：`design-contract.md` R22“契约骨架、用例、图和正文用同一套名称”；R9“领域模型、对外契约、类型与状态、错误、关键流程……相互一致，足以指导实现”；R23“每步调用的对象都已创建、方法存在”。

为何阻断：`is_cancelled` 是端口侧（`ModelSource::stream` 实现者）观察取消的唯一方法。正文的对外能力清单与两张图都没有它，而使用方代码调用它、骨架也定义了它，正文、图与骨架不一致；只读设计正文的实现者无法得知端口侧怎样读取取消状态。第七轮契约评审的 R22 结论（“design.md:407-556 与 contract.rs 逐项同名同形”）在此处不成立。

### B3（R22、R9、common 第 2 条）`max_turns(0)` 的正文规则与最简实现相反

引用原文：

- `design.md:563`：“最大 Turn 数（至少为 1；`max_turns(0)` 不触发该限制，恢复请求在无输入时以 `Completed(NoWork)` 结束）在准备开始下一个 Turn 且已有该 Turn 的输入……时检查”。
- `contract.rs:39-42`：`pub fn max_turns(mut self, turns: u32) -> Self { self.max_turns = Some(turns); self }`，不对 0 做归一化。
- `minimal.rs:268-270`：`if let Some(max) = req.max_turns { if turn >= max as usize {` 紧随输入非空分支之后；`turn` 从 0 起计。`RunRequest::new("x").max_turns(0)` 在第 0 个 Turn 即有输入并满足 `0 >= 0`，立即生成零 Step 的 Turn 并以 `Limited(MaxTurns)` 结束，与“不触发该限制”相反。
- `tests/use_cases.rs` 与 `tests/probes.rs` 没有任何 `max_turns(0)` 用例；只有 `f05_s4_max_turns_limit` 使用 `max_turns(1)`（`use_cases.rs:594`）。

违反的标准：`design-contract.md` R22“前后一致”，R9“足以指导实现”；`common.md` 通用阻断项第 2 条“证据与结论矛盾”。

为何阻断：正文对同一输入（`max_turns(0)` 且有提示）给出“不触发限制”，作为验证证据的最简实现给出“第 0 个 Turn 即 `Limited(MaxTurns)`”，二者相反，且没有用例约束。实现方按正文实现或按最简实现都会得到与另一方不一致的行为；第七轮建议项 S4 的修法（把 `max_turns(0)` 写进规则）引入了这一新矛盾。

## 建议项

- **S1（R5，证据编号与证据条目不对应）** 多处“来源对照”的证据编号与 `evidence.md` 条目内容不匹配：
  - `design.md:255`（DQ4）“codex 用无界事件通道（E14）”：E14 是 codex 的 `terminal_error`/`TurnComplete`/`TurnAborted`，无界 event 通道是 E16；“deepseek-harness 把提交事件与增量分开（E16、E21）”中的 E16 属于 codex，deepseek 的依据是 E21。两项编号疑似互换或错配。
  - `design.md:227`（DQ2）“pi-agent 的包装器持队列（E19、E39）”：E19 是 deepseek-harness 的 Inbox，pi-agent 包装器持两个队列出自 E39。
  - `design.md:269`（DQ5）“pi-agent 整批顺序执行（E46）”：E46 是“默认并行，若有任一工具声明 sequential 则整批顺序”，漏掉默认并行的限定。
  - `design.md:339`（DQ10）“codex 每 Turn 一个模型会话（E9）”：E9 只说 Turn 不等于一次模型请求、Step 是一次采样请求快照；“pi-agent 用 StreamFn（E39）”：E39 未提 StreamFn（StreamFn 在 pi-agent 笔记 `README.md:56`，未进入证据索引）。
  - `design.md:353、367、381`（DQ11、DQ12、DQ13）“opencode 每尝试重载（E31）”：E31 只说明 Logical Step 与 Physical Attempt 的关系，重载事实在 opencode 笔记 `agent-session.md`/`agent-context.md`，未进入 E31 条目。
  结论本身有对应来源支撑（可在 E16、E21、E39、E46 与 opencode 笔记中查到），但编号不准确，核对证据时会指向无关条目。

- **S2（R22，验证记录不准确）** `design.md:666` 写“40 个，覆盖 F01-S1—S5……F06-S1—S3、F07-S1—S2 与 F07-S4—S6”：实际 `tests/use_cases.rs` 40 个用例中没有 F01-S4 的用例（只有 `use_cases.rs:136` 的注释），却有 F07-S3 的用例 `f07_s3_cleanup_after_started_call_converges`；F06-S1 没有单独命名用例，其“原 Step 内相同请求重试”由 `f01_s2_retry_stays_in_same_step`（`use_cases.rs:82-99`，断言 `reqs[0] == reqs[1]`）覆盖。`design.md:680` 写 F05“场景 F05-S1—S7”漏了已有的 `f05_s8_model_failure_ends_turn`；`design.md:681` 写 F06“场景 F06-S1—S4”，而冻结需求 F06 只有 S1—S3，不存在 F06-S4。另 `design.md:666` 说 F07-S3 强停分支“对应用例断言当前实现的结束分支并注明不适用”，实际 `f07_s3` 测的是提供的收敛分支（`Cleanup::Cleaned`），没有断言强停分支不适用。

- **S3（R22）** `design.md:722` 可推翻断言表写“F03-S3、探针写入失败”，`tests/probes.rs` 的 10 个探针中没有写入失败探针；写入失败由 `tests/use_cases.rs:337` 的 `f03_s3_write_failure_abandons_and_hides_content` 覆盖。

- **S4（R15/R22）** `design.md:644` 自检写“'提交'只指 `AttemptCommitted`，不用于工具批次”，但全文把 `submit_input` 也叫“提交”（如 `design.md:400`“提交时产生”、`design.md:610`“提交输入后”、`design.md:626`“提交的结果”、`design.md:632`“调用方提交的输入”）。契约标识符层面 `submit_input` 与 `commit` 已分开，但中文字面与自检的断言不符，建议把自检改成限定到标识符或事件名。

- **S5（R9/R22）** `design.md:560` 写“零 Step 的 Turn 以 `Completed(NoWork)` 结束”，而 `design.md:563` 与 `f05_s4` 用例说明零 Step 的 Turn 也可以 `Limited(MaxTurns)`；建议限定为“未领取到输入的零 Step Turn”。

- **S6（R1/R3，需求措辞）** 冻结需求 F05-S4 只写“给定达到最大 Turn 数”，`design.md:563` 增加了“已有该 Turn 的输入”这一条件。按设计，`max_turns(1)` 下模型一个 Turn 正常完成后没有后续输入，驱动方看到的是 `Completed` 而非 `Limited(MaxTurns)`。这可以自圆其说，但比需求字面窄，建议确认或在“未解决限制/推翻条件”里写明这是对 S4 的限定，避免下游按需求字面写断言。

- **S7（R23）** `design.md:40-49` 的 F02-S2/S3 草图注释说“脚本先返回工具调用，再返回无工具调用的完成响应”（两次响应），但断言需要 Turn 1 的首个请求（`out.turns[1].requests[0]`），该 Turn 还需要第三次响应才结束；建议补“脚本耗尽后按无工具调用完成”或注明草图示意。第三轮建议 S3 的后半段未落实。

- **S8（R6）** 各 DQ 的候选比较没有像需求阶段那样明示每项依据属于需求、来源事实、推导还是假设（例如 DQ1“代价是每运行一线程”、DQ5“职责重复”、DQ12“丢失已提交内容”属推导，未标注；DQ12 依赖“提供方选择提交与不提交”这一未说明前提）。建议至少把假设集中登记或在比较里标注依据类型。

- **S9（R19）** 划分方式对照目标语言标准库只在 DQ11 对 `TranscriptRead`/`TranscriptWrite` 记录（`design.md:355`），`ModelSource`、`ToolGateway`、`InputInboxFactory`/`InputInbox`、`RetryPolicy` 未记录同类对照。若认为 Rust 标准库的 `Read`/`Write` 对照已覆盖整体划分方式，建议在自检里写明适用范围；否则逐端口补一句对照。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。lib 单元测试 0 + `caller_roles` 1 + `probes` 10 + `use_cases` 40，共 51 个测试全部通过（另有 0 doc-tests）。与 `design.md:666-667` 记录的“40 个场景用例、10 个探针用例全部通过”数量一致；但场景组成与 F01—F08 的对应有出入，见 S2。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。与 `design.md:684` 将 `cargo clippy` 列为 C01 验证手段一致。
- `./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS`：`result: ok`，`diagnostics: []`，`review: {blocking: 0, resolved: 0}`。工具的结构与关联检查已通过；本记录不把机械项重复列为阻断项。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：**未复现**。本次只被允许运行 `cargo test`、`cargo clippy`、`research-workflow check` 三条只读命令；该脚本会临时改写 `src/minimal.rs` 并依赖 Python/Perl 看门狗，不在允许范围内，因此不声称已核实 `design.md:668`“9 项变异全部被用例发现”。静态核对脚本确有 9 个 `run_mutation` 调用。
- 其余为只读核对：两张图的图源文本与 SVG 标签逐项对照 `design.md` 的概念表、对外能力块、事件与端口定义（节点名称均能在正文找到，无 `ToolFailure` 等旧名称残留；`is_cancelled` 缺失见 B2）；`design.md:409-556` 与 `contract.rs` 的公开类型逐项比对（除 `is_cancelled` 外同名同形）；`minimal.rs:260-296` 的最大 Turn 数分支与 `design.md:563` 比对（见 B3）；`evidence.md` 的 E1—E49 与 `design.md` 中所有 `E` 编号核对（均存在，错配见 S1）；`tests/use_cases.rs`、`tests/probes.rs` 的用例名与 `design.md:666-667、674-686` 的覆盖声明比对（见 S2、S3）。契约评审第一至六轮的阻断项计数（`design.md:670`）未核对，因本次输入范围只含第七轮记录。

阻断项总数：3；建议项总数：9。
