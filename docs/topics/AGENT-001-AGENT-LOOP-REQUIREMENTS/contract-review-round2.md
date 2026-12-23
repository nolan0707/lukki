# 契约评审记录（第二轮）

> 独立契约评审（方案设计第 7 步，第二轮）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”“契约质量自检”“未解决限制”各节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪，并逐条核对第一轮 B1—B10，以当前代码与设计正文为准。

## 结论

不通过。

## 第一轮阻断项复核

- B1（R8）已消除：`AbandonCause` 只有 `WriteFailed / Cancelled / ModelFailed`（`contract.rs:427-431`），`Role` 只有 `User / Assistant / Tool`（`contract.rs:253-258`）；全仓检索无 `StreamIncomplete`、`Role::System`。
- B2（R9）已消除：`ToolGateway::check(&self, call) -> Result<(), RejectReason>`（`contract.rs:360`）承担未知工具、缺少执行入口与参数校验，`ToolDeclaration` 注释写明由 `check` 判定（`contract.rs:228-229`）；`is_unavailable()` 已删除；设计使用方代码改为 `read_only("read_file")`（`design.md:83`）。
- B3（R17/R20）已消除：`InputInboxFactory::open` 为每次运行打开独立队列（`contract.rs:400-402`、`minimal.rs:75`）；`InputInbox::dispose(rule)` 以形参 `rule` 为准（`stubs.rs:350-367`），`MemoryInbox::new()` 不再绑定规则；设计写明 `RunRequest::on_cancel` 为唯一来源（`design.md:212`，骨架文档 `contract.rs:406`）。
- B4（R20/R17）已消除：`Run::events(&self) -> Option<Events>` 第二次返回 `None`（`contract.rs:624-627`、`minimal.rs:23-25`），`Events` 不克隆（`contract.rs:640-643`）；设计 DQ4 写明单观察者与转发方式（`design.md:240`、`design.md:594`）。修复在 `design.md` 的对外能力声明里留下新的不一致，见 B11。
- B5（R22）部分消除：`Events` 声明为 `pub struct Events`（`design.md:391`）且 `source()` 返回 `&EventSource`（`design.md:436`）已与骨架一致；`design.md:372` 的 `events()` 声明仍与骨架不一致，并入 B11；`design.md:377` 的字段注释仍漏 `on_cancel`，见 S1。
- B6（R23）已消除：`CallOutcome::outcome()` 字符串表示已删除，设计改为 `matches!(..., CallOutcome::Rejected { .. })`（`design.md:53`）；`TurnEnd::Cancelled(CancelReport { .. })` 为合法的元组合结构体模式（`design.md:56-57`）；`read_only` 单参数（`design.md:83-84`）；`design.md:610` 的 R23 自检改为如实描述 `caller_roles.rs` 覆盖范围。模型提供方示例的新问题见 B12。
- B7（R15）已消除：`Cleanup` 分为 `Cleaned / NotReported / TimedOut`（`contract.rs:92-100`），`TimedOut` 只表示等待超时且可再等，`NotReported` 只表示运行已结束而收敛未报告（`contract.rs:97-99`、`design.md:571`）；`tests/probes.rs:105-126` 的等待超时用例断言 `TimedOut`。
- B8（R19）已消除：`TranscriptRead`（`derive`）与 `TranscriptWrite`（`begin_attempt`）分开注入（`contract.rs:372-380`、`design.md:492-496`）；DQ11 记录了 Rust 标准库 `Read`/`Write`、`Iterator`/`Extend` 的对照（`design.md:335`）。
- B9（R20）已消除：`ModelSource`、`ResponseSink`、`ToolGateway`、`TranscriptRead`、`TranscriptWrite`、`InputInbox`、`RetryPolicy` 均有线程、阻塞与并发约定（`contract.rs:309-311`、`320`、`355-357`、`372-377`、`397-399`、`410`）；设计 R20 自检（`design.md:607`）与异步接入说明（`design.md:198`、`design.md:656`）齐备。
- B10（R18）已消除：`Run::wait` 写明不设期限、取消不强制 `stream` 返回、可用 `wait_cleanup` 超时作为观察点（`contract.rs:633-634`），`ModelSource::stream` 写明调用方不提供期限（`contract.rs:309`），设计返回值与错误及未解决限制同步说明（`design.md:570`、`design.md:656`）。

## 阻断项

- **B11（R22 前后一致 / R23 示例说得通）** 设计对外能力声明把 `events()` 的返回类型写成 `Events`，与契约骨架、同文档的使用方代码和自检都不一致。
  - `design.md:372` 声明 `pub fn events(&self) -> Events;`；骨架是 `pub fn events(&self) -> Option<Events>`（`contract.rs:625`）。
  - 同一文档的观察者使用方代码写 `run.events().expect("唯一观察句柄")`（`design.md:118`），R23 自检写“构造器、`events()` 返回 `Option`、…”（`design.md:610`），契约走查与 DQ4 也写第二次 `events()` 返回 `None`（`design.md:232`、`design.md:594`）。
  - 调用方按 `design.md:372` 的字面类型写代码无法处理“已被取走”的情况；这是第一轮 B5 同类的正文—骨架签名不一致，未随 B4 的修复同步。

- **B12（R23 示例说得通）** 模型提供方使用方代码用无载荷写法产生 `ModelResult::Finished`，与同一文档的类型声明和契约骨架不符。
  - `design.md:68`：`Call(c) => { sink.delta("先读文件"); sink.call(c); ModelResult::Finished }`；`design.md:70` 同样写 `ModelResult::Finished`。
  - 设计自身声明 `pub enum ModelResult { Finished(ModelResponse), Cancelled, Failed(ModelError) }`（`design.md:467`），骨架一致（`contract.rs:349-353`）；`Finished` 是带 `ModelResponse` 载荷的元组变体，不能作为无参值返回。`design.md:573` 也把它当作无载荷名称来列举。
  - R23 要求使用方代码“参数与返回值类型相符”；提供方照抄该示例无法通过类型检查，也说不清长度上限标志与非零 token 用量从哪里提供。

