# 契约评审记录（第七轮）

> 独立契约评审（方案设计第 7 步，第七轮）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”“契约质量自检”“未解决限制”各节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪，并逐条核对前六轮 B1—B22，以当前代码与设计正文为准。

## 结论

通过。

## 前六轮阻断项复核

- B1—B20 已在第二至第六轮逐项确认消除，本轮复验未见回退：`ToolGateway` 只有 `check` 与 `execute`（`contract.rs:337-340`）；`DraftSink` 公开且 `AttemptDraft::new` 为公开构造入口（`contract.rs:360-380`）；`ModelError` 只有 `retryable` 与 `message`（`contract.rs:119-123`）；工具声明由桩自持（`stubs.rs:161-196`）；观察者示例使用 `match &ev.kind` 与引用比较（`design.md:141-144`）；驱动方示例使用 `model.requests()`（`design.md:25`、`32`）；`commit_assistant` 仍带 `cancelled: bool`（`minimal.rs:1019-1044`），探针 `probe_empty_text_finish_commits_input_and_not_cancelled`（`tests/probes.rs:154-174`）通过；F05-S4 正文规则（`design.md:563`）与断言（`design.md:54-60`、`tests/use_cases.rs:582-604`）一致。
- B21（R22/R9）已消除：`design.md:455` 的 `LoopFailure` 定义已改为 `Tool(ToolError)`；全文检索 `ToolFailure` 在 `design.md`、`src/`、`tests/` 均无命中，同一文档其余位置（`design.md:510`、`515`、`522`、`616`、`622`）与骨架 `contract.rs:125-129` 一致。
- B22（R23/R17）已消除：`design.md:63-69` 的 F07-S1 块已自带 `let run = loop_.start(RunRequest::new("长任务"))`、`run.cancellation().cancel()` 与新的 `let out = run.wait()`，并注明“独立场景：模型脚本挂起，取消后以 Cancelled 结束”；不再复用 F05-S4 块的 `out`，断言来源成立。

## 上一轮建议项复核

- S1 已采纳：`design.md:40` 与 `design.md:55` 分别给 F02-S2/S3 与 F05-S4 块补了“模型脚本挂起”的说明，并写明 F05-S4 的脚本形态。
- S2 已采纳：`design.md:652` 的 R23 自检已写入“每个 `// F…` 块自带独立运行，不跨块复用 `out`”。
- S3 已采纳：`design.md:401` 的概念表已并入 `Cleanup`、`CancelReport`、`InputReceipt`，并写明它们作为结果载荷由对应操作覆盖。
- S4 已采纳：`design.md:622` 已区分 `ModelResponse::ok`（供桩与用例）与 `ModelResponse::limited`、`with_tokens`（供模型提供方实现，`stubs.rs:114-119` 使用）。

## 逐项证伪结果（R8、R9、R15—R23）

