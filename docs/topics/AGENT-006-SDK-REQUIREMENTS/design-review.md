# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与 `control/state.json` 一致）
审查立场：独立审查者，只尝试证伪，不润色文字。

## 结论

**不通过。**

阻断项 9 项（B1—B9），建议项 8 项。其中 B1（变异检查记录与可执行事实不符）、B2（使用方代码覆盖四类角色全部判定场景的声明不成立）、B4（设计状态机与最简实现互相矛盾且无用例）属于必须修正后重新提交证伪审查的问题。

## 阻断项

### B1 变异检查“34 项全部被用例发现”与可执行事实不符

- 违反标准：R12（契约验证结果已记录、变异检查结果真实）、WORKFLOW 审查节“可执行证据结果与记录不一致是阻断项”。
- 引用原文：
  - `design.md:515`：“`mutation-check.sh` 破坏 `minimal.rs` 中 34 条规则，逐条确认至少一个用例失败或挂住（60 秒看门狗）；34 项全部被用例发现。”
  - `mutation-check.sh:146-148`：`run_mutation "重复关闭不返回同一结果"` 把 `return report.clone();` 替换为 `return CloseReport::completed();`——`CloseReport` 类型在全仓库不存在（只在此脚本出现一次）。
  - `mutation-check.sh:192-200`：`run_mutation "已拒绝的废弃入口仍可用"` 把 `core.runtime.entry_status(&ENTRY_INTERRUPT)` 替换为按值传入 `ENTRY_INTERRUPT` 等不可编译文本（函数签名要求 `&EntryName`）。
- 为何阻断：脚本只以 `cargo test` 非零退出判定“已发现（用例失败）”，而这两条替换在编译阶段即失败，没有任何用例被运行，更谈不上失败或挂住。审查重跑脚本时 34 条均打印“已发现（用例失败）”，但其中至少两条是编译失败，记录把编译失败记成了用例发现变异，属于可执行证据与记录不一致。
- 必须如何改：把这两条变异改为可编译的行为变异（例如把早返回改成重新执行关闭流程、把 `usable: false` 匹配改为 `usable: true` 去掉 `&` 之类），重跑脚本，并在记录中如实写明每项是由用例失败、超时还是其他原因发现；若脚本无法区分编译失败，应增加编译失败即判无效的判定。

### B2 使用方代码只覆盖单一流程，与“四类角色全部判定场景”的声明不符

- 违反标准：R2（每个角色有使用方代码覆盖全部判定场景）；WORKFLOW 审查节“范围虚报”。
- 引用原文：
  - `design.md:19`：“使用方代码的原文在 `contract-verification/AGENT-006-sdk/tests/caller_e2e.rs`，原样编译运行。四类角色的判定场景编号在注释与下文对应：应用调用方（F01、F02、F03、F06、F07、F08、F09、F10、N02、N03）、观察与记录方（F02、F04、F06、F08、F10、N01、N03）、审批与回答方（F05、F08）、扩展提供方（F09、F10）。”
- 实际情况：`tests/caller_e2e.rs`（129 行）注释中没有任何场景编号，只有角色段落注释；其中没有扩展提供方独立的动作段（仅在配置里放一个 `ExtensionSpec` 并打印工具），观察与记录方、审批与回答方的动作也仅覆盖 F04/F05/F08 少数场景。设计与原文所称的编号对应不存在。
- 为何阻断：使用方代码的作用是证明契约从边界外角色看是可用的；把没有的覆盖写成“已覆盖全部判定场景”是范围虚报。
- 必须如何改：按四类角色分别写使用方代码，覆盖声称的全部判定场景并在注释中逐一标注场景编号，或如实缩小声明范围并在 R2 核对表中列出哪些场景由哪段使用方代码覆盖；同时修正设计正文的不实描述。

### B3 来源对照只罗列事实，未逐来源标明采用/调整/拒绝，且有两处明显遗漏

