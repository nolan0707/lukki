# 方案设计修订与审查回应记录

本文件保存 AGENT-006 方案设计的修订历史，不属于正式设计正文。正式设计与当前状态以 `design.md` 为准；逐轮独立审查原文见同目录 `design-review-round*.md` 与 `contract-review.md`。

- “用例暴露并回改的问题”记录契约验证用例暴露并回改的契约问题（契约评审七轮）。
- “使用方代码改动记录”逐条说明 `caller_e2e.rs` 相对最初写法的改动。
- “设计反馈与修订经过”记录设计阶段用户反馈引起的结构调整与改名。
- “契约修订记录”记录七轮契约评审之后因用户反馈与需求基线修订产生的契约变化。
- “审查与修改记录”记录方案设计各轮独立审查的阻断项与作者回应。

## 用例暴露并回改的问题

七轮独立契约评审（独立上下文子代理，只看契约验证目录）的结论依次为：不通过、不通过、不通过、不通过、有条件通过、有条件通过、通过，记录见 `contract-review.md`。修改记录：

1. 第一轮：F03 生效语义不可观察，增加 `EffectiveDelivery`；`Resolution` 拒绝与取消重叠，`Denied` 删除、`Answered{Deny}` 表示拒绝、`Cancelled` 只表示未经回复终止。
2. 第二轮：事件序号与信号序号命名空间不同，改为公开序号与运行组件序号分离。
3. 第三轮：序号换算规则冲突，运行组件不可构造 `Submitted`（`RawEventKind` 移除 `Submitted`）；同类问题合并为 `SettledOutcome`。
4. 第四轮：公开序号预留空位与 `Submitted`/迟到事件冲突，改为 SDK 顺序分配、`Gap{missed}`、`Late{input}`。
5. 第五轮：`Duplicate` 无法换算时丢弃、运行组件按序送达写入文档；`Duplicate.seq` 为会话级公开序号；补 5 个约束用例；`RawSignal::Closed` 终止订阅；`InteractionRequested` 外层覆盖；`diagnostics_limit` 为字符；`open_with` 后检查 `state()`。
6. 第六轮：运行组件 `submit` 未传 `Input` 内容，增加 `input: &Input` 并补 `f02_c6`；`HistoryStart` 语义与 `Conversation::history()` 对齐为运行组件返回的读取起点；运行组件返回 `Invalid` 时保留待答请求；`History.records` 升序写入文档。
7. 第七轮：通过；修正 `Disposition` 文档措辞与 `HistoryStart` 推导顺序。

## 使用方代码改动记录

`tests/caller_e2e.rs` 与 `tests/caller_roles.rs` 原样编译运行。`caller_e2e.rs` 相对最初写法的改动逐条如下；前三条是契约评审期间的类型修订，其余为评审后的整理与设计反馈修订：

| 改动 | 改动前 | 改动后 | 性质 | 是否契约评审引起 | 对角色动作与结果的影响 |
| --- | --- | --- | --- | --- | --- |
| `WaitOutcome::Completed` 载荷 | 直接携带 `Outcome` | 包装 `SettledOutcome { outcome, attribution }` | 结构 | 是（契约评审统一结果、事件与历史表示） | 读取结果多一层解包，同时可读归属；结果值本身不变 |
| `InteractionRequest` 期限字段 | `expires` | `remaining` | 命名 | 是（契约评审澄清语义） | 无；值含义由绝对时间改为从送达起算的剩余期限 |
| `Disposition::Started` | 只表示开始 | 附带 `EffectiveDelivery` | 语义（增加可观察信息） | 是（契约评审要求 F03 生效语义可观察） | 调用方可读到按哪种语义处置；动作不变 |
| `respond` 参数 | 传入引用或字面量 | 接受 `Reply` 值类型 | 结构（类型统一） | 否（评审后整理） | 无；调用写法改为 `Reply::Approve` |
| 订阅方式 | `subscribe(Box::new(\|item\| ...))` 闭包 | `subscribe(Recorder { sink })`，观察者为调用方实现的 `EventObserver` | 结构（观察者 trait） | 否（用户设计反馈） | 订阅动作不变；观察者可按 `input` 聚合或把条目交给自己的异步通道 |
| 补充语义命名 | `Delivery::Queue` | `Delivery::AfterCurrent` | 命名（语义化） | 否（用户设计反馈） | 无；含义从“进队列”改为“当前工作结束后执行” |
| 取消调用 | `conversation.interrupt()` | `conversation.cancel(Timeout::from_secs(5))` | 命名与参数（增加优雅期限） | 否（用户设计反馈） | 调用方给出优雅停止期限；结果仍经 `wait`/事件观察 |
| 关闭调用 | `client.close()` | `client.close(Timeout::from_secs(5))` | 参数（增加关闭期限） | 否（设计审查 B24、B25） | 调用方给出关闭期限；返回的 `CloseOutcome` 与关闭后状态不变 |
| 恢复调用 | `client.resume_conversation("s-resumed")` | `client.resume_conversation("s-resumed", Timeout::from_secs(5))` | 参数（增加恢复期限） | 否（设计审查 B24） | 调用方给出恢复期限；成功时得到的会话与失败语义不变 |

