# 契约评审记录（第六轮）

> 独立契约评审（方案设计第 7 步，第六轮）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”“契约质量自检”“未解决限制”各节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪，并逐条核对前五轮 B1—B20，以当前代码与设计正文为准。

## 结论

不通过。

## 前五轮阻断项复核

- B1—B18 已在第二至第五轮逐项确认消除，本轮复验未见回退：`ToolGateway` 只有 `check` 与 `execute`（`contract.rs:337-340`）；`DraftSink` 公开且 `AttemptDraft::new` 为公开构造入口（`contract.rs:360-380`）；`ModelError` 只有 `retryable` 与 `message`（`contract.rs:119-123`）；工具声明由桩自持（`stubs.rs:161-196`）；观察者示例使用 `match &ev.kind` 与引用比较（`design.md:135-138`）；驱动方示例使用 `model.requests()`（`design.md:25`、`32`）。
- B19（R15/R17/R9）已消除且未见回退：`commit_assistant` 仍带 `cancelled: bool`（`minimal.rs:1019-1044`），正常结束路径传 `false`、取消路径传 `true`；探针 `probe_empty_text_finish_commits_input_and_not_cancelled`（`tests/probes.rs:154-174`）通过；DQ13、状态与终态、R15 自检一致（`design.md:380`、`557`、`637`）。
- B20（R23/R17）已消除：`design.md:50-59` 的 F04-S3 独立场景只断言非法调用转 `Rejected`；F05-S4 改为先 `start(RunRequest::new("改用").max_turns(1))` 再 `submit_input(NextTurn)`，断言 `out.turns.len() == 2` 与 `out.turns[1].end == TurnEnd::Limited(LimitKind::MaxTurns)`，与 `tests/use_cases.rs:582-604` 及 `design.md:556` 的规则一致；正文 `design.md:556` 已写明最大 Turn 数在“准备开始下一个 Turn 且已有该 Turn 的输入”时检查、以新增零 Step Turn 体现、无后续输入时不触发。

## 上一轮建议项复核

- S1、S2 已采纳：`design.md:603` 写明 `Closed` 只在运行结束后出现，并写明取消被接受后至运行结束前提交的输入仍返回 `Accepted`、不保证被读取，`CancelReport.pending_inputs` 只统计 `dispose` 那一刻的未读输入。
- S3 已采纳：`tests/probes.rs:176-195` 调用 `Events::next` 阻塞读完全部事件，探针计数与 `design.md:656`、`README.md` 的 9 个一致。
- S4 只在骨架侧消除、正文未同步：`contract.rs:125-129` 已改为 `LoopFailure::Tool(ToolError)` 并删除 `ToolFailure`，但 `design.md:448` 仍写 `ToolFailure`，见下方 B21。
- S5 已采纳：`design.md:596-599` 的对外操作表已补 `InputInbox::push` 与 `AttemptDraft::commit / abandon`。
- S6 已采纳：`design.md:395` 的概念表已补 `Events`。

## 阻断项

- **B21（R22 前后一致 / R9 领域对象站得住）** 契约正文的 `LoopFailure` 定义引用了不存在的 `ToolFailure`，与契约骨架和同一文档其他章节不一致。
  - `design.md:448` 写 `pub enum LoopFailure { Model(ModelError), Tool(ToolFailure), Internal(&'static str) }`，但 `ToolFailure` 在 `design.md` 全文、`contract.rs`、`stubs.rs` 与 `tests/` 中均无定义；契约骨架 `contract.rs:125-129` 为 `Tool(ToolError)`，`design.md:510`、`515`、`564`、`615` 也一律使用 `ToolError`。
  - R22 要求契约骨架、用例、图和正文使用同一套名称；R9 要求对外契约的类型定义前后一致、足以指导实现。`design.md:400-454` 的“对外能力”是契约的规范表述，实现者按它无法找到 `ToolFailure`，或会误以为工具失败需要另一种类型。第五轮 S4 只改了骨架和用例，正文定义漏改，属于同一变更未同步到位。

