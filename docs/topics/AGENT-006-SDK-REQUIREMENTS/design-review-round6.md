# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第六轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`（代码、`tests/`、`mutation-check.sh`、`README.md`）、`contract-review.md`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。前五轮记录见 `design-review.md`、`design-review-round2.md` 至 `design-review-round5.md`。

## 结论

**不通过。**

第五轮 B17 大部分落实：`observer_reads_events_and_history` 的 F02-S8 段已改为两次实际提交加一次被拒输入，并读取 `history()` 断言被拒输入无记录（`tests/caller_roles.rs:1282-1359`）；`outcome_seq` 的注释已移出 F02-S8 块并注明“供 F04-S4 使用”（`:1361-1366`）；N01-S4 段已改为两次独立替身运行并断言事件与记录的 `SettledOutcome` 相等（`:1477-1525`）；观察与记录方 F10-S3 段改用提供 `deploy` 工具的桩断言集合长度不变（`:1454-1475`）。但 B17 明确要求的“两次输入的接受 `Submitted` 事件关联”在观察与记录方仍无断言，两次接受输入只有完成 `Outcome` 被断言，B17 未闭环（见 B18）。

建议项 S26 已处理；S24、S25、S27 维持或部分处理，记为 S28—S30。

## 阻断项

### B18（原 B17 未闭环）观察与记录方 F02-S8 只断言两次输入的完成结果，未断言两次输入的接受

- 违反标准：R2（每个角色都有使用方代码，覆盖它的全部判定场景；只写角色要做的事和要看到的结果）；R14（独立审查阻断项全部闭环）。
- 引用原文与代码：
  - `requirements.md:59`：“F02-S8：给定会话完成两次输入；观察与记录方读取持久记录或事件流，按会话与输入关联看到两次输入的接受与完成结果；另有一次输入被拒绝时，记录中该输入没有结果。”`requirements.md:49` 的可观察结果同义：“按会话与输入关联看到每次输入是否被接受及其完成或终止结果”。
  - 第五轮 `design-review-round5.md:45`（B17“必须如何改”）明确要求：“在 `observer_reads_events_and_history` 的 F02-S8 段按需求补两次输入（接受 `Submitted` 与完成 `Outcome` 事件的会话/输入关联）与一次被拒输入（订阅事件流或读取 `history()` 断言无该输入的结果记录）”。
  - `tests/caller_roles.rs:1294-1316` 当前只断言了完成与拒绝两侧：
    ```rust
    let evs_h = events(&store_h);
    for (id, text) in [(&first.input_id, "first"), (&second.input_id, "second")] {
        assert!(evs_h.iter().any(|e| e.session == session_h.id()
            && e.input.as_deref() == Some(id.as_str())
            && matches!(&e.kind, EventKind::Outcome { settled } if settled.outcome == ok_text(text))));
    }
    assert!(evs_h.iter().all(|e| !(e.input.as_deref() == Some(rejected.input_id.as_str())
        && matches!(e.kind, EventKind::Outcome { .. }))));
    assert!(evs_h.iter().any(|e| e.input.as_deref() == Some(rejected.input_id.as_str())
        && matches!(&e.kind, EventKind::Submitted { disposition: Disposition::Rejected { .. } })));
    ```
    两次接受的输入 `first`、`second` 没有任何 `EventKind::Submitted` 断言（未断言其会话与输入关联，也未断言 `Started{delivery}`/`Queued` 处置）；`Submitted` 只在被拒输入上被断言（`:1306-1316`，另 `:1418` 是 F04-S3 的另一段历史记录）。`history()` 段（`:1348-1359`）同样只断言两条 `RecordKind::Outcome` 与不含被拒输入。整个观察与记录方两个函数内，对两次接受输入的“接受”这一可观察结果没有断言。
  - `design.md:838`（第五轮回应）写的是“断言事件与记录按会话与输入关联看到两次完成结果、被拒输入有拒绝处置的 `Submitted` 而无 `Outcome` 且记录中无该输入”，对代码现状的描述属实，但也正说明“两次输入的接受 `Submitted`”未覆盖。
