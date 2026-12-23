# 契约评审记录

> 评审对象：`contract-verification/AGENT-005-runtime/` 的契约骨架、使用方代码与用例；rubric 为 `docs/rubrics/design-contract.md`（R8、R9、R15—R23）。评审者只读取冻结产物与 rubric，未读取作者对话或推理。

## 阻断项

### B1（R8）`Timeout` 是没有使用方、没有需求对应的公开类型

- 引用原文：`contract.rs:97-104` 定义 `pub struct Timeout(pub std::time::Duration)` 与 `impl Timeout { pub fn from_millis(ms: u64) -> Self }`；`design.md:347` 写“不提供其他配置项（宽限时长与超时不在契约中固定，见 DQ7、DQ6）”，`design.md:395` 写“Runtime 不内置时钟”。
- 反例：在 `contract-verification/AGENT-005-runtime/` 全部源码中检索 `Timeout`，只有 `contract.rs:98` 与 `contract.rs:100` 两处定义；`RuntimeConfig`、`Command`、所有操作签名、所有端口方法都没有以 `Timeout` 为参数或返回值，`tests/` 中零引用。逐项追问“删掉会违反哪条需求”：没有任何需求、约束或判定场景依赖它；删除后 36 个场景用例与 9 个探针用例的代码与断言不变。
- 证据位置：`src/contract.rs:97-104`、`docs/topics/AGENT-005-RUNTIME-REQUIREMENTS/design.md:347,395`。
- 违反标准：R8“每个公开类型、变体、配置项和扩展点都对应到需求或约束，没有为未确认的未来需求预留”。这是为“以后可能要可配置超时”（`design.md:470` 后续待办）预留的类型。

### B2（R9、R23）契约骨架没有 `Runtime` 对象及其操作，使用方代码实际依赖最简实现

- 引用原文：`caller_roles.rs:6` 为 `use agent005_runtime_contract::minimal::Runtime;`；`design.md:19` 写“七个角色的使用方代码按契约骨架原样放在 …，编译运行通过”；`design.md:303-305` 的“对外能力”列出 `Runtime::create`、`send`、`run`、`run_for_input`、`input_origin`、`session`、`snapshot`、`reopen`、`close`、`subscribe`、`unsubscribe`、`replay`、`pending_interactions`、`interaction`、`respond`、`time_out`、`telemetry`。
- 反例：`src/contract.rs` 中检索不到 `struct Runtime`、`impl Runtime` 或上述任何方法签名（`rg -n "struct Runtime|impl Runtime" src/contract.rs` 无输出；`rg` 方法名只命中 `RuntimeConfig`、`RuntimeSnapshot`、`RuntimePorts`）。使用方代码中的 `h.runtime.capabilities()`、`send`、`run`、`session`、`snapshot`、`replay`、`subscribe`、`reopen`、`close`、`pending_interactions`、`respond`、`time_out`、`interaction`、`input_origin`、`run_for_input`、`telemetry`、`unsubscribe` 全部来自 `src/minimal.rs`（最简实现，`design.md:419,423` 明确不迁入目标 Crate）。把 `minimal.rs` 遮住后，契约走查表中的 11 行 `Runtime::*` 操作在契约骨架里没有对应签名，调用方无从知道参数、返回类型与完成点。
- 证据位置：`src/contract.rs`（全文无 `Runtime`）、`tests/caller_roles.rs:6`、`design.md:19,303-305,355-367`。
- 违反标准：R9“对外契约……足以指导实现”、R23“每步调用的对象都已创建、方法存在，参数与返回值类型相符”；这里的方法存在性只由最简实现提供，不属于契约骨架。

### B3（R15、R22）交互请求撤回在回复结果与请求状态里是两种表示，且“Settled”一词同时指结算与撤回

- 引用原文：`contract.rs:314-325` `Settlement { Approval, Input, Cancelled }` 注释为“一次结算的结果”；`contract.rs:327-334` `InteractionStatus { Pending, Settled(Settlement), Cancelled, TimedOutPending }`；`contract.rs:364-368` `ReplyOutcome::Settled(Settlement)`；`use_cases.rs:800-807` `respond(view.id, Reply::Cancel)` 返回 `ReplyOutcome::Settled(Settlement::Cancelled)`，随后 `interaction(view.id).status == InteractionStatus::Cancelled`；`design.md:326` 写“`Settled` 与 `Cancelled` 不可再改”。
- 反例：同一个结局（调用方用 `Reply::Cancel` 撤回请求）在回复返回值里是 `Settled(Settlement::Cancelled)`，在请求视图里是 `Cancelled`，既不是 `Settled(Settlement::Cancelled)` 也不是 `Settled` 的其他值。按 `ReplyOutcome::Settled` 分支的调用方会认为请求已结算，但 `InteractionStatus` 把 `Cancelled` 与 `Settled` 并列、`design.md:326` 也把两者分开写，后续回复得到 `ReplyRejection::Cancelled` 而不是 `AlreadySettled`。调用方必须为同一结局写两套匹配；把 `Cancelled` 装进名为“结算”的 `Settlement`，与 `Reply::Cancel`（撤回）的处置不同却共用 `Settled` 一词。
- 证据位置：`src/contract.rs:314-334,364-368`、`tests/use_cases.rs:800-807`、`design.md:326`。
- 违反标准：R15“一词一义……处置不同的两件事不共用一个词”、R22“同一概念在返回值、事件和历史里用同一名称和同一表示”。

### B4（R15、R17）`Command::Start` 与 `Command::Continue` 字段相同、后果相同，没有可区分的语义

- 引用原文：`contract.rs:120-131`：`Start { session, writer, text }` 注释“在会话上启动一次运行；会话空闲时创建运行，有活动运行时按同会话协调处置”；`Continue { session, writer, text }` 注释“在会话上继续一次运行；协调规则与 `Start` 相同”。`design.md:332` 流程 2 对两者合并描述：“提交启动或继续：检查关闭状态、容量与并行限制、写者；会话空闲则创建运行……会话有活动运行或在清理中则排队并发出 `InputQueued`，返回 `Queued`”。
- 反例：只看签名与注释，两者字段逐一相同、行为说明相同；`use_cases.rs:181-194`（F02-S1）用 `Continue` 在活动会话上得到 `Queued`，`use_cases.rs:24-40`（F01-S1）用 `Start` 在空闲会话上得到 `Started`，没有用例让 `Start` 与 `Continue` 在同一状态下产生不同结果；设计正文也没有任何一句说明何时应选 `Continue` 而不是 `Start`。调用方无法从契约判断“选了 Continue 而不是 Start”会发生什么不同，或两者是否应合并为一个变体。
- 证据位置：`src/contract.rs:120-131`、`tests/use_cases.rs:24-40,181-194`、`design.md:332`。
- 违反标准：R17“每个可选语义（枚举变体……）写明选择后的可观察后果”、R15“处置相同的不拆成两个词”。

