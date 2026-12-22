# AGENT-002 Session 方案设计独立审查

## 审查对象与依据

- 审查对象：`design.md`（revision 1，sha256 `a11fc4ed38b095bd80e6335a1dc9513d4379e8f465e738bc754e64dc0a514329`）、`requirements.md`（revision 6）、`contract-verification/AGENT-002-session/` 下的 `src/contract.rs`、`src/stubs.rs`、`src/minimal.rs`、`tests/`、`README.md`、`contract-review.md`、`design-revisions.md`。
- 依据：`docs/rubrics/common.md`、`docs/rubrics/design-process.md`（R1—R7）、`docs/rubrics/design-contract.md`（R8、R9、R15—R23）。来源对照抽查时核对了 `docs/topics/AGENT-002-SESSION-REQUIREMENTS/evidence.md`、`synthesis.md` 与需求基线。
- 范围：只判定工具无法判定的语义质量；结构与关联一致性由 `research-workflow check` 负责，本记录不重复列出。未读取作者推理过程。

## 结论

阻断项 6 项，建议项 11 项。设计在需求覆盖、候选比较、契约验证与四轮契约评审的闭环上基本成立，用例结果与记录一致；但来源对照有多处证据与结论不符（含一处与冻结需求基线直接矛盾）、R19 的依赖隔离声明与冻结代码不符、刷写失败在错误词汇上有不可达的第二通道、部分决策缺风险、恢复操作的后果与期限未写明。按 `design-process.md` 与 `design-contract.md`，暂不满足方案设计交接条件。

## 阻断项

### B1. R5 / 通用阻断 2 — DQ10 的来源对照与冻结需求基线、证据矛盾

- 位置：`design.md:178`（DQ10 来源对照）；对照 `requirements.md:219`（F08 限定）、`synthesis.md:225`、`evidence.md:31`（E11）、`evidence.md:39`（E19）。
- 原文：`来源写明写新不可变历史并切换当前指针（E11、E19），回退需暴露冲突。`
- 违反标准：R5（来源对照列出相关来源做法并正确取舍）、`common.md` 通用阻断 2（证据与结论矛盾）。
- 为何阻断：冻结需求基线 F08 限定明确写“已读来源中写明‘写新不可变历史并切换当前指针’的只有 Codex，OpenCode 有 revert 语义但未展开机制”，综合“候选机制与取舍”同样写明只有 E19（Codex）；E11 只记录“parentID、revert、remove 各有语义”。设计把该机制同时归给 E11 和 E19，把未展开机制的来源写成采用同一机制，来源对照失真，后续“推翻条件：需求允许删除历史或要求追加回退记录”的判断也失去来源依据。
- 修改建议：来源对照改为只引 E19，并写明 E11 仅有 revert 语义、机制未展开，按“来源无对应做法/未展开”处理；取舍写清为何仍采用“保留事实、移动当前指向”。

### B2. R5 — 多个 DQ 的来源对照引用不支持其结论，且未标明采用、调整或拒绝及判据评价

