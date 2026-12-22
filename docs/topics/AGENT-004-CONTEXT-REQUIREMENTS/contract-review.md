# AGENT-004 Context 方案设计契约评审

## 审查对象与范围

- 审查对象：`contract-verification/AGENT-004-context/src/contract.rs` 的公开面（公开类型、角色对象、提供方端口），以及 `tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs` 中的使用方代码与用例。
- 辅助参照：`src/stubs.rs` 与 `src/minimal.rs` 仅用于理解契约语义和构造反例，最简实现不作为判据。
- 判定依据：`docs/topics/AGENT-004-CONTEXT-REQUIREMENTS/requirements.md`（已确认需求基线）与 `docs/rubrics/design-contract.md` 的 R8、R9、R15—R23。
- 未读取：`design.md`、`design-revisions.md`、作者对话、推理过程与未冻结草稿。
- 范围限制：R19 要求“划分方式对照过目标语言标准库或官方指南里的同类做法，并记在来源对照中”。该对照不在契约验证目录的冻结材料中，`design.md` 按契约评审边界未读取，因此本审查无法核实此项，不把它列为阻断项。

## 结论

**不通过。** 契约骨架、使用方代码与用例能编译并通过全部已登记用例，但按 `design-contract.md` 逐项证伪后存在 10 项阻断项，集中在公开变体最小性、命名与表示一致性、投影操作后果、步骤级操作的作用对象、提供方端口划分、并发与重入约定、取消语义，以及使用方代码与契约的对应关系。建议项 11 项。

## 阻断项

### B1（R8）公开变体没有需求或用例支撑，且与既有变体语义重叠

- 原文与位置：
  - `src/contract.rs:777`：`UnknownReference(ReferenceId),`
  - `src/contract.rs:311`：`ModelCapabilityProjection,`
  - `src/contract.rs:96`：`ToolResult { missing: bool },`
- 违反标准：R8“每个公开类型、变体、配置项和扩展点都对应到需求或约束，没有为未确认的未来需求预留”；R15“处置相同的不拆成两个词”。
- 反例与为何阻断：
  - `ContextError::UnknownReference` 在整个契约、最简实现和用例中没有任何生产者：`read_externalized` 对未知引用返回 `ReadBackResult::ReadFailed`（`probes.rs:67-75`，断言在 `:72`），`observer.reference` 返回 `None`。调用方拿到 `ReadFailed` 无法区分“引用不存在”和“存储读取失败”，而契约又声明了一个从不返回的 `UnknownReference`，两处对同一情形给出不同答案。
  - `GeneratedReason::ModelCapabilityProjection` 没有任何生产者（仅 `contract.rs:311` 定义）；`minimal.rs` 与用例只产生 `MediaPlaceholder` 和 `CapabilityConversion`。它与这两个具体原因语义重叠，调用方看到 `Generated(...)` 时不知道应在何时得到哪一个。
  - `MaterialKind::ToolResult { missing }` 没有任何场景或使用方代码构造；缺失工具结果的判定场景 F03-S4 走的是 `ToolSource::results`（`use_cases.rs:703-725`），最简实现里该变体只出现在 `minimal.rs:323` 的兼容分支。需求中资料提供方不提供工具结果，此变体属于为未确认情形预留。
- 修改建议：删除 `UnknownReference`（或让未知引用返回它并同步修改 `probes.rs`）；删除 `ModelCapabilityProjection` 或说明它与 `CapabilityConversion`、`MediaPlaceholder` 的互斥关系并补生产者与用例；删除 `MaterialKind::ToolResult`，或给出需求依据与判定场景。

### B2（R15、R22）步骤与尝试的命名和表示不一致

- 原文与位置：
  - `src/contract.rs:26-31`：`/// 修订或运行中变化生效的请求边界：从该步骤的该次请求（尝试序号）起生效。` / `pub request: u32,`
  - `src/contract.rs:622`：`pub old_model_compression: Option<(StepId, u32)>,`
  - `src/contract.rs:607`：`Recovered { step: StepId, attempt: u32 },`
  - `src/contract.rs:632-636`：`Switched { step: StepId, attempt: u32, record: SwitchRecord },`
- 违反标准：R15“对外契约里每个词只指一件事……处置相同的不拆成两个词”；R22“同一概念在返回值、事件和历史里用同一名称和同一表示，不一致的地方写明理由”。
- 反例与为何阻断：同一个“第几次尝试”的值在 `AttemptRecord.attempt`、`AttemptResult.attempt`、`LossRecord.attempt` 中都叫 `attempt`，到了 `Boundary` 却叫 `request`（注释自己写明是“尝试序号”）；同时 `request` 在 `AssembleRequest`、`RequestConditions` 中指调用方的组装请求或模型请求，一词两义。调用方要把 `VisibleEntry.effective`、`RevisionRecord.effective`、`InputAcceptance.effective_at` 与 `AttemptRecord.attempt` 对齐时，必须知道 `Boundary.request` 就是尝试序号。此外同一个（步骤，尝试）二元组有三种表示：`Boundary { step, request }`、元组 `(StepId, u32)`、命名字段 `{ step, attempt }`，没有说明理由。
- 修改建议：把 `Boundary.request` 改名为 `attempt`（或引入统一的 `AttemptRef { step, attempt }` 并在 `Boundary`、`SwitchRecord.old_model_compression`、`ErrorOutcome::Recovered`、`SwitchOutcome::Switched` 中复用）；若保留 `Boundary` 的“请求边界”语义，写明它与尝试序号的对应关系，不再使用 `request` 字段承载尝试序号。

