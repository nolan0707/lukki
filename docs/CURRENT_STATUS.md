# 当前状态

更新时间：2026-12-20

## 当前阶段

研究工作流已按规范版本 3 重构，AGENT-003-TOOLS-REQUIREMENTS 是按 v3 推进的第一个专题。

- `docs/WORKFLOW.md` 重写为规范 v3。新增“场景主线”：同一批场景贯穿综合（交互方与场景）→ 需求基线（判定场景，编号为需求编号加 `-S` 和序号）→ 方案设计（各角色使用方代码，契约从这些代码推出）→ 契约验证（场景用例、探针用例、变异检查）→ 验证（同一批用例对真实实现运行）。需求基线改为“可观察结果 + 前提 + 判定场景”，去掉“处理行为”，四项检验中的“外部可观察”改为“边界可判定”；原则新增“需求是对使用方的承诺”“契约从使用方推出”“下游检验上游”。方案设计新增使用方代码、契约走查（对外操作、返回值与错误的处置、调用方义务）和独立的“契约验证”章节；评价判据新增“调用方易用与不易误用”；审查新增“可执行证据复现”，独立审查者可运行产物登记的命令并报告“未复现”；方案设计 rubric 重排为 R1—R14；确认、回溯、防污染、来源、治理各节同步改写，不再保留 v2 的补丁式条目。
- `tools/research-workflow` 同步到规范版本 3：需求字段改为适用对象、触发条件、可观察结果、前提、边界、依据，新增 `REQUIREMENT_SCENARIO_MISSING`；新增 `migrate` 命令，把旧规范版本下建立的状态更新到当前版本并留下记录（只改版本，不补内容）；最近一次审查阻断项未闭环时，`advance` 与 `confirm` 在任何阶段都拒绝；Hook 写入保护不依赖规范版本，未迁移的专题仍受保护。工作流测试 22 项、Hook 测试 7 项、CLI 测试 4 项通过。
- 模板、`docs/topics/README.md`、`.claude/agents/independent-reviewer.md`（新增 Bash 只用于重跑登记命令、可执行证据复现、需求基线的边界可判定检查）、`design-contrast.md`、`contract-verification/README.md`、`CLAUDE.md`、项目 Skill、`docs/tooling/research-workflow/` 已同步。

## AGENT-003-TOOLS-REQUIREMENTS

权威状态见 `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/state/`（revision 113，阶段“方案设计中”，规范版本 3），这里只记进展：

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
