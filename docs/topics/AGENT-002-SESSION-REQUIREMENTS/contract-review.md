# AGENT-002 Session 方案设计契约评审

## 审查对象与范围

- 审查对象：`contract-verification/AGENT-002-session/src/contract.rs`（契约骨架）、`tests/caller_roles.rs`（使用方代码）、`tests/use_cases.rs`（场景用例）、`tests/probes.rs`（探针用例）。
- 依据：`docs/rubrics/design-contract.md` 的 R8、R9、R15—R23，以及 `docs/rubrics/common.md`；判定场景对照 `docs/topics/AGENT-002-SESSION-REQUIREMENTS/requirements.md`。
- 范围：只按契约质量各项检查契约骨架、使用方代码与用例，未读取设计正文与作者推理。结构与关联一致性由工具检查负责，本记录不重复列出。

## 结论

阻断项 11 项，建议项 8 项。契约骨架在“一词一义”“名称说调用方的事”“接口按职责划分”“回调与并发约定”“完成点与期限”上有真实反例，暂不满足契约评审的交接条件。

## 阻断项

### B1. R15 — `WriteError::HandleClosed` 同时表示“已关闭”和“被替换失效”

- 位置：`contract.rs:89`（`/// 句柄已关闭或被替换失效。` 的 `HandleClosed`）；`probes.rs:51-59`（`probe_invalidated_handle_write_rejected` 断言被替换失效的句柄写入返回 `Some(WriteError::HandleClosed)`）；`contract.rs:171-177`（`HandleStatus` 区分 `Invalidated` 与 `Closed`）。
- 反例：应用调用方写入失败后看到 `WriteError::HandleClosed`，但 `handle.status()` 同时可能是 `Invalidated`（运行实例被替换，句柄从未关闭）。两种情形调用方处置不同（已关闭可按标识重新选择；失效需重新加载运行实例再选择），契约却用同一个词“Closed”表示，且注释直接承认它覆盖两种原因。
- 修改建议：把写入错误拆成“句柄已关闭”与“句柄已失效”两个可区分类别（或统一改成不含“关闭”语义的名称并在状态里给出原因），让调用方只凭错误即可决定处置。

### B2. R8、R16 — 七个公开 trait 只是门面内部的 `Arc<dyn ...>` 转发，没有独立使用方

- 位置：`contract.rs:195`（`CloseWait`）、`676`（`ResponseDraftOps`）、`696`（`WorkOps`）、`911`（`HandleOps`）、`967`（`RuntimeOps`）、`1011`（`ReaderOps`）、`1070`（`StoreOps`）。
- 反例：这些 trait 只被本 crate 的门面对象（`SessionHandle`、`RuntimeInstance`、`SessionReader`、`SessionStore`、`CloseHandle`、`ResponseDraft`、`WorkHandle`）以 `Arc<dyn ...>` 持有并转发，构造方法都是 `pub(crate)`；边界另一侧既没有实现者也没有调用方，名称（`*Ops`、`CloseWait`）是内部调度与架构位置的词。逐个追问“删掉会违反哪条需求”：没有需求要求调用方实现或看见它们，它们是对象安全转发带来的公开面。
- 修改建议：将内部转发 trait 收为私有（字段私有，无需 `pub`），公开面只保留四个角色对象与 `SessionStorage` 端口；若确需公开扩展点，则须对应到具体需求并给出命名能力的用途。

### B3. R20 — 边界另一侧的 `SessionStorage` 没有任何线程、顺序、重入与同步/异步约定

- 位置：`contract.rs:807-827`（`SessionStorage` 的 12 个方法，只有 `create`/`takeover`/`release_writer` 三行简短注释，无一条涉及调用约定）；`contract.rs:831`（`SessionHandle` 可克隆共享）、`1020`（`SessionStore` 共享）。
- 反例：以实现存储提供方的人的身份追问“我的 `append`/`flush` 会被哪个线程调用、会不会并发进入同一会话、能不能在回调里重入会话接口、我阻塞很久对方会看到什么”——契约没有任何回答；以异步运行时的使用者身份追问“我只有异步存储客户端怎么接”——契约全是同步签名，也没有说明为什么不提供异步边界。`Send + Sync` 只是类型约束，不构成调用约定。
- 修改建议：在 `SessionStorage` 与共享句柄处写明：调用所在线程、同一会话上的调用是否串行、是否允许存储实现回调会话、是否允许阻塞与长耗时、慢或失败时调用方观察到什么，以及同步边界与异步接入方式（或明确不引入异步的理由）。

### B4. R18 — 关闭超时后调用方丢失唯一的进度对象，且 `flush` 没有期限与阻塞说明