### B5（R15、R16）`Rejection::NotRunning` 用在调用方看到 `RunState::Running` 的运行上

- 引用原文：`contract.rs:180-181` “`NotRunning`：引用的运行当前不在活动状态（已终态或已在取消中）”；`use_cases.rs:447-458` 中断被接受后断言 `h.runtime.run(run).unwrap().state == RunState::Running`；`probes.rs:11-18` 对同一运行第二次 `Interrupt` 断言 `second.rejection().is_some()`。
- 反例：第一次 `Interrupt` 被接受后，`RunView.state` 仍是 `Running`（`use_cases.rs:458`），会话仍在活动运行；第二次 `Interrupt` 按契约文档返回 `NotRunning`。调用方看到运行状态是 `Running`，却被拒绝理由是“NotRunning”。同一组状态字（Running / NotRunning）在契约里指相反的事实；调用方无法只按名称判断拒绝含义，必须知道“已在取消中”这一内部阶段。
- 证据位置：`src/contract.rs:180-181`、`tests/use_cases.rs:458,472-478`、`tests/probes.rs:11-18`、`design.md:375`。
- 违反标准：R16“名称说调用方的事”、R15“一词一义”。

### B6（R20、R23）观察者重入：契约禁止、探针用例与设计决策都要求可以重入

- 引用原文：`contract.rs:11-12` 端口调用约定：“`LiveObserver::on_item` 在触发达达的线程上同步调用；同一订阅按到达顺序串行调用，**观察者不得重入 Runtime**，耗时处理应转到观察者自己的队列。”`probes.rs:177-210` 的 `Peek::on_item` 在回调内调用 `self.runtime.snapshot()` 并断言看到 `RuntimeState::Closing`；`design.md:281` DQ13 写“观察者回调不在锁上，**可以重入 Runtime**”，`design.md:408` 把该探针列为“验证并发与重入约定”的证据，`design.md:394` 又写成“不得在 `on_item` 中执行耗时操作或重入 Runtime 的耗时操作”。
- 反例：同一件事在契约头部是绝对禁止，在探针用例与 DQ13 是允许并作为一致性验证。观察者按契约头部写的代码不会重入，按探针写的代码会重入；设计正文两种说法并存。契约没有给出“重入哪些调用安全、重入到什么深度、回调中看到的状态是哪个时点”的约定，只留下互相矛盾的三句话。
- 证据位置：`src/contract.rs:11-12`、`tests/probes.rs:177-210`、`design.md:281,394,408`。
- 违反标准：R20“契约调用边界另一侧代码的每一处……写明在哪个线程上、按什么顺序调用，能否阻塞和重入”、R23“注释和变量名说的事与代码一致”。

### B7（R20、R23）端口回调的重入范围只写了 `JobControl`，用例却在 `RunWorker::signal` 里回调 `Runtime::send`

- 引用原文：`contract.rs:7-8` “端口实现可以同步回调 `JobControl` 方法，也可以从任意线程回调”；`use_cases.rs:525-543`（F04-S4）在 `set_signal_hook` 里由 `RunWorker::signal` 同步调用 `runtime.send(Command::Start { … })`，并断言得到 `Rejection::RuntimeClosing`。
- 反例：契约头部只允许端口同步回调 `JobControl`，未说明端口实现（`RunWorker::signal`、`CapabilityProvider::released`、`DurableStore::record`、`TelemetrySink::export`）能否在回调中调用 `Runtime` 的命令与查询方法。用例 F04-S4 依赖 `RunWorker::signal` 重入 `Runtime::send` 并得到特定拒绝结果，这个约定在契约中找不到；换一个实现把 `signal` 放在内部锁上调用，该用例会死锁，而契约没有禁止这种写法。
- 证据位置：`src/contract.rs:6-14`、`tests/use_cases.rs:525-543`。
- 违反标准：R20“契约调用边界另一侧代码的每一处……写明……能否阻塞和重入”、R23“每步调用的对象都已创建、方法存在，参数与返回值类型相符”。

### B8（R20）`DurableStore::record` 失败时没有任何可见结果，契约也未说明

- 引用原文：`contract.rs:550` `fn record(&self, record: &DurableRecord);` 返回 `()`；`contract.rs:551` `fn close(&self) -> Result<(), String>;`；`contract.rs:606-608` `TelemetrySink::export(&self, item: &TelemetryItem) -> ExportOutcome`。
- 反例：持久存储方实现 `record` 时磁盘写失败无法通过返回值告知 Runtime，契约也没有写“记录失败时调用方/观察方能看到什么”或“持久事件是否保证落盘”。对照同一契约里 `close` 用 `Result<(), String>` 报告失败、`TelemetrySink` 用 `ExportOutcome::Lost` 并在观察面留下 `MeasurementGap`，权威事件写入却没有任何失败通道。F03-S1 要求前端从持久事件看到命令与运行，但 `record` 失败时调用方与观察方看不到任何差异。
- 证据位置：`src/contract.rs:550-551,606-608`、`tests/use_cases.rs:302-331`。
- 违反标准：R20“处理得慢或失败时对方能看到什么”。

### B9（R18）宽限与超时期限“由调用方或外部计时源触发”，契约里没有对应的操作