- 位置：`design.md:63`（DQ1）、`76`（DQ2）、`115`（DQ5）、`141`（DQ7）、`154`（DQ8）、`228`（DQ14）；对照 `evidence.md` 的 E3、E5、E6、E9、E12、E14、E15、E16、E17、E20、E25、E27。
- 原文（逐项）：
  - DQ1：“来源中运行组件各自带事件循环或异步任务（E3、E6、E15），会话存储操作本身是同步调用”。E3 是 Claude Code 异步持久化写入与重试/丢批次，E6 是 Codex 写入承诺分层，E15 是 Pi Agent 输入准入与损坏分类，均未说运行组件带事件循环或异步任务；“存储操作本身是同步调用”没有证据条目。
  - DQ5：“来源要求输入接受规则可配置、中断后未读输入有独立语义（E3、E16）”。E3 不涉及输入接受规则可配置；对应证据是 E14（busy 输入策略）与 E16（中断后未读输入）。
  - DQ7：“来源以存储层所有权或版本检查处理并发（E5、E9、E12、E17、E25）”。E12 明确写持久 claim 不是跨进程锁、不提供 fencing token；E17 是同 ID 多写者丢历史的风险；E25 是幂等作用域。
  - DQ8：“来源要求去重作用域与第一次写入规则（E5、E17、E20、E25）”。只有 E25 支持；E3（幂等去重）与 E14（requestId 去重作用域）才是对应证据，E5、E17、E20 是所有权、分支与非功能边界。
  - DQ14：“来源把存储所有权与版本检查放在存储层（E5、E9、E12、E25）”。E9 是跨进程内核锁，E12 是否定跨进程锁的 claim，E25 是去重作用域。
  - DQ2：“观察侧有独立读取与修复入口（E9、E27）”。E27 是首次写入、追加回滚与重开后的句柄失效；读取与修复入口对应 E9、E15。
  - 另外，15 个 DQ 的来源对照均只写“来源要求/来源把……”，没有逐项标明采用、调整还是拒绝，也没有写出对照合格判据的评价；DQ6 与 DQ9 写了来源分歧（E2/E13、E28），但没有写明取舍理由。
- 违反标准：R5（每个设计问题完成来源对照，标明采用、调整或拒绝及判据评价；来源之间有分歧或与设计选择不同时写明取舍）。
- 为何阻断：来源对照是 R5、R6 的输入；引用错误会把“来源支持”的结论建立在不存在的证据上，例如 DQ7 把明确否定跨进程互斥的来源当作支持依据。设计不能据此声称来源对照已完成。
- 修改建议：逐条 DQ 重写来源对照：按来源列出实际做法与 E 编号，逐来源写“采用/调整/拒绝”与对照合格判据的评价；纠正上述 E 编号；对 E2/E13、E28 等分歧写出取舍；无对应做法的来源写明。

### B3. R19、R9 — 设计声称各路径只依赖所需原子能力 trait，冻结代码中所有路径都持有组合 trait

- 位置：`design.md:229`（DQ14 候选比较）、`294`（契约走查）、`339`（R19 自检）、`232`（DQ14 后果）；`contract.rs:936-961`、`1181-1183`；`minimal.rs:149`、`222`。
- 原文：`design.md:294` “存储提供方实现，由组合根以 `Arc<dyn SessionStorage>` 注入；组合 trait 不新增方法，调用方按职责依赖原子 trait”；`design.md:339` “观察方、写入方、生命周期与关闭路径只依赖各自需要的原子 trait”；DQ14 候选比较 “b 中观察方只依赖读与修复相关的原子 trait，写入方依赖记录与投影，生命周期与所有权单独成组”。
- 反例：冻结契约唯一的注入点是 `SessionStore::new_with_storage(storage: Arc<dyn SessionStorage>)`（`contract.rs:1181`）；`minimal.rs:149` 的 `StoreInner.storage` 与 `222` 的 `MinimalStore::new` 均持有 `Arc<dyn SessionStorage>`；`grep -n "dyn Session" src tests` 没有出现任何 `dyn SessionLifecycleStorage`、`dyn SessionRecordStorage`、`dyn SessionProjectionStorage`、`dyn SessionRepairStorage`、`dyn SessionOwnershipStorage`，即观察方、写入方、生命周期与关闭路径在契约骨架与验证代码里没有任何一处只依赖原子 trait。DQ14 自己的“后果与风险”（`design.md:232`）也写“会话对象内部持有 `Arc<dyn SessionStorage>` 组合对象，由组合根一次注入”，与 339 行自检自相矛盾。
- 违反标准：R19（不同调用方需要的能力分开成各自的最小接口，调用方只依赖自己使用的能力）、R9（领域模型、对外契约与模块边界一致）。
- 为何阻断：用户已明确把不符合 SOLID 纳入阻断，并认可组合 trait 本身不算职责混放；问题不在拆分形式，而在设计的依赖隔离声明与冻结产物不符——组合根注入组合 trait 后，所有路径仍依赖全部 13 个方法，ISP 只在接口定义上成立、在消费侧没有落地。第四轮契约评审建议 1（“公开注入点只接受组合 `Arc<dyn SessionStorage>`，五个原子能力 trait 在公开面上没有各自的消费入口”）在设计中未被回应，反而被写成“已只依赖各自需要的原子 trait”。
- 修改建议：二选一并同步修订正文与代码：其一，把会话内部各路径改为持有各自需要的原子 trait 对象（例如读取入口构造时接收 `Arc<dyn SessionRecordStorage>`、`Arc<dyn SessionProjectionStorage>`、`Arc<dyn SessionRepairStorage>`，写入路径接收记录与投影，生命周期与所有权另组），并补使用方代码或探针展示；其二，若保留单一组合注入点，则删除 `design.md:294/339` 与 DQ14 中“只依赖所需原子 trait”的表述，写明拆分只用于实现方按能力分块、组合根与所有路径依赖完整端口，并把第四轮建议 1 作为未解决限制登记。

