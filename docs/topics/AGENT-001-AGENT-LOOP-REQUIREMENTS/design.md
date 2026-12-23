# 方案设计

> 以冻结的需求基线（`requirements.md` 第 3 版）为输入。步骤与细则见 [`../../workflow/design.md`](../../workflow/design.md) 与 [`../../workflow/contract-verification.md`](../../workflow/contract-verification.md)，验收标准见 [`../../rubrics/design-process.md`](../../rubrics/design-process.md) 与 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md)。修订历史与审查回应见 [`design-revisions.md`](design-revisions.md)。

## 目标与非目标

- 目标：定义 `agent-loop` 的公共契约与实现边界，使驱动方能发起一次循环运行、提交 next-step 或 next-turn 输入、观察事件并取得按 Turn 与 Step 组织的结果；模型、工具、历史与输入作为注入端口，Loop 只负责循环控制。
- 非目标：不实现模型协议与传输、Tools 注册与执行框架、Context 组装与压缩、Session 存储与恢复、Runtime 命令与审批；不设计多 Agent、工作流编排或调度算法；不提供 async 运行时、CLI 或 HTTP。
- 语言与依赖：Rust 1.100.0，只使用标准库与工作区内部契约；不访问网络，不调用真实模型。

## 使用方代码

按角色最想写的样子写，契约尚不存在，不保证编译；判定场景编号与 `requirements.md` 一致；契约验证时按角色改写为可编译代码（`tests/caller_roles.rs`），判定断言保留在 `tests/use_cases.rs`。示例中的 `resp()`、`model.script()`、`RetryPolicy::fixed()` 是设计稿的示意辅助，不在契约中；每个 `// F…` 块是独立场景，`out` 指该场景自己的运行结果。

```rust
// 驱动方（F01、F02、F04、F05、F06、F07）
fn driver(loop_: &Loop, model: &ScriptedModel) {
    // F01-S1、F05-S1：第一次响应含工具调用，第二次不含
    model.script([resp().call("read_file", "{}"), resp().text("完成")]);
    let run = loop_.start(RunRequest::new("检查 a.rs").max_turns(4));
    let out = run.wait();
    assert_eq!(out.turns.len(), 1);
    assert_eq!(out.turns[0].steps.len(), 2);
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoToolCalls));
    assert_eq!(model.requests()[1].last_role(), Role::Tool);

    // F01-S2、F06-S1：可重试错误后成功，Step 数为 1，尝试数为 2，请求相同
    model.script([resp().retryable("rate_limit"), resp().text("ok")]);
    let out = loop_.start(RunRequest::new("继续").retry(RetryPolicy::fixed(3, ms(10)))).wait();
    assert_eq!(out.turns[0].steps.len(), 1);
    assert_eq!(out.turns[0].steps[0].attempts, 2);
    assert_eq!(model.requests()[0], model.requests()[1]);

    // F01-S5：没有输入也没有后续工作，Turn 以零 Step 结束
    let out = loop_.start(RunRequest::resume()).wait();
    assert_eq!(out.turns[0].steps.len(), 0);
    assert_eq!(out.turns[0].end, TurnEnd::Completed(Stop::NoWork));

    // F02-S2、S3：next-step 进下一 Step，next-turn 只进下一 Turn
    // （独立场景：模型脚本的首个响应挂起，两次提交发生在首个请求已发出之后、首个响应返回之前；脚本先返回工具调用，再返回无工具调用的完成响应，脚本耗尽后按无工具调用完成下一轮）
    let run = loop_.start(RunRequest::new("开始"));
    assert_eq!(run.submit_input(RunInput::NextStep("先只读".into())),
               InputReceipt::Accepted(InputTiming::NextStep));
    assert_eq!(run.submit_input(RunInput::NextTurn("以后总结".into())),
               InputReceipt::Accepted(InputTiming::NextTurn));
    let out = run.wait();
    assert!(out.turns[0].requests[1].contains("先只读"));
    assert!(!out.turns[0].requests[1].contains("以后总结"));
    assert!(out.turns[1].requests[0].contains("以后总结"));

    // F04-S3：无效调用转错误结果且不执行（独立场景：模型脚本返回非法调用）
    let out = loop_.start(RunRequest::new("再查")).wait();
    assert!(matches!(out.turns[0].steps[0].calls[0], CallOutcome::Rejected { .. }));
    // F05-S4：max_turns(1) 且下一轮有输入时，新增零 Step Turn 以 MaxTurns 结束
    // （模型脚本在下一轮输入提交前挂起，Turn 0 未结束）
    let run = loop_.start(RunRequest::new("改用").max_turns(1));
    run.submit_input(RunInput::NextTurn("下一轮".into()));
    let out = run.wait();
    assert_eq!(out.turns.len(), 2);
    assert_eq!(out.turns[1].end, TurnEnd::Limited(LimitKind::MaxTurns));
    // F05-S5、S6：预算与长度限制各自在达到时结束，见 tests/use_cases.rs

    // F07-S1：驱动方在结果里看到取消终态与输入处置
    // （独立场景：模型脚本挂起，取消后以 Cancelled 结束）
    let run = loop_.start(RunRequest::new("长任务"));
    run.cancellation().cancel();
    let out = run.wait();
    assert!(matches!(out.turns.last().unwrap().end,
        TurnEnd::Cancelled(CancelReport { pending_inputs: PendingInputs::Retained { .. }, .. })));
}
```

```rust
// 模型提供方（F02、F03、F04、F06）
impl ModelSource for ScriptedModel {
    fn stream(&self, request: ModelRequest, sink: &mut dyn ResponseSink, cancel: &Cancellation) -> ModelResult {
        self.requests.lock().unwrap().push(request.clone());   // F02-S1：观察实际收到的请求
        match self.next_script() {
            Fail(f) => ModelResult::Failed(f),                 // F06：带 retryable 分类
            Call(c) => { sink.delta("先读文件"); sink.call(c);
                         ModelResult::Finished(ModelResponse { length_limited: false, tokens: 0 }) }
            Text(t) => { if cancel.is_cancelled() { return ModelResult::Cancelled }
                         sink.delta(&t);
                         // length_limited 标明是否因长度上限结束；tokens 是本次响应实际用量
                         ModelResult::Finished(ModelResponse { length_limited: false, tokens: 42 }) }
        }
    }
}
// F02-S1：请求发出后到达的输入不出现在该请求
// F03-S3：被废弃的内容不出现在后续请求
// F06-S2：重试等待中取消后，该请求不再到达（requests 长度不增）
```

```rust
// 工具执行方（F04、F07）
struct ProbeTools { /* declarations: read_only("read_file"), exclusive("write_file", "fs") 等，由实现自行持有 */ }
impl ToolGateway for ProbeTools {
    fn check(&self, call: &ToolCall) -> Result<(), RejectReason> {
        if call.name == "ghost" { return Err(RejectReason::Unavailable); }
        match self.declarations.iter().find(|d| d.name == call.name) {
            None => Err(RejectReason::UnknownTool),
            Some(_) if call.arguments != "{}" => Err(RejectReason::InvalidArguments),
            Some(_) => Ok(()),
        }
    }
    fn execute(&self, batch: CallBatch, cancel: &Cancellation) -> BatchSettlement { /* ... */ }
}
// F04-S1：两个只读调用并发覆盖区间重叠，结果仍按模型调用顺序
// F04-S2：exclusive 调用与同批其他调用不重叠（在 execute 内按声明调度，Loop 不读声明）
// F04-S7：长度截断批未送达（execute 未被调用）
// F07-S2、F07-S6：半截调用未送达；已启动调用收敛，未启动调用未执行
```

```rust
// 历史与输入提供方（F02、F03、F07）——以下为端口签名提纲，完整实现见 src/stubs.rs
impl InputInboxFactory for Provider {
    fn open(&self) -> Arc<dyn InputInbox>;             // 每次运行打开独立队列
}
impl InputInbox for Provider {
    fn push(&self, input: RunInput);
    fn take(&self, at: Boundary) -> Vec<RunInput>;   // Loop 在 Step/Turn 边界领取
    fn dispose(&self, rule: OnCancel) -> PendingInputs; // Clear / RetainUnstarted
}
impl TranscriptRead for Provider {
    fn derive(&self) -> Result<DerivedHistory, HistoryError>;   // F02-S6：请求读取的派生历史
}
impl TranscriptWrite for Provider {
    fn begin_attempt(&self) -> AttemptDraft;                    // 提交/废弃边界；AttemptDraft::new 传入实现 `DraftSink` 的接收器
}
// F02-S2/S3：在 derive 结果里看到输入进入了哪个请求
// F03-S1/S2：commit 成功后 derive 可读该消息或失败尝试
// F03-S3：commit 返回 WriteFailed，之后 derive 无该内容
```

