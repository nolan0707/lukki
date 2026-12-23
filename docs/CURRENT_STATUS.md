# 当前状态

更新时间：2026-12-23

## 当前阶段

研究工作流已按规范版本 5 推进，AGENT-003-TOOLS-REQUIREMENTS 与 AGENT-006-SDK-REQUIREMENTS 均已迁移到 v5。

- 规范 v4 新增“领域模型”一节与模板；方案设计阶段补入“契约验证”章节与独立的契约验证代码目录。v5 进一步规定：需求判定场景只判定本需求的可观察结果，不引用其他需求的场景编号；修正阻断项前先做全量对照自查（逐项需求列“分支—场景”和“角色—字段—场景”矩阵）；独立审查之前先运行工具检查，工具能判定的结构与关联一致性由工具核对，审查者只按 rubric 判定语义质量，不再把工具能检查的关联缺口列为阻断项。
- `tools/research-workflow` 同步到规范版本 5：`check` 新增三条关联规则 `REQUIREMENT_SCENARIO_CROSS_REF`（场景编号跨需求引用）、`REQUIREMENT_ROLE_TABLE_MISMATCH`（角色表与需求“适用对象”不一致）、`REQUIREMENT_TRACE_MISMATCH`（问题—需求追踪与需求“依据”不一致）；`migrate` 把旧规范版本状态更新到 v5 并留下记录。

- 文档结构重构（2026-12-21）：`docs/WORKFLOW.md` 收敛为跨阶段核心规范，版本行修正为 5；阶段细则拆到 `docs/workflow/`（按阶段加载）；验收 rubric 独立到 `docs/rubrics/`，由独立审查者按所审产物加载（`common.md` 加阶段 rubric，契约评审只加载 `design-contract.md`）；Obsidian 文档维护与中文润色流程移到 `docs/tooling/document-maintenance.md`。模板、`CLAUDE.md`、`README.md`、`docs/topics/README.md`、`.claude/agents/`、项目 Skill 与 `docs/tooling/research-workflow/` 的引用已同步，`docs/tooling/research-workflow/design.md` 的 `workflow_version` 修正为 5。

## AGENT-001-AGENT-LOOP-REQUIREMENTS

权威状态见 `docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/state/`（revision 33，阶段“方案设计中”，规范版本 5），这里只记进展：