### B4. R22、R15 — `WriteError::WriteFailed` 声称包含刷写失败，但刷写失败只报告为 `PointState::Failed`

- 位置：`contract.rs:85-86`（`/// 写入失败（含存储接受失败、刷写失败）。`）、`996-998`（`flush` 注释）、`design.md:300` 与 `301`、`tests/use_cases.rs:108-119`（`f02_s3`）、`1408-1423`（`f09_s5`）。
- 原文：`design.md:300` “`WriteFailed` 来自写入或刷写失败（F04-S1）”；`contract.rs:85` “写入失败（含存储接受失败、刷写失败）”。同一设计 `design.md:301` 又写“`flush` 同步阻塞到存储返回，存储刷写失败报告为完成点 `flushed: PointState::Failed`，不返回 `HandleError::Storage`”。
- 反例：`flush` 的返回类型是 `Result<WriteCompletion, HandleError>`，刷写失败走 `Ok(WriteCompletion { flushed: PointState::Failed })`；`submit` 只在存储接受失败时产生 `WriteError::WriteFailed`（`minimal.rs:406`），`append_fact` 只在追加失败时产生（`minimal.rs:499`）。`grep -n "WriteFailed" tests/*.rs src/*.rs` 中没有任何路径让刷写失败产生 `WriteError::WriteFailed`。同一件事（刷写失败）被写成两个名字，其中一个不可达。
- 违反标准：R15（一词一义，处置相同的不拆成两个词，处置不同的不共用一个词）、R22（同一概念在返回值、事件和历史里用同一名称和同一表示；契约骨架与正文用同一套名称）。
- 为何阻断：调用方只看签名和类型时，会认为刷写失败可能以 `WriteError::WriteFailed` 出现在 `SubmitResult` 或 `RuntimeInstance::append_fact` 的返回里，并据此写分支；实际它只出现在完成点里。契约骨架与设计正文对同一失败给出互斥的两种表示，且类型允许的通道没有用例和产生路径。
- 修改建议：删除 `contract.rs:85` 与 `design.md:300` 中“刷写失败”的字样，只保留存储接受/写入失败；或在契约中定义刷写失败确实经 `WriteError::WriteFailed` 报告的路径并补用例。二者取其一，使正文、注释与用例一致。

### B5. R7 — 多数决策的“后果与风险”没有风险，DQ2、DQ7 的条目不是该决策的后果或风险

