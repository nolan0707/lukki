# 方案设计修订记录

本文件记录 `design.md` 的修订历史、过程证据、用例暴露并回改的问题与各轮审查回应。正文只保留当前有效设计。

## 2026-12-22 初稿

- 输入：冻结需求基线 revision 6（已确认）、`direction.md`、`synthesis.md`、`evidence.md`、`questions.md`，以及设计对照子代理报告（四角色使用方代码草样、DQ1—DQ25 设计问题、来源对照与 18 处需求含糊评估）。对照报告把多数含糊判为设计留白，不退回需求基线。
- 形成设计问题 DQ1—DQ15 与决策记录；契约骨架 `contract-verification/AGENT-002-session/src/contract.rs`、端口桩 `src/stubs.rs`、最简实现 `src/minimal.rs`。
- 用例编写中回改最小实现的问题：
  - 去重表原在单个入口内，跨入口看不到；改为进程内共享表，并按 F06-S5、S8、S9、S10 的跨会话与跨类型场景验证。
  - 首次加载运行实例原会立即替换写者令牌，使创建得到的句柄失效；改为首次加载复用当前令牌，第二次加载才替换，对应 F01-S2 的“替换”语义。
- 契约验证：场景用例 79 个、探针用例 10 个、使用方代码 4 段全部通过；`cargo fmt --all -- --check` 与 `cargo clippy -p agent002-session-contract --all-targets --locked -- -D warnings` 通过。
- 变异检查 `mutation-check.sh` 含 14 项变异，由用户执行，14 项全部为有效变异且被用例发现，结果通过。
- 契约评审与设计独立审查尚未进行，总体图待契约评审通过后绘制。

## 2026-12-22 契约评审第一轮回应

独立审查者按 `design-contract.md` 评审契约骨架与用例，记录在 `contract-review.md`，阻断项 11 项、建议项 8 项。作者逐项处理：

- B1：`WriteError` 拆分 `HandleClosed` 与 `HandleInvalidated`；运行实例替换后的旧句柄写入返回 `HandleInvalidated`，探针用例同步更新。
- B2：`HandleOps`、`RuntimeOps`、`ReaderOps`、`StoreOps`、`CloseWait`、`ResponseDraftOps`、`WorkOps` 改为 `pub(crate)`，公开面只保留对象类型与 `SessionStorage` 端口。
- B3：`SessionStorage` 注释补充调用约定（同步、并发进入、同会话串行化、不回调、可阻塞、不提供异步边界）。
- B4：`CloseHandle::wait` 改为 `&self`，超时后可再次等待；`flush` 注释说明同步阻塞与完成点含义。
- B5：`interrupt`、`flush`、`revert`、`update_config` 改返回 `Result<_, HandleError>`；`interrupt` 说明不取消在途工作，在途终态只由 `WorkHandle::finish` 报告。
- B6：`AcceptanceRule`、`InterruptRule` 各变体补充后果注释；F02-S8、F02-S10 补充待处理视图断言。
- B7：`ProjectionChange::Compress` 与 `Rebuild` 携带 `items` 与 `provenance`，`Reset` 表示空投影与空映射；最简实现与 F03 用例同步。
- B8：`SubmitResult` 改为 `Accepted`、`Rejected`、`Failed` 三个变体，配读取方法；用例改用方法访问。
- B9：新增 `HandleError` 供非写入句柄操作使用。
- B10：`SessionMeta` 去掉配置字段，配置只经 `read_config`、`write_config` 与 `create` 的配置参数读写；最简实现与端口桩同步。
- B11：事实类别 `FactKind::ProjectionChange` 改名为 `ProjectionChanged`。
- 建议项：删除 `caller_roles.rs` 中的 `Arc::strong_count`；其余建议（名称统一、新类型包装、统一完成词、补充枚举说明等）暂缓，留待实现阶段。
- 修改后 `cargo test -p agent002-session-contract --locked` 通过（4 + 10 + 79），`cargo fmt --all -- --check` 与 `cargo clippy -p agent002-session-contract --all-targets --locked -- -D warnings` 通过。`mutation-check.sh` 的“重复请求不回放第一次结果”锚点随回放构造器更新；用户重新运行脚本，14 项全部为有效变异且被用例发现，输出“变异检查通过”。

