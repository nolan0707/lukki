# 当前状态

更新时间：2026-12-02

## 当前阶段

项目初始化已经完成，下一阶段尚未开始。仓库已有 Rust Workspace、八个能力 Crate、架构文档、研究模板和基础 CI，尚无 Agent 行为实现。

这份文件记录当前进度和下一步。架构原因见 ADR，阶段规划见 [`roadmap.md`](roadmap.md)，这里不重复维护完整设计和路线。

## 已完成

- 使用 Rust 1.100.0、Edition 2024 创建 Cargo Workspace。
- 创建 `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context`、`agent-loop`、`agent-runtime` 和 `agent-cli`。
- 用路径依赖固定初始依赖方向，未引入第三方运行时或模型依赖。
- 为各 Crate 写明职责和未实现范围；CLI 只提供骨架提示。
- 完成项目 README、架构说明和三份初始 ADR。
- 建立开源项目调研、专题设计、验证、交付、一次性实验和评测的文档约定。
- 固定 DeepSeek Harness 初步调研版本，并区分官方文档结论与尚未完成的源码分析。
- 添加格式化、Check、Clippy 和 Test 的 CI 配置。
- 安装 `humanizer-zh`，并按照安装后的规则检查中文文档最终稿。

## 架构决策索引

| 决策 | 文件 | 状态 |
| --- | --- | --- |
| 最小能力 Workspace 与原地演进 | [`architecture/adr/0001-capability-workspace.md`](architecture/adr/0001-capability-workspace.md) | Accepted |
| Cordis 启发的强类型能力交互 | [`architecture/adr/0002-cordis-inspired-interaction.md`](architecture/adr/0002-cordis-inspired-interaction.md) | Accepted |
| 通过 AgentHost 支持多接入端 | [`architecture/adr/0003-multi-surface-host.md`](architecture/adr/0003-multi-surface-host.md) | Accepted |

这些决策约束后续设计，不代表相应公共接口已经实现。

## 验证状态

2026-12-02 已在本机完成以下检查：

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo check --workspace --all-targets --locked` | 通过，八个 Crate 均可编译 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo test --workspace --locked` | 通过；当前为 0 个测试，不包含 Agent 行为验证 |
| `cargo run -p agent-cli --locked` | 通过，只输出运行时尚未实现的骨架提示 |
| Cargo 依赖白名单检查 | 通过，八个 Crate 的路径依赖与文档一致 |
| Markdown 相对链接检查 | 通过 |
| `git diff --check` | 通过 |

这些结果证明骨架可以构建和启动，不证明任何 Agent 功能有效。GitHub Actions 尚未运行。

## 工具与限制

- 本机有 Rust 1.100.0、rustfmt 和 Clippy。
- 本机没有安装 `just`，因此原始 Cargo 命令是权威验证入口，`justfile` 只是可选快捷方式。
- `humanizer-zh` 已安装到 `~/.claude/skills/humanizer-zh`，来源为 [op7418/Humanizer-zh](https://github.com/op7418/Humanizer-zh)，版本为 `f4518a8eab97b8bfebc66a89d34320a89bef6930`。
- 当前 Claude Code 进程在安装后仍无法通过 Skill 工具识别 `humanizer-zh`。本轮已读取安装后的 `SKILL.md` 并按规则处理文档；新会话需要验证技能是否能正常调用。
- `.github/workflows/ci.yml` 是本地新增配置，尚未通过 GitHub Actions 运行。
- 没有真实模型 Provider、外部 API 协议、Web/桌面/移动客户端、会话存储或质量评测结果。
- `agent-context` 已独立建 Crate，但上下文组装、裁剪、压缩和缓存接口均未定稿。

## 建议下一步

1. 创建 `AGENT-001` 专题，研究最小 Agent Loop、Turn/Step、停止和取消语义。
2. 在同一专题或关联专题中明确 Mock Model、单个确定性工具、内存 Session 和最小 Context 的验证场景。
3. 设计并评审最小公共契约，避免一次覆盖所有模型和存储能力。
4. 完成不访问真实模型的纵向实现，让 CLI 只通过 `AgentHost` 驱动。
5. 建立确定性的回归测试和基础评测，再根据结果调整能力边界。

下一阶段开始前，还应安排 DeepSeek Harness 的源码级研究，核对 `vendor/cordis/src/`、`packages/core/agent-loop/`、`packages/core/session/` 和 `packages/core/tools/`。

## 待决问题

- 最小 Model 契约如何表达流式输出和工具调用。
- Session 使用何种事实模型、历史投影和恢复语义。
- Context 的最小输入输出，以及哪些处理策略值得独立验证。
- `AgentHost` 的命令、事件、审批和运行标识如何定义。
- 首个真实 Provider 及其使用场景是什么。
- Web 接入出现时，选择 SSE 还是其他事件传输方式。

## 新会话接续

先阅读根目录 `CLAUDE.md`，再回到本文件。继续已有专题时读取对应 Topic；修改能力边界时读取相关 ADR。持久记忆只保存工作方式偏好和本文件的入口，具体进度以这里为准。
