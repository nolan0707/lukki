# 方案设计

> 以冻结的需求基线 [`requirements.md`](requirements.md)（revision 5）为输入，设计阶段不修改需求基线；需求有缺陷时退回需求基线。步骤与细则见 [`../../workflow/design.md`](../../workflow/design.md) 与 [`../../workflow/contract-verification.md`](../../workflow/contract-verification.md)，领域模型要求见 [`../../workflow/domain-model.md`](../../workflow/domain-model.md)，验收标准见 [`../../rubrics/design-process.md`](../../rubrics/design-process.md) 与 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md)。
>
> 本文件只写当前有效的设计。修订历史、过程证据与各轮审查回应写入同目录的 `design-revisions.md`，正文保留结论和指针（见 `workflow/design.md`“设计正文与修订记录分离”）。

## 目标与非目标

目标：定义 `agent-runtime` 能力的对外契约，使需求基线 F01—F08 的 37 个判定场景都能由 7 个边界外角色通过公开类型、`Runtime` 的操作与 4 个提供方端口完成，并遵守设计约束 C01—C04。

- 对外对象：一个由应用调用方创建、持有并关闭的 `Runtime`（以 trait 给出操作面，最简实现为 `MinimalRuntime`）；配套公开类型（命令、运行视图、事件、交互请求、恢复报告、关闭报告等）。
- 边界外实现：能力提供方（`CapabilityProvider`）、持久存储方（`DurableStore`）、运行组件与后台工作方（`RunWorker`）、遥测导出（`TelemetrySink`）、实时观察者（`LiveObserver`）。`RunReporter` 由 Runtime 实现并随 `RunWorker::start` 交给运行组件，是运行组件向 Runtime 报告的回调入口，不是边界外实现的端口。
- 复用相邻能力：Loop、Session、Tools、Model 能力在组合根注入，Runtime 只报告调用与释放，不实现它们。

非目标（C03）：不实现 Loop 控制算法、Session 存储与恢复算法、Context 投影、Tools 执行框架、完整 Model Provider 协议；不包含 CLI、HTTP、平台交互、外部传输、认证授权、多租户与部署；不设计具体调度算法、全局容量策略或分布式调度；不承诺取消时延、关闭时限或恰好一次恢复。

## 使用方代码

七个角色的使用方代码按契约骨架原样放在 [`contract-verification/AGENT-005-runtime/tests/caller_roles.rs`](../../../contract-verification/AGENT-005-runtime/tests/caller_roles.rs)，编译运行通过。以下每段对应该文件中的一个角色函数，覆盖它的判定场景。

**应用调用方**（F01、F02、F04、F05、F07、F08）：

```rust
let _capabilities: CapabilitySet = h.runtime.capabilities();

let receipt = h.runtime.send(Command::Start {
    session: session("s1"),
    writer: writer("w1"),
    text: "整理这份文档".into(),
});
let run = match receipt.outcome {
    CommandOutcome::Accepted {
        disposition: Disposition::Started { run },
        ..
    } => run,
    _ => return,
};
let _view: RunView = h.runtime.run(run).expect("运行视图");

let queued = h.runtime.send(Command::Continue {
    session: session("s1"),
    writer: writer("w1"),
    text: "再看一遍".into(),
});
let queued_input = match queued.outcome {
    CommandOutcome::Accepted {
        disposition: Disposition::Queued { input },
        ..
    } => Some(input),
    _ => None,
};
if let Some(input) = queued_input {
    let _next: Option<RunId> = h.runtime.run_for_input(input);
    let withdraw = h.runtime.send(Command::Withdraw { input });
    let _withdrawn = withdraw.disposition();
}
let intake = h.runtime.send(Command::Input {
    session: session("s1"),
    writer: writer("w1"),
    text: "补充一句".into(),
});
let _into = intake.disposition();

let second = h.runtime.send(Command::Input {
    session: session("s1"),
    writer: writer("w2"),
    text: "另一个写者".into(),
});
let _conflict: Option<&Rejection> = second.rejection();

let interrupt = h.runtime.send(Command::Interrupt { run });
let _requested = interrupt.disposition();
let _snapshot: RuntimeSnapshot = h.runtime.snapshot();
let _session: Option<SessionView> = h.runtime.session(&session("s1"));

let _recovery: RecoveryReport = h.runtime.reopen(&session("s1"));
let _close: CloseReport = h.runtime.close();
```

**前端与观察方**（F01、F02、F03、F04、F07）：`subscribe(observer)` 得到 `SubscriptionId`；`replay(None, 50)` 返回 `ReplayBatch`，事件带 `seq.scope`、`seq.number` 与 `(session, run, command)` 关联；`batch.next` 是下次回放的 `EventCursor`；`snapshot().state` 给出运行时状态。代码见同文件 `frontend_and_viewer`。

**审批与补充输入提供方**（F06）：`pending_interactions()` 列出待答请求；审批请求返回 `Reply::Approve` / `Reply::Deny`，补充输入请求返回 `Reply::Input(text)` 并从 `InteractionOutcome::Input { input }` 经 `input_origin(input)` 读回关联的等待点；`Reply::Cancel` 撤回。代码见同文件 `interaction_provider`。

**能力提供方**（F08）：实现 `CapabilityProvider::invoked(entry, run)` 与 `released(entries, cause)`。代码见同文件 `MyProvider`。

**持久存储方**（F05）：分别实现 `SessionHistoryStore::load_session`（返回 `StoredSession { history, unfinished }`）、`ExecutionClaimer::claim_execution`（返回 `ClaimOutcome`）、`RecordSink::record`（返回 `RecordOutcome`）、`StoreCloser::close`，四者组合为 `DurableStore`。代码见同文件 `MyStore`。

**运行组件与后台工作方**（F04、F06、F08）：实现 `RunWorker::start(assignment, reporter)` 与 `signal(run, signal)`；经 `RunReporter` 报告终态、清理完成、可中断、迟到结果、重复状态与交互请求。代码见同文件 `MyWorker`。

**观察与评价方**（F01、F03、F08）：读取 `telemetry()` 的条目与 `gaps`，回放事件核对 `(scope, run, session)` 关联。代码见同文件 `observer_and_evaluator`。

## 设计要求与设计问题

设计要求来自需求基线、设计约束与使用方代码：

- DR1（F01、F04、F05、F06、F08）：命令、运行、交互请求与输入各有稳定标识；命令结果能区分接受与拒绝，接受时给出关联的会话与运行；同一会话多次运行各有起止边界。
- DR2（F02）：同一会话同时至多一个活动运行；活动时新输入得到进入当前运行、排到下一轮或被拒绝之一；排队输入被处理时关联到后续运行，被撤回或取消时没有后续运行；跨会话并行与容量由创建时配置决定，超限得到等待或明确拒绝。
- DR3（F03）：事件携带会话、运行与命令关联；持久事件在作用域内按序号排序且带作用域标注；实时订阅与持久回放在操作与类型上可区分；实时重复或迟到条目不产生新运行或第二次终态；遥测独立于权威事件，缺失被标为测量缺口。
- DR4（F04）：中断被接受或拒绝；终态（成功、失败、中断）只出现一次；清理完成与终态是两个可观察状态；取消后的迟到结果不产生新运行或终态；关闭中拒绝新命令，关闭时待答交互请求结束为取消、排队输入不再产生运行；关闭分别报告资源清理与持久化结果，超时不报告为清理完成；运行组件收到宽限、强制停止与清理信号。
- DR5（F05）：重开后历史可读性与执行恢复分别报告；未完成执行记录被发现并保留或释放；恢复执行报告为至少一次；结果不明的副作用标为待处理而非完成。
- DR6（F06）：审批与补充输入请求携带稳定标识并关联会话、运行与工具调用或等待点，并标注内存等待或持久恢复来源；一次结算后重复或未知回复不生效；取消后的迟到回复不生效；审批与补充输入分别结算；补充输入回复成为后续可处理输入并关联原等待点；超时只标为待定、不报告已结算。
- DR7（F07）：同一会话已有写者时另一写者得到拒绝或冲突报告；取消后清理完成前的输入得到拒绝或排到下一轮。
- DR8（F08）：所用能力集合可查询；能力调用与释放对提供方可观察；旧任务的迟到清理不影响同标识新实例；观察数据带关联 ID、作用域与测量缺口。
- DR9（C01）：不实现 Loop、Session、Tools、Model 具体能力；只依赖 `agent-core`、`agent-loop`、`agent-session` 与核心抽象，不依赖具体 Provider、存储实现或传输协议。
- DR10（C02）：不读 stdin、不打印 stdout、不弹出终端审批、不调用 `process::exit()`；审批与补充输入只经命令、事件与端口表达；内部领域类型不直接作为外部协议。
- DR11（C03）：不包含调度算法、容量策略、全局公平性、分布式调度、传输与部署细节。
- DR12（C04）：评价只保留分层口径，不写量化承诺。
- DR13（不变量）：同一运行时内运行标识与事件序号单调分配；终态只出现一次；清理完成先于终态不生效；已结束交互不被改写；关闭后不再接受命令；端口、报告方与观察者回调可以同步调用 Runtime 并重入，调用方不需持有任何锁。

设计问题与决策（编号 DQ，对应下文“决策记录”）：