- 引用原文：`contract.rs:14` “契约不提供系统时钟：宽限与超时期限由调用方或外部计时源触发，超时不自动结算”；`design.md:395` “宽限到期由运行组件或真实实现计时器触发 `ForceStop`”；`use_cases.rs:447-457` 一次 `Command::Interrupt` 在调用内依次发出 `Graceful`、`ForceStop`、`Cleanup` 三个信号；`use_cases.rs:541-545` `close()` 同步返回 `CleanupOutcome::TimedOut`；`probes.rs:116-121` 第二次 `close()` 返回同一报告。
- 反例：契约没有任何操作让调用方或外部计时源给出期限或触发宽限到期：`Command::Interrupt` 一次就发完全部三个信号，没有 `force_stop` 或带期限的取消/关闭方法（`Timeout` 类型未被任何签名使用，见 B1）。`close()` 的 `TimedOut` 不是任何期限到期后的结果，而是调用瞬间检查“清理是否已完成”，且报告从此固定，清理之后完成也看不到 `Complete`。追问“期限由谁给出、期限内怎样收尾、超期后升级成什么”：取消没有期限也无升级操作；关闭的 `TimedOut` 没有期限，也没有“超期后”的观察方式。
- 证据位置：`src/contract.rs:14,142-143,571-574`、`tests/use_cases.rs:447-457,541-545`、`tests/probes.rs:116-121`、`design.md:197,395`。
- 违反标准：R18“可能长时间进行的操作（等待、取消、关闭、恢复）写明期限由谁给出、期限内怎样收尾、超期后升级成什么、每种结局对应哪个终态”。

### B10（R17）选择 `Command::Close` 后，排队输入与待答交互请求的结局没有写明

- 引用原文：`design.md:339` 流程 9：“关闭：进入 `Closing`、发出 `RuntimeClosing`、向活动运行发三个信号、调用存储方 `close`、通知提供方释放、进入 `Closed` 并发出 `RuntimeClosed`”；`design.md:343` 不变量只列“已关闭运行时不再接受命令”；`use_cases.rs:525-584`（F04-S4、F04-S5）关闭前只有活动运行，没有排队输入或待答交互请求。
- 反例：关闭时已有排队输入（`SessionView.queued` 非空）或 `InteractionStatus::Pending` 的交互请求，契约与设计都没有说明它们会被取消、保留、丢弃，还是产生 `InputWithdrawn`/`InteractionSettled` 事件；也没有用例覆盖。追问后果“已有的工作、事件、结果归属、取消范围各会怎样”在此没有答案，调用方无法判断关闭后是否还能 `respond`、`run_for_input` 是否还能返回。
- 证据位置：`src/contract.rs:142-143,261-263,328-334`、`design.md:339,343`、`tests/use_cases.rs:525-584`。
- 违反标准：R17“每个可选语义（枚举变体、选项、策略、默认值）写明选择后的可观察后果……与在途工作是等待、并入、并行还是取代；事件、顺序、结果归属、历史和取消范围各受什么影响”。

### B11（R9、R22）`InteractionDraftKind` 与 `InteractionKind` 是同一概念的两份相同定义

- 引用原文：`contract.rs:302-305` `InteractionKind { Approval { tool_call }, SupplementalInput { wait_point } }`；`contract.rs:584-587` `InteractionDraftKind { Approval { tool_call }, SupplementalInput { wait_point } }`；`contract.rs:578-581` `InteractionDraft { kind: InteractionDraftKind, origin: InteractionOrigin }`。
- 反例：两个枚举变体与字段逐字相同，没有注释说明为何分开。运行组件构造请求时必须用 `InteractionDraftKind::Approval { tool_call }`（`caller_roles.rs:160-168`），读取结果时匹配 `InteractionKind::Approval { tool_call }`（`caller_roles.rs:94-100`），同一事实在边界两侧用两个类型名、两套匹配分支；`design.md` 的领域模型表（`design.md:295`）只列 `InteractionView`，没有给 `InteractionDraftKind` 任何存在理由。换成直接复用 `InteractionKind` 不会违反任何需求。
- 证据位置：`src/contract.rs:302-305,578-587`、`tests/caller_roles.rs:94-107,160-168`、`design.md:295`。
- 违反标准：R9“每个对象的存在理由……成立，名称与对象相符”、R22“同一概念……用同一名称和同一表示”。

## 建议项

- S1（R22）：`design.md:9` 写“36 个判定场景”，`design.md:421` 写“场景用例：36 个”，但 `use_cases.rs` 实际有 37 个 `#[test]`（`cargo test` 输出 37 passed），场景编号 F01-S1—F08-S3 共 37 个，数量与正文不一致。
- S2（R16）：`Rejection::CapacityFull` 在 `capacity: None`、仅 `allow_parallel_sessions: false` 时返回（`use_cases.rs:272-282`）。调用方没有设置容量上限却看到“容量已满”，名称与调用方看到的配置不符；文档注释虽补了“或实现不允许跨会话并行”，名称本身仍误导。
- S3（R16）：`Job` 与 `JobControl` 使用调度术语“作业/控制”，而 `design.md:292` 对 `RunView` 明确写“按‘一次运行’命名，不称任务或作业”；运行组件端口上的同一对象改用 `Job`，命名依据未在领域模型表里说明。
- S4（R17）：`WorkerSignal::{Graceful, ForceStop, Cleanup}` 三个变体没有逐项写明运行组件收到后应做什么、忽略会怎样、哪个信号对应可观察的状态；只在 `design.md:189` 概述“宽限、强制停止与清理”。
- S5（R19）：`DurableStore` 把读取（`load_session`）、恢复所有权（`claim_execution`）、追加（`record`）与生命周期（`close`）放在一个必须全部实现的方法集合里；只有一个调用方（Runtime）与一个实现者，暂不构成阻断，但与本 rubric R19 所列典型表现相近，可考虑按用途拆分或写明为何不拆。
- S6（R9、R17）：`RunView.command` 注释为“触发这次运行的命令”，但排队输入转成的后续运行由哪个 `CommandId` 触发（原 `Continue` 命令还是新分配的命令）在契约与设计里没有写明，`use_cases.rs:227-233` 也只断言 `view.input`。
- S7（R23）：`probes.rs:11-27` `probe_repeated_interrupt_on_same_run` 只断言 `second.rejection().is_some()`，没有固定具体拒绝变体，无法区分 `NotRunning` 与其他拒绝，也未覆盖 B5 指出的名称冲突。

## 可执行证据

- 命令：`cargo test -p agent005-runtime-contract --locked`（在仓库根目录运行）
- 结果：`caller_roles` 1 passed；`probes` 9 passed；`use_cases` 37 passed；doc-tests 0。全部通过，与 `design.md:421-422` 的“全部通过”一致。
- 未运行 `mutation-check.sh`（评审要求不运行）；`design.md:423` 的“20 项变异全部被发现”未复现。
- 结论：**不通过**。阻断项 11 项，建议项 7 项。