- 按 v5 从方向开始：方向与边界已确认（`confirm-direction-1`，revision 3），五份旧 Loop 笔记中指向旧研究计划的链接已改为指向 `direction.md`。
- 取证索引 `evidence.md` 已冻结到第 2 版（`freeze-evidence-2`，revision 17）：五个来源（claude-code、codex、deepseek-harness、opencode、pi-agent），事实条目 E1—E49。第 2 版修正 E2、E6 的小节名，补 E36 中 OpenCode 持久化 Runner“结算未完成工具”，拆分 E41 的 prepareNextTurn 与 prepareRequest，新增 E49 OpenCode Turn 定义。Claude Code 无公开 Loop 源码，只来自公开文档与文章。
- 问题校准 `questions.md` 已冻结到第 3 版（`freeze-questions-3`，revision 19）：P01—P07。P04 经两轮审查修正长度截断口径（通用 Loop 不执行工具，OpenCode 持久化 Runner 结算未完成工具并续写）；P05 经第二轮审查修正为重试位置与策略因来源而异。
- 综合 `synthesis.md` 已冻结到第 3 版（`freeze-synthesis-3`，revision 21）：共用领域模型 7 个对象（循环运行、Turn、Step、模型请求尝试、工具调用批次、循环事件、待处理输入），6 类归并角色，问题域与解决方案域候选机制表，两域评价框架与未决问题。
- 综合第一轮独立审查（`review-round1.md`）阻断 3 项（失败/废弃尝试与 E21 相反、长度截断口径与证据相反、DeepSeek 交互方虚构）与建议 10 项已处理；第二轮独立审查（`review-round2.md`）阻断 3 项（待处理输入持有方与 E39 相反、重试候选与 E12/E35 相反、“长度上限不执行工具”对 OpenCode 持久化 Runner 过度概括）与建议 17 项已处理；第三轮独立审查（`review.md`）通过，阻断 0，建议 11 项留待确认时决定，已 `record-review-synthesis-3` 并冻结审查记录（`freeze-review-1`，revision 24）。
- 已推进到需求基线（`advance-requirements-1`，revision 25）。需求基线 `requirements.md` 第 1 版冻结后，第一轮独立需求审查（`requirements-review.md`）阻断 7 项（F02 输入分支矛盾与观察主体、F04 无效调用与取消分支、F05 长度上限终态与 E42 矛盾、F03/F07 观察主体超出角色表）与建议 12 项已处理，重新冻结为第 2 版（`freeze-requirements-2`，revision 28）。第二轮独立需求审查（`requirements-review-round2.md`）阻断 5 项（Turn 零 Step 分支、F04 无效调用与工具执行方矛盾、F03 模型提供方范围、F02 观察主体、F05 整批 terminate）与建议 12 项已处理，重新冻结为第 3 版（`freeze-requirements-3`，revision 30，sha256 `4859c803349becfd5c5938a603a2a917319dd60d7338213332ac4ceb4b397bf0`）。第三轮独立需求审查（`requirements-review-round3.md`）阻断 0，建议 11 项留待确认时决定，已 `record-review-requirements-3`（revision 31），需求基线已由用户确认（`confirm-requirements-1`，revision 32），已推进到方案设计阶段（`advance-design-1`，revision 33）。方案设计正文 `design.md` 已完成并冻结到第 37 版（`freeze-design-4`，revision 37）：使用方代码六类角色、DR1—DR14、DQ1—DQ13、领域模型与对外契约、契约走查、自检、两张总体图（`design-system.excalidraw.*`、`design-overview.excalidraw.*`）、未解决限制与可推翻断言。契约验证代码在 `contract-verification/AGENT-001-loop/`：契约骨架、最简实现、端口桩、使用方代码、40 个场景用例、12 个探针用例（共 53 个测试通过）、9 项变异全部被发现。契约评审七轮，第七轮通过（`contract-review-round7.md`）；第 9 步独立设计审查三轮，第三轮通过（`design-review-round3.md`，已 `record-review-design-3`，revision 38）。等待用户确认设计。

## AGENT-003-TOOLS-REQUIREMENTS

权威状态见 `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/state/`（revision 115，阶段“方案设计中”，规范版本 5），这里只记进展：

- 方向、取证、问题校准（P01—P10）、综合第 8 版、需求基线第 12 版（revision 106，用户已确认）已冻结。设计阶段此前推进到 revision 92 的旧契约（四个能力 trait + `Roles`）已整体废弃，不再保留。
- 已按需求基线第 12 版重写 `design.md`：使用方代码（八类角色）、设计要求 DR1—DR20、设计问题 DQ1—DQ14、决策记录、领域模型与对外契约（具体类型 `Tools`、`ToolOffer`、`CallHandle`、`CallBatch`、`Outcome`、`CallFact`、`ExecutionContext` 与端口 trait）、状态与终态、关键流程、不变量 I1—I12、契约走查、需求覆盖、外部依赖、未解决限制、后续待办，以及对 revision 92、108、109、110 审查意见的逐条回应。设计已冻结到 revision 111（`design-freeze-18`）。
- 设计总图 `design-overview.excalidraw.md` 已按新契约重画（146 个元素，旧四 trait 与 `Roles` 元素已移除）。
- 契约验证 crate：`contract.rs`、`minimal.rs`、`stubs.rs`；场景用例 80 个覆盖 F01—F13、N01—N03 的全部判定场景，探针用例 26 个，全部通过。用例暴露并回改的问题（回改设计与修正最简实现/桩来源）记录在设计的“用例暴露并回改的问题”。
- 独立审查已进行三轮（revision 108、109、110）：revision 108 的 7 项阻断项与 revision 109 的 2 项阻断项均已闭环；剩余阻断项“变异检查运行结果未记录”已由用户运行 `mutation-check.sh` 闭环（16 项变异全部被发现：13 项用例失败、3 项挂住由看门狗终止），结果已补入设计。
- 第四轮独立审查（revision 112）结论：剩余阻断项 0、建议项 0；已 `record-review`。`check` 通过，等待用户确认设计。审查记录在 `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design-review.md`。