```rust
// 观察者（F01、F03、F05、F07、F08）
fn observer(run: &Run) {
    let events = run.events().expect("唯一观察句柄");
    let mut terminal = None;
    while let Some(ev) = events.next_timeout(Duration::from_millis(100)) {
        match &ev.kind {
            EventKind::TurnStarted { .. } | EventKind::StepStarted { .. } => record(ev.turn, ev.step),
            EventKind::Delta { .. } => { record(ev.seq); slow_work(); }   // F08-S3：慢处理
            EventKind::AttemptAbandoned { cause, .. } => assert_ne!(cause, &AbandonCause::WriteFailed),
            EventKind::RunFinished { .. } => terminal = Some(ev.clone()),           // 终态后仍可能迟到
            _ => {}
        }
    }
    // F08-S1：同一来源的 seq 单调；不推断模型流与工具之间的先后
    // F08-S2：终态之后的迟到事件不改变 terminal
}
```

```rust
// 取消发起方（F07）
fn canceller(run: &Run) {
    let c = run.cancellation();
    assert_eq!(c.cancel(), CancelReceipt::Accepted);        // F07-S1：接受与终态分开
    match run.wait_cleanup(Duration::from_secs(2)) {
        Cleanup::Cleaned => {}                              // F07-S3：已启动调用收敛后报告
        Cleanup::NotReported => {}                          // F07-S5：仅协作信号，清理未报告
        Cleanup::TimedOut => {}                             // 运行尚未结束，可再次等待
    }
    assert!(matches!(run.wait().end, RunEnd::Cancelled(_)));
}
```

## 设计要求与设计问题

### 设计要求

- **DR1（F01）**：一次运行按 Turn 顺序返回结果；每 Turn 给出 Step 序列与每 Step 的尝试次数；重试只增加尝试数；Turn 可零 Step 结束并带原因；事件给出 Turn 起止与 Step 边界。
- **DR2（F01-S4）**：Step 是否为公共类型是实现选择；若公开，结果与事件一致。
- **DR3（F02、P07）**：请求在发出时冻结，运行中输入只进入后续边界；每次请求读取历史与输入提供方的派生历史；Loop 不用输入改写已发请求。
- **DR4（F02-S4/S5、C03）**：取消时输入按策略清空或保留，结果对驱动方可见；未被读取的输入由历史与输入提供方观察。
- **DR5（F03）**：每次尝试以提交或废弃收尾；提交事件发布时历史已可读；写入失败只能废弃，废弃内容不进入后续请求。
- **DR6（F04）**：并行或顺序由工具声明决定；无效调用转错误结果且不执行；结果按模型调用顺序全量回送；普通失败回送继续，不可恢复或调度失败结束 Turn；长度上限本批不执行。
- **DR7（F05）**：结束原因互斥可区分：完成（无工具调用、整批要求终止、无工作）、限制（最大 Turn 数、预算、长度）、失败（模型或工具）、取消；部分工具要求终止时继续；整批判定在结算后。
- **DR8（F06）**：可重试失败在原 Step 内以相同请求重试；等待可取消；耗尽或被拒绝时失败；次数与退避不写成通用常量。
- **DR9（F07）**：取消分接受、终态、清理；已启动调用收敛后才报完成；安全前缀可读、无半截调用提交或启动；输入处置可观察；只协作的实现允许清理未报告。
- **DR10（F08）**：事件按来源保序、无跨来源顺序承诺；终态不被慢观察者阻塞；终态后迟到事件不改变结果。
- **DR11（C01）**：只依赖 `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context` 的契约；模型、工具、历史与输入由组合根注入。
- **DR12（C02）**：不读 stdin、不打印 stdout、不弹审批、不调用 `process::exit()`；线程、阻塞与回调约定写入契约。
- **DR13（C03）**：不感知前端；审批、API 调用与输入持久化在 Loop 之外。
- **DR14（不变量）**：任何失败、取消或异常路径都有终态并清理活动状态；工具结果先入历史再影响下一请求；失败或废弃尝试的内容不进入派生历史。

### 设计问题

| 问题 | 服务的需求 | 合格判据 | 硬约束 | 可自由选择 |
| --- | --- | --- | --- | --- |
| DQ1 运行入口与并发模型 | F01、F06、F07、F08 | 提交、取消、读事件与等结果可同时发生；观察者不阻塞终态 | C02 | 线程数量与结果返回形式 |
| DQ2 输入队列所有权与提交接口 | F02、F07-S4、C03 | next-step 与 next-turn 分类；清空或保留可观察；提供方观察未读输入 | F02 观察主体 | 存储形态与是否跨运行 |
| DQ3 Turn、Step、Attempt 公开范围 | F01 | 驱动方数 Step 与尝试；观察者看边界 | — | 标识格式与是否公开 Attempt |
| DQ4 事件通道与交付承诺 | F03、F08 | 终态不等观察者；按来源有序；允许迟到；不承诺可靠投递 | — | 多观察者、缓冲与推拉方式 |
| DQ5 工具批次与并行规则归属 | F04 | 声明驱动、互斥屏障、结果顺序、无效调用不执行、结算先于下一请求 | — | 由谁调度 |
| DQ6 长度截断后的行为 | F04-S7、F05-S6/S7 | 本批不执行与终态可区分 | — | 结束还是继续、续写策略 |
| DQ7 取消表示与分层 | F07 | 接受、清理、未报告可区分 | 相邻 Tools 只提供协作取消时不得假装强制 | 是否提供宽限 |
| DQ8 重试扩展点位置 | F06 | 同请求重发、原 Step、等待可取消、耗尽即失败、无内置常数 | — | 默认策略与退避来源 |
| DQ9 错误与终态类型 | F04-S6、F05、F07 | 变体互斥，调用方只看变体即可处置 | — | 载荷 |
| DQ10 模型端口归属 | F02、F03、F06、C01 | 请求按值冻结、流回调约定、失败可分类 | `agent-model` 尚无冻结契约 | 端口方法命名 |
| DQ11 历史与输入端口归属 | F02-S6、F03、C01 | 派生历史可读、提交与废弃边界、可替换实现 | 不与 Context 尝试语义冲突 | 端口方法命名 |
| DQ12 已提交失败尝试是否进入后续请求 | F03-S2、F02 | 失败尝试提交后在下一次请求中可观察，或明确不进入 | 需求 F03 边界不规定，必须给出选择 | 进入或不进入、映射为何种角色 |
| DQ13 用户输入进入历史的时机 | F02、F03 | 下一 Step/请求能看到先前用户输入；输入与提交/废弃边界一致 | 不丢失同一 Turn 后续 Step 的上下文 | 写入时机与项顺序 |

## 决策记录

以下决策的候选比较以需求编号（F/C）与本质推导为主要依据；涉及来源事实时引用 `evidence.md` 的证据编号，未进入证据索引的来源笔记在句中标明。假设登记在“未解决限制”。

每个设计问题的“来源对照”按来源列出实际做法与证据编号，并写明采用、调整或拒绝及对照判据的评价；来源没有对应做法时写明“来源无对应”。证据编号见 [`evidence.md`](evidence.md)。

### DQ1 运行入口与并发模型

- 候选：
  a. 调用方线程调用 `Loop::run(...)` 阻塞到结束，输入与取消经外部句柄传入（最简基线）
  b. `Loop::start(request) -> Run`，内部工作线程，`Run` 为可克隆句柄，提交输入、取消、订阅事件与等待结果可从任意线程调用
  c. 显式 `Run::pump()` 分步推进，取消只在间隙可见
- 来源对照：codex 的 Turn 由任务执行链驱动（E8）。deepseek-harness 用工厂驱动器（E17）。opencode 用执行所有权（E30）。pi-agent 用 ActiveRun（E39）。claude-code 用消息流（E2）。前四者采用“运行对象 + 观察通道 + 取消句柄”，但依赖各自运行时。来源无“必须 async 或同步阻塞”的对应；它们的行为模型支持运行句柄加独立通道。
- 候选比较：a 不能在运行中从另一线程提交输入或取消而不由调用方自行布线；c 让驱动方承担泵循环，模型与工具阻塞期间取消不可见；b 满足 F07 并发取消与 F08-S3 观察者不阻塞，代价是每运行一线程。
- 采用/调整/拒绝与判据评价：采用 b；拒绝 a 因为调用方需自行起线程并管理同步；拒绝 c 因为取消与输入的可见点不符合 F07。b 对来源做法做了调整：一工作线程、无 async。
- 选择：b。
- 拒绝理由：a 需要调用方自行布线线程与同步，增加误用写法；c 让模型与工具阻塞期间取消不可见，违反 F07 分层取消。
- 后果与风险：每运行一个线程；工作线程 panic 必须转换为 `RunEnd::Failed`；`Run` 不暴露内部锁。`wait` 不设期限，取消不强制 `ModelSource::stream` 返回；需要异步 I/O 的端口实现可在同步方法内阻塞或使用内部执行器，Loop 不引入 async 运行时（R18）。
- 推翻条件：验证发现线程泄漏或结果丢失，或后续确认引入 async 运行时。

