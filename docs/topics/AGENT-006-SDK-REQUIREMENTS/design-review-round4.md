# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第四轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`（代码、`tests/`、`mutation-check.sh`、`README.md`）、`contract-review.md`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。前三轮记录见 `design-review.md`、`design-review-round2.md`、`design-review-round3.md`。

## 结论

**不通过。**

第三轮 B14 已闭环；B13 在代码中**没有任何对应修改**，`design.md` 的覆盖清单与“审查与修改记录”却声称已补齐，形成新的虚报（见 B15、B16）。建议项 S16、S17、S18 已处理，S19、S20 维持。新增文件方面未发现其他阻断项。变异检查脚本再次被自动模式分类器拦截，记为“未复现”。

## 阻断项

### B15（原 B13 未闭环）观察与记录方、审批与回答方使用方代码中第三轮指出的场景仍无本角色的观察与断言

- 违反标准：R2（每个角色都有使用方代码，覆盖它的全部判定场景；只写角色要做的事和要看到的结果）；WORKFLOW 审查节第 3 项“范围虚报”。
- 引用原文：
  - `tests/caller_roles.rs:1282-1287`（`observer_reads_events_and_history` 的 F02-S8 段）与第三轮逐字相同，仍只取 `outcome_seq`，没有任何断言：
    ```rust
    // F02-S8
    let outcome_seq = evs
        .iter()
        .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
        .unwrap()
        .seq;
    ```
    `outcome_seq` 仍只用于紧随其后的 F04-S4 断言（`1289-1301`）。`requirements.md:59` 把 F02-S8 的可观察结果分配给观察与记录方（“观察与记录方读取持久记录或事件流，按会话与输入关联看到两次输入的接受与完成结果；另有一次输入被拒绝时，记录中该输入没有结果”）。
  - 观察与记录方的两个函数（`caller_roles.rs:1264-1374`、`1376-1499`）中仍然没有 F10-S3 与 N01-S4 的任何标注或断言。全文检索 `// F10-S3` 仅出现在 `1065`（应用调用方）与 `1675`（扩展提供方），`// N01-S4` 仅出现在 `1127`（应用调用方）。`requirements.md:235` 写明“**观察与记录方**看到生效集合未包含该扩展的改动”，`requirements.md:253` 写明“**观察与记录方**分别读取事件与持久记录，看到相同的输入关联与结果”。应用调用方 `1127-1139` 的 N01-S4 段只订阅事件、只断言输入关联，不含持久记录读取，也不在原角色生成变更前做两形态比较。
  - `tests/caller_roles.rs:1552-1569`（`approver_answers_requests` 的 F05-S5 段）与第三轮逐字相同：只 `emit_resolved` 一个 `Resolution::Auto` 并断言事件可见，没有断言审批与回答方“没有收到请求”（`requirements.md:125`），也没有断言对未送达请求回复得到 `Ignored`。同函数 F05-S4 段（`1611-1619`）已有同型断言可参照。
  - 文件时间与内容：`tests/caller_roles.rs` 修改时间为 12 月 21 日 03:15，早于第三轮审查记录（03:37），sha256 `caa4824e89c24b64ea0988eff08049c886ad0ef115cdc6d3b5cea94e1f497190`；上述三段与第三轮引用逐字一致，说明第三轮后没有修改该文件。
- 为何阻断：R2 要求每个角色的使用方代码自己覆盖它的判定场景；用应用调用方或扩展提供方函数代替，是第二轮 B10 和第三轮 B13 已经否决的处理方式。第三轮“必须如何改”所列各点（F02-S8 断言、观察与记录方自己的 F10-S3 与 N01-S4 段、F05-S5 的缺省断言、`outcome_seq` 归属）没有一条落实。
- 必须如何改：按第三轮 B13 原文逐项落实，修改后重新运行用例并核对分段覆盖。

### B16 `design.md` 的覆盖清单与第三轮回应记录声称已修改，与代码事实相反