- 违反标准：R5（每个设计问题完成来源对照：逐项标明采用/调整/拒绝及判据评价，来源无对应写明）、R6（不以“来源这样做”为唯一理由，比较标明依据类型）。
- 引用原文：`design.md` 第 186—357 行 13 个 DQ 的“来源对照”均只写“来源 S1 有……；来源 S2 有……”，没有对每个来源分别给出采用/调整/拒绝的结论，也没有注明评价所依据的判据类型；全节未出现任何“假设”标注。
  - DQ5（`design.md:242` 起）来源对照未提及 DeepSeek Harness 的事件/根事件/树通知事实（`docs/research/implementations/deepseek-harness/agent-sdk.md` 已记录），也未写“其他来源无对应”。
  - DQ13（`design.md:346` 起）来源对照未提及 Codex 的持久历史事实（`docs/research/implementations/codex/agent-sdk.md` 记录持久会话目录与事件 ID 非游标），亦未写“来源无对应”。
- 为何阻断：来源对照是证明设计经过来源检验而不是事后补理由的依据；只列事实、不下采用/调整/拒绝判断，无法看出决策是否真的比较过来源，遗漏的来源事实使对照不完整。
- 必须如何改：为每个 DQ 的来源对照补齐逐来源结论（采用/调整/拒绝 + 判据类型 + 理由），补上 DeepSeek 与 Codex 的对应事实或写明“来源无对应”；有假设时显式登记。

### B4 设计状态机与最简实现相互矛盾，且两种情况都无用例

- 违反标准：R9（领域模型/契约/类型状态/错误/流程相互一致）、R12（每场景与可推翻断言有用例、暴露问题已回改）。
- 引用原文与代码：
  - `design.md:397-398`：“`Failed` 与 `Closed` 都是终态”；“`Terminated` 仍可订阅但不再收到新事件”。`contract.rs` 中 `Session::subscribe` 文档同样写“已终止（运行组件退出）的会话仍可订阅，不会再收到新事件”。
  - `src/minimal.rs:218-226`：`close_client` 开头没有对 `client_state` 的判断，取到 close_report 后无条件执行 `st.client_state = ClientState::Closed;`——启动失败的入口（`Failed`）再调用 `close` 会变成 `Closed`，与“都是终态”不一致。
  - `src/minimal.rs:300-302`：`deliver_raw` 只过滤 `SessionState::Replaced | SessionState::Closed`，`Terminated` 会话仍会接收并分发新事件，与“不再收到新事件”相反。
- 为何阻断：同一状态语义在设计和最简实现里各说一套，且现有 78 个场景用例与 14 个探针都没有覆盖这两条路径；`wait_after_terminated` 探针只测等待不测事件分发。
- 必须如何改：统一设计与实现（选定语义后同步 contract 文档、minimal 实现和状态图），补上“启动失败后 close 的状态”和“Terminated 会话收到迟到事件不产生分发”的用例，并在变异检查里增加对应变异。

### B5 契约走查不完整：操作表缺项、枚举变体无产生路径、存在无依据的公开常量

- 违反标准：R10（契约走查完整：对外操作、返回值与错误枚举变体的产生路径与处置、公开类型构造/读取/持久化、调用方义务）、R8（每个设计元素对应需求或约束、公开类型有使用者、枚举变体可达、无未来预留）。
- 引用原文：
  - `design.md:437-495` 对外操作表缺少 `Session::id`、`Session::state`；图中 `Session` 列有 submit/wait/outcome/subscribe/history/interrupt/respond/replace，`contract.rs` 里公开的 `id`、`state` 未进走查。
  - 返回值/错误/枚举表未逐项覆盖 `CapabilityStatus`、`EntryStatus`、`ExtensionState`、`TestSupport`、`HistoryStart`、`AutoBasis`、`Attribution`、`EffectiveDelivery`、`CompletionKind`、`RejectedKind`、`SessionState`、`SubscriptionStatus`，公开类型表用“等查询结果”分组省略多个类型。
  - `contract.rs:306` `ErrorKind::InvalidInput`（注释“调用方给出的输入或回复本身不合法”）在 `contract.rs`、`minimal.rs`、`stubs.rs` 与全部测试中均无任何构造点，变体不可达。
  - `contract.rs:767` `pub const ENTRY_COMPACT: EntryName = EntryName::Compact;` 除定义外无任何使用，需求 F01—F10、N01—N03 也未涉及 compact 入口；`EntryName::Compact` 变体在契约中无需求依据。