### B3（R15）`ContextError::UnknownMaterial` 一义两用，探针固化了误导性错误

- 原文与位置：
  - `src/contract.rs:776`：`UnknownMaterial(MaterialId),`
  - `tests/probes.rs:158-164`：对已在上下文中的引用条目再次外部化，断言 `ContextError::UnknownMaterial(input_entry)`
  - `tests/probes.rs:42-57`：对不存在的材料应用投影与外部化，同样断言 `UnknownMaterial`
- 违反标准：R15“调用方处置不同的两件事不共用一个词”。
- 反例与为何阻断：`apply_projection` 返回 `UnknownMaterial` 表示目标 id 不在当前上下文中；`externalize` 对已经外部化或非文本的条目也返回 `UnknownMaterial`，但该材料明明存在（调用方刚从 `context` 里读到它）。调用方对这两种情况的处置不同（前者是 id 写错，后者是条目形态不支持外部化），却拿到同一个错误；按名称排查会误以为 id 不存在。探针把这一语义固化下来。
- 修改建议：为“条目存在但不是可外部化的文本（或已是引用）”增加独立错误变体（如 `NotExternalizable(MaterialId)` 或 `AlreadyExternalized(ReferenceId)`），或把 `externalize` 定义为幂等返回既有引用；同步修改探针。

### B4（R15、R17）`ProjectionOperation` 变体后果不完整，`Filter` 与 `Omit` 无可区分语义

- 原文与位置：
  - `src/contract.rs:650-685`：`ProjectionOperation` 七个变体均无注释
  - `src/contract.rs:651-654` `Filter { target, provenance }` 与 `:655-658` `Omit { target, provenance }`
  - `src/minimal.rs:1027-1039`：`Filter` 与 `Omit` 落在同一分支，都删除条目并记录 `FilteredOrOmitted`
  - `tests/use_cases.rs` 只使用 `Truncate`（`:640`）、`Summarize`（`:684`）、`Replace`（`:761`）、`Omit`（`:787`）；`Filter`、`ConvertMedia`、`SynthesizeMissingResult` 没有任何经 `apply_projection` 的用例
- 违反标准：R17“每个可选语义（枚举变体、选项、策略、默认值）写明选择后的可观察后果：作用在哪个对象上……不支持时怎样报告”；R15“处置相同的不拆成两个词”。
- 反例与为何阻断：调用方无法从契约判断何时应选 `Filter`、何时应选 `Omit`，两者后果完全相同且 `Filter` 无任何用例。其余变体的后果也未在契约中写明：哪些变体添加 `Derived`、`Synthesized`、`ErrorMarker`、`Truncated` 注解，对应哪个 `LossCategory`，`provenance: Option<MaterialId>` 的 `None` 是否表示 `Provenance::Unavailable`，对非文本条目或引用条目应用投影会怎样。用例只覆盖了部分组合。
- 修改建议：合并 `Filter` 与 `Omit`（或写明二者可观察后果的差别并各补用例）；在契约注释中逐个写明变体对条目内容、注解、损失类别和 `provenance` 的影响，并补充 `ConvertMedia`、`SynthesizeMissingResult` 经 `apply_projection` 的用例。

### B5（R17、R18）步骤级操作未定义作用在哪次尝试

- 原文与位置：
  - `src/contract.rs:834-840`：`pub fn apply_projection(&self, step: StepId, operation: ProjectionOperation) -> Result<(), ContextError>`
  - `src/contract.rs:842-849`：`pub fn externalize(&self, step: StepId, target: MaterialId, fallback: InlineFallback) -> Result<ExternalizeOutcome, ContextError>`
  - `src/contract.rs:879-881`：`pub fn tool_snapshot(&self, step: StepId) -> Result<ToolSnapshot, ContextError>`
  - `src/minimal.rs:1020-1025`、`:1186-1197`、`:1313-1317`：都作用于该步骤最后一次尝试
- 违反标准：R17“写明选择后的可观察后果：作用在哪个对象上”；R18“每个操作写明……完成从哪里观察”；R23“只看签名……说出它做什么”。
- 反例与为何阻断：一个步骤可以有多次尝试（重试、溢出恢复、模型切换后）。签名只给 `step`，不给 `attempt`；用例全部在单次尝试的步骤上调用（如 `use_cases.rs:636-647`、`:818-833`），因此无法看出：对已有两次尝试的步骤调用 `apply_projection` 是修改第二次尝试、两次都改，还是新建一次尝试；`externalize` 作用于哪个尝试的条目；`tool_snapshot(step)` 返回哪次尝试的快照（`ToolSnapshot` 本身也没有 `attempt` 字段，调用方无法核对）。这直接影响“已发出的尝试不被后续事实改写”的边界。
- 修改建议：给这些操作增加 `attempt` 参数，或明确规定并命名“当前尝试”（例如 `current_attempt(step)`）并在返回类型上带 `attempt`；补充多尝试步骤下的用例。

