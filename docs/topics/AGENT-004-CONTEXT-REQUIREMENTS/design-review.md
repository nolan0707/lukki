# AGENT-004 Context 方案设计审查记录

- 审查对象：`docs/topics/AGENT-004-CONTEXT-REQUIREMENTS/design.md`（冻结，revision 1，sha256 `a132d9ec879ee6fda0062828099bae05553a1db9b1d63e7614969ee62e502e83`）、`design-revisions.md`、`contract-review.md`、`contract-verification/AGENT-004-context/` 全部文件；上游参照 `requirements.md`（revision 9，sha256 `16a2023a3ee8143c35cc1cb2a4fe38ae6f8610ad6ed615f46a317394f859856f`）、`evidence.md`、`synthesis.md`、`questions.md`、`direction.md`、`design-overview.excalidraw.md`、`design-system.excalidraw.md`。
- 评审依据：`docs/rubrics/common.md`、`docs/rubrics/design-process.md`（R1—R7）、`docs/rubrics/design-contract.md`（R8、R9、R15—R23）。
- 审查方式：独立上下文，仅读取上述冻结产物、rubric 与 `docs/research/` 来源笔记；未读取作者对话或推理过程。`research-workflow check` 已通过（`diagnostics: []`），字段存在、编号归属、场景编号追踪等工具可判定项不重复列为阻断项。

## 结论

不通过。契约骨架与验证代码整体质量较高：57 个场景用例编号与需求基线逐条对应（缺失 0、多余 0），14 个探针与 7 段角色代码编译运行通过，可执行结果与设计记录一致。但设计正文存在 5 项阻断问题：调用方义务与契约对同一错误给出相反答案；角色使用方代码覆盖声明超出实际代码与需求角色表；DQ9 来源对照引用了不相关证据而遗漏直接证据；设计约束 C03、C04 与不变量没有对应的设计需求；R18 自检声称“无等待与期限语义”，与契约端口可阻塞及调用方无期限的事实矛盾。修订后需重新冻结并复审。

## 阻断项

### B1 调用方义务把重复外部化的错误写成 `UnknownMaterial`，与契约、探针及正文其他处相反

- 位置：`design.md:330`（另见 `design.md:285`、`design.md:318` 为相反写法）。
- 原文：“已外部化的引用条目不能再次外部化（得到 `UnknownMaterial`）”。
- 违反标准：R22 前后一致、R23 示例与代码一致；common.md“证据与结论矛盾”。
- 反例：`contract.rs:807-808` 定义 `NotExternalizable(MaterialId)`；`minimal.rs:1166` 对非文本条目返回 `NotExternalizable(target)`；`probes.rs:158-164` 断言对已是引用的条目再次 `externalize` 得到 `ContextError::NotExternalizable(input_entry)`。设计正文 L285 与 L318 也写“非文本或已是引用的条目返回 `NotExternalizable`”。按 L330 编写的调用方会匹配 `UnknownMaterial` 分支，永远走不到实际返回的变体。这是冻结产物内部对同一操作错误的两种互斥承诺，调用方无法据此写出正确代码。
- 修改建议：把 L330 改为“得到 `NotExternalizable`”，并说明 `UnknownMaterial` 只指目标条目不存在。

### B2 角色使用方代码的覆盖声明与实际代码和需求角色表不符

- 位置：`design.md:17-23`，对照 `contract-verification/AGENT-004-context/tests/caller_roles.rs`、`requirements.md:11-17`。
- 原文：应用调用方“覆盖 F01-S1、F03、F04、F05、F06”；指令与资料提供方“覆盖 F01-S2、F01-S3、F07”；工具提供方“覆盖 F02、F04”。
- 违反标准：R2 每个角色的使用方代码覆盖其全部决策场景；common.md“范围虚报”。
- 反例：
  1. 应用调用方代码（`caller_roles.rs:9-35`）只调用 `assemble`、`retry`、`record_model_error`、`switch_model`、`cancel`、`submit_runtime_input`、`change_model_selection`、`report_late_result`、`budget_report`，没有调用 `apply_projection`、`externalize`、`read_externalized`，即 F03、F04 的应用调用方路径（需求 `requirements.md:11` 列出“回读外部化内容”等）并未出现在该角色代码中；同时需求角色表给应用调用方的是 F01—F07，设计声明却遗漏 F02、F07。
  2. 指令与资料提供方（`caller_roles.rs:58-70`）只读自身来源与组装结果，未涉及 F03（需求 `requirements.md:12` 给该角色 F01、F03），设计却声明覆盖 F07。
  3. 工具提供方（`caller_roles.rs:120-141`）未涉及 F03 的损失或修订读取（需求 `requirements.md:14` 给该角色 F02、F03、F04），设计声明遗漏 F03。
  此外 `caller_roles.rs:26` 调用 `switch_model(assembled.step, "narrow")`，而该测试的模型桩只注册了 `base`，这次调用实际走失败分支，角色代码并未演示成功切换的读取路径。覆盖声明是 R2 的判定依据，声明与代码不符会让“每角色决策场景均有使用方代码”的检查失去意义。