- R8 最小：逐项删去法未见无需求对应的公开类型、变体或字段。`RunInput`/`InputReceipt`/`InputTiming`、`TurnEnd`/`RunEnd`/`StepEnd`、`Stop`、`LimitKind`、`CallOutcome`、`EventKind`、`ModelResult`、`Cleanup`、`AbandonCause` 均在自检与用例中有到达路径；`ModelRequest::history_version` 由 `DerivedHistory::version` 来源在 `tests/use_cases.rs:283` 断言。
- R9 领域对象站得住：`Loop`、`Run`、`Events`、`RunOutcome`/`TurnOutcome`/`StepOutcome`、`ModelRequest`、`Cancellation` 的存在理由、身份与生命周期在概念表（`design.md:393-405`）成立；内部 `Emitter`、`CollectSink`、`TurnState`、`RunShared` 不出现在公开签名（`contract.rs`、`minimal.rs` 中仅 `pub(crate)`）；边界两侧同名对象（`InputInbox` 与来源、`ModelRequest` 与驱动方 `requests`）在正文写明对应。
- R15 一词一义：`Cleanup::{Cleaned, NotReported, TimedOut}` 分指三种处置；`AbandonCause::{WriteFailed, Cancelled, ModelFailed}` 分指三种废弃原因（`minimal.rs:573`、`630`、`861`、`1031`、`1065`）；`提交`只用于 `AttemptCommitted`；`Stop::{NoToolCalls, AllTerminate, NoWork}` 互斥。
- R16 名称说调用方的事：操作名 `start`、`submit_input`、`cancel`、`events`、`wait_cleanup`、`wait` 为调用方动作；端口按能力命名（`ModelSource`、`ToolGateway`、`TranscriptRead`/`TranscriptWrite`、`InputInboxFactory`/`InputInbox`、`RetryPolicy`）；公开类型无“队列/已入队/Port/Adapter”等内部或来源术语。
- R17 选了就知道后果：`OnCancel` 两变体在 `RunRequest` 上配置且为唯一来源（`design.md:434`、`610`、`646`）；`RetryDecision::RetryAfter` 指定等待、期间检查取消（`design.md:631`、`647`）；`InputTiming` 回告去向；`Closed` 只在运行结束后出现（`minimal.rs:27-29`、`63`）；长度截断与取消强制分支的不支持由 `LimitKind::Length`/`CancelReceipt` 与 `design.md:695-702` 交代。
- R18 完成点与期限：`start` 是发起点；`cancel` 的 `Accepted` 是接受点；终态经 `wait` 或 `RunFinished`；`wait_cleanup` 带期限且超时可重试；`wait` 无期限并在 `design.md:611`、`contract.rs:572-573` 与“未解决限制”写明不承诺强制中止。各结局对应 `Cleanup` 三值与 `CancelReport.cleanup` 两值，正文与骨架一致。
- R19 接口按职责划分：六个端口各自单一实现者与变化原因；`TranscriptRead`/`TranscriptWrite` 的拆分在 DQ11 对照 `std::io::Read`/`Write` 记录（`design.md:355`）；`ResponseSink` 是仅含两个回调方法的命名 trait，由 Loop 在 `stream` 调用内实现（`minimal.rs:150-170`）；`AttemptDraft` 的工厂（`TranscriptWrite::begin_attempt`）与产物（`AttemptDraft`）分开；必须实现方法均为最小集合，无未使用的方法（`declarations` 已删除）。
- R20 回调与并发：`ModelSource::stream`、`ResponseSink`、`ToolGateway`、`TranscriptRead`/`TranscriptWrite`、`DraftSink`、`RetryPolicy` 的线程、顺序、阻塞、可并发调用与慢处理后果均写在骨架注释（`contract.rs:288-303`、`334-339`、`350-356`、`375-376`、`395-396`）与 `design.md:649`；`Events` 唯一读取者、`Cancellation` 跨线程、无 async 运行时及接入方式（`design.md:218`、`698`）均有交代。
- R21 身份稳定，内部不外露：`Run` 可克隆、结束后仍可查询 `wait`/`cancel` 且返回 `AlreadyFinished`（`minimal.rs:517-524`、探针 `tests/probes.rs:63-74`）；`Run::events` 二次返回 `None`；公开类型不含内部锁；`RunShared`、`CancelState` 均为 `pub(crate)`。
- R22 前后一致：对外能力、事件、端口、类型定义（`design.md:407-556`）与 `contract.rs` 逐项同名同形（`RunEnd`/`TurnEnd`/`StepEnd`、`CancelReport`、`Cleanup`、`LoopFailure::Tool(ToolError)`、`ToolDeclaration`、`ModelResponse` 等）；同类操作返回值形式一致；用例与骨架使用同一套名称。
- R23 示例说得通：六段使用方代码逐块读通——对象均先创建，方法存在，参数与返回类型相符；F07-S1 块自带运行与取消；F02-S2/S3 与 F05-S4 块有脚本挂起说明；观察者块使用 `match &ev.kind`、`ev.clone()` 与引用比较；`tests/caller_roles.rs` 按 `driver`、`observer`、`canceller`、`retry_driver` 编译运行通过。