### B6（R22、R23）`AttemptRecord`“产生后内容不被后续事实改写”与用例和实现矛盾

- 原文与位置：
  - `src/contract.rs:564`：`/// 一个步骤或尝试的完整记录；产生后内容不被后续事实改写。`
  - `src/minimal.rs:744-745`：`record_model_error` 把最后一次尝试的 `outcome` 改为 `Failed(class)`
  - `src/minimal.rs:959-961`：`cancel` 把最后一次尝试的 `outcome` 改为 `Cancelled`
  - `src/minimal.rs:1021-1025`、`:1186-1197`：`apply_projection` 与 `externalize` 原地改写最后一次尝试的 `context`
  - `tests/use_cases.rs:638-648`、`:680-691`、`:1294-1327`：用例依赖 `apply_projection` 改写后从 `observer.context(step, 1)` 读到新内容，以及 `cancel`/`record_model_error` 改写 `outcome`
- 违反标准：R22“同一概念在返回值、事件和历史里用同一名称和同一表示”；R23“注释和变量名说的事与代码一致”。
- 反例与为何阻断：`assemble` 返回时 `AttemptRecord` 已经产生，随后 `apply_projection`/`externalize` 会改写它的 `context`，`record_model_error`/`cancel` 会改写它的 `outcome`；契约却声明“产生后内容不被后续事实改写”。调用方据此认为拿到的是不可变记录，实际观察到的记录会变化；也无法判断哪些字段可变、何时冻结。需求 F05-S8 的原话是“已发出的尝试不被后续事实改写”，契约把“已发出”扩大成了“产生后”，而契约没有“发出”这一可观察点。
- 修改建议：把注释改为“已发出的尝试的快照与上下文不被后续事实改写；当前尝试在发出前可被投影操作修改，`outcome` 随错误或取消更新”，或在契约中定义尝试从可修改到已发出的边界并让 `AttemptRecord` 区分这两种状态。

### B7（R19）提供方端口把一组只读事实逐项加方法

- 原文与位置：
  - `src/contract.rs:261-266`：`ToolSource` 要求实现 `declarations`、`executable`、`results`、`calls` 四个无参方法
  - `src/contract.rs:255-258`：`HistorySource` 要求实现 `raw_facts`、`activity_history` 两个无参方法
  - `src/contract.rs:242-247`：`InstructionSource` 的 `instructions` 与 `conflicts`（后者有默认实现）
  - `src/contract.rs:269-278`：`ModelSource` 要求实现 `capability`、`route`、`usage` 三个方法
- 违反标准：R19“一组只读事实用值返回而不是逐项加方法；必须实现的方法尽量少”。
- 反例与为何阻断：工具提供方必须实现四个方法才能注入，历史提供方必须实现两个，指令提供方必须实现两个（其中一个可默认）；这些方法都是无参只读事实的逐项列举，彼此没有状态转换或不同调用时机。实现方无法只提供自己有的那部分而不写空实现；新增一类事实就要改 trait 和所有实现方。`ModelSource` 的 `capability`/`route`/`usage` 以不同键查询，情况略有不同，但 `capability` 与 `route` 都以 `model: &str` 为键却拆成两个方法，同样可以合并为一次查询结果。
- 修改建议：把每个提供方的只读事实收拢为一个值返回（如 `ToolFacts { declarations, executable, results, calls }`、`HistoryFacts { raw_facts, activity_history }`、`InstructionFacts { instructions, conflicts }`、按模型查询返回 `ModelInfo { capability, route }`），或说明各方法确实对应不同的调用时机或变化原因并给出用例证据。

### B8（R20）缺少线程、调用顺序、阻塞、重入与异步接入约定

- 原文与位置：
  - `src/contract.rs:4`：`//! 全部操作同步返回；不引入运行时，不包含 Provider 协议转换。`
  - `src/contract.rs:242-289`：六个提供方端口均为 `Send + Sync`，方法均为同步返回，无任何调用约定注释
  - `src/minimal.rs:637` 与 `:249-265`：`assemble` 先持有内部 `Mutex`，再在锁内调用 `models.capability`、`instructions.instructions()`、`materials.materials()` 等提供方方法
- 违反标准：R20“契约调用边界另一侧代码的每一处，以及允许并发使用的每一处，写明在哪个线程上、按什么顺序调用，能否阻塞和重入，处理得慢或失败时对方能看到什么，同步与异步的边界在哪里、需要异步的一方怎样接入”。
- 反例与为何阻断：提供方实现者只看到 `Send + Sync` 和同步方法，无法知道：(1) 这些方法是否会被并发调用，还是在同一把锁内串行调用；(2) 方法内能否阻塞（做网络或磁盘 I/O）；(3) 能否回调 `ContextCaller`、`ContextObserver`、`ProviderView`——最简实现在持锁期间调用提供方方法，重入会直接死锁；(4) 异步运行时中的实现应如何接入（在同步方法里阻塞等待，还是由调用方 `spawn_blocking`）；(5) 指令、资料、历史、工具提供方取数失败时调用方看到什么——这些端口没有失败返回，失败只能表现为空 `Vec`，与“没有内容”无法区分。契约只写了“同步返回、不引入运行时”，没有回答上述问题。
- 修改建议：在契约中增加并发与回调约定：提供方方法在调用线程上同步调用；是否在内部锁内调用；不得重入上下文对象（否则死锁）；允许阻塞及其后果；异步实现方的接入方式；各提供方失败的报告方式（或明确这些来源不承诺失败报告，并说明空结果的语义）。同步与异步边界可保留“不引入运行时”，并补充“需要异步的提供方在方法内自行等待或在调用方线程外完成”。