- 修改建议：按需求角色表逐项重写覆盖声明；为应用调用方补 `apply_projection`、`externalize`、`read_externalized` 与 F02、F07 的读取，为指令与资料提供方补 F03 读取或删去 F07 声明，为工具提供方补 F03；`switch_model` 用例注册目标模型或改用真实注册名，使成功与失败两条路径都出现在代码中。

### B3 DQ9 来源对照的证据条目与主张不相关，且遗漏直接证据

- 位置：`design.md:180`（DQ9 模型切换，另见 `design.md:182`）。
- 原文：“来源把模型切换、压缩与能力转换分开处理（E10、E20、E23、E25）”。
- 违反标准：R5 每个 DQ 完成来源对照并核对证据相符；common.md“证据与结论矛盾”。
- 反例：`evidence.md` 中 E10 是 Codex StepContext 与重试，E20 是 OpenCode 组装与声明，E23 是 Pi Agent 投影链，E25 是 Pi Agent 投影操作，均不涉及模型切换。直接相关的 E11（Codex 模型切换时压缩旧上下文、处理能力差异）与 E17（DeepSeek 压缩失败保留旧 header/输入）未被引用，而需求 F05 的依据引用了它们。以现有引文，读者无法核对“分开处理”的判断，也无法看出切换失败保留输入这一关键约束的来源。
- 修改建议：将来源对照改引 E11、E17 等切换证据，并按证据实际内容重述“分开处理”；若“分开处理”没有来源支持，改为本质推导并说明依据。

### B4 设计约束 C03、C04 与不变量没有对应的设计需求

- 位置：`design.md:36`（DR8 只对应 C01、C02）、`design.md:288`（不变量）、`design.md:378-379`（C03、C04 只标“未纳入范围”）。
- 原文：DR8“（C01、C02）”；C03 行“未纳入范围”；C04 行“未纳入范围”。
- 违反标准：R3 每个需求、约束与不变量都有对应设计需求，每个 DQ 说明服务的需求、验收标准与硬约束。
- 反例：设计声称遵守 C01—C04（`design.md:9`），但 DR1—DR8 没有一条对应 C03（范围排除：不涉及 Loop、Session、Tools 执行框架、Runtime 或 Provider 协议）或 C04（不写量化承诺）。L288 的 9 条不变量（已发出尝试不可改写、每次投影恰好一条损失记录等）也没有被任何 DR 或 DQ 承载为设计需求，只在正文断言。下游实现无法从设计需求清单判定哪些约束属于必须守住的红线，也无法追溯不变量由哪条 DR 验收。同类问题在 AGENT-006 审查中已作为阻断项处理。
- 修改建议：新增或扩展 DR 覆盖 C03、C04（例如“范围边界：不引入 Loop、Session 执行、Runtime 与 Provider 协议依赖”和“不产生量化承诺：估算、投影与压缩只定义口径与不变量”），并把不变量归入相应 DR 或单列一条设计需求并关联验收场景。

### B5 R18 自检声称“无等待与期限语义”，与可阻塞端口及无期限的调用方操作矛盾

