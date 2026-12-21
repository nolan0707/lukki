# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第五轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`（代码、`tests/`、`mutation-check.sh`、`README.md`）、`contract-review.md`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。前四轮记录见 `design-review.md`、`design-review-round2.md`、`design-review-round3.md`、`design-review-round4.md`。

## 结论

**不通过。**

第四轮 B16 已闭环：`tests/caller_roles.rs` 本轮确有实际写入（修改时间 12 月 21 日 03:46，sha256 `e5f8730fe0950e8c1fdb040f111e5aff2bcce9b72b5c7953d0bce6ac616cc215`，晚于第四轮审查记录 03:44），`design.md:21` 的覆盖清单与代码标注一致。
B15 部分闭环：`observer_reads_events_and_history` 新增了 F10-S3 段（1377-1392）与 N01-S4 段（1394-1428），`approver_answers_requests` 的 F05-S5 段补上了“无 `auto` 请求事件、回复 `Ignored`”断言（1625-1632），测试全部通过。但第三轮 B13 明确要求的 F02-S8（两次输入关联、被拒输入无记录）在观察与记录方仍未覆盖，N01-S4 只断言输入关联、未断言结果，`outcome_seq` 仍归属 F02-S8 注释下，B15 未闭环（见 B17）。
建议项 S23 已处理，S22 已补注释，S21 维持；新增两条建议项。

## 阻断项

### B17（原 B15 部分闭环，仍未闭环）观察与记录方的 F02-S8、N01-S4 仍未覆盖需求写明的可观察结果

- 违反标准：R2（每个角色都有使用方代码，覆盖它的全部判定场景；只写角色要做的事和要看到的结果）。
- 引用原文与代码：
  - `requirements.md:59`：“F02-S8：给定会话完成两次输入；观察与记录方读取持久记录或事件流，按会话与输入关联看到两次输入的接受与完成结果；另有一次输入被拒绝时，记录中该输入没有结果。”
  - `tests/caller_roles.rs:1282-1289`（`observer_reads_events_and_history` 的 F02-S8 段）本轮新增的断言只覆盖一个输入的完成事件：
    ```rust
    // F02-S8
    let outcome_event = evs
        .iter()
        .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
        .expect("outcome event");
    assert_eq!(outcome_event.input.as_deref(), Some(sub.input_id.as_str()));
    assert_eq!(outcome_event.session, session.id());
    let outcome_seq = outcome_event.seq;
    ```
    整个观察与记录方两个函数（1265-1554）里只有一次 `session.submit`（1270），没有第二次输入的接受与完成结果，没有一次被拒绝的输入，也没有读取持久记录（`session.history()`）验证被拒输入无记录。第三轮 B13“必须如何改”原文要求“F02-S8 检查两次输入的关联及被拒输入无记录”，第四轮 B15 要求“按第三轮 B13 原文逐项落实”。对照应用调用方 `186-234` 的 F02-S8 段（两次提交、一次拒绝、读 `history()` 断言两条结果记录且不含被拒输入），观察与记录方段的覆盖明显不足。
  - `requirements.md:253`：“N01-S4：同一场景在两种形态下运行；观察与记录方分别读取事件与持久记录，看到相同的输入关联与结果；形态特有信号按 F04 显示。” `tests/caller_roles.rs:1394-1428` 的 N01-S4 段只断言了会话与输入关联：
    ```rust
    assert_eq!(ev.session, rec.session);
    assert_eq!(ev.input, rec.input);
    assert_eq!(ev.input.as_deref(), Some(sub_form.input_id.as_str()));
    ```
    没有断言事件的结果（`EventKind::Outcome { settled }`）与记录的结果（`RecordKind::Outcome { settled }`）相同，即“结果”这一半可观察结果未断言。第三轮 B13“必须如何改”原文要求“N01-S4 在两种形态下分别读事件与 `history()` 并断言输入关联与结果”。此外该段用 `StorageChoice::Durable` 与 `StorageChoice::Memory` 两种存储选项代替“两种形态”，与同文件 `use_cases_n.rs` 中形态替身的写法（两个 `StubRuntime`）不一致，建议改为两形态替身并在两形态下比较事件与记录的结果（见建议项 S27）。
  - `tests/caller_roles.rs:1289` 的 `outcome_seq` 仍写在 `// F02-S8` 注释块内、只供 1291-1302 的 F04-S4 使用，第三轮 B13 要求“把 `outcome_seq` 的计算移到 F04-S4 注释下或注明是 F04-S4 的前置读取”，第四轮 B15 将其列为未落实点，本轮仍未处理。
  - `design.md:835`（第四轮回应）称“已实际写入并在 `observer_reads_events_and_history` 补 F02-S8 断言、F10-S3、N01-S4，……测试通过”。写入与测试通过属实，但未说明 F02-S8 段只断言单个输入的完成事件关联、N01-S4 段未断言结果；据该回应不能判定 B15 已闭环。