| 问题 | 服务的需求 | 合格判据 | 硬约束 | 可自由选择 |
| --- | --- | --- | --- | --- |
| DQ1 同步还是异步 | 全部 | 使用方代码直接书写；不引入执行器 | C01 | 内部并发原语 |
| DQ2 角色入口划分 | 全部 | 每个角色有独立入口；端口按职责拆分 | C01、C02 | trait 与参数命名 |
| DQ3 标识与作用域模型 | F01、F03 | 标识稳定；序号带作用域 | — | 编号起点与类型形状 |
| DQ4 同会话协调与处置 | F02、F07 | 至多一个活动运行；处置与拒绝可分类 | C03 | 队列表示 |
| DQ5 事件读取与实时交付 | F03 | 实时与持久可区分；重复迟到不改状态 | — | 回放批大小 |
| DQ6 交互请求与结算 | F01、F06 | 标识稳定；一次结算；超时不结算 | C02 | 回复枚举形状 |
| DQ7 取消与关闭分层 | F04 | 终态、清理、关闭分别报告；关闭的每个后果有归属 | C03 | 信号表示、宽限期长度 |
| DQ8 恢复报告 | F05 | 历史与执行恢复分开 | C03 | 存储端口形状 |
| DQ9 多写者与清理期输入 | F07 | 第二写者拒绝；清理期排队 | — | 写者释放时机 |
| DQ10 能力集合与所有权观察 | F08 | 调用与释放可观察；旧清理不影响新运行 | C01 | 端口方法命名 |
| DQ11 遥测与测量缺口 | F03、F08 | 遥测不替代权威事件；缺失有标注 | C04 | 遥测项形状 |
| DQ12 错误与拒绝模型 | 全部 | 调用方可按类别处置，不解析文本 | — | 变体划分 |
| DQ13 运行组件报告与并发约定 | F04、F06、F08 | 回调可重入；不覆盖终态 | C02 | 报告方法集合 |

假设登记：A1 运行组件会报告终态与清理完成，并在宽限到期时由实现计时器发出强制停止与清理（最简实现宽限期为 0）；收不到报告时运行保持取消中，最简实现不设计时器（DQ7，推翻条件为需要运行时自行判定终态的超时规则）；A2 超时由外部计时源调用 `time_out` 触发，Runtime 不内置时钟（DQ6，推翻条件为需求要求 Runtime 自带期限与自动结算）；A3 实时观察者不在回调中做耗时操作，慢观察者不丢持久事件（DQ5，推翻条件为确认的背压或积压报告需求）；A4 写者在会话生命周期内保持，释放写者不在本专题范围（DQ9，推翻条件为需要写者接管或释放的确认需求）。以上假设在验证或实现阶段按各 DQ 推翻条件回溯。

## 决策记录

每个设计问题的“来源对照”按来源列出实际做法与证据编号，并写明采用、调整或拒绝及对照判据的评价；来源没有对应做法时写明“来源无对应”。证据编号见 [`evidence.md`](evidence.md)。

### DQ1 同步还是异步

- 候选：
  a. 同步返回 API，端口允许阻塞，不引入执行器（最简基线）
  b. 异步 API 并要求执行器运行时
  c. 同步 API 加 Runtime 内部线程池与完成通道
- 来源对照：Claude Code 的命令经控制通道提交后由会话异步推进（E1、E2），Codex 的 op 提交与事件流分离（E9、E11），DeepSeek Harness 把输入接收、turn 终态与实时 emit 分开（E23、E27），OpenCode 把提交返回与完成通知分开并以事件总线核对（E30、E33）；它们都依赖各自运行时，属于来源实现细节，不是契约要求。来源无“Runtime 契约必须异步”的对应；来源的行为模型支持“提交返回回执、结果经事件与查询观察”，这与同步 API 相容。
- 候选比较：a 让七个角色的使用方代码顺序书写，提交返回即得回执，结果经 `run()`、`session()`、`replay()`、`subscribe()` 观察；b 每处调用加 `.await` 并引入执行器依赖，违反 C01；c 引入内部线程与完成通道，需求未要求并行且增加并发约定与维护成本。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足“直接书写、不引入执行器”；b 违反 C01；c 无需求依据。同步 API 不排斥实现内部用线程推进运行：运行组件由端口注入并在自己的线程调用 `RunReporter`。
- 选择：a。
- 拒绝理由：b 违反 C01；c 没有需求依据且增加并发约定与维护成本。
- 后果与风险：调用方在调用线程上同步完成提交、查询与关闭；端口阻塞时调用方等待。契约不提供期限或中断在途调用（R18 自检）。风险：需要异步 I/O 的端口实现在同步方法内等待；最简实现单锁串行，不验证真实并发。
- 推翻条件：出现必须异步驱动 Runtime 操作且不能在调用线程阻塞的已确认需求。

### DQ2 角色入口划分

- 候选：
  a. 单个 `Runtime` 对象提供全部角色操作，提供方能力拆为四个端口 trait 加 `RunReporter`（最简基线）
  b. 每个角色一个独立句柄类型（`Caller`、`Viewer`、`Interactor`），各自只暴露本角色方法
  c. 一个覆盖全部角色的提供商 trait，由调用方实现
- 来源对照：Claude Code 区分 Run/Query 等对象并以控制请求与查询通道分别处理命令与读取（E1）；Codex 以线程句柄统一提交与事件订阅（E9、E11）；DeepSeek Harness 以 Factory 与运行实例分层（E20、E21）；OpenCode 以服务与事件总线分离（E30、E33）；Pi Agent 以 SDK 会话统一（E38）。来源有“命令面与观察面分离”的共同做法，也有“单一入口对象”的做法，两者都不强制多个句柄类型。来源对“提供方能力是否拆成多个 trait”无直接对应（E20 的 Factory 组合是一个参考）。
- 候选比较：a 的角色区分由操作职责体现，调用方持有一个 `Runtime`，端口实现方只实现自己那一侧的一个 trait（R19）；b 为每个角色增加一个包装类型和访问方法，需求未要求角色间隔离权限，属于为未确认的访问控制预留；c 要求单一实现者实现全部能力，违反 R19 的单一职责与“不同调用方的最小接口”。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足“每个角色有独立入口（操作集合）、端口按职责拆分”；b 增加无需求依据的类型；c 混合职责且实现方被迫实现用不到的方法。
- 选择：a。
- 拒绝理由：b 没有需求依据且多出类型；c 违反 R19。
- 后果与风险：角色区分靠操作命名与文档，不靠类型隔离；误用需靠文档与用例约束。风险：后续若引入角色级访问控制需重新评估（不在本次范围）。
- 推翻条件：出现“不同角色必须持不同句柄且互不可见”的已确认需求。

### DQ3 标识与作用域模型

- 候选：
  a. Runtime 分配不透明单调编号：`CommandId`、`RunId`、`InputId`、`InteractionId`；事件序号带 `EventScope { Runtime, Session(SessionId) }`（最简基线）
  b. 复用来源式字符串标识（如 OpenCode 的会话内消息 ID），事件使用全局序号
  c. 不提供运行标识，只有会话与输入标识
- 来源对照：Claude Code 区分 Run/Query、turn、Session、后台任务运行与审批请求的标识和生命周期（E1），并把提交、准入、开始、结果与流结束作为独立语义（E2）；Codex 分离 Thread、Submission、Turn 等标识，`Event.id` 不承担唯一事件序号职责（E11），命令入队到 Turn 终态分阶段（E9）；DeepSeek Harness 的持久输入队列区分 next-turn 与 next-step、认领与退回（E22）；OpenCode 的观察评价针对没有独立 Run ID 的情况设计额外观察（E37）；Pi Agent 用 Submission、TaskInvocation 标识区分命令与执行（E40）。来源无跨作用域全局序号的做法；OpenCode 用 aggregate seq 与 synced 水位核对而不宣称全局序号（E33）。
- 候选比较：a 每个对象有稳定标识，事件序号限定在作用域内并带标注，满足 F01、F03-S2；b 全局序号在跨会话写入时需要全局串行，与 C03 不设计全局调度冲突，且字符串标识形状属于来源实现细节；c 与 F01-S1“看到已创建的运行”和 F04 Interrupt 需要定位运行冲突。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足标识稳定与作用域标注；b 引入全局协调且照搬来源形状；c 不满足 F01、F04。
- 选择：a。
- 拒绝理由：b 引入全局串行与来源形状依赖；c 缺少运行标识无法完成 F01-S1 与中断定位。
- 后果与风险：运行标识在 Runtime 生命周期内唯一单调；事件序号按作用域独立计数，跨作用域不比较。风险：调用方若把不同作用域序号直接比较会得到错误顺序，已在文档写明。
- 推翻条件：出现要求全局唯一事件序号或外部可读标识格式的已确认需求。

### DQ4 同会话协调与处置

- 候选：
  a. 每会话一个活动槽加一个先进先出队列；`Disposition` 区分 `Started`、`IntoCurrent`、`Queued`、`Withdrawn`、`InterruptRequested`、`Closing`；`Rejection::CapacityFull` 只表示容量上限，`ParallelNotAllowed` 表示不允许跨会话并行，`Continue` 在会话从无运行时返回 `NoPreviousRun`（最简基线）
  b. 每个输入都创建新运行，由运行组件自行协调
  c. 同会话输入直接合并到当前运行，不排队
- 来源对照：Claude Code 区分提交与准入阶段（E2，见 F02 依据）；Codex 每会话有活动槽协调 start 与 steer（E10），命令通道有界传播接收背压（E13）；DeepSeek Harness 有收件箱分类与同会话协调（E21、E22）；OpenCode 与 Pi Agent 有局部跨键并行与队列机制（E31、E32、E40）。跨会话并行与容量在来源只有局部机制（E31、E40），因此需求把策略交给创建时配置；来源无“全局容量策略”可直接采用，故调整为实现配置而非固定规则。
- 候选比较：a 满足 F02-S1—S5：活动时新输入排到下一轮或被拒绝，跨会话并行由 `allow_parallel_sessions` 控制（拒绝为 `ParallelNotAllowed`），容量由 `capacity` 控制（拒绝为 `CapacityFull`）；b 会让同会话出现多个活动运行，违反 F02“同一时刻至多一个活动运行”；c 不满足 F02-S3“排队输入”与撤回场景（撤回需要独立输入标识）。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足需求覆盖与调用方可分类；b 违反 F02；c 不满足 F02-S3。
- 选择：a。
- 拒绝理由：b 违反同会话唯一活动运行；c 无法表达排队与撤回。
- 后果与风险：排队顺序按接受顺序，不承诺跨会话公平性；满容量时新会话提交被拒绝而不是无限等待。风险：调用方可能期望等待而不是拒绝，契约在 F02 允许“等待或拒绝”，最简实现选拒绝。
- 推翻条件：出现必须承诺等待队列、公平性或特定调度算法的已确认需求（C03 当前排除）。

