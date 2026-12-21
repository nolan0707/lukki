# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第二轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`、`contract-review.md`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 冻结记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。第一轮记录见 `design-review.md`。

## 结论

**不通过。**

第一轮 9 项阻断中，B1、B3、B4、B5、B6、B8、B9 已解决；B2 与 B7 只部分解决，仍不闭环；另新增 1 项阻断（`Session::replace` 的废弃入口规则与契约、最简实现、设计回应不一致）。第二轮阻断项 3 项，建议项 7 项。

## 阻断项

### B10（原 B2 未闭环）角色使用方代码多处标注场景没有观察或断言，设计声明的覆盖不成立

- 违反标准：R2（每个角色有使用方代码，覆盖它的全部判定场景；只写角色要做的事和要看到的结果）；WORKFLOW 审查节“范围虚报（把没有的覆盖写成已覆盖）”。
- 引用原文：
  - `design.md:21`：“`observer_reads_events_and_history` 与 `observer_sees_close_and_failure_outcomes` 覆盖观察与记录方场景 F04-S1—S6、F02-S8、F06-S4、F08-S1/S2/S5/S6/S7、F10-S2、N03-S1/S3；`approver_answers_requests` 覆盖审批与回答方场景 F05-S1—S7、F08-S5”。
  - `tests/caller_roles.rs:1315-1322`（F04-S4）：只调用 `stub.emit_outcome_with(..., false)`，不读取事件、不断言 `durable`。
  - `tests/caller_roles.rs:1345-1396`（`observer_sees_close_and_failure_outcomes`）：函数注释列出 F06-S4，但函数体没有关闭超时分支，`client_close.close()` 用默认 `Completed`，也不检查关闭后是否还有事件；F08-S1（1352-1360）、F08-S2（1361-1369）、F08-S5（1370-1371）只发事件不断言；F08-S6（1372-1375）用 `|_| Err(...)` 订阅后**没有触发任何事件**就读取 `status()`，且 `failed_sub_status` 未断言，最后被 `let _ = (...)` 丢弃；F10-S2/F10-S3（1379-1381）只断言默认桩的 `read` 在 `effective_tools()` 中，没有验证扩展新增或被拒扩展无影响；N03-S1（1382-1389）关闭后发迟到事件，不断言订阅/存储未变、提交被拒；`N01-S4` 被标注在一个 `SdkError::text_only` 构造块上（1376-1378），与该场景无关。
  - `tests/caller_roles.rs:1424-1432`（审批与回答方的 F05-S5）：只 `emit_resolved` 一个 `Resolution::Auto`，不断言审批与回答方没有收到请求。
- 为何阻断：使用方代码要把角色“要看到的结果”写出来才能证明契约对该角色可用。上述标注场景在当前角色函数里没有观察或断言，有的场景（F08-S6、F06-S4）连触发条件都没有，N01-S4 属于错标；而设计把这段函数描述为已覆盖这些场景，属于把没有的覆盖写成已覆盖。场景用例 `use_cases_*.rs` 与 `app_caller_uses_sdk` 里的同名场景虽然有断言，但 R2 要求的是**每个角色**的使用方代码覆盖它的判定场景，不能用另一角色的函数代替。
- 必须如何改：在观察与记录方、审批与回答方函数里为每个标注场景补上该角色的观察与断言（触发回调失败事件、关闭超时、过期信号后的状态、重复与迟到等）；把 `N01-S4` 移到真正的跨形态观察段或删去标注；同步修正 `design.md:21` 的覆盖清单（当前还漏列了函数里实际出现的 F06-S5、F10-S3、N01-S4，但 F06-S5 在函数体中同样没有动作）。或者如实缩小声明范围，并在 R2 对照表里逐个场景写明由哪段代码覆盖。

### B11（原 B7 未闭环）设计总图的 Client 对外能力与关键流程仍缺 `create_session`

