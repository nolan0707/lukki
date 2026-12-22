# 方案设计修订记录

本文件记录 `design.md` 的修订历史、过程证据、用例暴露并回改的问题与各轮审查回应。正文只保留当前有效设计。

## 2026-12-22 初稿

- 输入：冻结需求基线第 9 版（revision 48，`confirm-requirements-1`）、`direction.md`、`synthesis.md`、`evidence.md`、`questions.md`。定向核对来源笔记的上下文相关事实与限定；设计对照结论见综合与需求基线，本设计按 D1—D13 组织设计问题 DQ1—DQ13。
- 契约验证目录 `contract-verification/AGENT-004-context/`：
  - `src/contract.rs` 契约骨架：标识、输入、模型可见上下文、损失、修订、快照与尝试、调用结果、预算、错误、角色对象 `ContextCaller`、`ContextObserver`、`ProviderView` 与组合根 `context(ports)`。
  - `src/minimal.rs` 最简实现：单把锁保存实例内记录；按提供方当前值同步构建条目、损失与快照。
  - `src/stubs.rs` 端口桩：六个提供方桩与 `Harness`。
  - `tests/caller_roles.rs` 七段使用方代码；`tests/use_cases.rs` 57 个场景用例；`tests/probes.rs` 10 个探针用例。
- 用例编写与检查中回改的问题：
  - `MaterialInclusion`、`ErrorOutcome` 缺少相等比较，调用方无法断言结果；补齐派生。
  - `ToolSnapshot` 不含可见声明，F02-S7—S10 无法在快照上观察可见声明与可执行集合两方；可见声明改从组装结果的模型可见上下文读取，快照保留可执行集合与一致情况；用例同步。
  - 外部化预览原先取全文，F04-S1 的“预览与全文不同”失败；端口桩预览改为前 4 个字符加省略号。
  - 重试后记录溢出错误使前一次尝试为 `Failed(Overflow)` 而非 `Prepared`；探针期望修正。
  - `minimal.rs` 中工具结果循环覆盖历史列表，导致历史边界为空；在循环前保存历史标识。
  - `externalize` 中条目借用与引用写入冲突；改为先取条目索引与内容，再保存，再更新条目。
- 变异检查 `mutation-check.sh` 含 15 项变异：两项初版未被发现（“保存失败仍产生成功引用”只改消息文本未改可观察行为；“失效状态被报告为读取失败”改的是不会走到的分支），改为改实际分支（保存失败忽略不可用处置；失效读取分支返回读取失败），15 项全部被用例发现，输出“变异检查通过”。
- 验证：`cargo test -p agent004-context-contract --locked` 通过（57 + 10 + 1）；`cargo fmt --all -- --check` 通过；`cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings` 与工作区 clippy 通过。
- `design.md` 初稿：13 个规定小节加“可被推翻的断言与验证场景”；契约质量自检按 R8、R9、R15—R23 逐项记录；`research-workflow check` 仅报两张图未生成（契约评审通过后绘制）。
- 契约评审与设计独立审查尚未进行。

## 2026-12-22 契约评审第一轮回应

独立审查者按 `design-contract.md` 评审契约骨架与用例，记录在 `contract-review.md`：阻断项 10 项、建议项 11 项。作者逐项处理：