- 位置：`contract.rs:180-193`（`CloseHandle::wait(self, timeout)` 消费自身，注释只说“超期返回 `TimedOut`，关闭本身不回滚”）；`probes.rs:10-29`（超时后只能重新调用 `handle.close()` 才能继续等待）；`contract.rs:858`（`flush(&self, write_id) -> WriteCompletion` 无期限、无错误类型）。
- 反例：追问时间——`close().wait(timeout)` 返回 `TimedOut` 后，`CloseHandle` 已被消费，契约没有写明超期后从哪里继续等待，只有探针用例 `probe_duplicate_close_is_idempotent` 间接表明要再次调用 `close()`。`flush(write_id)` 返回 `WriteCompletion`：调用返回时刷写是否已经结束？会不会无限阻塞？失败从哪看？契约都没写；而同类“等待”操作的 `close` 却带期限。
- 修改建议：`wait` 不消费进度对象（或返回可继续等待的句柄），并写明超时后如何继续等待、终态从哪观察；`flush` 写明是否阻塞、期限由谁给、超期/失败的表示，与 `close().wait` 保持一致。

### B5. R18 — 对已关闭/已失效句柄调用 `revert`、`flush` 时没有可表达的结局

- 位置：`contract.rs:886-888`（`revert -> RevertResult`，只有 `Reverted`/`Conflict`）、`858`（`flush -> WriteCompletion`，只有完成点状态）。
- 反例：追问后果——应用调用方在句柄关闭或失效后调用 `revert` 或 `flush`，`RevertResult` 与 `WriteCompletion` 都无法表示“句柄不可用”。同一对象上的 `submit` 返回 `HandleClosed`、`interrupt` 返回错误、`completion` 返回 `Result`，这三个操作却只能得到成功形状的结果。`interrupt` 同样只报告未处理输入，不说明在途工作是否已停止、何时停止。
- 修改建议：为 `revert`、`flush` 增加可区分的失败结局（或统一返回 `Result`），并为 `interrupt` 写明对在途工作的效果与完成点。

### B6. R17 — `AcceptanceRule::Accept` 与 `InterruptRule` 三个变体没有写清选择后的后果

- 位置：`contract.rs:143-158`（`AcceptanceRule::Accept` 仅“忙碌时也接受新输入并立即生效”；`InterruptRule` 三个变体无任何注释）；`use_cases.rs:233-252`（`f02_s10` 未检查 `HandledSeparately` 之后待处理输入视图的变化）。
- 反例：追问后果——选 `Accept` 时，新输入与在途工作是并入当前工作、并行、还是排到之后？“立即生效”后与正在生成的响应在事实顺序上如何排列？选 `InterruptRule::HandleSeparately` 时，未处理的输入去了哪里、是否还留在 `pending_inputs` 视图里、调用方下一步该做什么？契约和用例都没有回答，`f02_s10` 甚至不检查待处理输入视图。
- 修改建议：逐个变体写明作用对象、是否产生新事实、与在途工作的关系、顺序与可见范围；为 `HandleSeparately` 补写去向并加一条断言待处理输入视图的用例。

### B7. R17、R9 — `ProjectionChange::Compress`/`Reset`/`Rebuild` 不带投影内容，迫使会话自己决定投影

- 位置：`contract.rs:700-708`（`ProjectionChange` 变体）、`1056-1063`（`apply_projection_change` 只接受 `ProjectionChange`）；`use_cases.rs:274-291`（`f03_s1` 调用 `Compress` 后断言投影恰好 1 项）。
- 反例：需求 F03 的前提是“投影内容与压缩策略由边界外的 Context 能力决定；会话只保证投影变化不影响原始事实”。但 `Compress`、`Reset`、`Rebuild` 都不携带内容，调用方无法说明压缩后的投影是什么，契约隐含由会话自己计算投影内容，与需求前提冲突；`f03_s1` 断言“恰好 1 项”也只能由会话内部策略满足。
- 修改建议：让每个投影变化都由调用方给出结果内容（或给出明确的空投影/派生规则），并在契约里写明各变体产生什么投影、是否保留对应关系。

### B8. R22、R17 — `SubmitResult` 在错误时是否带 `write_id` 没有一致表示

- 位置：`contract.rs:280-308`（`SubmitResult` 注释与 `failed()` 构造器令 `write_id: None`、`error: Some`）；`use_cases.rs:122-134`（`f02_s4` 在 `error = Some(WriteFailed)` 时 `write_id` 为 `Some` 并继续用于 `completion(write_id)`）。
- 反例：只看签名与构造器，调用方会认为 `error.is_some()` 时 `write_id` 为 `None`；实际用例表明写失败时两者同时存在。调用方无法从类型判断错误分支上 `write_id` 是否可用，也无法判断此时 `disposition` 是否有值。
- 修改建议：把 `SubmitResult` 改为枚举或写明每种错误类别下 `write_id`/`disposition` 的取值，并让构造器与语义一致。

### B9. R15、R16 — `WriteError` 被用作非写入操作的错误类型

- 位置：`contract.rs:854-856`（`interrupt(&self) -> Result<InterruptOutcome, WriteError>`）、`898`（`update_config -> Result<(), WriteError>`）；`probes.rs:79-107`（两者断言 `Some(WriteError::HandleClosed)` / `Err(WriteError::HandleClosed)`）。
- 反例：中断不是写入，配置修改也不是提交输入；调用方看到错误类型名为 `WriteError`、变体含 `WriteFailed`/`OwnershipConflict`/`RequestConflict`，其中只有 `HandleClosed` 对这两个操作有意义，其余变体在该操作上永远不会出现，调用方无法据此写穷尽处置。
- 修改建议：给操作失败一个与“写入”无关的通用错误类型，或为中断/配置修改定义只含适用类别的错误。