### DQ2 输入队列所有权与提交接口

- 候选：
  a. Loop 持有内存队列，随结果报告保留项（最简基线）
  b. 历史与输入提供方持有 inbox，每个运行经工厂打开独立队列；Loop 在 Step/Turn 边界调用 `take(boundary)` 与 `dispose(rule)`，结果报告处置
  c. 交给 Context 的运行时输入接口，由 Context 决定边界
- 来源对照：deepseek-harness 的 Inbox 区分 next-turn 与 next-step（E19）。pi-agent 的包装器持两个输入队列（E39）。opencode 在 Session 持队列（E30）。claude-code 排队输入进入同一 Turn（E5）。采用“提供方持有、Loop 定边界”，因为 F02 的观察主体是提供方。
- 候选比较：a 类型最少，但提供方看不到未读输入；c 让 Context 决定边界，Loop 失去分类与处置控制；b 与 F02 的观察主体一致，提供方需实现 `InputInbox`。
- 采用/调整/拒绝与判据评价：采用 b；拒绝 a 因为违反 F02 观察主体；拒绝 c 因为 Step 边界与输入分类属于循环控制。
- 选择：b。
- 拒绝理由：a 让提供方无法观察未读输入，违反 F02；c 把循环边界交给 Context，与 C03 的分界冲突。
- 后果与风险：驱动方通过 `Run::submit_input` 提交，实际写入由提供方实现；提供方须实现 `InputInboxFactory` 与 `InputInbox`，运行之间不共享输入。取消处置规则以 `RunRequest::on_cancel` 为唯一来源。
- 推翻条件：提供方无法实现边界领取时，退回 a 并登记观察主体降级。

### DQ3 Turn、Step、Attempt 的公开范围

- 候选：
  a. 公开 `TurnOutcome` 与 Turn 内 `StepOutcome`，Attempt 只以计数与事件出现（最简基线）
  b. 公开 Attempt 标识与原因
  c. 只公开 Turn
- 来源对照：codex 把 Step 内部化（E9）。deepseek-harness 区分 Attempt（E18）。opencode 区分 Attempt（E31）。pi-agent 无公共 Step（E40）。claude-code 的 Turn 口径不同（E2）。采用 Step 公开、Attempt 计数。
- 候选比较：a 满足 F01-S1/S2 的驱动方观察且类型少于 b；b 的 Attempt 没有独立使用方；c 与 F01-S1/S2 冲突。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为无独立使用方；拒绝 c 因为 F01 要求 Step 可数。
- 选择：a。
- 拒绝理由：b 没有独立的角色使用 Attempt 标识；c 不满足 F01 要求 Step 可数。
- 后果与风险：`StepOutcome` 携带尝试次数与调用结果；重试事件只带 Step 与尝试序号。
- 推翻条件：出现需要按 Attempt 查询或取消的已确认需求。

### DQ4 事件通道与交付承诺

- 候选：
  a. 单一无界队列，一个运行只发一个 `Events` 句柄（第二次 `events()` 返回 `None`），`next()` / `next_timeout()` 拉取，事件带来源与来源内序号（最简基线）
  b. 回调 `EventSink` 在生产者线程同步调用
  c. 有界通道加背压
- 来源对照：codex 用无界事件通道（E16）。deepseek-harness 把提交事件与增量分开（E21）。opencode 按来源保序（E37）。pi-agent 用无界 FIFO 且终态不等监听器（E47）。claude-code 终态后仍可能有迟到事件（E2）。采用无界、来源保序、终态不等待。
- 候选比较：a 满足 F08 的不阻塞与迟到事件，类型最少；b 让慢观察者阻塞生产者，违反 F08-S3；c 让慢消费者阻塞 Loop，违反 F08 边界。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b、c 因为二者把观察者速度耦合进 Loop。
- 选择：a。
- 拒绝理由：b 与 c 都会让慢观察者阻塞终态，违反 F08-S3。
- 后果与风险：无界队列在长流下占用内存，登记为已知限制；每个事件带 `EventSource` 与来源内 `seq`；一个运行只有一个观察者句柄，不支持多观察者分叉，需要多方查看时由组合根转发。
- 推翻条件：出现背压或事件容量上限的已确认需求。

### DQ5 工具批次与并行规则的归属

- 候选：
  a. 整批交 `ToolGateway::execute`，工具网关按声明并发或互斥执行，Loop 等待结算并按模型调用顺序重排（最简基线）
  b. Loop 读取声明自行分组调度
  c. 任一声明顺序则整批顺序
- 来源对照：codex 用读写锁（E11）。deepseek-harness 用有界池与屏障（E27）。opencode 在流期间启动 fiber（E32）。pi-agent 默认并行，任一工具声明 sequential 时整批顺序（E46）。claude-code 只读并发与批后屏障（E3、E4）。采用声明驱动 + 结算屏障 + 顺序回送。
- 候选比较：a 复用 Tools 的调度职责，Loop 只做顺序校验；b 与工具能力的调度实现重复，并把并发细节带入 Loop；c 牺牲混合批次并发，仍能满足正确性但成本更高。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为职责重复；拒绝 c 因为没有需求要求整批顺序。
- 选择：a。
- 拒绝理由：b 重复 Tools 能力的调度职责；c 没有需求依据且放弃混合批次并发。
- 后果与风险：Loop 依赖工具网关返回与调用一一对应的结果；缺项或重复结算转为工具失败并结束 Turn（登记为不变量 I4）。
- 推翻条件：Tools 契约不提供声明驱动的批量执行，需要 Loop 自行调度时。

### DQ6 长度截断后的行为

- 候选：
  a. 长度上限时本批不执行，Turn 以 `Limited(Length)` 结束（最简基线）
  b. 合成每个调用的错误结果后继续下一 Step，让模型重新发起
  c. 本 Turn 粘性标记，后续 Step 一律不执行工具
- 来源对照：deepseek-harness 用粘性 max-tokens（E23）。pi-agent 生成错误结果重发（E42）。opencode 的通用 Loop 结束而 Runner 续写（E36）。选择结束分支，拒绝把 Runner 续写写成通用行为。
- 候选比较：a 与 F05-S6 一致且类型最少；b 会向历史写入合成结果，需求未规定其形式；c 引入跨 Step 状态，需求未要求。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为合成结果的形式没有需求依据；拒绝 c 因为粘性行为没有需求依据。
- 选择：a。
- 拒绝理由：b 引入需求未规定的合成结果；c 引入需求未要求的跨 Step 状态。
- 后果与风险：F05-S7 的“继续让模型重新发起”分支不由本实现提供，登记为限定。
- 推翻条件：出现要求长度截断后继续续写的已确认需求。

### DQ7 取消表示与分层

- 候选：
  a. 协作取消：`cancel()` 返回接受回执，`wait_cleanup(timeout)` 在终态后返回 `Cleaned` 或 `NotReported`，超时返回 `TimedOut`（最简基线）
  b. 配置宽限，超时请求强制中止并报告 `Forced`
  c. 拆成取消与等待两个句柄
- 来源对照：codex 有 100 毫秒宽限（E13）。deepseek-harness 协作收敛（E26）。opencode 有 5 秒宽限（E34）。pi-agent 用纯协作 AbortSignal（E44）。采用协作取消 + 无内置宽限。
- 候选比较：a 满足 F07-S1/S2/S4/S5，且相邻 Tools 契约只提供协作取消；b 需要 Tools 提供强制中止，当前契约没有该路径；c 让调用方学两段用法，未带来新能力。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为相邻契约不支持，会变成假承诺；拒绝 c 因为没有新增能力。
- 选择：a。
- 拒绝理由：b 依赖 Tools 尚未提供的强制中止；c 没有新增能力却增加调用方步骤。
- 后果与风险：F07-S3 的“宽限后强制停止”分支不由本实现提供；`TimedOut` 表示运行尚未结束可再次等待，`NotReported` 只表示运行已结束而清理未收敛，二者处置不同；登记为限定与跨专题风险。
- 推翻条件：Tools 契约提供强制中止，或出现要求宽限后强制停止的已确认需求。

### DQ8 重试扩展点位置

- 候选：
  a. `RetryPolicy` 端口，默认不重试（最简基线）
  b. 端口加 crate 内默认策略（限次与固定延迟）
  c. Loop 内置错误分类与退避
- 来源对照：deepseek-harness 提供重试扩展点（E25）。pi-agent 低层无自动重试（E45）。codex 采样层分类退避（E12）。opencode Runner 分类退避（E35）。采用端口 + 默认不重试，要求等待可取消。
- 候选比较：a 满足 F06-S2/S3，F06-S1 需组合根选择策略；b 让 F06-S1 开箱可用，但把固定次数写成默认行为；c 把来源策略写成通用要求。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为默认常数没有需求依据；拒绝 c 同上。
- 选择：a。
- 拒绝理由：b、c 都把来源的固定次数与退避写成通用默认，没有需求依据。
- 后果与风险：组合根必须提供策略才能复现 F06-S1；等待期间取消由 Loop 检查取消信号；重试重发冻结请求，不调用 Context 的 `retry`。
- 推翻条件：出现要求默认重试策略的已确认需求。