## 第二轮评审

> 评审输入同上（契约骨架、端口桩、使用方代码、场景用例、探针用例、`requirements.md`、`design.md`），并逐项核对第一轮记录。只读检查，未修改产物，未运行 `mutation-check.sh`。

### 结论

**不通过**。第一轮阻断项 B1—B11 均已关闭；建议项 S3 仅在注释上残留旧名称，其余建议项已关闭。发现新的阻断项 5 项（R2-B1—R2-B5）、建议项 7 项（R2-S1—R2-S7）。

### 第一轮各项核对

| 编号 | 状态 | 依据 |
| --- | --- | --- |
| B1 | 已关闭 | `contract.rs` 中已无 `Timeout` 类型；`RuntimeConfig` 只有 `allow_parallel_sessions` 与 `capacity`（`contract.rs:104-109`）；全文检索 `Timeout` 无命中（`design.md:402` 自检说明一致）。 |
| B2 | 已关闭 | `contract.rs:529-561` 定义 `pub trait Runtime` 及 17 个操作；`caller_roles.rs:5-7` 只依赖 `contract::*`、`stubs::*`、`common::*`，`Harness.runtime` 为 `Arc<dyn Runtime>`（`tests/common/mod.rs:12`）；`minimal` 只在装配层 `common/mod.rs:5` 出现，不在使用方代码与用例断言中。 |
| B3 | 已关闭 | `Settlement` 已删除，统一为 `InteractionOutcome { Approval, Input, Cancelled }`（`contract.rs:331-340`）；`InteractionStatus::Closed(InteractionOutcome)`（`contract.rs:343-349`）、`ReplyOutcome::Closed(InteractionOutcome)`（`contract.rs:382-386`）、`EventKind::InteractionClosed { outcome }` 共用同一表示；`use_cases.rs:847-857` 撤回后状态与迟到回复一致为 `Cancelled`。 |
| B4 | 已关闭 | `Command::Continue` 注释写明与 `Start` 的差别：会话在本 Runtime 内从未有过运行返回 `Rejection::NoPreviousRun`（`contract.rs:122-128,175-176`）；`probes.rs:128-147` 验证无历史会话被拒、有运行后与 `Start` 处置相同。 |
| B5 | 已关闭 | `Rejection::NotRunning` 已删除；新增 `RunState::Cancelling`（`contract.rs:239-245`）与 `Rejection::{UnknownRun, RunEnded, AlreadyStopping}`（`contract.rs:179-184`）；`probes.rs:10-30` 固定断言第二次中断得到 `AlreadyStopping`，`use_cases.rs:447-458` 断言中断被接受后状态为 `Cancelling`。 |
| B6 | 已关闭 | `contract.rs:11-15` 改为允许观察者读状态或提交命令，写明嵌套送达、不按事件序号保证跨线程顺序、不得持自身非重入锁；`design.md:281,394,409` 与之一致；`probes.rs:165-208,265-297` 分别验证嵌套送达与回调中读取状态。 |
| B7 | 已关闭 | `contract.rs:7-9` 写明端口可同步调用 Runtime 的查询与命令方法、也可调用 `RunReporter`，并禁止实现持自身锁时回调；`use_cases.rs:525-563` 的 `RunWorker::signal` 回调 `Runtime::send` 在契约中找到依据；`stubs.rs:63-69` 回调前已释放自身锁。 |
| B8 | 已关闭 | `RecordSink::record` 返回 `RecordOutcome { Stored, Failed }`（`contract.rs:617-627`），失败事件的序号记入 `RuntimeSnapshot.undurable`（`contract.rs:284-287`）；`probes.rs:149-162` 验证失败时事件仍在 `replay` 且进入 `undurable`。 |
| B9 | 已关闭 | `contract.rs:16-19` 写明取消宽限期由实现决定（可为 0）、到期后发 `ForceStop` 与 `Cleanup`、等待点超时由外部计时源调用 `time_out` 且不自动结算；`close` 注释写明不等待在途运行、`TimedOut` 是返回时状态、再次调用重新评估（`contract.rs:556-560`）；`design.md:197,407` 与 `PersistenceClose::InProgress` 说明一致。 |
| B10 | 已关闭 | `close` 注释（`contract.rs:556-558`）与 `RuntimeState::Closing`（`contract.rs:275`）写明待答交互请求以 `Cancelled` 结束、排队输入丢弃；新增 `EventKind::InputDiscarded`（`contract.rs:418-421`）；`use_cases.rs:541-580` 覆盖关闭前排队输入与待答审批请求，并断言 `InputDiscarded`、`InteractionClosed` 与迟到回复 `Cancelled`。 |
| B11 | 已关闭 | `InteractionDraftKind` 已删除；`InteractionProposal.kind` 直接使用 `InteractionKind`（`contract.rs:665-670`）；`caller_roles.rs:166-174` 与 `use_cases.rs:99-116` 两侧使用同一类型。 |
| S1 | 已关闭 | `design.md:9,422` 写 37 个场景，`use_cases.rs` 实测 37 个 `#[test]`；`design.md:423` 写 12 个探针，`probes.rs` 实测 12 个。 |
| S2 | 已关闭 | `CapacityFull` 只在配置了 `capacity` 且达到上限时返回（`minimal.rs:723-728`）；`ParallelNotAllowed` 单独表示不允许跨会话并行（`minimal.rs:729-731`）；`use_cases.rs:255-283` 在 `capacity: None` 下断言 `ParallelNotAllowed`。 |
| S3 | 未完全关闭 | 契约与设计已改为 `RunWorker`、`RunAssignment`、`RunReporter`，但 `tests/caller_roles.rs:159` 的文档注释仍写“收到作业与宽限……经 `JobControl` 报告”，`JobControl` 已不存在，且与 `design.md:292`“不称任务或作业”冲突（见 R2-S1）。 |
| S4 | 已关闭 | `WorkerSignal` 三个变体各自写明收到后的动作与对应报告（`contract.rs:640-649`）。 |
| S5 | 已关闭 | `DurableStore` 拆为 `SessionHistoryStore`、`ExecutionClaimer`、`RecordSink`、`StoreCloser` 四个单一职责 trait，`DurableStore` 只通过 supertrait 汇总、不新增方法（`contract.rs:607-638`）；`design.md:408` 写明对照 Rust 标准库 `Read`/`Write` 做法。 |
| S6 | 已关闭 | `RunView.command` 注释写明排队输入转为运行时使用原排队命令的标识（`contract.rs:252-253`）；`RunAssignment` 同样携带 `command`（`contract.rs:651-658`）。（由交互回复触发运行的情况见 R2-B1。） |
| S7 | 已关闭 | `probes.rs:21` 固定断言 `second.rejection() == Some(&Rejection::AlreadyStopping)`。 |