### DQ5 事件读取与实时交付

- 候选：
  a. 持久日志按作用域编号，`replay(after, limit)` 返回 `ReplayBatch { events, next }`；`subscribe(observer)` 推送 `LiveItem::{Event, Repeated, Late}`，重复与迟到不写日志；记录失败或关闭后才产生的事件留在内存日志，序号列在 `RuntimeSnapshot.undurable`（最简基线）
  b. 只提供实时订阅，不提供持久回放
  c. 实时与持久统一为同一个事件流，由订阅者自行区分
- 来源对照：Codex 的 `Event.id` 不承担唯一事件序号职责（E11），事件通道的背压只在有界命令通道上出现（E13）；DeepSeek Harness 将持久 Session 事实、实时 emit、serial 与 telemetry 分型（E27）；OpenCode 区分 volatile subscribe 与 durable replay/follow，用 aggregate seq 与 synced 水位核对（E33），实时队列无界的代价列为待观察（E37）；Claude Code 的消费者需处理重复状态与迟到消息，公开资料未宣称全事件可靠投递（E3）。来源无“实时订阅必须保证可靠投递”的做法（F03 边界）。
- 候选比较：a 在类型上区分 `RuntimeEvent` 与 `LiveItem`，`next` 给出继续回放位置，重复与迟到只通知不落日志，存储失败对调用方可见而不丢失日志，满足 F03-S1—S4；b 不满足 F03-S3“持久回放”与 F05 重开读取；c 调用方无法从类型上区分实时与持久，也不满足“不承诺所有事件可靠投递”的边界表达。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足区分与持久保证；b 缺失持久读取；c 类型上不可区分且迫使实时条目承担持久语义。
- 选择：a。
- 拒绝理由：b 不满足 F03-S3；c 一拍两散地混合两种交付保证。
- 后果与风险：订阅者可能收到重复与迟到条目，需按 `EventSeq` 去重；`replay` 不阻塞生产者。风险：无背压，慢订阅者可能使实时通知滞后（A3）；F07 限定已登记背压报告无来源证据。
- 推翻条件：出现背压、积压报告或可靠投递的已确认需求。

### DQ6 交互请求与结算

- 候选：
  a. `InteractionId` 稳定；`InteractionKind::{Approval { tool_call }, SupplementalInput { wait_point }}`；`InteractionOrigin::{InProcess, RecoveredFromDurable}`；结束方式统一为 `InteractionOutcome::{Approval, Input, Cancelled}`，回复、状态 `Closed(outcome)` 与事件 `InteractionClosed` 共用这一种表示；`respond` 返回 `Closed(outcome) | NotEffective(ReplyRejection)`；超时经 `time_out` 标为 `TimedOutPending`（最简基线）
  b. 审批与补充输入各用一套独立对象与结算路径
  c. 回复只返回布尔值，由调用方从事件推断结果
- 来源对照：Claude Code 把权限前置裁决与宿主审批路由分开，重复请求幂等（E5）；Codex 用 originating Turn 与一次性等待者路由审批与补充输入，未知或重复回复不重复解决（E14）；DeepSeek Harness 审批按 ApprovalRequestId 一次结算，continued 回复按 ToolCallId 与 inbox 路由，两者生命周期不同（E26）；OpenCode 按 Location 结算内存中的 Permission 与 Form 等待点，按 Session inbox 路由补充输入（E36）；Pi Agent 笔记把审批决定的稳定标识、超时与重复语义列为待研究问题（E41）。来源超时语义互相不同且部分为缺口，故调整：需求只要求超时返回待定（F06-S6），设计不自动结算。来源对“审批与补充输入是否共用对象”有不同做法（E14、E26 共用路由，E5、E36 分开），采用单一 `InteractionView` 加 `kind` 区分，同时结算路径分开。
- 候选比较：a 用统一标识与类型区分两类请求，结束时只用一种表示，回复结果给出可分类原因，满足 F06-S1—S6；b 造成两套标识与两套结算，且无法表达 F06-S5“分别结算”；c 调用方无法区分已结算、已取消与未知，不满足 F06-S3、S4。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足标识、一次结算、迟到与超时语义；b 增加重复类型且丢失统一关联；c 不满足可分类处置。
- 选择：a。
- 拒绝理由：b 两套类型重复；c 无法报告不生效原因。
- 后果与风险：超时后请求仍待定，外部计时源负责触发 `time_out`（A2）；回复在超时后仍可结算，超时本身不结算。风险：调用方若期望超时自动拒绝会得到不同结果，需求边界已写明不承诺超时结算。
- 推翻条件：出现要求超时自动结算或不同超时策略可配置的已确认需求。

### DQ7 取消与关闭分层

- 候选：
  a. `Interrupt` 接受后运行进入 `Cancelling`，实现先发 `WorkerSignal::Graceful`，宽限期结束后发 `ForceStop` 与 `Cleanup`（宽限期由实现决定，最简实现为 0，在调用内依次发三个信号）；终态由 `RunReporter::report_terminal` 报告且只一次；`report_cleanup_complete` 单独报告清理完成并产生 `CleanupCompleted` 事件；`close()` 依次发出 `RuntimeClosing`、把待答交互请求结束为 `Cancelled`、丢弃排队输入（`InputDiscarded`）、向活动运行发三个信号、发出 `RuntimeClosed` 并释放能力、关闭持久化，返回 `CloseReport { resources, persistence }`；`resources` 报告调用返回时的清理结果，再次调用重新评估（最简基线）
  b. 取消直接返回终态，清理与关闭合并为一个结果
  c. 取消与关闭都由调用方轮询运行组件完成
- 来源对照：Claude Code 的中断契约区分当前 response、仍排队输入、旧消息 drain、后台工作与外部副作用（E4）；Codex 的取消组合协作令牌、有限宽限、强制 abort、清理与终态发布（E16），关闭区分执行停止、后台清理、持久化关闭与 ShutdownComplete（E17），并用活动槽与对象身份检查防止旧任务结算新 Turn（E15）；DeepSeek Harness 的协作取消含首因、keepInbox 与 quiescence 等待（E24），关闭分协作 teardown、应用树 dispose 与强制退出三层（E28）；OpenCode 将 interrupt 接受、执行终态与 awaitIdle 清理完成分开，并处理清理期新输入（E34）；Pi Agent 的 coding-agent 层区分 Run、settled 与 Session 替换，清理走 abort→dispose→rebind（E39）。来源完成时点不一（F04 限定），故设计只承诺阶段可观察，不承诺时延。
- 候选比较：a 让终态、清理完成、资源清理与持久化关闭各自可观察，并给关闭时的排队输入与待答请求明确结局，满足 F04-S1—S6；b 合并后无法区分“终态已出而清理未完成”与“关闭超时”，违反 F04-S1、S4；c 把阶段判断推给调用方，Runtime 无法产生权威事件。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足阶段可观察与不重复终态；b 丢失区分；c 产生不一致状态。
- 选择：a。
- 拒绝理由：b 不满足 F04-S1、S4、S6；c 无法保证终态唯一。
- 后果与风险：最简实现无计时器，宽限期为 0，三个信号在 `Interrupt` 调用内依次发出，清理完成由运行组件报告（A1）；真实实现可用计时器在宽限到期时发 `ForceStop` 与 `Cleanup`。`close` 不等待在途运行结束，因此 `TimedOut` 只是返回时的结果，之后调用会看到 `Complete`；关闭后到达的运行事件留在内存日志并记入 `undurable`。风险：运行组件不报告时运行保持取消中，关闭报告 `TimedOut`。
- 推翻条件：出现要求 Runtime 自行判定终态超时或承诺取消时延的已确认需求。

### DQ8 恢复报告

- 候选：
  a. `reopen(session)` 返回 `RecoveryReport { history: HistoryAvailability, execution: ExecutionRecovery }`；对每条未完成执行调用 `ExecutionClaimer::claim_execution` 得到 `ClaimOutcome::{Retained, Released}`；`AtLeastOnce { side_effects }` 列出结果不明的副作用（最简基线）
  b. 一个布尔值表示“会话已恢复”
  c. Runtime 在重开时自动续跑未完成执行
- 来源对照：Claude Code 把 Session 事实恢复与进程、后台任务等资源恢复分开（E6）；Codex 区分冷加载、显式恢复同 Turn 与进程崩溃，不把历史恢复自动等同于任务恢复（E18）；DeepSeek Harness 的恢复边界由写所有权、interrupted closers、inbox claim 与结果不明工具副作用构成（E25）；OpenCode 用写前 claim 发现未完成执行，恢复只提供至少一次语义（E35）；Pi Agent 的 Durable 层以 Submission 与 TaskInvocation 处理持久恢复与至少一次（E40）。来源无统一跨进程契约（F05 限定），故设计只报告，不承诺恰好一次。
- 候选比较：a 分别报告历史与执行恢复，存储方看到保留或释放，满足 F05-S1—S5；b 合并后无法区分 F05-S5 的“历史不可读但无恢复执行”；c 把续跑语义带进 Runtime，违反 C03（不实现恢复算法）且会与运行组件竞争。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足分开报告与至少一次；b 丢失分支；c 越过范围边界且无法声明副作用待处理。
- 选择：a。
- 拒绝理由：b 不满足 F05-S5；c 违反 C03。
- 后果与风险：Runtime 只报告，不自动续跑；副作用的幂等由边界之外负责（F05 边界）。风险：调用方需自行决定对 `AtLeastOnce` 的处置。
- 推翻条件：出现 Runtime 负责续跑或补偿的已确认需求。

### DQ9 多写者与清理期输入

- 候选：
  a. 会话首个写者由 `Start`/`Continue`/`Input` 的 `WriterId` 注册，之后不同 `WriterId` 得到 `Rejection::WriterConflict { held_by }`；清理期（`SessionView.cleaning` 为真）的输入排队到清理完成后（最简基线）
  b. 多写者按最后写入者胜出
  c. 写者身份由 Runtime 分配，调用方不提供