- 违反标准：R11（设计总图画出消费者、对外能力、关键流程、状态与终态、提供方端口，并与正文一致）；第一轮 B7 要求“核对图中其余方法/流程与正文逐项一致”。
- 引用原文：
  - `design-overview.excalidraw.md:30-36`（tx000016—tx000019）：Client 方法只有 `open_with / state / failure / effective_config / version`、`capabilities / extensions / effective_tools / trust_boundary`、`diagnostics / test_support / entry_status / cancel_scope`、`resume_session / close / respond`，全图没有出现 `create_session`。
  - `design.md:516`：“`Client`：`open_with`、`state`、`failure`、`effective_config`、`version`、`capabilities`、`cancel_scope`、`create_session`、`resume_session`、`extensions`、`effective_tools`、`trust_boundary`、`diagnostics`、`test_support`、`entry_status`、`close`、`respond`。”
  - `design.md:547`：“2. 创建会话：`create_session` → 端口 `open_session` → `Session { id }`。”图中关键流程从 `Client::open_with` 直接跳到 `Session::submit`，没有创建会话这一段。
- 为何阻断：总图是对外能力的并行视图。`create_session` 是应用调用方取得 `Session` 的唯一公开入口，缺它会让读者得到“只能从恢复或已有会话进入”的错误图景；与第一轮 B7 的缺项属于同一类，属于未按“逐项核对”要求闭环。
- 必须如何改：在 Client 能力列表和关键流程补上 `create_session`（含端口 `open_session` 与得到 `Session`），并再逐项核对 Client、Session、Subscription、RuntimePort 的方法与正文一致。

### B12 `EntryStatus::Deprecated{usable:false}` 对 `Session::replace` 未校验、无用例，设计回应却称已统一由 `Session::replace` 校验

- 违反标准：R9（对外契约、类型与状态、错误、关键流程相互一致）、R12（契约骨架与设计中对外契约一致；代码暴露的问题已回改设计）；WORKFLOW 审查节“结论没有证据支持”。
- 引用原文与代码：
  - `contract.rs:769`（`EntryStatus::Deprecated` 文档）：“废弃入口；`usable` 为 `false` 时调用被拒绝。”该规则没有限定入口名。
  - `minimal.rs:781-813`（`replace_session`）：只检查 `capabilities` 中 `replace` 是否上报 `Unsupported` 与句柄状态，**没有**调用 `entry_status(&ENTRY_REPLACE)`；只有 `interrupt` 在 `minimal.rs:657-668` 有此检查。
  - `design.md:824`（第一轮建议项 S4 的回应）：“S4 `replace` 的废弃处理不在本轮需求范围，`EntryStatus::Deprecated{usable}` 对 `interrupt` 与 `replace` 统一由 `Session::replace` 校验（实现阶段按此补测试）。”
  - 测试中 `ENTRY_REPLACE` 没有任何使用（`grep` 结果只有 `contract.rs:762` 定义与 `minimal.rs:785` 的能力检查），`EntryStatus::Deprecated` 只对 `ENTRY_INTERRUPT` 测试（`use_cases_f06_f10.rs:616-627`、`:684` 附近、`caller_roles.rs:993-1004`）。
- 为何阻断：契约骨架对调用方写明的规则（`usable:false` 时调用被拒绝）在 `replace` 路径上不被最简实现执行，也没有任何用例；设计回应一边说“不在本轮需求范围”，一边声称已“统一由 `Session::replace` 校验”，与代码事实相反。要么这是设计决定（则契约验证阶段就应实现并验证，不能推到实现阶段），要么这是范围外（则删去该语气并明确写进边界/后续待办）。
- 必须如何改：二选一并写实：在 `minimal.rs::replace_session` 增加对 `entry_status(&ENTRY_REPLACE)` 的 `Deprecated{usable:false}` 拒绝，补对应用例与变异；或在设计与契约文档中明确废弃入口校验当前只覆盖 `interrupt`、`replace` 的废弃状态处理不在本轮范围并登记后续待办，同时修正 `EntryStatus` 文档注释和 `design.md:824` 的自相矛盾表述。

## 建议项