### B9（R18）`cancel` 的完成点、作用范围、终态与不承诺缺失，覆盖行为未定义

- 原文与位置：
  - `src/contract.rs:814-816`：`pub fn cancel(&self, step: StepId) -> Result<(), ContextError>`
  - `src/contract.rs:557-562`：`AttemptOutcome { Prepared, Failed(ErrorClass), Cancelled }`
  - `src/minimal.rs:956-963`：无条件把最后一次尝试的 `outcome` 设为 `Cancelled`
  - `src/minimal.rs:744-745`：`record_model_error` 无条件把最后一次尝试的 `outcome` 设为 `Failed(class)`
  - `tests/use_cases.rs:1294-1327`（F05-S8）只覆盖“已准备好、未失败”的尝试
- 违反标准：R18“可能长时间进行的操作（等待、取消、关闭、恢复）写明期限由谁给出、期限内怎样收尾、超期后升级成什么、每种结局对应哪个终态，以及不承诺什么”。
- 反例与为何阻断：签名看不出 `cancel` 取消的是整个步骤、最后一次尝试还是全部在途尝试，返回时事情是否已经做完，完成后从哪里观察（只能从 `AttemptRecord.outcome` 推断）。对已经 `Failed` 的尝试调用 `cancel` 会把 `Failed(Other)` 覆盖成 `Cancelled`，对已 `Cancelled` 的尝试调用 `record_model_error` 又会覆盖成 `Failed`；契约和用例都没有定义这种覆盖是否允许。需求 F05 的边界明确“不规定取消的响应时限”，契约却没有任何“不承诺什么”的表述。
- 修改建议：在 `cancel` 上写明作用范围（例如只作用于步骤的最后一次尝试）、返回即完成、终态如何观察、对已失败或已取消尝试的处理，以及“不承诺取消的响应时限”；补充“失败后取消”和“取消后报错”的探针用例。

### B10（R23）使用方代码注释与代码不一致，工具提供方的调用记录在 `ContextCaller` 上不可达

- 原文与位置：
  - `tests/caller_roles.rs:37` 注释“读取自己提供的资料是否进入”，代码 `:55-63` 只读自己的输入字段 `let _include = item.include;`（`:61`），没有读取 `AssemblyResult.inclusions`
  - `tests/caller_roles.rs:86` 注释“读取工具快照与调用记录”，函数 `:112-117` 返回 `vec![]`（`:116`），没有读取调用记录
  - `tests/caller_roles.rs:119` 注释“提供能力、路由、用量与错误类别”，但 `ModelSource`（`src/contract.rs:269-278`）没有错误类别方法，错误类别由 `ContextCaller::record_model_error`（`src/contract.rs:802-808`）传入
  - `src/contract.rs:789-890`：`ContextCaller` 没有 `call_records`，只有 `ContextObserver::call_records`（`src/contract.rs:927-929`）；而 `tests/caller_roles.rs:112` 的 `tool_provider` 只拿到 `&ContextCaller`，返回类型却是 `Vec<CallRecord>`
- 违反标准：R23“设计里的使用方代码、契约走查和关键流程能按字面读通……注释和变量名说的事与代码一致；结果与断言的来源一致”；R19“不同调用方需要的能力分开成各自的最小接口”。
- 反例与为何阻断：三个角色的使用方代码都与其注释不符：指令与资料提供方没有看到“进入或未进入”的结果（F01-S2/S3 的可观察结果只经 `ContextCaller::assemble` 的返回值暴露，该角色未拿到）；工具提供方声明读取调用记录，但传给它的 `ContextCaller` 根本没有 `call_records`，函数只能返回空列表，需求 F02-S13 要求工具提供方看到的调用记录对应关系在使用方代码里没有落点；模型提供方注释中的“错误类别”并不由 `ModelSource` 提供。这些代码能编译通过，但按字面读不通，也无法证明相应角色确实能在契约上完成需求承诺的观察。
- 修改建议：让 `instruction_provider` 接收并读取 `AssemblyResult.inclusions`（或为提供方增加读取进入结果的入口）；给 `tool_provider` 传入可读取调用记录的对象（`ContextObserver` 或 `ContextCaller` 增加 `call_records`），并返回实际读到的记录；修正 `model_provider` 注释，说明错误类别经应用调用方报告给上下文。

## 建议项