- 为何阻断：契约走查的目的就是把每个对外类型/变体/操作的产生路径与调用方处置写清；缺项和不可达变体意味着契约里存在无人能碰或无人能处置的部分。
- 必须如何改：补全操作表与枚举变体表（每个变体的产生路径与调用方处置）；删除无依据的 `ENTRY_COMPACT` 与不可达的 `InvalidInput`，或为它们补上需求依据与产生路径；公开类型表逐项列出而非“等”。

### B6 设计要求表没有覆盖设计约束 C04、C05，不变量未与设计问题对应

- 违反标准：R3（每条需求、设计约束、不变量有对应设计要求，无悬空要求）。
- 引用原文：`design.md:157-168` 的设计要求表共 10 行，其中没有 C04、C05 的对应行；C04、C05 只在 `design.md:533-554` 的覆盖表出现（“不在设计类型内”“`test_support()`/`Cargo.toml`”）。`design.md:414-421` 的不变量也未在设计要求表或决策记录中逐条对应。
- 为何阻断：设计要求是需求和约束进入设计的唯一入口；只出现在覆盖表而没有设计要求行，等于约束没有经过设计推导。
- 必须如何改：在设计要求表中补 C04、C05 及每条不变量的对应行，并链接到相应的设计元素或决策。

### B7 设计总图与正文不一致：缺 `cancel_scope`、`Session::id`/`state` 与取消流程

- 违反标准：R11（设计总图画出消费者、对外能力、关键流程、状态与终态、提供方端口，与正文一致）。
- 引用原文：`design-overview.excalidraw.md` 中 Client 方法列表（tx000005 附近）没有 `cancel_scope`，Session 方法列表没有 `id`、`state`；正文 `design.md` 第 372—393 行和 `contract.rs` 都有 `Session::id`、`Session::state` 与 `Client::cancel_scope`/`CancelScope`/`CancelOutcome`。图中没有取消流程（interrupt → `CancelOutcome`/`CancelScope`），正文关键流程第 6 条有；图中 `interrupt` 只作为 Session 方法列出、`cancel_scope` 只在 RuntimePort 方法列表出现。
- 为何阻断：设计总图是正文的并行视图，与正文不一致会让读者得到错误的对外能力图景。
- 必须如何改：在图中补上 `cancel_scope`、`Session::id`/`state` 与取消流程，并核对图中其余方法/流程与正文逐项一致。

### B8 决策评价没有按使用方代码比较候选的易用与不易误用

- 违反标准：R6（调用方易用/不易误用按使用方代码评价，每项比较标明依据类型）、R5（逐项标判据评价）。
- 引用原文：`design.md` 第 186—357 行每个 DQ 的“拒绝理由”只引用需求、约束或 D 编号（例如“需求 F06”“约束 C02”“D4”），没有一处引用 `caller_e2e.rs` 的使用方代码来比较两个候选对调用方写法和误用面的影响；也没有对候选逐项标明依据类型（来源事实/本质推导/假设/项目约束）。
- 为何阻断：rubric 明确要求以使用方代码评价方案，只用需求/约束编号拒绝候选无法证明候选真的更易用或更不易误用，也无法区分理由来自来源还是推导。
- 必须如何改：为每个 DQ 的候选比较补上依据类型，并引用使用方代码段说明各候选下调用方代码的差异或误用面；对“假设”类依据显式登记。

### B9 使用方代码修订记录自相矛盾且分类不准

- 违反标准：R12（使用方代码改动有记录）。
- 引用原文：
  - `design.md:153`：“为了让原文编译通过，对外类型发生过四处与命名相关的修订……`WaitOutcome::Completed` 改为包装 `SettledOutcome`……`Disposition::Started` 附带 `EffectiveDelivery`……修订后原文未再改动。”
  - `design.md:531`：“相对最初写法改过三处，见‘使用方代码’一节：`WaitOutcome::Completed` 包装 `SettledOutcome`、`expires` 改 `remaining`、`started` 暴露 `EffectiveDelivery`……均为契约定稿，不影响角色动作与结果语义。”
