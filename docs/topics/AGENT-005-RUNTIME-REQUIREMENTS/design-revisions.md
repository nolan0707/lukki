# 方案设计修订记录

`design.md` 只写当前有效的设计；本文件记录修订历史、过程证据与各轮审查回应。审查原文留在独立的审查记录文件里，本文件只写回应。

## 契约验证暴露并回改的问题

| 编号 | 暴露方式 | 问题 | 回改 |
| --- | --- | --- | --- |
| V1 | 场景用例 F02-S3 首次编写 | 用补充输入（`Command::Input`）在有活动运行时构造“排队输入”，但按 DQ4 补充输入在运行中进入当前运行，排队的是 `Start`/`Continue` | 用例改用 `Command::Continue` 排队；契约不变，已在 DQ4 写明 `Input` 与 `Start`/`Continue` 的处置差异 |
| V2 | 场景用例 F04-S4 | 关闭报告的资源清理只统计“已终态且未清理”的运行，运行中未清理的运行被报告为 `Complete` | 最简实现改为存在任何清理未完成的运行即 `TimedOut`；契约语义不变 |
| V3 | 探针 `probe_supplemental_reply_after_run_ended_is_queued` | 运行结束后到达的补充输入回复排队但没有触发后续运行 | 最简实现在排队后尝试启动后续运行；契约不变（补充输入作为后续执行可处理的输入） |
| V4 | 场景用例 F03-S5 | 遥测导出 `Lost` 的条目仍出现在 `TelemetryReport.items` 中 | 最简实现只在 `Exported` 时加入条目；缺口单独记录；契约不变 |
| V5 | 契约评审 B5、B9、B10 | 中断接受后运行仍是 `Running`，第二次中断却返回 `NotRunning`；`close` 返回时 `TimedOut` 是瞬时值但再次调用固定返回旧报告；关闭时排队输入与待答请求结局未定义 | 运行增加 `Cancelling` 状态，拒绝改为 `AlreadyStopping` 与 `RunEnded`；`close` 首次执行步骤、之后重新评估资源清理；关闭丢弃排队输入（`InputDiscarded`）并把待答请求结束为 `Cancelled`（`InteractionClosed`）；`PersistenceClose` 增加 `InProgress` |
| V6 | 契约评审 B8 | `DurableStore::record` 无返回值，写入失败对调用方不可见；事件类型名预设已持久化 | `record` 返回 `RecordOutcome::{Stored, Failed}`；`RuntimeEvent` 取代 `PersistedEvent`；失败事件与关闭后产生的事件列在 `RuntimeSnapshot.undurable`，仍可经 `replay` 读取；存储方 `close` 之后不再调用 `record` |

## 使用方代码改动记录

- 初版按角色函数写入 `contract-verification/AGENT-005-runtime/tests/caller_roles.rs`，原样编译通过；未改动。

## 契约修订记录

- 在 `contract.rs` 初稿后补充 `EventKind::InputQueued`（排队输入事件），有用例路径；`NotRunning` 已在评审 B5 中拆为 `AlreadyStopping` 与 `RunEnded`。
- 首轮契约评审（不通过，11 项阻断 B1—B11、7 项建议 S1—S7）后的逐项回改：
  - B1：删除无使用者的 `Timeout` 与 `from_millis`；取消宽限期由实现决定，最简实现宽限期为 0。
  - B2：`Runtime` 操作面移入契约骨架，定义为 `pub trait Runtime`；最简实现类型改名 `MinimalRuntime` 并实现该 trait，使用方代码与用例只依赖契约类型。
  - B3：删除 `Settlement`；结束方式统一为 `InteractionOutcome::{Approval, Input, Cancelled}`，用于 `ReplyOutcome::Closed`、`InteractionStatus::Closed`、`EventKind::InteractionClosed` 与关闭流程；`ReplyRejection::AlreadySettled` 改名 `AlreadyClosed`。
  - B4：`Continue` 在会话本 Runtime 内从未有过运行时返回 `Rejection::NoPreviousRun`，其余与 `Start` 相同；新增探针覆盖。
  - B5：`RunState` 增加 `Cancelling`；删除 `NotRunning`，拆为 `AlreadyStopping` 与 `RunEnded`；重复中断探针固定断言 `AlreadyStopping`。
  - B6：契约头部、DQ13、走查与调用方义务统一为：观察者回调时未持锁，可读状态或提交命令，不得阻塞或耗时；嵌套与多线程送达不保证序号顺序，权威顺序看 `EventSeq` 与 `replay`；新增嵌套提交探针。
  - B7：契约头部写明四个端口与 `RunReporter` 可从任意线程同步调用 Runtime，但不得持自身锁调用；F04-S4 由 `RunWorker::signal` 回调 `Runtime::send` 的路径与约定一致。
  - B8：`DurableStore` 拆分 `SessionHistoryStore`、`ExecutionClaimer`、`RecordSink`、`StoreCloser`，组合 trait 不新增方法；`record` 返回 `RecordOutcome`；`RuntimeEvent` 取代 `PersistedEvent`；`RuntimeSnapshot.undurable` 报告未持久化事件；新增失败探针。
  - B9：关闭不再缓存固定报告：首次调用完成关闭步骤，之后只重新评估资源清理并保持首次持久化结果；`PersistenceClose::InProgress` 表示首次关闭未返回时的重入调用；F04-S4 增加关闭后重新评估断言。
  - B10：关闭丢弃排队输入并发 `InputDiscarded`，待答请求以 `Cancelled` 结束并发 `InteractionClosed`；关闭开始后新发起的交互请求直接以 `Cancelled` 结束；F04-S4 增加断言。
  - B11：删除 `InteractionDraftKind`，`InteractionProposal { kind: InteractionKind, origin }`。
  - S1：场景用例数更正为 37；S2：并行限制拒绝拆为 `ParallelNotAllowed`，`CapacityFull` 只表示容量；S3：`Job`、`JobControl` 改名 `RunAssignment`、`RunReporter`，不再与“不称作业”的命名依据冲突；S4：`WorkerSignal` 三个变体写明收到后不响应的后果；S5：持久化能力按职责拆成四个 trait 后组合（见 B8）；S6：`RunView.command` 写明排队输入转为运行时是原排队命令标识；S7：重复中断探针固定期望。