### B10. R19 — `SessionStorage` 端口方法过多且混用两类读配置方式

- 位置：`contract.rs:808-827`（12 个必须实现的方法：`create`/`read_meta`/`write_meta`/`read_config`/`append`/`flush`/`read_durable`/`read_projection`/`write_projection`/`repair`/`takeover`/`release_writer`）；`contract.rs:743-751`（`SessionMeta` 内含 `config`）与 `768-773`（`ConfigRead`）。
- 反例：以存储提供方实现者身份数必须实现的方法有 12 个，职责跨越创建、元数据、配置、追加、刷写、持久读取、投影、修复与写者所有权，变化原因不止一类（格式、锁、修复策略各自变化）；同一份配置有两条读路径：`read_meta` 返回含 `config` 的 `SessionMeta`，`read_config` 又返回 `ConfigRead`（含 `Missing`/`Corrupted`/`VersionIncompatible`），实现者必须决定两者如何一致，调用方也不知道该信哪一条。
- 修改建议：按能力拆分为较小的端口（如记录读写、投影读写、写者所有权），或至少把配置读取合并为一种，并写明 `SessionMeta.config` 与 `ConfigRead` 的关系。

### B11. R9、R15 — `ProjectionChange` 同时是投影操作类型和一种事实类别

- 位置：`contract.rs:700`（`pub enum ProjectionChange`）与 `contract.rs:367`（`FactKind::ProjectionChange`）。
- 反例：只看名称，调用方会把 `FactKind::ProjectionChange` 理解为 `ProjectionChange` 枚举的值；实际前者是历史记录的事实类别（`FactRecord.kind`），后者是 `apply_projection_change` 的指令。边界内外同词不同义的两个对象没有分别命名。
- 修改建议：把事实类别改名（如 `ProjectionChanged`）或把操作类型改名（如 `ProjectionEdit`），并在注释里写明二者对应关系。

## 建议项

1. R22：同一概念“会话标识”在不同类型里分别叫 `SessionHandle::id()`、`RuntimeInstance::session_id()`、`RestoreReport.session_id`、`BranchResult.id`、`DedupScope.session`、`BranchSource.session`，建议统一为 `session_id`（访问器与字段）。
2. R21：`WriterToken(pub u64)` 的字段公开、`SessionMeta` 暴露 `owner`/`version`/`memory_facts` 等内部字段，建议把令牌字段私有并提供构造函数，并确认这些字段都是存储提供方必须知道的边界数据。
3. R9：`WriteId` 与 `Position` 都是 `u64` 别名，可互换传入 `flush(write_id)` 与 `revert(position)`，建议改为新类型以免误用。
4. R22：写入位置有两种表示：`WriteReceipt.position` 与 `SessionHandle::visible_position(write_id) -> Result<Option<Position>, _>`，建议说明差异（运行时直接可见 vs 应用调用方需查询）或统一。
5. R15：完成类词有三个——`CloseOutcome::Succeeded`、`ScopeOutcome::Completed`、`PointState::Complete`，建议统一用词。
6. R22：`ProjectionData.mapping` 用 `(usize, Position)` 元组，`Provenance::Mapped` 用 `ProjectionRef` 结构，建议同形；`RepairResult` 与 `RepairOutcome` 是同一形状的两个类型，建议合并或说明分层理由。
7. R15：`SessionError::Unavailable` 注释为“当前句柄或运行实例已不可用于该操作”，覆盖关闭、失效、释放等多种原因，建议在文档中列明各情形，或拆分为可区分变体。
8. R23：`caller_roles.rs:42` 的 `let _ = Arc::strong_count(&storage);` 对读者没有说明任何契约行为，建议删除或改为有意义的断言；`CreatedSession`、`BranchResult` 等公开结果类型缺 `Debug`/`Clone`，不便使用。

## 可执行证据

- 重新运行 `cargo test --locked`（目录 `contract-verification/AGENT-002-session`）：`caller_roles` 4 通过、`probes` 10 通过、`use_cases` 79 通过，0 失败。与 `README.md`“场景用例 79 个、探针用例 10 个、使用方代码 4 段已全部通过”一致。
- 变异检查未执行：`README.md` 写明“变异检查脚本已就绪，尚未执行”，产物未声称已有变异结果，本项无可比对记录，不记为不一致。
- 工具检查（`research-workflow check`）未由本审查重跑；本记录只列语义质量反例。

阻断项总数：11
建议项总数：8

## 第二轮评审

### 审查对象与依据

- 审查对象：`contract-verification/AGENT-002-session/src/contract.rs`、`tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs`（第一轮阻断项修改后的冻结版本）。
- 依据：`docs/rubrics/design-contract.md`（R8、R9、R15—R23）与 `docs/rubrics/common.md`；对照 `design-revisions.md` 的“契约评审第一轮回应”一节。
- 范围：只按契约骨架、使用方代码和用例判定；未读取设计正文与作者推理。

### 结论