`caller_roles.rs` 是设计审查 B2 要求后新增，按角色场景编写，不修改已有契约与 `caller_e2e.rs`。

## 设计反馈与修订经过

- 设计确认关卡第一组意见后按回溯流程重读：提供方 trait 按职责拆分并按 Rust 标准库范式重定（补证来源 `rust-std`，见 `docs/research/implementations/rust-std/trait-design.md`）；契约中的调用方会话改名 `Conversation`，与运行组件内部的会话实例分开，内部实例更换不影响调用方句柄；补系统总体图并把两张图嵌入正文。领域对象逐个写明存在理由、必要性、身份与生命周期、关系和命名依据，来源项目只作参考。
- 设计确认关卡第二组意见（事件订阅应为调用方实现的 trait 并考虑异步消费；提交处置不能用队列等实现侧语言；取消与中断区分并考虑优雅停止与超时）及 NewWork 与并行工作语义、为何不引入异步运行时的追问：观察者改为对象安全的 `EventObserver` trait、交付语义改为调用方可见的 `AfterCurrent`/`IntoCurrent`/`NewWork`、取消改为 `cancel(grace)` 并写明优雅停止与超期强制停止；理由与来源对照在 DQ5、DQ3、DQ7，`rust-std` 补入了 `async fn` trait 非 dyn 兼容与标准库无执行器的运行验证。

## 契约修订记录

七轮契约评审之后的契约变更（由方案设计独立审查、用户设计反馈与需求基线第 9 版补充引起）：

- 设计反馈第 1 组：`Engine`/`ConversationChannel` 拆分与 `EngineDescription`、`RawEventSink`；`Session` 改名 `Conversation`；新增系统总体图。
- 设计反馈第 2 组：`EventObserver` trait 与闭包 blanket 实现；`Delivery::{Unspecified, AfterCurrent, IntoCurrent, NewWork}`、`EffectiveDelivery`；`cancel(grace)` 与 `CancelAck`；`Timeout::ZERO`。
- 第十一轮（B24—B28）：`Client::close(grace: Timeout)`、`Client::resume_conversation(id, timeout: Timeout)`、`Engine::shutdown(grace)`、`Engine::resume(conversation, events, timeout)`；`on_item` 触发线程与持锁约定；空闲时补充语义统一 `Started{Normal}`；`PartialFailure.pending` 语义。
- 需求基线第 9 版（28 个新增判定场景）：`Outcome::Cancelled{reason}`；`SdkError` 增加结构化 `code` 与 `correlation`（`detail` 仍为其余不透明细节）；`ExtensionState::Failed{reason}`；`RejectedKind::Unsupported`；`RawEventKind::InvalidInteractionRequest{request, reason}`，SDK 不登记为待答请求并以 `Outcome::Failed{kind: Error, reason}` 结算关联输入；桩增加运行中设置诊断、工具、扩展、信任边界与按类别拒绝提交的方法。
- 测试形态说明（S49）：F08-S9 与 N01-S8 的用例直接构造带 `code` 与 `correlation` 的 `SdkError` 断言字段保留与缺失标记，运行组件返回结构化错误并经公开调用路径保留到调用方的行为留待实现阶段测试。

## 审查与修改记录