### DQ9 错误与终态类型

- 候选：
  a. `TurnEnd` 枚举含完成、限制、失败、取消，`RunEnd` 是 TurnEnd 的投影（最简基线）
  b. `RunEnd` 与 `TurnEnd` 各自独立的平行枚举
  c. 错误字符串加分类字段
- 来源对照：codex 用 terminal_error 与 TurnComplete/TurnAborted（E14）。deepseek-harness 有五种 live 终态（E23）。pi-agent 用 stopReason（E42）。claude-code 用结果子类型（E2）。采用互斥变体。
- 候选比较：a 让调用方只看变体即可处置，且 F05 的结束原因互斥；b 与 a 等价但多一层平行类型；c 不可判定。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为没有额外信息；拒绝 c 因为不可判定。
- 选择：a。
- 拒绝理由：b 重复表达同一原因；c 调用方无法按类别处置。
- 后果与风险：`RunEnd` 是 TurnEnd 的投影，二者不重复携带载荷。
- 推翻条件：出现运行级原因无法由 Turn 结束原因表达的已确认需求。

### DQ10 模型端口归属

- 候选：
  a. Loop 定义窄端口 `ModelSource` 与值类型，组合根适配 `agent-model`（最简基线）
  b. 等 `agent-model` 契约先冻结
  c. 闭包注入
- 来源对照：codex 的 Turn 不等于一次模型请求（E9）。deepseek-harness 用适配器与冻结请求（E20）。pi-agent 把流函数注入包装器（来源笔记，未入证据索引）。采用注入边界。
- 候选比较：a 让本专题可独立验证，且 `agent-model` 契约未冻结；b 阻塞本专题；c 没有可命名实现者，契约无法走查。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为阻塞；拒绝 c 因为不可走查。
- 选择：a。
- 拒绝理由：b 依赖尚未冻结的上游契约；c 没有命名实现者，无法写出可走查的契约。
- 后果与风险：`agent-model` 契约冻结后需迁移适配；端口只包含请求、流回调、取消与结果分类。
- 推翻条件：`agent-model` 契约冻结且包含 Loop 所需全部能力时，评估直接依赖。

### DQ11 历史与输入端口归属

- 候选：
  a. Loop 定义读取端口 `TranscriptRead`（派生历史）、写入端口 `TranscriptWrite`（尝试草稿）、`InputInboxFactory` 与 `InputInbox`（每运行队列）（最简基线）
  b. 直接依赖 Session 的完整契约
  c. 由 Context 组装请求
- 来源对照：deepseek-harness 由 Session 派生历史（E20、E21）。pi-agent 用 prepareRequest（E41）。opencode 每尝试重载历史（来源笔记 agent-session/agent-context，未入证据索引）；Logical Step 与 Physical Attempt 的区分见 E31。采用请求前派生、发出即冻结、先写历史再提交。
- 候选比较：a 与 C03 一致，可替换内存或 Session 实现；b 要求提供方实现整个 Session 契约；c 让 Context 的尝试语义与 Loop 的 Step 归属冲突。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为耦合过重；拒绝 c 因为两个尝试所有者会让 Step 计数与提交边界不一致。按 R19 对照目标语言标准库：Rust 标准库把读取与写入分成 `Read` 与 `Write` 两个 trait（`std::io::Read`/`std::io::Write`），同一类型可以同时实现但方法按能力分开注入；`Iterator` 只读而 `Extend` 只写，彼此不要求同一实现者。采用同样划分：`TranscriptRead` 只有 `derive`，`TranscriptWrite` 只有 `begin_attempt`，同一 Session 适配器可同时实现两者。
- 选择：a。
- 拒绝理由：b 绑定整个 Session 契约；c 与 Context 的尝试语义冲突。
- 后果与风险：提交事件必须在 `AttemptDraft::commit` 成功后发布；Context 的 `retry` 不用于传输重试；参数校验由 `ToolGateway::check` 在 `execute` 前完成，Loop 不解析参数。
- 推翻条件：`agent-session` 契约冻结且直接提供派生历史与尝试草稿时，评估直接依赖。

### DQ12 已提交失败尝试是否进入后续请求

- 候选：
  a. 进入：可写时把失败尝试作为 `TranscriptItem::FailedAttempt` 提交，派生历史把它作为 `Role::Assistant` 内容放进下一次请求（最简基线）
  b. 不进入：失败尝试只废弃，不写历史
  c. 不写历史的失败尝试由 Context 决定是否重放
- 来源对照：deepseek-harness 在失败 Attempt 先追加到 Session 再发布结束，无法写入时废弃（E21）。opencode 每尝试重载历史（来源笔记，未入证据索引）；Logical Step 与 Physical Attempt 的区分见 E31。其他来源未说明失败尝试是否参与后续模型历史。
- 候选比较：a 与 E21 的“先写历史再报告”一致，重试耗尽后的下一次请求带有可审查的失败上下文；b 会丢掉已发生的模型输出，调用方只能从事件里拼回；c 把尝试内容归属推给 Context，与 DQ11 的尝试草稿归属冲突。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为与“提交成功即可见”的事件语义不一致；拒绝 c 因为 Context 不持有尝试草稿。需求把这一点登记为未决问题，设计在此给出选择。
- 选择：a。
- 拒绝理由：b 丢失已提交内容；c 跨边界。
- 后果与风险：模型提供方成功后 `commit` 的 `[Assistant, ToolResult…]` 与失败尝试 `commit` 的 `[FailedAttempt(err)]` 都进入派生历史；下一次请求中 `FailedAttempt` 映射为 `Role::Assistant`。若提供方选择不提交，则失败尝试不进入历史；是否提交由组合根的适配器决定，Loop 不二次检查。
- 推翻条件：`agent-session` 或 `agent-context` 契约明确负责失败尝试的重放策略时，改为在相应专题决定。

### DQ13 用户输入进入历史的时机

- 候选：
  a. 用户输入（初始提示与 next-step/next-turn 输入）随读取它的尝试一起提交：提交项以 `TranscriptItem::User` 开头，尝试废弃时不写入（最简基线）
  b. 在 Step 开始领取输入时立即单独写入历史，与尝试无关
  c. 用户输入不写入历史，只在读取它的那一次请求中临时附加
- 来源对照：deepseek-harness 由 Session 派生历史，提交与废弃随 Attempt 边界（E21）。pi-agent 在发出请求前组装消息（E41）。opencode 每尝试重载历史（来源笔记，未入证据索引）。
- 候选比较：a 让输入与模型输出同生共灭，下一 Step 请求经 `derive` 自然看到先前输入；b 在尝试失败或取消时也会留下输入，且提交边界分裂；c 会把多 Step 或重试前的提示从后续请求中丢掉。
- 采用/调整/拒绝与判据评价：采用 a；拒绝 b 因为写入时机脱离尝试边界；拒绝 c 因为同一 Turn 的后续 Step 请求缺少先前用户输入，派生历史与请求不一致。
- 选择：a。
- 拒绝理由：b 引入独立写入路径；c 丢失上下文。
- 后果与风险：一次提交的项依次为 `User`（本 Step 领取的输入，按领取顺序）、`Assistant`（文本）、`ToolResult`（按调用顺序）或 `FailedAttempt`；重试的每次尝试从同一输入集构造请求，只有最终提交的那次写入输入；取消且无可提交文本时尝试废弃，该输入不写入历史；正常结束（包括空文本且无工具调用的响应）仍提交，至少写入本 Step 的输入项，不产生废弃事件。后续请求经 `derive` 读取这些 `User` 项，Loop 不再把历史中已有的输入重复附加。
- 推翻条件：Session 或 Context 契约规定输入写入与尝试提交分离（例如输入持久化先于模型调用）时，改为由该专题负责写入。

## 领域模型与对外契约

### 概念与关系

