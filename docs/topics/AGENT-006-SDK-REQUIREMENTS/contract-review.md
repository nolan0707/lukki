# 接口契约独立评审记录

审查对象：`contract-verification/AGENT-006-sdk/`（`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/`、`mutation-check.sh`、`README.md`）
审查方式：独立上下文子代理，只看契约验证目录，按“容易正确使用、不容易误用、接口小、隐藏实现、一致”五项标准和从调用方角度评价场景用例与契约品位评分。
审查性质：证伪审查，提出阻断项与建议项，作者逐项回应后复审。

| 轮次 | 结论 | 主要问题与修改 |
| --- | --- | --- |
| 1 | 不通过 | F03 生效语义不可观察，增加 `EffectiveDelivery`；`Resolution` 拒绝与取消重叠，删除 `Denied`，`Answered{Deny}` 表示拒绝，`Cancelled` 只表示未经回复终止。 |
| 2 | 不通过 | 事件序号与信号序号命名空间不同，改为公开序号与端口序号分离。 |
| 3 | 不通过 | 序号换算规则冲突，端口不可构造 `Submitted`（`RuntimeEventKind` 移除 `Submitted`）；同类问题合并为 `SettledOutcome`。 |
| 4 | 不通过 | 公开序号预留空位与 `Submitted`/迟到事件冲突，改为 SDK 顺序分配、`Gap{missed}`、`Late{input}`。 |
| 5 | 有条件通过 | `Duplicate` 无法换算时丢弃、端口按序送达写入文档；`Duplicate.seq` 为会话级公开序号；补 5 个约束用例；`RawSignal::Closed` 终止订阅；`InteractionRequested` 外层覆盖；`diagnostics_limit` 为字符；`open_with` 后检查 `state()`。 |
| 6 | 有条件通过 | 端口 `submit` 未传 `Input` 内容，增加 `input: &Input` 并补 `f02_c6`；`HistoryStart` 语义与 `Session::history()` 对齐为运行组件返回的读取起点；运行组件返回 `Invalid` 时保留待答请求；`History.records` 升序写入文档。 |
| 7 | 通过 | 无阻断项；修正 `Disposition` 文档措辞与 `HistoryStart` 推导顺序。 |

第七轮评审后，设计阶段独立审查（`design-review.md`）对契约验证提出的问题已单独处理：变异检查增加编译失败检测；`minimal.rs` 的关闭与终止会话分发与文档统一并补 `f01_c7`、`f02_c8` 用例；删除不可达的 `ErrorKind::InvalidInput` 与无依据的 `ENTRY_COMPACT`；新增分角色使用方代码 `tests/caller_roles.rs`。`replace_session` 补 `EntryStatus::Deprecated{usable:false}` 校验并新增 `f09_c8` 与变异“废弃的 replace 入口仍可用”（契约语义由 `EntryStatus` 文档原有约定，此前最简实现未覆盖）。除该处补全外，这些修改不改变对外契约语义。

设计确认关卡收到用户三点意见后，契约验证目录按修订后的设计同步修改：提供方接口由单个 `RuntimePort` 拆为 `Engine` 与 `ConversationChannel` 两个 trait，查询结果改为值类型 `EngineDescription`；`RawEvent` 去掉会话字段，由 SDK 交给运行组件的回调绑定所属会话；契约对象 `Session` 改名 `Conversation`，`SessionState` 改名 `ConversationState`，运行组件内部会话实例的标识不出现在公开类型，内部实例更换不影响调用方句柄（约束 C01）；新增 `c01_c1`、`c01_c2`、`c01_c3` 三个场景用例、`caller_roles.rs` 的 `app_caller_keeps_conversation_across_internal_session_swap` 和 4 项变异（接替会话事件回传到旧会话、新建与恢复会话重号、使用中会话可再恢复、恢复不沿用标识），`f07_s4` 补充接替会话事件的订阅断言。场景用例 84 个、探针 14 个、变异 41 项全部被用例发现。修订后的接口在第八轮设计评审中一并审查。