## AGENT-006-SDK-REQUIREMENTS

权威状态见 `docs/topics/AGENT-006-SDK-REQUIREMENTS/state/`（revision 72，阶段“方案设计中”，规范版本 5），这里只记进展：

- 方向、取证（第 2 版，补入 Rust 标准库与 API Guidelines 来源 `rust-std`）、问题校准、综合、证伪审查已冻结。用户在设计确认关卡提出三点意见后回溯到取证阶段，补证后沿上游重新冻结；研究者曾把第 3 点误判为与需求 F07-S4 冲突，用户更正后保持需求文本不变并重新确认。
- 需求基线第 9 版（revision 65 冻结，`freeze-requirements-9`）经第八轮独立审查通过后，用户已确认作为设计输入（revision 66，`confirm-requirements-4`）；共 97 个判定场景。
- 方案设计 `design.md` 已按第十一轮阻断项 B24—B28 与建议项修订，并补齐需求基线第 9 版新增的 28 个判定场景：`Outcome::Cancelled` 带 `reason`，`SdkError` 增加结构化 `code`/`correlation`，`ExtensionState` 增加 `Failed`，`RejectedKind` 增加 `Unsupported`，`RawEventKind` 增加 `InvalidInteractionRequest`（SDK 以错误结果结算关联输入）；同步最简实现、桩、契约验证用例、使用方代码与追踪表。设计已重新冻结到 revision 70（`design-freeze-8`，`design.md` revision 8）：第十二轮阻断项 B29—B32 与建议项已处理；正式设计正文与修订/评审记录拆分，`design.md` 只保留正式设计与当前状态，契约评审修改、使用方代码改动与各轮审查回应移到 `design-revisions.md`。第十三轮阻断项 B33（两张图的 `Engine` 签名同步为 `open(conversation, events)`、`resume(conversation, events, timeout)`、`shutdown(grace)`）与建议项 S54—S59 已处理，S60 维持前轮已接受写法；按用户意见把 DQ14 移到 DQ13 之后并合并重复的“外部依赖”小节。拆分原则已写入 `docs/workflow/design.md`“设计正文与修订记录分离”，并同步模板、`docs/workflow/contract-verification.md` 与 `docs/WORKFLOW.md`。
- 设计第十一轮独立审查（对象为 revision 56 旧冻结版，`design-review-round11.md`）不通过，阻断项 B24—B28 已在上条修订中处理，建议项 S42—S48 已回应。第十二轮独立审查（对象为 revision 68 冻结版，`design-review-round12.md`）不通过，阻断项 B29—B32 已处理；第十三轮独立审查（对象为 revision 69 冻结版，`design-review-round13.md`）不通过，阻断项 B33 与建议项已在上条修订中处理并 `record-review`；第十四轮独立审查（对象为 revision 70 冻结版，`design-review-round14.md`）通过，阻断项 0、建议项 S61—S63（图源缺一条脚注与一字差异、正文含“（S49）”编号、修订文件笔误“F05-S4—S06”），已 `record-review`；设计待用户确认。
- 契约验证 crate（`contract-verification/AGENT-006-sdk/`）：场景用例 112 个（97 个判定场景 + 15 个补充约束）、探针用例 21 个、使用方代码 2 个文件（`caller_e2e.rs` 1 个函数、`caller_roles.rs` 7 个函数）；`mutation-check.sh` 46 项变异，全部被发现。

## AGENT-002-SESSION-REQUIREMENTS

权威状态见 `docs/topics/AGENT-002-SESSION-REQUIREMENTS/state/`（revision 52，阶段“方案设计中”，规范版本 5），这里只记进展：