- 来源对照：Claude Code 显式处理同 Session 多写者（E6）；DeepSeek Harness 的所有权与清理捕获精确 entry（E21）；Codex 通过活动槽与对象身份检查旧任务（E15）；OpenCode 用写前 claim 发现未完成执行（E35）。来源无统一的写者拒绝协议，需求只要求拒绝或冲突报告（F07-S1）。
- 候选比较：a 明确拒绝并报告持有者，清理期排队满足 F07-S2；b 静默覆盖违反 F07-S1；c 写者标识由调用方提供才能在多组件间表达“谁在写”，Runtime 分配无法判断同一调用方的多次写入。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足拒绝与清理期结果；b 违反 F07-S1；c 不满足多写者身份语义。
- 选择：a。
- 拒绝理由：b 静默覆盖；c 无法跨组件区分写者。
- 后果与风险：写者不释放（A4）；同一写者标识的多次提交视为同一写者。风险：若调用方重复使用同一标识在不同实体上会绕过冲突检测，已在调用方义务中写明。
- 推翻条件：出现写者接管、释放或优先级规则的已确认需求。

### DQ10 能力集合与所有权观察

- 候选：
  a. `Runtime::create(config, capabilities, ports)` 固定能力列表，`capabilities()` 查询；`CapabilityProvider::invoked` 在运行开始时逐项通知，`released(entries, cause)` 在运行终态与关闭时通知；清理完成按运行实例幂等（最简基线）
  b. 能力集合在每次运行时由调用方传入
  c. Runtime 不向提供方报告，由提供方自行观察
- 来源对照：DeepSeek Harness 让消费方依赖 Registry/Agent 契约，Factory 由具体 Loop 提供、由组合根选择能力集合（E20），清理捕获精确 entry（E21）；Codex 通过活动槽与对象身份检查旧任务（E15）；Pi Agent 区分 Run、settled 与 Session 替换，旧实例清理走 abort→dispose→rebind（E39）；Claude Code 的公开资料覆盖范围内未见统一的 Runtime 能力集合接口，覆盖限制见证据索引。需求 F08 要求能力集合可查询、调用与释放可观察、旧清理不影响新实例。
- 候选比较：a 在创建时固定集合并在运行与关闭生命周期通知提供方，满足 F08-S1、S2；b 每次运行传能力列表会与同会话协调、恢复报告产生歧义（重开时能力从何而来）；c 无法保证提供方看到运行归属，释放时机无权威来源。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足可查询与可观察；b 增加运行时可变状态且无需求依据；c 无法满足 F08-S2 的来源可观察。
- 选择：a。
- 拒绝理由：b 无需求依据且引入恢复歧义；c 不满足 F08-S2。
- 后果与风险：能力集合在运行时生命周期内不变；旧运行的清理完成与迟到结果只绑定旧 `RunId`。风险：最简实现对同一运行重复 `report_cleanup_complete` 幂等，真实实现需保证同标识新实例不被旧清理影响（F08-S2），用例 F08-S2 覆盖。
- 推翻条件：出现运行中动态更换能力或按运行选择能力的已确认需求。

### DQ11 遥测与测量缺口

- 候选：
  a. 权威事件经 `RecordSink::record` 交给存储方并经 `replay` 读取，返回 `Failed` 的事件仍可回放并在 `RuntimeSnapshot.undurable` 列出；遥测经 `TelemetrySink::export` 导出，返回 `Lost` 时观察面记录 `MeasurementGap`（最简基线）
  b. 遥测与事件共用同一存储和同一读取入口
  c. 只提供遥测，不提供权威事件读取
- 来源对照：DeepSeek Harness 将持久事实、实时 emit 与独立 telemetry 分型（E27）；Codex 的 `Event.id` 不承担唯一事件序号职责（E11）；OpenCode 用 aggregate seq 与 synced 水位核对事件而不宣称可靠外部传输（E33）；Claude Code 的观察性数据记录关联 ID、作用域与测量缺口，可能丢失的遥测导出不替代权威运行事实（E7）。来源无“遥测完整”的承诺，需求 F03-S5、F08-S3 要求缺失被标注。
- 候选比较：a 两类数据分开读取，缺失留下缺口记录，满足 F03-S5、F08-S3；b 遥测丢失会连带影响权威事件（违反 F03-S5“权威事件完整保留”）；c 不满足 F03-S1 的权威事件关联。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足分层观察与缺口标注；b 违反权威事件完整性；c 缺少权威事件。
- 选择：a。
- 拒绝理由：b 污染权威事件；c 不满足 F03-S1。
- 后果与风险：`TelemetryReport` 的条目与缺口是观察面数据，不替代事件；不承诺遥测完整（F08 边界）。风险：不同实现遥测项命名不同，契约只规定名称与关联，不规定格式（F08 边界）。
- 推翻条件：出现要求统一遥测格式或遥测可靠投递的已确认需求。

### DQ12 错误与拒绝模型

- 候选：
  a. 分类枚举：`CommandOutcome::Rejected(Rejection)`、`ReplyOutcome::NotEffective(ReplyRejection)`、`CloseReport { resources, persistence }`；持久化单条写入失败用 `RecordOutcome::{Stored, Failed}`，只在 `InvalidCommand` 的说明与 `PersistenceClose::Failed` 中带文本（最简基线）
  b. 所有拒绝返回 `String` 原因
  c. 统一一个 `RuntimeError` 枚举包含全部错误
- 来源对照：Codex 拒绝输入时不记录、不进入执行队列、不应用设置（E12），未知或重复回复不重复解决（E14）；DeepSeek Harness 分开输入接收、turn 终态、Agent 静止与会话持久化（E23）；OpenCode 的提交返回处置而不兼作完成通知（E30），并以 Session ID 为串行键（E31）；Pi Agent 笔记把审批决定的重复与超时语义列为待研究问题（E41）。来源均未规定统一错误模型，来源无对应的统一枚举做法。
- 候选比较：a 调用方按 `Rejection` / `ReplyRejection` 变体分支处理，`InvalidCommand { reason }` 的文本只作说明；b 迫使调用方解析文本；c 把命令、回复、关闭的失败混入一个枚举，调用方需要处理不可能出现的变体（违反走查表“只能当作不可能发生的，不暴露给调用方”）。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足按类别处置与无不可能变体；b 迫使解析文本；c 混合职责并暴露不可能变体。
- 选择：a。
- 拒绝理由：b 无法稳定分类；c 混合不同操作的错误。
- 后果与风险：新增拒绝原因需同时更新枚举与用例；`InvalidCommand.reason` 只作文本说明。风险：调用方若只匹配字符串说明会漏掉其他变体，已在文档写明按枚举处置。
- 推翻条件：出现需要跨操作统一错误层级或结构化错误码的已确认需求。

### DQ13 运行组件报告与并发约定

- 候选：
  a. `RunReporter` 作为运行组件报告入口（请求交互、终态、清理完成、可中断、迟到结果、重复状态），Runtime 调用端口与通知观察者时，对方可同步调用 Runtime，调用方不需持锁，也不因重入而死锁（最简基线）
  b. Runtime 在持有内部锁时直接调用端口，要求端口不得回调
  c. 端口回调放入 Runtime 的内部队列，由单独的驱动循环处理
- 来源对照：Codex 的事件发送与线程句柄（E9、E11）；DeepSeek Harness 的运行实例控制（E21）；OpenCode 的事件总线（E33）；Claude Code 的 SDK 控制通道（E1、E2）。来源普遍存在“运行组件向运行时报告”的反向通道；来源无“端口调用不得重入”的契约条文，属于设计推导。
- 候选比较：a 端口实现、观察者与报告方可在回调中调用 `Runtime` 方法（用例 `probe_observer_reentering_runtime_sees_consistent_state`、`probe_observer_command_inside_on_item_is_delivered_nested`、`probe_respond_from_two_threads_settles_once`），报告经同一锁串行化，满足 R20；b 在锁内调用端口会在端口同步回调时死锁，且把“不得重入”变成调用方义务；c 引入队列与驱动循环，需求未要求且增加延迟与生命周期管理。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c。判据评价：a 满足可重入与不覆盖终态；b 存在死锁路径；c 无需求依据。
- 选择：a。
- 拒绝理由：b 锁内调用端口会死锁；c 引入额外调度设施且没有需求依据。
- 后果与风险：`RunReporter` 方法可从任意线程调用，同一运行后到的终态与清理不覆盖已记录状态；观察者在 `on_item` 中可读状态或提交命令，嵌套产生的条目可能在同一线程上再次送达，送达顺序不保证等于事件序号（契约头部写明）。风险：端口或观察者在回调中长时间阻塞会拖慢触发线程，契约要求观察者不得阻塞或耗时（A3）。
- 推翻条件：出现端口回调必须严格排序或隔离线程的已确认需求。

## 领域模型与对外契约

领域对象、存在理由与关系：