- S9 `design-overview.excalidraw.md:72`（tx000049）写“Ready 或 Failed（均为终态；Failed 关闭保持 Failed）”，与 `design.md:539`“`Failed` 与 `Closed` 都是终态”及图中 Ready→Closed 箭头矛盾；Ready 不是终态。建议改为“Failed 与 Closed 为终态；Failed 关闭保持 Failed”。
- S10 `design.md:21` 的观察与记录方覆盖清单漏列函数里实际出现的 F06-S5、F10-S3、N01-S4；同时 `tests/caller_roles.rs:1346` 注释列出 F06-S5 但函数体没有该场景；消除清单、代码注释与代码动作之间的三套口径。
- S11 `design.md:714` 写“使用方代码在 `tests/caller_e2e.rs` 与 `tests/caller_roles.rs`（5 个测试函数）”：`caller_roles.rs` 有 5 个测试函数，另有 `caller_e2e.rs` 1 个，共 6 个；建议写明总数与分布。
- S12 `design.md:3`、`:726`、`:814` 称“七轮独立审查……记录见 `contract-review.md`”；该文件只有一张汇总表（轮次、结论、主要修改），没有每轮的审查报告或原文引用，作为“记录”可核对性弱。建议保留每轮审查原文，或把表述改为“作者汇总结论”。
- S13 `minimal.rs:228-246` 的 `close_client` 无条件把入口内全部会话设为 `Closed`，包括已 `Replaced` 与已 `Terminated` 的会话，设计状态节（`design.md:539-540`）未写这两种迁移；且 `minimal.rs:638-646` 的 `history()` 只在 `state == Replaced` 时返回 `Invalidated`，被替换的旧句柄在入口关闭后改走运行组件历史。建议明确该边界或修状态说明（属实现阶段前应确认的细节）。
- S14 第一轮 S1 的当前处理（`design.md:824`）如实说明 `n01_s3` 与 `f08_s7` 是对错误对象字段的直接断言，但 `n01_s3` 仍是同义反复，没有经过两个入口；建议在用例注释或设计里注明该场景由结构保证，或补一条经 `history()`/错误返回路径的真实用例。
- S15 `design.md:805`、`:809` 引用的 `probe_double_respond`、`probe_wait_after_terminated` 不是探针函数全名（实际为 `probe_double_respond_second_is_ignored`、`probe_wait_after_terminated_session_returns_settled_outcome_not_error`）；建议用全名便于检索。

## 第一轮阻断项逐项核对