- B1：删除无生产者的 `ContextError::UnknownReference`、`GeneratedReason::ModelCapabilityProjection`、`MaterialKind::ToolResult` 与 `LossCategory::MediaOmitted`；`ReadResult` 与 `ReadBackResult` 合并为 `ReadResult`。
- B2：`Boundary.request` 改名为 `attempt`，与 `AttemptRecord.attempt` 同名；`SwitchRecord.old_model_compression` 改为 `Option<Boundary>`。
- B3：新增 `ContextError::NotExternalizable(MaterialId)`，对非文本或已是引用的条目返回；探针同步。
- B4：`ProjectionOperation::Filter` 与 `Omit` 合并为 `Omit`，每个变体的内容、注解、损失类别与 `provenance` 后果写入注释；探针补充 `ConvertMedia` 与 `SynthesizeMissingResult` 经 `apply_projection` 的用例。
- B5：明确步骤级操作（投影、外部化、工具快照）作用于该步骤当前（最近一次）尝试；`ToolSnapshot` 增加 `attempt` 字段；新增 `ContextCaller::current_attempt`；探针 `probe_step_operations_target_current_attempt_only` 验证此前尝试不受影响。
- B6：`AttemptRecord` 注释改为“已发出的尝试不被后续修订、重试、取消或投影改写；当前尝试在发出前可被投影与外部化修改，`outcome` 随错误报告或取消更新”；`design.md` 不变量同步。
- B7：指令、历史、工具提供方的只读事实收拢为 `InstructionFacts`、`HistoryFacts`、`ToolFacts` 一次返回；`ModelSource` 以 `ModelInfo { capability, route }` 一次查询模型，压缩方法改名为 `compression_before_switch_succeeds(old_model)`；端口桩与使用方代码同步。
- B8：契约骨架头部写明端口调用约定：调用方线程同步调用、可能在内部锁持有时调用、不得回调上下文对象、允许阻塞、无异步边界、来源无失败通道（空集合即无内容）、外部存储失败经返回值报告。
- B9：`cancel` 与 `record_model_error` 注释写明作用于当前尝试、返回即完成、终态从 `AttemptRecord.outcome` 观察、已失败或已取消的尝试保持终态、不承诺取消的响应时限；最简实现同步修改；探针 `probe_cancel_keeps_failed_and_cancel_keeps_terminal_outcome` 覆盖失败后取消与取消后报错。
- B10：使用方代码修正：`instruction_provider` 从组装结果读取 `inclusions`；`tool_provider` 经 `ContextObserver` 读取调用记录并处理 `ExternalizeOutcome`；`history_provider` 读取模型可见上下文中的历史投影；`model_provider` 注释改为错误类别由应用调用方报告。
- 建议项处理：`Scope` 注释说明历史、运行中输入与工具结果的作用域由上下文赋予；`read_externalized` 先读存储方报告的引用状态再回读，失效分支可被探针与变异覆盖。
- 同步修改 `design.md`（DQ7、DQ8、DQ12、DQ13、领域模型、契约走查、契约质量自检、契约验证与未解决限制）、`README.md` 与 `mutation-check.sh`（更新两个失效锚点，新增“取消覆盖已失败的尝试”“已取消的尝试被错误报告覆盖”两项，共 17 项）。

修改后 `cargo test -p agent004-context-contract --locked` 通过（57 + 13 + 1）；`cargo fmt --all -- --check`、`cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings` 与工作区 clippy 通过；`mutation-check.sh` 17 项全部被发现，输出“变异检查通过”。

## 2026-12-22 契约评审第二轮回应

独立审查者第二轮复核记录追加在 `contract-review.md`：第一轮 B1—B10 全部已解决，新增阻断项 1 项（B11），剩余建议项 13 项。作者处理如下：

- B11：`record_model_error` 改为只在当前尝试为 `Prepared` 时改变终态并可能触发溢出恢复；当前尝试已为 `Failed` 或 `Cancelled` 时保持不变并返回 `OrdinaryFailure`。`contract.rs` 注释同步。探针 `probe_overflow_after_failed_or_repeated_error_does_not_recover` 覆盖“失败后报告溢出错误不恢复”与“恢复尝试上的普通错误只标记失败”；变异项“已失败或已取消的尝试被错误报告覆盖”锚点同步。
- `design.md`（DQ8、契约走查、契约验证）、`README.md` 同步为探针 14 个。
- 验证：`cargo test -p agent004-context-contract --locked` 通过（57 + 14 + 1）；fmt 与 clippy 通过；`mutation-check.sh` 17 项全部被发现，输出“变异检查通过”。

## 2026-12-22 契约评审第三轮回应