阻断项 4 项：第一轮 B3、B4、B5 部分解决，仍未闭环；新增 B12 一项。其余第一轮阻断项 B1、B2、B6—B11 已解决。建议项 7 项。契约尚不满足契约评审的交接条件。

### 第一轮阻断项闭环状态

| 编号 | 状态 | 核对依据 |
| --- | --- | --- |
| B1 | 已解决 | `contract.rs:89-93` 拆分 `WriteError::HandleClosed` 与 `HandleInvalidated`；`probes.rs:51-59` 断言替换后的旧句柄写入返回 `HandleInvalidated`；`HandleStatus` 区分 `Invalidated`/`Closed`（`contract.rs:186-193`）。 |
| B2 | 已解决 | `CloseWait`、`ResponseDraftOps`、`WorkOps`、`HandleOps`、`RuntimeOps`、`ReaderOps`、`StoreOps` 均为 `pub(crate)`（`contract.rs:212、737、757、1001、1057、1101、1160`）；公开 trait 只剩 `SessionStorage`（`contract.rs:890`）。 |
| B3 | 部分解决 | `SessionStorage` 已补调用约定（`contract.rs:883-889`：同步调用线程、可并发进入、同会话由实现串行化、不回调会话对象、可阻塞、不提供异步边界）。但共享句柄处的约定仍缺：`SessionHandle` 只写“可克隆、可共享”（`contract.rs:921`），`SessionStore`、`RuntimeInstance`、`SessionReader` 无任何线程、顺序、阻塞或重入约定；用例（`caller_roles.rs`、`use_cases.rs`、`probes.rs`）没有同一句柄在多线程并发的场景。R20 要求“允许并发使用的每一处”写明约定。 |
| B4 | 部分解决 | `CloseHandle::wait(&self, timeout)` 改为借用接收者，注释写明超时后可在同一进度对象或再次 `close()` 的进度对象上继续等待（`contract.rs:205-209`），`probes.rs:10-29` 覆盖。但 `flush(&self, write_id) -> Result<WriteCompletion, HandleError>`（`contract.rs:948-950`）在契约骨架中没有任何注释：是否阻塞、由谁给期限、长期阻塞或不可恢复失败怎样报告都不成立；`design-revisions.md` 所称“flush 注释说明同步阻塞与完成点含义”在冻结骨架与用例中不可核对。 |
| B5 | 部分解决 | `interrupt`、`flush`、`revert`、`update_config` 均改为返回 `Result<_, HandleError>`（`contract.rs:944、948、976、988`），`probes.rs:79-107` 断言 `HandleError::Closed`。但 `interrupt`（`contract.rs:944-946`）对在途工作的效果与完成点在契约骨架中仍无说明：`InterruptOutcome`（`contract.rs:370-374`）只描述未处理输入，`InterruptRule`（`contract.rs:166-174`）也只针对待处理输入；`use_cases.rs:185-253` 的 `f02_s8—s10` 只断言 `unprocessed` 与待处理视图。名称 `interrupt` 承诺中止在途工作，而契约无法让调用方判断在途工作是继续、取消还是何时期终态（R16、R18）；`design-revisions.md` 所称“interrupt 说明不取消在途工作，在途终态只由 WorkHandle::finish 报告”在冻结骨架中不存在。 |
| B6 | 已解决 | `AcceptanceRule`（`contract.rs:156-164`）与 `InterruptRule`（`contract.rs:166-174`）三个变体各自写明作用对象、是否成为事实与去向；`use_cases.rs:186-207`（`f02_s8`）断言待处理视图为 1 项，`use_cases.rs:210-230`（`f02_s9`）、`use_cases.rs:233-253`（`f02_s10`）断言为空。 |
| B7 | 已解决 | `Compress { items, provenance }`、`Rebuild { items, provenance }`、`Replace(Vec<ProjectionItem>)`、`Edit(Vec<ProjectionItem>)`、`Reset` 均给出投影结果与对应关系后果（`contract.rs:762-780`）；`use_cases.rs:274-389` 各用例按变体给出内容并断言投影与事实分离，`f03_s3` 断言重置后投影为空。 |
| B8 | 已解决 | `SubmitResult` 改为 `Accepted`/`Rejected`/`Failed` 三变体并配访问器（`contract.rs:297-368`），注释写明每种错误类别下 `write_id`/`disposition` 的取值；用例改用访问器。类型仍留有不精确处，列为第二轮建议项 2。 |
| B9 | 已解决 | 新增 `HandleError`（`contract.rs:98-106`，`Closed`/`Invalidated`/`Storage`）；`interrupt`、`flush`、`revert`、`update_config` 使用它（`contract.rs:944-988`）；`probes.rs:79-107` 断言 `Closed`。 |
| B10 | 已解决（按替代方案） | `SessionMeta` 去掉配置字段（`contract.rs:814-822`）；配置只经 `create` 的配置参数、`read_config`、`write_config` 读写（`contract.rs:891-907`）。`SessionStorage` 仍有 13 个必须实现的方法（`contract.rs:890-916`），未按能力拆分，列为建议项。 |
| B11 | 已解决 | 事实类别改名为 `FactKind::ProjectionChanged`（`contract.rs:428-429`），注释写明与 `ProjectionChange` 指令不同；用例与探针中无旧名残留。 |

