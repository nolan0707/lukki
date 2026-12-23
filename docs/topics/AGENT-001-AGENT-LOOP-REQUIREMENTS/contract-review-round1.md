# 契约评审记录

> 独立契约评审（方案设计第 7 步）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”两节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪。

## 结论

不通过。

## 阻断项

- **B1（R8 最小）** 无产生路径、无需求对应的公开变体。
  - `AbandonCause::StreamIncomplete`（`contract-verification/AGENT-001-loop/src/contract.rs:420`）：全仓检索只有定义处出现一次，`minimal.rs`、`stubs.rs`、全部用例均不产生、不匹配；`ModelResult`（`contract.rs:355-359`）也没有表达“流不完整”的输入，Loop 无路径发出该原因。删掉它不违反任何需求条目或判定场景。
  - `Role::System`（`contract.rs:266`）：`TranscriptItem`（`contract.rs:289-294`）没有系统项，Loop 构造 `RequestItem` 时（`minimal.rs:486-507`）永远不会产生 `Role::System`；没有任何用例或使用方代码使用它。需求 F02 未要求系统消息进入请求。

- **B2（R9 领域对象站得住）** 参数校验失败的归属与输入在契约中缺失，F04-S3 无法按契约实现。
  - 需求 F04-S3 要求“参数校验失败的调用转为错误结果，且没有工具执行”。契约里 `ToolDeclaration`（`contract.rs:229-260`）只有 `name / parallel / exclusive_key`，没有任何参数模式或校验入口；`ToolGateway`（`contract.rs:361-364`）只有 `declarations` 与 `execute`，入参 `CallBatch`（`contract.rs:366-368`）也没有校验接口。Loop 要在 `execute` 之前判定 `InvalidArguments`，但拿不到可判定的信息。
  - 最简实现用 `c.arguments.contains("\"invalid\"")`（`minimal.rs:727`）冒充校验，用例 F04-S3 也据此构造输入（`tests/use_cases.rs:413`），掩盖了契约缺项。设计“使用方代码”写的是 `ToolDeclaration::read_only("read_file", schema())`（`design.md:83-84`），骨架中 `read_only` 只收一个参数（`contract.rs:236`）。契约不足以指导实现。
  - 同一处还有 `is_unavailable()` 由 `!parallel && exclusive_key.is_none()` 反推（`contract.rs:257-259`），而不是由声明直接给出“缺少执行入口”这一状态；调用方直接构造字段即可得到构造器无法表达的组合。

- **B3（R17 选了就知道后果 / R20 回调与并发）** 同一个 `Loop` 并发启动多个运行时的输入归属未定义，按骨架会串到另一运行。
  - `Loop` 可克隆且 `start(&self, request)` 可多次调用（`contract.rs:586-599`），但 `LoopConfig.inbox` 是所有运行共享的单一 `Arc<dyn InputInbox>`（`contract.rs:582`）。`Run::submit_input`（`minimal.rs:23-33`）只调用 `self.inbox.push(input)`，`RunInput`（`contract.rs:58-61`）不带运行标识；两个运行的驱动循环都从同一 inbox `take(Boundary::Step/Turn)`（`minimal.rs:220-226`、`315-321`）。最小反例：同一 `Loop` 上 `start` 两次，向运行 A 提交 `RunInput::NextStep("A 的输入")`，运行 B 的下一边界领取会读到它。契约没有任何句子声明“一个 Loop 同时只允许一个运行”或输入按运行隔离。
  - 相关的规则源也不一致：`RunRequest::on_cancel(rule)`（`contract.rs:51-54`）与 `InputInbox::dispose(rule)`（`contract.rs:397`）两处都携带取消规则，但桩实现 `MemoryInbox::dispose` 忽略形参 `rule`，使用构造时自存的 `policy`（`stubs.rs:342-359`），`MemoryInbox::new(OnCancel::RetainUnstarted)` 强制每个 inbox 绑定一条规则。设计 DQ 决策也写“处置规则由 `RunRequest` 传入而不是写死”（`design.md:604`）。契约未说规则以哪一方为准。

- **B4（R20 回调与并发 / R17 选了就知道后果）** 多个观察者共享事件通道的行为未定义。
  - `Events` 派生 `Clone`，内部是 `Arc<Mutex<Receiver<LoopEvent>>>`（`contract.rs:625-636`），`Run::events(&self)` 每次返回同一接收端的新克隆（`contract.rs:613-615`、`minimal.rs:76-78`）。两次 `run.events()` 得到两个观察者后，`next` / `next_timeout` 互斥地争抢同一条通道（`contract.rs:630-635`），事件被分走而不是各自完整读到。F08-S1 对“观察者看到的顺序”的承诺在第二个观察者身上不成立。
  - 契约与设计均未写：一个 `Run` 允许几个观察者、每个观察者是否收到全量事件、慢观察者与另一观察者并发读取时谁会阻塞（持锁 `recv_timeout` 会阻塞另一方的读取）。DQ4 把“多观察者”列为自由选择，但没有给出选择后的后果。