| 对象 | 存在理由 | 必要性 | 身份与生命周期 | 关系 | 命名依据 |
| --- | --- | --- | --- | --- | --- |
| 运行时 `Runtime` | 应用调用方创建、持有并关闭的对外对象 | 需求 F01、F08 | 由 `create` 创建，`close` 后进入 `Closed`；句柄在关闭后仍可查询报告 | 聚合会话、运行、交互请求与事件日志；持有四个提供方端口 | 按研究对象的名称命名，不称引擎或服务 |
| 会话视图 `SessionView` | 显示同一会话的活动运行、排队输入与清理占用 | 需求 F02、F07 | 按会话标识查询，随命令与报告变化 | 包含活动运行的 `RunId` 与排队 `InputId` 列表 | 按调用方看到的会话状态命名 |
| 运行 `RunView` | 显示一次运行的起止边界、终态与清理状态 | 需求 F01、F04 | 一次运行一个 `RunId`，由启动或排队转为运行的输入创建；终态与清理状态分别记录 | 关联会话、命令、输入；清理完成与终态分开 | 按“一次运行”命名，不称任务或作业 |
| 命令回执 `CommandReceipt` | 告诉调用方命令被接受或拒绝及其去向 | 需求 F01、F02、F04 | 每条提交命令分配 `CommandId`；回执是一次性返回值 | 接受时携带会话、运行与 `Disposition`；拒绝时携带 `Rejection` | 按命令的可见结果命名 |
| 输入 `InputId` | 标识排队输入、进入当前运行的输入与补充输入回复 | 需求 F02、F06、F07 | 接受时分配；排队输入转为运行时保留同一标识；可由 `Withdraw` 撤回 | 关联等待点（`WaitPointId`）、排队位置与后续运行 | 按调用方提交的输入单位命名 |
| 交互请求 `InteractionView` | 审批与补充输入的稳定标识、关联与状态 | 需求 F01、F06 | 创建后标识稳定；状态经 `Pending`、`TimedOutPending` 到 `Closed(InteractionOutcome)`，关闭后不再改变 | 关联会话、运行、工具调用或等待点；来源为 `InProcess` 或 `RecoveredFromDurable` | 按“等待裁决或补充信息的请求”命名 |
| 事件 `RuntimeEvent` / `LiveItem` | 事件日志用于回放与核对；实时条目用于订阅 | 需求 F03、F04、F08 | 日志中的事件一经写入不变，未被存储方保存的事件列在 `undurable`；实时条目可能重复或迟到 | 事件带作用域序号与 `(session, run, command)` 关联；实时条目可指向已有事件或运行 | 按“运行时的事件”命名，不预设已持久化；实时条目按“订阅收到的条目”命名 |
| 恢复报告 `RecoveryReport` | 重开后分别报告历史可读性与执行恢复 | 需求 F05 | `reopen` 调用时生成；不自动续跑 | 包含 `HistoryAvailability` 与 `ExecutionRecovery`；副作用为 `PendingEffect` | 按“恢复时报告的事实”命名 |
| 关闭报告 `CloseReport` | 分别报告资源清理与持久化关闭 | 需求 F04 | `close` 首次调用执行关闭步骤；之后调用只重新评估资源清理结果，持久化结果保持首次值 | 包含 `CleanupOutcome` 与 `PersistenceClose` | 按关闭的两个可观察结果命名 |
| 能力集合 `CapabilitySet` | 创建时指定并查询所用 Loop、Session、Tools、Model 能力 | 需求 F08 | `create` 时固定，生命周期内不变 | 由 `CapabilityEntry` 组成；提供方看到调用与释放 | 按调用方查询的能力列表命名 |

对外能力（角色对象与调用方看到的效果）：

- 创建入口：Runtime 由组合根构造，创建时需要提供方端口与能力集合；契约骨架的最简实现以 `MinimalRuntime::create(config, capabilities, ports)` 展示这一形状，目标 Crate 提供同形状的创建函数并返回实现 `Runtime` trait 的对象。`create` 不放进 `Runtime` trait：创建后才需要调用方持有操作面。
- 应用调用方：创建 Runtime（最简实现 `MinimalRuntime::create`，操作面为 `contract::Runtime` trait）；`capabilities` 查询能力集合；`send(Command)` 提交启动、继续、补充输入、撤回、中断、关闭命令并得到回执；`run`、`run_for_input`、`session`、`snapshot` 查询运行、输入与状态；`reopen` 得到恢复报告；`close` 关闭并得到报告。
- 前端与观察方：`subscribe(observer)` 订阅实时条目并得到 `SubscriptionId`；`unsubscribe` 取消订阅；`replay(after, limit)` 持久回放；`run`、`session`、`snapshot` 读取状态。
- 审批与补充输入提供方：`pending_interactions` 列出待答请求；`interaction` 读取单个请求；`respond` 返回决定、补充输入或撤回；`time_out` 由外部计时源触发超时标注。
- 能力提供方：`CapabilityProvider::invoked`、`released`。
- 持久存储方：`SessionHistoryStore::load_session`、`ExecutionClaimer::claim_execution`、`RecordSink::record`、`StoreCloser::close`（组合为 `DurableStore`）。
- 运行组件与后台工作方：`RunWorker::start`、`signal`；`RunReporter::request_interaction`（运行不存在、已终态或 Runtime 已离开 `Open` 时返回 `None`）、`report_terminal`、`report_cleanup_complete`、`report_interruptible`、`report_late_result`、`report_duplicate_state`。
- 观察与评价方：`telemetry` 读取 `TelemetryReport`；`replay` 读取持久事件。

公开类型、状态与终态：

- 标识与作用域：`SessionId`、`WriterId`、`InputId`、`CommandId`、`RunId`、`InteractionId`、`WaitPointId`、`ToolCallId`、`EventScope { Runtime, Session(SessionId) }`、`EventSeq { scope, number }`、`EventCursor`。
- 能力与配置：`CapabilityKind { Loop, Session, Tools, Model }`、`CapabilityEntry`、`CapabilitySet`、`RuntimeConfig { allow_parallel_sessions, capacity }`。
- 命令与结果：`Command { Start, Continue, Input, Withdraw, Interrupt, Close }`、`Disposition { Started, IntoCurrent, Queued, Withdrawn, InterruptRequested, Closing }`、`Rejection { RuntimeClosing, RuntimeClosed, InvalidCommand, WriterConflict, CapacityFull, ParallelNotAllowed, NoPreviousRun, NoInterruptiblePoint, UnknownRun, RunEnded, AlreadyStopping, UnknownInput }`、`CommandReceipt`、`CommandOutcome { Accepted, Rejected }`。`Command::Close` 与 `Runtime::close()` 执行同一关闭步骤，回执为 `Accepted { disposition: Closing }`，关闭报告经 `close()` 读取。
- 运行与关闭：`TerminalState { Succeeded, Failed, Interrupted }`、`CleanupState { Pending, Complete }`、`RunState { Running, Cancelling, Terminal }`、`RunView { run, session, command: Option<CommandId>, input, state, cleanup }`、`SessionView`、`RuntimeState { Open, Closing, Closed }`、`RuntimeSnapshot { state, undurable, sessions }`、`CleanupOutcome { Complete, TimedOut }`、`PersistenceClose { Closed, Failed, InProgress }`、`CloseReport`。
- 交互：`InteractionKind { Approval, SupplementalInput }`、`InteractionOrigin { InProcess, RecoveredFromDurable }`、`InteractionOutcome { Approval, Input, Cancelled }`（`Input` 在所属运行仍运行时作为当前输入，否则入队，会话空闲时随即启动下一轮；回复方用 `Reply::Cancel` 撤回审批或补充输入均得 `Cancelled`）、`InteractionStatus { Pending, TimedOutPending, Closed(InteractionOutcome) }`、`InteractionView`、`Reply { Approve, Deny, Input, Cancel }`、`ReplyRejection { UnknownInteraction, AlreadyClosed, Cancelled, KindMismatch }`、`ReplyOutcome { Closed(InteractionOutcome), NotEffective }`。
- 事件与订阅：`EventKind { InterruptAccepted, RunStarted, RunTerminal, CleanupCompleted, InteractionRequested, InteractionClosed, InputAccepted, InputQueued, InputWithdrawn, InputDiscarded, RuntimeClosing, RuntimeClosed }`、`RuntimeEvent`、`LiveItem { Event, Repeated, Late }`、`LiveObserver`（`on_item` 可能被多个线程并发调用）、`SubscriptionId`、`ReplayBatch`。
- 恢复与遥测：`HistoryAvailability { Readable, Missing, Corrupted }`、`PendingEffect`、`ExecutionRecovery { None, AtLeastOnce }`、`RecoveryReport`、`TelemetryItem`、`ExportOutcome { Exported, Lost }`、`MeasurementGap`、`TelemetryReport`。
- 端口：`CapabilityProvider`、`ReleaseCause { RunEnded, RuntimeClosed }`、`ExecutionId`、`ClaimOutcome { Retained, Released }`、`StoredExecution`、`StoredSession`、`SessionHistoryStore`、`ExecutionClaimer`、`RecordSink::record(&RuntimeEvent)`、`RecordOutcome { Stored, Failed }`、`StoreCloser`、`DurableStore`（四个能力的组合）、`WorkerSignal { Graceful, ForceStop, Cleanup }`、`RunAssignment { run, session, input, command: Option<CommandId> }`、`RunWorker`、`InteractionProposal`、`RunReporter`、`TelemetrySink`、`RuntimePorts`。

状态与终态：

- 运行：`Running` → `Terminal(Succeeded | Failed | Interrupted)` 一次；中断被接受后进入 `Cancelling`，再由运行组件报告终态；`cleanup` 从 `Pending` → `Complete` 一次（先于终态的报告不生效）。
- 运行时：`Open` → `Closing` → `Closed`；只有 `Open` 接受除 `Close` 外的命令。
- 交互请求：`Pending` → `TimedOutPending`（可选，仍待定可回复或撤回）→ `Closed(InteractionOutcome::{Approval, Input, Cancelled})`；`Closed` 不可再改。关闭 Runtime 时待答请求以 `Cancelled` 结束。
- 会话：`active` 至多一个 `RunId`；`cleaning` 在中断被接受后为真，在清理完成后为假；关闭时排队输入被丢弃。

关键流程：

