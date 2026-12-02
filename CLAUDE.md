# Claude Code 协作说明

## 开始工作前

按顺序阅读：

1. `docs/CURRENT_STATUS.md`：当前进度、验证结果、限制和下一步。
2. `README.md`：项目目标和工作方式。
3. `docs/architecture/overview.md`：能力边界与接入方式。
4. 与当前修改相关的 ADR 和 Topic。

当前进度只在 `docs/CURRENT_STATUS.md` 维护。其他文档需要进度信息时链接到它，不复制一份状态列表。

## 项目现状

这是 Rust 1.100.0 的 AI Agent 技术研究与工程实现仓库。当前只有 Workspace 和文档骨架，没有真实模型、Agent Loop、Session、Context、Tools 或 Server 实现。

不要把 crate-level 注释、ADR 或路线图中的职责描述当成已经存在的 API。实现前先完成对应专题设计。

## 工作方式

- 先调查一手资料，再提出架构和公共接口。
- 区分外部项目事实、本项目决策和未验证假设。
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
- Topic 与 Crate 不要求一一对应。

完整依赖白名单见 `crates/README.md`。

## 实验与文档

`experiments/` 只用于一次性、可丢弃实验。需要长期维护的代码直接在目标 Crate 中原地演进，不安排从实验目录到稳定目录的强制迁移。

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