### 新增阻断项

#### B12. R17、R18、R16 — 观察与读取路径的存储失败没有可表达的类别

- 位置：`contract.rs:888`（新增约定“失败经 `StorageError` 或各读取类型的异常类别报告”）；`contract.rs:877-881`（`StorageError` 只有 `WriteFailed(String)` 与 `OwnershipConflict`）；`contract.rs:1076-1098`（`SessionReader::read_facts`、`read_pending_inputs`、`repair` 不返回 `Result`，`FactsRead`、`ReadIssue`、`RepairResult` 无存储失败表示）；`contract.rs:1080`（同一对象上的 `read_projection` 却返回 `Result<ProjectionView, SessionError>`）。
- 反例：只看签名，存储提供方实现 `read_durable`、`read_config`、`read_projection` 时遇到读取失败（如磁盘不可读），`StorageError` 只能返回 `WriteFailed`（读取失败被叫做“写失败”，R16 名称不符）或 `OwnershipConflict`（含义不符，R15）。观察者调用 `read_facts()` 或 `repair()` 时，实现只能把该失败吞掉、伪造一个 `ReadIssue`，或 panic，契约都没有规定；调用方无法把“存储读不出”与“空会话/无异常”区分（R17 不支持时怎样报告，R18 每种结局对应哪个终态）。同一观察者对象上 `read_projection` 返回 `Result` 而 `read_facts` 不返回，差异没有理由（R22）。全部用例与探针没有覆盖存储读取失败的路径。
- 为何阻断：观察与记录方是独立角色（F04），其核心操作在存储不可读时没有可观察结局，调用方无法据此决定重试、修复还是报告；`SessionStorage` 新增的调用约定也对此作出无法由类型兑现的承诺。
- 修改建议：为端口错误增加与写入无关的读取/IO 失败类别，或让观察者的读取操作统一返回 `Result`，并在结果类型或 `ReadIssue` 中给出存储失败的表示；补一条存储读取失败被观察者区分为失败而非空结果的用例。

### 建议项

1. R17、R18：`flush` 的存储失败有两种可能的表达通道——`Ok(WriteCompletion { flushed: PointState::Failed })`（`use_cases.rs:108-119` `f02_s3`、`use_cases.rs:1386-1400` `f09_s5`）与 `Err(HandleError::Storage(_))`（`contract.rs:948`、`105`）——契约未说明何时用哪一种；`WaitError::Session(SessionError)`（`contract.rs:110-113`）在 `CloseHandle::wait` 何种条件下返回也未写明。建议写明各通道的触发条件。
2. R17、R22：`SubmitResult::Accepted { error: Option<WriteError> }` 的类型允许携带 `OwnershipConflict`、`RequestConflict`、`HandleClosed`、`HandleInvalidated` 等注释（`contract.rs:300-307`）未允许的值，`Failed { error: WriteError }` 允许 `WriteFailed`；建议收窄类型或补一条探针证明构造这些组合不会被会话产生。
3. R8：`SubmitResult::accepted`、`replayed`、`rejected`、`failed`（`contract.rs:315-339`）是会话产出结果的构造器，使用方代码不构造 `SubmitResult`；建议收为 `pub(crate)` 或说明其公开用途。同类还有 `SessionMeta::new`/`Default`、`InheritanceReport::new` 的公开面确认。
4. R17：`close()` 之后哪些句柄操作仍可用没有统一约定：`use_cases.rs:1312-1331`（`f09_s1`）证明关闭后 `completion` 仍返回 `Ok`，而 `submit`、`interrupt`、`update_config` 返回关闭错误（`use_cases.rs:683-693、1403-1428`，`probes.rs:79-104`）；`flush`、`visible_position`、`facts`、`projection`、`pending_inputs`、`current_pointer`、`branch`、`resume_work`、`dedup_scope`、`revert` 在关闭/失效后的行为未写明。建议列出关闭后仍可用的操作。
5. R15、R22：同一“不可用”条件在不同错误类型里用不同名称：`WriteError::HandleClosed`/`HandleInvalidated`、`HandleError::Closed`/`Invalidated`、`SessionError::Unavailable`（`contract.rs:73-106`）。调用方处置相同却有三套词；建议统一或写明各自适用操作。`SessionError::Unavailable`、`WaitError::Session`、`HandleError::Storage` 在用例与探针中无触发路径，`Unavailable` 的触发条件也未写明。
6. R17：`InterruptRule::HandleSeparately` 下 `InterruptOutcome.unprocessed` 只带 `write_id` 与处置类别，不带输入文本（`contract.rs:371-387`），输入又已从待处理视图移除（`use_cases.rs:233-253`）；调用方若未自行保留原文，无法“在会话外处置”。建议在结果中带回文本或说明调用方须事先持有。
7. 第一轮建议项中尚未处理的仍成立：完成类词不统一（`CloseOutcome::Succeeded`、`ScopeOutcome::Completed`、`PointState::Complete`、`WorkTerminal::Completed`）；`WriteId` 与 `Position` 同为 `u64` 别名；`ProjectionData.mapping` 用元组而 `Provenance::Mapped` 用 `ProjectionRef`；`RepairResult` 与 `RepairOutcome` 同形双类型；`WriterToken(pub u64)` 与 `SessionMeta` 的 `owner`/`version`/`memory_facts` 公开；`CreatedSession`、`BranchResult`、`CloseResult` 等缺 `Debug`/`Clone`。另：`f05_s9`（`use_cases.rs:797-815`）未断言恢复后的配置确为 `RejectWhileBusy`，`f05_s10`（`use_cases.rs:818-833`）未断言 `history_only` 下 `config` 为 `NotRequested`。