- 为何阻断：同一事实两处记录“四处”与“三处”且列举内容不同——第 153 行还列了 `client.respond`/`session.respond` 接受 `Reply` 值类型，第 531 行漏了它；且包装 `SettledOutcome` 与附带 `EffectiveDelivery` 是结构与语义变更，不是“与命名相关”或“不影响结果语义”。改动记录与事实不符，无法据以确认使用方代码是否被为迁就类型而改写。
- 必须如何改：统一为一处准确记录：逐条列出改动、改动前后、性质（命名/结构/语义）、是否由契约评审引起，并如实说明对使用方动作与结果的影响。

## 建议项

- S1 `tests/use_cases_n.rs` 的 `n01_s3_error_layers_consistent_and_lost_fields_marked` 与 `f08_s7_text_only_error_marks_original_lost` 直接构造 `SdkError` 后断言字段相等，同义反复，没有经过两个入口或实际操作产生错误；建议补真实路径用例，或在记录中注明该场景由探针/结构保证。
- S2 `n01_s4_events_and_records_same_association_across_forms` 用两个相同 `StubRuntime` 循环两次，记录由 `stub.set_history` 手工注入；建议改为通过两次实际提交产生记录，使“跨形态同一关联”真正被测试。
- S3 `f07_s4` 的注释说“旧订阅不收到新会话事件”，实际断言的是新旧共用同一 store 且旧内容未变（新会话没有订阅）；建议改写断言或注释使其对应。
- S4 `f09_s6` 只测 `ENTRY_INTERRUPT` 的 `Deprecated{usable:false}`，`replace_session` 未检查 `Deprecated` 的 `usable`；建议说明这是有意范围还是遗漏，并统一 `interrupt` 与 `replace` 的废弃入口处理。
- S5 `design.md:406` 流程 3 写“接受时产生 `Submitted{disposition}` 事件”，与 DQ3 及 `minimal.rs` 中“SDK 拒绝不产生 Submitted、运行组件拒绝产生带 Rejected disposition 的 Submitted”不一致；建议改写措辞为“运行组件受理或拒绝时产生……”。
- S6 `design.md:19` 与 `531` 所称“七轮独立评审”“第七轮通过”在专题目录中没有对应审查记录可核对（`review.md`、`requirements-review.md` 是需求基线阶段的两轮）；建议指向实际记录或删去该表述。
- S7 `contract-verification/AGENT-006-sdk/src/lib.rs` 将 `minimal` 与 `stubs` 作为 `pub mod` 导出，使最简实现成为 crate 公开 API；建议注为仅测试用途或改为私有模块。
- S8 设计总图与正文中 `ClientState` 终态语义一旦按 B4 修正，图中状态与终态说明需同步更新；`design.md:577` 的重新纳入条件与 `580-594` 的“可被推翻的断言”测试表之间没有显式对应，建议补列每个推翻条件由哪个用例保护（R14 加强项）。

## 已核对通过项（R1—R14）