- 位置：`design.md:80`（DQ2）、`145`（DQ7）、`90`（DQ3）、`106`（DQ4）、`142`（DQ7 另见）、`182`（DQ10）、`170`（DQ9）等；`design.md:55-245` 各 DQ 的“后果与风险”小节。
- 原文：DQ2 “后果与风险：组合根负责用 `SessionStore::new_with_storage` 选择存储实现。”；DQ7 “后果与风险：最简实现中 `StubStorage` 在首次写入时占用写者所有权，`takeover` 转移，`release_writer` 释放。”
- 反例：DQ2 的条目讲的是组合根如何注入存储，属于 DQ14 的接线事实，既不是选择“按角色拆分四个对象”的后果，也没有风险（例如四个对象的使用方需要选对入口、观察方无法写入的边界、对象数量增加）。DQ7 的条目描述的是验证用桩的内部行为，不是“写者所有权与版本冲突”决策对调用方和存储提供方的后果与风险（例如所有权接管时机、旧写者被拒绝的时机、跨进程语义在最小实现中未验证）。其余 DQ 的条目大多只写后果，未写风险（如 DQ3、DQ4、DQ6、DQ9、DQ10、DQ13）。
- 违反标准：R7（每个决策有选择、拒绝其他候选的理由、后果、风险和推翻条件）。
- 为何阻断：风险是用户确认设计时要接受的代价；缺风险的决策记录无法支撑确认。R7 明确把“风险”列为每个决策的必备项，而冻结设计中至少 DQ2、DQ7 的该项完全不对应风险。
- 修改建议：逐 DQ 补齐风险，并区分“后果”与“风险”：DQ2 写对象数量与角色误用的风险；DQ7 写所有权接管与跨进程验证在最小实现中未覆盖的风险；其余 DQ 补写调用方、存储提供方或后续实现要承担的风险；最小实现说明移到单独的“验证实现说明”或“未解决限制”。

### B6. R17、R18 — `RestoreScope::HistoryOnly` 的后果未写明，恢复操作没有期限与终止语义

- 位置：`contract.rs:609-613`（`RestoreScope` 两个变体无注释）、`1193-1199`（`SessionStore::restore` 无期限/阻塞说明）、`design.md:189`（DQ11）、`271`（关键流程 6）；`minimal.rs:1444-1448`、`1481-1485`。
- 原文：`design.md:271` “恢复：`SessionStore::restore(id, RestoreRequest)` 按范围报告 `ScopeOutcome`；失败时 `handle` 为 `None`。”；`design.md:189` “按 `RestoreScope`（只历史、历史与配置）分别报告结果；失败时按 `RestoreFailure` 给出类别且不给句柄”。
- 反例：以应用调用方身份追问“选了只恢复历史之后，拿到的句柄用什么配置运行、是否仍然持久化”——设计、契约注释与用例都没有回答。最小实现 `minimal.rs:1444-1448` 在 `HistoryOnly` 时读持久配置，存在就用持久配置（`durable` 仍为真），配置缺失时静默退回 `SessionConfig::in_memory()`（会话变成内存会话），而报告里 `config` 是 `NotRequested`、`handle` 是 `Some`。`f05_s16` 只断言 `config == NotRequested` 与 `handle.is_some()`，没有检查恢复后句柄的配置与持久化属性。其次追问时间：`restore`（以及 `create`、`select`、`load_runtime`、`branch`、`revert`、`SessionReader::repair`）可能长时间阻塞在存储上，契约只对 `flush` 写了“同步阻塞、不设期限”，对 `restore` 没有写期限由谁给出、超期怎样、不承诺什么。
- 违反标准：R17（每个可选语义写明选择后的可观察后果）、R18（可能长时间进行的操作，包括恢复，写明期限、收尾、结局与不承诺什么）。
- 为何阻断：`RestoreScope` 是调用方可选的语义，只恢复历史是 F05-S16 的判定场景；调用方看不到恢复后会话的配置来源和持久化属性，最小实现还在配置缺失时静默改变持久化属性，这属于“选了不知道后果”。恢复又是 R18 明确点名的操作，契约与设计对它的时间语义空白。
- 修改建议：在 `RestoreScope` 注释与设计 DQ11 写明：`HistoryOnly` 恢复出的句柄使用什么配置（例如沿用存储配置但报告 `NotRequested`，或使用默认配置）、是否持久化、配置缺失时如何报告；为 `restore` 及其他阻塞存储的操作写明期限、是否可取消、超时或长期不返回时的处置和不承诺，或补一条覆盖恢复后配置/持久化属性与恢复阻塞语义的探针用例。