1. **R8、R22：重复类型与冗余字段。** `ReadResult`（`src/contract.rs:232-237`）与 `ReadBackResult`（`:706-711`）变体完全相同；`InlineFallback`（`:688-692`）与 `ExternalizeFallback`（`:700-704`）表达同一选择但命名不一致（`RetainInline` / `InlineRetained`）；`CallRecord.snapshot_step`（`:737`）在绑定成功时恒为 `Some(call.step)`、失败时为 `None`，与 `binding` 信息重叠且无用例断言。建议合并或说明各自存在理由，统一命名。
2. **R8：`LossCategory::MediaOmitted` 无生产者与用例。** `src/contract.rs:442` 的变体对应需求 F03-S5 的“省略”，但 `minimal.rs` 与用例只产生 `MediaPlaceholder`。建议写明媒体在何种条件下被省略并补用例，或删除该变体。
3. **R9：`Scope` 注释与 `SourceName` 用法不一致。** `src/contract.rs:37` 写“材料作用域，由来源提供”，但 `Scope::History`、`Scope::RuntimeInput` 由上下文赋予（`minimal.rs:379`、`:443`），当前输入与迟到结果的作用域也由上下文指定（`:470`、`:455`）；`ExternalizedReference.store: SourceName`（`contract.rs:717`）把“材料来源名称”用于外部存储方名称，且该值由上下文生成（`minimal.rs:1179`）。建议修改注释或为存储方名称定义独立类型。
4. **R9、R22：模态词汇未统一。** `ModelCapability.modalities: Vec<String>`（`contract.rs:179`）与 `MediaKind`（`:87-91`）是同一“媒体模态”概念的两种表示，契约没有定义两者的对应词表；`minimal.rs:88-94` 的 `image`/`audio` 映射只是实现细节。建议引入共享的模态类型或写明字符串词表。
5. **R16：部分名称表达架构位置或上下文动作。** `ContextPorts`（`contract.rs:297`）使用架构术语“Ports”，需求角色名为“提供方”；`ModelSource::switch_compression_succeeds`（`:275`）以上下文的“切换”动作命名提供方事实，参数名 `_model` 也未说明是旧模型还是新模型；工厂函数 `context(ports)`（`:981`）与 `ContextCaller::context(step, attempt)` 同名，一词指两个对象。建议改名或补充说明。
6. **R17：`SwitchRecord.pending_input_retained: bool` 的 `false` 有歧义。** `contract.rs:627` 的字段在“没有待处理输入”和“待处理输入未被保留”两种情况下都是 `false`；最简实现中失败时总是保留待处理输入（`minimal.rs:824`），所以 `false` 实际只表示“没有待处理输入”。建议改为 `Option<bool>` 或独立状态枚举。
7. **R17、R18：预算配置与模型选择优先级未说明。** `BudgetConfig.max_estimated_tokens`（`contract.rs:483`）在契约与用例中没有后果说明（只在 `BudgetUsageReport.configured_limit` 出现，`caller_roles.rs:14-16` 设置了 `Some` 但无断言）；`change_model_selection`（`contract.rs:822`）与下一次 `assemble` 的 `AssembleRequest.model` 谁优先，契约未写明（`minimal.rs:638-641` 让待处理选择覆盖请求参数），用例只验证了 `retry`（`use_cases.rs:1393-1425`）。建议补充说明与用例。
8. **R15、R18：`AttemptOutcome::Prepared` 的语义与完成观察。** `contract.rs:558-562` 中 `Prepared` 是尝试在上下文中产生的初始状态，模型请求是否完成由边界外决定；用例 F05-S1“给定一次请求完成”读到的仍是 `Prepared`。建议在契约中写明 `Prepared` 表示上下文已完成准备且未报告失败或取消，以及调用方从哪里观察模型请求的完成。
9. **R21：契约骨架的角色对象持有最简实现类型。** `ContextCaller`、`ContextObserver`、`ProviderView` 的私有字段均为 `Arc<crate::minimal::Engine>`（`contract.rs:786`、`:895`、`:959`）。私有字段不暴露给调用方，但契约骨架本身依赖 `minimal` 模块，更换实现必须改 `contract.rs`。建议在契约骨架中使用不透明句柄或把角色对象实现移出契约文件。
10. **R19：`InstructionSource` 与 `MaterialSource` 拆分缺少独立使用方证据。** 需求中两者同属“指令与资料提供方”，`caller_roles.rs:248-249` 把同一个 `Arc` 分别转换成两个端口注入；若没有只提供其中一种的实现方，拆成两个 trait 只会增加实现和注入负担。建议确认是否存在独立实现方，或合并为单一端口；同时补记 R19 要求的来源对照。
11. **R23：部分角色使用方代码未覆盖需求承诺的观察。** `history_provider`（`caller_roles.rs:81-84`）读取的 `caller.activity_history()` 是历史提供方自己提供的输入，不是模型可见上下文中的历史投影（需求 F05 要求读取投影结果）；`tool_provider` 调用 `externalize` 后没有处理 `ExternalizeOutcome`（`:115`）；`instruction_provider` 未读取进入结果（见 B10）。建议补全使用方代码中的观察步骤。

## 可执行证据