- 为何阻断：R2 要求每个角色的使用方代码自己覆盖它的判定场景，判定场景写明的可观察结果分支都应有本角色的观察与断言。F02-S8 的“两次输入的接受与完成结果”和“被拒输入无记录”、N01-S4 的“相同的……结果”在观察与记录方均无断言；用应用调用方函数或场景用例代替不满足 R2（第二轮 B10、第三轮 B13 已否决该处理方式）。第三轮 B13 逐项列出的修改要求在第四轮、第五轮两轮后仍未全部落实。
- 必须如何改：在 `observer_reads_events_and_history` 的 F02-S8 段按需求补两次输入（接受 `Submitted` 与完成 `Outcome` 事件的会话/输入关联）与一次被拒输入（订阅事件流或读取 `history()` 断言无该输入的结果记录）；在 N01-S4 段对 `EventKind::Outcome` 的 `settled` 与 `RecordKind::Outcome` 的 `settled` 断言相等，并用两形态替身代替存储选项；把 `outcome_seq` 移到 F04-S4 注释下或注明为 F04-S4 的前置读取；修改后重新运行用例并在 `design.md` 的第四轮回应中按实际断言如实说明覆盖范围。

## 建议项

- S24 `tests/caller_roles.rs:1377-1392`（观察与记录方 F10-S3 段）的 `assert!(!client_rej.effective_tools().contains("deploy"))` 对默认 `StubRuntime`（`src/stubs.rs:65` 工具集为 `read`、`write`）是恒真断言，`deploy` 从未出现在桩的工具集中，被拒扩展名 "bad-ext" 与 `deploy` 也没有对应关系。`tests/use_cases_f06_f10.rs:795` 的注释“桩本身提供 deploy；被拒绝的扩展不应引入它”与同一用例 `:779` 实际 `with_tools(&["read"])` 矛盾。由于桩是脚本化提供方、`minimal.rs:181-183` 的 `effective_tools` 只转发端口，SDK 边界只能验证不伪造工具；建议至少让扩展名与断言工具对应，并修正注释。
- S25（原 S21 维持）`design.md:3`、`:726`、`:814` 仍写“记录见 `contract-review.md`”，该文件只有轮次汇总表，没有逐轮审查原文。建议改为“作者汇总结论”（作者已在 `design.md:829` 说明无原文可附）。
- S26 `design.md:835` 对 B15 的回应未写明各段实际覆盖的断言范围；建议在 B17 闭环后按实际断言逐段写清，避免把“有段有断言”读作“需求分支已覆盖”。
- S27 形态替身写法不一致：`tests/caller_roles.rs:1395` 的 N01-S4 段以 `StorageChoice::Durable` 与 `StorageChoice::Memory` 循环代表“两种形态”，而 `tests/use_cases_n.rs:97`、`:48` 的循环只是 `for _form in 0..2` 重复同一配置，两者都没有真正区分进程内与本地子进程替身（`use_cases_n.rs:13-17` 的 `n01_s1` 用两个独立桩表示两形态）。建议统一为同一写法的两形态替身，与 `design.md:763`、`:785` 的说明一致。

## 第四轮阻断项与建议项逐项核对

- B15：**部分闭环，未闭环**，见 B17。已落实：观察与记录方新增 F10-S3 段与 N01-S4 段；审批与回答方 F05-S5 段补了“无 `auto` 的 `InteractionRequested` 事件”与 `respond("auto", …)` 返回 `Ignored` 两条断言（1625-1632）。未落实：F02-S8 的两次输入与被拒输入、N01-S4 的结果断言、`outcome_seq` 归属。
- B16：**已闭环**。`tests/caller_roles.rs` 修改时间 03:46:51、sha256 `e5f8730fe0950e8c1fdb040f111e5aff2bcce9b72b5c7953d0bce6ac616cc215`；`design.md:21` 的覆盖清单（观察与记录方含 F02-S8、F10-S3、N01-S4；审批与回答方含 F05-S1—S7、F08-S5）与该文件标注逐项一致；`design.md:835` 对本轮写入的描述与代码事实相符（覆盖是否充分另见 B17）。
- S21：未处理，维持为 S25。
- S22：已处理。`tests/use_cases_n.rs:75` 已补注释“这里核对错误层与丢失标记的类型结构；S1 说明：真实入口的丢失标记路径由 f08_s7 覆盖”。
- S23：已处理。`design-overview.excalidraw.md:72`（`tx000049`）现为“起始为 Ready 或 Failed；Failed 与 Closed 均为终态（Failed 关闭保持 Failed）”，与 `design.md:539` 一致。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致；设计只引用 F/N/C 编号，未改写需求。
- R2（不通过，见 B17）：四类角色都有使用方代码；`app_caller_uses_sdk` 覆盖 69 个判定场景；观察与记录方的 F10-S3、N01-S4 段与审批与回答方的 F05-S5 断言已在本轮补上；观察与记录方 F02-S8 的两次输入/被拒输入分支与 N01-S4 的结果断言仍缺失。
- R3（通过）：设计要求表对 F01—F10、N01—N03、C01—C05 与六条不变量均有对应行（`design.md:160-179`），无悬空要求；机制未写成要求（未改动）。
- R4（通过）：13 个 DQ 均有候选与最简基线（未改动）。
- R5（通过）：13 个 DQ 均有逐来源采用/调整/拒绝与判据类型（未改动）。
- R6（通过）：硬约束淘汰、使用方代码比较、假设 A1—A13 登记保持（未改动）。
- R7（通过）：各决策有选择、拒绝理由、后果与风险、推翻条件、实现记录（未改动）。
- R8（通过）：公开类型均有使用者或为调用方公开输入；枚举变体可达（未改动）。
- R9（通过）：状态、错误、流程、类型一致（未改动）。
- R10（通过）：对外操作表、返回值/错误/枚举变体产生路径、公开类型构造/读取方、调用方义务完整（未改动）。
- R11（通过）：总图与正文一致；`ClientState` 终态措辞已在图中补全（S23）。
- R12（部分通过；变异未复现）：实跑 81 个场景用例、14 个探针、1 个 `caller_e2e`、5 个 `caller_roles` 测试函数全部通过；与 `design.md:714`、`README.md:18`、`README.md:41` 计数一致；使用方代码原样编译；辅助函数未替调用方履行义务；`mutation-check.sh` 37 条变异锚点在 `minimal.rs` 中全部唯一匹配，`minimal.rs` 未被改动（sha256 与第四轮一致）；变异是否可编译、是否被用例发现因脚本被拦截未复跑。
- R13（通过）：非目标、未解决限制、外部依赖、后续待办明确（未改动）。
- R14（不通过）：阻断项 B17 未闭环。