| 对象 | 存在理由 | 必要性 | 身份与生命周期 | 关系 | 命名依据 |
| --- | --- | --- | --- | --- | --- |
| 循环 `Loop` | 组合根构造并注入端口，发起运行 | 需求 F01、C01 | 构造后存活；`start` 创建一次运行 | 持有模型、工具、历史与输入端口 | 按研究对象“循环”命名，不称引擎或服务 |
| 运行 `Run` | 驱动方与取消发起方持有的句柄 | 需求 F01、F02、F07 | `start` 创建，可克隆；结束于 `RunEnd` | 提供输入提交、取消、事件与等待；关联一个 `RunOutcome` | 按“一次运行”命名 |
| 运行结果 `RunOutcome` | 驱动方读取整次运行的 Turn 序列与终态 | 需求 F01、F05 | `wait` 返回；运行结束后不变 | 包含 `TurnOutcome` 列表与 `RunEnd` | 按运行的可观察结果命名 |
| Turn 结果 `TurnOutcome` | 驱动方读取一次 Turn 的 Step 与结束原因 | 需求 F01、F05 | 随 Turn 结束产生 | 包含零或多个 `StepOutcome`、请求快照与 `TurnEnd` | 按综合领域模型“Turn”命名 |
| Step 结果 `StepOutcome` | 驱动方读取一次请求的尝试次数与调用结果 | 需求 F01、F04 | 随 Step 结束产生 | 包含尝试计数、`CallOutcome` 列表与 `StepEnd` | 按综合领域模型“Step”命名 |
| 输入 `RunInput` | 驱动方提交 next-step 或 next-turn 输入 | 需求 F02 | 提交时产生；进入请求或保留在 inbox | 带 `InputTiming`；经 `InputReceipt` 回执 | 按调用方提交的输入单位命名 |
| 处置结果 `Cleanup`/`CancelReport`/`InputReceipt` | 驱动方读取清理、取消处置与输入回执 | 需求 F02、F07 | 由 `wait_cleanup`、取消终态、`submit_input` 返回；不可变 | 作为对应操作结果的载荷；`Cleanup` 三值、`CancelReport` 含 `PendingInputs` 与清理 | 按调用方看到的结果命名 |
| 观察句柄 `Events` | 观察者读取事件流的唯一入口 | 需求 F03、F08 | `Run::events` 返回，仅一次；运行结束后读到通道关闭 | 持有事件队列接收端；不克隆 | 按“读取事件的单位”命名 |
| 事件 `LoopEvent` | 观察者读取循环、模型与工具的边界与增量 | 需求 F03、F08 | 产生后不变；带来源与来源内序号 | 引用 Turn 与 Step 序号；`RunFinished` 为终态 | 按“循环事件”命名 |
| 取消 `Cancellation` | 取消发起方请求取消并观察清理 | 需求 F07 | 由 `Run` 取得；`cancel` 返回接受回执 | `wait_cleanup` 返回 `Cleanup` | 按取消动作命名 |
| 请求 `ModelRequest` | 模型提供方读取冻结后的请求 | 需求 F02、F03、F06 | 每次尝试产生；重试复用同一值 | 包含派生历史与输入 | 按模型请求命名 |

### 对外能力

```rust
pub struct Loop { /* ports */ }

impl Loop {
    pub fn new(config: LoopConfig) -> Self;
    pub fn start(&self, request: RunRequest) -> Run;
}

pub struct Run { /* cloneable handle */ }

impl Run {
    pub fn submit_input(&self, input: RunInput) -> InputReceipt;
    pub fn cancellation(&self) -> Cancellation;
    pub fn events(&self) -> Option<Events>;
    pub fn wait_cleanup(&self, timeout: Duration) -> Cleanup;
    pub fn wait(&self) -> Arc<RunOutcome>;
}

pub struct RunRequest { /* prompt, max_turns, budget, retry, on_cancel */ }
impl RunRequest {
    pub fn new(prompt: impl Into<String>) -> Self;
    pub fn resume() -> Self;
    pub fn max_turns(self, turns: u32) -> Self;
    pub fn budget(self, tokens: u64) -> Self;
    pub fn retry(self, policy: Arc<dyn RetryPolicy>) -> Self;
    pub fn on_cancel(self, rule: OnCancel) -> Self;   // 默认 RetainUnstarted
}

pub enum RunInput { NextStep(String), NextTurn(String) }
pub enum InputTiming { NextStep, NextTurn }
pub enum InputReceipt { Accepted(InputTiming), Closed }

pub struct Events { /* 唯一观察句柄，不克隆 */ }
impl Events {
    pub fn next_timeout(&self, timeout: Duration) -> Option<LoopEvent>;
    pub fn next(&self) -> Option<LoopEvent>;
}

pub struct RunOutcome { pub turns: Vec<TurnOutcome>, pub end: RunEnd }
pub struct TurnOutcome { pub steps: Vec<StepOutcome>, pub end: TurnEnd, pub requests: Vec<ModelRequest> }
pub struct StepOutcome { pub attempts: u32, pub calls: Vec<CallOutcome>, pub end: StepEnd }

pub enum RunEnd { Completed(Stop), Limited(LimitKind), Failed(LoopFailure), Cancelled(CancelReport) }
pub enum TurnEnd { Completed(Stop), Limited(LimitKind), Failed(LoopFailure), Cancelled(CancelReport) }
pub enum Stop { NoToolCalls, AllTerminate, NoWork }
pub enum LimitKind { MaxTurns, Budget, Length }
pub enum LoopFailure { Model(ModelError), Tool(ToolError), Internal(&'static str) }
pub enum StepEnd { Responded, Limited(LimitKind), Failed(LoopFailure), Cancelled }
pub enum CancelReceipt { Accepted, AlreadyFinished }
impl Cancellation {
    pub fn cancel(&self) -> CancelReceipt;
    pub fn is_cancelled(&self) -> bool;   // 端口侧读取是否已请求取消
}
pub struct CancelReport { pub pending_inputs: PendingInputs, pub cleanup: Cleanup }
pub enum PendingInputs { Cleared, Retained { count: usize } }
pub enum Cleanup { Cleaned, NotReported, TimedOut }
```

### 事件

```rust
pub struct LoopEvent {
    pub turn: Option<TurnIndex>,
    pub step: Option<StepIndex>,
    pub source: EventSource,
    pub seq: u64,
    pub kind: EventKind,
}

pub enum EventSource { Loop, Model, Tools }
pub enum EventKind {
    TurnStarted { turn: TurnIndex },
    StepStarted { turn: TurnIndex, step: StepIndex },
    AttemptStarted { turn: TurnIndex, step: StepIndex, attempt: u32 },
    Delta { text: String },
    AttemptCommitted { turn: TurnIndex, step: StepIndex, attempt: u32 },
    AttemptAbandoned { turn: TurnIndex, step: StepIndex, attempt: u32, cause: AbandonCause },
    ToolBatchStarted { turn: TurnIndex, step: StepIndex, calls: usize },
    StepFinished { turn: TurnIndex, step: StepIndex, end: StepEnd },
    TurnFinished { turn: TurnIndex, end: TurnEnd },
    RunFinished { end: RunEnd },
}
pub enum AbandonCause { WriteFailed, Cancelled, ModelFailed }
```

### 端口

```rust
pub trait ModelSource: Send + Sync {
    fn stream(&self, request: ModelRequest, sink: &mut dyn ResponseSink, cancel: &Cancellation) -> ModelResult;
}
pub trait ResponseSink {
    fn delta(&mut self, text: &str);
    fn call(&mut self, call: ToolCall);
}
pub enum ModelResult { Finished(ModelResponse), Cancelled, Failed(ModelError) }
pub struct ModelResponse { pub length_limited: bool, pub tokens: u64 }
pub struct ModelError { pub retryable: bool, pub message: String }

pub trait ToolGateway: Send + Sync {
    fn check(&self, call: &ToolCall) -> Result<(), RejectReason>;
    fn execute(&self, batch: CallBatch, cancel: &Cancellation) -> BatchSettlement;
}
pub struct ToolDeclaration { pub name: String, pub parallel: bool, pub exclusive_key: Option<String> }
impl ToolDeclaration {
    pub fn read_only(name: &str) -> Self;
    pub fn exclusive(name: &str, key: &str) -> Self;
}
pub struct CallBatch { pub calls: Vec<ToolCall> }
pub struct BatchSettlement { pub outcomes: Vec<CallOutcome> }
pub enum CallOutcome {
    Completed { call: CallId, output: String, terminate: bool },
    Failed { call: CallId, error: ToolError, recoverable: bool },
    Rejected { call: CallId, reason: RejectReason },
    Cancelled { call: CallId },
}
pub enum RejectReason { UnknownTool, Unavailable, InvalidArguments }
pub struct ToolError { pub message: String }

pub trait TranscriptRead: Send + Sync {
    fn derive(&self) -> Result<DerivedHistory, HistoryError>;
}
pub trait TranscriptWrite: Send + Sync {
    fn begin_attempt(&self) -> AttemptDraft;
}
pub struct AttemptDraft { /* ... */ }
impl AttemptDraft {
    pub fn new(inner: Box<dyn DraftSink>) -> Self;   // 由历史提供方实现 DraftSink 后构造
    pub fn commit(self, items: Vec<TranscriptItem>) -> Result<(), WriteFailed>;
    pub fn abandon(self, cause: AbandonCause);
}
pub trait DraftSink: Send {
    fn commit(self: Box<Self>, items: Vec<TranscriptItem>) -> Result<(), WriteFailed>;
    fn abandon(self: Box<Self>, cause: AbandonCause);
}

pub trait InputInboxFactory: Send + Sync {
    fn open(&self) -> Arc<dyn InputInbox>;   // 每个运行独立队列
}
pub trait InputInbox: Send + Sync {
    fn push(&self, input: RunInput);          // 驱动方提交经 Run 写入
    fn take(&self, at: Boundary) -> Vec<RunInput>;
    fn dispose(&self, rule: OnCancel) -> PendingInputs;
}
pub enum Boundary { Step, Turn }
pub enum OnCancel { Clear, RetainUnstarted }

pub trait RetryPolicy: Send + Sync {
    fn decide(&self, failure: &ModelError, attempt: u32) -> RetryDecision;
}
pub enum RetryDecision { RetryAfter(Duration), Stop }
```