- 违反标准：WORKFLOW 审查节第 2 项“证据与结论矛盾”、第 3 项“范围虚报”；R14（独立审查阻断项全部闭环或由用户明确接受风险）。
- 引用原文：
  - `design.md:21`：“`observer_reads_events_and_history` 覆盖观察与记录方场景 F04-S1—S6、F02-S8、F10-S3、N01-S4；……`approver_answers_requests` 覆盖审批与回答方场景 F05-S1—S7、F08-S5；……每段都有可观察结果断言。” 代码中该函数没有 F10-S3、N01-S4 段，F02-S8 段无断言；审批与回答方 F05-S5 段没有“没有收到请求”的断言。
  - `design.md:831`（第三轮回应）：“B13：`observer_reads_events_and_history` 的 F02-S8 段补断言，并补 F10-S3 与 N01-S4（两种形态下事件与记录关联一致），覆盖清单同步更新；`approver_answers_requests` 的 F05-S5 补断言（无 `InteractionRequested` 事件、回复返回 `Ignored`）。” 这些修改在 `tests/caller_roles.rs` 中均不存在。
  - `design.md:833`：“S17 `contract-review.md` 补记 B12 后的契约验证改动”——属实（`contract-review.md:17`）；但同一回应块的 B13 条目不属实。
- 为何阻断：阻断项回应记录是用户确认设计与风险时依据的冻结材料之一（WORKFLOW 用例与审查节第 8 项、R14）。记录声称已完成而代码未改，使“阻断项已闭环”的陈述不成立，属于证据与结论矛盾。
- 必须如何改：在 B15 真正修改代码并实跑后用实际结果改写 `design.md:21` 与 `design.md:831`；在第四轮修正完成前不得声称 B13 已闭环。

## 建议项

- S21（原 S19 维持）`design.md:3`、`:726`、`:814` 仍称“记录见 `contract-review.md`/`contract-review.md`”，该文件只有轮次汇总表，没有逐轮审查原文；作者已在 `design.md:829` 说明无原文可附。建议把措辞改为“作者汇总结论”。
- S22（原 S20 维持）`tests/use_cases_n.rs:74` `n01_s3_error_layers_consistent_and_lost_fields_marked` 仍无可读注释注明断言由类型/结构保证；作者在 `design.md:824` 已说明，建议在用例注释中同步注明。
- S23（原 S16 部分处理）`design-overview.excalidraw.md:72`（`tx000049`）现为“起始为 Ready 或 Failed；Failed 关闭保持 Failed”，不再误称 Ready 为终态，但仍未标出 `Closed` 是终态。建议写成“打开后为 Ready 或 Failed；Failed 与 Closed 为终态；Failed 关闭保持 Failed”，与 `design.md:539` 一致。

## 第三轮阻断项与建议项逐项核对

- B13：**未闭环**，见 B15；其回应记录不实，见 B16。
- B14：**已闭环**。`README.md:41` 现为“场景用例 81 个、探针用例 14 个、调用方代码 2 个文件（`caller_e2e.rs` 与 `caller_roles.rs`）已全部通过”；实跑场景用例 40+31+10=81、探针 14、`caller_e2e` 1、`caller_roles` 5，与 `README.md:18`、`design.md:714` 一致。
- S16：部分处理，见 S23。
- S17：已处理。`contract-review.md:17` 末句已补记 `replace_session` 的 `EntryStatus::Deprecated{usable:false}` 校验、`f09_c8` 与变异“废弃的 replace 入口仍可用”，与 `design.md:710-714` 一致。
- S18：已处理。`design.md:816` 现为“当时 36 项全部有效（B12 修复后现为 37 项）”，与 `mutation-check.sh` 37 条 `run_mutation` 及 `design.md:710`、`:722` 一致。
- S19：未处理，维持为 S21。
- S20：未处理，维持为 S22。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致；本轮未改动。
- R2（不通过，见 B15）：四类角色都有使用方代码，`app_caller_uses_sdk` 覆盖 69 个判定场景；观察与记录方的 F02-S8 无断言、无 F10-S3 与 N01-S4 段；审批与回答方的 F05-S5 无缺省断言。
- R3（通过）：设计要求表对 F01—F10、N01—N03、C01—C05 与六条不变量均有对应行（`design.md:160-179`），无悬空要求；机制未写成要求。
- R4（通过）：13 个 DQ 均有候选与最简基线（未改动）。
- R5（通过）：13 个 DQ 均有逐来源采用/调整/拒绝与判据类型（未改动）。
- R6（通过）：硬约束淘汰、使用方代码比较、假设 A1—A13 登记均保持（未改动）。
- R7（通过）：各决策有选择、拒绝理由、后果与风险、推翻条件、实现记录（未改动）。
- R8（通过）：公开类型均有使用者或为调用方公开输入；枚举变体可达（未改动）。
- R9（通过）：状态、错误、流程、类型一致（未改动）。
- R10（通过）：对外操作表、返回值/错误/枚举变体产生路径、公开类型构造/读取方、调用方义务完整（未改动）。
- R11（通过）：总图与正文一致，`ClientState` 措辞改善（见 S23）。
- R12（部分通过；变异未复现）：81 个场景用例、14 个探针、1 个 `caller_e2e`、5 个 `caller_roles` 测试函数全部通过；`README.md` 计数与实跑一致；`design.md` 使用方代码与 `tests/caller_e2e.rs` 一致（未改动）；辅助函数未替调用方履行义务；`mutation-check.sh` 37 条变异锚点全部唯一匹配，含两条废弃入口变异，`minimal.rs` sha256 `1c2e992bca66b3de298aa42aa1b27f702e4ed1ae561f391a79589eb3adb274c9` 与第三轮记录一致；变异是否可编译、是否被用例发现未复跑。
- R13（通过）：非目标、未解决限制、外部依赖、后续待办明确（未改动）。
- R14（不通过）：阻断项 B15、B16 未闭环。

