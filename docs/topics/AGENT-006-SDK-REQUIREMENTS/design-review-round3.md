# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第三轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`（代码、`tests/`、`mutation-check.sh`、`README.md`）、`contract-review.md`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。前两轮记录见 `design-review.md`、`design-review-round2.md`。

## 结论

**不通过。**

第二轮阻断 B11、B12 已闭环；B10 只部分闭环，观察与记录方、审批与回答方的使用方代码仍有标注场景没有本角色的观察与断言（见 B13）。新增 1 项阻断：`README.md` 记录的场景用例数与实跑、同文件表格和设计正文不一致（B14）。变异检查脚本因自动模式限制未能重新运行，记为“未复现”，其中变异可编译与被发现未核实。

## 阻断项

### B13（原 B10 未闭环）观察与记录方、审批与回答方使用方代码仍有场景没有本角色的观察与断言，覆盖声明与代码不符

- 违反标准：R2（每个角色都有使用方代码，覆盖它的全部判定场景；只写角色要做的事和要看到的结果）；WORKFLOW 审查节第 3 项“范围虚报”。
- 引用原文：
  - `design.md:21`：“按四类角色分函数编写，每段注释标注判定场景编号，每段都有可观察结果断言。`app_caller_uses_sdk` 覆盖全部 69 个判定场景（F01—F10、N01—N03）；`observer_reads_events_and_history` 覆盖观察与记录方场景 F04-S1—S6、F02-S8；……`approver_answers_requests` 覆盖审批与回答方场景 F05-S1—S7、F08-S5；……未列入后三角色的场景由应用调用方的对应段覆盖，场景用例另有独立断言。”
  - `tests/caller_roles.rs:1282-1287`（`observer_reads_events_and_history` 的 F02-S8 段）：
    ```rust
    // F02-S8
    let outcome_seq = evs
        .iter()
        .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
        .unwrap()
        .seq;
    ```
    该段没有任何针对 F02-S8 的断言（两次输入的关联、被拒绝输入无记录均未检查），取出的 `outcome_seq` 只用于紧随其后的 F04-S4 断言（1289-1301）。而 `design.md:21` 明确把 F02-S8 列入 `observer_reads_events_and_history` 的覆盖范围，并称“每段都有可观察结果断言”。
  - `requirements.md:13` 角色表把观察与记录方的适用需求列为 F02、F04、F06、F08、F10、N01、N03。其中 F10-S3（`requirements.md:235`）“**观察与记录方**看到生效集合未包含该扩展的改动”、N01-S4（`requirements.md:253`）“**观察与记录方**分别读取事件与持久记录，看到相同的输入关联与结果”明确把可观察结果分配给观察与记录方；F10-S2（`requirements.md:234`）为“扩展提供方**或**观察与记录方从生效集合看到变化”。观察与记录方的两个函数（`caller_roles.rs:1264-1374`、`1376-1497`）都没有 F10-S2、F10-S3、N01-S4 段；F10-S2/S3 只出现在扩展提供方函数（`1662-1691`）与应用调用方段（`1051-1078`），N01-S4 只出现在应用调用方段（`1127-1138`），且该段只订阅事件、只断言输入关联，没有读取持久记录，也没有断言结果。`design.md:21` 用“未列入后三角色的场景由应用调用方的对应段覆盖”代替，而第二轮 B10 已明确“R2 要求的是每个角色的使用方代码覆盖它的判定场景，不能用另一角色的函数代替”。
  - `tests/caller_roles.rs:1552-1569`（`approver_answers_requests` 的 F05-S5）：只发一个 `Resolution::Auto{basis: AutoBasis::Policy}` 并断言事件可见。这验证的是观察与记录方的可观察结果（“看到该决定及依据类别”），没有断言审批与回答方“没有收到请求”（`requirements.md:125`）。同一函数的 F05-S4 段（`1599-1619`）已经示范了同一写法的缺省断言（`all(|e| !matches!(e.kind, EventKind::InteractionRequested { .. }))`）。第二轮 B10 对该段的原文是“只 `emit_resolved` 一个 `Resolution::Auto`，不断言审批与回答方没有收到请求”，这一点仍未补上。