### 状态与终态

- Turn 开始于领取到输入或恢复请求，结束于 `TurnEnd`。未领取到输入的零 Step Turn 以 `Completed(NoWork)` 结束；因达到最大 Turn 数而未开始的零 Step Turn 以 `Limited(MaxTurns)` 结束。
- Step 开始于请求尝试，结束于 `StepEnd`；重试不产生新 Step。
- Run 结束于 `RunFinished`，其 `RunEnd` 由最后一个 Turn 的结束原因与取消聚合；取消优先于其他原因。
- 最大 Turn 数在准备开始一个 Turn 且该 Turn 已有输入（初始提示或 next-turn 输入）时检查：若已完成 Turn 数已达上限（`max_turns(n)` 的 n 含 0），新增一个零 Step 的 Turn 并以 `Limited(MaxTurns)` 结束，Run 随之结束；已领取的该 Turn 输入不进入任何请求、不写入历史，也不在 `RunOutcome` 中报告。没有输入时不检查该限制，也不因上限新建 Turn：`resume()` 且无后续输入时仍只有一个以 `Completed(NoWork)` 结束的 Turn，其余情况 Run 保持前一 Turn 的 `Completed`。这是对 F05-S4 的限定：没有后续输入时不会出现 `Limited(MaxTurns)`。已达上限与预算、长度限制分属不同 Turn 结束原因。
- 提交事件只在 `AttemptDraft::commit` 成功后发布；`abandon` 只发布废弃事件。正常结束（含空文本且无工具调用的响应）走提交；仅取消路径在无可提交文本时废弃并报 `AbandonCause::Cancelled`。

### 不变量

- I1：工具结果先写入派生历史，下一请求才读取。
- I2：请求发出后不被运行中输入改写；重试重发同一 `ModelRequest`。
- I3：提交成功的尝试内容（用户输入、助手文本、工具结果或失败尝试）进入派生历史，废弃的尝试草稿不出现。已提交的失败尝试以 `TranscriptItem::FailedAttempt` 存在，`derive` 后在下一次请求中作为 `Role::Assistant` 内容出现（DQ12）。
- I4：`BatchSettlement.outcomes` 与 `CallBatch.calls` 一一对应且顺序一致；缺项或重复结算转 `ToolError`。
- I5：取消后不启动新工具调用；已启动调用收敛或超时后报清理结果。
- I6：任何路径都发出 `RunFinished`，活动状态被清理。
- I7：事件按来源分别递增 `seq`；跨来源不承诺顺序。

### 模块边界与依赖

- `agent-loop` 模块：`run`（Loop 与 Run）、`turn`（Turn/Step 推进）、`event`、`port`（模型、工具、历史、输入、重试）、`error`。
- 只依赖 `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context` 的契约；本设计先用端口隔离，`agent-model` 与 `agent-session` 契约冻结后由组合根适配。
- 不使用 async 运行时、网络、文件系统与线程池之外的系统资源。

### 配置

- `LoopConfig`：模型端口、工具网关、历史读取端口、尝试写入端口、输入队列工厂；固定值无开关。
- `RunRequest`：提示或恢复、最大 Turn 数（可选）、预算 token 数（可选）、重试策略（可选）、取消处置规则 `on_cancel`（默认 `RetainUnstarted`）。
- 预算单位是模型返回的 token 用量，在响应完成后按实际用量检查（E6）。

## 契约走查

### 对外操作

| 操作 | 角色想做的小事 | 对应需求 |
| --- | --- | --- |
| `Loop::start` | 驱动方发起一次运行 | F01-S1、F02-S1、F05-S4 |
| `Run::submit_input` | 驱动方提交 next-step 或 next-turn 输入 | F02-S2、S3、S4、F07-S4 |
| `Run::cancellation().cancel` | 取消发起方请求取消 | F07-S1、S2、S6 |
| `Run::wait_cleanup` | 取消发起方等待清理结果 | F07-S3、S5 |
| `Run::events` | 观察者订阅并读取事件 | F01、F03、F05、F07、F08 |
| `Run::wait` | 驱动方取得运行结果 | F01-S1、S5、F05、F07-S1 |
| `ModelSource::stream` | 模型提供方接收请求、发送增量与调用 | F02-S1、F03、F04-S1、F06 |
| `ToolGateway::check` | 工具执行方校验调用是否可执行 | F04-S3 |
| `ToolGateway::execute` | 工具执行方接收批次并返回结算 | F04-S1、S2、S7、F07-S2 |
| `TranscriptRead::derive` / `TranscriptWrite::begin_attempt` | 历史与输入提供方派生历史、开始尝试 | F02-S6、F03-S1、S2、S3 |
| `InputInbox::take` / `dispose` | 历史与输入提供方按边界领取与处置输入 | F02-S2、S3、F07-S4 |
| `InputInbox::push` | 输入提供方接收 `Run::submit_input` 写入的输入 | F02-S1、S2、S3 |
| `AttemptDraft::commit` / `abandon` | 历史提供方接收尝试提交或废弃 | F03-S1、S2、S3、F07-S2 |

### 返回值与错误

- `submit_input` 返回 `InputReceipt::Accepted(timing)` 或 `Closed`；`Closed` 只在运行结束后出现，提交不产生新运行。运行正常结束时 inbox 中未读的输入不进入任何请求，也不在 `RunOutcome` 中报告，仍留在提供方的队列中。取消被接受后至运行结束前提交的输入仍返回 `Accepted`，但不保证被读取；`CancelReport.pending_inputs` 只统计 Loop 在取消时调用 `dispose` 那一刻的未读输入。
- `wait` 返回 `Arc<RunOutcome>`，不设期限；`RunEnd` 与 `TurnEnd` 变体一致，调用方按 `Completed`、`Limited`、`Failed`、`Cancelled` 分支处置。取消不强制 `stream` 返回，调用方要避免永久等待时只能依靠提供方响应取消或 `wait_cleanup` 超时观察，Loop 不提供强制中止。
- `wait_cleanup` 返回 `Cleanup::Cleaned`、`NotReported` 或 `TimedOut`；`TimedOut` 表示等待超时时运行尚未结束或清理尚未收敛，可再次调用；`NotReported` 只表示运行已结束而清理未收敛（仅协作信号或提供方未报告）。
- `cancel` 返回 `CancelReceipt::Accepted` 或 `AlreadyFinished`；接受不表示已停止。`CancelReport.cleanup` 在取消路径上只会是 `Cleaned` 或 `NotReported`，`TimedOut` 只出现在 `wait_cleanup` 的返回值中。
- `ModelSource::stream` 返回 `ModelResult::Finished`、`Cancelled` 或 `Failed(ModelError)`；`retryable` 供 `RetryPolicy` 判断。
- `ToolGateway::check` 返回 `Ok(())` 或 `RejectReason::{UnknownTool, Unavailable, InvalidArguments}`；`Err` 的调用转错误结果且不进入 `execute`。
- `ToolGateway::execute` 返回 `BatchSettlement`；结果与调用一一对应，缺项或重复转为 `LoopFailure::Tool`。
- `AttemptDraft::commit` 返回 `Ok(())` 或 `Err(WriteFailed)`；失败时只能废弃，不发布提交事件。
- `TranscriptRead::derive` 返回 `Err(HistoryError)` 时，当前 Step 以 `StepEnd::Failed` 结束，Turn 与 Run 以 `LoopFailure::Internal` 失败，不发出请求。

### 公开类型

