# AGENT-005 Runtime 方案设计审查记录

审查对象：冻结的 `design.md`（方案设计正文、图与契约验证记录），依据 `docs/rubrics/common.md`、`design-process.md`、`design-contract.md`。本审查为方案设计第 9 步独立审查，契约评审结论另见 `contract-review.md`，不在本次重复。未读取 `design-revisions.md` 与作者推理。

## 结论

不通过。存在 3 项阻断项，均属于冻结产物之间或产物与依据之间的语义矛盾，不涉及格式、措辞或排版。

## 阻断项

### B1 设计问题来源对照的证据编号与来源事实系统性错配

- 位置：`design.md` 第 136、164、178、192、206、220、234、248、262 行（DQ3、DQ5、DQ6、DQ7、DQ8、DQ9、DQ10、DQ11、DQ12 的“来源对照”）。
- 问题：多个 DQ 的来源对照把证据编号挂在错误来源或错误事实上，与 `evidence.md` 的事实索引不符。逐项列举：
  - DQ3 第 136 行“Codex 有 `Event.id` 但不唯一（E9、E14）”：E11 才是“`Event.id` 不承担唯一事件序号职责”（`evidence.md:31`）；E9 是 Codex 命令入队/准入/Turn 阶段（`evidence.md:29`），E14 是审批与补充输入路由（`evidence.md:34`）。
  - DQ5 第 164 行“Codex 的事件流带 Event.id 但不唯一（E9、E14）”同一错配；“DeepSeek Harness 有持久事件与实时流（E21、E27）”中 E21 是所有权与拆除（`evidence.md:41`），对应事实是 E27（`evidence.md:47`）。
  - DQ6 第 178 行“Codex 有审批与补充输入经 inbox 路由（E14、E26）”：E26 是 DeepSeek Harness 的审批与 continued 路由（`evidence.md:46`），Codex 一侧只有 E14。
  - DQ7 第 192 行“Claude Code 的取消分阶段且有宽限（E4、E16、E17）”：E16、E17 均为 Codex 事实（`evidence.md:36-37`），Claude Code 的 E4 只讲中断契约分阶段（`evidence.md:24`），未提宽限；“Codex 的关闭分层并检查旧任务身份（E15、E24、E28）”：E24、E28 是 DeepSeek Harness 事实（`evidence.md:44,48`）。
  - DQ8 第 206 行“Codex 有写前 claim 与至少一次（E18）”：E18 只讲恢复阶段区分（`evidence.md:38`），写前 claim 与至少一次是 OpenCode 的 E35（`evidence.md:55`）。
  - DQ9 第 220 行“Codex 有精确所有权与写前 claim（E18、E21）”：E21 是 DeepSeek Harness 所有权（`evidence.md:41`）。
  - DQ10 第 234 行“Claude Code 无公开 Runtime 模块（E7、E8）”：E7、E8 是观察性数据与评价线索（`evidence.md:27-28`），不支撑该判断；“Codex 有精确所有权（E21）”中 E21 为 DeepSeek Harness。
  - DQ11 第 248 行“Codex 的遥测与事件分离且事件 ID 不唯一（E27、E14）”：E27 是 DeepSeek Harness 的分型（`evidence.md:47`），E14 不涉及事件 ID；“Claude Code 无源码级证据（E3）”中 E3 讲的是事件消费者处理重复与迟到（`evidence.md:23`）。
  - DQ12 第 262 行“DeepSeek Harness 有命令结果与拒绝（E21）”：E21 是所有权；“Pi Agent 的回复结果（E41）”：E41 是待研究问题清单（`evidence.md:61`），不含回复结果事实。
- 违反的标准：`design-process.md` R5（每个 DQ 的来源对照须落到具体证据），`common.md` 通用阻断项（结论与证据不符、引用依据不能支撑断言）。
- 为何阻断：DQ 的候选比较与拒绝理由建立在“来源做了什么”的断言上；编号错配使读者按引用核对时得到不同来源的事实，来源对照的可核对性失效。这已不是个别笔误，而是九个 DQ 中系统性的引用错位，无法确认哪些“来源无对应”的结论仍成立。

