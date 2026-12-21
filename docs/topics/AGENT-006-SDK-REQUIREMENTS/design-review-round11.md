# 方案设计独立审查记录（第十一轮）

审查对象：`docs/topics/AGENT-006-SDK-REQUIREMENTS/design.md`（冻结版本，revision 56）、`contract-verification/AGENT-006-sdk/`、两张图源文件与 SVG；对照冻结需求基线 `requirements.md`、`docs/WORKFLOW.md`（规范版本 4）方案设计 rubric R1—R23 与前轮审查记录。

结论：**不通过。** 阻断项 5 项（B24—B28），建议项 7 项新增（S42—S48），另有前轮维持 3 项（S29、S30、S40）。变异检查脚本未能重新运行，记为“未复现”。

## 阻断项

### B24 关闭与恢复没有写明期限、完成点与超期后的处理（R18）

- 引用原文：`design.md:403`“关闭后入口 `ClientState::Closed`，提交被拒绝且类别为 `Closed`，关闭前的在途工作以完成、取消或 `Unknown` 结算；重复关闭返回同一结果”；`design.md:384`“`Client::close` 返回 `CloseOutcome::{Completed, TimedOut, PartialFailure}`”；`contract.rs:1038`“关闭入口；可重复调用，返回同一结果。启动失败的入口关闭返回 `Completed`，状态保持 `Failed`。”；`contract.rs:1007-1009`“恢复一个已持久保存的会话……”；`design.md:789` 自检“`close` 返回 `Completed`/`TimedOut`/`PartialFailure`”。
- 违反的标准：R18“可能长时间进行的操作（等待、取消、关闭、恢复）写明期限由谁给出、期限内怎样收尾、超期后升级成什么、每种结局对应哪个终态，以及不承诺什么”。
- 为何阻断：`CloseOutcome` 有三个变体，其中 `TimedOut{reason}`、`PartialFailure{pending, reason}` 说明关闭有期限和部分完成，但全文没有任何地方写这个期限由谁给出（调用方？`ClientConfig`？运行组件自定？`close()` 不收 `Timeout`，配置里也没有对应字段）、期限内做什么、超期后升级成什么、`PartialFailure.pending` 列出的是哪些项。以调用方身份追问时间：“`client.close()` 返回 `TimedOut` 后入口处于什么状态、在途工作还会不会继续、要不要再关一次？”在契约和设计里都找不到答案。恢复同理：`resume_conversation` 被接受与完成是否同一时刻、是否可能长时间等待、超时从哪里观察，都没有写。DQ7 的“优雅停止与超时”一段只针对 `cancel(grace)`。

### B25 同类操作的期限参数不一致且未写理由，自检记录与契约骨架相反（R22）

- 引用原文：`design.md:793`“并排比对同类操作：`wait`/`cancel`/`close` 都带 `Timeout`”；`contract.rs:1039`“`pub fn close(&self) -> CloseOutcome`”（无参数）；`contract.rs:1073`“`pub fn wait(&self, submission: &Submission, timeout: Timeout) -> WaitOutcome`”；`contract.rs:1095`“`pub fn cancel(&self, grace: Timeout) -> Result<CancelOutcome, SdkError>`”。
- 违反的标准：R22“同类操作（带期限的、返回回执的、可重复调用的）参数和返回形式一致，不一致的地方写明理由”。
- 为何阻断：`wait` 与 `cancel` 由调用方给期限，`close` 返回 `TimedOut` 却不收期限，三者的期限来源没有统一也没有写理由；设计自检还断言三者“都带 `Timeout`”，与 `contract.rs` 的实际签名相反。这是对契约事实的错误陈述，按此自检无法发现 B24。审查时以调用方身份只看签名：`close()` 看不出期限从哪来、是否阻塞；`cancel(grace)` 与 `wait(timeout)` 的期限一个叫 `grace` 一个叫 `timeout` 尚可区分（优雅停止期限与等待期限），但 `close` 无期限是需要写明理由的不一致。

### B26 `on_item` 未写明在哪个线程上调用，`Client`/`Conversation` 的并发使用也没有约定（R20）