### 可执行证据

- 命令：`cargo test -p agent002-session-contract --locked`（在仓库根目录运行，只读）。
- 结果：`src/lib.rs` 单元测试 0 通过；`tests/caller_roles.rs` 4 通过；`tests/probes.rs` 10 通过；`tests/use_cases.rs` 79 通过；0 失败。与 `contract-verification/AGENT-002-session/README.md`“场景用例 79 个、探针用例 10 个、使用方代码 4 段已全部通过”一致。
- 未运行 `mutation-check.sh`（按本轮任务要求）；`design-revisions.md` 记载修改后变异检查“待记录”，`README.md` 则写“修改后变异检查 14 项重新运行，全部被用例发现”，两处表述不一致，本审查未重跑，不记为用例结果不一致，仅提醒作者统一记录。本项不作为阻断。
- `grep -rn "SessionError::Unavailable\|WaitError::Session\|HandleError::Storage" tests/` 无匹配，确认这些错误变体没有用例覆盖。

阻断项总数：4（B3、B4、B5 部分解决，B12 新增）
建议项总数：7

## 第三轮评审

### 审查对象与依据

- 审查对象：`contract-verification/AGENT-002-session/src/contract.rs`、`tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs`（第二轮阻断项修改后的冻结版本）。
- 依据：`docs/rubrics/design-contract.md`（R8、R9、R15—R23）与 `docs/rubrics/common.md`；对照 `design-revisions.md` 的“契约评审第二轮回应”一节。
- 范围：只按契约骨架、使用方代码和用例判定；未读取设计正文与作者推理。

### 结论

阻断项 0 项。第二轮阻断项 B3、B4、B5、B12 均已闭环；按 R8、R9、R15—R23 与四种证伪方法复查修改后的契约骨架与用例，未发现新的阻断项。建议项 5 项。契约满足契约评审的交接条件。

### 第二轮阻断项闭环状态

| 编号 | 状态 | 核对依据 |
| --- | --- | --- |
| B3 | 已解决 | `SessionStorage` 调用约定写明调用线程、可并发进入、同会话由实现串行化、不回调会话对象、可阻塞、失败通道、不提供异步边界及异步接入方式（`contract.rs:890-896`）。四个共享入口均补使用约定：`SessionHandle`（`contract.rs:928-930`）、`RuntimeInstance`（`contract.rs:1035-1037`）、`SessionReader`（`contract.rs:1082-1086`）、`SessionStore`（`contract.rs:1130-1132`），写明跨线程共享、同会话按到达顺序串行、可阻塞、不提供回调。新增 `probes.rs:142-161` `probe_shared_handle_concurrent_use`，四线程并发提交同一句柄后事实共 20 条。 |
| B4 | 已解决 | `CloseHandle::wait(&self, timeout)` 不消费进度对象，注释写明超时返回 `TimedOut`、关闭不回滚、可在同一进度对象或再次 `close()` 得到的进度对象上继续等待（`contract.rs:208-212`）；`WaitError::Session` 触发条件写明（`contract.rs:113-115`）。`flush` 注释写明同步阻塞到存储 `flush` 返回、不设期限、句柄可用时返回 `Ok`、刷写失败报告为 `flushed: PointState::Failed` 而不走 `HandleError::Storage`、句柄关闭或失效返回 `HandleError`（`contract.rs:959-962`）；`HandleError::Storage` 的适用范围同步写明（`contract.rs:104-106`）。 |
| B5 | 已解决 | `interrupt`、`flush`、`revert`、`update_config` 均返回 `Result<_, HandleError>`（`contract.rs:955、962、990、1002`）；`interrupt` 与 `InterruptOutcome` 注释写明不取消在途工作，在途工作继续运行，终态只由 `WorkHandle::finish` 报告并经 `close().wait` 的在途终态列表观察（`contract.rs:373-378、953-955`）；新增 `probes.rs:163-191` `probe_interrupt_does_not_cancel_in_flight_work`，断言中断后关闭等待超时、工作 `finish` 后关闭结果 `in_flight` 为 `Completed`。 |
| B12 | 已解决 | `StorageError` 增加 `ReadFailed(String)`，与 `WriteFailed` 分开命名（`contract.rs:882-889`）；`SessionReader` 六个操作全部返回 `Result<_, SessionError>`（`contract.rs:1096-1118`），类注释写明存储读失败报告为 `Err(SessionError::Storage(_))`、不伪装成空结果，数据异常仍在 `Ok` 内按 `ReadIssue` 报告（`contract.rs:1085-1086`）；新增 `probes.rs:193-229` `probe_reader_storage_read_failure_reported`，逐一断言六个操作在存储读失败时返回 `SessionError::Storage`，且后续读取恢复为空事实。 |