### B2 RunReporter 的实现方归属在设计正文、图与契约之间互相矛盾

- 位置：`design.md:12`（“边界外实现：……运行组件与后台工作方（`RunWorker` + `RunReporter`）”）、`design.md:349`（“提供方端口：……`RunWorker`（`start`、`signal`）与 `RunReporter`（六个报告方法）”）、`design-system.excalidraw.md` tx00052-53（“RunWorker + RunReporter……运行组件与后台工作方实现”）；对照 `contract.rs:687`（“运行组件与 Runtime 之间的报告入口，由 Runtime 提供给 `RunWorker::start`”）、`design.md:386`（“端口 trait 由边界外实现并通过 `RuntimePorts` 注入”，而 `RuntimePorts` 不含 reporter）、`README.md`（四个提供方端口另加“运行组件的 `RunReporter` 报告入口”）。
- 问题：契约把 `RunReporter` 定义为由 Runtime 实现并交给 worker 的回调入口（`minimal.rs` 的 `Control` 实现它），设计正文第 9 行也写“4 个提供方端口”，但第 12 行把 `RunReporter` 列为边界外实现，第 349 行把它与 `RunWorker` 并列为提供方端口，系统图同样标为“运行组件与后台工作方实现”。同一对象在边界两侧被同时声明为对方的实现。
- 违反的标准：`design-contract.md` R9（领域对象在边界上的归属清楚）、R19（角色与依赖方向自洽）、R22（正文、图、契约前后一致），`common.md` 通用阻断项（证据与结论矛盾）。
- 为何阻断：实现方归属决定使用方代码里谁构造、谁持有 `Arc<dyn RunReporter>`、谁负责六个报告方法；设计正文与契约给出相反答案，会直接导致目标 Crate 的实现分工错误。

### B3 使用方代码的角色覆盖声称与代码不符，部分判定场景没有任何角色代码经过

- 位置：`design.md:19-58`（“以下每段对应该文件中的一个角色函数，覆盖它的判定场景”）；`caller_roles.rs` 的 `application_caller`（11-62 行）、`frontend_and_viewer`（64-89 行）、`interaction_provider`（91-110 行）。
- 问题：
  - 第 21 行称 `application_caller` 覆盖 F01、F02、F04、F05、F06、F07、F08，但该函数只调用 `capabilities`、`send(Start/Continue/Input/Interrupt)`、`run`、`snapshot`、`session`、`reopen`、`close`，没有任何 F06 操作（`pending_interactions`、`respond`、`input_origin`），也没有 `Command::Withdraw` 与 `run_for_input`。
  - 第 48 行称 `frontend_and_viewer` 覆盖 F01、F02、F03、F04、F07，但该函数只调用 `subscribe`、`replay`、`snapshot().state`，未调用 `run()` 或 `session()`，无法表达 F02-S1/S2 的“查询会话运行状态看到只有一个活动运行”。
  - 全部七个角色函数中没有任何一个调用 `run_for_input`（F02-S3 的查询方式）；`interaction_provider` 只写 `let _cancel = Reply::Cancel;` 而未调用 `respond(..., Reply::Cancel)`（F06-S4 的撤回路径）。
  - 这些操作只在 `use_cases.rs`/`probes.rs` 的测试体内出现，而 R2 要求的是每个角色用自己的使用方代码覆盖其判定场景。
- 违反的标准：`design-process.md` R2（每个角色的使用方代码覆盖该角色的全部判定场景；先写使用方代码再定契约）。
- 为何阻断：R2 的目的是让“只凭公开类型与操作面能否完成角色要做的事”在写契约前被验证。角色代码漏掉的操作面（`run_for_input`、`respond`、`Reply::Cancel`）与查询面（`run`、`session`）恰是契约里接口形状风险最高的部分；声称已覆盖而实际未覆盖，属于范围虚报，也意味着这些调用形状没有经过“使用方先写”的检验。

## 建议项

### S1 `SessionView.cleaning` 注释自相矛盾，且与最简实现不符；设计称建议已补齐