- **B13（R17 选了就知道后果 / R22 前后一致 / R23 示例说得通）** 已提交失败尝试是否进入后续请求，正文没有决定，自检的声明与契约骨架、最简实现相反。
  - 需求把这一点列为未决事项：“失败但已提交的 Attempt 是否参与后续模型历史：来源未说明，登记为未决问题”（`requirements.md:241`），F03 的边界也明确不规定（`requirements.md:94`）。设计必须给出选择及其后果，或明确范围外。
  - 契约骨架提供 `TranscriptItem::FailedAttempt(String)`（`contract.rs:283`）；最简实现在失败尝试可写时提交它（`minimal.rs:603`），并在后续请求构造中把它作为 `Role::Assistant` 的内容加入（`minimal.rs:503-506`）。也就是说实现已经选了“进入后续请求”。
  - 设计正文没有任何一处说明这一后果（`design.md` 仅在 `design.md:111` 的用例注释提到 commit 后 `derive` 可读该失败尝试），而 R8 自检反而写“失败尝试是否进入后续历史未建机制，符合需求限定”（`design.md:600`）。自检陈述与骨架、实现相反；实现者按设计正文会得出“不进入后续请求”，按契约骨架和验证实现会得到相反结果。
  - 同一行自检还把 `Cleanup` 写成“两个变体”（`design.md:600`），而骨架有三个（`contract.rs:92-100`），属于同一段自检文字未随 B7 更新

## 建议项

- **S1（R22）** `design.md` 的几处说明未随第一轮修订同步：`design.md:377` 的 `RunRequest` 字段注释漏 `on_cancel`（`design.md:384`、`design.md:547` 有）；`design.md:600` 的 `Cleanup` 写成“两个变体”；`design.md:621` 仍写探针“未收敛时 `wait_cleanup` 超时返回 `NotReported`”，而 `tests/probes.rs:120-123` 与 `design.md:571` 都是 `TimedOut`。

- **S2（R22/R23）** `design.md:13` 仍写使用方代码“之后原样进入契约验证用例”，而 `tests/caller_roles.rs` 是按角色重写的（如 `driver` 只覆盖 `design.md:20-25` 的断言，观察者与取消发起方也做了简化）；建议改成“按角色改写进入”，与 `design.md:610` 的表述一致。

- **S3（R23）** `design.md:39-57` 的驱动方代码在 F02-S2/S3 断言之后复用同一个 `out` 做 F04/F05/F07 的断言（`design.md:52-57`），而该段没有为这些断言设置模型脚本或输入；按字面运行 `out.turns()[0].requests()[1]`、`out.turns()[1]` 都取不到。建议标明每段是独立场景，或按 `tests/use_cases.rs` 的写法分块。另外该块使用的 `resp()`、`model.script(...)`、`RetryPolicy::fixed(...)` 是设计稿的示意辅助，不在契约中，可加一句说明。

- **S4（R8/R22）** 设计“对外能力”与“端口”两节没有列出骨架里已有的 `TranscriptItem`、`DerivedHistory`、`HistoryError`、`WriteFailed`、`ModelErrorKind`、`CallId`、`TurnIndex`、`StepIndex`；R22 要求正文与骨架用同一套名称与表示，建议补齐或在端口节注明这些类型见骨架。

- **S5（R21）** `lib.rs` 用 `pub mod minimal` 暴露了 `RunShared`、`run_step` 等内部项（`contract.rs:615` 的 `Run` 字段为 `pub(crate)`，本身未外露），`CancelState` 也声明为 `pub struct`（`contract.rs:567`）而没有任何公开入口；建议把 `minimal` 改为 `pub(crate)`、`CancelState` 改为私有，避免内部结构成为可达的公开项。

- **S6（R19）** `LoopEvent`、`StepOutcome`、`TurnOutcome`、`RunOutcome` 同时有公开字段与逐项访问方法（如 `contract.rs:479-502`、`505-550`）。rubric 把“一组只读事实用值返回而不是逐项加方法”列为取向，建议只保留一种形式，避免调用方在字段与方法之间二选一。

- **S7（R20）** `TranscriptWrite` 的文档注释（`contract.rs:376-377`）只写“工作线程同步调用、可阻塞”，未像 `TranscriptRead`（`contract.rs:372`）那样写明多个运行可并发调用同一实现；`design.md:607` 已把两者并列声明可并发，建议在契约注释里对齐。`ResponseSink` 注释未写清是否允许 `delta`/`call` 被并发或重入（“同一线程同步调用”隐含串行），可补半句。

- **S8（R15/R17）** `CancelReport.cleanup`（`contract.rs:143-146`）在取消路径上只会是 `Cleaned` 或 `NotReported`，`TimedOut` 只出现在 `wait_cleanup` 的返回值里；设计“返回值与错误”（`design.md:571`）只说明了 `wait_cleanup` 一侧，建议在 `CancelReport` 或走查中写明该字段的取值集合与含义。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。caller_roles 1 + probes 5 + use_cases 40 = 46 个测试全部通过，与 `design.md:620-621` 记录一致。（注：`design.md:621` 对探针结果的文字描述仍是旧的 `NotReported`，见 S1；实际断言是 `TimedOut`。）
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 再恢复），未运行，因此本记录不声称已核实 `design.md:622`“9 项变异全部被用例发现”的结果。
- 本次评审没有运行其他命令。

阻断项总数：3；建议项总数：8。