骨架另定义端口辅助类型：`TranscriptItem`、`DerivedHistory`、`HistoryError`、`WriteFailed`、`DraftSink`、`RequestItem`、`Role`、`CallId`、`TurnIndex`、`StepIndex`、`ToolError`、`BatchSettlement`、`CallBatch`、`RejectReason`、`ToolDeclaration`、`ToolCall`。构造器与查询辅助（`Cancellation::is_cancelled` 供端口侧读取取消状态，`ModelResponse::ok` 供桩与用例，`ModelResponse::limited`、`with_tokens` 供模型提供方实现，`ModelRequest::last_role/contains`、`TranscriptItem::text`、`CallOutcome::call`、`AttemptDraft::new`）是公开辅助；`RunEnd` 由最后 Turn 聚合的结果由实现内部计算。`Loop` 由组合根构造；`Run` 由 `start` 返回并被驱动方与取消发起方克隆；`RunOutcome`、`TurnOutcome`、`StepOutcome` 由 Loop 构造并供驱动方读取；`ModelRequest` 由 Loop 构造、模型端口读取；`AttemptDraft` 由历史端口构造、Loop 提交或废弃；`LoopEvent` 由 Loop 构造、观察者读取；端口 trait 由边界外实现并通过 `LoopConfig` 注入。公开类型不需要持久化后重建；跨进程恢复属于 Session 的职责。

### 调用方义务

- 驱动方须在运行结束后停止依赖 `Closed` 之外的提交结果；`submit_input` 的接受不代表输入已进入请求。
- 观察者若慢处理，事件队列会增长；观察者不得假设模型流与工具事件之间的跨来源顺序。
- 工具网关必须返回与调用一一对应的结果；否则 Loop 以 `LoopFailure::Tool` 结束 Turn。
- 历史端口必须先写入再允许提交事件；提交失败时内容不得出现在后续派生历史中。
- 模型提供方须在取消时返回 `Cancelled` 或完成当前响应；不得忽略取消信号继续阻塞。
- 重试策略须自行限制次数；`attempt` 是刚失败的尝试序号（从 1 起）；等待期间由 Loop 检查取消。
- 输入相关的三个类型各司其职：`RunInput` 是调用方提交的输入及其希望生效的边界；`InputTiming` 只在 `InputReceipt::Accepted` 中回告生效的边界类别；`Boundary` 是 Loop 调用 `InputInbox::take` 时给出的当前位置。三者取值同形但用途不同。
- `Role` 只列 Loop 产生的三种角色；系统提示由 Context 组装并进入派生历史，不由 Loop 读取或产生。
- `Run::wait` 与 `RunFinished` 事件读取同一终态；观察者积压未读事件只延迟事件到达，不改变 `wait` 的返回值。
- 提供方实现须保证可并发调用（多个运行共享同一 `Loop`）；`ModelSource::stream` 收到取消后应尽快返回 `Cancelled`，但其时延不在承诺内。
- 观察者只取得一个 `Events` 句柄；需要多方查看时由取得句柄的一方转发。

### 契约质量自检

按 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md) 逐项自检（证伪方法：只看签名、换实现、追问后果、追问时间）：

- R8 最小：`RunInput` 两个变体对应 F02 的 next-step 与 next-turn；`InputReceipt` 两个变体对应接受与结束后提交；`TurnEnd`/`RunEnd` 的四个变体对应 F05 与 F07，`LimitKind` 三个变体对应 F05-S4、S5、S6；`Stop` 三个变体对应 F05-S1、S2 与 F01-S5；`CallOutcome` 四个变体对应 F04-S3、S5、S6 与 F07；`EventKind` 每个变体都由 F01、F03、F05、F08 的用例到达；`ModelResult` 三个变体对应 F06 与 F07；`Cleanup` 三个变体对应 F07-S3、F07-S5 与等待超时；`TranscriptItem::FailedAttempt` 对应 DQ12 的失败尝试策略，`TranscriptItem::User` 对应 DQ13 的输入写入；`ModelError` 只用 `retryable` 与 `message`，不设错误分类枚举。
- R9 领域对象站得住：对外操作面是 `Loop`、`Run` 与 `Events`；内部 `Emitter`、`CollectSink`、`TurnState`、`RunShared` 不进入使用方代码；对象名称与领域模型表一致（循环、运行、Turn 结果、Step 结果、输入、事件、取消、请求）；边界外同词的对应在端口类型中写明（如模型提供方的 `ModelRequest` 与驱动方的 `requests()` 同型）。
- R15 一词一义：`Limited(Length)` 只表示长度上限结束；`Cleanup::TimedOut` 只表示调用方等待超时（可再次等待），`Cleanup::NotReported` 只表示运行已结束而清理未收敛；`AbandonCause::Cancelled` 用于响应流取消时的废弃，`ModelFailed` 用于重试前失败尝试的废弃；作为事件与尝试边界的“提交”只指 `AttemptCommitted` 与 `AttemptDraft::commit`，不用于工具批次；`submit_input` 的“提交”指驱动方向运行提交输入，不属于此义。
- R16 名称说调用方的事：操作名 `start`、`submit_input`、`cancel`、`events`、`wait_cleanup`、`wait`；变体 `Retained`、`Cleared`、`Cleaned`、`NotReported`、`TimedOut` 描述调用方看到的处置；端口按能力命名（`ModelSource`、`ToolGateway`、`TranscriptRead`、`TranscriptWrite`、`InputInboxFactory`、`InputInbox`、`RetryPolicy`）；`InputInbox` 与来源同名，按“调用方提交与领取输入的单位”确认语义，不沿用来源术语的额外含义。
- R17 选了就知道后果：`InputTiming` 在 `InputReceipt` 中回告去向；`RunEnd` 说明为最后一个 Turn 结束原因的投影；`Failed` 只来自模型失败、工具失败或内部错误，取消优先；`OnCancel` 在 `RunRequest` 上配置，默认保留未开始输入，且是取消处置规则的唯一来源；运行结束后 `submit_input` 返回 `Closed`，取消被接受后至运行结束前提交的输入不保证被读取；每个运行经 `InputInboxFactory::open` 打开独立队列，输入不跨运行。
- R18 完成点与期限：`start` 返回是发起，不是完成点；完成经 `wait` 或 `RunFinished` 观察；`cancel` 的 `Accepted` 只是接受点，终态与清理分别经 `wait` 与 `wait_cleanup` 观察；`wait_cleanup` 带超时，超时返回 `TimedOut` 并可再次调用，运行结束后清理未收敛返回 `NotReported`；`wait` 不设期限，`ModelSource::stream` 不承诺最迟何时返回，取消不强制其返回，不承诺取消时延；重试等待经 `RetryAfter` 指定时长，期间检查取消。
- R19 接口按职责划分：`ModelSource`（生成响应与流）、`ToolGateway`（调用校验与批次执行，声明由实现自行持有）、`TranscriptRead`（派生历史读取）、`TranscriptWrite`（尝试草稿写入）、`InputInboxFactory`/`InputInbox`（每运行队列的打开、提交、领取与取消处置）、`RetryPolicy`（重试决策）各自只有一类实现者与变化原因；对照 Rust 标准库把读取与写入拆成 `Read`/`Write` 两个 trait 的做法（适用范围是“同一对象读写能力分开注入”的划分方式，见 DQ11），`TranscriptRead` 与 `TranscriptWrite` 分开注入，同一适配器可同时实现两者；`ResponseSink` 只承载模型流回调。
- R20 回调与并发：`Run` 可克隆并从任意线程调用 `submit_input`、`cancellation`、`events`、`wait_cleanup`、`wait`；`ModelSource::stream`、`ToolGateway::check/execute`、`TranscriptRead::derive`、`TranscriptWrite::begin_attempt` 在工作线程同步调用，可阻塞，多个运行可并发调用同一实现；`ResponseSink` 只在本次 `stream` 调用内使用；观察者经唯一 `Events` 句柄拉取（`next` 阻塞、`next_timeout` 带期限），不阻塞工作线程；`Cancellation` 跨线程共享。用例 F07-S1、F08-S3 与探针覆盖并发约定。
- R21 身份稳定，内部不外露：`Run` 句柄在运行结束后仍可查询结果与取消回执；`LoopEvent` 的来源内序号单调；公开类型不含内部锁或集合；`RunShared` 是内部实现，不在契约签名中出现。
- R22 前后一致：同一概念在骨架、使用方代码与用例中同名：`input` 用于驱动方输入，`calls` 只指工具调用结果列表，`requests` 指请求快照，`attempts` 指尝试次数；`CallOutcome` 在 `StepOutcome::calls`、`BatchSettlement` 与 `ToolGateway` 中同型。
- R23 示例说得通：使用方代码六段与契约骨架逐项对应（构造器、`events()` 返回 `Option`、`TurnEnd::Cancelled(CancelReport)` 元组变体、`CallOutcome` 变体匹配、`ModelResult::Finished(ModelResponse)` 带载荷、`model.requests()` 读取快照、`match &ev.kind` 与 `AbandonCause` 引用比较；每个 `// F…` 块自带独立运行，不跨块复用 `out`）；`tests/caller_roles.rs` 以 `driver`、`observer`、`canceller`、`retry_driver` 覆盖驱动方、观察者、取消发起方与重试场景，`tests/use_cases.rs` 覆盖六段中的判定断言，`tests/probes.rs` 覆盖失败尝试映射、`derive` 失败与空文本响应提交；工具执行方与历史输入提供方由 `src/stubs.rs` 实现并编译；场景用例名带编号。