- R1（通过）：`requirements.md` 当前 sha256 与 `control/state.json` 冻结记录一致；`design.md` 仅引用冻结版本与 F/N/C 编号，未改需求内容。
- R2（不通过，见 B2）：每个 DQ 角色有使用方代码段，但没有覆盖声称的全部判定场景，注释无场景编号，扩展提供方无独立动作段。
- R3（不通过，见 B6）：F01—F10、N01—N03、C01—C03 均有设计要求行；C04、C05 与不变量缺失。
- R4（通过）：13 个 DQ 均列出两个以上实质不同候选，且均含最简基线（如“不做/委托端口”）。
- R5（不通过，见 B3）：13 个 DQ 都有来源对照，但未逐来源标明采用/调整/拒绝，DQ5 缺 DeepSeek、DQ13 缺 Codex。
- R6（不通过，见 B8）：硬约束先淘汰有体现；调用方易用/不易误用未按使用方代码评价，比较未标依据类型，未登记假设。
- R7（通过）：每个 DQ 有选择、拒绝理由、后果与风险、推翻条件、实现记录。
- R8（不通过，见 B5）：trait 有使用方、公开类型多数有使用者；`ErrorKind::InvalidInput` 不可达，`ENTRY_COMPACT` 无需求依据。
- R9（不通过，见 B4）：类型、错误、模块边界总体一致；`ClientState::Failed→Closed`、`SessionState::Terminated` 收事件两处设计与实现矛盾。
- R10（不通过，见 B5）：对外操作、返回值、错误、公开类型、调用方义务 5 条都有表，但操作表缺 `Session::id`/`state`，多个公开枚举未逐项覆盖。
- R11（不通过，见 B7）：总图画出四类消费者、对外能力、关键流程、状态与终态、RuntimePort 19 方法；缺 `cancel_scope`、`Session::id`/`state`、取消流程。
- R12（不通过，见 B1、B4、B9）：契约骨架操作与设计一致；69 个判定场景 + 9 个补充约束共 78 个场景用例、14 个探针、1 个使用方代码全部通过且与记录数量一致；使用方代码与 `design.md` 块逐行一致（129 行，diff 无差异）；辅助函数不替调用方履行义务；变异检查 34 项中 2 项为编译失败。
- R13（通过）：非目标、限制、外部依赖与后续待办明确；设计无外部 crate 依赖，`crates/README.md` 登记要求不触发；后续待办写明来源与重新纳入条件（`design.md:566-578`）。
- R14（部分通过，见 B4、S8）：高风险决策有推翻条件，`design.md:580-594` 有断言与验证场景表；本轮阻断项需作者回应后复核。

## 可执行证据

1. `cargo test -p agent006-sdk-contract --locked`（在仓库根目录运行）：
   - lib 0，`caller_e2e` 1，`probes` 14，`use_cases_f01_f05` 38，`use_cases_f06_f10` 30，`use_cases_n` 10，全部通过。
   - 与 `design.md:503-509` 和 `README.md` 记录一致（78 场景 = 69 判定 + 9 补充约束，14 探针，1 使用方代码）。
2. 运行 `bash contract-verification/AGENT-006-sdk/mutation-check.sh` 前先确认没有并发 cargo/rustc 进程；运行结果 34 项全部打印“已发现（用例失败）”、exit 0；运行前后 `src/minimal.rs` sha256 均为 `82c398edbd5ae1d8b190753fc3317c7caab01e5ebbc93e2dfb62b287eff8ed55`，文件已由脚本 trap 恢复未变。
   - 与 `design.md:515`“34 项全部被用例发现”逐字表面一致，但逐条静态核对 34 个替换锚点后确认 `mutation-check.sh:146-148` 与 `192-200` 两条替换产生编译错误，不是用例失败；脚本不区分编译失败与测试失败，故该记录不可信（B1）。
   - 静态核对：34 个变异锚点在 `minimal.rs` 中均恰好出现 1 次（只读脚本检查，未改文件）。
3. 69 个判定场景编号在 `use_cases_f01_f05.rs`、`use_cases_f06_f10.rs`、`use_cases_n.rs` 测试名中全部出现（缺失 0）；场景计数 38+30+10=78 与记录一致。
4. `diff` 核对 `design.md` 第 21—151 行代码块与 `tests/caller_e2e.rs`：129 行对 129 行，无差异；同时确认该文件注释中没有场景编号（见 B2）。
5. `requirements.md` sha256 与 `control/state.json` 冻结哈希一致（见文首）。
6. 读取 `docs/research/implementations/deepseek-harness/agent-sdk.md` 与 `docs/research/implementations/codex/agent-sdk.md` 核对 DQ5/DQ13 来源遗漏（见 B3）；读取 `crates/README.md` 核对依赖登记表仅 agent-tools 有 `serde`/`serde_json`，本设计无外部依赖。

阻断项总数：9
建议项总数：8