- 位置：`design.md:341`；对照 `contract.rs:9`、`design.md:66-74`（DQ1 后果与风险）、`design.md:227`（DQ12）。
- 原文：“R18 完成点与期限：全部操作同步返回（DQ1），无等待与期限语义；完成的含义是记录已写入实例内。`read_externalized` 不承诺等待存储方，直接返回存储方报告。”
- 违反标准：R18 完成点与期限（等待、取消、关闭、恢复：谁给期限、如何结束、如何升级、终态、哪些不承诺）；R22 前后一致。
- 反例：契约头注释 `contract.rs:9` 写“端口方法允许阻塞（网络、磁盘）”，DQ1 也承认“提供方实现若需异步 I/O，须在实现内部桥接”。因此 `assemble`、`retry`、`switch_model`、`externalize`、`read_externalized` 在同步调用中可能无限期阻塞在提供方或存储方；调用方拿不到期限参数、没有可用的取消入口（`cancel` 只把 `Prepared` 改为 `Cancelled`，不能中断在途调用），也没有任何终态或升级路径。设计一方面承认端口可阻塞，另一方面在 R18 自检中声明“无等待与期限语义”“不承诺等待存储方”，等于把一个真实存在的等待风险从契约承诺中抹去。按 R18 要求，设计应明确谁给期限（当前：无人给）、如何结束（仅由端口返回）、哪些不承诺（不承诺超时、不承诺中断在途调用）。
- 修改建议：删除“无等待与期限语义”的表述；在契约走查与 DQ1/DQ12 后果中写明调用方操作可能因端口阻塞而等待，契约不提供超时、中断或取消在途调用，超时与取消由调用方在端口实现内处理；若需要期限语义，则在契约中加入明确参数并纳入探针。

## 建议项

1. `design.md:82`（DQ2 来源对照）引 E15、E25 作为“区分调用方与观察者角色”的来源，但观察者角色的直接证据在 `synthesis.md` 中列为 E5、E12、E18、E22、E27；建议改引并重述。
2. `design.md:340`（R16 自检）称“无 Port/Adapter/Queue 命名”，但公开组合函数为 `context(ports: ContextPorts)`、类型名为 `ContextPorts`；建议改名或修正自检措辞。
3. `design.md:277`、`contract.rs` 中 `ExternalizeFallback` 与 `InlineFallback` 变体一一对应（`InlineRetained`/`RetainInline`、`Unavailable`）；建议合并为一种类型，避免同一选择两个名字。
4. `design.md:285` 用 `Boundary` 表示 `SwitchRecord.old_model_compression` 的旧模型压缩步骤位置，而 `Boundary` 在别处表示生效边界；建议改名为独立的步骤定位类型或注释说明语义。
5. `design.md:318` 对 `switch_model` 失败的解释“`old_model_compression == None` 表示旧模型压缩失败”在 `to == None`（目标模型不可用）时也成立，调用方无法区分两种失败；DQ9 后果段已承认二者共用失败结果，建议补充区分字段或修正说明。
6. `change_model_selection` 与 `AssembleRequest.model` 的优先级未在契约走查中说明，最简实现（`minimal.rs:626-629`）让挂起的选择覆盖请求模型；建议写明并加探针。
7. `BudgetConfig.max_estimated_tokens` 在设计中只出现于类型，未说明其可观察后果与与 `LimitEntry`/`LimitKind` 的关系；建议补一句后果或移除。
8. `SwitchRecord.pending_input_retained: bool` 在失败路径恒为 true、成功路径恒为 false，与结果变体重复；建议说明其存在理由或改用更具体的含义。
9. `AttemptOutcome::Prepared` 作为“完成点”的语义在 R18 中只写“记录已写入实例内”，未说明 Prepared 尝试是否算已完成、后续错误报告是否改写终态；建议在契约走查中写明终态集合。
10. `design-overview.excalidraw.md` 中 `externalize → ExternalizedReference / Failed(fallback)` 与契约返回 `ExternalizeOutcome::Stored { reference }` / `Failed { fallback }` 不一致，且未画出 `read_externalized`、`record_model_error` 等操作；建议同步。
11. `design.md:320` 称“提供方须提供稳定的 `MaterialId`”，但 `contract.rs:21` 与 `minimal.rs` 中当前输入、运行中输入、迟到结果的 `MaterialId` 由核心分配；建议区分来源材料与调用方提交材料的 ID 归属。
12. 候选比较段落（如 `design.md:181`、`design.md:194`）未逐条标注依据属于需求、来源事实、本质推导还是假设，也基本不引用使用方代码；R6 要求比较以使用方代码与契约质量进行，建议在比较中标注依据类型并引用对应角色代码。
13. 角色代码 `caller_roles.rs:87-99`、`120-141` 硬编码尝试序号 1 与 `MaterialId(1)`，只演示单个实例的固定路径；建议改为从 `current_attempt`/组装结果取得序号，演示更接近真实调用方的写法。
14. `contract.rs` 中 `InstructionSource` 与 `MaterialSource` 分成两个 trait，但来源笔记未给出二者由不同实现者实现的证据，且角色代码由同一对象实现二者；建议说明拆分的实际依据或合并。
15. 契约头注释 `contract.rs:888` 说明未知引用与读取失败都返回 `ReadFailed`，设计走查（`design.md:318`）已提及，但未说明调用方如何区分两者（按需求可区分失效类别与读取失败，不要求区分未知引用）；建议在契约注释中写明调用方不应依赖区分。