### 新阻断项

#### R2-B1（R17、R22、R9）运行已结束时回复补充输入：契约未写明后果，且该路径产生的运行没有触发命令，`RunView.command` 被填成不存在的 `CommandId(0)`

- 位置：`contract.rs:331-340`（`InteractionOutcome::Input` 注释）、`contract.rs:361-368`（`Reply`）、`contract.rs:252-253`（`RunView.command`）、`contract.rs:651-658`（`RunAssignment.command`）、`tests/probes.rs:210-235`、`minimal.rs:854,878-883`、`design.md:292,337`。
- 问题：
  1. 契约对 `respond(id, Reply::Input)` 只写“补充输入回复结算：成为后续执行可处理的输入，并关联回原等待点”（`contract.rs:336-337`）。所属运行已终态时，回复是否仍有效、是否排队、是否产生新运行、是否发出 `InputAccepted` 还是 `InputQueued`，契约骨架里都没有写。`probes.rs:210-235` 依赖的行为（运行结束后回复仍有效，排到下一轮并创建新运行）只能从 `design.md:337`“运行仍在运行则发出 `InputAccepted`，否则排队”推出，契约骨架本身没有这一分支；实现者按契约把“运行结束后的回复”判为不生效也不会与契约文字冲突。
  2. 该路径创建的新运行没有触发命令：`minimal.rs:854` 用 `next.command.unwrap_or(CommandId(0))` 写入 `RunRecord.command`，`RunAssignment.command` 同样得到 `CommandId(0)`（`minimal.rs:878-883`）。计数器从 1 开始（`minimal.rs:95`），`CommandId(0)` 从未由任何回执分配过。契约 `RunView.command` 却声明为“启动这次运行的命令”（非 `Option`），`RunAssignment` 写“原命令”，与 `RuntimeEvent.command: Option<CommandId>` 对同一事实的表示不一致：事件里是 `None`（`minimal.rs:872`），运行视图里是伪造的 `CommandId(0)`。
- 对应 rubric：R17“每个可选语义……写明选择后的可观察后果：作用在哪个对象上，会不会产生新对象”；R22“同一概念在返回值、事件和历史里用同一名称和同一表示”；R9“领域模型、对外契约、类型与状态……相互一致，足以指导实现”。
- 复现：`cargo test -p agent005-runtime-contract --locked --test probes probe_supplemental_reply_after_run_ended_is_queued` 通过；在该探针中 `h.runtime.run(next).unwrap().command` 为 `CommandId(0)`，`replay` 中该 `RunStarted.command` 为 `None`，且整个用例期间没有任何 `CommandReceipt.command == CommandId(0)`。检索 `contract.rs` 全文无“运行已结束”“否则排队”等对该分支的说明。

#### R2-B2（R15、R17、R18）`Command::Close` 与 `Runtime::close()` 是两条重叠的关闭路径，完成点与报告归属未定义

- 位置：`contract.rs:139-140`（`Command::Close`）、`contract.rs:155-157`（`Disposition::Closing`）、`contract.rs:556-560`（`Runtime::close`）、`tests/caller_roles.rs:203-207`、`minimal.rs:433-456`、`design.md:303,339`。
- 问题：契约同时提供 `send(Command::Close)`（注释只有“关闭 Runtime”，返回 `Disposition::Closing`）与 `Runtime::close()`（注释写“首次调用依次：进入 `Closing`……关闭持久化……之后再次调用不重复上述步骤，只重新评估 `resources`，`persistence` 保持首次关闭的结果”）。契约没有写清：
  1. `send(Command::Close)` 是否执行 `close()` 列出的关闭步骤，还是只登记关闭请求；`close()` 的“首次调用”与先前一次 `send(Command::Close)` 如何计算。
  2. 调用方经 `Command::Close` 关闭后从哪里得到 `CloseReport`；若不调用 `close()`，持久化失败原因（`PersistenceClose::Failed { reason }`）在任何返回值、事件或快照中都不可见，而 F04-S4 要求“关闭完成后看到资源清理与持久化关闭的结果”。
  3. 关闭中再次 `send(Command::Close)` 返回 `Accepted { Closing }`（`minimal.rs:439-455` 对 `Closing` 状态不拒绝），而其他命令在关闭中得到 `Rejection::RuntimeClosing`；这一差别契约只在 `RuntimeState::Closing` 写“不再接受命令（`Close` 除外）”，未说明重复关闭命令的结果。
  `caller_roles.rs:204-207` 的 `close_by_command` 只检查回执处置、从不调用 `close()`，正是上述缺口的直接体现。
- 对应 rubric：R15“同一个词只指一件事”；R17“每个可选语义……写明选择后的可观察后果”；R18“每个操作写明‘被接受’和‘已完成’是不是同一时刻，完成从哪里观察”。
- 复现：只读对照 `contract.rs:139-140,155-157,556-560`；`grep -n "Command::Close" docs/topics/AGENT-005-RUNTIME-REQUIREMENTS/design.md contract-verification/AGENT-005-runtime/src/contract.rs` 只命中 `contract.rs:139` 与 `design.md:303,358`，正文无两条路径关系的说明；`minimal.rs:447` 显示 `send(Close)` 内部调用 `self.close()`，但这一行为未写入契约。

#### R2-B3（R17、R15）`EventKind::CommandAccepted` 未写明由哪些命令产生；最简实现只在 `Interrupt` 接受时发出