- 接口契约独立评审七轮，第七轮通过，无阻断项；记录见 `contract-review.md`，修改记录见“用例暴露并回改的问题”。
- 方案设计独立审查第一轮：不通过，阻断项 B1—B9、建议项 S1—S8（`design-review.md`）。回应：
  - B1：变异脚本加编译失败检测，修复两条不可编译变异，当时 36 项全部有效（B12 修复后现为 37 项）；本节记录已更新。
  - B2：新增 `tests/caller_roles.rs` 分角色使用方代码并标注场景编号；“使用方代码”一节改为如实列出每个角色覆盖的场景。
  - B3、B8：13 个 DQ 的来源对照逐项标明采用/调整/拒绝与判据类型；候选比较引用使用方代码并标明依据类型；登记假设 A1—A13；补 DeepSeek Harness（DQ5）与 Codex（DQ13）事实。
  - B4：最简实现 `close` 对 `Failed` 保持 `Failed`，已终止会话过滤新事件；补 `f01_c7`、`f02_c8` 与两条变异；状态说明与总图同步。
  - B5：删除不可达的 `ErrorKind::InvalidInput` 与无依据的 `EntryName::Compact`/`ENTRY_COMPACT`；走查补 `Conversation::id`/`state`，枚举变体逐项列出，公开类型表不再用“等”省略。
  - B6：设计要求表补 C04、C05 与六条不变量。
  - B7：总图补 `cancel_scope`、`Conversation::id`/`state` 与取消流程。
  - B9：使用方代码改动记录统一为一处四条，标明性质与是否评审引起。
  - 建议项：S5 流程 3 措辞已改；S6 新增 `contract-review.md`；S7 `lib.rs` 与 README 注明 `minimal`/`stubs` 仅契约验证用；S3 `f07_s4` 的断言说明已改写；S2 由 `n01_s4` 的两次实际提交与 `caller_roles` 中对应段覆盖关联；S1 `n01_s3` 按错误对象字段一致性断言，`f08_s7` 覆盖 `original_lost` 构造路径，两处都在记录中如实说明，不声称经过不同入口；S4 已在 `replace_conversation` 校验 `EntryStatus::Deprecated{usable:false}` 并补 `f09_c8` 与变异（见第二轮回应）；S8 总图状态说明已同步，推翻条件与“可被推翻的断言”表的对应关系保持手工核对。
- 方案设计独立审查第二轮复评：不通过，阻断项 B10（原 B2 未闭环）、B11（原 B7 未闭环）、B12（新增），建议项 S9—S15（`design-review-round2.md`）。回应：
  - B10：`caller_roles.rs` 的观察与记录方、审批与回答方、扩展提供方函数逐场景补齐观察与断言（F04-S4/S6、F06-S4/S5、F08-S1/S2/S5/S6/S7、F10-S2/S3、N03-S1/S3、F05-S5 等）；修正标注与本节覆盖清单。
  - B11：总图 Client 能力列表补 `create_conversation`，关键流程补创建会话流程，重新核对图中方法与正文一致。
  - B12：`minimal.rs` 的 `replace_conversation` 与 `interrupt` 一样校验 `EntryStatus::Deprecated{usable:false}` 并给出替代说明；新增 `f09_c8` 与变异“废弃的 replace 入口仍可用”；修正 S4 的表述。
  - 建议项：S9 总图 `ClientState` 终态措辞已与正文统一；S10 覆盖清单已按函数实际标注修正（F06-S5 已补断言）；S11 已写明两个文件的测试函数数；S13 状态一节补充入口关闭时会话置 `Closed`；S15 探针名改为函数全名；S12 `contract-review.md` 仅保留轮次汇总，无逐轮原文可附；S14 `n01_s3` 保留结构保证说明。
- 方案设计独立审查第三轮复评：不通过，阻断项 B13（原 B10 未闭环）、B14（新增），建议项 S16—S20（`design-review-round3.md`）。回应：
  - B13：`observer_reads_events_and_history` 的 F02-S8 段补断言，并补 F10-S3 与 N01-S4（两种形态下事件与记录关联一致），覆盖清单同步更新；`approver_answers_requests` 的 F05-S5 补断言（无 `InteractionRequested` 事件、回复返回 `Ignored`）。
  - B14：README“当前状态”的场景用例数改为 81，与正文和实跑一致。
  - 建议项：S16 总图 `ClientState` 措辞改为“起始为 Ready 或 Failed”；S17 `contract-review.md` 补记 B12 后的契约验证改动；S18 第一轮记录注明当时 36 项；S19、S20 维持前轮说明。