## 阻断项

无。

## 建议项

- **S1（R22/R9）** 正文与用例对“重复结算”的约定未落到验证实现。`design.md:571`（I4）与 `design.md:616` 写“缺项或重复转为 `LoopFailure::Tool`”，但最简实现只比较长度（`minimal.rs:782` `settlement.outcomes.len() != valid.len()`），等长而重复的 `CallId` 不会被判为失败，会按位置分配给另一个调用；`tests/probes.rs` 只覆盖缺项。建议在最小实现补上按 `CallId` 的对应校验并加一个重复结算探针，或把正文改为只承诺 Loop 校验“数量与顺序对应”。

- **S2（R22）** `Cleanup::TimedOut` 的表述在正文与骨架间有细微差别：`design.md:612` 写“`TimedOut` 表示等待超时而运行尚未结束”，`contract.rs:567-568` 与 `contract.rs:98` 写“运行未结束或尚未收敛”“运行可能仍在进行”。两者对调用方后续动作（是否还需再次等待、运行是否仍在进行）暗示不同，建议统一为“运行尚未结束或清理尚未报告”。

- **S3（R23）** `design.md:40-49` 的 F02-S2/S3 块未写明 NextStep 的提交发生在“首个请求已发出之后”（只写“首个响应发出前”）。按最简实现，Step 0 在构造请求前会调用 `take(Boundary::Step)`（`minimal.rs:320-326`）；若提交早于该领取，`先只读` 会落入首个请求，`requests[1]` 不含它，断言不成立。验证用例用 `started` 标志固定了这一顺序（`tests/use_cases.rs:165-167`）。建议把注释改为“首个请求已发出、响应未返回时提交”，与 F05-S4 块的写法一致；另外该块注释说脚本只有两次响应，而 Turn 1 需要第三次响应才结束，可一并注明“耗尽后按无工具调用完成”。

- **S4（R17/R22）** `design.md:563` 把“恢复请求”列为触发最大 Turn 数检查的 Turn 输入，但 `RunRequest::resume().max_turns(0)` 在最简实现中走 `Completed(NoWork)` 分支（`minimal.rs:234-266`），不会得到 `Limited(MaxTurns)`；`max_turns(0)` 的后果未定义。建议限定 `max_turns >= 1`（或写明 0 的语义），使正文规则与实现、用例一致。

- **S5（R23）** 驱动方示例 F01-S1（`design.md:19`）给 `read_file` 传 `{"path":"a.rs"}`，而同一文档工具执行方示例的 `check` 对参数不是 `{}` 的调用返回 `InvalidArguments`（`design.md:102`），验证用例一律传 `"{}"`（`tests/caller_roles.rs:10`）。按字面，示例里的调用会被判为 `Rejected` 而不会执行（断言仍恰好成立）。建议把示例参数改成 `"{}"` 或注明该 `check` 是示意。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。lib 单元测试 0 + caller_roles 1 + probes 9 + use_cases 40 = 50 个测试全部通过（另有 0 doc-tests），与 `design.md:662-663` 记录的 40 个场景用例、9 个探针用例及 `README.md` 一致。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 后恢复），未运行，因此本记录不声称已核实 `design.md:664`“9 项变异全部被用例发现”的结果。
- 本次评审另做只读检索：`ToolFailure` 在 `design.md`、`contract-verification/` 的全部命中（无）、`design.md:63-69` 驱动方 F07-S1 块逐行对照、`design.md:407-556` 与 `contract.rs` 的类型逐项比对、`minimal.rs:782` 结算校验与 `tests/probes.rs` 探针清单，结果已写入上述条目。

阻断项总数：0；建议项总数：5。