- 为何阻断：R2 要求每个角色的使用方代码覆盖它的判定场景；`design.md:21` 的覆盖声明与“每段都有可观察结果断言”同代码事实不符。F02-S8 段是第二轮 B10 所列“标注场景没有观察或断言”的同型残留；F10-S3、N01-S4 是指定给观察与记录方的可观察结果，却只由其他角色函数代替；F05-S5 的审批与回答方可观察结果（没有收到请求）仍未被断言。用另一角色的函数覆盖，是第二轮 B10 已否决的处理方式。
- 必须如何改：在观察与记录方函数里为 F02-S8、F10-S2（如需）、F10-S3、N01-S4 写出该角色的观察与断言（F02-S8 检查两次输入的关联及被拒输入无记录；F10-S3 检查被拒扩展后 `effective_tools()` 不含其改动；N01-S4 在两种形态下分别读事件与 `history()` 并断言输入关联与结果）；把 `outcome_seq` 的计算移到 F04-S4 注释下或注明是 F04-S4 的前置读取；在审批与回答方函数的 F05-S5 段补上“没有 `InteractionRequested` 事件”的断言（可参照 F05-S4 段）；同步修正 `design.md:21` 的覆盖清单，使其与各函数标注和断言逐项一致。

### B14 `README.md` 当前状态记录的场景用例数与实跑、同文件表格和设计正文不一致

- 违反标准：WORKFLOW 审查节“产物引用了可执行证据（用例结果、变异检查结果）时，审查者按产物登记的命令重新运行并比对。结果与记录不一致是阻断项”；R12（用例全部通过、结果已记录）。
- 引用原文：
  - `README.md:41`（“当前状态”）：“场景用例 80 个、探针用例 14 个、调用方代码 2 个文件（`caller_e2e.rs` 与 `caller_roles.rs`）已全部通过；变异检查 37 项全部为有效变异且被用例发现。”
  - `README.md:18`（“组成”表）：“场景用例 81 个（69 个判定场景加 12 个补充约束用例）”。
  - `design.md:714`：“场景用例 81 个：69 个判定场景各至少一个，另 12 个补充约束用例（……`f09_c8` 废弃且不可用的 replace 入口被拒绝……）”。