- `contract.rs:274-275`：“由中断与 `close` 发起的取消置真，清理完成后置假；`close` 本身不单独改变该字段。”同句先说 `close` 置真、又说 `close` 不改变该字段。`minimal.rs` 中 `cleaning` 仅在 `interrupt`（679 行）置真，`close()`（303-431 行）不置真。`design.md:433` 称契约评审第三轮 6 项注释建议已补齐（含 R3-S6），实际该项未闭合。建议改注释为“由中断置真”并核对 `close` 期间的会话视图语义（`cleaning` 在关闭中是否为真）。

### S2 图与正文、契约存在若干不一致

- `design-system.excalidraw.md` tx00024 与 `design-overview.excalidraw.md` tx00020 把 `create` 列为 `Runtime` 的操作，但 `contract.rs` 的 `Runtime` trait 没有 `create`（`create` 在 `MinimalRuntime` 上）；`design.md:358` 走查表首行也写 `Runtime::create`。
- 系统图 tx00024 的“trait 操作面”只列 8 个方法，省略 `run_for_input`、`input_origin`、`pending_interactions`、`interaction`、`respond`、`time_out`、`subscribe`、`unsubscribe`、`replay`、`telemetry`。
- 系统图 tx00046-47 将 `StoredSession` 标为“边界内”，但它是边界外存储方经 `SessionHistoryStore::load_session` 返回给 Runtime 的端口类型（`contract.rs` 端口区）。
- 总图 tx00028 中断拒绝只列 `AlreadyStopping / RunEnded / NoInterruptiblePoint`，遗漏 `UnknownRun`（`design.md:375` 有）。
- 总图 tx00044 把 `TimedOutPending` 画成 `Pending → TimedOutPending → Closed(...)` 的必经步骤，`design.md:326` 写明其可选。
- 总图 tx00068 附近“关闭中、关闭后命令分别返回 `RuntimeClosing / RuntimeClosed`”未画出 `Close` 在 `Closing` 时返回 `Accepted{Closing}` 的例外（正文靠“只有 Open 接受除 Close 外的命令”覆盖）。

### S3 可推翻断言表引用了不存在的探针

- `design.md:496`：“关闭丢弃排队输入并取消待答交互请求，不产生后续运行 | F04-S4、探针关闭后补充回复”。`probes.rs` 没有“关闭后补充回复”的探针；`probe_supplemental_reply_after_run_ended_is_queued` 是运行结束后而非关闭后。该断言实际由 `f04_s4` 覆盖，建议改为只列 F04-S4，或补该探针。

### S4 契约质量自检中的三处断言与公开面不符

- `design.md:406` R8 自检称“`Command` 六个变体分别对应 F01、F02、F04、F06、F07”，但 `Command` 六个变体是 `Start/Continue/Input/Withdraw/Interrupt/Close`，没有对应 F06 的变体，走查表（358-359 行）也不把 F06 归于 `Command`。
- `design.md:409` R16 自检称“不出现 `Port`、`Adapter`”，但公开类型有 `RuntimePorts`。
- `design.md:408` R15 自检称“`Cancel` 只用于撤回交互请求”，但关闭 Runtime 也以 `InteractionOutcome::Cancelled` 结束待答请求（`design.md:410` 同段也写“关闭时……待答请求（`Cancelled`）的结局”）。

### S5 契约没有给出创建 Runtime 的公开入口

- `Runtime` trait 没有 `create`，使用方代码经测试装配层 `MinimalRuntime::create` 构造，目标 Crate 的构造入口形状（工厂函数、trait 方法或组合根装配）在设计中未写明；走查表首行却写 `Runtime::create`。建议在“对外能力”或“模块边界”写明目标 Crate 的创建入口约定，使契约骨架与设计对齐。

### S6 DR13 把内部机制写进对外约定

- `design.md:349` 与 DR13（第 276 行附近）将“端口调用不在内部锁上发生”列为端口调用约定。这是最简实现的内部同步机制，不是边界外角色可观察或可依赖的性质；R3 要求设计不把机制冒充要求。建议改为可观察的后果（例如“端口可在回调中重入 Runtime，不要求调用方持有锁”），或明确标为实现注记而非契约约定。

### S7 角色示例的细节