## 总体图

由专职作图子代理绘制与修订，图源（`.excalidraw.md`）与导出（`.excalidraw.svg`）位于本目录。系统总体图画出边界外角色、对外对象、提供方端口与边界内组件；设计总图画出消费者、对外能力、关键流程、状态与终态、提供方端口。两图与本节的领域模型、公开类型、状态与关键流程逐项对应。

![AGENT-001 Agent Loop 系统总体图](design-system.excalidraw.svg)

![AGENT-001 Agent Loop 设计总图](design-overview.excalidraw.svg)

## 契约验证

契约验证代码位于 [`contract-verification/AGENT-001-loop/`](../../../contract-verification/AGENT-001-loop/)，包含契约骨架 `src/contract.rs`、最简实现 `src/minimal.rs`、端口桩 `src/stubs.rs`、使用方代码 `tests/caller_roles.rs`、场景用例 `tests/use_cases.rs`、探针用例 `tests/probes.rs` 与 `mutation-check.sh`。

- 场景用例：40 个，覆盖 F01-S1—S3、S5（F01-S4 是“Step 是否公开”的设计选择，不单列用例）、F02-S1—S6、F03-S1—S3、F04-S1—S7、F05-S1—S6、S8（F05-S7 长度截断后续写按 DQ6 不提供，用例断言当前结束分支并注明不适用）、F06-S2、S3（F06-S1 的“同 Step 重试、同请求”由 f01_s2 覆盖）、F07-S1—S6（F07-S3 的强制停止分支按 DQ7 不提供，用例覆盖提供方收敛的 `Cleaned` 分支）、F08-S1—S3。运行 `cargo test -p agent001-loop-contract --locked` 全部通过。F01-S1 断言初始提示在下一 Step 请求中仍可见（DQ13）。
- 探针用例：12 个，覆盖结算缺项与重复结果转为工具失败（两个探针）、`max_turns(0)` 有输入即限制、`resume()` 且 `max_turns(0)` 无输入仍为 `Completed(NoWork)`、运行结束后取消返回 `AlreadyFinished`、运行结束后提交返回 `Closed`、取消先于请求、`wait_cleanup` 超时返回 `TimedOut`、已提交失败尝试在下一次请求中映射为助手内容、`derive` 失败以内部错误结束、空文本响应正常提交输入且不报废弃、阻塞式 `Events::next` 读到全部事件。全部通过。
- 变异检查：`./contract-verification/AGENT-001-loop/mutation-check.sh` 共 9 项变异，全部被用例发现（失败）。最简实现不是目标 Crate 的实现，不迁入 `crates/`。
- 用例暴露并回改的问题：重试时本次 Step 的输入不能因首次尝试已消费而丢失（改为每次尝试都从同一输入集构造请求）；预算检查必须先于“无工具调用即完成”，否则 F05-S5 不成立；取消时输入处置规则由 `RunRequest` 传入而不是写死。记录见 [`design-revisions.md`](design-revisions.md)。
- 契约评审共七轮，由独立审查者只依据契约骨架、使用方代码与用例按 `design-contract.md` 评审。第一至六轮不通过（阻断项依次为 10、3、5、1、1、2 项），第七轮通过（阻断项 0，建议项 5 项已处理）。审查原文见 `contract-review-round1.md` 至 `contract-review-round7.md`，逐轮回应见 [`design-revisions.md`](design-revisions.md)。
- 设计审查：独立设计审查共三轮。第一轮不通过（3 项阻断、9 项建议）；第二轮不通过（1 项阻断、5 项建议）；第三轮通过（阻断项 0，2 项建议已处理）。审查原文见 `design-review.md`、`design-review-round2.md`、`design-review-round3.md`，回应见 [`design-revisions.md`](design-revisions.md)。

## 需求覆盖与追踪

| 需求 | 满足的设计问题 | 契约元素 | 用例 |
| --- | --- | --- | --- |
| F01 | DQ1、DQ3、DQ9 | `RunOutcome::turns/steps/attempts`、Turn/Step 事件 | 场景 F01-S1—S3、S5（F01-S4 不单列） |
| F02 | DQ2、DQ11、DQ13 | `submit_input`、`InputInboxFactory`/`InputInbox`、`TranscriptRead::derive`、请求冻结 | 场景 F02-S1—S6 |
| F03 | DQ4、DQ11、DQ12、DQ13 | `AttemptDraft`、`AttemptCommitted`/`AttemptAbandoned` | 场景 F03-S1—S3 |
| F04 | DQ5 | `ToolGateway`、`BatchSettlement`、`CallOutcome` | 场景 F04-S1—S7 |
| F05 | DQ6、DQ9 | `TurnEnd`/`RunEnd`、`Stop`、`LimitKind` | 场景 F05-S1—S8 |
| F06 | DQ8 | `RetryPolicy`、原 Step 重试与尝试计数 | 场景 F06-S1—S3（F06-S1 由 f01_s2 覆盖） |
| F07 | DQ1、DQ7 | `Cancellation`、`wait_cleanup`、安全前缀与输入处置 | 场景 F07-S1—S6 |
| F08 | DQ4 | `Events`、`EventSource`、`seq`、终态不等待 | 场景 F08-S1—S3 |
| C01 | DQ10、DQ11 | 端口 trait 与组合根注入；无具体 Provider 依赖 | 依赖检查与 `cargo clippy` |
| C02 | DQ1、DR12 | 无 stdin/stdout/退出调用；线程与阻塞约定写入 `Run` 契约 | `caller_roles`、`probes` |
| C03 | DQ2、DR13 | 不建审批、API 调用与输入持久化类型 | 契约骨架不含相关类型 |

## 约束遵守

- C01：只依赖白名单能力契约；模型、工具、历史与输入经端口注入。
- C02：不读 stdin、不打印 stdout、不弹审批、不调用 `process::exit()`；线程与阻塞约定写入 `Run` 契约。
- C03：不感知前端；审批与输入持久化在 Loop 之外。

## 外部依赖

- 内部：`agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context` 的契约；本设计先用端口隔离，后续适配。
- 外部：无新增 crate；只使用标准库（`std::sync`、`std::thread`、`std::time`）。

## 未解决限制

假设（实现阶段验证）：工具提供方按声明自行调度并保证并发安全；历史提供方按调用顺序提交并保证 `derive` 反映最近提交；失败尝试是否提交由历史适配器决定（DQ12）。

- 无界事件队列在长流下占用内存；不承诺背压（F08 限定）。
- `wait` 无整体期限；模型或工具提供方不返回时调用方会一直等待；`wait_cleanup` 的超时只是观察点，不强制停止。需要异步 I/O 的提供方在同步端口方法内阻塞或自建执行器，Loop 不引入 async 运行时。
- 只提供协作取消，不实现宽限后强制停止（F07-S3 的强制分支不适用）。
- 长度截断以 `Limited(Length)` 结束，不实现继续让模型重新发起（F05-S7 分支不适用）。
- `agent-model` 与 `agent-session` 契约尚未冻结，端口适配待后续专题。
- 预算单位是 token 用量，费用预算不在本设计范围。

## 后续待办

| 事项 | 来源 | 当前处置 | 重新纳入条件 |
| --- | --- | --- | --- |
| `agent-model` 端口适配 | DQ10 | 组合根适配 `ModelSource` | `agent-model` 契约冻结 |
| `agent-session` 端口适配 | DQ11 | 组合根适配 `TranscriptRead`/`TranscriptWrite` 与 `InputInboxFactory` | `agent-session` 契约冻结 |
| 宽限后强制停止 | F07-S3 | 不建类型 | 出现已确认需求且 Tools 提供强制中止 |
| 长度截断续写 | F05-S7 | 不建类型 | 出现已确认需求 |
| 慢消费者背压与事件容量 | DQ4 | 无界队列 | 实现阶段评估或出现已确认需求 |
| 费用预算 | F05 | 只按 token 用量 | 出现费用预算需求 |

## 可被推翻的断言与验证场景

| 断言 | 对应验证场景或用例 | 推翻条件 |
| --- | --- | --- |
| 请求发出后不被运行中输入改写，重试重发同一请求 | F02-S1、F06-S1 | 出现允许改写已发请求的确认需求 |
| 废弃内容不进入派生历史与后续请求 | F03-S3 | 出现保留废弃内容的确认需求 |
| 工具结果按模型调用顺序回送且先入历史 | F04-S1、S3、探针缺项 | 出现允许乱序回送的确认需求 |
| 长度截断时本批不执行且以 `Limited(Length)` 结束 | F04-S7、F05-S6 | 出现长度截断后续写的确认需求 |
| 取消不启动新调用，清理可报告或未报告 | F07-S2、S3、S5 | 出现要求强制停止的确认需求 |
| 事件按来源保序，终态不被慢观察者阻塞 | F08-S1、S3 | 出现跨来源顺序或背压的确认需求 |
