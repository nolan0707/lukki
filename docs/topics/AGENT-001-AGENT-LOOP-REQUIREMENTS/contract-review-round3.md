# 契约评审记录（第三轮）

> 独立契约评审（方案设计第 7 步，第三轮）。只依据 `docs/rubrics/design-contract.md`、`contract-verification/AGENT-001-loop/` 的契约骨架、最简实现、端口桩与用例，以及 `design.md` 的“领域模型与对外契约”“契约走查”“契约质量自检”“未解决限制”各节（已对照 `requirements.md` 第 3 版）。按 R8、R9、R15—R23 逐项证伪，并逐条核对第二轮 B11—B13，以当前代码与设计正文为准。

## 结论

不通过。

## 第二轮阻断项复核

- B11（R22/R23）已消除：`design.md:389` 声明 `pub fn events(&self) -> Option<Events>;`，与骨架 `contract.rs:579`、观察者使用代码 `design.md:121` 及 R23 自检 `design.md:610` 一致。
- B12（R23）已消除：模型提供方使用代码改为 `ModelResult::Finished(ModelResponse { length_limited: false, tokens: 0 })` 与 `tokens: 42`（`design.md:69`、`73`），与 `ModelResult::Finished(ModelResponse)`（`contract.rs:350-354`）一致。
- B13（R17/R22/R23）已消除：新增 DQ12 选择“进入”（`design.md:344-356`），不变量 I3 写明失败尝试映射为 `Role::Assistant`（`design.md:532`），R8 自检改为“`TranscriptItem::FailedAttempt` 对应 DQ12”（`design.md:600`）；骨架提供该变体（`contract.rs:284`），最简实现提交（`minimal.rs:603`）并在请求构造中映射（`minimal.rs:503-506`）。

## 阻断项

- **B14（R19 接口按职责划分 / R8 最小）** `ToolGateway::declarations` 没有任何调用方，实现方被要求实现用不到的端口方法。
  - 骨架声明 `fn declarations(&self) -> Vec<ToolDeclaration>;`（`contract.rs:360`），但唯一的调用方 Loop 只调用 `check`（`minimal.rs:722`）与 `execute`（`minimal.rs:745`），从不读取声明；`grep "declarations("` 只命中桩实现本身（`tests/probes.rs:26`）与用例直接调用桩（`tests/use_cases.rs:404`）。设计“对外操作”表只列 `execute`（`design.md:563`），“返回值与错误”只列 `check` 与 `execute`（`design.md:574-575`）；DQ5 已决定由工具网关按声明调度，Loop 不参与调度（`design.md:246-258`）。
  - 删掉这个 trait 方法后 Loop 行为与全部判定场景不变（F04-S2 的用例断言的是桩的声明字段与批次数，可由工具执行方自己的固有接口持有），不违反任何需求条目。R19 明确写出“实现方不被要求实现用不到的方法”，R8 要求每个扩展点有独立使用方。

- **B15（R19 接口按职责划分 / R9 领域对象站得住 / R21 身份稳定，内部不外露）** `AttemptDraft` 无法由 crate 外的历史提供方构造，`TranscriptWrite` 端口在边界外不可实现。
  - `pub struct AttemptDraft { pub(crate) inner: Box<dyn DraftSink> }`（`contract.rs:382-384`），`DraftSink` 为 `pub(crate)`（`contract.rs:393`），`impl AttemptDraft` 只有 `commit` / `abandon`（`contract.rs:385-392`），没有公开构造入口、构造器或工厂。`TranscriptWrite::begin_attempt(&self) -> AttemptDraft`（`contract.rs:379-381`）由边界另一侧的 Session 适配器实现，该适配器既不能命名 `DraftSink`，也不能构造 `AttemptDraft`。
  - 设计“公开类型”明确写“`AttemptDraft` 由历史端口构造、Loop 提交或废弃”（`design.md:580`），与骨架矛盾。验证代码能编译只是因为 `src/stubs.rs` 与 `contract.rs` 同在一个 crate（`stubs.rs:279-310`），掩盖了外部实现者不可实现该端口的事实。R19 要求边界另一侧实现的每个接口可替换、可实现；R21 隐藏内部结构不能以取消公开构造路径为代价。