- `caller_roles.rs` 的 `MyWorker::start` 在 `report_terminal` 后立即 `report_cleanup_complete` 并调用 `report_late_result`，未展示对 `request_interaction` 返回值的后续处理；`interaction_provider` 声明 `Reply::Cancel` 但未调用。建议让示例覆盖这些调用形状，与 B3 的修正一并处理。

## 核对摘要

- 需求覆盖：F01—F08 共 37 个判定场景在 `requirements.md` 与 `use_cases.rs` 的 37 个 `#[test]`（`f01_s1`—`f08_s3`）一一对应，数量一致；需求覆盖表（`design.md:435-450`）与用例名一致。但角色代码覆盖存在 B3 所述缺口。
- DQ 依据：DQ1—DQ13 每项都有三个候选、选择、拒绝理由、后果与风险、推翻条件，结构完整（R4、R7）；硬约束淘汰与假设 A1—A4 已登记（R6）。但来源对照的证据编号系统性错配（B1），来源层面的“无对应”结论需在编号修正后重新核对。DR1—DR13 对 F01—F08、C01—C04 与不变量的对应完整（R3 覆盖）。
- 图与正文一致性：两张 `.excalidraw.md` 与其导出的 `.svg` 文本一致，未发现 `Settled`、`NotRunning`、`JobControl`、`DurableRecord`、`Timeout` 等已删除名称残留。与正文/契约的差异见 S2 与 B2。
- 契约验证记录复核：
  - `cargo test -p agent005-runtime-contract --locked` 重新运行：`caller_roles` 1 passed、`probes` 14 passed、`use_cases` 37 passed、doc-tests 0；与 `design.md:426-433` 和 `README.md` 的记录一致。
  - `cargo clippy -p agent005-runtime-contract --all-targets --locked -- -D warnings` 通过；`cargo fmt --all -- --check` 退出码 0。
  - 探针数量 14 与 `probes.rs` 中的 `#[test]` 数量一致；变异检查脚本中 `run_mutation` 调用 24 个，与记录一致。
  - `./contract-verification/AGENT-005-runtime/mutation-check.sh` 未运行（该脚本会临时改写 `src/minimal.rs`，超出只读审查范围），24 项变异全部被发现的记录未复现。
  - 契约评审三轮记录（首轮 11 阻断/7 建议、二轮 5 阻断/7 建议、三轮通过 0 阻断/6 建议）与 `contract-review.md` 一致；第三轮建议是否补齐见 S1（R3-S6 未正确闭合）。
- 未发现无需求依据的公开类型或变体：`design.md:313-320` 的类型列表与 `contract.rs` 一致，均可追到 F01—F08 或 C01—C04；`RuntimeConfig` 两个字段对应 F02-S4/S5；`Validation`、背压、传输协议未建类型。

阻断项总数：3
建议项总数：7

## 第二轮审查

审查对象：修订后重新冻结的 `design.md`（revision 35）、两张图及其导出与 `contract-verification/AGENT-005-runtime/`。依据同上三份 rubric，未读取 `design-revisions.md` 与作者推理。

### 结论

不通过。第一轮 B1、B2 已闭合；B3 在契约验证代码中已修正，但设计正文仍保留旧声称与旧片段，未闭合。另有两项建议级遗留与一项新发现的小错配。

### 阻断项（第二轮）

#### B1（第二轮）使用方代码一节的角色覆盖声称与代码片段仍与 `caller_roles.rs` 不符

- 位置：`design.md:21`（“**应用调用方**（F01、F02、F04、F05、F06、F07、F08）”）与 `design.md:23-46` 的代码片段；对照 `caller_roles.rs:12` 的角色函数注释（F01、F02、F04、F05、F07、F08）与 `caller_roles.rs:39-43`。
- 问题：第一轮 B3 指出 `application_caller` 没有 F06 操作。修订后的 `caller_roles.rs` 已补上 `run_for_input` 与 `Command::Withdraw`，并把该角色注释改为不含 F06；但 `design.md:21` 仍把 F06 列在应用调用方名下，且第 19 行称“以下每段对应该文件中的一个角色函数”，而第 23-46 行的片段没有同步加入 `run_for_input` 与 `Withdraw`（片段不是文件中该函数的原样内容）。应用调用方代码确实不执行任何 F06 操作（F06 由 `interaction_provider` 覆盖）。
- 违反的标准：`design-process.md` R2（每个角色的使用方代码覆盖该角色的全部判定场景），`design-contract.md` R23（示例与契约验证代码一致），`common.md` 通用阻断项（范围虚报）。
- 为何阻断：这正是第一轮 B3 要求闭合的“声称覆盖”与“实际代码”的对应；正文与冻结代码给出不同答案，按正文核对会再次得出错误的覆盖结论。