- 位置：`contract.rs:391-394`（变体无注释）、`minimal.rs:688-690`（唯一生产点）、`design.md:335`（流程 5 提到中断“发出命令接受事件”）、`design.md:332-333`（流程 2、3 未提该事件）。
- 问题：公开事件变体名为 `CommandAccepted { disposition }`，暗示每条被接受的命令都产生该事件。实际契约与设计都没有规定触发规则，最简实现只在 `Interrupt` 被接受时发出；`Start`、`Continue`、`Input`、`Withdraw` 被接受时不产生该事件（它们产生 `RunStarted`/`InputQueued`/`InputAccepted`/`InputWithdrawn`）。前端与观察方看到 `CommandAccepted` 时无法知道它对应哪类命令，实现者也无法判断应为什么命令发出它。若语义是“中断接受事件”，名称与变体字段（`disposition` 为泛型 `Disposition`）都不相符；若语义是“所有接受命令”，实现漏发了其余五类。
- 对应 rubric：R17“每个可选语义（枚举变体……）写明选择后的可观察后果”；R15“一词一义……名称与对象相符”（R16）。
- 复现：`grep -n "CommandAccepted" contract-verification/AGENT-005-runtime/src/minimal.rs` 只有 `688`（`Interrupt` 分支）与 `1302`（名称映射）；`contract.rs:391-394` 无文档注释；`use_cases.rs`、`probes.rs` 没有任何用例断言 `CommandAccepted` 的出现次数或条件。

#### R2-B4（R8）`DurableRecord::Command(CommandId)` 没有生产者、没有用例，设计正文只说明 `DurableRecord::Event`

- 位置：`contract.rs:601-605`、`design.md:341,384`、`minimal.rs:498`。
- 问题：`DurableRecord` 有两个变体，契约与设计只说明 Runtime 通过 `DurableRecord::Event` 把事件交给存储方（`design.md:341`“每条事件写入内存日志，经 `RecordSink::record` 交给存储方”；`design.md:384` 只提 `DurableRecord::Event`）。全部验证代码中没有任何位置构造 `DurableRecord::Command`（`minimal.rs` 只构造 `DurableRecord::Event`，`grep -rn "DurableRecord::Command"` 零命中），也没有判定场景要求单独交付命令记录（F03-S1 通过事件的 `command` 关联满足）。逐项追问“删掉会违反哪条需求”：没有需求、约束或场景依赖它；删除后 37 个场景用例、12 个探针用例与使用方代码不变。这是为未确认的“命令单独落盘”预留的变体。
- 对应 rubric：R8“每个公开类型、变体、配置项和扩展点都对应到需求或约束，没有为未确认的未来需求预留”。
- 复现：`grep -rn "DurableRecord::Command" contract-verification/AGENT-005-runtime/ docs/topics/AGENT-005-RUNTIME-REQUIREMENTS/design.md` 无命中；`grep -n "DurableRecord::" contract-verification/AGENT-005-runtime/src/minimal.rs` 只有 `Event`。

#### R2-B5（common 通用阻断项 2、R8）`design.md:402` 的 R8 自检声称 `RunEnded` 由 F04 用例与探针覆盖，实际没有任何用例覆盖 `Rejection::RunEnded`

- 位置：`design.md:402`、`contract.rs:182`、`minimal.rs:667-669`、`tests/use_cases.rs:1010`、`tests/probes.rs:10-30`。
- 问题：`design.md:402` 写“`Rejection` 每个变体都有生产者与用例（……`RunEnded`、`AlreadyStopping` 由 F04 用例与探针覆盖……）”。在 `contract-verification/AGENT-005-runtime/tests/` 中检索 `RunEnded` 只命中 `use_cases.rs:1010` 的 `ReleaseCause::RunEnded(TerminalState::Interrupted)`，与 `Rejection::RunEnded` 无关；没有任何用例在运行终态后提交 `Interrupt` 并断言 `Rejection::RunEnded`。同一句声称的“每个变体都有用例”也不成立：`Rejection::UnknownRun` 在用例中同样零命中（`grep -rn "UnknownRun" tests/` 无结果）。自检结论与用例实际覆盖矛盾。
- 对应 rubric：`docs/rubrics/common.md` 通用阻断项 2“证据与结论矛盾”；R8 自检以“每个变体都有用例”作为最小性依据，依据不实。
- 复现：`grep -rn "Rejection::RunEnded\|Rejection::UnknownRun\|UnknownRun" contract-verification/AGENT-005-runtime/tests/` 无命中；`grep -rn "RunEnded" contract-verification/AGENT-005-runtime/tests/` 只返回 `use_cases.rs:1010` 的 `ReleaseCause`。

### 新建议项

- R2-S1（R22）：`tests/caller_roles.rs:159` 的文档注释仍写“收到作业与宽限、强制停止、清理信号，经 `JobControl` 报告”，`JobControl` 类型已不存在，术语“作业”也与 `design.md:292`“不称任务或作业”不一致；属第一轮 S3 的残留，建议改为 `RunReporter` 与“运行”。
- R2-S2（R20）：`contract.rs:11-15` 写明 `on_item` 在产生条目的线程同步调用、跨线程不保证序号顺序，但没有写明同一观察者是否可能被两个线程并发调用 `on_item`（`LiveObserver: Send + Sync` 允许并发）；建议补一句“不同线程可能并发调用同一观察者的 `on_item`，观察者自行同步”。
- R2-S3（R18、R20）：`PersistenceClose::InProgress` 描述的是“首次 `close` 尚未返回时（从观察者、端口或其他线程）再次调用”，但 `probes.rs:118-126` 只测顺序两次 `close()`，没有任何用例在关闭回调中重入 `close()`；该分支无验证。建议补探针或在 `design.md:423` 的探针清单中说明未覆盖。
- R2-S4（R23）：`design.md:414-416` 写“嵌入下方两张图”，但该节没有嵌入任何图，且同时写“图源与导出文件位于本目录（待绘制）”；正文与目录现状不一致，建议统一表述。
- R2-S5（R23、R15）：`contract.rs:338` 对 `InteractionOutcome::Cancelled` 的注释“回复方撤回一条非审批、非补充输入的回复”容易读成“只能撤回某类请求”；实际 `Reply::Cancel` 对审批请求与补充输入请求都产生 `Cancelled`（`use_cases.rs:847-851`、`minimal.rs:915-918`）。建议改为“回复方用 `Reply::Cancel` 撤回，或关闭 Runtime 时结束”。
- R2-S6（R17）：`Runtime::unsubscribe` 未说明未知 `SubscriptionId` 的处置；`subscribe` 未说明新订阅是否只接收此后的条目（不回放既有事件）。建议在方法注释补一句。
- R2-S7（R17、R23）：`RunReporter::request_interaction` 对不存在的运行没有约定；`minimal.rs:1048-1058` 返回一个 `id` 为 0、`kind` 为默认审批、`session` 为空的 `InteractionView`，且关闭开始后发起的请求会先产生一条状态为 `Pending` 的 `InteractionRequested` 事件再产生 `InteractionClosed(Cancelled)`（`minimal.rs:1074-1091`），与“直接以 `Cancelled` 结束，不进入待答列表”的文字需要读者自行调和。建议写明未知运行的返回或错误，以及关闭后请求是否仍发 `InteractionRequested`。