## 建议项

1. R22：`design.md:407` 写“总体图与设计独立审查尚未完成”，但 `design.md:347-359` 已写明两张图已绘制并逐项核对；`design.md:411-412`“契约评审复核通过后由专职作图子代理绘制总体图与设计总图”也已过时（契约评审四轮已完成）。建议删除或更新这两处状态文字。
2. R22：设计总图第 8 条流程写 `restore(id, RestoreScope：HistoryOnly / HistoryAndConfig)`（`design-overview.excalidraw.md` 文本元素 `tx00058`），正文与契约的参数是 `RestoreRequest`；系统总体图把 `CloseHandle::wait(timeout)` 的结果写成 `→ CloseOutcome`（`design-system.excalidraw.md` 文本元素 `tx00017`），实际返回 `Result<CloseResult, WaitError>`，`CloseOutcome` 只是 `CloseResult.outcome`；设计总图的 `RestoreReport` 节点文字含“resume_work 报告最后提交阶段与结果未知的外部副作用”，而 `resume_work` 是 `SessionHandle` 的方法、返回 `ResumeReport`。建议统一图与契约的名称与返回形状。
3. R9：领域模型表（`design.md:249-262`）没有列出 `WorkHandle` 与 `ResponseDraft`，这两个对象在对外契约、使用方代码与两张图中都出现；`WriterToken`、`RequestKey`、`SessionMeta` 等边界类型也未在表中说明存在理由。建议补行，或明确该表只列主要对象。
4. R3：DR4（`design.md:29`）把“写者所有权与版本检查由存储提供方承担”写进设计要求，这是方案机制（DQ7 的选择）而不是需求推导出的设计要求。建议 DR4 只写可观察的冲突类别与不静默覆盖，把责任归属留在 DQ7。
5. R6：候选比较大多只写“a 不满足 F…；b 覆盖…”，没有标明每项依据是需求、来源事实、推导还是假设；设计没有“假设”登记（如 DQ1 的“调用方负责不在同一线程上阻塞自身工作”、DQ8 的“去重表由入口维护”、DQ14 的“实现方按原子能力分块实现”）。建议补标注与假设清单。
6. R8：`FactKind::ProjectionChanged`（`contract.rs:431`）在契约中定义、在 `minimal.rs:55/69` 有标签往返，但没有任何路径产生该事实（`apply_projection_change` 只写投影，不追加事实），也没有用例覆盖。建议说明何时由谁写入该事实，或在需求不要求时删除该变体。
7. R17/R21：运行实例被替换后旧 `RuntimeInstance` 的结局未写明：契约只写旧句柄失效（`design.md:254`），最小实现中旧运行实例的 `append_fact` 返回 `WriteError::HandleInvalidated`（`minimal.rs:460-465`）。建议在 `RuntimeInstance` 注释与设计领域模型中写明替换后旧实例不可用及对应错误类别。
8. R17/R16：`InterruptRule::HandleSeparately` 下 `UnprocessedInput` 只带 `write_id` 与处置类别、不带输入文本（`contract.rs:380-391`），输入已从待处理视图移除，调用方若未自行保留原文无法“在会话外处置”；`interrupt` 的名称承诺中止工作而契约写明不取消在途工作。建议在结果中带回输入文本或写明调用方义务，并在方法名或签名层注释中说明 `interrupt` 只处置待处理输入。
9. R18：`flush` 写明“不设期限”（`contract.rs:996-998`），存储长期不返回时调用方没有取消或超时途径，契约未写明“不承诺可取消”或可做的处置；第三轮契约评审建议 2 仍成立。
10. R17：`SessionStore::reader(&id)` 对从未创建的标识也返回 `SessionReader`，此后各读取操作返回 `NotFound` 还是空结果未写明（第三轮契约评审建议 3）；`SessionHandle::completion` 对未知写入编号在最小实现中返回 `SessionError::Unavailable`（`minimal.rs:692-703`），与 `SessionError::Unavailable` 注释“当前句柄或运行实例已不可用于该操作”不符，建议写明或改类别。
11. R15/R22：完成类词仍有 `CloseOutcome::Succeeded`、`ScopeOutcome::Completed`、`PointState::Complete`、`WorkTerminal::Completed`；“不可用”仍有 `WriteError::HandleClosed`/`HandleInvalidated`、`HandleError::Closed`/`Invalidated`、`SessionError::Unavailable` 三套；`WriteId` 与 `Position` 同为 `u64` 别名；`RepairResult` 与 `RepairOutcome` 同形双类型。以上为前几轮契约评审已记录、作者暂缓的建议，本轮仍成立。