### 建议项（第二轮）

#### S1 机制表述仍在两处保留

- `design.md:76` 的 DR13 与 `design.md:350` 已改为“回调可同步调用 Runtime 并重入，调用方不需持锁”，第一轮 S6 的主体已闭合；但 `design.md:500` 的可推翻断言表仍写“端口调用不在 Runtime 内部锁上发生，可重入”，系统图 tx00072 仍写“调用不在 Runtime 内部锁上发生”。这是内部同步机制而非边界可观察性质，建议与正文统一。

#### S2 少数来源对照的编号与所述事实关联偏弱

- DQ2 第 122 行“Claude Code 以控制请求与查询通道区分命令与读取（E1、E3）”：E3 讲事件消费者处理重复与迟到（`evidence.md:23`），不支撑“查询通道”；E1 支撑标识区分。
- DQ4 第 150 行“Codex 每会话有活动槽与 inbox 分类（E10、E13）”：E13 是有界命令通道的接收背压（`evidence.md:33`），不是 inbox 分类。
- DQ1 第 108 行把 E20、E21 列为 DeepSeek Harness“命令提交加事件通知”的依据，E21 讲所有权与拆除（`evidence.md:41`），支撑较弱。
- 第一轮 B1 列出的错挂来源已全部改正，其余 DQ 的编号与事实核对一致；以上三处属支撑强弱问题，建议顺带核对。

#### S3 角色示例与操作归属的小处

- `caller_roles.rs` 的 `MyWorker::start` 仍未处理 `request_interaction` 的结果（只取 `.id`），也未调用 `report_duplicate_state`；第一轮 S7 的示例完整性建议未完全落实。
- `design.md:304` 把 `input_origin` 列在应用调用方的查询操作中，但使用方代码与走查表（361 行）都把它归给审批与补充输入提供方（F06-S5）。建议把 `input_origin` 从 304 行移出或注明角色。

### 核对摘要（第二轮）

- 第一轮 B1：闭合。DQ3、DQ5—DQ12 的来源对照编号已按 `evidence.md` 改正（如 `Event.id` 唯一性改为 E11，Claude Code 中断改为 E4，Codex 关闭改为 E16、E17，写前 claim 改为 E35，DeepSeek 分型改为 E27，Pi Agent 改为 E40、E41）；仅 S2 所列三处关联偏弱。
- 第一轮 B2：闭合。`design.md:12`、`design.md:350` 与系统图 tx00062-63、总图 tx00053-56 均改为“RunReporter 由 Runtime 实现并随 `RunWorker::start` 交给运行组件”，与 `contract.rs:687` 一致。
- 第一轮 B3：部分闭合，见第二轮 B1。`frontend_and_viewer` 已调用 `run`、`session`，`interaction_provider` 已调用 `Reply::Cancel`，`application_caller` 已调用 `run_for_input`、`Withdraw`。
- 第一轮 S1：闭合。`contract.rs:274-275` 注释改为“由中断被接受置真，清理完成后置假；`close` 发起的取消不改变该字段”，与 `minimal.rs` 一致。
- 第一轮 S2：闭合。系统图 tx00024 改为“trait 操作面 17 个操作”并逐一列出；tx00044、tx00049、tx00062-63 修正创建入口、StoredSession 归属与 RunReporter；总图 tx00028 补上 `UnknownRun`，tx00044 标明 `TimedOutPending` 可选，tx00030、tx00042 写明 `Close` 在 `Closing` 返回 `Accepted { Closing }`。导出 SVG 已包含修订文本。
- 第一轮 S3：闭合。`design.md:497` 只列 F04-S4。
- 第一轮 S4：闭合。`design.md:407` 改为“Command 六个变体对应 F01、F02、F04（F06 的回复经 `Runtime::respond`，不另设命令）”；409 行补上关闭时 `Cancelled` 的说明；410 行改为“接口不叫 `Port`、`Adapter`（`RuntimePorts` 只是端口的注入集合）”。
- 第一轮 S5：闭合。`design.md:303` 写明创建入口由组合根提供、`create` 不放进 `Runtime` trait，走查表 358 行同步改为“创建入口（组合根；最简实现 `MinimalRuntime::create`）”。
- 第一轮 S6：主体闭合，残留见 S1。
- 第一轮 S7：部分落实，见 S3。
- 契约验证记录复核：`cargo test -p agent005-runtime-contract --locked` 重新运行，`caller_roles` 1 passed、`probes` 14 passed、`use_cases` 37 passed、doc-tests 0；`cargo clippy -p agent005-runtime-contract --all-targets --locked -- -D warnings` 通过；`cargo fmt --all -- --check` 退出码 0；与 `design.md:431-434` 记录一致。`mutation-check.sh` 仍未运行（会改写源文件），24 项变异记录未复现。
- 需求覆盖与类型最小性：需求覆盖表、公开类型列表、状态与关键流程未发现新增的无需求依据类型；`Runtime` trait 仍为 17 个操作，与系统图一致。