### 可执行证据

- 命令：`cargo test -p agent005-runtime-contract --locked`（仓库根目录）
- 结果：`caller_roles` 1 passed；`probes` 12 passed；`use_cases` 37 passed；doc-tests 0。全部通过，与 `design.md:422-423` 的“37 个场景用例、12 个探针用例全部通过”一致。
- 未运行 `mutation-check.sh`（评审要求不运行，且会改写 `src/minimal.rs`）；`design.md:424` 的“24 项变异全部被发现”未复现，不写成已核实。
- 只读检索复核：`Timeout`、`Settlement`、`NotRunning`、`InteractionDraftKind` 在契约骨架与测试中均无残留；`JobControl` 仅残留于 `tests/caller_roles.rs:159` 注释；`DurableRecord::Command`、`Rejection::RunEnded`、`Rejection::UnknownRun` 在测试中零命中；`EventKind::CommandAccepted` 在 `minimal.rs` 只在中断分支发出。

- 第二轮结论：**不通过**。阻断项 5 项，建议项 7 项。

## 第三轮评审

> 评审输入同前（契约骨架 `src/contract.rs`、端口桩 `src/stubs.rs`、使用方代码 `tests/caller_roles.rs`、场景用例 `tests/use_cases.rs`、探针用例 `tests/probes.rs`、`requirements.md`、`design.md` 及其两张设计图；`minimal.rs` 仅用于确认可落地）。只读检查，未修改产物，未运行 `mutation-check.sh`。

### 结论

**通过**。第二轮阻断项 R2-B1—R2-B5 与建议项 R2-S1—R2-S7 均已关闭；未发现新的阻断项。新提建议项 6 项（R3-S1—R3-S6），均为契约注释的完备性问题，不改变现有行为与可落地性。

### R2 各项核对

| 编号 | 状态 | 依据 |
| --- | --- | --- |
| R2-B1 | 已关闭 | `RunView.command` 与 `RunAssignment.command` 改为 `Option<CommandId>`（`contract.rs:254-256,666`），注释写明由 Start/Continue/Input 创建或排队转来的运行取原命令标识、由补充输入回复在运行结束后转为运行的取 `None`；`InteractionOutcome::Input` 注释（`contract.rs:339-342`）写明运行仍在运行→`InputAccepted`，否则入队发 `InputQueued`、会话无活动运行且不在清理中时随即启动下一轮（该运行 `command` 为 `None`）；`probes.rs:213-264` 断言 `view.command.is_none()`、`started.command == None`，并断言已终态运行的 `request_interaction` 返回 `None`；`design.md:337` 流程 7 与 `design.md:394` 调用方义务同步；`minimal.rs` 中 `next.command: Option<CommandId>` 与 `RunRecord.command` 一致（无 `CommandId(0)` 占位）。 |
| R2-B2 | 已关闭 | `Command::Close` 注释（`contract.rs:139-142`）写明与 `Runtime::close` 执行同一关闭步骤（首次产生效果，之后只重新评估资源清理），回执 `Accepted { disposition: Closing }`，关闭中重复发送仍得该回执、已关闭时 `RuntimeClosed`，回执不携带报告、结果经 `Runtime::close()` 读取；`Runtime::close` 注释（`contract.rs:566-575`）与之呼应并写明首次关闭尚未返回时的重入调用得到 `PersistenceClose::InProgress`；`design.md:375` 与流程 9（`design.md:339`）一致；`minimal.rs:433-456` 的 `close_command` 对 `Closed` 返回 `RuntimeClosed`、否则调用 `close()` 返回 `Closing`，与注释一致；`probes.rs:277-307` 覆盖观察者回调中重入 `close()` 得到 `InProgress`。 |
| R2-B3 | 已关闭 | `EventKind::CommandAccepted` 已删除，改为 `InterruptAccepted { run }`（`contract.rs:400-405`），注释写明这是中断请求被接受，`RunStarted`、`InputQueued`、`InputAccepted`、`InputWithdrawn`、`RuntimeClosing` 分别是其他命令被接受时的结果事件、不另发本事件；`minimal.rs:688` 只在中断分支发出 `InterruptAccepted { run }`；`design.md:335` 流程 5 与 `design.md:415` 自检一致；全文检索 `CommandAccepted` 无残留。 |
| R2-B4 | 已关闭 | `DurableRecord` 已删除；`RecordSink::record(&self, event: &RuntimeEvent) -> RecordOutcome`（`contract.rs:633-636`）；`stubs.rs` 与 `tests/caller_roles.rs` 的存储实现改为 `record(&self, event: &RuntimeEvent)`；`minimal.rs:990` 只传 `&RuntimeEvent`；`design.md:320,386,406` 同步；全文检索 `DurableRecord` 无残留。 |
| R2-B5 | 已关闭 | 新增探针 `probe_interrupt_unknown_and_ended_run_is_rejected`（`probes.rs:266-275`）覆盖 `Rejection::UnknownRun` 与 `Rejection::RunEnded`；`design.md:406` 自检改为指向该探针。核对 `Rejection` 全部 12 个变体（`RuntimeClosing`、`RuntimeClosed`、`InvalidCommand`、`WriterConflict`、`CapacityFull`、`ParallelNotAllowed`、`NoPreviousRun`、`NoInterruptiblePoint`、`UnknownRun`、`RunEnded`、`AlreadyStopping`、`UnknownInput`）在 `tests/` 中均有断言命中。 |
| R2-S1 | 已关闭 | `tests/caller_roles.rs:157` 注释改为“收到运行指派与宽限、强制停止、清理信号，经 `RunReporter` 报告”，`JobControl`/“作业”在契约、测试与图中均无残留（`design.md:292` 的“不称任务或作业”为命名依据说明）。 |
| R2-S2 | 已关闭 | `contract.rs:14` 头部与 `contract.rs:463` `LiveObserver` 注释均写明同一观察者的 `on_item` 可能被多个线程并发调用、观察者自行同步；`design.md:413` 自检同步。 |
| R2-S3 | 已关闭 | 新增 `probe_close_reentrant_from_observer_reports_in_progress`（`probes.rs:277-307`），在观察者收到 `RuntimeClosed` 时重入 `close()` 断言 `PersistenceClose::InProgress`；`design.md:431` 探针清单列入该探针。 |
| R2-S4 | 已关闭 | `design.md:418-424` 嵌入两张 svg（`design-system.excalidraw.svg`、`design-overview.excalidraw.svg`），文件在专题目录存在，表述与目录现状一致。 |
| R2-S5 | 已关闭 | `InteractionOutcome::Cancelled` 注释（`contract.rs:343`）改为回复方用 `Reply::Cancel` 撤回（审批与补充输入请求均可）或关闭 Runtime 时结束；`Reply` 各变体（`contract.rs:369-376`）分别注明只对审批有效、只对补充输入有效、对两者均有效。 |
| R2-S6 | 已关闭 | `subscribe` 注释写明订阅此后的实时条目、不回放既有事件；`unsubscribe` 注释写明未知 `SubscriptionId` 不做事、不报错（`contract.rs:560-563`）。 |
| R2-S7 | 已关闭 | `RunReporter::request_interaction` 返回 `Option<InteractionView>`（`contract.rs:683-689`），写明运行不存在或已终态、或 Runtime 已离开 `Open` 时返回 `None`，不创建请求、不发事件；`minimal.rs` 的 `job_request_interaction` 与之一致；`design.md:336` 流程 6 同步；调用方代码与用例改为 `.expect("运行活动时创建请求")`，`probes.rs:258-262` 断言已终态运行返回 `None`。 |