- 为何阻断：F02-S8 场景文本把“接受”与“完成结果”并列为观察与记录方要看到的可观察结果，B17 的修改要求也按此逐项写出。事件流中两次接受输入确有带处置的 `Submitted` 事件（`src/minimal.rs:520-532` 对受理与拒绝都产生 `Submitted{disposition}`），断言可写而未写。第一至第五轮已三次因观察与记录方场景分支未覆盖而阻断（B10、B13、B15/B17），本轮剩余缺口已缩小到“两次输入的接受事件断言”一处，但仍属于同一标准下的未覆盖分支。
- 必须如何改：在 `observer_reads_events_and_history` 的 F02-S8 段，对 `first`、`second` 各断言事件流中存在 `EventKind::Submitted { disposition }` 且 `e.session == session_h.id()`、`e.input == Some(id)`，处置分别为 `Disposition::Started { delivery: EffectiveDelivery::Normal }` 与 `Disposition::Queued`；如读取持久记录，可同时补对应 `RecordKind::Submitted` 记录。修改后重新运行 `cargo test -p agent006-sdk-contract --locked`，并在 `design.md:838` 按实际断言写明“两次输入的接受与完成结果、被拒输入无结果”均已覆盖。

## 建议项

- S28（原 S24 部分处理）`tests/caller_roles.rs:1454-1475` 的观察与记录方 F10-S3 段已改为提供 `read`、`deploy` 的桩并断言 `effective_tools().len() == 2`，不再恒真；但 `tests/use_cases_f06_f10.rs:779` 的桩是 `with_tools(&["read"])`，`:795` 的注释仍写“桩本身提供 deploy；被拒绝的扩展不应引入它”，同一条 `assert!(!client.effective_tools().contains("deploy"))` 对未提供 `deploy` 的桩仍是恒真断言，注释与代码事实矛盾。扩展名 `bad-ext` 与任何工具也没有对应关系，脚本化桩下只能验证 SDK 不伪造或删除工具。建议修正注释并在用例中提供可被扩展影响的基线工具，或如实写明边界。
- S29（原 S25 维持）`design.md:3`、`:726`、`:814` 仍写“记录见同目录 `contract-review.md`”，该文件只有七轮汇总表，没有逐轮审查原文。建议改为“作者汇总结论”（`design.md:829` 已说明无原文可附）。
- S30（原 S27 维持）形态替身写法仍不统一：`tests/caller_roles.rs:1478`、`tests/use_cases_n.rs:48`、`:97` 用 `for _form in 0..2` 重复同一配置，未区分或标注两种形态；`tests/use_cases_n.rs:12-17` 的 `n01_s1` 用两个具名独立桩表示两形态。`caller_roles.rs:1477-1525` 的 N01-S4 已断言事件与记录的 `SettledOutcome` 相等，结果侧覆盖已补齐；建议把 `_form` 循环统一为具名两形态替身写法，并在 N01-S4 段注明两次运行分别代表哪种形态。

## 第五轮阻断项与建议项逐项核对

- B17：**未闭环**，见 B18。已落实：
  - 观察与记录方 F02-S8 段（`tests/caller_roles.rs:1282-1359`）改为两次实际提交（`first` 未指定语义、`second` 排队）、一次 `reject_next_submit` 后被拒输入；断言两次输入各有 `Outcome` 事件且会话与输入关联、结果文本匹配；断言被拒输入无 `Outcome` 事件、有 `Submitted{Rejected}`、`history()` 无该输入记录、`outcome(&rejected.input_id)` 为 `None`。历史记录含两条 `Outcome` 且关联正确。
  - `outcome_seq` 注释已移出 F02-S8 块（`:1361-1366`“供 F04-S4 使用的首个结果事件序号”）。
  - N01-S4（`:1477-1525`）改为两次独立 `open_stub` 运行，断言 `ev.session == rec.session`、`ev.input == rec.input`、`ev.input` 为提交的 `input_id`，并 `assert_eq!(ev_settled, rec_settled)`（结果相等）。
  - F10-S3（`:1454-1475`）桩提供 `read`、`deploy`，断言扩展 `Rejected`、`effective_tools` 含 `deploy` 且长度为 2。
  - 未落实：两次接受输入的 `Submitted` 接受事件未断言（B18）；形态替身仍未区分（S30）。