## 2026-12-22 契约评审第二轮回应

独立审查者第二轮复核记录追加在 `contract-review.md`：阻断项 4 项（B3、B4、B5 部分解决，新增 B12），建议项 7 项。作者处理如下：

- B3：`SessionHandle`、`SessionStore`、`RuntimeInstance`、`SessionReader` 注释补充共享与并发约定（可跨线程并发调用、同一会话按到达顺序串行处理、可阻塞到存储返回、不提供回调）；新增探针 `probe_shared_handle_concurrent_use` 验证同一句柄在多线程并发提交。
- B4：`flush` 注释写明同步阻塞、不设期限、存储刷写失败报告为 `flushed: PointState::Failed`、句柄不可用返回 `HandleError`；`HandleError::Storage` 的适用范围与 `WaitError::Session` 的触发条件写入注释。
- B5：`interrupt` 与 `InterruptOutcome` 注释写明不取消在途工作，在途终态只由 `WorkHandle::finish` 报告并经 `close().wait` 的在途终态列表观察；新增探针 `probe_interrupt_does_not_cancel_in_flight_work`。
- B12：`StorageError` 增加 `ReadFailed(String)`；`SessionReader::read_facts`、`read_pending_inputs`、`branch_source`、`repair` 改为返回 `Result<_, SessionError>`，与 `read_projection`、`current_pointer` 一致，存储读失败映射为 `SessionError::Storage`，不伪装成空结果；最简实现与端口桩同步，新增探针 `probe_reader_storage_read_failure_reported`。
- 建议项：接受并记录 B4 建议 1（`flush` 通道与 `WaitError::Session` 的触发条件）；其余建议（收窄 `SubmitResult` 类型、构造器可见性、关闭后可用操作清单、错误名称统一、`HandleSeparately` 带回输入文本、完成词与新类型等）暂缓，留待实现阶段或后续契约修订。
- 修改后 `cargo test -p agent002-session-contract --locked` 通过（4 + 13 + 79），fmt 与 clippy 通过；`mutation-check.sh` 14 项全部被发现，输出“变异检查通过”。

## 2026-12-22 契约评审第三轮

独立审查者第三轮复核记录追加在 `contract-review.md`：B3、B4、B5、B12 均已解决，新增阻断项 0 项，建议项 5 项（`CloseHandle`/`ResponseDraft`/`WorkHandle` 并发约定、`flush` 无期限时的处置说明、`SessionStore::reader` 对未创建标识的读取结局、上轮暂缓建议、变异检查记录未由审查者重跑）。契约评审通过；建议项留待实现阶段处理，不影响设计确认。

## 2026-12-22 按 SOLID 拆分存储端口（R19 更新后）

- 用户指出 `SessionStorage` 13 个方法违反 SOLID 的单一职责与接口隔离，要求把不符合 SOLID 纳入阻断，同时认可 Rust 标准库式由原子能力 trait 经 supertrait 组合的做法。
- 更新 `docs/rubrics/design-contract.md` 的 R19：阻断项明确包含 SRP、ISP、OCP/LSP/DIP，并写明组合 trait 只汇总原子能力、不新增方法不算职责混放。
- 契约骨架把 `SessionStorage` 拆为 `SessionLifecycleStorage`（create、read_meta、write_meta、read_config、write_config）、`SessionRecordStorage`（append、flush、read_durable）、`SessionProjectionStorage`（read_projection、write_projection）、`SessionRepairStorage`（repair）、`SessionOwnershipStorage`（takeover、release_writer）；`SessionStorage` 改为不新增方法的组合 trait 并提供 blanket impl。端口桩分五个 impl 实现，最简实现与用例无需改动。
- DQ14 改写为上述方案；`cargo test -p agent002-session-contract --locked` 通过（4 + 13 + 79），fmt、clippy 通过；`mutation-check.sh` 14 项全部被发现。
- 待第四轮独立契约评审按新 R19 复核。

## 2026-12-22 契约评审第四轮

