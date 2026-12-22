# AGENT-002 Session 方案设计独立审查（第二轮）

## 审查对象与依据

- 审查对象：`design.md`（revision 2，sha256 `3a47cad3740c874b32023b0d4d45806b95df473326cee6c941f692921a4cbf31`）、`requirements.md`（revision 6）、`contract-verification/AGENT-002-session/` 下的 `src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/`、`README.md`、`contract-review.md`、上一轮 `design-review.md`。
- 依据：`docs/rubrics/common.md`、`docs/rubrics/design-process.md`（R1—R7）、`docs/rubrics/design-contract.md`（R8、R9、R15—R23）。来源对照逐条核对 `evidence.md`（E1—E28）、`synthesis.md` 与需求基线；抽查来源笔记时核对了 `docs/research/implementations/` 下 Claude Code、OpenCode、Pi Agent 的会话笔记。
- 范围：只判定工具无法判定的语义质量；`research-workflow check --topic AGENT-002-SESSION-REQUIREMENTS` 返回 `result: ok`、`diagnostics: []`，结构与关联一致性已由工具通过，本记录不重复列出。未读取作者推理过程，未修改源码或专题文档（除本记录）。

## 结论

阻断项 0 项，建议项 10 项。上一轮 6 项阻断（B1—B6）均已闭环：DQ10 来源对照只引 E19，15 个 DQ 的来源对照均已按 E 编号核对且写明采用、调整或拒绝与判据评价，分歧处写明取舍；会话内部各路径已按原子能力 trait 拆分持有；`WriteFailed` 不再声称包含刷写失败；15 个 DQ 的“后果与风险”均有后果与风险；`RestoreScope::HistoryOnly` 的配置来源、持久化属性与配置缺失处理已写入契约注释、设计 DQ11 与关键流程 6，`restore` 已写明期限与不承诺，并新增覆盖探针。按 rubric 重新做完整证伪，未发现新的阻断项；满足方案设计交接条件，可提交用户确认设计。以下建议项不阻断交接。

### 上一轮阻断项闭环状态

| 编号 | 状态 | 核对依据 |
| --- | --- | --- |
| B1 | 已解决 | `design.md:191` 写明“写明‘写新不可变历史并切换当前指针’的只有 Codex……（E19）；OpenCode 有 revert 语义但已读范围未展开具体机制（E11），按‘来源未展开机制’处理，不作为本机制的支持证据”，与 `requirements.md` F08 限定及 `synthesis.md:225` 一致；风险项承认来源支撑面窄。 |
| B2 | 已解决 | 15 个 DQ 的“来源对照”与“采用/调整/拒绝与判据评价”逐条核对 `evidence.md`：DQ1（E3、E6、E8、E12、E15）、DQ2（E1、E4、E9、E14、E15、E18）、DQ3（E1、E4、E5、E9、E10、E12、E14、E18、E27）、DQ4（E3、E6、E8、E15、E16、E27）、DQ5（E14、E15、E16）、DQ6（E2、E4、E7、E11、E13、E28）、DQ7（E5、E9、E12、E14、E17、E20）、DQ8（E3、E14、E25）、DQ9（E1、E5、E11、E14、E22、E28）、DQ10（E11、E19）、DQ11（E3、E9、E12、E14、E18、E23、E28）、DQ12（E6、E8、E15、E16、E21、E27）、DQ13（E9、E15、E27）、DQ14（E4、E5、E8、E9、E12、E20）、DQ15（E3、E8、E9、E15、E27）均与事实条目相符，未再出现把否定性证据当支持依据的引用。分歧取舍：DQ1 拒绝异步 API 要求、DQ6 用 `Provenance::{Mapped, Unavailable}` 同时表达 E2 与 E13、DQ7 拒绝把持久 claim 当跨进程互斥（E12）、DQ9 对 E28 只承诺报告标注不规定取值，均已写明。 |
| B3 | 已解决 | `grep -n "dyn Session" src/*.rs tests/*.rs` 只命中组合 trait 注入点（`contract.rs:1191` `new_with_storage`、`minimal.rs:158` `split`、`242` `new`、`1668` `new_store`）；`minimal.rs` 字段：`Reader`（1284-1290）持元数据、记录、投影、修复；`Runtime`（1138-1146）持记录、投影、元数据、所有权；`Handle`（620-628）持元数据、记录、投影、所有权；`CloseOps`（1073-1078）持记录、所有权；`Store`（1364-1371）持全部五个；`ResponseOps`、`WorkOpsImpl` 只持记录（与元数据）。设计 `design.md:246、315、361` 的声明与字段类型一致（措辞不精确处见建议 1）。 |
| B4 | 已解决 | `contract.rs:85-86` 注释改为“写入失败：存储接受失败或追加失败。刷写失败不走本类别，只报告为完成点 `flushed: PointState::Failed` 或关闭结果失败”；`design.md:321` 与 DQ4 后果一致。`grep -n "WriteFailed"` 显示产生路径只在提交追加（`minimal.rs:417、434`）与 `append_fact` 追加（`526、527`）；关闭等待的刷写失败（`1116`）转为 `CloseOutcome::Failed`，无刷写失败产生 `WriteError::WriteFailed` 的路径；`f02_s3`、`f09_s5` 断言与之一致。 |
| B5 | 已解决 | 逐条检查 `design.md:55-264` 全部 15 个 DQ 的“后果与风险”：均同时包含“后果”与“风险”，且风险为真实代价（如 DQ2 对象数量与角色误用、DQ7 存储未真正检查与接管时机、DQ11 只恢复历史的句柄不持久化、DQ14 组合根仍注入完整组合 trait 的退化风险）。 |
| B6 | 已解决 | `contract.rs:609-619` `RestoreScope::HistoryOnly` 注释写明默认内存配置（`SessionConfig::in_memory()`）、不持久化、不恢复待处理输入、持久配置缺失/损坏/版本不兼容不导致失败也不报告为已恢复；`contract.rs:1205-1210` `restore` 注释写明同步阻塞、不设期限、不提供取消、不承诺部分结果；`design.md:205、292、349` 一致。`minimal.rs:1495-1498` 按 `in_memory()` 运行且不调用 `takeover`；`f05_s16` 断言 `config == NotRequested` 与事实可读；新增 `probe_history_only_restore_is_in_memory_and_does_not_persist`（`probes.rs:232`）断言后续写入不持久化、配置修改不写回存储。 |