## 可执行证据

运行前 `pgrep -fl "cargo|rustc"` 过滤路径含 `.cargo` 的无关进程后无匹配，没有并发 `cargo`/`rustc`。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：
   - 结果：lib 0、`caller_e2e` 1、`caller_roles` 5、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 10，全部通过，0 失败。
   - 场景用例 40+31+10 = 81，与 `design.md:714`、`README.md:18`、`README.md:41` 一致；探针 14 个、调用方文件 2 个与 `design.md:714`、`:718` 一致。
2. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：**未复现**。运行被自动模式分类器拦截（脚本会临时改写 `src/minimal.rs`），未执行，不能写成已核实。只读核对：脚本含 37 条 `run_mutation`；把 `run_mutation` 替换为只打印的桩函数后执行脚本 55-255 行的调用（不写文件），用 python 在 `src/minimal.rs` 中匹配每条旧文本，37 条匹配次数均为 1；`src/minimal.rs` sha256 `1c2e992bca66b3de298aa42aa1b27f702e4ed1ae561f391a79589eb3adb274c9`，与第四轮记录一致；含“废弃的 replace 入口仍可用”“已拒绝的废弃入口仍可用”两条废弃入口变异。变异可编译与被发现未核实。
3. 覆盖核对：`grep -nE "^fn |^    // (F[0-9]+-[SN][0-9]+|N[0-9]+-[SN][0-9]+)" tests/caller_roles.rs` 逐段阅读：
   - 观察与记录方 `observer_reads_events_and_history`（1265）：F04-S1、F02-S8、F04-S4、F04-S6、F04-S3、F04-S5、F04-S2、F10-S3、N01-S4 均有断言；F02-S8 只断言一个 `Outcome` 事件的会话与输入（1282-1289），无两次输入、无被拒输入、未读 `history()`；N01-S4 只断言会话与输入关联（1425-1427），未断言结果，循环变量为 `StorageChoice::Durable`/`Memory`。
   - 观察与记录方 `observer_sees_close_and_failure_outcomes`（1432）：F06-S4、F06-S5、F08-S1/S2/S5、F08-S6、F08-S7、N03-S1/S3 均有断言（未改动）。
   - 审批与回答方 `approver_answers_requests`（1557）：F05-S1、S2、S3、S5（含无 `auto` 请求事件与 `Ignored`，1625-1632）、S6、S7、S4（含无 `InteractionRequested` 与 `Ignored`，1674-1682）、F08-S5 均有断言。
   - 扩展提供方 `extension_provider_declares_and_reads_effect`（1704）：F09-S5、F09-S7、F10-S2、F10-S3 均有断言（未改动；F10-S3 的排除断言同 S24）。
4. `design.md:21` 与代码一致性：覆盖清单与函数标注逐项一致；`design.md:835` 所述写入属实，但 F02-S8、N01-S4 的覆盖深度不足（见 B17）。
5. `design.md:539` 与 `design-overview.excalidraw.md:72` 的 `ClientState` 终态表述一致。
6. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 一致。

阻断项总数：1（B17；B15 的未闭环部分）
建议项总数：4（S24—S27；S25 为原 S21 的延续）