- `cargo test -p agent004-context-contract --locked`：重新运行通过。结果：`caller_roles` 1 passed、`probes` 10 passed、`use_cases` 57 passed，库与文档测试 0；与 `contract-verification/AGENT-004-context/README.md` 记录的“57 个场景、10 个探针、7 个角色使用代码已全部通过”一致。
- `cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings`：重新运行通过，无警告；与 README 记录一致。
- `cargo fmt --all -- --check`：重新运行通过；与 README 记录一致。
- `./contract-verification/AGENT-004-context/mutation-check.sh`：**未复现**。该脚本会临时改写 `src/minimal.rs`，自动模式权限拒绝执行；README 记录“变异检查 15 项全部被用例发现”，本审查未核实，不记为已核实。

## 汇总

- 阻断项总数：10
- 建议项总数：11

## 第二轮复核

### 第一轮阻断项状态

- **B1（R8）已解决。** `UnknownReference`、`ModelCapabilityProjection`、`MaterialKind::ToolResult` 均已删除；`MaterialKind` 只剩 `Text` 与 `Media(MediaKind)`（`contract.rs:100-104`），`GeneratedReason` 只剩 `MediaPlaceholder` 与 `CapabilityConversion`（`:338-343`），`LossCategory` 已删除 `MediaOmitted`（`:465-472`）。在 `src/` 与 `tests/` 中检索确认无残留引用。
- **B2（R15、R22）已解决。** `Boundary` 改为 `{ step: StepId, attempt: u32 }`（`contract.rs:33-38`），`SwitchRecord.old_model_compression` 改为 `Option<Boundary>`（`:651-652`），`ErrorOutcome::Recovered` 与 `SwitchOutcome::Switched` 使用同名命名字段；`use_cases.rs` 中的构造与解构已同步（如 `:182-185`、`:1226-1229`）。剩余措辞问题见建议项。
- **B3（R15）已解决。** 新增 `ContextError::NotExternalizable(MaterialId)`（`contract.rs:807-808`），`externalize` 对已引用或非文本条目返回该错误；`probes.rs:158-164` 已改为断言 `NotExternalizable`；未知材料仍为 `UnknownMaterial`（`probes.rs:42-64`）。`UnknownReference` 已删除，`read_externalized` 注释写明未知引用与读取失败都返回 `ReadResult::ReadFailed`（`contract.rs:888`），探针 `probes.rs:68-75` 一致。
- **B4（R15、R17）已解决。** `Filter` 已删除，`ProjectionOperation` 六个变体各自写明对内容、注解、损失类别和 `provenance` 的后果（`contract.rs:678-719`）；新增探针 `probe_projection_convert_media_and_synthesize_missing_result`（`probes.rs:237-296`）覆盖 `ConvertMedia` 与 `SynthesizeMissingResult`，`Omit`/`Replace`/`Truncate`/`Summarize` 仍由场景用例覆盖。
- **B5（R17、R18）已解决。** `apply_projection`、`externalize`、`tool_snapshot` 注释均写明作用于当前（最近一次）尝试（`contract.rs:869`、`:878`、`:922`），新增 `current_attempt(step)`（`:893-896`），`ToolSnapshot` 增加 `attempt` 字段（`:426`）；探针 `probe_step_operations_target_current_attempt_only`（`probes.rs:298-333`）验证投影只改第二次尝试且 `tool_snapshot(step).attempt == 2`。
- **B6（R22、R23）已解决。** `AttemptRecord` 注释改为区分“已发出的尝试（此前的尝试）”与“当前（最近一次）尝试”，写明当前尝试在发出前可被投影与外部化修改上下文、`outcome` 随错误报告或取消更新（`contract.rs:593-594`）。最简实现只修改最后一次尝试，先前尝试保持不变；用例通过。
- **B7（R19）已解决。** 只读事实收拢为 `InstructionFacts`、`HistoryFacts`、`ToolFacts`、`ModelInfo`（`contract.rs:247-306`），端口改为 `facts()` 或 `info(model)` 单次取值；`stubs.rs` 已同步实现。
- **B8（R20）已解决。** 契约文件头部新增端口调用约定（`contract.rs:6-11`）：同步调用与调用线程、可能在内部锁持有时调用、同一实例串行、不得回调上下文对象、允许阻塞、异步实现自行等待或预先准备、不提供异步边界、指令/资料/历史/工具来源无失败返回、外部存储失败经结果类型报告。与最简实现持锁调用端口的行为一致（如 `minimal.rs:625`、`:674`）。
- **B9（R18）已解决。** `cancel` 注释写明作用于当前尝试、返回即完成、终态从 `AttemptRecord.outcome` 观察、`Prepared` 置为 `Cancelled`、`Failed` 或 `Cancelled` 保持不变、不承诺响应时限（`contract.rs:847-848`）；最简实现只在 `Prepared` 时改为 `Cancelled`（`minimal.rs:955-964`），`record_model_error` 对 `Cancelled` 保持不变（`:734-735`）；新增探针 `probe_cancel_keeps_failed_and_cancel_keeps_terminal_outcome`（`probes.rs:205-235`）覆盖失败后取消与取消后溢出报告。`record_model_error` 对已 `Failed` 尝试的溢出分支仍有新问题，见 B11。
- **B10（R23）已解决。** `instruction_provider` 改为读取 `assembled.inclusions`（`caller_roles.rs:66-69`）；`tool_provider` 接收 `&ContextObserver`，处理 `ExternalizeOutcome`，调用 `read_externalized` 并返回 `observer.call_records()`（`:120-141`）；`model_provider` 注释改为说明错误类别由应用调用方经 `record_model_error` 报告（`:143`）。角色用例通过。剩余使用方代码细节见建议项。