- **B22（R23 示例说得通 / R17 选了就知道后果）** 驱动方示例的 F07-S1 块复用了上一场景的 `out`，其断言与上一块的断言互相矛盾，且与文档声明的“每个 `// F…` 块是独立场景”不符。
  - `design.md:13` 声明“每个 `// F…` 块是独立场景，`out` 指该场景自己的运行结果”。但 `design.md:61-63` 的 F07-S1 块没有 `loop_.start`、没有取消调用，也没有新的 `let out = ...`，直接对紧邻的 F05-S4 块（`design.md:54-58`）的 `out` 断言 `out.turns.last().unwrap().end` 为 `TurnEnd::Cancelled(CancelReport { pending_inputs: PendingInputs::Retained { .. }, .. })`。
  - 同一个 `out` 已被 `design.md:58` 断言 `out.turns[1].end == TurnEnd::Limited(LimitKind::MaxTurns)`，一个值不可能同时以 `Limited(MaxTurns)` 和 `Cancelled` 结束。按字面读，这段示例自相矛盾；按 R23 所说“每步调用的对象都已创建、结果与断言的来源一致”，F07-S1 场景在示例里没有创建运行、没有发起取消，断言没有来源。取消发起方的完整写法在 `design.md:150-159` 另有一段，驱动方这段需要自己补一个发起并取消的运行（例如 `let run = loop_.start(...); run.cancellation().cancel(); let out = run.wait();`），按 `run.cancellation().cancel()` 返回 `Accepted` 的约定组织。

## 建议项

- **S1（R23）** `design.md:53-58` 的 F05-S4 独立场景在 `start` 后立即 `submit_input(NextTurn)`，没有说明模型响应在提交完成前挂起。若 Turn 0 在提交前已以无工具调用结束，`submit_input` 会返回 `Closed`、`turns.len()` 为 1，断言不成立。验证用例用 `ScriptStep::Hold` 固定了这一顺序（`tests/use_cases.rs:586-599`）。建议在该块注明“模型在下一轮输入提交前未结束（脚本挂起）”，与 `design.md:13` 的独立场景说明保持一致。`design.md:39-48` 的 F02-S2/S3 合并块同理，且未给出能产生 `turns[1]` 的脚本形态（需工具调用 + 无工具调用两个响应后再一轮）。

- **S2（R22/R23）** `design.md:646` 的自检 R23 仍写“使用方代码六段与契约骨架逐项对应（……）”，但自检没有点出上面 B22 的跨块复用；建议在 B22 修正后把“每个 `// F…` 块自带独立运行”写进 R23 自检的核对项，避免下次合并块时再出现。

- **S3（R9）** “概念与关系”表列出 `Events` 后，`Cleanup`、`CancelReport`、`InputReceipt` 这些调用方实际持有的结果类型仍未入表；可与 `Events` 一样补一行或说明它们作为结果载荷由对应操作的条目覆盖。

- **S4（R22）** `design.md:615` 说“构造器与查询辅助（`ModelResponse::ok/limited/with_tokens`、……）是公开辅助”，`ModelResponse::limited` 与 `with_tokens` 目前只在 `stubs.rs` 内部使用（`stubs.rs:114-119`），测试与用例代码不直接调用；按前几轮对 `Events::next` 的标准，建议在用例里直接使用，或只保留 `ok` 并在说明中注明其余两个由模型提供方实现使用。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。caller_roles 1 + probes 9 + use_cases 40 = 50 个测试全部通过（另有 0 doc-tests），与 `design.md:655-656` 记录的 40 个场景用例、9 个探针用例及 `README.md` 一致。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 后恢复），未运行，因此本记录不声称已核实 `design.md:657`“9 项变异全部被用例发现”的结果。
- 本次评审另做只读检索：`ToolFailure`/`ToolError` 在 `design.md` 与 `contract-verification/` 的全部命中（`ToolFailure` 只出现在 `design.md:448`）、`design.md:50-63` 驱动方示例逐行对照、`tests/use_cases.rs:582-604` 的 F05-S4 断言，结果已写入上述条目。

阻断项总数：2；建议项总数：4。