## 契约评审

首轮独立评审结论为不通过（阻断 11 项、建议 7 项），原文见 [`contract-review.md`](contract-review.md)。逐项回改后第二轮评审仍不通过：旧阻断 B1—B11 全部关闭，S3 在注释上有残留；新报 5 项阻断（R2-B1—R2-B5）与 7 项建议（R2-S1—R2-S7）。第二轮逐项回改如下，然后送第三轮：

- R2-B1：`InteractionOutcome::Input` 注释与流程 7 写明运行结束后回复仍有效：入队并（会话空闲时）启动下一轮运行；`RunView.command` 与 `RunAssignment.command` 改为 `Option<CommandId>`，回复触发的运行与 `RunStarted` 事件均为 `None`，不再伪造 `CommandId(0)`；探针增加断言，并验证已终态运行 `request_interaction` 返回 `None`。
- R2-B2：契约 `Command::Close` 与 `Runtime::close` 注释写明两者执行同一关闭步骤、`send` 回执为 `Closing`（关闭中重复发送同回执，已关闭为 `RuntimeClosed`）、关闭报告经 `close()` 读取；流程 9 与走查同步。
- R2-B3：`EventKind::CommandAccepted` 改名 `InterruptAccepted { run }`，注释写明其余命令各自的结果事件；最简实现、事件名称与正文同步。
- R2-B4：删除 `DurableRecord` 与无生产者的 `Command` 变体；`RecordSink::record(&RuntimeEvent)` 只接收事件；最简实现、端口桩、使用方代码、设计正文同步。
- R2-B5：新增探针 `probe_interrupt_unknown_and_ended_run_is_rejected` 覆盖 `UnknownRun` 与 `RunEnded`；R8 自检改为据实引用。
- R2-S1：`caller_roles.rs` 注释改为 `RunReporter` 与“运行指派”；R2-S2：契约头部与 `LiveObserver` 注释写明同一观察者可能被多个线程并发调用 `on_item`，观察者自行同步；R2-S3：新增探针 `probe_close_reentrant_from_observer_reports_in_progress` 覆盖 `PersistenceClose::InProgress`；R2-S4：正文嵌入两张修订后的图；R2-S5：`InteractionOutcome::Cancelled` 注释改为审批与补充输入都可由 `Reply::Cancel` 撤回；R2-S6：`subscribe` 说明不回放既有事件，`unsubscribe` 说明未知标识不做事；R2-S7：`request_interaction` 返回 `Option<InteractionView>`，运行不存在、已终态或非 `Open` 时返回 `None` 且不发事件。

第三轮评审通过（阻断项 0，建议项 R3-S1—R3-S6），按其建议补齐注释，不改变行为：

- R3-S1：`report_cleanup_complete` 注释写明终态前报告被忽略、终态后重复报告不再发事件。
- R3-S2：`report_interruptible` 注释写明默认值可中断、终态后忽略。
- R3-S3：`time_out` 注释写明已 `Closed` 返回当前视图、未知请求返回 `None`。
- R3-S4：`CommandOutcome::Accepted` 注释按 `Disposition` 写明 `session`、`run` 取值。
- R3-S5：`EventKind::RunStarted` 注释写明回复触发运行的 `command` 为 `None`。
- R3-S6：`SessionView.cleaning` 注释改写为只由中断被接受置真、清理完成后置假；`close` 不改变该字段（设计审查 S1 时再修正）。