### 新阻断项

#### B11（R17、R18、R23）`record_model_error` 对已 `Failed` 尝试的溢出报告与契约注释不符

- 原文与位置：
  - `src/contract.rs:833-834`：`/// 记录该步骤当前（最近一次）尝试的模型错误：\`Prepared\` 置为 \`Failed(class)\`；` / `/// 已为 \`Cancelled\` 时保持不变并返回 \`OrdinaryFailure\`。\`Overflow\` 且原为 \`Prepared\` 时追加一次恢复尝试。`
  - `src/minimal.rs:734-741`：只检查 `last.outcome == AttemptOutcome::Cancelled`；其余情况无条件 `last.outcome = AttemptOutcome::Failed(class)`，随后只要 `class == ErrorClass::Overflow` 就追加恢复尝试。
  - `tests/probes.rs:205-235`：只覆盖 `Failed(Other)` 后取消、`Cancelled` 后 `Overflow`，未覆盖 `Failed` 后 `Overflow` 或重复报告。
- 违反标准：R18“恢复、失败、取消等结局对应哪个终态”；R17“每个可选语义写明选择后的可观察后果”；R23“注释和变量名说的事与代码一致”；探针未覆盖写错也能运行的写法。
- 反例与为何阻断：先对同一尝试报告 `ErrorClass::Other`，该尝试成为 `Failed(Other)`；再报告 `ErrorClass::Overflow`。按契约注释“`Overflow` 且原为 `Prepared` 时追加一次恢复尝试”，原状态不是 `Prepared`，不应追加恢复尝试（应返回 `OrdinaryFailure` 并保持原终态或按写明的方式处理）；最简实现却返回 `ErrorOutcome::Recovered { step, attempt: 2 }` 并把尝试 1 改写为 `Failed(Overflow)`、新增尝试 2。调用方据此无法依赖“只有 `Prepared` 尝试才会恢复”的契约条件，重复错误报告会产生额外尝试与不同的失败类别。此外，对 `Failed(Other)` 再报告 `Other` 也会原地改写终态类别，契约注释只说明 `Cancelled` 保持不变，未说明 `Failed` 是否可被覆盖。现有探针全部通过，说明该分支没有覆盖。
- 修改建议：在 `record_model_error` 中记录原状态，仅当原状态为 `Prepared` 时置为 `Failed(class)` 并按 `Overflow` 追加恢复尝试；对已 `Failed` 或 `Cancelled` 尝试明确保持原终态并返回 `OrdinaryFailure`（或把契约注释改为实际允许的行为并说明理由）。同步补充探针：`Failed(Other)` 后报告 `Overflow` 不新增尝试且终态不变；重复报告 `Other` 不改变终态。

### 第二轮建议项

1. **R8、R22：重复类型与命名。** `ReadBackResult` 已合并进 `ReadResult`（已解决）；`InlineFallback`（`contract.rs:723-726`）与 `ExternalizeFallback`（`:734-738`）仍表达同一选择而命名不一致（`RetainInline` / `InlineRetained`）；`CallRecord.snapshot_step`（`:764`）仍与 `binding` 信息重叠且无用例断言。
2. **R8、R17：媒体省略分支。** `LossCategory::MediaOmitted` 已删除，但需求 F03-S5 与 F03 可观察结果仍写“媒体占位或省略”。当前契约只有 `MediaPlaceholder` 与通用 `Omit`（记为 `FilteredOrOmitted`）；建议写明媒体省略是否统一走 `Omit` 且损失类别为 `FilteredOrOmitted`，或在契约中保留可区分语义并补场景；现有用例只验证占位。
3. **R9：`Boundary` 注释与用途。** `contract.rs:33` 的 `Boundary` 注释为“修订或运行中变化生效的边界”，同时被用作 `SwitchRecord.old_model_compression`（`:651-652`）的压缩位置（“所在独立步骤与尝试”）；建议调整类型注释或为该用途定义更贴切的说明。
4. **R9：`SourceName` 仍用于外部存储方。** `ExternalizedReference.store: SourceName`（`contract.rs:744`）与 `minimal.rs:1179` 仍把“材料来源名称”用于存储方名称；`Scope` 注释已修正（`:44`）。
5. **R9、R22：模态词汇未统一。** `ModelCapability.modalities: Vec<String>`（`contract.rs:179`）与 `MediaKind`（`:100-104` 引用处）仍无共享词表。
6. **R16：名称。** `ContextPorts`（`contract.rs:325`）仍用架构术语；工厂函数 `context(ports)`（`:1025` 附近）与 `ContextCaller::context(step, attempt)`（`:902`）仍同名。`ModelSource::compression_before_switch_succeeds`（`:303`）与参数 `_old_model` 已比第一轮清楚。
7. **R17：`SwitchRecord.pending_input_retained: bool`**（`contract.rs:657`）仍无法区分“没有待处理输入”与“未保留”。
8. **R17、R18：`BudgetConfig.max_estimated_tokens`**（`contract.rs:512`）仍无后果说明；`change_model_selection` 与 `AssembleRequest.model` 的优先级仍未写明。
9. **R15、R18：`AttemptOutcome::Prepared`** 的完成语义与模型请求完成的观察点仍未写明。
10. **R21：角色对象持有 `Arc<crate::minimal::Engine>`**（`contract.rs:817`、`:939`、`ProviderView` 处）仍存在，契约骨架依赖最简实现类型。
11. **R19：`InstructionSource` 与 `MaterialSource` 仍拆为两个 trait**，`caller_roles.rs:270-272` 仍把同一 `Arc` 转成两个端口注入；独立使用方证据与 R19 来源对照仍未提供。
12. **R23：使用方代码细节。** `history_provider` 仍硬编码 `caller.context(step, 1)`（`caller_roles.rs:93`），`tool_provider` 仍硬编码 `MaterialId(1)`（`:130`），`application_caller` 对只有 `base` 能力的提供方调用 `switch_model(..., "narrow")` 并忽略失败结果（`:26`）；建议改用 `current_attempt(step)`、显式断言切换失败分支，避免示例掩盖失败。
13. **R9、R18：未覆盖的错误分支。** `current_attempt` 对未知步骤、`ModelInfo.route` 对未知模型的取值没有探针或注释说明；建议补充。