- 方案设计独立审查第四轮复评：不通过，阻断项 B15（原 B13 未闭环）、B16（新增，文档声称与代码不符），建议项 S21—S23（`design-review-round4.md`）。回应：
  - B15、B16：上一轮对 `caller_roles.rs` 的修改脚本因锚点不匹配中止，文件实际未改，文档却写已补；本轮已实际写入并在 `observer_reads_events_and_history` 补 F02-S8 断言、F10-S3、N01-S4，在 `approver_answers_requests` 补 F05-S5 的“无 `auto` 请求事件、回复 `Ignored`”断言，测试通过。
  - 建议项：S23 总图已标出 `Failed` 与 `Closed` 均为终态；S21、S22 维持前轮说明（`n01_s3` 在用例中补结构保证注释）。
- 方案设计独立审查第五轮复评：不通过，阻断项 B17（原 B15 部分闭环），建议项 S24—S27（`design-review-round5.md`）。回应：
  - B17：观察与记录方 F02-S8 改为两次实际提交（含一次被拒输入）并断言事件与记录按会话与输入关联看到两次完成结果、被拒输入有拒绝处置的 `Submitted` 而无 `Outcome` 且记录中无该输入；`outcome_seq` 的注释移出 F02-S8 块；N01-S4 改为两次独立替身运行，断言事件的 `SettledOutcome` 与记录的 `SettledOutcome` 相等；F10-S3 段改用提供 `deploy` 工具的桩，断言被拒扩展不增加工具集合；第四轮回应所述覆盖范围以本节及代码为准。
- 方案设计独立审查第六轮复评：不通过，阻断项 B18（原 B17 未闭环：观察与记录方 F02-S8 缺两次输入的接受 `Submitted` 事件关联断言），建议项 S28—S30（`design-review-round6.md`）。回应：
  - B18：F02-S8 段补 `first` 的 `Submitted{Started{Normal}}` 与 `second` 的 `Submitted{Queued}` 断言；测试通过。
  - 建议项：S28 `f10_s3` 场景用例注释改写为“被拒绝的扩展不引入任何工具：生效集合与桩报告的一致”，断言改为集合相等；S29、S30 维持前轮说明。
- 方案设计独立审查第七轮：通过，阻断项 0，建议项 S29、S30 维持前轮说明，记录见 `design-review-round7.md`。`record-review` 后冻结到 revision 24。
- 用户在确认关卡提出三点意见后的修订（未通过确认，按回溯处理：退回取证补 `rust-std`，需求基线内容未变并重新确认；确认记录同时更正研究者此前把 F07-S4 误判为与反馈冲突的说明）：
  1. 提供方接口按职责拆分并改名：原 `RuntimePort` 19 个方法拆为 `Engine`（5 个方法）、`ConversationChannel`（5 个方法）与值类型 `EngineDescription`；`RawEvent`/`RawEventSink` 经会话回传入口进入 SDK。DQ2 给出 SOLID 与标准库范式的对照（`rust-std` 笔记）。`RawEvent` 去掉会话字段，所属会话由 SDK 交给运行组件的回传入口决定，内部会话实例标识不再出现在公开类型里。
  2. 契约会话改名 `Conversation`，定义为调用方可见的持续对话：标识由 SDK 签发，恢复沿用调用方给出的标识，新建会话跳过已占用标识；运行组件内部会话实例的更换藏在 `ConversationChannel` 后面，不改变句柄、状态、订阅与序号（C01，`c01_c1`—`c01_c3`、`app_caller_keeps_conversation_across_internal_session_swap`）。旧 `SessionId` 混用为内部实例标识的问题一并消除。
  3. 新增系统总体图 `design-system.excalidraw.md`，设计总图更新为修订后的名称与接口；两张图导出为 SVG（`design-system.excalidraw.svg`、`design-overview.svg`）嵌入正文。领域模型按 `WORKFLOW.md` 新增的“领域模型”一节逐个对象补充存在理由、必要性、身份与生命周期、关系、命名依据，并单独写明边界内外同词不同义的两组对象。
  - 契约验证同步更新：场景用例 84 个、探针 14 个、使用方代码 2 个文件（`caller_roles.rs` 6 个测试函数）、变异检查 41 项。全部通过，变异检查 41 项全部被用例发现。