## 阻断项

无。

## 建议项

1. R19 措辞：`design.md:246、361` 写“读取路径不持有写入与所有权”，但 `Reader` 持有 `Arc<dyn SessionRecordStorage>`（含 `append`、`flush`）、`Arc<dyn SessionLifecycleStorage>`（含 `create`、`write_meta`、`write_config`）、`Arc<dyn SessionProjectionStorage>`（含 `write_projection`）；“不持有写入”在方法层面不成立，只在领域能力 trait 层面成立。`design.md:315、361` 写“句柄与关闭路径持有元数据、记录、投影与所有权”，而 `CloseOps`（`minimal.rs:1073-1078`）只持有记录与所有权，不含元数据与投影。建议改为“读取路径持有元数据、记录、投影、修复四个领域 trait，不含所有权 trait”，并写明 `CloseOps` 只持记录与所有权；若要真正按读写分离，可在 DQ14 推翻条件已提到的方向上拆分读写 trait（当前 `Reader` 即是只读调用方）。不阻断，因为上一轮 B3 的修复方案本身以持有领域原子 trait 为准。
2. R8：`FactKind::ProjectionChanged`（`contract.rs:431`）仍只有定义与 `minimal.rs:55、69` 的标签往返，没有写入路径与用例；`design.md:329` 称其为“投影变化事实”，`design.md:431` 已登记为未解决限制。建议删除该变体，或说明由谁在何时写入并补用例。
3. R22：两张图的名称与正文仍有不一致（`design.md:431` 已登记）：设计总图的 `RestoreScope` 参数、系统总体图 `CloseHandle::wait` 的返回形状、`resume_work` 归属。建议同步更新图源与导出图。
4. R15/R22：完成类词 `CloseOutcome::Succeeded`、`ScopeOutcome::Completed`、`PointState::Complete`、`WorkTerminal::Completed` 仍并存；“不可用”仍有 `WriteError::HandleClosed`/`HandleInvalidated`、`HandleError::Closed`/`Invalidated`、`SessionError::Unavailable` 三套；`WriteId` 与 `Position` 同为 `u64` 别名；`RepairResult` 与 `RepairOutcome` 同形双类型（`design.md:431` 已登记）。建议后续统一或在契约注释写明对应关系。
5. R17/R9：`SessionStore::reader` 对从未创建的标识的行为、`SessionHandle::completion` 对未知写入编号返回 `SessionError::Unavailable`（与 `SessionError::Unavailable` 注释“当前句柄或运行实例已不可用于该操作”不符）仍未写入契约注释（`design.md:431` 已登记）。建议写明或改类别。
6. R17/R20：`InterruptRule::HandleSeparately`（`contract.rs:170-180`）下结果只带写入编号与处置类别、不带回输入文本，契约注释未写明“调用方需自行保留原文才能在会话外处置”（`design.md:128` 的风险项有写）。建议把该义务写进 `InterruptRule` 注释或结果类型。
7. R18：`flush` 的契约注释（`contract.rs:1006`）只写“不设期限”，未写“不提供取消、不承诺中止在途存储调用、不承诺返回部分结果”；`create`、`select`、`load_runtime`、`branch`、`revert`、`SessionReader::repair` 的方法注释也没有期限说明，只有 `design.md:349` 的统一声明。建议把这些约定补进对应方法注释，使只看契约的调用方也能看到。
8. R9：领域模型表（`design.md:268-283`）已补 `WorkHandle` 与 `ResponseDraft`，仍未列 `WriterToken`、`RequestKey`、`SessionMeta` 等边界类型。建议补行，或明确该表只列主要对象、边界类型见“公开类型”一节。
9. R2/R23：`design.md:17-20` 为使用方代码标注的判定场景与实际代码不完全对应：`runtime_component_usage` 标注覆盖 F03-S5（投影重建）与 F09-S2（关闭拒绝新输入并报告在途工作），但代码既未应用投影变化也未调用 `close`；`observer_usage` 标注 F06-S3（两个写者先后写入），但只在一次写入后读取；`app_caller_usage` 标注 F07-S5（继承报告列出三类），但只读取了配置一类。建议按代码实际执行的操作调整标注，或在对应使用方代码里补上该操作。
10. R22：`design.md:114`（DQ4 后果）写“刷写失败只报告为 `flushed: PointState::Failed`，不进入 `WriteError`”，而 `design.md:321` 写“只报告为完成点 `flushed: PointState::Failed` 或关闭结果失败”；DQ12 后果也写了关闭等待刷写失败报告为 `CloseOutcome::Failed`。建议 DQ4 处与 321 行统一。