- **B5（R22 前后一致）** 设计正文的对外类型声明与契约骨架不一致。
  - `design.md:383` 声明 `pub enum Events { /* 观察者读取句柄 */ }`，骨架是 `pub struct Events`（`contract.rs:626`）。
  - `design.md:427` 声明 `pub fn source(&self) -> EventSource;`，骨架返回 `&EventSource`（`contract.rs:483`）。
  - `design.md:534` 的 `RunRequest` 配置项只列“提示或恢复、最大 Turn 数、预算、重试策略”，`design.md:369` 的注释同样漏掉 `on_cancel`；骨架有 `on_cancel` 字段与构建方法（`contract.rs:17`、`51-54`），而自检 R17 又写“`OnCancel` 在 `RunRequest` 上配置”（`design.md:585`）。同一概念在正文、配置节与骨架里不一致。

- **B6（R23 示例说得通）** 设计的使用方代码不能按字面与契约对上，且自检的编译声明不实。
  - `design.md:53`：`assert_eq!(out.turns()[0].steps()[0].calls()[0].outcome(), CallOutcome::Rejected);`，但骨架 `CallOutcome::outcome()` 返回 `&'static str`（`contract.rs:202-209`），只能与 `"rejected"` 比较。
  - `design.md:56-57`：`TurnEnd::Cancelled { pending_inputs: ..., .. }` 使用结构体变体写法，骨架与 `design.md:410` 自身都声明为元组变体 `Cancelled(CancelReport)`（`contract.rs:146`）。
  - `design.md:83-84`：`ToolDeclaration::read_only("read_file", schema())` 两参数，骨架 `read_only(name: &str)`（`contract.rs:236`）。
  - `design.md:591` 自检称“使用方代码六段中的驱动方、观察者、取消发起方与模型提供方在 `tests/caller_roles.rs` 与 `tests/use_cases.rs` 中编译运行”，且 `design.md:13` 称使用方代码“原样进入契约验证用例”。实际 `tests/caller_roles.rs:8-59` 的 `driver`、`observer`、`canceller` 是重写的：`driver` 只保留 `design.md:20-25` 一段断言，`design.md:28-57` 的重试、恢复、输入、限制与取消断言均不在其中；`RunInput::next_step(...)`（`design.md:41`）在契约里是 `RunInput::NextStep(String)` 变体。该声明不能作为 R23 已通过的证据。

- **B7（R15 一词一义）** `Cleanup::NotReported` 合并了调用方处置不同的两种情形。
  - 设计自述“`NotReported` 只用于仅协作信号或超时”（`design.md:558`），即同一变体既表示“实现只发协作信号、清理永远不会报告”（F07-S5，`tests/use_cases.rs:788-805`），也表示“调用方的 `wait_cleanup` 超时、清理可能稍后完成”（`minimal.rs:43-56`）。前者再等也无结果，后者再次 `wait_cleanup` 可以转为 `Cleaned`（`minimal.rs:47-49` 会读到后来写入的 `cleanup`）。调用方看到同一个值后要做的事不同，契约与用例都没有区分依据。
  - 探针 `probe_wait_cleanup_times_out_when_not_converged`（`tests/probes.rs:105-126`）在根本没有发生取消的运行上调用 `wait_cleanup(10ms)` 也得到同一个 `NotReported`，说明该词还覆盖“运行尚未结束、无人要求清理”。

- **B8（R19 接口按职责划分）** 缺少 R19 要求的对照记录，且 `Transcript` 把读与写两类能力放在同一必须实现的 trait 中。
  - R19 要求“划分方式对照过目标语言标准库或官方指南里的同类做法，并记在来源对照中”。全文检索 `design.md` 的“标准库 / std / Read / BufRead”只在语言与依赖两行出现（`design.md:9`、`632`），DQ1—DQ11 的“来源对照”只列来源产品，没有任何标准库或官方指南的对照。
  - `Transcript`（`contract.rs:374-377`）要求同一实现者同时提供 `derive()`（读取投影）与 `begin_attempt()`（写入边界），设计只断言“各自只有一类实现者与变化原因”（`design.md:587`），没有论证读取与写入为何是同一变化原因；rubric 明确把“存储接口把元数据、追加、投影……”堆在同一必须实现集合列为不合格典型表现。