- 方案设计独立审查第八轮（revision 38）：不通过，阻断项 B19—B22（设计总图链接失效、图源与嵌入 SVG 与正文不一致、领域模型表缺关系列、正文四处沿用 `session` 与不存在的 `e.session`），建议项 S31—S35 及维持 S29、S30。处理：链接改为 `design-overview.svg`；系统总体图 SVG 删去 `Client::describe` 并把“账期不变”改为“存续期间不变”，图源文本元素与 SVG 对齐；设计总图图源 `ConversationChannel::submit` 去掉 `session` 参数；领域模型表增加“与其他对象的关系”列；四处 `session` 改为 `conversation`/`e.conversation`；S31 判据改标本质推导与 N02，S33 改“同一会话”，S34 图说明补全，S35 拆出 `Conversation::replace` 行。S29、S30 维持前轮说明。修改后重新冻结，待第九轮复评。
- 方案设计独立审查第九轮复评（revision 39）：不通过，剩余阻断项 B23（设计总图源文件 `design-overview.excalidraw.md` 的 Drawing 数据 `compressed-json` 解码后仍是 `RuntimePort`/`Session`/`open_session` 等修订前名称），建议项 S36—S38（参数名、系统总体图 `open` 应为 `open_with`、设计总图副标题与 SVG 不一致），S29、S30 维持。处理：按 LZString 重新解码 Drawing 数据，把 77 个文本元素同步为正文名称（`Engine`、`ConversationChannel`、`Conversation`、`open(conversation, sink)` 等）并重编码写回；补齐 Text Elements 中两个缺失的标识（`tx000042`、`tx000058`）；副标题与 SVG 对齐；关键流程 2、8 的参数名改为 `conversation`；系统总体图源文件与 SVG 的 `Client` 修为 `open_with`。修改后重新冻结，待第十轮复评。
- 方案设计独立审查第十轮复评（revision 40）：通过，阻断项 0，建议项 S39—S41，S29、S30 维持；`record-review` 接受（revision 41）。
- 用户在确认关卡提出第二组三点意见，并追问 NewWork 与并行工作的语义、为何不引入异步运行时。按回溯处理：退回取证补 `rust-std`（`async fn` trait 在 `rustc 1.100.0` 非 dyn 兼容的编译检查、标准库任务模块无执行器）；问题、综合、证伪审查未变并重新冻结；需求基线内容未变，用户确认沿用原确认；设计修订：
  1. 订阅改为对象安全的 `EventObserver` trait（`on_item(&mut self, &StreamItem)`），`subscribe(impl EventObserver)`，并保留闭包的 blanket 实现；SDK 不引入异步运行时，调用方在 `on_item` 内交接条目到自己的通道（DQ5、DQ6 以外的 DQ5 订阅候选，`probe_observer_hands_items_to_caller_channel_for_async_work`）。
  2. 交付语义改用调用方可见效果命名：`Delivery::{Unspecified, AfterCurrent, IntoCurrent, NewWork}`、`EffectiveDelivery::{Normal, IntoCurrent, NewWork}`、`Disposition::{Started, Waiting, Rejected}`、`DeliveryPolicy::DefaultAfterCurrent`、`CompletionKind::Input.inserted`；澄清 `NewWork` 是同一会话内另起独立工作而非新建会话，并新增 DQ14 说明并行工作共享事件流、按 `input` 关联区分、公开序号按送达顺序连续（DQ3、DQ14、DQ5）。
  3. `Conversation::interrupt`/`ConversationChannel::interrupt`/`InterruptAck`/`EntryName::Interrupt`/`ENTRY_INTERRUPT` 改为 `cancel(grace)`/`CancelAck`/`EntryName::Cancel`/`ENTRY_CANCEL`；`cancel(grace)` 期限内优雅收尾、超期由运行组件强制停止，结果经 `wait`/`outcome`/事件观察（`Cancelled` 或 `Unknown`）；`Outcome::Interrupted` 保留给非请求原因未完成的历史工作（DQ7、DQ2、DQ9 相关条目）。
  - 契约验证同步更新：场景用例 84 个、探针 16 个、使用方代码 2 个文件（`caller_roles.rs` 6 个测试函数）、变异检查 42 项；全部通过。两张图由 `excalidraw-diagrammer` 子代理核对修订并重新导出。待新一轮独立审查。
  - 同时把这次反馈沉淀进工作流：`docs/WORKFLOW.md` 方案设计 rubric 重写为“依据与过程”和“契约质量”两组（新增 R15—R23，覆盖一词一义、调用方语义命名、选项后果、完成点与期限、接口职责划分、回调与并发约定、身份稳定、前后一致、示例说得通），契约走查表回归事实清单，工具新增 `DESIGN_*` 内容检查只判断“写了没有”，规范版本升到 4（两个专题已 `migrate`）；作图与评审固定由专职子代理承担。
