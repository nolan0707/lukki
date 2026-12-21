# 当前状态

更新时间：2026-12-21

## 当前阶段

研究工作流已按规范版本 5 推进，AGENT-003-TOOLS-REQUIREMENTS 与 AGENT-006-SDK-REQUIREMENTS 均已迁移到 v5。

- 规范 v4 新增“领域模型”一节与模板；方案设计阶段补入“契约验证”章节与独立的契约验证代码目录。v5 进一步规定：需求判定场景只判定本需求的可观察结果，不引用其他需求的场景编号；修正阻断项前先做全量对照自查（逐项需求列“分支—场景”和“角色—字段—场景”矩阵）；独立审查之前先运行工具检查，工具能判定的结构与关联一致性由工具核对，审查者只按 rubric 判定语义质量，不再把工具能检查的关联缺口列为阻断项。
- `tools/research-workflow` 同步到规范版本 5：`check` 新增三条关联规则 `REQUIREMENT_SCENARIO_CROSS_REF`（场景编号跨需求引用）、`REQUIREMENT_ROLE_TABLE_MISMATCH`（角色表与需求“适用对象”不一致）、`REQUIREMENT_TRACE_MISMATCH`（问题—需求追踪与需求“依据”不一致）；`migrate` 把旧规范版本状态更新到 v5 并留下记录。

- 文档结构重构（2026-12-21）：`docs/WORKFLOW.md` 收敛为跨阶段核心规范，版本行修正为 5；阶段细则拆到 `docs/workflow/`（按阶段加载）；验收 rubric 独立到 `docs/rubrics/`，由独立审查者按所审产物加载（`common.md` 加阶段 rubric，契约评审只加载 `design-contract.md`）；Obsidian 文档维护与中文润色流程移到 `docs/tooling/document-maintenance.md`。模板、`CLAUDE.md`、`README.md`、`docs/topics/README.md`、`.claude/agents/`、项目 Skill 与 `docs/tooling/research-workflow/` 的引用已同步，`docs/tooling/research-workflow/design.md` 的 `workflow_version` 修正为 5。

## AGENT-003-TOOLS-REQUIREMENTS

权威状态见 `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/state/`（revision 115，阶段“方案设计中”，规范版本 5），这里只记进展：

- 方向、取证、问题校准（P01—P10）、综合第 8 版、需求基线第 12 版（revision 106，用户已确认）已冻结。设计阶段此前推进到 revision 92 的旧契约（四个能力 trait + `Roles`）已整体废弃，不再保留。
- 已按需求基线第 12 版重写 `design.md`：使用方代码（八类角色）、设计要求 DR1—DR20、设计问题 DQ1—DQ14、决策记录、领域模型与对外契约（具体类型 `Tools`、`ToolOffer`、`CallHandle`、`CallBatch`、`Outcome`、`CallFact`、`ExecutionContext` 与端口 trait）、状态与终态、关键流程、不变量 I1—I12、契约走查、需求覆盖、外部依赖、未解决限制、后续待办，以及对 revision 92、108、109、110 审查意见的逐条回应。设计已冻结到 revision 111（`design-freeze-18`）。
- 设计总图 `design-overview.excalidraw.md` 已按新契约重画（146 个元素，旧四 trait 与 `Roles` 元素已移除）。
- 契约验证 crate：`contract.rs`、`minimal.rs`、`stubs.rs`；场景用例 80 个覆盖 F01—F13、N01—N03 的全部判定场景，探针用例 26 个，全部通过。用例暴露并回改的问题（回改设计与修正最简实现/桩来源）记录在设计的“用例暴露并回改的问题”。
- 独立审查已进行三轮（revision 108、109、110）：revision 108 的 7 项阻断项与 revision 109 的 2 项阻断项均已闭环；剩余阻断项“变异检查运行结果未记录”已由用户运行 `mutation-check.sh` 闭环（16 项变异全部被发现：13 项用例失败、3 项挂住由看门狗终止），结果已补入设计。
- 第四轮独立审查（revision 112）结论：剩余阻断项 0、建议项 0；已 `record-review`。`check` 通过，等待用户确认设计。审查记录在 `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design-review.md`。

## 下一步

1. 送用户确认 AGENT-003 设计（冻结于 revision 112 的 `design.md`）。
2. 用户确认后进入验证阶段。
3. 其余专题按规范 v3 从方向与边界重新调研。

## 已验证

- `cargo fmt --all -- --check`、`cargo check --workspace --all-targets --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 通过（2026-12-20 重跑）。
- `research-workflow`：22 项工作流测试、7 项 Hook 测试、4 项 CLI 测试通过，含新增的迁移、判定场景检查、审查未闭环阻断确认、未迁移专题写入保护测试。
- `agent003-tools-contract`：场景用例 80 个、探针用例 26 个通过；变异检查 16 项全部被发现。

这份文件记录当前进度和下一步。研究阶段、交接契约、确认语义与验收 rubric 见 [`WORKFLOW.md`](WORKFLOW.md)，阶段规划见 [`roadmap.md`](roadmap.md)，架构原因见 [`architecture/adr/README.md`](architecture/adr/README.md)。