### 新增阻断项

无。

### 建议项

1. R20：`CloseHandle` 持有 `Arc<dyn CloseWait>` 且 `wait(&self)`，类型上可跨线程共享调用，但契约只写了 `SessionHandle`、`SessionStore`、`RuntimeInstance`、`SessionReader` 的并发约定，未写 `CloseHandle`（以及 `ResponseDraft`、`WorkHandle`）的线程与并发使用约定。建议补一句，例如“可跨线程共享，并发等待各自得到同一完成点”。
2. R18：`flush` 明确“不设期限”，存储 `flush` 若长期不返回，调用方没有取消或超时途径；建议写明不承诺可取消，或给出调用方可做的处置。
3. R17、R18：`SessionStore::reader(&id)` 对从未创建的标识也返回 `SessionReader`（不返回 `Result`），此后 `read_facts` 等操作对不存在会话返回 `NotFound` 还是空事实未写明；建议写明或改为返回 `Result`。
4. 上轮建议中作者暂缓的仍成立：`SubmitResult::Accepted.error: Option<WriteError>` 类型过宽；`SubmitResult` 四个构造器公开；关闭/失效后各句柄操作的可用性没有统一清单；`WriteError`、`HandleError`、`SessionError` 三套“不可用”名称并存；`HandleSeparately` 的 `UnprocessedInput` 不带回输入文本；完成类词不统一、`WriteId`/`Position` 同为 `u64` 别名等。另 `HandleError::Storage`、`WaitError::Session`、`SessionError::Unavailable` 在 `tests/` 中仍无触发用例（`grep` 无匹配）。
5. 记录一致性提醒（不阻断）：`design-revisions.md` 第二轮回应称 `mutation-check.sh` 14 项全部被发现、输出“变异检查通过”；本轮未按任务要求运行该脚本，无法核对，不记为用例结果不一致。

### 可执行证据

- 命令：`cargo test -p agent002-session-contract --locked`（在仓库根目录运行，只读）。
- 结果：`src/lib.rs` 0 通过；`tests/caller_roles.rs` 4 通过；`tests/probes.rs` 13 通过；`tests/use_cases.rs` 79 通过；0 失败。与 `design-revisions.md` 第二轮回应“通过（4 + 13 + 79）”一致。
- `grep -rn "HandleError::Storage\|WaitError::Session\|SessionError::Unavailable\|SessionError::Storage" tests/`：仅命中 `probes.rs:200、204、209、214、219、224` 的 `SessionError::Storage`（`probe_reader_storage_read_failure_reported`）；`HandleError::Storage`、`WaitError::Session`、`SessionError::Unavailable` 无用例覆盖。
- 未运行 `mutation-check.sh`（本轮任务只要求运行测试命令）。

阻断项总数：0
建议项总数：5

## 第四轮评审

### 审查对象与依据

- 审查对象：`contract-verification/AGENT-002-session/src/contract.rs`（存储端口拆分后的契约骨架）、`src/stubs.rs`（只核对端口实现方式）、`tests/caller_roles.rs`、`tests/use_cases.rs`、`tests/probes.rs`。
- 依据：更新后的 `docs/rubrics/design-contract.md`（R19 明确 SOLID 为阻断项，并认可 Rust 标准库式原子能力 trait 经 supertrait 组合）与 `docs/rubrics/common.md`；对照 `design-revisions.md` 的“2026-12-22 按 SOLID 拆分存储端口（R19 更新后）”一节。
- 范围：只按契约骨架、使用方代码和用例判定；未读取设计正文与作者推理。

### 结论

阻断项 0 项。`SessionStorage` 的拆分满足更新后的 R19：五个原子能力 trait 各自单一职责，组合 trait 只经 supertrait 汇总且不新增方法，组合方式与 rubric 认可的 Rust 标准库组合 trait 惯例一致；其他公开 trait 只剩这六个，内部转发 trait 全部为 `pub(crate)`。按 R8、R9、R15—R23 复查本轮修改，未发现新的阻断项。建议项 5 项。

### R19 拆分核对表