1. 创建：`Runtime::create` 组装能力集合与端口，进入 `Open`。`capabilities()` 返回集合。
2. 提交启动或继续：检查关闭状态；`Continue` 在会话于本 Runtime 内从未有过运行时返回 `NoPreviousRun`；检查容量与并行限制（`CapacityFull`、`ParallelNotAllowed`）、写者（`WriterConflict`）；会话空闲则创建运行、发出 `RunStarted`、通知提供方调用并交给运行组件；会话有活动运行或在清理中则排队并发出 `InputQueued`，返回 `Queued`；写者冲突或超限返回 `Rejected`。
3. 提交补充输入：会话有活动运行且不在清理中则进入当前运行并发出 `InputAccepted`（`IntoCurrent`）；否则排队或创建运行。
4. 排队转运行：当前运行终态且不在清理中，或清理完成后，取队首输入创建后续运行并记录 `run_for_input` 关联。
5. 中断：未知运行返回 `UnknownRun`；已终态返回 `RunEnded`；已在取消中返回 `AlreadyStopping`；不可中断返回 `NoInterruptiblePoint`；接受则把运行置为 `Cancelling`、标记会话清理中、发出 `InterruptAccepted` 事件、向运行组件发 `Graceful`，宽限到期后发 `ForceStop` 与 `Cleanup`（最简实现宽限期为 0，在本次调用内依次发出三个信号）。
6. 运行组件报告（`RunReporter`）：`request_interaction` 在运行活跃且 Runtime 为 `Open` 时创建交互请求并发出 `InteractionRequested`，运行不存在、已终态或 Runtime 已离开 `Open` 时返回 `None` 且不发事件；`report_terminal` 记录终态、发出 `RunTerminal`、通知提供方释放，且不覆盖已有终态；`report_cleanup_complete` 在终态后记录清理完成、发出 `CleanupCompleted`、解除会话清理占用并启动排队输入（仅 `Open` 时）；`report_interruptible` 设置可中断标志；`report_late_result` 与 `report_duplicate_state` 只通知实时订阅者。
7. 回复交互：未知、已关闭（`AlreadyClosed`）、已取消（`Cancelled`）或类型不符（`KindMismatch`，不改变状态）返回 `NotEffective`；审批回复结束为 `InteractionOutcome::Approval`；补充输入回复结束为 `InteractionOutcome::Input { input }` 并记录等待点关联，所属运行仍在运行则发出 `InputAccepted`，否则入队并发 `InputQueued`，会话无活动运行且不在清理中时随即启动下一轮运行（该运行的 `command` 为 `None`，`RunStarted.command` 也为 `None`）；`Reply::Cancel` 对审批与补充输入均结束为 `InteractionOutcome::Cancelled`。结束时状态置为 `Closed(outcome)` 并发 `InteractionClosed`。`time_out` 只把待定请求标为 `TimedOutPending`。
8. 撤回：从排队中移除输入并发出 `InputWithdrawn`；找不到返回 `UnknownInput`。
9. 关闭（`send(Command::Close)` 与 `close()` 执行同一步骤，首次产生效果；`send` 回执为 `Accepted { disposition: Closing }`，关闭报告经 `close()` 读取）：首次调用进入 `Closing` 并发出 `RuntimeClosing`；待答交互请求以 `Cancelled` 结束并发出 `InteractionClosed`；排队输入被丢弃并发出 `InputDiscarded`；活动运行置为 `Cancelling` 并收到三个信号；进入 `Closed`、通知提供方释放并发出 `RuntimeClosed`；调用存储方 `close`。返回的报告给出此刻资源清理是否 `Complete` 与持久化结果；之后的调用不重复步骤，只重新评估资源清理结果。关闭中与关闭后的命令分别返回 `RuntimeClosing`、`RuntimeClosed`。
10. 重开：`reopen` 读存储方的 `StoredSession`；对每条未完成执行调用 `claim_execution`，报告 `AtLeastOnce { side_effects }`；历史可读性单独报告，不自动续跑。
11. 读取事件：每条事件写入内存日志，经 `RecordSink::record` 交给存储方并通知实时订阅者；存储方返回 `Failed` 或持久化已关闭时序号记入 `RuntimeSnapshot.undurable`，事件仍可经 `replay` 读取；`replay` 从游标之后返回批次与下一个游标；遥测经 `TelemetrySink::export` 导出，`Lost` 记为 `MeasurementGap`。

不变量：同一会话同一时刻至多一个活动运行；运行终态只出现一次；清理完成只报告一次且只在终态之后生效；交互请求进入 `Closed` 后不再改写，对它的回复返回不生效；已关闭运行时不再接受命令；事件序号按作用域严格递增；实时重复与迟到不写日志、不产生新运行或终态；端口、报告方与观察者在回调中可同步调用 Runtime 并重入，调用方不需持锁。

模块边界：核心只依赖抽象端口与相邻能力契约（`agent-core`、`agent-loop`、`agent-session`），不依赖 Loop 实现细节以外的 Runtime、CLI、HTTP 或具体 Provider；`contract-verification/AGENT-005-runtime/` 的最简实现不迁入 `crates/`。

配置：`RuntimeConfig { allow_parallel_sessions: bool, capacity: Option<usize> }` 由应用调用方在创建时给出；不提供其他配置项（宽限时长与超时不在契约中固定，见 DQ7、DQ6）。

提供方端口（边界外实现）：`CapabilityProvider`（`invoked`、`released`）、`DurableStore`（由 `SessionHistoryStore`、`ExecutionClaimer`、`RecordSink`、`StoreCloser` 组合）、`RunWorker`（`start`、`signal`）、`TelemetrySink`（`export`）、`LiveObserver`（`on_item`）。`RunReporter`（六个报告方法）由 Runtime 实现，随 `RunWorker::start` 交给运行组件。调用约定：同步调用、允许阻塞；端口、`RunReporter` 与观察者可从任意线程同步调用 Runtime 并重入，调用方不需持锁；观察者在 `on_item` 可读状态或提交命令，不得阻塞或做耗时处理，嵌套产生的条目可能在同一线程再次送达。

## 契约走查

### 对外操作

| 操作 | 角色想做的小事 | 对应需求 |
| --- | --- | --- |
| 创建入口（组合根；最简实现 `MinimalRuntime::create`）/ `Runtime::capabilities` | 创建运行时并查询所用能力集合 | F08-S1、F01-S1 |
| `Runtime::send(Start/Continue/Input/Withdraw/Interrupt/Close)` | 提交输入、撤回、中断与关闭命令 | F01-S1、S2、F02-S1—S5、F04-S1、S2、S6、F07-S1、S2 |
| `Runtime::run` / `run_for_input` / `session` / `snapshot` | 查询运行终态、清理状态、排队与活动槽 | F01-S1、S3、S5、F02-S1—S3、F04-S1、F07-S1、F08-S2 |
| `Runtime::input_origin` | 读取补充输入回复关联的等待点 | F06-S5 |
| `Runtime::pending_interactions` / `interaction` / `respond` | 读取审批与补充输入请求并回复 | F06-S1—S5 |
| `Runtime::time_out` | 标记带计时等待点超时为待定 | F06-S6 |
| `Runtime::subscribe` / `unsubscribe` | 订阅或取消实时条目 | F03-S3、S4、F04-S3 |
| `Runtime::replay` | 从游标读取持久事件 | F03-S1、S2、S3、F04-S3、F08-S3 |
| `Runtime::reopen` | 重开后读取历史可读性与执行恢复 | F05-S1—S5 |
| `Runtime::telemetry` | 读取遥测条目与测量缺口 | F03-S5、F08-S3 |
| `Runtime::close` | 关闭运行时并得到两份报告 | F04-S4、S5 |
| `RunReporter::request_interaction` | 运行组件发起审批或补充输入请求 | F01-S4、F06-S1、S2 |
| `RunReporter::report_terminal` / `report_cleanup_complete` | 运行组件报告终态与清理完成 | F04-S1、S3、S6、F08-S2 |
| `RunReporter::report_interruptible` | 报告运行是否可中断 | F04-S2 |
| `RunReporter::report_late_result` / `report_duplicate_state` | 报告迟到结果与重复状态 | F03-S4、F04-S3 |

### 返回值与错误

- `send` 返回 `CommandReceipt`：`Accepted { session, run, disposition }` 或 `Rejected(rejection)`；`Command::Close` 的回执为 `Accepted { session: None, run: None, disposition: Closing }`，关闭中重复发送仍是该回执，已关闭时为 `RuntimeClosed`，报告经 `close()` 读取。`RuntimeClosing`、`RuntimeClosed` 分别表示关闭中与关闭后；`InvalidCommand` 只用于空会话标识等非法命令；`WriterConflict { held_by }` 携带当前写者；`CapacityFull` 表示达到容量上限，`ParallelNotAllowed` 表示配置不允许跨会话并行；`NoPreviousRun` 表示 `Continue` 的会话在本 Runtime 内从未有过运行；`NoInterruptiblePoint` 表示运行不可中断；`RunEnded` 表示运行已终态，`AlreadyStopping` 表示中断已被接受；`UnknownRun`、`UnknownInput` 表示引用不存在。调用方按变体分支处置，不解析文本。
- `respond` 返回 `ReplyOutcome::Closed(InteractionOutcome)` 或 `NotEffective(ReplyRejection)`：`UnknownInteraction`、`AlreadyClosed`、`Cancelled`、`KindMismatch`。`KindMismatch` 不改变请求状态。
- `time_out` 返回 `Option<InteractionView>`；已 `Closed` 的请求保持不变。
- `request_interaction` 返回 `Option<InteractionView>`；运行不存在、已终态或 Runtime 非 `Open` 时为 `None`，不创建请求、不发事件。
- `subscribe` 只推送订阅之后的条目，不回放既有事件；`unsubscribe` 对未知订阅不做事。
- `reopen` 返回 `RecoveryReport`；没有存储记录时 `HistoryAvailability::Missing`；未完成执行经 `AtLeastOnce` 报告，每条记录都调用一次 `claim_execution`。
- `close` 返回 `CloseReport`；`resources` 为 `TimedOut` 表示该次调用返回时仍有运行未清理完成，再次调用会重新评估；`persistence` 为 `Failed { reason }` 时表示存储方报告失败，`InProgress` 只可能在首次关闭尚未返回时由重入调用看到。
- `replay` 返回 `ReplayBatch { events, next }`；没有更多事件时 `next` 为 `None`，游标之后不存在的事件不会出现。

### 公开类型

每个公开类型的构造方与读取方见“领域模型与对外契约”：输入类型与端口请求由调用方或运行组件构造；回执、视图、事件、报告由 Runtime 构造；`RuntimeEvent` 经 `RecordSink::record` 交给存储方并原样保存，重开后可重建。`Runtime` trait 只列操作，持有内部共享状态的类型实现它；端口 trait 由边界外实现并通过 `RuntimePorts` 注入。

### 调用方义务