### 可执行证据（第二轮）

- `cargo test -p agent004-context-contract --locked`：重新运行通过。结果：`caller_roles` 1 passed、`probes` 13 passed、`use_cases` 57 passed，库与文档测试 0；与 `README.md` 记录的“场景 57、探针 13、角色 7”一致。
- `cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings`：重新运行通过，无警告；与 README 一致。
- `cargo fmt --all -- --check`：重新运行通过；与 README 一致。
- `./contract-verification/AGENT-004-context/mutation-check.sh`：**未复现**。脚本会改写 `src/minimal.rs`，自动模式权限不允许执行；README 记录“变异检查 17 项全部被用例发现”，本审查未核实，不记为已核实。

### 第二轮汇总

- 第一轮阻断项：10 项；已解决 10 项，未解决 0 项。
- 第二轮新增阻断项：1 项（B11）。
- 第二轮阻断项总数：1
- 第二轮建议项总数：13

## 第三轮复核

### 第二轮阻断项状态

- **B11（R17、R18、R23）已解决。**
  - 契约注释已改为“`Prepared` 置为 `Failed(class)`，其中 `Overflow` 追加一次恢复尝试；当前尝试已为 `Failed` 或 `Cancelled` 时保持不变并返回 `OrdinaryFailure`”（`contract.rs:833-834`），条件与终态后果明确。
  - 最简实现 `record_model_error` 在修改状态前检查 `last.outcome != AttemptOutcome::Prepared`，已失败或已取消的尝试直接返回 `OrdinaryFailure`，不再改写终态或追加恢复尝试（`minimal.rs:733-736`）；只有 `Prepared` 才进入 `Failed(class)` 与 `Overflow` 恢复分支。
  - 新增探针 `probe_overflow_after_failed_or_repeated_error_does_not_recover`（`probes.rs:335-382`）覆盖：`Failed(Other)` 后再报 `Overflow` 保持 1 次尝试且终态为 `Failed(Other)`；重试后的 `Prepared` 尝试报 `Overflow` 返回 `Recovered { attempt: 3 }`；对恢复尝试再报 `Other` 只标记为 `Failed(Other)`、不追加尝试。用例通过。
- 复核修改是否引入新的阻断反例：`record_model_error` 的修改只收紧了状态判断，`cancel`、`retry`、溢出恢复等路径与既有场景用例、探针一致；其余契约骨架、使用方代码与用例未发现新的阻断问题。

### 新阻断项

无。第三轮未发现新的阻断反例；第一轮与第二轮的阻断项均已解决。

### 建议项

无新增建议项。第二轮列出的 13 项建议仍作为非阻断项保留；R19 要求的来源对照仍不在冻结材料中，第一轮的范围限制继续适用。

### 可执行证据（第三轮）

- `cargo test -p agent004-context-contract --locked`：重新运行通过。结果：`caller_roles` 1 passed、`probes` 14 passed、`use_cases` 57 passed，库与文档测试 0；与 `README.md` 记录的“场景 57、探针 14、角色 7”一致。
- `cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings`：重新运行通过，无警告；与 README 一致。
- `cargo fmt --all -- --check`：重新运行通过；与 README 一致。
- `./contract-verification/AGENT-004-context/mutation-check.sh`：**未复现**。脚本会改写 `src/minimal.rs`，自动模式权限不允许执行；README 记录“变异检查 17 项全部被用例发现”，本审查未核实，不记为已核实。

### 第三轮汇总

- 第二轮阻断项：1 项（B11）；已解决 1 项，未解决 0 项。
- 第三轮新增阻断项：0 项。
- 第三轮阻断项总数：0
- 建议项总数：13（沿用第二轮，非阻断）
