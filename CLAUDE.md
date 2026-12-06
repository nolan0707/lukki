# Claude Code 协作说明

## 开始工作前

按顺序阅读：

1. `docs/CURRENT_STATUS.md`：当前进度、验证结果、限制和下一步。
2. `docs/WORKFLOW.md`：研究阶段、确认关卡和 Obsidian 文档维护规则。
3. `README.md`：项目目标和工作方式。
4. `docs/architecture/overview.md`：能力边界与接入方式。
5. 与当前修改相关的 ADR 和 Topic。

当前进度只在 `docs/CURRENT_STATUS.md` 维护。其他文档需要进度信息时链接到它，不复制一份状态列表。

## 项目现状

这是 Rust 1.100.0 的 AI Agent 技术研究与工程实现仓库。当前只有 Workspace 和文档骨架，没有真实模型、Agent Loop、Session、Context、Tools 或 Server 实现。

不要把 crate-level 注释、ADR 或路线图中的职责描述当成已经存在的 API。实现前先完成对应专题设计。

## 工作方式

- 按 `docs/WORKFLOW.md` 推进专题：研究计划和方案设计必须经过用户确认。
- 研究计划未确认前，不启动批量源码分析或研究子代理；设计未确认前，不编写本项目验证代码。
- 新增来源、资料类别、案例或子问题先登记补充的证据和范围影响，不自动扩大研究范围；同一来源内补读已确认资料类型的直接相关页面，登记覆盖记录即可。
- 主要或关键官方资料来源先筛查官方目录，再按研究问题阅读正文；固定源码来源核对固定版本路径。案例记录直接相关候选的采用或排除理由，定向选读不得写成来源已完成覆盖。
- 先调查一手资料，再提出架构和公共接口。
- 研究综合先梳理设计要解决的问题、使用场景和失效模式，再建立抽象模型、状态迁移和正确性不变量，区分机制、策略与部署能力，不按实现频次决定需求，避免单一实现偏置。
- Topic 的正式需求清单必须包含简短名称、完整需求描述和具象的实例化示例。需求正文独立写明适用对象、触发条件、处理行为、可观察结果和边界，本次涉及的分类及分支在正文列明，不能只由示例补充；无法确定的内容登记为未决问题。来自调研对象的具体行为必须关联固定版本证据；从问题或不变量推导但来源未直接包含的内容标为“本质推导”，项目自身限制标为“项目约束”，均不得写成来源事实。示例写明具体输入或状态、发生的操作和可观察结果，用于澄清边界，不自动扩大设计或验收范围。
- 文档优先使用易懂的通用自然语言；项目特定术语首次出现时用中文解释并保留准确的源码名，完稿后核查全文，不留下影响理解的未定义缩写或项目概念。
- 初始材料不是封闭边界；关键假设、替代模型或反例不足时，按工作流登记并确认补充取证，不以广泛搜索为由无限扩大范围。
- 区分文档事实、源码事实、运行事实、推断和假设。
- 开源项目研究记录 commit SHA 和实际阅读范围。
- 优先做能回答具体问题的最小修改，不为未来设想创建空 Crate。
- 修改 Crate 职责、依赖或交互规则时，同步更新 ADR 和 `crates/README.md`。
- 完成阶段工作后更新 `docs/CURRENT_STATUS.md`。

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

`experiments/` 只用于一次性、可丢弃实验。需要长期维护的代码直接在目标 Crate 中原地演进，不安排从实验目录到稳定目录的强制迁移。本项目验证编码必须等设计确认；已确认研究计划中的外部项目运行取证按 `docs/WORKFLOW.md` 单独管理。

所有现有和新增的项目 Markdown 统一遵循 `obsidian:obsidian-cli` 技能流程。操作前运行 `obsidian help`，从仓库根目录用 `obsidian vault info=path` 确认目标，并使用精确的 Vault 相对 `path=`。CLI 失败也可能退出 0，必须检查输出和实际文件。

常规短文档使用 CLI 创建和维护。`content=` 会转换 `\n` 与 `\t`，含反斜杠或约 4 KB 以上的内容按技能规定直接写笔记文件，再用 CLI 读取、搜索和维护链接。重命名和移动使用 `rename`、`move`，不使用文件系统 `mv`、`eval` 或 `delete permanent` 代替。保留相对 Markdown 链接，不批量转换成 WikiLink。

新建或重写中文 Markdown 文档时，使用 `humanizer-zh` 技能处理最终稿。技能安装在 `~/.claude/skills/humanizer-zh`。如果当前进程无法通过 Skill 工具加载，先读取该目录下的 `SKILL.md` 并遵循其中规则，同时向用户说明限制。

润色时保留事实、限定条件、代码、命令、路径、链接目标和完成状态。不要为了改写得自然而增删技术结论，也不要用 AI 检测分数判断文档质量。

## 常用命令

```bash
cargo fmt --all
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p agent-cli --locked
```

`justfile` 提供相同的可选快捷方式，但当前机器没有安装 `just`。不要在没有安装时声称 `just ci` 已验证。

默认验证不访问真实模型，不产生 API 费用。真实模型调用、付费评测和额外工具安装需要明确说明后再做。

不要自行提交或推送 Git 变更。