- 应用调用方须为同一会话的写入使用稳定的 `WriterId`；不同标识视为不同写者，得到 `WriterConflict`。
- 应用调用方须在收到 `Queued` 后使用 `run_for_input` 或事件关联排队输入与后续运行；撤回只对仍在排队的输入有效。
- 应用调用方须通过 `run()`、`session()`、`replay()` 或订阅观察终态、清理完成与关闭进度；`send` 返回只表示命令被接受，不表示工作已完成。
- 审批与补充输入提供方须以 `InteractionId` 回复；`Approve`/`Deny` 只对审批请求有效，`Input` 只对补充输入请求有效；被 `KindMismatch` 拒绝后可改正重发。
- 运行组件须在终态后报告清理完成，才能解除会话清理占用并启动排队输入；报告可重复，重复不产生新事件；运行结束后到达的补充输入回复会排队并启动一轮没有原命令的运行（`command` 为 `None`）。
- 持久存储方须实现 `claim_execution` 的保留或释放结果；`close` 失败时返回原因。
- 实时观察者不得在 `on_item` 中阻塞或执行耗时操作；`on_item` 内可以读状态或提交命令，因此产生的条目作为之后的新条目到达，可能在同一线程上嵌套回调，观察者调用 Runtime 时不得持有自身的非重入锁；慢观察者不丢事件日志，但实时条目可能滞后。
- 时间相关约定：Runtime 不内置时钟；超时由外部计时源调用 `time_out`；取消的宽限期由实现决定（最简实现为 0），到期后实现发 `ForceStop` 与 `Cleanup`。
- 持久存储方须在 `record` 中返回 `Stored` 或 `Failed`；关闭后 Runtime 不再调用 `record`，新事件记入 `undurable`。
- 运行组件在运行不存在、已终态或关闭后调用 `request_interaction` 得到 `None`，不应期待请求被创建。
- 实时观察者的 `on_item` 可能被多个线程并发调用，观察者自行同步并保证不阻塞。

### 契约质量自检

按 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md) 逐项自检，结论与依据如下（证伪方法：只看签名、换实现、追问后果、追问时间）：

- R8 最小：`Command` 六个变体对应 F01、F02、F04（F06 的回复经 `Runtime::respond`，不另设命令）；`Continue` 以 `NoPreviousRun` 与 `Start` 区分；`Rejection` 每个变体都有生产者与用例（`ParallelNotAllowed` 由 F02-S4 覆盖，`CapacityFull` 由 F02-S5 覆盖，`AlreadyStopping` 由重复中断探针覆盖，`RunEnded` 与 `UnknownRun` 由 `probe_interrupt_unknown_and_ended_run_is_rejected` 覆盖，`NoPreviousRun` 由 `Continue` 探针覆盖）；`EventKind` 每个变体都能从命令、报告或关闭流程到达（`InputDiscarded` 由 F04-S4 覆盖，`InterruptAccepted` 由 F04-S1 的中断路径产生）；`LiveItem::{Repeated, Late}` 对应 F03-S4、F04-S3；`ReplyRejection` 每个变体在 `respond` 路径可达（`KindMismatch` 由 `probe_wrong_reply_kind_keeps_request_pending` 覆盖）；`RuntimeConfig` 两个字段对应 F02-S4、S5；端口 trait 各有独立实现者与角色；`DurableRecord` 及其无生产者的命令变体已删除，`RecordSink` 只接收 `RuntimeEvent`；`Timeout` 无使用者已删除，关闭时限由注释与 `CloseReport` 表达。没有为未确认未来需求预留的类型或变体（`Validation`、背压、传输协议均未建类型）。
- R9 领域对象站得住：对外操作面是契约骨架中的 `Runtime` trait，最简实现类型不进入使用方代码的依赖；对象按调用方在边界看到的事物命名（运行、会话视图、命令回执、交互请求、事件、恢复报告、关闭报告），内部 `Inner`、`RunRecord`、`SessionState` 不公开；边界外同词（“运行”在运行组件中是 `RunAssignment`，在契约中是 `RunView`）的对应关系在端口类型中写明。领域模型、契约、走查与用例名称一致。
- R15 一词一义：`Interrupt` 只指调用方请求的中断，接受后运行处于 `Cancelling`，拒绝为 `AlreadyStopping` 或 `RunEnded`；运行停止后的终态是 `TerminalState::Interrupted`；`Reply::Cancel` 只用于撤回交互请求，结束方式统一为 `InteractionOutcome`（`Cancelled` 也用于关闭 Runtime 时结束待答请求；回复结果、`InteractionStatus::Closed`、`InteractionClosed` 事件与关闭流程共用）；`Cleanup` 只指运行结束后的清理；`Close` 只指关闭 Runtime；`Withdraw` 只指撤回排队输入，关闭丢弃用 `InputDiscarded`。
- R16 名称说调用方的事：操作名为 `send`、`run`、`session`、`respond`、`replay`、`reopen`、`close`；枚举变体 `Queued`、`IntoCurrent`、`Started` 描述调用方看到的去向；接口不叫 `Port`、`Adapter`（`RuntimePorts` 只是端口的注入集合），不出现来源项目术语；端口以能力命名（`CapabilityProvider`、`DurableStore`、`RunWorker`、`RunReporter`、`TelemetrySink`）；事件类型 `RuntimeEvent` 不预设已被持久化，`undurable` 说明哪些未被保存。
- R17 选了就知道后果：`Disposition` 每个变体写明输入去了哪里以及是否产生新运行；`Command::Close` 与 `Runtime::close()` 执行同一步骤、回执与报告归属写明；补充输入回复在运行结束后的后果（入队、启动无原命令的运行、`command` 为 `None`）在 `InteractionOutcome::Input`、流程 7 与 `RunView.command` 中写明；`Rejection` 每个变体写明调用方可做什么（`CapacityFull` 与 `ParallelNotAllowed` 分开）；`InteractionOutcome` 每个变体写明结束方式与是否产生输入，`Closed`/`Cancelled`/`AlreadyClosed` 区分首次结束与之后回复；`TerminalState` 三个变体与 `CleanupState` 分开；`InteractionOrigin` 两个变体说明来源；`ClaimOutcome` 与 `RecordOutcome` 说明存储方的结果；关闭时排队输入（`InputDiscarded`）与待答请求（`Cancelled`）的结局在 `close` 注释与流程 9 写明。没有“并行”选项未说明归属的地方：`allow_parallel_sessions` 写明跨会话并行，同会话仍排队。
- R18 完成点与期限：`send` 返回是接受点，不是完成点；完成从 `run()`、`session()`、`replay()` 或订阅观察；`send(Command::Close)` 的回执只是接受点，关闭结果经 `close()` 读取，关闭回调中重入 `close()` 得到 `PersistenceClose::InProgress`（由探针覆盖）；`close` 同步返回报告，报告中的 `TimedOut` 表示调用返回时清理未完成，不表示清理已放弃，再次调用重新评估并保持首次持久化结果，首次关闭未返回时的重入调用得到 `PersistenceClose::InProgress`；`interrupt` 接受后终态与清理完成分别到达，宽限期由实现决定（可为 0），到期后发 `ForceStop` 与 `Cleanup`。超时由外部计时源调用 `time_out`；契约不承诺取消时延、关闭时限或超时自动结算。
- R19 接口按职责划分：`CapabilityProvider`（观察调用与释放）、`SessionHistoryStore`/`ExecutionClaimer`/`RecordSink`/`StoreCloser`（持久化的四类能力，`DurableStore` 只做组合、不新增方法）、`RunWorker`（执行与信号）、`RunReporter`（运行组件报告）、`TelemetrySink`（遥测导出）、`LiveObserver`（实时消费）各自只有一类实现者与一个变化原因；调用方与使用方代码只依赖 `Runtime` trait 的操作面；`RuntimePorts` 只做注入集合；`replay` 用值 `ReplayBatch` 返回一组事实。对照 Rust 标准库 `Read`/`Write` 与组合约束的做法。
- R20 回调与并发：端口、`RunReporter` 与观察者可从任意线程同步调用 Runtime 并重入，调用方不需持锁，也不因重入而死锁，同一运行的终态、清理与迟到结果不覆盖已记录状态；`LiveObserver::on_item` 同步调用，可读状态或提交命令，嵌套条目可能在同一线程再次送达，不同线程可能并发调用同一观察者，且实时条目不保证按序号送达，重要顺序看 `EventSeq` 与 `replay`；观察者不得阻塞或耗时，慢观察者不丢事件日志；契约不提供异步边界，同步实现可在端口方法内等待 I/O；用例 `probe_respond_from_two_threads_settles_once`、`probe_observer_reentering_runtime_sees_consistent_state`、`probe_observer_command_inside_on_item_is_delivered_nested` 验证并发与重入约定。
- R21 身份稳定，内部不外露：`RunId`、`InputId`、`InteractionId`、`EventSeq` 在 Runtime 生命周期内稳定；关闭不使查询方法失效，仅 `send` 返回 `RuntimeClosed`；公开类型不出现 `Inner` 或内部集合；`RunAssignment` 是边界外运行描述，不暴露内部 `RunRecord`。
- R22 前后一致：同一概念在契约骨架、使用方代码、用例与图中同名：`Interrupt` 在命令、拒绝、事件 `InterruptAccepted` 与信号中一致；无触发命令的运行在 `RunView.command`、`RunAssignment.command` 与 `RunStarted.command` 中一致为 `None`；`CleanupState` 与 `CleanupOutcome` 在运行视图和关闭报告中分别表示不同阶段的对象；`InteractionKind` 在 `InteractionView` 与 `InteractionProposal` 中同一类型，`InteractionOutcome` 在状态、回复与事件中同一类型；`InteractionOrigin` 在请求视图与提议中同名。事件 `InputQueued`、`InputAccepted`、`InputWithdrawn`、`InputDiscarded` 与 `Disposition` 名称对应。
- R23 示例说得通：使用方代码七段逐段在契约中找到对应方法，`contract-verification/AGENT-005-runtime/tests/caller_roles.rs` 原样编译运行通过；场景用例名带场景编号，用例调用与断言一致。

## 总体图与设计总图

由专职作图子代理绘制与修订，图源（`.excalidraw.md`）与导出（`.excalidraw.svg`）位于本目录。系统总体图画出边界外角色、对外对象、提供方端口与边界内组件；设计总图画出消费者、对外能力、关键流程、状态与终态、提供方端口。两图与本节的领域模型、公开类型、状态与关键流程逐项对应。