- 方向与边界已确认；取证索引 E1—E28（`evidence.md` 第 2 版）、问题校准 P01—P09（第 2 版）、综合第 3 版、证伪审查 `review.md` 第 1 版已冻结。
- 综合经过三轮独立审查：第一轮 4 项阻断项（证据索引断链、写者所有权表述无依据、交互方遗漏、需求方向机制冒充）与第二轮 1 项阻断项（分支证据残留）均已闭环；第三轮阻断项 0，建议项 3（两处证据链接范围、Claude Code rewind 未登记、个别措辞）未处理。
- 需求基线 `requirements.md` 第 6 版已冻结（`freeze-requirements-6`，revision 46）：角色表含应用调用方、观察与记录方、并发访问方、运行组件；需求 F01—F09、设计约束 C01—C04、问题—需求追踪与未纳入事项。独立审查前五轮阻断项（8、5、5、4、4 项）均已闭环；第六轮审查（`requirements-review-round6.md`）阻断项 0、建议项 10（F02“另行处理”分支处置差别、F06 前提跨主机表述与证据不一致、F09-S7 迟到写入通道、F02“生效位置”措辞、F03 第 2 条角色归属、F04 类别粒度、F01-S2 句柄失效观察通道等）未处理。需求基线已由用户确认（`confirm-requirements-1`，revision 48）并进入方案设计阶段。
- 方案设计 `design.md` 已冻结到 revision 2（`freeze-design-2`，revision 51）：四个角色使用方代码、15 个设计问题 DQ1—DQ15、领域模型与契约走查、两张 Excalidraw 图、契约验证（场景用例 79 个、探针用例 14 个、使用方代码 4 段通过；`mutation-check.sh` 14 项全部被发现）。契约评审四轮完成，第三、四轮阻断项 0 项。
- 设计独立审查第一轮（`design-review.md`）阻断 6 项（B1 来源证据、B2 多个 DQ 来源对照与采用/调整/拒绝标注、B3 依赖隔离声明与代码不符、B4 `WriteFailed` 含不可达的刷写失败通道、B5 后果与风险缺风险、B6 `RestoreScope::HistoryOnly` 后果与恢复期限未写明）与建议 11 项已处理：`SessionStorage` 拆成五个原子能力 trait 后最简实现各路径按职责持有原子 trait 对象；`WriteError::WriteFailed` 删去刷写失败；15 个 DQ 重写来源对照并补后果与风险；`HistoryOnly` 明确按默认内存配置运行且不持久化并新增探针；记录在 `design-revisions.md`。已重新冻结并送第二轮独立设计审查。
- 设计独立审查第二轮（`design-review-round2.md`，对象为 revision 2 冻结版）阻断项 0、建议项 10，满足方案设计交接条件并已 `record-review`；设计待用户确认。建议项（R19 措辞精确化、`FactKind::ProjectionChanged` 无写入路径、两张图名称差异、完成词与不可用类别命名、`reader`/`completion` 注释、`HandleSeparately` 义务、阻塞操作期限注释、领域模型边界类型、使用方代码场景标注、DQ4 后果措辞）未处理，可在确认时决定。

## AGENT-004-CONTEXT-REQUIREMENTS

权威状态见 `docs/topics/AGENT-004-CONTEXT-REQUIREMENTS/state/`（revision 54，阶段“方案设计中”，规范版本 5），这里只记进展：

- 按 v5 从方向重新开始：方向与边界已确认（`confirm-direction-1`）；取证索引 E1—E27（`evidence.md` 第 1 版）、问题校准 P01—P08（`questions.md` 第 1 版）、综合（`synthesis.md` 第 1 版）与证伪审查（`review.md` 第 1 版，阻断 0、建议 7 未处理）已冻结。综合审查的 7 项建议未回溯处理。
- 需求基线 `requirements.md` 第 9 版已冻结（`freeze-requirements-9`，revision 45，sha256 `16a2023a3ee8143c35cc1cb2a4fe38ae6f8610ad6ed615f46a317394f859856f`）：角色表含应用调用方、指令与资料提供方、历史提供方、工具提供方、模型与 Provider、外部内容存储方、观察与评价方；需求 F01—F07、设计约束 C01—C04、问题—需求追踪与未纳入事项。独立审查九轮，前八轮阻断项（12、3、3、5、1、3、2、1 项）均已闭环；第九轮审查（`requirements-review-round9.md`）阻断项 0、建议项 8 未处理。`check` 通过，需求基线已由用户确认（`confirm-requirements-1`，revision 48）。
- 方案设计 `design.md` 已冻结到 revision 2（`freeze-design-2`，revision 53）：13 个规定小节加“可被推翻的断言与验证场景”，DQ1—DQ13 每项七个字段，领域模型表、契约走查与契约质量自检，两张 Excalidraw 图（`design-system`、`design-overview`）。契约验证目录 `contract-verification/AGENT-004-context/`：契约骨架、最简实现、端口桩、使用方代码 7 个角色、场景用例 57 个（F01—F07 全部判定场景）、探针用例 14 个、变异检查 17 项全部被发现；`cargo test`、fmt、clippy 与 `research-workflow check` 通过。
- 契约评审三轮（`contract-review.md`）：第一轮阻断 10 项、第二轮新增阻断 1 项均已闭环，第三轮通过（阻断 0），剩余建议项留待实现阶段。
- 设计独立审查两轮（`design-review.md`）：第一轮阻断 5 项（调用方义务错误名、使用方代码覆盖声明、DQ9 来源对照、C03/C04 与不变量缺设计需求、R18 自检与阻塞端口矛盾）已修订并重新冻结；第二轮复核通过（阻断 0，新增建议 7 项留待实现阶段），已 `record-review-design-2`。设计待用户确认。