- **B16（R9 领域对象站得住 / R8 最小 / R22 前后一致）** 用户输入没有进入派生历史的写入路径，`TranscriptItem::User` 没有任何生产者，同一 Turn 后续 Step 的请求丢失先前的用户输入。
  - 最简实现只在当前 Step 构造请求时把输入临时追加为 `Role::User`（`minimal.rs:513-519`），`step_inputs` 在进入 `run_step` 时被 `std::mem::take`（`minimal.rs:335`）后即丢弃；提交内容只含 `Assistant`、`ToolResult`、`FailedAttempt`（`minimal.rs:603`、`798-801`、`854-857`、`979-983`），从未提交 `TranscriptItem::User`。全仓检索 `TranscriptItem::User` 只有 `contract.rs:289` 的访问器匹配与 `minimal.rs:495` 的读侧映射，没有任何构造点。
  - 后果：F01-S1 这类两 Step 的 Turn 中，第二个请求只含派生历史里的 `Assistant`/`ToolResult`，最初的 `RunRequest::new("检查")` 提示已不在请求中；next-step / next-turn 输入也只出现在其首个 Step 的请求里。设计 I3（`design.md:532`）、DR3（`design.md:157`）与“契约走查”只规定“提交成功的尝试内容进入派生历史”，没有决定用户输入是否、由谁、在何时写入历史，也没有说明它应当保留在后续请求中还是只进入一次。实现者按正文写不出唯一行为；`Role` 与 `TranscriptItem::User` 的存在反而暗示用户输入应可持久化。R9 要求领域模型、类型与关键流程相互一致、足以指导实现。

- **B17（R8 最小）** `ModelErrorKind` 的三个变体与 `ModelError.kind` 字段没有需求或使用对应。
  - `ModelErrorKind::{Transport, RateLimit, Server, Protocol}`（`contract.rs:126-131`）与 `ModelError.kind`（`contract.rs:121`）全仓检索只有桩构造时使用 `Server`（`stubs.rs:73`）；Loop 只读 `err.retryable`（`minimal.rs:561`）与 `err.message`（`minimal.rs:603`），全部用例与探针都不读 `kind`。`Transport`、`RateLimit`、`Protocol` 从未被构造或匹配，删掉它们或整个 `kind` 字段不违反任何需求条目与判定场景（F06 的重试判断已由独立的 `retryable` 承载）。
  - 设计正文只在“公开类型”列举了名称（`design.md:580`），没有任何设计问题、后果说明或用例把四种分类对应到可观察结果；R8 自检却宣称“无未使用类型或变体”（`design.md:600`）。这与第一轮 B1 的同类缺陷一致。

- **B18（R23 示例说得通）** 使用方代码有两处与同一文档自身的类型不符。
  - `design.md:25`、`design.md:32` 写 `model.requests[1]`、`model.requests[0] == model.requests[1]`；同一文档的模型提供方实现写 `self.requests.lock().unwrap().push(request.clone())`（`design.md:65`），说明 `requests` 是 `Mutex` 包装，不能直接下标索引。调用方按字面读不出该断言如何成立。
  - `design.md:127` 写 `EventKind::AttemptAbandoned { cause, .. } => assert_ne!(cause, &AbandonCause::WriteFailed)`；`cause` 按值绑定为 `AbandonCause`（该枚举未实现 `Copy`），右侧是 `&AbandonCause`，`assert_ne!` 需要 `AbandonCause: PartialEq<&AbandonCause>`，骨架中并不存在。R23 要求“参数与返回值类型相符”；前两轮对同一节示例中的契约类型不符均按阻断处理（第一轮 B6、第二轮 B12）。`design.md:13` 的“不保证编译”不改变示例必须能按字面读通的要求。

