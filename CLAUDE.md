# Claude Code 协作说明

## 开始工作前

按顺序阅读：

1. `docs/CURRENT_STATUS.md`：当前进度、验证结果、限制和下一步。
2. `docs/WORKFLOW.md`：研究工作流的核心规范（目标、阶段、交接契约、确认语义、审查、回溯与状态）；阶段细则在 `docs/workflow/`，验收 rubric 在 `docs/rubrics/`，均按需加载。
3. `README.md`：项目目标和工作方式。
4. `docs/architecture/overview.md`：能力边界与接入方式。
5. 与当前修改相关的 ADR 和 Topic。

当前进度只在 `docs/CURRENT_STATUS.md` 维护。其他文档需要进度信息时链接到它，不复制一份状态列表。

## 项目现状

这是 Rust 1.100.0 的 AI Agent 技术研究与工程实现仓库。当前只有 Workspace 和文档骨架，没有真实模型、Agent Loop、Session、Context、Tools 或 Server 实现。

不要把 crate-level 注释、ADR 或路线图中的职责描述当成已经存在的 API。实现前先完成对应专题设计与确认。

## 工作方式

- 研究流程按 `docs/WORKFLOW.md` 推进：方向与边界 → 取证 → 问题校准 → 综合 → 证伪审查 → 需求基线 → 方案设计 → 验证 → 实现 → 交付验收；速查路径只做取证与结论。
- 阶段规则、场景主线、交接契约、确认语义、防污染与持久状态、阶段回溯以 `docs/WORKFLOW.md` 为准；各阶段细则与验收 rubric 分别在 `docs/workflow/` 与 `docs/rubrics/`，本文件不复制。
- 用户确认针对决策、结论和风险（方向、需求基线、设计、交付、范围扩大与不可逆投入），不针对文档哈希或排版。
- 受控专题的阶段只能通过 `research-workflow` 工具迁移；不要直接改写 `state/` 目录或用投影代替权威状态。
- 审查是证伪：必须使用独立审查者的环节，使用独立上下文的 SubAgent 或人，只接收冻结产物与对应 rubric；作者不能自审代替。
- 研究输出以可核对依据为准：来源事实写入 `docs/research/`，专题文档引用不复制；区分来源事实、本质推导、假设和项目约束；定向选读不得写成来源已完成覆盖。
- 不把实现机制混入需求基线；需求先于设计、方案无关；设计先独立推导候选再对照来源机制。
- 初始问题可以修正、转向或否定，保留修订记录。
- 设计确认前不编写实际实现代码；设计阶段用契约验证代码（契约骨架、端口桩、最简实现，以及场景用例、探针用例和变异检查）检验方案设计和对外契约，放在 `contract-verification/<专题>/`；交付验收前不声明稳定。
- 需求写成边界外角色能看到的可观察结果和判定场景，不写内部动作；设计先写使用方代码再定契约。下游发现需求含糊、不可判定或漏了分支时退回需求基线，不在设计或代码里绕过。
- 补充取证或发现范围变化时，先登记证据与范围影响，不自动扩大研究范围。
- 优先做能回答具体问题的最小修改，不为未来设想创建空 Crate。
- 修改 Crate 职责、依赖或交互规则时，同步更新 ADR 和 `crates/README.md`。
- 完成阶段工作后更新 `docs/CURRENT_STATUS.md`。

## Git 提交范围硬约束

- 用户当次指令点名的提交对象是授权上限。当前工作区、同一批研究工作、相关目录或前一次提交授权都不扩大本次范围；工作流、研究内容、工具实现和代码默认拆分提交。
- 暂存前把请求映射为文件和差异块（hunk）级范围，区分直接属于、配套但需确认、明确排除。范围不清先问用户，不以文件相关、检查通过或提交信息能够概括内容为由纳入。
- 按明确文件清单暂存，未跟踪文件逐个核对；不得用相关顶层目录的批量暂存代替范围判断。`docs/CURRENT_STATUS.md`、Topic 索引等混合用途文件必须审查具体差异块，只暂存本次授权部分。
- 内容正确性检查与提交授权检查分开执行。暂存后同时核对 `git diff --cached --name-only` 和 `git diff --cached`，确认文件、差异块和提交信息均符合当次指令；越界内容移出暂存区并留在工作区，不为获得干净工作区而纳入。
- 提交前报告实际纳入和明确排除的范围。推送只针对当次已授权提交，不附带提交其他变更；历史提交和推送授权不自动延续。

## 架构红线

- `agent-core` 不依赖其他内部 Crate。
- Model、Tools、Session、Context 不依赖 Loop。
- Loop 不依赖 Runtime、CLI、HTTP 或具体 Provider。
- 能力 Crate 不依赖 Runtime。
- Consumer 依赖能力契约，Composition Root 负责选择具体实现。
- 核心能力不读取 stdin、打印 stdout、弹出终端审批或调用 `process::exit()`。
- 内部领域类型不直接作为 Web 或手机端的外部协议。
- 研究工作流等工程工具使用独立顶层 `tools/<tool-name>/`，规划文档放在 `docs/tooling/`；不得放入 `crates/agent-tools/` 或其他 Agent 能力 Crate，也不得与这些能力 Crate 互相依赖。
- Topic 与 Crate 不要求一一对应。

完整依赖白名单见 `crates/README.md`。

## 实验与文档

`experiments/` 只用于一次性、可丢弃实验。需要长期维护的代码直接在目标 Crate 中原地演进，不安排从实验目录到稳定目录的强制迁移。`contract-verification/` 保存方案设计阶段的契约验证代码，其中的最简实现不迁入目标 Crate。

所有现有和新增的项目 Markdown 统一遵循 `obsidian:obsidian-cli` 技能流程。操作前运行 `obsidian help`，从仓库根目录用 `obsidian vault info=path` 确认目标，并使用精确的 Vault 相对 `path=`。CLI 失败也可能退出 0，必须检查输出和实际文件。完整流程见 `docs/tooling/document-maintenance.md`。

常规短文档使用 CLI 创建和维护。`content=` 会转换 `\n` 与 `\t`，含反斜杠或约 4 KB 以上的内容按技能规定直接写笔记文件，再用 CLI 读取、搜索和维护链接。重命名和移动使用 `rename`、`move`，不使用文件系统 `mv`、`eval` 或 `delete permanent` 代替。保留相对 Markdown 链接，不批量转换成 WikiLink。

新建或重写中文 Markdown 文档时，使用 `humanizer-zh` 技能处理最终稿。技能安装在 `~/.claude/skills/humanizer-zh`。如果当前进程无法通过 Skill 工具加载，先读取该目录下的 `SKILL.md` 并遵循其中规则，同时向用户说明限制。细节见 `docs/tooling/document-maintenance.md`。

润色时保留事实、限定条件、代码、命令、路径、链接目标和完成状态。不要为了改写得自然而增删技术结论，也不要用 AI 检测分数判断文档质量。

## 常用命令

```bash
cargo fmt --all
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p agent-cli --locked
./target/debug/research-workflow status --topic <TOPIC>
```

`justfile` 提供相同的可选快捷方式，但当前机器没有安装 `just`。不要在没有安装时声称 `just ci` 已验证。

默认验证不访问真实模型，不产生 API 费用。真实模型调用、付费评测和额外工具安装需要明确说明后再做。

不要自行提交或推送 Git 变更。