## 可执行证据

运行前 `pgrep -fl "cargo|rustc"` 排除路径含 `.cargo` 的无关进程后无匹配，没有并发 `cargo`/`rustc`。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：
   - 结果：lib 0、`caller_e2e` 1、`caller_roles` 5、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 10，全部通过，0 失败。
   - 场景用例 40+31+10 = 81，与 `design.md:714`、`README.md:18`、`README.md:41` 一致。
   - 探针 14 个；`caller_roles` 5 个测试函数；`caller_e2e` 1 个测试函数，与 `design.md:714` 一致。
2. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：**未复现**。运行被自动模式分类器拦截（脚本会临时改写 `src/minimal.rs`），未执行，不能写成已核实。只读核对：脚本含 37 条 `run_mutation`；用 python 解析每条旧文本，在 `src/minimal.rs` 中匹配次数均为 1；含“废弃的 replace 入口仍可用”“已拒绝的废弃入口仍可用”两条废弃入口变异；`design.md:710`、`:722` 与 `README.md:41` 记 37 项，与脚本条数一致。变异可编译与被发现未核实。
3. 覆盖核对：解析 `tests/caller_roles.rs` 的全部场景标注（`// F..` 或 `// N..`），逐段扫描断言：
   - 观察与记录方 `observer_reads_events_and_history`：F04-S1（1272）、F04-S4（1289）、F04-S6（1303）、F04-S3（1331）、F04-S5（1354）、F04-S2（1360）有断言；F02-S8（1282）无断言。函数内无 F10-S3、N01-S4。
   - 观察与记录方 `observer_sees_close_and_failure_outcomes`：无 F10-S3、N01-S4。
   - 审批与回答方 `approver_answers_requests`：F05-S1、S2、S3、S5（仅事件可见，无缺省断言）、S6、S7、F05-S4（有 `!InteractionRequested` 与 `Ignored`）、F08-S5 均有断言；F05-S5 不含“没有收到请求”的断言。
   - `grep -n "// F05-S5\|// F02-S8\|// F10-S3\|// N01-S4"`：F02-S8 在 187（应用调用方）与 1282（观察与记录方）；F05-S5 在 547（应用调用方）与 1552（审批与回答方）；F10-S3 在 1065（应用调用方）与 1675（扩展提供方）；N01-S4 仅在 1127（应用调用方）。
4. `design.md` 与代码一致性：`design.md:831` 称已补 F02-S8 断言、F10-S3/N01-S4 段、F05-S5 断言，均与 `tests/caller_roles.rs` 实际内容不符（见 B16）。
5. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 一致。
6. `minimal.rs` sha256 为 `1c2e992bca66b3de298aa42aa1b27f702e4ed1ae561f391a79589eb3adb274c9`，与第三轮记录一致；`contract-review.md:17` 已含 B12 后的补记。

阻断项总数：2（B15、B16；B15 为原 B13 未闭环，B16 为新增）
建议项总数：3（S21—S23；S21、S22 为原 S19、S20 的延续，S23 为原 S16 的部分处理）