- B1（已解决）：`mutation-check.sh` 现在先用 `cargo test --no-run` 判编译，失败输出“无效变异”并置 `FAILED=1`；两条原不可编译变异改为可编译的行为变异（`minimal.rs` 的 `close_report` 缓存早返回、`Deprecated{usable}` 匹配值）。本轮实跑 36 项全部打印“已发现 …（用例失败）”，无“无效变异”、无超时，exit 0；与 `design.md:710`、`:722` 记录一致。
- B2（未闭环，见 B10）：新增 `tests/caller_roles.rs`（5 个测试函数），`app_caller_uses_sdk` 确实在注释中标出全部 69 个场景编号且每个场景块有断言；但观察与记录方、审批与回答方函数里多处标注场景没有观察/断言或错标，`design.md:21` 的覆盖声明不成立。
- B3（已解决）：13 个 DQ 的来源对照逐条给出采用/调整/拒绝与判据类型；DQ5 补入 DeepSeek Harness 根事件与树通知、会话树通知按血缘过滤（核对来源笔记“问题 2”“问题 3”“事实与句柄持有者”属实）并写“其它来源无对应”；DQ13 补入 Codex `~/.codex/sessions`、TypeScript 持久历史与 Core `Event.id` 非持久游标（核对来源笔记“状态与事实持有者”表属实）并写“其它来源无对应”；假设 A1—A13 已逐条登记。
- B4（已解决）：`minimal.rs:221-223` 启动失败后 `close` 返回 `Completed` 且不改写状态；`minimal.rs:305-310` 过滤 `Terminated` 会话的新事件；新增 `f01_c7`、`f02_c8` 用例与“启动失败后关闭改写状态”“已终止会话仍分发事件”两条变异；`contract.rs` 与 `design.md:359-361`、`:539-540` 语义一致。
- B5（已解决）：`ErrorKind::InvalidInput`、`EntryName::Compact`/`ENTRY_COMPACT` 已从 `contract.rs` 删除；`Session::id`/`state` 已进对外操作表（`design.md:596-597`）；返回值/枚举变体表逐项列出，公开类型表不再用“等”省略；`EntryName::Other` 有 `f09_s4` 使用。
- B6（已解决）：设计要求表（`design.md:160-179`）补入 C04、C05 两行与六条不变量行，并与 DQ 对应。
- B7（部分解决，见 B11）：总图补了 `cancel_scope`、`Session::id`/`state`、取消流程与状态机箭头；但仍缺 `create_session`（对外能力与关键流程），且 ClientState 终态标注有误（见 S9）。
- B8（已解决）：每个 DQ 的候选比较引用使用方代码形状并标注（D/需求/S/约束/假设）；12 处以上比较直接引用 `caller_roles.rs`/`caller_e2e.rs` 的写法；假设显式登记。
- B9（已解决）：`design.md:736-747` 只保留一处四处改动表，逐条列出改动前后、性质、是否评审引起与影响，不再有“三处/四处”冲突或“命名相关”的错误归类。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 与 `state/state.json` 的冻结记录一致（`9ac1dff3…`）；设计只引用 F/N/C 编号，未改需求内容。
- R2（不通过，见 B10）：四类角色都有使用方代码块，`app_caller_uses_sdk` 覆盖全部 69 个场景；但观察与记录方、审批与回答方函数的部分标注场景无观察/断言或错标，覆盖声明与代码不符。
- R3（通过）：F01—F10、N01—N03、C01—C05 与六条不变量均有设计要求行，无悬空要求；机制没有写成要求。
- R4（通过）：13 个 DQ 均有两个以上实质不同候选并含最简基线。
- R5（通过）：13 个 DQ 都有逐来源的采用/调整/拒绝与判据类型；DQ5、DQ13 遗漏已补；来源无对应已写明。
- R6（通过）：硬约束先淘汰有体现；易用与不易误用按使用方代码比较并标依据类型；假设 A1—A13 已登记；无以“来源这样做”为唯一理由。
- R7（通过）：每个决策有选择、拒绝理由、后果与风险、推翻条件、实现记录。
- R8（通过）：公开类型均有使用者或为调用方构造的公开输入；trait 有使用方；枚举变体可达（`EntryName::Other` 在 `f09_s4` 使用）；无未来预留类型。`ENTRY_REPLACE` 在测试中未被直接使用，循环在第 12 项 B12 中处理。
- R9（不通过，见 B12）：B4 的两处状态矛盾已修复，总体类型/流程一致；但 `EntryStatus` 的“`usable:false` 时调用被拒绝”在 `Session::replace` 路径未被最简实现执行，且设计回应与代码不符。
- R10（通过）：对外操作表补齐 `Session::id`/`state`，覆盖 Client 17 个、Session 10 个、Subscription 2 个公开操作；返回值、错误与枚举变体逐项有产生路径与处置；公开类型逐项列构造/读取/持久化；调用方义务 5 条均有“为何不能由结构保证”。
- R11（不通过，见 B11）：总图有消费者、对外能力、关键流程、状态与终态、RuntimePort 19 个方法、取消流程；仍缺 `create_session`（对外能力与关键流程 2）；ClientState 终态标注措辞错误（S9）。
- R12（不通过，见 B12）：80 个场景用例（69 判定 + 11 补充约束）全部通过，14 个探针、1 个 `caller_e2e`、5 个 `caller_roles` 测试函数全部通过；`design.md` 使用方代码块与 `tests/caller_e2e.rs` 逐字一致（129 行无差异）；辅助函数不替调用方履行义务；36 项变异均可编译且全部被用例以“用例失败”发现；契约骨架与最简实现对 `replace` 废弃入口不一致。
- R13（通过）：非目标、未解决限制、外部依赖（无外部 crate）、后续待办明确；后续待办写明来源与重新纳入条件；`crates/README.md` 外部依赖登记不触发。
- R14（不通过）：高风险决策有推翻条件与断言验证表（`design.md:796-810`），但独立审查阻断项（B10、B11、B12）尚未闭环，需修正后复评。