## 方案设计独立审查（设计审查）回应

第一轮设计独立审查（[`design-review.md`](design-review.md)）不通过，阻断项 3 项、建议项 7 项：

- B1（来源对照证据错配）：逐条按 `evidence.md` 事实索引重写 DQ3、DQ5、DQ6、DQ7、DQ8、DQ9、DQ10、DQ11、DQ12 的来源对照：Codex 事件 ID 用 E11，关闭/取消分属 E16、E17，旧任务身份 E15，恢复 E18、E25、E35、E40，遥测分型 E27、E7，拒绝与结果 E12、E14、E23、E30；删除没有证据支撑的断言，Claude Code 无公开 Runtime 接口改为注明来自覆盖范围限制。
- B2（`RunReporter` 归属矛盾）：`RunReporter` 统一为 Runtime 实现、随 `RunWorker::start` 交给运行组件的报告入口，不是边界外实现的端口；目标与非目标、提供方端口段、走查与系统图同步（图按此修订）。
- B3（角色代码覆盖虚报）：`application_caller` 补 `Withdraw` 与 `run_for_input`，去掉不属它的 F06；`frontend_and_viewer` 补 `run()` 与 `session()`；`interaction_provider` 实际调用 `respond(..., Reply::Cancel)`。
- S1：`SessionView.cleaning` 注释改为只由中断被接受置真、`close` 不改变（并更正 R3-S6 的修订记录）；S2：图按本回应修订（`create` 不入 trait、操作面补全、`StoredSession` 归边界外、补 `UnknownRun`、`TimedOutPending` 标可选、关闭命令回执例外）；S3：可推翻断言表的“探针关闭后补充回复”改为 F04-S4；S4：自检中 `Command` 覆盖、`RuntimePorts` 命名与 `Reply::Cancel`/`InteractionOutcome::Cancelled` 表述更正；S5：正文新增“创建入口”说明，走查表首行改为创建入口；S6：DR13 改为可观察结果（回调可同步重入，不需调用方持锁）；S7：`MyWorker` 保留对 `request_interaction` 返回值的处理，`interaction_provider` 调用 `Reply::Cancel`。

## 方案设计独立审查第二轮回应

第二轮设计独立审查（[`design-review.md`](design-review.md) 第二轮）不通过，阻断项 1 项、建议项 3 项：

- 第二轮 B1（使用方代码正文未同步）：`design.md` 应用调用方覆盖列表去掉 F06；代码片段按 `caller_roles.rs` 的 `application_caller` 原样重抄，补入 `run_for_input` 与 `Command::Withdraw`。
- 第二轮 S1：可推翻断言表改为“可同步调用 Runtime 并重入，调用方不需持锁”；系统图 tx00072 去掉“不在内部锁上发生”。
- 第二轮 S2：DQ1 的 DeepSeek/OpenCode 依据改为 E23、E27、E30、E33；DQ2 的 Claude Code 依据只留 E1 并改写断言；DQ4 的 Codex 断言改为活动槽（E10）与有界命令通道背压（E13）。
- 第二轮 S3：`MyWorker` 用 `if let Some(request)` 处理 `request_interaction` 的返回并调用 `report_duplicate_state`；“对外能力”中应用调用方查询列表去掉 `input_origin`（归审批与补充输入提供方）。

## 方案设计独立审查第三轮

第三轮设计独立审查（[`design-review.md`](design-review.md) 第三轮）通过，阻断项 0，建议项 2 项未处理：`design-overview.excalidraw.md` tx00071（含导出 SVG）仍保留“端口调用不在内部锁上发生”的机制措辞；`design.md` 审批与补充输入提供方的能力列表漏列 `input_origin`（使用方代码与走查表已归该角色）。两项留待用户确认设计时决定。

## 设计文档结构调整记录

- 初版按模板 13 个小节组织；总体图待契约评审通过后由作图子代理绘制并嵌入。
- 首轮评审回改后同步修订正文：目标与非目标、使用方代码、DQ2、DQ4、DQ5、DQ6、DQ7、DQ8、DQ11、DQ12、DQ13、假设 A1—A3、领域模型表、对外能力、公开类型、状态与终态、关键流程 2、5、6、7、9、11、不变量、端口说明、走查表与返回值、调用方义务、R8、R9、R15—R22 自检、需求覆盖、可推翻断言。