- 引用原文：`design.md:771`“`EventObserver::on_item` 同步执行，实现必须快速返回、不得阻塞，也不得重入同一 `Client` 或 `Conversation` 的方法”；`contract.rs:702-703`“SDK 在事件或信号送达时同步调用 `on_item`，同一订阅按事件序号顺序调用；调用发生在 SDK 的分发路径上，实现必须快速返回，不得阻塞，也不得在回调内重入同一 `Client` 或 `Conversation` 的方法”；`contract.rs:707`“`pub trait EventObserver: Send + 'static`”。
- 违反的标准：R20“契约调用边界另一侧代码的每一处，以及允许并发使用的每一处，写明在哪个线程上、按什么顺序调用，能否阻塞和重入，处理得慢或失败时对方能看到什么，同步与异步的边界在哪里”。
- 为何阻断：“SDK 的分发路径”不是线程。以观察者实现者身份追问：“`on_item` 在哪个线程上跑？我提交时手里拿着一把调用方自己的锁，回调里要不要锁同一把？”契约没有答案；最简实现给出了一个会死锁的答案：`minimal.rs:501` 的 `submit` 持有 `core.state` 互斥锁，`minimal.rs:574` 在锁内调用 `deliver_item`，`minimal.rs:294-305` 直接调用 `sub.observer.on_item(item)`，即 `on_item` 在提交线程上、持有 SDK 内部锁时同步执行；从运行组件 sink 进入的 `deliver_raw` 则在调用 sink 的线程上执行。调用方若在 `submit` 期间持有自己的锁并在 `on_item` 中取同一把锁，会死锁，而契约只禁止“重入同一 `Client` 或 `Conversation` 的方法”，没有提示这一后果。同时，`Client` 与 `Conversation` 都是 `Clone` 且内部用互斥锁，契约既没有声明可以从多个线程并发调用，也没有声明不可以；R20 要求的“允许并发使用的每一处”没有约定。

### B27 空闲时 `Delivery::AfterCurrent` 的处置，契约注释、桩实现与探针三者不一致（R17、R22）

- 引用原文：`contract.rs:383-386`“生效语义由运行组件决定并报告在 `Disposition` 中，常见换算：- 空闲时：通常按普通提交执行（`EffectiveDelivery::Normal`）”；`contract.rs:394`“`AfterCurrent` 运行中补充输入：等当前工作结束后再执行”；`stubs.rs:542-548`“`if st.queue_next || delivery == Delivery::AfterCurrent { … return Disposition::Waiting; }`”，其后的 `EffectiveDelivery::Normal` 分支把 `AfterCurrent` 也映射为 `Normal`，但对 `AfterCurrent` 永远走不到；`probes.rs:175-179` `probe_submit_while_idle_with_queue_delivery_still_works` 在空闲时提交 `Delivery::AfterCurrent` 并断言 `Disposition::Waiting`；`design.md:279`“`AfterCurrent`/`Waiting` 中的‘当前工作’指提交时该会话中尚未结束的工作”；`minimal.rs:552-555` 空闲时原样转交 `AfterCurrent`。
- 违反的标准：R17“每个可选语义（枚举变体、选项、策略、默认值）写明选择后的可观察后果……不支持时怎样报告”；R22“契约骨架、用例、图和正文用同一套名称”及“全文检索旧名称”。
- 为何阻断：调用方在空闲时选 `AfterCurrent`，按契约注释“通常按普通提交执行（`EffectiveDelivery::Normal`）”，按探针则得到 `Waiting`；设计正文没有写这个分支，SDK 也不换算而是原样转交运行组件。以调用方身份追问后果：“空闲时选 `AfterCurrent`，我的 `Submission.disposition` 是 `Started{Normal}` 还是 `Waiting`？如果是 `Waiting`，我在等什么？”答案在产物里互相矛盾。这个探针函数名仍是改名前的 `queue_delivery`，断言也是旧“队列”语义下的 `Waiting`，属于改名后用例未同步的残留（R22 的典型表现“改名之后用例或图里还留着旧名称”），且它不是无害的命名问题：它固化的行为与契约注释冲突。R17 还要求写明 `AfterCurrent` 空闲分支的后果，设计缺失。

### B28 `contract-verification/AGENT-006-sdk/README.md` 的探针用例数与实跑、设计正文、契约评审记录不一致

- 引用原文：`README.md:19`“`tests/probes.rs` | 探针用例 15 个，记录重复、迟到与失效操作的处置”；`README.md:41`“场景用例 84 个、探针用例 15 个、调用方代码 2 个文件……已全部通过”；`design.md:822`“`tests/probes.rs` 16 个”；`contract-review.md`“探针 16 个”。
- 违反的标准：`docs/WORKFLOW.md` 审查规则“产物引用了用例结果或变异检查结果时，按产物登记的命令重新运行并比对。结果与记录不一致是阻断项”；第三轮 B14 同一类型先例。
- 为何阻断：重新运行 `cargo test -p agent006-sdk-contract --locked`，`tests/probes.rs` 实际 16 个测试全部通过（见“可执行证据”）。README 两处写 15 个，与实跑、设计正文、契约评审记录都不一致；契约验证目录的当前状态记录已过期。