![AGENT-005 Runtime 系统总体图](design-system.excalidraw.svg)

![AGENT-005 Runtime 设计总图](design-overview.excalidraw.svg)

## 契约验证

契约验证代码位于 [`contract-verification/AGENT-005-runtime/`](../../../contract-verification/AGENT-005-runtime/)，包含契约骨架 `src/contract.rs`、最简实现 `src/minimal.rs`、端口桩 `src/stubs.rs`、使用方代码 `tests/caller_roles.rs`、场景用例 `tests/use_cases.rs`、探针用例 `tests/probes.rs` 与 `mutation-check.sh`。

- 场景用例：37 个，覆盖 F01-S1—S5、F02-S1—S5、F03-S1—S5、F04-S1—S6、F05-S1—S5、F06-S1—S6、F07-S1—S2、F08-S1—S3，用例名带场景编号（F04-S4 另含清理完成、持久化失败与关闭后重新评估的组合）。运行 `cargo test -p agent005-runtime-contract --locked` 全部通过。
- 探针用例：14 个，覆盖重复中断（固定期望 `AlreadyStopping`）、清理先于终态报告、旧回放游标复用、两个线程同时回复只结束一次、重复撤回、重复关闭结果一致、运行结束后到达的补充回复（含 `command` 为 `None` 与已终态请求返回 `None`）、回复类型不符保持待定、观察者在回调中读取状态、观察者在回调中提交命令并嵌套送达、无历史会话的 `Continue`、存储方写入失败进入 `undurable`、未知与已终态运行的中断拒绝（`UnknownRun`、`RunEnded`）、关闭回调中重入 `close()` 得到 `InProgress`。全部通过。
- 变异检查：`./contract-verification/AGENT-005-runtime/mutation-check.sh` 共 24 项变异，全部被用例发现（失败）。最简实现不是目标 Crate 的实现，不迁入 `crates/`。
- 契约评审：独立评审共三轮。首轮不通过（11 项阻断、7 项建议）；第二轮不通过（旧阻断全部关闭，新报 5 项阻断、7 项建议）；第三轮通过（阻断项 0，6 项注释建议已补齐）。逐轮回应见 [`design-revisions.md`](design-revisions.md)，审查原文见 [`contract-review.md`](contract-review.md)。

## 需求覆盖与追踪

| 需求 | 满足的设计问题 | 契约元素 | 用例 |
| --- | --- | --- | --- |
| F01 | DQ3、DQ6、DQ7 | `RunId`、`CommandReceipt`、`RunView`、`InteractionView`、`InteractionOrigin`、`RunStarted`/`RunTerminal` | 场景 F01-S1—S5 |
| F02 | DQ4、DQ3 | `Disposition`、`Rejection::{CapacityFull, ParallelNotAllowed, NoPreviousRun}`、`RuntimeConfig`、`SessionView`、`run_for_input`、`Withdraw` | 场景 F02-S1—S5、探针 `Continue` |
| F03 | DQ5、DQ11 | `EventScope`、`EventSeq`、`ReplayBatch`、`LiveItem`、`TelemetryReport`、`MeasurementGap` | 场景 F03-S1—S5 |
| F04 | DQ7、DQ10 | `Interrupt`、`RunState::Cancelling`、`WorkerSignal`、`TerminalState`、`CleanupState`、`CloseReport`、`InputDiscarded`、`RunReporter::report_terminal`、`report_cleanup_complete`、`report_late_result` | 场景 F04-S1—S6 |
| F05 | DQ8 | `RecoveryReport`、`HistoryAvailability`、`ExecutionRecovery`、`PendingEffect`、`DurableStore::claim_execution` | 场景 F05-S1—S5 |
| F06 | DQ6 | `InteractionId`、`InteractionKind`、`Reply`、`ReplyOutcome`、`InteractionOutcome`、`time_out`、`input_origin` | 场景 F06-S1—S6 |
| F07 | DQ9、DQ4 | `WriterId`、`Rejection::WriterConflict`、`SessionView.cleaning`、`Disposition::Queued` | 场景 F07-S1—S2 |
| F08 | DQ10、DQ11 | `CapabilitySet`、`CapabilityProvider`、`capabilities()`、`MeasurementGap`、`LiveItem::Late` | 场景 F08-S1—S3 |
| C01 | DQ1、DQ2、DQ10 | 端口 trait 与组合根注入；无具体 Provider 依赖 | `cargo clippy` 与依赖检查 |
| C02 | DQ2、DQ6、DQ13 | 无 stdin/stdout/退出调用；审批与补充输入经命令、事件与端口 | `caller_roles`、`probes` |
| C03 | DQ4、DQ7、DQ8、DQ11 | 不建调度算法、传输、恢复算法类型 | 契约骨架不含相关类型 |
| C04 | DQ11 | 只保留分层观察口径，无量化字段 | 契约骨架不含量化承诺 |

## 约束遵守

- 架构红线：`agent-runtime` 设计只依赖 `agent-core`、`agent-loop`、`agent-session` 的能力契约与抽象端口，不依赖 Loop 控制、Session 存储恢复、Context 投影、Tools 执行框架或具体 Provider（C01）；核心不读 stdin、不打印 stdout、不弹出终端审批、不调用 `process::exit()`（C02）；内部领域类型（`Inner`、`RunRecord` 等）不出现在公开类型、参数或错误中。
- 依赖方向：运行时通过 `RuntimePorts` 接收能力提供方、存储方、运行组件与遥测端口，组合根负责选择具体实现（C01）。
- 外部协议：契约不定义 Web 或手机端协议、不定义传输格式；持久存储端口只接收 `RuntimeEvent`（C03）。
- 费用与真实模型：契约验证不访问真实模型，不产生 API 费用。

## 外部依赖

- 内部契约：`agent-core`、`agent-loop`、`agent-session` 的公开类型与能力契约（用于组合根注入与能力集合命名）；当前契约骨架不直接引用它们的类型，以 `CapabilityEntry` 名字表达。
- 外部 crate：无。契约验证 crate 只使用标准库。
- 需要登记的依赖变化：实现阶段若引入异步执行器、序列化或传输依赖，按 `crates/README.md` 白名单与 ADR 流程处理；本次设计不新增。

## 未解决限制

- 最简实现无计时器、单锁串行，不验证真实并发与真实 I/O 阻塞行为；并发约定由契约文字与探针用例约束。
- 取消时延、关闭时限与超时自动结算均不承诺（F04、F06 边界，C04）。
- 慢消费者背压、可靠投递、公共事件外部传输与多写者冲突解决策略不在本次设计范围（F03、F07 边界与未纳入事项）。
- 跨进程恢复协议、恰好一次语义与副作用补偿不在本次设计范围（F05 边界）。
- 来源均无运行验证，设计只验证契约自洽与最简实现可运行，不等于真实实现满足需求。

## 后续待办

| 事项 | 来源 | 当前处置 | 重新纳入条件 |
| --- | --- | --- | --- |
| 组合调度效果评价 M01—M08 的执行 | C04、synthesis 两域评价 | 只保留分层口径 | 取得运行授权、基线与样本后 |
| 跨会话调度、全局容量与公平性 | E31、E40 局部机制 | 需求只要求结果可观察，设计只给 `RuntimeConfig` 两个开关 | 出现需要调度策略或公平性承诺的确认需求 |
| 超时自动结算与可配置超时 | E36、E41 语义不一致 | 只标待定，不结算 | 出现统一超时策略的确认需求 |
| 慢消费者背压与积压报告 | E13、E37 无机制证据 | 未建类型 | 出现背压或积压报告需求 |
| 公共事件可靠投递与外部传输 | F03 边界 | 未建类型 | 出现外部传输与可靠投递需求 |
| 写者释放与接管 | DQ9 假设 A4 | 写者不释放 | 出现写者生命周期管理需求 |
| 宽限计时与终态超时判定 | DQ7、DQ10 假设 A1 | 由运行组件或实现计时器触发 | 出现 Runtime 自行判定终态超时的需求 |

## 可被推翻的断言与验证场景

| 断言 | 对应验证场景或用例 | 推翻条件 |
| --- | --- | --- |
| 同一会话同时至多一个活动运行，新输入排到下一轮或被拒绝 | F02-S1、S2、F07-S2 | 出现同会话并行运行的确认需求 |
| 运行终态只出现一次，清理完成与终态分开观察 | F04-S1、S6、F03-S4 | 出现合并终态与清理的确认需求 |
| 已结算或已取消的交互请求不接受新的有效回复 | F06-S3、S4、探针重复回复与错类型回复 | 出现允许改写已结算结果的确认需求 |
| 超时只标为待定，不算结算 | F06-S6 | 出现超时自动结算的确认需求 |
| 恢复报告把历史可读性与执行恢复分开 | F05-S1、S2、S5 | 出现合并恢复报告的确认需求 |
| 旧任务的迟到清理不影响同标识新运行 | F08-S2 | 出现跨实例共享状态的确认需求 |
| 实时重复或迟到不产生新运行或第二次终态 | F03-S4、F04-S3 | 出现实时条目改变权威状态的确认需求 |
| 关闭丢弃排队输入并取消待答交互请求，不产生后续运行 | F04-S4 | 出现关闭后续跑排队工作的确认需求 |
| 存储写入失败不丢事件日志，序号进入 `undurable` | 探针 `probe_store_record_failure_is_visible` | 出现失败即拒绝后续事件的确认需求 |
| 关闭中与关闭后分别拒绝新命令，关闭报告分开资源清理与持久化 | F04-S4、S5 | 出现关闭后可重启或合并关闭报告的确认需求 |
| 端口、报告方与观察者在回调中可同步调用 Runtime 并重入，调用方不需持锁 | `probe_observer_reentering_runtime_sees_consistent_state`、`probe_observer_command_inside_on_item_is_delivered_nested`、`probe_respond_from_two_threads_settles_once` | 出现必须锁内调用或严格串行回调的确认需求 |