### 新阻断项

阻断项 0。

### 新建议项

- R3-S1（R17）：`RunReporter::report_cleanup_complete` 的契约注释只有“报告清理完成”（`contract.rs:692-693`），没有写明终态之前报告会被忽略、终态后重复报告不再发 `CleanupCompleted`；这一后果只在 `design.md:336` 与 `probes.rs:33-44` 的 `probe_cleanup_reported_before_terminal_is_ignored` 中体现。按“只看签名”的方法，运行组件无法从契约知道提前报告清理会发生什么。建议在注释中补一句。
- R3-S2（R17）：`RunReporter::report_interruptible` 注释只有“报告运行当前是否可中断”（`contract.rs:694-695`），未写明运行创建后的默认值（`minimal.rs:857` 默认为 `true`，即未报告前可中断），也未写明运行终态后报告是否有效；`use_cases.rs:482` 依赖先报告 `false` 再中断得到 `NoInterruptiblePoint`。建议写明默认值与终态后的处置。
- R3-S3（R17、R23）：`Runtime::time_out` 注释写“只把 `Pending` 标为 `TimedOutPending`，不结算”（`contract.rs:558-559`），未写明对已 `Closed` 或未知请求的返回（`minimal.rs:225-233` 对已 `Closed` 请求保持状态并返回其视图，对未知请求返回 `None`）；`design.md:377` 写“已 `Closed` 的请求保持不变”，契约注释缺这一句。建议补全，使 `Option` 的 `None` 分支有约定。
- R3-S4（R17）：`CommandOutcome::Accepted { session, run, disposition }`（`contract.rs:199-205`）未写明各 `Disposition` 下 `session`、`run` 何时为 `Some`、何时为 `None`；`design.md:375` 只写了 `Command::Close` 的情况（`session: None, run: None`）。使用方代码目前以 `..` 忽略这两个字段（`caller_roles.rs:20,34`、`use_cases.rs:12`），但契约把它们公开为调用方可读字段，调用方若想按它们关联会话或运行，没有规则可依。建议在枚举注释中按 `Disposition` 列出。
- R3-S5（R22、R17）：`EventKind::RunStarted`（`contract.rs:406`）无注释，也没有字段；由补充输入回复在运行结束后触发的运行，其 `RunStarted` 事件的 `RuntimeEvent.command` 为 `None`（`minimal.rs` 与 `probes.rs:246-250`），这一对应关系只写在 `design.md:337,415`，契约 `RuntimeEvent` 注释只说“能关联的都填写”。建议在 `RunStarted` 上注明触发命令可为 `None`，或与 `RunView.command` 交叉引用。
- R3-S6（R17、R22）：`SessionView.cleaning` 注释为“已接受中断、清理尚未完成的运行正在占用会话”（`contract.rs:271-272`），`design.md:327` 也只写“在中断被接受后为真，在清理完成后为假”；关闭路径把活动运行置为 `Cancelling` 并发出 `Graceful`/`ForceStop`/`Cleanup`，但 `minimal.rs` 的 `close()` 不把 `cleaning` 置真（关闭后会话不再接受命令，观察价值有限）。契约没有说明关闭导致的取消是否计入 `cleaning`。建议在注释中限定为“中断被接受”，或写明关闭路径的取值。

### 可执行证据

- 命令：`cargo test -p agent005-runtime-contract --locked`（仓库根目录）
- 结果：`caller_roles` 1 passed；`probes` 14 passed；`use_cases` 37 passed；doc-tests 0。全部通过，与 `design.md:430-431` 的“37 个场景用例、14 个探针用例全部通过”一致。
- 未运行 `mutation-check.sh`（主控要求本轮不运行，且会改写 `src/minimal.rs`）；`design.md:432` 的“24 项变异全部被发现”未复现，不写成已核实。
- 只读检索复核：`CommandAccepted`、`DurableRecord`、`JobControl`、`Settled`、`NotRunning`、`Timeout`、`InteractionDraft` 在契约骨架、测试、`design.md` 与两张设计图中均无残留；`probes.rs` 有 14 个 `#[test]`，`use_cases.rs` 有 37 个 `#[test]`；`tests/caller_roles.rs` 不再引用 `minimal`（仅 `tests/common/mod.rs` 装配层引用）。

- 第三轮结论：**通过**。阻断项 0 项，建议项 6 项。
