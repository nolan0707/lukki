# 契约评审记录（第四轮）

> 独立契约评审（方案设计第 7 步，第四轮）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”“契约质量自检”“未解决限制”各节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪，并逐条核对第三轮 B14—B18，以当前代码与设计正文为准。

## 结论

不通过。

## 第三轮阻断项复核

- B14（R19/R8）已消除：`ToolGateway` 只剩 `check` 与 `execute`（`contract.rs:341-344`），`declarations` 改为工具桩自持的固有方法（`stubs.rs:192-194`），Loop 只调用 `check`（`minimal.rs:734`）与 `execute`（`minimal.rs:757`）；设计 DQ5、端口表与 R19 自检同步（`design.md:339`、`581`、`625`）。
- B15（R19/R9/R21）已消除：`AttemptDraft::new(Box<dyn DraftSink>)` 为公开构造入口，`DraftSink` 为公开 trait（`contract.rs:364-383`）；`stubs.rs:303-307` 的实现与设计“公开类型”（`design.md:599`）、提供方提纲（`design.md:116`）一致。
- B16（R9/R8/R22）已消除：新增 DQ13（`design.md:363-375`），最简实现以 `with_users` 把本 Step 输入与助手文本、工具结果或失败尝试一并提交（`minimal.rs:612-615`、`867`、`963-968`），I3 同步（`design.md:550`），F01-S1 断言初始提示在下一 Step 请求中可见（`tests/use_cases.rs:76-77`、`design.md:639`）。
- B17（R8）已消除：`ModelErrorKind` 与 `ModelError.kind` 已删除（全仓检索无命中），`ModelError` 只保留 `retryable` 与 `message`（`contract.rs:120-123`），R8 自检同步（`design.md:619`）。
- B18（R23）已消除：驱动方示例改用 `model.requests()`（`design.md:25`、`32`），与桩方法（`stubs.rs:86-88`）一致；观察者示例改为 `match &ev.kind`，`cause` 为 `&AbandonCause`，与 `assert_ne!(cause, &AbandonCause::WriteFailed)` 类型相符（`design.md:129`、`132`）。

## 阻断项

- **B19（R15 一词一义 / R17 选了就知道后果 / R9 领域对象站得住）** 正常完成的空文本响应被实现为 `AttemptAbandoned { cause: Cancelled }`，并丢弃已读取的用户输入；设计对这条可达路径没有决定，自检陈述与实现相反。
  - 可达路径：模型返回 `ModelResult::Finished(ModelResponse)` 且流中无文本、无工具调用（或长度上限且无文本）。最简实现在 `minimal.rs:707-708` 调用 `commit_assistant`；`commit_assistant` 在 `text.is_empty()` 时置空提交集（`minimal.rs:1001-1002`），随即 `draft.abandon(AbandonCause::Cancelled)` 并发布 `AttemptAbandoned { cause: Cancelled }`（`minimal.rs:1009-1022`），而 Step 以 `Responded` 结束、Turn 与 Run 以 `Completed(Stop::NoToolCalls)` 结束（`minimal.rs:707-729`）。全程没有任何取消信号，观察者却看到 `AbandonCause::Cancelled`。
  - 设计自检明确写“`AbandonCause::Cancelled` 用于响应流取消时的废弃”（`design.md:621`），R15 要求同一个词只指一件事；这里同一个变体同时表示“流被取消”与“响应为空、无内容可提交”。调用方看到 `Cancelled` 后本应处置取消（例如不再等待新 Turn），实际运行以 `Completed` 结束，按字面处置会误判。
  - DQ13 规定“用户输入（初始提示与 next-step/next-turn 输入）随读取它的尝试一起提交……取消且无可提交文本时尝试废弃”（`design.md:366`、`374`），I3 也写“提交成功的尝试内容（用户输入、助手文本……）进入派生历史”（`design.md:550`）。当提示非空而模型返回空文本且无工具调用时，`commit_assistant` 的 `vec![]` 分支不区分 `pending_inputs`，该提示从未写入派生历史，也不是 DQ13 所述的“取消”情形；设计没有任何一处规定“空响应、无工具调用”时提交什么（只提交 `User`、提交空集还是废弃）、以哪种原因废弃，也没有用例或探针覆盖该分支（全仓无 `ScriptStep::text("")` 文本响应）。
  - 实现者按正文与自检会认为 `Cancelled` 只用于取消路径，按最简实现会得到在正常完成中发出 `Cancelled` 废弃事件的行为，二者不同；R17 要求对每条路径写明后果，R9 要求领域模型与关键流程相互一致。

## 建议项

- **S1（R22）** 设计“对外操作”表（`design.md:581`）只列 `ToolGateway::execute`，未列必须实现的 `check`；`DraftSink` trait 在“端口”代码块（`design.md:510-520`）中未出现，只作为名称列在“公开类型”（`design.md:599`）与提供方提纲（`design.md:116`）。建议在表与端口块中补齐，保持正文与骨架同一套签名。

- **S2（R8）** `ModelResponse::limited()` 与 `ModelResponse::with_tokens()`（`contract.rs:320-329`）在骨架、桩与用例中没有任何调用点（用例用 `ScriptStep::limited/with_tokens`，`stubs.rs:53-65`），设计称其为公开构造辅助（`design.md:599`）。建议删除，或在桩中改用这两个构造器以证明其有使用方。

- **S3（R20）** `DraftSink`（`contract.rs:379-383`）未像 `TranscriptWrite`（`contract.rs:359-360`）写明线程、阻塞与并发约定；其 `commit`/`abandon` 由 Loop 工作线程经 `AttemptDraft` 调用。建议补一句与 `TranscriptWrite` 对齐的约定。

- **S4（R17）** 运行正常结束（非取消）时，inbox 中未读的 `NextStep`/`NextTurn` 输入不会进入任何请求，也不出现在 `RunOutcome` 或 `CancelReport` 中，`submit_input` 此前已回告 `Accepted`。需求 F02 只规定取消时的处置，建议在“调用方义务”或 `Run::submit_input` 注释写明正常结束时未读输入不报告、仍留在提供方。

- **S5（R23）** 驱动方示例的 `// F04-S3、S5、S6…` 块（`design.md:50-53`）使用 `out` 但没有创建运行；`design.md:13` 已声明每个 `// F…` 块是独立场景、`out` 指该场景自己的结果，该块仍缺少 `let out = ...`，建议补齐或改写成独立场景。

- **S6（R22）** 设计“契约验证”记录探针 7 个（`design.md:640`）与 `tests/probes.rs` 一致；但 R23 自检（`design.md:629`）仍只提“`tests/caller_roles.rs` 覆盖驱动方、观察者、取消发起方与重试场景”而未提新增的重试驱动函数名，建议顺手对齐表述（不阻断）。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。caller_roles 1 + probes 7 + use_cases 40 = 48 个测试全部通过（另有 0 doc-tests），与 `design.md:639-640` 记录的 40 个场景用例、7 个探针用例一致。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 再恢复），未运行，因此本记录不声称已核实 `design.md:641`“9 项变异全部被用例发现”的结果。
- 本次评审另做只读检索：`declarations`、`TranscriptItem::User`、`ModelErrorKind`、`AttemptDraft`/`DraftSink`、`ModelResponse::limited/with_tokens`、`AttemptAbandoned` 及 `minimal.rs` 中 `commit_assistant` 分支，结果已写入上述条目。

阻断项总数：1；建议项总数：6。