- S24：部分处理，维持为 S28（观察与记录方段已改，`use_cases_f06_f10.rs:795` 注释矛盾未改）。
- S25：未处理，维持为 S29。
- S26：**已处理**。`design.md:838` 已写明实际断言范围（“看到两次完成结果……被拒输入有拒绝处置的 `Submitted` 而无 `Outcome`……第四轮回应所述覆盖范围以本节及代码为准”），不再把“有段有断言”读作全分支覆盖。
- S27：部分处理，维持为 S30（N01-S4 已改两次独立替身并断言结果，但循环写法与标注仍未统一）。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json:47` 一致；设计只引用 F/N/C 编号，未改写需求。
- R2（不通过，见 B18）：四类角色均有使用方代码；`app_caller_uses_sdk` 覆盖 69 个判定场景；观察与记录方 F02-S8 的两次输入完成结果、被拒输入无结果、F10-S3、N01-S4 结果相等与审批与回答方 F05-S5 均有断言；观察与记录方 F02-S8 仍未断言两次输入的接受。
- R3（通过）：设计要求表对 F01—F10、N01—N03、C01—C05 与六条不变量均有对应行（`design.md:160-179`），无悬空要求；机制未写成要求。
- R4（通过）：13 个 DQ 均有候选与最简基线。
- R5（通过）：13 个 DQ 均有逐来源采用/调整/拒绝与判据类型。
- R6（通过）：硬约束淘汰、使用方代码比较、假设 A1—A13 登记保持。
- R7（通过）：各决策有选择、拒绝理由、后果与风险、推翻条件、实现记录。
- R8（通过）：公开类型均有使用者或为调用方公开输入；枚举变体可达。
- R9（通过）：状态、错误、流程、类型一致。
- R10（通过）：对外操作表、返回值/错误/枚举变体产生路径、公开类型构造/读取方、调用方义务完整。
- R11（通过）：总图与正文一致；`ClientState` 终态措辞（`design-overview.excalidraw.md:72`）与 `design.md:539` 一致；Client 能力列表、Session 操作、端口方法与正文逐项对应。
- R12（通过）：实跑 81 个场景用例、14 个探针、1 个 `caller_e2e`、5 个 `caller_roles` 测试函数全部通过，与 `design.md:714`、`README.md:18`、`README.md:41` 计数一致；使用方代码原样编译；辅助函数未替调用方履行义务；`mutation-check.sh` 本轮实际运行，37 条变异全部可编译且均被用例发现（失败方式均为用例失败，无超时、无“无效变异”/“跳过”），与 `design.md:710`、`:722`、`README.md:41` 一致；运行后 `src/minimal.rs` 已恢复原内容。
- R13（通过）：非目标、未解决限制、外部依赖、后续待办明确。
- R14（不通过）：B18 未闭环。

## 可执行证据

运行前 `pgrep -fl "cargo|rustc"` 过滤路径含 `.cargo` 的无关进程后无匹配，没有并发 `cargo`/`rustc`。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：
   - 结果：lib 0、`caller_e2e` 1、`caller_roles` 5、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 10，全部通过，0 失败。
   - 场景用例 40+31+10 = 81，与 `design.md:714`、`README.md:18`、`README.md:41` 一致；探针 14 个、调用方文件 2 个与 `design.md:714`、`:718` 一致。
2. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：**已复现**。
   - 37 条变异全部输出“已发现 …（用例失败）”；“无效变异”“未发现”“跳过”计数均为 0；脚本退出 0。
   - 与 `design.md:710`、`:722`、`README.md:41` 的 37 项全部有效且被发现的记录一致。
   - 运行后 `src/minimal.rs` sha256 `1c2e992bca66b3de298aa42aa1b27f702e4ed1ae561f391a79589eb3adb274c9`，与运行前一致，文件已恢复。
3. 覆盖核对（逐段阅读 `tests/caller_roles.rs`，sha256 `d0c4d29121504d7a550dca718b7d34e20c0eb429a6682d8bec6e8dd8b6ee0a94`）：
   - `observer_reads_events_and_history`（1265）：F04-S1、F02-S8、F04-S4、F04-S6、F04-S3、F04-S5、F04-S2、F10-S3、N01-S4 均有断言；F02-S8 已覆盖两次输入完成结果与被拒输入无结果，两次输入的 `Submitted` 接受事件无断言（B18）；N01-S4 已断言事件与记录 `SettledOutcome` 相等。
   - `observer_sees_close_and_failure_outcomes`（1529）：F06-S4、F06-S5、F08-S1/S2/S5、F08-S6、F08-S7、N03-S1/S3 均有断言。
   - `approver_answers_requests`（1654）：F05-S1、S2、S3、S5（含无 `auto` 请求事件与 `Ignored`）、S6、S7、S4（含无 `InteractionRequested` 与 `Ignored`）、F08-S5 均有断言（未改动）。
   - `extension_provider_declares_and_reads_effect`（1801）：F09-S5、F09-S7、F10-S2、F10-S3 均有断言（未改动）。
4. `design.md:21` 与代码一致性：覆盖清单与函数标注一致；`design.md:838` 对 B17 的回应与实际断言范围一致（仅缺“接受”部分）。
5. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 一致。

阻断项总数：1（B18；B17 的未闭环部分）
建议项总数：3（S28—S30；S29 为原 S25 的延续，S30 为原 S27 的延续）