## 可执行证据

- 哈希核对：`shasum -a 256 docs/topics/AGENT-002-SESSION-REQUIREMENTS/design.md` 输出 `3a47cad3740c874b32023b0d4d45806b95df473326cee6c941f692921a4cbf31`，与任务给出的冻结哈希一致；`research-workflow check --topic AGENT-002-SESSION-REQUIREMENTS` 返回 `result: ok`、`diagnostics: []`，state 中 `design.md` revision 2 的 sha256 与之一致。
- 命令：`cargo test -p agent002-session-contract --locked`（只读运行，未修改任何文件）。
- 结果：`src/lib.rs` 0 通过；`tests/caller_roles.rs` 4 通过；`tests/probes.rs` 14 通过；`tests/use_cases.rs` 79 通过；0 失败。与 `design.md:389-390`、`README.md`“场景用例 79 个、探针用例 14 个、使用方代码 4 段已全部通过”一致。
- 命令：`cargo fmt --all -- --check` 输出 `FMT_OK`；`cargo clippy -p agent002-session-contract --all-targets --locked -- -D warnings` 通过。与 `design.md:390` 一致。
- `grep -n "dyn Session" contract-verification/AGENT-002-session/src/*.rs tests/*.rs`：组合 trait 只出现在 `contract.rs:946`（注释）、`contract.rs:1191`（`new_with_storage`）、`minimal.rs:158`（`split`）、`242`（`new`）、`1668`（`new_store`）；其余均为五个原子能力 trait 的 `Arc<dyn ...>` 字段或参数。用于核对 B3 与建议 1。
- `grep -n "WriteFailed" src/*.rs tests/*.rs`：契约注释 `contract.rs:85-86` 已排除刷写失败；产生路径 `minimal.rs:417、434、526、527`（追加）与 `1116`（关闭等待刷写失败转 `CloseOutcome::Failed`）；用例断言 `use_cases.rs:127、553、699`。无刷写失败产生 `WriteError::WriteFailed` 的路径；用于核对 B4。
- `grep -n "HistoryOnly" src/contract.rs src/minimal.rs tests/*.rs`：`contract.rs:617、633`、`minimal.rs:1495`；`use_cases.rs:942`（`f05_s16`）、`probes.rs:232`（新增探针）；用于核对 B6。
- `grep -n "ProjectionChanged" src/*.rs tests/*.rs`：只有 `contract.rs:431` 定义与 `minimal.rs:55、69、84` 的标签处理，无写入路径与用例；用于核对建议 2。
- 变异检查未复现：`README.md` 登记的 `./contract-verification/AGENT-002-session/mutation-check.sh` 会临时改写 `src/minimal.rs`，本轮任务要求只读验证、不修改源码，因此未运行。`grep -c "^run_mutation " mutation-check.sh` 为 14，与 `design.md:391`“含 14 项”一致；`design.md:391` 与 `README.md`“全部被用例发现”的结果本审查未复现，不记为已核实，也不记为不一致。
- 契约评审抽查：`contract-review.md` 第一轮阻断 11 项/建议 8 项、第二轮 4/7、第三轮 0/5、第四轮 0/5，与 `design.md:395` 的摘要一致。

阻断项总数：0
建议项总数：10