用户在设计确认关卡提出第二组三点意见（观察者 trait 与异步流式消费；交付语义不用队列等实现词；取消与中断区分并支持优雅停止与超时），并追问 NewWork 与并行工作的事件流、为何不引入异步运行时。契约验证目录同步修订：

- `EventHandler` 闭包类型别名改为对象安全 trait `EventObserver`（`fn on_item(&mut self, &StreamItem) -> Result<(), String>`），`Conversation::subscribe(impl EventObserver)`，并为闭包保留 blanket 实现；新增探针 `probe_observer_hands_items_to_caller_channel_for_async_work` 展示调用方在 `on_item` 内交接条目到自己的通道。
- 交付语义改名：`Delivery::{Unspecified, AfterCurrent, IntoCurrent, NewWork}`、`EffectiveDelivery::{Normal, IntoCurrent, NewWork}`、`Disposition::{Started, Waiting, Rejected}`、`DeliveryPolicy::{ExplicitRequired, DefaultAfterCurrent}`、`CompletionKind::Input.inserted`；契约注释写明 `NewWork` 是同一会话内另起独立工作而非新建会话，并行事件按 `input` 关联。
- 取消改名并加优雅期限：`Conversation::cancel(grace: Timeout)`、`ConversationChannel::cancel(grace) -> CancelAck`、`CancelAck`、`EntryName::Cancel`、`ENTRY_CANCEL`、能力名 `"cancel"`；`Timeout::ZERO` 常量；新增探针 `probe_cancel_forwards_grace_to_engine`。
- 场景用例 84 个、探针 16 个、使用方代码 2 个文件（`caller_roles.rs` 6 个测试函数）、变异检查 42 项全部为有效变异且被用例发现（含“取消不把优雅期限交给运行组件”）。
- 设计审查、需求审查与契约评审改由专职 `independent-reviewer` 子代理完成；`docs/WORKFLOW.md` 方案设计 rubric 重写为“依据与过程”和“契约质量”两组，工具新增 `DESIGN_*` 内容检查（只判断写了没有）。

## 第七轮之后的契约修订

以下修订由方案设计独立审查、用户设计反馈与需求基线第 9 版新增判定场景引起，均以 `design-revisions.md` 的“契约修订记录”为准：

- 提供方接口拆分为 `Engine` 与 `ConversationChannel`；`RawEvent` 去掉会话字段，由 SDK 的 `RawEventSink` 绑定所属会话；`Session` 改名 `Conversation`，内部会话实例不出现在公开类型（`design-review.md`）。
- 订阅改为对象安全 trait `EventObserver`；交付语义改为 `Delivery::{Unspecified, AfterCurrent, IntoCurrent, NewWork}` 与 `EffectiveDelivery::{Normal, IntoCurrent, NewWork}`；取消改为 `Conversation::cancel(grace: Timeout)` 与 `CancelAck`；关闭 `Client::close(grace: Timeout)` 与恢复 `resume_conversation(id, timeout: Timeout)` 由调用方给出期限并原样交给运行组件；`on_item` 线程与持锁约定写入契约（`design-review-round11.md`）。
- 需求基线第 9 版补充：`Outcome::Cancelled{reason}`；`SdkError` 增加结构化 `code` 与 `correlation`；`ExtensionState::Failed{reason}`；`RejectedKind::Unsupported`；`RawEventKind::InvalidInteractionRequest`，SDK 不把无效交互请求登记为待答，而以 `Outcome::Failed{kind: Error, reason}` 结算关联输入（`design-review-round12.md` 前）。
- 当前契约验证数量：场景用例 112 个（97 个判定场景 + 15 个补充约束）、探针 21 个、使用方代码 2 个文件（`caller_roles.rs` 7 个测试函数）、变异检查 46 项。