| 检查项 | 结果 | 核对依据 |
| --- | --- | --- |
| 原子能力 trait 各自单一职责 | 通过 | `SessionLifecycleStorage`（`contract.rs:891-904`）：创建会话与读写元数据、配置；`SessionRecordStorage`（`contract.rs:907-915`）：追加事实、推进已刷写完成点、读取持久事实；`SessionProjectionStorage`（`contract.rs:918-921`）：读写模型请求投影；`SessionRepairStorage`（`contract.rs:924-926`）：修复持久存储并报告剩余异常；`SessionOwnershipStorage`（`contract.rs:929-934`）：转移与释放写者所有权。每个 trait 对应一类变化原因（会话头部格式、事实记录格式、投影表示、修复策略、写者所有权规则）。 |
| 只有一类实现者和一个变化原因 | 通过 | 五者都由边界另一侧的存储提供方实现；`StubStorage` 分别以五个独立 `impl` 实现（`stubs.rs:94、154、240、257、269`），未合并为一个块，验证了每个能力可独立实现。 |
| 组合 trait 只汇总、不新增方法 | 通过 | `SessionStorage` 为无方法体的 supertrait 组合（`contract.rs:944-951`），仅列五个 supertrait；blanket impl（`contract.rs:953-961`）使同时实现五者即可用，带 `?Sized` 支持 `dyn SessionStorage`。 |
| 调用方只依赖需要的能力 | 通过（附建议 1） | 契约中的四个角色对象不直接持有存储 trait，不被迫实现或依赖用不到的方法；唯一的公开注入点是组合根 `SessionStore::new_with_storage(Arc<dyn SessionStorage>)`（`contract.rs:1181`），组合根依赖完整端口符合 DIP。存储提供方同时提供五个能力，没有“用不到的方法”。原子 trait 各自对应会话内部的操作分组（生命周期、写入与读取、投影、修复、所有权）。 |
| 符合 Rust 标准库组合 trait 惯例 | 通过 | 形式与 rubric 列举的 `Read`/`Write` 及 `BufRead: Read` 一致：能力拆为独立 trait，组合以 supertrait 约束表达，不向组合 trait 添加方法。`design-revisions.md:51-53` 记录了按该惯例改写的依据；来源笔记中的正式来源对照不在本次契约评审读取范围内，未核对。 |
| 其他公开 trait 是否仍有 SOLID 阻断问题 | 通过 | `grep -n "pub trait" contract.rs` 只命中五个原子 trait 与 `SessionStorage`（`contract.rs:891、907、918、924、929、944`）；其余七个转发 trait（`CloseWait`、`ResponseDraftOps`、`WorkOps`、`HandleOps`、`RuntimeOps`、`ReaderOps`、`StoreOps`）均为 `pub(crate)`（`contract.rs:215、741、761、1052、1110、1158、1219`），维持第二轮 B2 的结论。 |
| 其他公开类型是否仍有 SOLID 阻断问题 | 通过 | `SessionHandle`、`SessionStore`、`RuntimeInstance`、`SessionReader` 是会话侧实现的门面对象而非边界另一侧实现的接口，调用方不实现它们；读取结果以值类型返回（`FactsView`、`ProjectionView`、`PendingInputsView`），未逐项加方法；`SessionStore::new_with_storage` 为组合根入口，未把工厂与产物混入同一接口。 |

### 新增阻断项

无。

### 建议项

1. R19、R8：公开注入点只接受组合 `Arc<dyn SessionStorage>`（`contract.rs:1181`），五个原子能力 trait 在公开面上没有各自的消费入口，契约骨架与使用方代码也未展示哪条会话操作依赖哪几个原子能力。建议在 `SessionStorage` 注释或使用方代码里列出操作与原子能力的对应（如观察方使用记录、投影与修复，生命周期操作使用生命周期与所有权），让“调用方只依赖自己使用的能力”在契约层可核对。
2. R22：同一 `SessionLifecycleStorage` 内两个同类读操作对“缺失”的表示不同——`read_meta` 返回 `Option<SessionMeta>`（`contract.rs:898`），`read_config` 返回 `ConfigRead::Missing`（`contract.rs:901`）。建议在注释写明差异理由（元数据只区分有无，配置还需报告损坏与版本不兼容）。
3. R19、R16：五个原子 trait 的文档注释以内部使用路径说明（“由生命周期操作使用”“由提交、写入与观察路径使用”等，`contract.rs:890、906、917、923、928`）。建议改为描述能力本身承担的边界职责，使用路径放回内部设计。
4. R19：`SessionLifecycleStorage` 名称只提“生命周期”，实际还包含配置读写（`contract.rs:901、903`）。建议写明五个方法同属“会话头部持久化”这一变化原因，或把配置读写单独成 trait。
5. 第三轮建议项中作者未改动的部分本轮仍成立：`CloseHandle`/`ResponseDraft`/`WorkHandle` 缺并发使用约定；`flush` 不设期限且无取消途径；`SessionStore::reader` 对不存在标识的行为未写明；`SubmitResult::Accepted.error` 类型过宽；三套“不可用”名称并存；完成类词不统一；`WriteId`/`Position` 同为 `u64` 别名等。

### 可执行证据

- 命令：`cargo test -p agent002-session-contract --locked`（在仓库根目录运行，只读）。
- 结果：`src/lib.rs` 单元测试 0 通过；`tests/caller_roles.rs` 4 通过；`tests/probes.rs` 13 通过；`tests/use_cases.rs` 79 通过；0 失败。与 `design-revisions.md:54`“通过（4 + 13 + 79）”一致。
- `grep -n "pub trait" contract-verification/AGENT-002-session/src/contract.rs`：只命中五个原子 trait 与 `SessionStorage`；`grep` 五个 `impl ... for StubStorage`（`stubs.rs:94、154、240、257、269`）确认端口桩按五个独立实现。
- 未运行 `mutation-check.sh`（本轮任务只要求运行测试命令，且作者记录声称 14 项全部被发现，本审查未复现，不记为已核实，也不作为阻断）。

阻断项总数：0
建议项总数：5