独立审查者第四轮复核记录追加在 `contract-review.md`：按更新后的 R19 核对，五个原子能力 trait 各自单一职责，`SessionStorage` 只经 supertrait 汇总且无新增方法，blanket impl 带 `?Sized`，调用方按职责依赖原子 trait；阻断项 0 项，建议项 5 项（公开注入点只接受组合 trait、`read_meta` 与 `read_config` 缺失表示不一致、原子 trait 注释措辞、`SessionLifecycleStorage` 名称、前轮暂缓建议）。契约评审通过；建议项留待实现阶段。


## 2026-12-22 设计独立审查第一轮回应

独立审查者第一轮记录在 `design-review.md`：阻断项 6 项（B1—B6），建议项 11 项。作者处理如下：

- B1：DQ10 来源对照改为只引 E19（Codex 写新不可变历史并 CAS 切换当前指针），写明 E11 的 OpenCode revert 语义未展开机制，按“来源未展开机制”处理，不作为支持证据；取舍写明为何仍采用“保留事实、移动当前指向”。
- B2：15 个 DQ 的来源对照按来源重写，纠正 DQ1、DQ2、DQ5、DQ7、DQ8、DQ14 的错误 E 编号（如 DQ7 删去被当作支持证据的 E12，改写为来源明确否定持久 claim 是跨进程互斥）；每个 DQ 补“采用/调整/拒绝与判据评价”；DQ6 的 E2/E13 对应关系分歧与 DQ9 的 E28 继承规则分歧写明取舍（用 `Provenance::{Mapped, Unavailable}` 同时表达两种情形；继承只承诺报告标注）。
- B3：契约验证的最简实现改为按路径持有原子能力 trait 对象：`minimal.rs` 的 `StoragePorts::split` 在注入时把 `Arc<dyn SessionStorage>` 拆成五个原子 trait 对象，`Reader` 只持有元数据、记录、投影、修复，`Runtime`/`ResponseOps` 持有记录、投影、元数据与所有权，`Handle`/`CloseOps` 持有元数据、记录、投影与所有权，`Store` 持有全部五个用于组装；`StoreInner` 只保留状态，辅助函数按参数接收所需的 trait 引用。设计正文 DQ14、契约走查与 R19 自检同步改写。
- B4：`WriteError::WriteFailed` 注释与设计正文删去“刷写失败”，写明只来自存储接受失败或追加失败，刷写失败只报告为完成点 `flushed: PointState::Failed` 或关闭结果失败；`StorageError::WriteFailed` 注释写明 `flush` 失败经会话转为完成点。
- B5：每个 DQ 的“后果与风险”拆为“后果”与“风险”两项；DQ2 改写为对象数量与角色误用的风险，DQ7 改写为跨进程验证与所有权接管风险；最小实现说明集中到“未解决限制”。
- B6：`RestoreScope` 两个变体补充后果注释：`HistoryOnly` 恢复出的句柄按默认内存配置（`SessionConfig::in_memory()`）运行，读取恢复出的历史快照，后续写入与配置修改不持久化，不恢复待处理输入，配置缺失不导致失败也不报告为已恢复；`HistoryAndConfig` 写明失败类别与不给句柄。`SessionStore::restore` 补充期限与取消说明（同步阻塞、不设期限、不可取消、不承诺部分结果）；最简实现的 `HistoryOnly` 不再静默读取持久配置，改为内存快照；`f05_s16` 增加历史可读断言，新增探针 `probe_history_only_restore_is_in_memory_and_does_not_persist`；DQ11、关键流程 6、调用方义务与 R17/R18 自检同步。
- 建议项处理：建议 1（过时状态文字）、3（领域模型补 `ResponseDraft`、`WorkHandle` 行）、4（DR4 去掉机制表述）、5（假设登记）、7（运行实例替换后旧实例写入返回 `HandleInvalidated`）、9（`flush` 不设期限与取消说明）、10（未处理事项登记）已在正文处理；建议 2（图与正文名称差异）、6（`FactKind::ProjectionChanged` 无产生路径）、8（`HandleSeparately` 不带回输入文本）、11（命名与新类型统一）登记在“未解决限制”，留待实现阶段或后续契约修订。
- 修改后 `cargo test -p agent002-session-contract --locked` 通过（4 + 14 + 79），fmt 与 clippy 通过；`mutation-check.sh` 14 项全部被发现。