## 可执行证据

- `cargo test -p agent004-context-contract --locked`：通过。`caller_roles` 1 个通过，`probes` 14 个通过，`use_cases` 57 个通过，0 失败。与 `design.md:360-361`、`README.md` 记录一致。
- `cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings`：退出码 0，无警告。与记录一致。
- `cargo fmt --all -- --check`：退出码 0。与记录一致。
- `./target/debug/research-workflow check --topic AGENT-004-CONTEXT-REQUIREMENTS`：`result: ok`，`diagnostics: []`；requirements revision 9 与 design revision 1 均为冻结状态。与记录一致。
- 场景编号核对：`use_cases.rs` 57 个用例名中的场景编号与 `requirements.md` 57 个判定场景完全一致，缺失 0、多余 0。
- 公开契约项核对：`contract.rs` 的公开类型与 `ContextCaller`/`ContextObserver`/`ProviderView` 方法均在 `design.md` 中出现。
- 变异检查：未复现。`mutation-check.sh` 共 17 项变异，脚本会临时改写 `contract-verification/AGENT-004-context/src/minimal.rs`，不在本次允许运行的命令清单内，且审查者不得修改除本文件外的任何文件；仅静态核对 17 个锚点在 `minimal.rs` 中各出现一次。`contract-review.md` 同样记录了该脚本未复现，设计“全部被用例发现”的结论本次未经执行验证。

阻断项总数：5
建议项总数：15

## 第二轮复核

- 复核对象：`design.md`（冻结，revision 2，sha256 `73ebee0cda5021a633f0c68a10ec560c8c95c3278453ee269067d2d31449e7be`）、`design-revisions.md`、`contract-verification/AGENT-004-context/tests/caller_roles.rs`、`src/contract.rs`；`research-workflow check` 显示 design revision 2 已冻结、`record-review-design-1-resolved` 记录 blocking 5 / resolved 5，机械检查通过。
- 依据同第一轮：`common.md`、`design-process.md`、`design-contract.md`。

### 第一轮阻断项状态

| 编号 | 状态 | 核对依据 |
| --- | --- | --- |
| B1 重复外部化错误写成 `UnknownMaterial` | 已解决 | `design.md:333` 改为“得到 `NotExternalizable`；`UnknownMaterial` 只表示目标条目不在当前尝试中”，与 `design.md:288`、`design.md:321`、`contract.rs` 的 `NotExternalizable` 及 `probes.rs:158-164` 一致。 |
| B2 角色代码覆盖声明虚报 | 已解决 | `design.md:17-23` 按需求角色表改写：应用调用方覆盖 F01—F07，指令与资料提供方 F01、F03，历史提供方 F03、F05，工具提供方 F02、F03、F04，模型与 Provider F01、F05，存储方注明不在需求角色表。`caller_roles.rs` 对应补齐：应用调用方调用 `apply_projection`、`externalize`、`read_externalized`、`revision_records`、`tool_snapshot`、`loss_records`、`context`、`attempt`、`attempts`、`raw_facts`、`activity_history`、`budget_report`，测试模型桩注册 `base` 与 `narrow`，`switch_model` 走成功路径；指令与资料提供方读 `loss_records` 与自己的可见条目并去掉 F07；历史提供方读历史投影与 `HistoryBoundary`；工具提供方读 `loss_records` 并以 `match` 处理成功、失败、错误三分支。声明与代码一致。 |
| B3 DQ9 来源对照引文不相关 | 已解决 | `design.md:183` 改引 E11、E17，并明写 E10、E20、E23、E25 不直接涉及模型切换；`evidence.md:31`、`evidence.md:37` 中 E11、E17 内容与“切换先压缩旧上下文、能力差异改变投影”“压缩失败保留旧请求头与已领取输入”相符。 |
| B4 C03、C04 与不变量缺少设计需求 | 已解决 | `design.md:37-39` 新增 DR9（C03）、DR10（C04）、DR11（不变量）；`design.md:291` 不变量段标注（DR11）；`design.md:382-383` 覆盖表 C03、C04 行指向 DR9、DR10。 |
| B5 R18“无等待与期限语义”矛盾 | 已解决 | `design.md:345` 改写为端口可能阻塞、期限由调用方或端口实现决定、契约不提供期限参数/超时/中断/取消在途调用、`cancel` 不中断在途调用、`read_externalized` 不重试、不承诺端口返回时限，并写明 `Prepared` 与终态变更途径；`contract.rs:13` 同步；`design.md:76`（DQ1 后果）同步。 |