- 方案设计独立审查第十一轮（revision 56）：不通过，阻断项 B24—B28（关闭与恢复没有写明期限、完成点与超期后的处理；同类操作的期限参数不一致且自检与契约相反；`on_item` 未写明调用线程与句柄并发约定；空闲时 `AfterCurrent` 的契约注释、桩与探针不一致；`contract-verification/AGENT-006-SDK/README.md` 探针数与实跑不一致），建议项 S42—S48，S29、S30、S40 维持。处理：
  - B24、B25：`Client::close(grace: Timeout)` 与 `Client::resume_conversation(id, timeout: Timeout)` 由调用方给出期限并原样交给运行组件（`Engine::shutdown(grace)`、`Engine::resume(conversation, events, timeout)`）；DQ7 写明关闭的完成点、三种 `CloseOutcome` 的结局与终态（三种结局都保持 `Closed`）、`PartialFailure.pending` 为运行组件给出的不透明未完成项标识；DQ8 写明恢复同步完成、超时为 `Sdk(SdkError{kind: Timeout})` 且不创建会话；SDK 不另设计时器、不中断超期未返回的运行组件调用，写入调用方义务与未解决限制。
  - B26：契约与 DQ5 写明 `on_item` 在触发送达的线程上同步、按订阅串行调用（`RawEventSink` 在调用 sink 的线程上，SDK 生成的 `Submitted`/`Closed` 在调用 `submit`/`Subscription::close`/关闭的线程上），调用期间 SDK 持有内部状态锁，不得重入同一入口或获取触发线程已持有的调用方锁；`Client`、`Conversation`、`Subscription` 声明为 `Clone + Send + Sync`，可跨线程并发调用、并发调用之间不承诺先后；补 `probe_observer_runs_synchronously_on_triggering_thread`、`probe_shared_handles_are_send_and_sync`。
  - B27：空闲时 `AfterCurrent`、`IntoCurrent`、`NewWork` 都按普通提交处置为 `Started{Normal}`，`Waiting` 只在运行中出现；契约注释、DQ3、桩的忙闲跟踪、设计正文与探针统一，探针改名为 `probe_submit_while_idle_with_after_current_is_normal` 并断言 `Started{Normal}`；删除桩里不再使用的 `queue_next_submit`。
  - B28：`contract-verification/AGENT-006-SDK/README.md` 探针数改为 21，同步当前状态与变异检查 46 项。
  - 建议项：S42 导语来源对照补 DQ5；S43 `ConversationState` 来源改为 `StateChanged` 事件报告 `Terminated`；S44 探针名改为 `probe_wait_after_terminated_conversation_returns_settled_outcome_not_error`；S45、S46 两张图由 `excalidraw-diagrammer` 子代理重新导出与同步参数名；S47 两种形态循环补注释；S48 DQ5 来源对照补 `rust-std` 的 `trait-design.md`。S29、S30、S40 维持前轮说明。
  - 契约验证同步：场景用例 84 个、探针 21 个、使用方代码 2 个文件、变异检查 46 项（新增关闭期限、关闭标记 `Closed`、恢复期限三条变异）；全部通过。修改后重新冻结，待第十二轮复评。
- 需求基线第 9 版（revision 65，用户确认）新增 28 个判定场景后的补充（设计第十二轮送审前）：
  - `Outcome::Cancelled` 增加 `reason` 字段（F08-S8）；`SdkError` 增加结构化 `code` 与 `correlation` 字段（F08-S9），`detail` 保留为其余不透明细节；`ExtensionState` 增加 `Failed{reason}` 区分加载失败与被拒绝（F09-S9、F10-S6）；`RejectedKind` 增加 `Unsupported`（N01-S5）；运行组件接口 `RawEventKind` 增加 `InvalidInteractionRequest`，SDK 不把它登记为待答，关联输入以 `Outcome::Failed{kind: Error, reason}` 结算（F05-S9）。
  - 最简实现与桩同步：无效交互请求结算；桩增加运行中设置诊断、工具、扩展、信任边界与按类别拒绝提交的方法。
  - 契约验证同步：新增 28 个判定场景用例（`use_cases_f01_f05.rs`、`use_cases_f06_f10.rs`、`use_cases_n.rs`）与 `caller_roles.rs` 的 `app_caller_covers_requirement_scenarios_round_nine`；场景用例 112 个（97 判定 + 15 补充）、探针 21 个、使用方代码 2 个文件（`caller_roles.rs` 7 个测试函数）、变异检查 46 项（新增无效交互请求结算一条变异）。全部通过。修改后重新冻结，待第十二轮复评。