- **B9（R20 回调与并发）** 端口调用的线程、并发与慢/失败可见性约定没有落到契约上。
  - 骨架中只有三处文档注释（`contract.rs:10`、`542`、`601`），没有一处写 `ModelSource::stream`、`ToolGateway::execute`、`Transcript::derive/begin_attempt`、`InputInbox::take/dispose` 在哪个线程被调用、是否可被并发调用、可否阻塞、失败或慢处理时对方能看到什么。设计自检（`design.md:588`）只覆盖了 `ModelSource::stream` 在“工作线程同步调用”、`ResponseSink` 单线程使用和 `Events` 拉取。
  - 具体缺口：`LoopConfig` 的四个端口都是可跨运行共享的 `Arc<dyn ... + Send + Sync>`（`contract.rs:578-583`），两个运行并发时 `ToolGateway::execute`、`Transcript::begin_attempt` 可能同时被两个工作线程调用，契约未写提供方是否必须可重入/并发安全；`ResponseSink::delta/call` 返回 `()`（`contract.rs:327-330`），实现者做耗时或失败时模型提供方看到什么没有约定；不引入 async 运行时的理由只在 DQ1 的候选比较里隐含，契约与“未解决限制”未写需要异步的一方怎么接。

- **B10（R18 完成点与期限）** 可能无限等待的操作没有写期限与不承诺事项。
  - `Run::wait(&self) -> Arc<RunOutcome>`（`contract.rs:619`）没有任何期限或取消对它的作用说明，`ModelSource::stream`（`contract.rs:320-325`）的契约也不规定最迟何时返回；模型提供方一直不返回时 `wait` 永久阻塞。设计“未解决限制”（`design.md:634-640`）与契约走查（`design.md:586`）只写了“不承诺取消时延”，没有写 `wait` 无整体期限、调用方可否用 `wait_cleanup` 超时作为升级点、也无处说明调用方如何避免永久阻塞。R18 要求对“等待”写明期限由谁给出与不承诺什么，此处缺失。

## 建议项

- **S1（R15/R22）** 同一个“下一边界”的选择用了三套名字：`Boundary::{Step, Turn}`（`contract.rs:74-77`）、`InputTiming::{NextStep, NextTurn}`（`contract.rs:63-66`）、`RunInput::{NextStep, NextTurn}`（`contract.rs:58-61`）。`InputReceipt::Accepted(InputTiming)` 回告的去向与调用方刚提交的 `RunInput` 变体是同一信息，建议合并或说明差异。

- **S2（R17）** `RetryPolicy::decide(&self, failure, attempt: u32)`（`contract.rs:401`）没有说明 `attempt` 是刚失败的尝试序号还是下一次尝试序号，也没有说明 1 起还是 0 起；`FixedRetry { max }`（`stubs.rs:363-374`）把 `max` 当尝试上限用，`max: 2` 实测 2 次请求（`tests/use_cases.rs:663-681`），名字容易被读成重试次数。

- **S3（R16）** `InputInbox` 与来源 deepseek-harness 的 Inbox 同名（`design.md:197-199` 自述采用来源的 Inbox 做法），按 R16 应确认名称表达的是调用方意图而非来源术语；`EventSource::Loop` 也值得确认是否比“生命周期/控制”更准确。

- **S4（R9）** `TranscriptItem`（`contract.rs:289-294`）没有 `System` 项，而 `RequestItem` 带 `Role::System`（`contract.rs:266`），历史提供方无法提供系统消息。若系统提示由 Context 组装、不在本 Loop 范围，建议在契约中写明并在 `Role` 中只保留 Loop 实际产生的角色。

- **S5（R17）** `ToolDeclaration`（`contract.rs:229-234`）的字段公开，可构造 `parallel: true, exclusive_key: Some(..)` 等构造器不产生的组合；`exclusive_key` 的语义（与所有其他调用互斥，还是只与同 key 调用互斥）在设计正文与契约注释中都没有写，F04-S2 只靠用例注释说明。

- **S6（R22）** `CallOutcome::outcome()` 返回字符串名（`contract.rs:202-209`）与枚举变体并存，设计使用方代码还把它当枚举用（见 B6）；要么删掉这个字符串表示，要么在正文说明它是给外部协议用的稳定名。

- **S7（R18）** `wait_cleanup` 超时后再次调用的语义、以及 `Run::wait` 与 `RunFinished` 事件两条观察路径在事件通道被慢观察者积压时是否等价，建议在契约走查“返回值与错误”里补一句。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。1（caller_roles）+ 5（probes）+ 40（use_cases）= 46 个测试全部通过，与 `design.md:601-602` 记录一致。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令在执行时被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 并恢复），未运行，因此本记录不声称已核实 `design.md:603`“9 项变异全部被用例发现”的结果。
- 本次评审没有运行其他命令。