## 建议项

- S42：`design.md:3` 导语“理由与来源对照在 DQ6、DQ3、DQ7”未列 DQ5，而观察者 trait 与交付语义的主要决策在 DQ5 与 DQ3。**属实**，建议改为“DQ5、DQ3、DQ7”。
- S43：`design.md:723` 写“`terminate` 状态事件”，公开契约的 `EventKind` 没有 `terminate`，对应的是 `StateChanged`（`ConversationState::Terminated`）。**属实**，属措辞残留。
- S44：`design.md:922` 引用探针名 `probe_wait_after_terminated_session_returns_settled_outcome_not_error`，实际函数名是 `probe_wait_after_terminated_conversation_returns_settled_outcome_not_error`（`probes.rs:188`）。**属实**，改名后设计正文残留旧名 `session`。
- S45：S39、S41 部分处理。`design-overview.excalidraw.md` 的 Drawing 与 Text Elements 已逐条一致（77 条文本全部对上，无旧名），但 `design-overview.svg` 仍是旧导出：仍有“关联、换算”“SDK 负责公开序号、分发、过滤”“respond(request, reply)”等 Drawing 没有的文本。**属实**，建议从 Drawing 重新导出 SVG。
- S46：S40 维持。`design-system.excalidraw.md:47-48` 与 `design-system.excalidraw.svg` 仍写 `open(id, sink)`、`resume(id, sink)`，正文 `design.md:611`、`:617` 与 `contract.rs:924-934` 参数名是 `conversation`。**属实**，建议系统总体图同步。
- S47：S29、S30 维持。`contract-review.md` 仍只有七轮汇总加两段说明，没有逐轮原文；形态替身仍用 `for _form in 0..2`（`caller_roles.rs:1101`、`:1114`、`:1146`、`:1514`，`use_cases_n.rs:48`、`:97`），未标注两种形态。**属实**，未处理。
- S48：DQ5 来源对照写“其它来源无对应”，`rust-std` 的 `trait-design.md` 只在拒绝理由中引用（`async fn` 非 dyn 兼容、标准库无执行器），未列入来源对照条目。**属实**，建议在 DQ5 来源对照中列出，便于 R5 核对。

## 可执行证据

1. `cargo test -p agent006-sdk-contract --locked`（在 `contract-verification/AGENT-006-sdk/` 下重新运行）：全部通过。测试函数数：lib 0，`caller_e2e` 1，`caller_roles` 6，`probes` 16，`use_cases_f01_f05` 40，`use_cases_f06_f10` 31，`use_cases_n` 13（场景用例合计 84）。与 `design.md:814`、`:818`、`:822` 及 `contract-review.md` 记录一致；与 `README.md:19`、`:41` 的“探针用例 15 个”不一致（B28）。
2. `./target/debug/research-workflow check --topic AGENT-006-SDK-REQUIREMENTS`（在仓库根目录重新运行）：`"result":"ok"`，`"diagnostics":[]`，revision 56，`design.md` sha256 `e6b63ce8573c15324048427b33c4b22f5bdb226bd3c3f3ad44226d235c67cdc8`，`requirements.md` sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`（与第八轮记录相同，R1 未改动基线）。
3. `./mutation-check.sh`：**未复现**。自动模式分类器以该脚本会临时改写 `src/minimal.rs` 为由拒绝执行，按审查规则未换用其他方式绕过。静态核对：脚本含 42 个 `run_mutation` 调用，与 `design.md:814`、`:826` 和 `contract-review.md` 的“42 项”一致；“全部为有效变异且被用例发现”未独立核实。
4. 文本与图核对（只读脚本）：`design-overview.excalidraw.md` 的 `compressed-json` 解出 130 个元素、77 条文本，与 `## Text Elements` 完全一致，无旧名（RuntimePort、Session、interrupt、Queue、steer）；与 `design-overview.svg` 的差异见 S45。`design-system.excalidraw.svg` 无旧名，参数名差异见 S46。
5. 场景覆盖核对（只读脚本）：69 个判定场景编号均出现在 `caller_roles.rs` 的 `app_caller_uses_sdk` 中，且各有独立场景测试；`design.md` 引用的探针名与 `probes.rs` 实际函数名比对，仅 `probe_wait_after_terminated_session_...` 一处不符（S44）。

阻断项总数：5（B24—B28）
建议项总数：7 新增（S42—S48），另有前轮维持 3 项（S29、S30、S40）