- 方案设计独立审查第十二轮复评（revision 68，`design-review-round12.md`）：不通过，阻断项 B29—B32（变异检查数量 45 与 46 自相矛盾、不支持并行 `NewWork` 的拒绝类别在 DQ3/DQ14 与枚举表矛盾、公开枚举表遗漏 `RawEventKind::InvalidInteractionRequest`、新判定场景未写进观察、审批、扩展三类的角色函数且 F08-S8 未展示事件观察），建议项 S49—S53 与维持的 S47。处理：
  - B29：变异检查规则数与清单统一为 46，并补入“无效交互请求不结算为错误结果”。
  - B30：DQ3、DQ14 改为 `Rejected{kind: Unsupported, reason}`。
  - B31：`RawEventKind` 公开枚举表补 `InvalidInteractionRequest{request, reason}` 与结算规则。
  - B32：`observer_reads_events_and_history` 补 F04-S7、F04-S8、F05-S9（观察侧）、F08-S8（经订阅事件）、F10-S5；`approver_answers_requests` 补 F05-S8、F05-S10；`extension_provider_declares_and_reads_effect` 补 F09-S9、F09-S10、F10-S6；`app_caller_covers_requirement_scenarios_round_nine` 的 F08-S8 段补事件观察断言；设计“使用方代码”覆盖清单同步。
  - 建议项：S49 在“未解决限制”与“契约修订记录”写明测试形态；S50 R16 与可被推翻的断言表改写“排队”措辞；S51 测试与桩清理旧词（`queue`/`steer`/`queued` 与桩参数 `session`）；S52 N01-S5 补 `NewWork` 的 `Unsupported` 分支；S53 `contract-review.md` 补第七轮之后的契约修订汇总。S47 随 S53 处理。
  - 文档拆分：正式设计内容保留在 `design.md`；契约评审后的修订、使用方代码改动与各轮审查回应移到本文件 `design-revisions.md`，`design.md` 的“契约验证”保留契约评审结论与指向记录文件的链接。修改后重新冻结，待第十三轮复评。
- 方案设计独立审查第十三轮复评（revision 69，`design-review-round13.md`）：不通过，阻断项 B33（两张嵌入图的 `Engine` 签名仍是修订前的 `open(conversation, sink)`、`resume(conversation, sink)`、`shutdown()`，与契约和正文的期限参数矛盾），建议项 S54—S60。处理：
  - B33：两张图（源文件与 SVG）由 `excalidraw-diagrammer` 子代理同步为 `open(conversation, events)`、`resume(conversation, events, timeout)`、`shutdown(grace)`，`ConversationChannel::replace(successor, events)` 一并统一；`design-system` 的措辞统一为“承接该会话的操作与事件回传”。
  - S54：正式设计开头的用户反馈与修订经过移到本文件“设计反馈与修订经过”，`design.md` 只保留输入、边界、代码位置与记录文件链接。
  - S55：正文关键流程中 `Engine::open`、`Engine::resume` 与 `replace` 的参数名统一为契约里的 `events`。
  - S56：“三个专职角色函数”改为“三个角色的四个专职函数”。
  - S57：本文件标题层级统一，删除重复的“当前契约验证数量”，数量以 `design.md` 的“契约验证”为准。
  - S58：“经开调用路径”改为“经公开调用路径”。
  - S59：R16 自检改为“公开契约的名称未使用……；正文只在说明拒绝理由或来源机制时提及”。
  - S60：F05-S4—S06 观察侧断言仍在 `approver_answers_requests` 内，属前几轮已接受的写法，本轮不改，后续改动时再移入观察函数。
  - 章节顺序：按用户意见把 DQ14 从 DQ5 之后移到 DQ13 之后，使决策编号连续；删除“领域模型与对外契约”下重复的“外部依赖”子节，其内容并入文末“外部依赖”。修改后重新冻结，待第十四轮复评。