## AGENT-005-RUNTIME-REQUIREMENTS

权威状态见 `docs/topics/AGENT-005-RUNTIME-REQUIREMENTS/state/`（revision 38，阶段“方案设计中”，规范版本 5），这里只记进展：

- 按 v5 从方向重新开始：方向与边界已确认（`confirm-direction-1`）。取证索引 `evidence.md` 第 1 版已冻结（`freeze-evidence-1`），登记五个来源：claude-code、codex、deepseek-harness、opencode、pi-agent，事实条目 E1—E41。五份 `agent-runtime.md` 笔记里指向旧研究计划的链接已改为指向 `direction.md`。
- 问题校准 `questions.md` 第 1 版已冻结（`freeze-questions-1`，revision 7）：P01—P08 共八个正式问题。
- 综合 `synthesis.md` 第 1 版已冻结（`freeze-synthesis-1`，revision 9）：共用领域模型 10 个对象、7 个归并角色、10 个场景、问题域与解决方案域候选机制表、两域评价框架 M01—M08、追踪与后续待办。`check` 通过。综合独立审查完成（`review.md`）：阻断项 1（交互请求超时结算无来源证据且与 OpenCode、DeepSeek Harness 笔记矛盾）已处理，建议项 9 一并处理；`synthesis.md` 重新冻结到 revision 2（`freeze-synthesis-2`），审查记录已冻结（`freeze-review-1`），已推进到需求基线阶段（`advance-requirements-1`，revision 16）。
- 需求基线 `requirements.md` 第 1 版已冻结（`freeze-requirements-1`，revision 17）：角色表 7 类角色，需求 F01—F08、设计约束 C01—C04、问题—需求追踪与未纳入事项；第一轮独立审查（`requirements-review.md`）阻断项 6（F05 限定与 E25 矛盾、F04 后代分支无场景且 E34 不含该事实、F06 补充输入标识与超时分支、F03 应用调用方无事件读取操作、F08 使用不在角色表的“组装方”且写设计性质、F03/F07 重复与迟到标注及积压报告无来源支持）与建议项 10 已处理：F07 改为多写者与清理期输入，慢消费者背压移入未纳入事项，角色表与适用对象同步调整。`requirements.md` 重新冻结到 revision 2（`freeze-requirements-2`）。第二轮独立审查（`requirements-review-round2.md`）第一轮阻断项全部闭环，新增阻断项 4（F02/F05/F08/F06 分支与观察者缺场景、F06 分别结算未写观察主体、F01/F04/F08 依据缺 E26/E36/E15 而 E15 挂在无对应结果的 F07、角色表残留背压与 F05 观察错位）与建议项 8 已处理；`requirements.md` 重新冻结到 revision 3（`freeze-requirements-3`）。第三轮独立审查（`requirements-review-round3.md`）第二轮阻断项全部闭环，新增阻断项 2（F05 历史不可读分支无场景、F08 “不影响新实例”未写观察主体）与建议项 7 已处理；`requirements.md` 重新冻结到 revision 4（`freeze-requirements-4`）。第四轮独立审查（`requirements-review-round4.md`）第三轮阻断项全部闭环，新增阻断项 1（F02-S4 以容量条件替代“实现只串行”分支）与建议项 7 已处理；`requirements.md` 重新冻结到 revision 5（`freeze-requirements-5`，sha256 `5ca3fdd372d859c9d98ab5ba3dc067990e91debcbd43783b88016d424272b3e6`）。第五轮独立审查（`requirements-review-round5.md`）阻断项 0、建议项 6（留待确认时决定），已 `record-review-requirements-5`（revision 30）。需求基线已由用户确认（`confirm-requirements-1`，revision 31），已推进到方案设计阶段（`advance-design-1`，revision 32）。
- 方案设计 `design.md` 已冻结到 revision 3（`freeze-design-3`，revision 37，sha256 `daf1bc6f66fbc1591c38ef6809912dd970ef66d7c08719444b7e3483a2e81916`）：七个角色使用方代码、DR1—DR13、DQ1—DQ13、领域模型与对外契约、两张 Excalidraw 图、契约验证。契约验证 crate：场景用例 37 个、探针用例 14 个、使用方代码 1 个角色测试函数（七个角色函数）、变异检查 24 项全部被发现。契约评审三轮，第三轮通过。
- 方案设计独立审查三轮：第一轮阻断 3 项（来源对照证据编号错配、`RunReporter` 归属矛盾、角色代码覆盖虚报）与建议 7 项、第二轮阻断 1 项（正文使用方代码未同步）与建议 3 项均已处理；第三轮通过，阻断 0，建议 2 项（设计总图 tx00071 的机制措辞、对外能力列表漏列 `input_origin`）留待确认时决定；已 `record-review-design-3`（revision 38）。设计待用户确认。