独立审查者第三轮复核记录追加在 `contract-review.md`：B11 已解决，无新增阻断项，结论通过。第二轮 13 项建议项作为非阻断项保留，留待实现阶段处理；R19 来源对照写在 `design.md` DQ12，未纳入契约评审的冻结材料。

- `design.md` 契约验证节更新为契约评审通过（三轮回合、最终阻断项 0），并记录两轮修订要点。

## 2026-12-22 设计独立审查第一轮回应

独立审查者按 `design-process.md` 与 `design-contract.md` 审查冻结的设计（revision 1），记录在 `design-review.md`：阻断项 5 项、建议项 15 项（`record-review-design-1`，blocking 5，resolved 0）。作者逐项处理：

- B1：调用方义务改为“已外部化的引用条目不能再次外部化（得到 `NotExternalizable`；`UnknownMaterial` 只表示目标条目不在当前尝试中）”。
- B2：使用方代码按需求角色表重写：应用调用方补投影、外部化与回读、修订与工具快照、冲突视图、上下文与尝试读取；指令与资料提供方补损失读取并去掉 F07 声明；历史提供方补历史边界读取；工具提供方补损失读取并处理外部化成功、失败与错误分支；测试模型桩注册 `narrow`，`switch_model` 走成功路径。`design.md` 使用方代码一节的覆盖声明按角色表逐项改写。
- B3：DQ9 来源对照改引 E11（切换先压缩旧上下文、能力差异改变投影）与 E17（切换前压缩失败保留旧请求头与已领取输入），写明 E10、E20、E23、E25 不直接涉及模型切换；采用与判据评价同步。
- B4：新增 DR9（C03 范围边界）、DR10（C04 不产生量化承诺）、DR11（不变量），不变量段标注归属；需求覆盖表的 C03、C04 行改为指向 DR9、DR10。
- B5：R18 自检改为写明端口可能阻塞、期限由调用方或端口实现决定、契约不提供期限参数、超时、中断或取消在途调用、`cancel` 不中断在途调用、`read_externalized` 不重试；`Prepared` 语义写明；DQ1 后果同步；契约骨架头部与 `change_model_selection` 注释同步。
- 建议项处理：DQ2 来源对照改引 E5、E12、E18、E22、E27；R16 自检说明 `ContextPorts` 与组合根 `context` 的关系；`switch_model` 失败说明区分 `to == None` 与 `to == Some` 且 `old_model_compression == None`；写明 `change_model_selection` 对下一次组装的优先级；调用方义务区分提供方材料与调用方提交材料的 `MaterialId` 归属；写明 `read_externalized` 的未知引用不单独区分。其余建议（`InlineFallback` 与 `ExternalizeFallback` 合并、`Boundary` 语义说明、`pending_input_retained`、`BudgetConfig` 后果、`Prepared` 终态集合、图标签同步、候选比较依据标注、角色代码硬编码、`InstructionSource`/`MaterialSource` 拆分依据、未知引用说明）留待实现阶段或后续修订处理。

修改后 `cargo test -p agent004-context-contract --locked` 通过（57 + 14 + 1）；fmt、clippy 与 `mutation-check.sh`（17 项）通过。记录 `record-review-design-1-resolved`（blocking 5，resolved 5）后重新冻结为 revision 2（`freeze-design-2`），送第二轮设计审查。

## 2026-12-22 设计独立审查第二轮回应

独立审查者第二轮复核（`design-review.md`“第二轮复核”，对象为 revision 2 冻结版）结论：第一轮 B1—B5 全部已解决，新增阻断项 0，新增建议项 7 项（DR11 漏列两条不变量、DQ2 观察者证据措辞、工具提供方外部化只走错误分支、应用调用方冲突视图为空、`MaterialId` 注释归属、“不等待”措辞、第一轮遗留建议汇总）。已 `record-review-design-2`（blocking 0，resolved 0，revision 54）。建议项留待实现阶段处理，设计待用户确认。