## 可执行证据

运行前确认无并发 `cargo`/`rustc` 进程（`pgrep -fl "cargo|rustc"` 只匹配到路径含 `.cargo` 的无关进程）。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：
   - 结果：`lib 0`、`caller_e2e 1`、`caller_roles 5`、`probes 14`、`use_cases_f01_f05 40`、`use_cases_f06_f10 30`、`use_cases_n 10`，全部通过，0 失败。
   - 与 `design.md:710-718`、`README.md:41` 记录一致：80 个场景用例（69 判定场景 + 11 补充约束）、14 个探针、使用方代码 2 个文件（6 个测试函数）。
   - 场景编号核对：`use_cases_*.rs` 的测试名覆盖 F01-S1—F10-S3、N01-S1—N03-S3 共 69 个判定场景，缺失 0；非场景用例为 `f01_c7`、`f02_c6`、`f02_c8`、`f03_default_policy`、`f04_c1`—`f04_c5`、`f05_reply_cancel`、`f06_s1_interrupt_rejected_is_reported_as_rejected` 共 11 个。
   - 用例不引用 `minimal` 模块（`grep -rn minimal tests/` 无结果）。
2. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：
   - 36 条变异全部打印“已发现 …（用例失败）”；没有“未发现”，没有“无效变异（编译失败）”，没有超时分支；脚本 exit 0。
   - 与 `design.md:710`、`:722` 和 `README.md:41` 记录一致（36 项有效变异、全部由用例失败发现、无超时）。
   - 运行前后 `src/minimal.rs` sha256 均为 `08b55561a82379f5f0b2c6b6db6f65cf16cb8374034737f309c7732cd895ee86`，脚本 trap 已恢复原文件。
3. 使用方代码与设计一致：`design.md` 第 25—153 行的 rust 代码块与 `tests/caller_roles.rs` 无关，与 `tests/caller_e2e.rs` 去首尾空白后逐字相等（129 行）。
4. 覆盖声明核对：`caller_roles.rs` 中 `app_caller_uses_sdk` 注释含全部 69 个场景编号且每个场景块有断言；`observer_reads_events_and_history` 标注 7 个场景、`observer_sees_close_and_failure_outcomes` 标注 12 个场景、`approver_answers_requests` 标注 8 个、`extension_provider_declares_and_reads_effect` 标注 4 个；逐块扫描断言，发现 1315、1352、1361、1370、1372、1382、1424 行起的场景块没有断言（见 B10）。
5. 契约与最简实现核对：`ENTRY_REPLACE` 只出现在 `contract.rs:762` 定义与 `minimal.rs:785` 能力检查，`entry_status(&ENTRY_REPLACE)` 没有任何调用与用例（见 B12）。
6. 总图核对：解析 `design-overview.excalidraw.md` 的全部文本元素，`create_session` 出现 0 次；Client 能力文本 16 个方法缺 `create_session`，而正文（`design.md:516`、`:547`、`:588`）有该操作与关键流程 2（见 B11）。
7. 来源事实核对：读取 `docs/research/implementations/deepseek-harness/agent-sdk.md` 与 `codex/agent-sdk.md`，DQ5/DQ13 新引用的 DeepSeek Harness 根事件/树通知/血缘过滤与 Codex 持久会话目录、`Event.id` 非持久游标均能在笔记中找到对应事实（见“第一轮阻断项逐项核对”B3）。
8. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `state/state.json` 的 `需求基线` 产物记录一致。

阻断项总数：3（B10、B11、B12；其中 B10 为原 B2 未闭环，B11 为原 B7 未闭环，B12 为新增）
建议项总数：7（S9—S15）
