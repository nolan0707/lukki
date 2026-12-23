# 契约评审记录（第五轮）

> 独立契约评审（方案设计第 7 步，第五轮）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”“契约质量自检”“未解决限制”各节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪，并逐条核对前四轮 B1—B19，以当前代码与设计正文为准。

## 结论

不通过。

## 前四轮阻断项复核

- B1—B18 已在第二至第四轮逐项确认消除，本轮复验未见回退：`ToolGateway` 只有 `check` 与 `execute`（`contract.rs:341-344`）；`DraftSink` 公开且 `AttemptDraft::new` 为公开构造入口（`contract.rs:364-384`）；`ModelError` 只有 `retryable` 与 `message`（`contract.rs:120-123`）；工具声明由桩自持（`stubs.rs:192-196`）；观察者示例使用 `match &ev.kind` 与引用比较（`design.md:131-134`）；驱动方示例使用 `model.requests()`（`design.md:25`、`32`）。
- B19（R15/R17/R9）已消除：`commit_assistant` 增加 `cancelled: bool`（`minimal.rs:1019-1044`），正常结束路径（文本、长度截断、无工具调用、结算缺项、工具结算后）一律传 `false`（`minimal.rs:612`、`688`、`721`、`787`、`894`），`cancelled && text.is_empty()` 才废弃并报 `AbandonCause::Cancelled`；取消路径传 `true`（`minimal.rs:548`、`662`）。空文本响应以本 Step 输入提交并发布 `AttemptCommitted`，由探针 `probe_empty_text_finish_commits_input_and_not_cancelled`（`tests/probes.rs:154-174`）覆盖；DQ13（`design.md:376`）、状态与终态（`design.md:551`）与 R15 自检（`design.md:629`）已同步。

## 阻断项

- **B20（R23 示例说得通 / R17 选了就知道后果）** 驱动方示例中 `max_turns(1)` 场景的断言与设计自身的规则和验证用例相反，且正文没有写明最大 Turn 数在何处生效、以什么形态呈现给驱动方。
  - `design.md:50-55` 写“（独立场景：单次响应先发起工具调用，max_turns = 1 限制结束）”，随后断言 `out.turns[0].end == TurnEnd::Limited(LimitKind::MaxTurns)`，并要求 `out.turns[0].steps[0].calls[0]` 为 `CallOutcome::Rejected`。按设计的最简实现和场景用例，这两个断言不可能同时出现：`max_turns` 只在准备开始下一个 Turn 且有待处理输入时检查（`minimal.rs:268-300`），限制以**新增一个零 Step 的 Turn** 出现，而不是把已执行工具调用的 Turn 变成 `Limited`。F05-S4 用例明确断言 `out.turns.len() == 2` 且 `out.turns[1].end == TurnEnd::Limited(LimitKind::MaxTurns)`（`tests/use_cases.rs:594-603`）；该场景还必须先提交 next-turn 输入才能在第一个 Turn 结束后触发限制检查（`tests/use_cases.rs:598`）。当 `max_turns(1)` 且没有后续输入时，以工具调用结束的 Turn 0 只会继续 Step 或以 `Completed` 结束，运行不会出现 `Limited(MaxTurns)`。
  - 同一个块把 F04-S3/S5/S6 与 F05-S4/S5/S6 六个场景合并为一个运行（`design.md:50-55`），只保留一个 `out` 和一个断言组；即使忽略 Turn 数问题，`steps[0].calls[0]` 为 `Rejected` 需要模型脚本返回非法调用，而该独立场景没有相应声明，预算与长度限制两个被点名的场景也没有任何对应断言。注释声称的事与实际断言不一致，属于 R23 所列“结果与断言的来源一致”不成立。
  - 正文层面，`design.md` 只有 `RunRequest::max_turns` 的签名（`design.md:419`）、“最大 Turn 数（可选）”（`design.md:572`）与 `LimitKind::MaxTurns` 变体（`design.md:442`）；“状态与终态”（`design.md:548`）没有写最大 Turn 数达到时如何体现在 `RunOutcome::turns` 中（增加一个零 Step Turn）、检查发生在领取下一个 Turn 输入之后还是之前、没有后续输入时是否触发。R17 要求每个可选语义写明选择后的可观察后果，包括会不会产生新对象与顺序；这里唯一的后果说明反而写错。实现者按正文与示例会做出“Turn 0 结束时判最大 Turn 数并直接把该 Turn 标为 `Limited`”的另一种行为，与 F05-S4 的验证结果冲突。

## 建议项

- **S1（R22/R17）** 自检 R17 写“取消后 `submit_input` 返回 `Closed`”（`design.md:631`），与“返回值与错误”的“`Closed` 只在运行结束后出现”（`design.md:595`）及最简实现相反：`closed` 只在 `finish` 中置位，取消被接受后、运行结束前提交仍返回 `Accepted`（`minimal.rs:26-36`、`62-69`）。建议改为“运行结束后提交返回 `Closed`”，并说明取消被接受至运行结束之间提交的输入不保证被读取。

- **S2（R17）** 取消被接受之后、`dispose` 已执行之前或之后提交的输入，处置结果没有定义：取消路径只在 Loop 察觉取消时调用一次 `dispose`（`minimal.rs:315-318`、`410-416`），之后提交并返回 `Accepted` 的输入既不在 `CancelReport.pending_inputs` 的统计/清空范围内，也不会再被读取，且“返回值与错误”只规定了运行正常结束时未读输入留在提供方队列（`design.md:595`）。建议写明这一顺序约定或后果。

- **S3（R8）** `Events::next(&self)`（`contract.rs:592-594`）在 `tests/` 与 `caller_roles.rs` 中没有任何调用点（用例一律使用 `next_timeout`）；第二至第四轮对没有调用方的公开辅助（`ModelResponse::limited/with_tokens`、`declarations`）都按 R8 要求处理。建议补一个阻塞读取用例，或删除该方法只保留带期限的变体。

- **S4（R15/R8）** `ToolFailure`（`contract.rs:125-127`）与 `ToolError`（`contract.rs:193-196`）字段完全相同（只有一个 `message`），分别出现在 `LoopFailure::Tool` 与 `CallOutcome::Failed`。调用方对两者的处置若相同，按 R15“处置相同的不拆成两个词”应合并为一种类型；若有区别，建议在契约注释中写明。

- **S5（R22）** “对外操作”表（`design.md:579-591`）列出了 `TranscriptRead::derive` / `TranscriptWrite::begin_attempt` 与 `InputInbox::take / dispose`，但 Loop 实际调用、提供方实际实现的 `AttemptDraft::commit` / `abandon` 与 `InputInbox::push` 没有列进表中；建议补齐以保持表与端口块一致。

- **S6（R9）** “概念与关系”表（`design.md:383-393`）列出了 `Loop`、`Run`、结果类型、输入、事件、取消、请求，但 `Events` 观察句柄与 `Cleanup`、`CancelReport` 这些调用方实际持有的类型不在表中；建议补充 `Events` 一行。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。caller_roles 1 + probes 8 + use_cases 40 = 49 个测试全部通过（另有 0 doc-tests），与 `design.md:647-648` 记录的 40 个场景用例、8 个探针用例一致。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 后恢复），未运行，因此本记录不声称已核实 `design.md:649`“9 项变异全部被用例发现”的结果。
- 本次评审另做只读检索：`max_turns`/`MaxTurns` 在 `design.md` 的全部命中、`Events::next` 的调用点、`ToolFailure`/`ToolError` 的定义位置、`tests/use_cases.rs:594-603` 的 F05-S4 断言，结果已写入上述条目。

阻断项总数：1；建议项总数：6。