## 建议项

- **S1（R22）** 设计“公开类型”（`design.md:580`）未列骨架已有的 `RequestItem`（`contract.rs:261`），`Role` 只在“调用方义务”（`design.md:591`）出现；建议补齐或在端口节注明。

- **S2（R23）** 工具执行方使用代码（`design.md:84-90`）只写了 `declarations` 与 `execute`，漏掉 trait 必须实现的 `check`（`contract.rs:361`）；历史与输入提供方使用代码（`design.md:99-112`）在 `impl` 块内用带分号的 trait 签名做提纲。建议标成“端口签名提纲”或补全 `check` 等必需方法。

- **S3（R20）** `RetryPolicy` 注释（`contract.rs:411`）只写“工作线程同步调用”，未像 `TranscriptWrite`（`contract.rs:377-378`）那样写明多个运行可并发调用同一实现；`RetryPolicy` 经 `Arc` 放入 `RunRequest`，跨运行共享时会被并发调用。`Events` 是唯一句柄但本身可共享引用，`next_timeout` 在持锁期间 `recv_timeout` 会阻塞另一并发读取者，建议写明单读取者约定。

- **S4（R8/R21）** 骨架暴露了一些设计“对外能力”未提及的辅助方法，其中 `RunEnd::from_turn`（`contract.rs:163-172`）只被最简实现使用（`minimal.rs:391`），是内部聚合逻辑而非调用方能力；`ModelResponse::ok/limited/with_tokens`、`ModelRequest::last_role/contains`、`TranscriptItem::text`、`CallOutcome::call` 多用于用例与桩。建议把 `RunEnd::from_turn` 移入最简实现，其余说明为公开辅助。

- **S5（R17/R23）** DQ12 的后果“失败尝试在 `derive` 后映射为 `Role::Assistant` 进入下一次请求”（`design.md:355`、`532`）没有用例或探针断言这一映射；F03-S2 只检查派生历史里存在该消息（`tests/use_cases.rs:325-330`）。建议补一个构造后续请求的断言，或注明验证只覆盖到提交可读。

- **S6（R23）** 观察者示例（`design.md:124-128`）对非 `Copy` 的 `ev.kind` 按值匹配并在其他分支使用 `ev.seq`、`ev.clone()`，建议改为 `match &ev.kind`，并把 `cause` 断言按 B18 修正好后同步。

- **S7（R9）** `TranscriptRead::derive` 的失败路径没有用例或探针触发；最简实现丢弃 `HistoryError` 并转为 `LoopFailure::Internal("derive failed")`（`minimal.rs:464-487`），设计“返回值与错误”未说明驱动方此时看到的终态。建议写明并补探针。

- **S8（R22）** “契约质量自检”的 R8（`design.md:600`“无未使用类型或变体”）与 R23（`design.md:610`“使用方代码六段与契约骨架逐项对应”）需在 B17、B18 修复后同步，避免自检陈述再次与骨架相反。

## 可执行证据

- `cargo test -p agent001-loop-contract --locked`：通过。caller_roles 1 + probes 5 + use_cases 40 = 46 个测试全部通过（另有 0 doc-tests），与 `design.md:620-621` 记录的 40 个场景用例、5 个探针用例一致。
- `cargo clippy -p agent001-loop-contract --all-targets --locked -- -D warnings`：通过，无警告。
- `./contract-verification/AGENT-001-loop/mutation-check.sh`：未复现。该命令被运行环境的自动模式分类器拒绝（脚本会临时改写 `src/minimal.rs` 再恢复），未运行，因此本记录不声称已核实 `design.md:622`“9 项变异全部被用例发现”的结果。
- 本次评审还做了只读检索：`declarations(`、`TranscriptItem::User`、`ModelErrorKind`/`.kind`/`retryable` 及设计引用行号，结果已写入上面对应条目的依据。

阻断项总数：5；建议项总数：8。