## 可执行证据

- 哈希核对：`shasum -a 256 docs/topics/AGENT-002-SESSION-REQUIREMENTS/design.md` 输出 `a11fc4ed38b095bd80e6335a1dc9513d4379e8f465e738bc754e64dc0a514329`，与任务给出的冻结哈希一致。
- 命令：`cargo test -p agent002-session-contract --locked`（在仓库根目录运行，只读，未修改任何文件）。
- 结果：`src/lib.rs` 0 通过；`tests/caller_roles.rs` 4 通过；`tests/probes.rs` 13 通过；`tests/use_cases.rs` 79 通过；0 失败。与 `design.md:366-368` 及 `README.md`“场景用例 79 个、探针用例 13 个、使用方代码 4 段已全部通过”一致。
- `grep -n "pub trait" contract-verification/AGENT-002-session/src/contract.rs`：命中五个原子能力 trait 与 `SessionStorage`（第 891、907、918、924、929、944 行），与 `contract-review.md` 第四轮及 `design.md:294` 一致；`grep -c "impl .* for StubStorage" src/stubs.rs` 为 6（五个存储能力实现加 `Default`），与“分五个 impl 实现”一致。
- `grep -n "dyn Session" src tests`：只命中 `Arc<dyn SessionStorage>`（`minimal.rs:18、149、222、1599`、`contract.rs:1181`），没有原子能力 trait 的对象引用；用于核对 B3。
- `grep -rn "WriteFailed" tests/*.rs src/*.rs` 与 `f02_s3`、`f09_s5`：刷写失败只断言 `PointState::Failed` / `CloseOutcome::Failed`，没有 `WriteError::WriteFailed` 路径；用于核对 B4。
- `grep -rn "ProjectionChanged" src tests`：只有 `contract.rs:431` 定义与 `minimal.rs:55、69` 的标签往返，无产生路径与用例；用于核对建议 6。
- 变异检查未复现：`README.md:26` 登记的 `./contract-verification/AGENT-002-session/mutation-check.sh` 会临时改写 `src/minimal.rs`，本轮任务要求只读验证、不修改源码，因此未运行。`design.md:369` 与 `README.md:41` 声称 14 项变异全部被发现；`grep -c "^run_mutation " mutation-check.sh` 为 14，与“含 14 项”一致，但“全部被发现”的结果本审查未复现，不记为已核实，也不记为不一致。
- 契约评审抽查：`contract-review.md` 第一轮 11 项阻断、第二轮 4 项、第三轮 0 项、第四轮 0 项的记录与 `design.md:373` 的摘要一致；第四轮 R19 核对表中的“调用方只依赖需要的能力”一行注明“通过（附建议 1）”，与冻结代码一致，但 `design.md:294/339` 的表述强于该结论（见 B3）。

阻断项总数：6
建议项总数：11