- 实跑：`cargo test -p agent006-sdk-contract --locked` 共 81 个场景用例（`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 10），全部通过。第 81 个是 B12 新增的 `f09_c8_deprecated_rejected_replace_entry_not_usable`。
- 为何阻断：这是冻结产物内的可执行证据记录，重新运行后与记录不一致；同文件表格和设计正文已经更新为 81，只有“当前状态”仍停留在加入 `f09_c8` 之前的 80。
- 必须如何改：把 `README.md:41` 的“场景用例 80 个”改为 81 个（或去掉计数改为引用实际运行结果），与 `README.md:18` 和 `design.md:714` 保持一致。

## 建议项

- S16 `design-overview.excalidraw.md:71`（tx000049）改为“Ready 或 Failed（终态；Failed 关闭保持 Failed）”。相比第二轮的“均为终态”有改善，但“Ready 或 Failed（终态……”仍可读成 Ready 是终态，且括号内没有提到 Closed。建议写成“打开后为 Ready 或 Failed；Failed 与 Closed 为终态；Failed 关闭保持 Failed”，与正文 `design.md:539` 一致。
- S17 `contract-review.md:17` 列出的第七轮后契约验证修改没有包括第二轮 B12 之后的改动（`minimal.rs::replace_session` 增加 `EntryStatus::Deprecated{usable:false}` 拒绝、`f09_c8` 用例、对应变异）。建议补一句说明，保持与 `design.md:710-714` 的验证清单同步。
- S18 `design.md:816`（第一轮回应记录）写“现 36 项全部有效”，与当前 `design.md:710`、`:722` 与 `mutation-check.sh` 的 37 项不一致。作为历史记录可以保留，但建议注明“当时 36 项，第二轮 B12 后增至 37 项”。
- S19 第二轮 S12 维持：`design.md:3`、`:726` 仍称“记录见 `contract-review.md`”，该文件只有轮次汇总表，没有逐轮审查原文；作者在 `design.md:829` 已说明无原文可附。建议把措辞改为“作者汇总结论”，或补充每轮原文。
- S20 第二轮 S14 维持：`n01_s3` 仍是对错误对象字段的直接断言，未经过第二个入口；作者已在 `design.md:824` 如实说明。建议在用例注释里同样注明由结构保证，避免读者按“两个入口”理解。

## 第二轮阻断项逐项核对

- B10（未闭环，见 B13）：
  - 已补上的部分：`observer_reads_events_and_history` 的 F04-S4 现在断言 `!outcome_event.durable`（`caller_roles.rs:1289-1301`）；F04-S6 断言 `Duplicate`、`Late{input}`、`Gap{missed}` 三种信号（`1303-1329`）；`observer_sees_close_and_failure_outcomes` 补了 F06-S5 两个订阅的对比（`1392-1411`）、F08-S1 结果内失败事件（`1427-1430`）、F08-S2 `Unknown`（`1436-1439`）、F08-S5 取消结局（`1451-1457`）；F08-S6 触发回调失败并断言 `Failed{reason}` 与工作结果仍可读（`1459-1473`）；F08-S7 断言 `original_lost` 与 `detail`（`1475-1480`）；N03-S1/S3 断言关闭后不新增事件、在途输入为 `Unknown`（`1482-1495`）；F10-S2/S3 移到扩展提供方函数后有断言（`1662-1691`）；审批与回答方函数补了 F05-S4 无 `InteractionRequested` 断言与 `Ignored`（`1599-1619`）、F08-S5（`1620-1625`）。
  - 仍未闭环：见 B13 三处。
- B11（已闭环）：总图 `tx000018` 的 Client 能力现含 `create_session`，并在图中新增说明 `QWdvFwbU`“create_session：Client::create_session → RuntimePort::open_session → Session{id}”，与 `design.md:547` 关键流程 2 一致。逐项核对图中方法：Client 17 个（`open_with/state/failure/effective_config/version/capabilities/extensions/effective_tools/trust_boundary/diagnostics/test_support/entry_status/cancel_scope/create_session/resume_session/close/respond`）与 `design.md:516` 一致；Session 10 个与 `design.md:518` 一致；Subscription 2 个一致；RuntimePort 19 个（info/start/effective_config/extensions/effective_tools/trust_boundary/diagnostics/test_support/entry_status/cancel_scope/set_sink/open_session/resume_session/replace_session/submit/interrupt/respond/history/shutdown）与 `contract.rs:863-890` 一致。剩余措辞问题见 S16。
- B12（已闭环）：`minimal.rs:784-795` 的 `replace_session` 现在先检查 `core.runtime.entry_status(&ENTRY_REPLACE)`，`Deprecated{usable: false}` 时返回 `ErrorKind::Unsupported` 并带替代说明；`use_cases_f06_f10.rs:700-714` 的 `f09_c8_deprecated_rejected_replace_entry_not_usable` 断言错误类别、替代入口名与 `SessionState::Ready`；`mutation-check.sh:199-209` 有“废弃的 replace 入口仍可用”变异，且锚点在 `minimal.rs` 中唯一匹配；`contract.rs:769` 的 `EntryStatus` 注释与 `design.md:663`、`:714`、`:722`、`:824`、`:828` 的表述一致，不再有“统一由 `Session::replace` 校验”与代码相反的说法。变异本身是否被用例发现未能复跑（见“可执行证据”第 3 条）。

## 第二轮建议项逐项核对

- S9：部分处理。`tx000049` 已改为“Ready 或 Failed（终态；Failed 关闭保持 Failed）”，但措辞仍可读成 Ready 是终态，保留为 S16。
- S10：大部分处理。`design.md:21` 的清单已与函数标注对齐，F06-S5 已在函数体中补断言；但被列入的 F02-S8 仍无断言，F10-S2/S3、N01-S4 不在观察与记录方函数中（见 B13）。
- S11：已处理。`design.md:714` 写明“`tests/caller_e2e.rs`（1 个测试函数）与 `tests/caller_roles.rs`（5 个测试函数）”，实跑分别为 1 与 5，属实。
- S12：未改。作者在 `design.md:829` 说明 `contract-review.md` 仅保留轮次汇总、无逐轮原文可附；作为建议项保留为 S19。
- S13：已处理。`design.md:540` 增加“入口关闭时其他会话也置为 `Closed`”，与 `minimal.rs:229-247` 的 `close_client` 一致。
- S14：维持说明。`design.md:824` 保留“不声称经过不同入口”的说明，保留为 S20。
- S15：已处理。`design.md:805`、`:809` 使用 `probe_double_respond_second_is_ignored`、`probe_wait_after_terminated_session_returns_settled_outcome_not_error`，均为 `tests/probes.rs` 中的函数全名。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 的“需求基线”冻结记录一致；设计只引用 F/N/C 编号，未改需求内容。
- R2（不通过，见 B13）：四类角色都有使用方代码；`app_caller_uses_sdk` 的 69 个场景标注逐段扫描都有断言；观察与记录方、审批与回答方仍有场景未按本角色观察与断言，覆盖声明与代码不符。
- R3（通过）：F01—F10、N01—N03、C01—C05 与六条不变量在 `design.md:160-179` 都有对应设计要求行，无悬空要求；机制没有写成要求。
- R4（通过）：13 个 DQ 均列出两个以上实质不同候选并含最简基线。
- R5（通过）：13 个 DQ 都有逐来源的采用/调整/拒绝与判据类型；来源无对应处已写明（第二轮核对后未改动）。
- R6（通过）：硬约束先淘汰有体现；易用与不易误用按使用方代码比较并标依据类型；假设 A1—A13 已登记；无以“来源这样做”为唯一理由。
- R7（通过）：每个决策有选择、拒绝理由、后果与风险、推翻条件、实现记录。
- R8（通过）：公开类型均有使用者或为调用方构造的公开输入；trait 有使用方；枚举变体可达（`ENTRY_REPLACE` 现在由 `f09_c8` 使用）；无未来预留类型。
- R9（通过）：B12 的两处不一致已修复；`EntryStatus` 规则与 `interrupt`、`replace` 两条路径一致；状态、错误、流程、类型相互一致。
- R10（通过）：对外操作表覆盖 Client 17 个、Session 10 个、Subscription 2 个操作；返回值、错误与枚举变体逐项有产生路径与处置；公开类型逐项列构造/读取/持久化；调用方义务 5 条均有“为何不能由结构保证”。
- R11（通过）：总图有消费者、对外能力、关键流程、状态与终态、RuntimePort 19 个方法、取消流程，`create_session` 已补；ClientState 标注措辞问题见 S16。
- R12（不通过，见 B14；另变异未复现）：81 个场景用例（69 判定 + 12 补充约束）、14 个探针、1 个 `caller_e2e`、5 个 `caller_roles` 测试函数全部通过；`design.md` 使用方代码块与 `tests/caller_e2e.rs` 逐字一致（129 行）；辅助函数不替调用方履行义务；契约骨架与设计对外类型一致；`README.md` 当前状态计数与实跑不一致；37 项变异静态核对一致，但未能复跑。
- R13（通过）：非目标、未解决限制、外部依赖（无外部 crate）、后续待办明确；后续待办写明来源与重新纳入条件；`crates/README.md` 外部依赖登记不触发。
- R14（不通过）：高风险决策有推翻条件与可被推翻断言表，但阻断项 B13 尚未闭环，需修正后复评。

## 可执行证据

运行前 `pgrep -fl "cargo|rustc"` 只匹配到路径含 `.cargo` 的无关进程 `npm exec mcp-excalidraw-server`，没有并发 `cargo`/`rustc`。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：
   - 结果：lib 0、`caller_e2e` 1、`caller_roles` 5、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 10，全部通过，0 失败。
   - 场景用例 40+31+10 = 81 个，与 `design.md:714`、`README.md:18` 一致，与 `README.md:41` 的“80 个”不一致（见 B14）。
   - 场景编号：`use_cases_*.rs` 的测试名覆盖 F01-S1—F10-S3（59 个）、N01-S1—N03-S3（10 个）共 69 个判定场景，无缺失；补充约束用例 12 个为 `f01_c7`、`f02_c6`、`f02_c8`、`f03_default_policy`、`f04_c1`—`f04_c5`、`f05_reply_cancel`、`f06_s1_interrupt_rejected_is_reported_as_rejected`、`f09_c8`。
   - 探针 14 个，函数名与 `design.md:718` 列出的 14 项一一对应。
   - 用例不引用 `minimal` 模块（`grep -rn "minimal" tests/` 无结果）。
2. 使用方代码与设计一致：`design.md`“使用方代码”一节的 rust 代码块与 `tests/caller_e2e.rs` 去首尾空白后逐字相等（129 行）。
3. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：**未复现**。运行被自动模式分类器拦截（脚本会临时改写 `src/minimal.rs`），未执行，不能写成已核实。只读核对了脚本与 `minimal.rs`：脚本含 37 条 `run_mutation`；每条变异的旧文本在 `src/minimal.rs` 中的匹配次数均为 1；包含“废弃的 replace 入口仍可用”“已拒绝的废弃入口仍可用”两条废弃入口变异。`design.md:710`、`:722` 与 `README.md:41` 都记 37 项，与脚本条数一致；但变异能否编译、是否都被用例发现，本轮未核实。审查前 `src/minimal.rs` sha256 为 `1c2e992bca66b3de298aa42aa1b27f702e4ed1ae561f391a79589eb3adb274c9`（因 B12 增加了 `replace_session` 的入口状态检查，与第二轮的 `08b55561…` 不同）。
4. 覆盖声明核对：解析 `tests/caller_roles.rs` 全部场景标注，按标注分段扫描断言。唯一没有断言的分段是 `1282` 起的 `// F02-S8`（只取 `outcome_seq`，供 `F04-S4` 使用），见 B13；其余各段（含合并标注的 `1413` F08-S1/S2/S5、`1482` N03-S1/S3、`1599` F05-S4、`1620` F08-S5）都有断言。
5. 角色适用场景核对：`requirements.md:13` 观察与记录方适用 F02、F04、F06、F08、F10、N01、N03；其中明确由观察与记录方看到结果的 F10-S3、N01-S4 在 `caller_roles.rs` 的观察与记录方两个函数中没有对应分段，F02-S8 分段无断言（见 B13）。
6. 总图核对：解析 `design-overview.excalidraw.md` 的全部 77 个文本元素，`create_session` 出现在 Client 能力（`tx000018`）与流程说明（`QWdvFwbU`）两处；Client、Session、Subscription、RuntimePort 的方法与 `design.md:516-520`、`contract.rs:863-890` 逐项一致；ClientState 终态措辞见 S16。
7. 契约与最简实现核对：`minimal.rs:784-795` 对 `ENTRY_REPLACE` 的 `Deprecated{usable:false}` 拒绝存在；`contract.rs:769` 文档与之一致；`f09_c8` 用例存在且通过。
8. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 的“需求基线”产物记录一致。

阻断项总数：2（B13、B14；其中 B13 为原 B10 未闭环，B14 为新增）
建议项总数：5（S16—S20；其中 S19、S20 为第二轮 S12、S14 的延续）