第二轮阻断项总数：1
第二轮建议项总数：3

## 第三轮审查

审查对象：修订后重新冻结的 `design.md`（revision 37）、两张图及导出与 `contract-verification/AGENT-005-runtime/`。依据同上三份 rubric，未读取 `design-revisions.md` 与作者推理。

### 结论

通过。第二轮阻断项 B1 与建议项 S1—S3 已闭合，修订未引入新的阻断问题。无阻断项。

### 阻断项

无。

### 建议项

- 总图 tx00071 仍保留“端口调用不在内部锁上发生”的措辞。`design.md` 与系统图 tx00072 已改为“回调可同步调用 Runtime 并重入，调用方不需持锁”，总图导出 SVG 仍含旧措辞；属内部机制表述，建议下次作图时统一。
- `design.md:337`“审批与补充输入提供方”的对外能力列表列了 `pending_interactions`、`interaction`、`respond`、`time_out`，未列 `input_origin`；第 82 行与走查表 393 行把 `input_origin` 归给该角色（F06-S5），建议补入。

### 核对摘要（第三轮）

- 第二轮 B1：闭合。`design.md:21` 的角色覆盖改为 F01、F02、F04、F05、F07、F08，与 `caller_roles.rs:12` 一致；第 23-76 行代码片段已同步 `run_for_input` 与 `Command::Withdraw`，与该文件 `application_caller` 一致。
- 第二轮 S1：闭合（总图残留见建议项）。`design.md` 可推翻断言表不再使用锁机制措辞，系统图 tx00072 已改为可重入表述。
- 第二轮 S2：闭合。DQ1 改为 E23、E27 与 E30、E33，DQ2 只引 E1，DQ4 的 E13 改为“命令通道有界传播接收背压”。
- 第二轮 S3：闭合。`caller_roles.rs` 的 `MyWorker::start` 已按 `if let Some(request)` 处理 `request_interaction` 结果并调用 `report_duplicate_state`；`design.md` 应用调用方能力列表已移除 `input_origin`。
- 新增问题检查：公开类型、状态与终态、关键流程、需求覆盖表与两张图未发现新的不一致；`Runtime` trait 仍为 17 个操作，系统图 tx00024 与之一致。
- 可执行证据：`cargo test -p agent005-runtime-contract --locked` 重新运行，`caller_roles` 1 passed、`probes` 14 passed、`use_cases` 37 passed、doc-tests 0；`cargo clippy -p agent005-runtime-contract --all-targets --locked -- -D warnings` 通过；`cargo fmt --all -- --check` 退出码 0；`./contract-verification/AGENT-005-runtime/mutation-check.sh` 重新运行，24 项变异全部“已发现（用例失败）”，脚本报告“变异检查通过”，运行后测试仍全部通过。与 `design.md` 契约验证记录一致。

第三轮阻断项总数：0
第三轮建议项总数：2