## 下一步

0. AGENT-005 方案设计已通过第三轮独立审查（阻断项 0），待用户确认设计；确认后迁移到验证阶段。

1. AGENT-004 方案设计（revision 2 冻结，两轮独立设计审查通过、三轮契约评审通过）待用户确认；确认后迁移到验证阶段。

1. AGENT-002 设计已通过第二轮独立审查（阻断项 0），待用户确认设计；确认后迁移到验证阶段。
2. AGENT-006 设计（revision 70 冻结，第十四轮审查通过）待送用户确认；建议项 S61—S63 可在确认时决定是否一并处理。
3. AGENT-003 设计（冻结于 revision 112 的 `design.md`，已迁移到 v5）待送用户确认。
4. 用户确认设计后进入验证阶段；其余专题按规范 v5 从方向与边界重新调研。

## 已验证

- `cargo fmt --all -- --check`、`cargo check --workspace --all-targets --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 通过（2026-12-21 文档重构后重跑；`probe_parent_settle_cancels_unsettled_child` 首次失败，单测重跑与全量重跑均通过）。
- 文档重构后核对：新增与修改的 Markdown 相对链接全部可解析；`docs/rubrics/` 中 R1—R23 齐全；AGENT-006 `check` 仍只有 `design.md` 的 `ARTIFACT_STALE` 提示。AGENT-003 `check` 在迁移到 v5 后报告 `REQUIREMENT_TRACE_MISMATCH` 与多项 `DESIGN_*` 阻断（本轮未改动该专题）。Obsidian CLI 在本环境无响应，文档改用文件工具写入并读取核对。
- `research-workflow`：工作流测试含三条关联规则正反例通过；AGENT-006 设计重新冻结后 `check` 通过（无诊断）。
- `agent006-sdk-contract`（重新冻结前）：场景用例 112 个（`use_cases_f01_f05` 53、`use_cases_f06_f10` 41、`use_cases_n` 18）、探针 21 个、使用方代码 7 个测试函数与 `caller_e2e` 1 个测试函数全部通过；变异检查 46 项全部被发现；`cargo fmt --all -- --check`、`cargo check --workspace --all-targets --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 通过。
- `agent003-tools-contract`：场景用例 80 个、探针用例 26 个通过；变异检查 16 项全部被发现。

这份文件记录当前进度和下一步。研究阶段、交接契约、确认语义与验收 rubric 见 [`WORKFLOW.md`](WORKFLOW.md)，阶段规划见 [`roadmap.md`](roadmap.md)，架构原因见 [`architecture/adr/README.md`](architecture/adr/README.md)。