### 新阻断项

无。

### 第二轮新增建议项

1. `design.md:39`（DR11）未包含 `design.md:291` 不变量中的两项：“`Boundary.attempt` 与 `AttemptRecord.attempt` 同指尝试序号”与“`ToolSnapshot.attempt` 标明来源”。建议并入 DR11 或注明由 R22 自检与哪个用例验收，使 DR11 与不变量段逐条对应。
2. `design.md:85`（DQ2 来源对照）引 E5、E12、E18、E22、E27 说明“区分调用方与观察者角色”，但这五条记录的是各来源的评价实践、观察失败与计量口径，并非独立的观察者入口；建议改述为“来源区分评价/观察面”，或另找直接证据。
3. `caller_roles.rs:171-182` 与 `caller_roles.rs:48-53` 使用同一 `step` 与 `MaterialId(1)`：应用调用方先外部化成功后，工具提供方的 `externalize` 只走 `Err(NotExternalizable)` 分支，其 `Stored`/`Failed` 分支在本次测试运行中不会被执行；建议各角色使用独立实例或不同材料，使成功、失败、错误三个分支都实际运行。
4. `caller_roles.rs:9-60` 的测试中冲突声明为空，应用调用方“覆盖 F07”只读取了空的 `context.conflicts`，未读取条目的来源、作用域、优先级与信任标注；建议在端口桩加入冲突声明并读取条目标注。
5. `contract.rs:21` 的 `MaterialId` 注释仍写“由提供方给出”，与 `design.md:331`“调用方提交的当前输入、运行中输入与迟到结果的 `MaterialId` 由核心分配”不完全一致；建议在契约注释中区分来源材料与调用方提交材料。
6. `design.md:345` “`read_externalized` 直接返回存储方报告，不重试也不等待”中的“不等待”与同段“端口阻塞时调用方同步等待”字面相抵，建议改为“不额外等待或重试，只返回存储方报告”。
7. 第一轮建议项中图标签同步（`design-overview.excalidraw.md` 的 `externalize` 返回标签）、`InlineFallback` 与 `ExternalizeFallback` 合并、`pending_input_retained`、`BudgetConfig.max_estimated_tokens` 后果、候选比较依据标注、`InstructionSource`/`MaterialSource` 拆分依据等仍未处理，作者已在 `design-revisions.md:67` 登记留待实现阶段或后续修订。

### 可执行证据（第二轮）

- `cargo test -p agent004-context-contract --locked`：通过。`caller_roles` 1 个、`probes` 14 个、`use_cases` 57 个全部通过，0 失败。与 `design.md:364-365` 及 `design-revisions.md:69` 记录一致。
- `cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings`：退出码 0，无警告。与记录一致。
- `cargo fmt --all -- --check`：退出码 0。与记录一致。
- `./target/debug/research-workflow check --topic AGENT-004-CONTEXT-REQUIREMENTS`：`result: ok`，`diagnostics: []`；design.md revision 2 已冻结，review 记录 blocking 5 / resolved 5。
- 变异检查：未复现，原因同第一轮（脚本改写 `minimal.rs`，不在允许命令内且审查者不得修改产物文件）。

### 第二轮结论

通过。第一轮 5 项阻断全部解决，未发现新的阻断项；新增建议项 7 项（其中第 7 项为第一轮遗留建议的汇总），均不阻断。

第二轮阻断项总数：0
第二轮建议项总数：7
