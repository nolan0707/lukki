# 当前状态

更新时间：2026-12-05

## 当前阶段

项目初始化和研究工作流改造已经完成，尚未创建具体技术专题。仓库已有 Rust Workspace、八个能力 Crate、架构文档、统一研究模板和基础 CI，尚无 Agent 行为实现。

这份文件记录当前进度和下一步。研究阶段与确认关卡见 [`WORKFLOW.md`](WORKFLOW.md)，阶段规划见 [`roadmap.md`](roadmap.md)，架构原因见 [`architecture/adr/README.md`](architecture/adr/README.md)。

## 已完成

- 使用 Rust 1.100.0、Edition 2024 创建 Cargo Workspace。
- 创建 `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context`、`agent-loop`、`agent-runtime` 和 `agent-cli`。
- 用路径依赖固定初始依赖方向，未引入第三方运行时或模型依赖。
- 为各 Crate 写明职责和未实现范围；CLI 只提供骨架提示。
- 完成项目 README、架构说明和三份初始 ADR。
- 固定 DeepSeek Harness 初步调研版本，并区分官方文档结论与尚未完成的源码分析。
- 添加格式化、Check、Clippy 和 Test 的 CI 配置。
- 建立研究计划、计划确认、取证、调研审查、设计确认、验证、实现和交付的统一工作流。
- 增加通用研究计划与开源案例模板，补充 Topic 状态、证据类型、范围变化和停止条件。
- 安装并加载官方 `obsidian:obsidian-cli` 技能，版本为 `1.2.3`；仓库根目录已注册为 Vault。
- 将当时的 20 份 Git 跟踪 Markdown 逐份纳入 CLI 读取检查，内容均与磁盘文件一致。
- 建立 Obsidian 文档维护规则，并将本机 `.obsidian/` 配置目录加入 `.gitignore`。
- 安装 `humanizer-zh`，并按照安装后的规则检查中文文档最终稿。

本次没有创建 `AGENT-001` 或其他专题实例，也没有启动新的源码研究。
- 2026-12-05 为避免将定向选读误写为来源覆盖，系统修订研究工作流：区分来源与具体资料，增加定向选读、官方目录筛查和固定版本路径核对三种覆盖方式；主要或关键官方来源须先筛查目录并记录候选资料的采用或排除，同一来源内补全已确认资料类型不自动扩大范围；同步更新协作说明、研究规范、来源索引、案例模板、Topic 索引及 00、01 模板。

## 验证状态

2026-12-02 已在本机完成以下工程检查：

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo check --workspace --all-targets --locked` | 通过，八个 Crate 均可编译 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo test --workspace --locked` | 通过；当前为 0 个测试，不包含 Agent 行为验证 |
| `cargo run -p agent-cli --locked` | 通过，只输出运行时尚未实现的骨架提示 |
| Cargo 依赖白名单检查 | 通过，八个 Crate 的路径依赖与文档一致 |

2026-12-03 已完成本次文档改造检查：

| 检查 | 结果 |
| --- | --- |
| Obsidian 桌面端与 CLI | `obsidian help` 正常，版本为 `1.15.1 (installer 1.15.1)` |
| Vault 目标 | `obsidian vault info=path` 输出当前仓库根目录 |
| 现有文档接管 | 原 20 份 Git 跟踪 Markdown 均通过精确路径读取，内容一致 |
| CLI 读写闭环 | `docs/WORKFLOW.md` 的创建、读取、追加和搜索均通过 |
| 文档集合 | Vault 中 24 份项目 Markdown 与 Git 跟踪及未忽略新增清单一致 |
| Markdown 相对链接 | 24 份文档检查通过 |
| Obsidian 链接检查 | 未发现未解析链接 |
| `git diff --check` | 通过 |

2026-12-05 已完成研究覆盖工作流修订检查：协作说明、工作流、研究规范、来源索引、案例模板、Topic 索引及 00、01 模板共八份文档均通过 Obsidian CLI 精确读取，读取内容与磁盘一致；三种覆盖方式在主规范、案例模板和 Topic 模板中一致，新增模板表格列完整；31 份项目 Markdown（含未跟踪文件）的相对链接、章节锚点、代码围栏和行尾空白检查通过，`git diff --check` 通过。修订后的中文已按 `humanizer-zh` 规则复核。

工程检查结果证明骨架可以构建和启动，不证明任何 Agent 功能有效。本次只修改文档和 Git 忽略规则，没有重复运行 Cargo 测试；没有 Rust、Cargo 或 Crate 边界改动。GitHub Actions 尚未运行。

## 工具与限制

- 本机有 Rust 1.100.0、rustfmt 和 Clippy。
- 本机没有安装 `just`，因此原始 Cargo 命令是权威验证入口，`justfile` 只是可选快捷方式。
- `humanizer-zh` 已安装到 `~/.claude/skills/humanizer-zh`，来源为 [op7418/Humanizer-zh](https://github.com/op7418/Humanizer-zh)，版本为 `f4518a8eab97b8bfebc66a89d34320a89bef6930`，当前会话可以通过 Skill 工具加载。
- Obsidian CLI 需要桌面端运行。此前安装器 `1.15.0` 与运行时 `1.15.1` 混用时 CLI 无响应；升级到匹配的 `1.15.1` 安装器后恢复。
- `.obsidian/` 整体作为本机 Vault 配置加入 `.gitignore`，其中包括 workspace 状态和 `snippets/project-documents-only.css` 显示规则。该 CSS 只隐藏文件列表中的非 Markdown 文件和纯代码目录，不移动或删除文件。
- `.github/workflows/ci.yml` 尚未通过 GitHub Actions 运行。
- 没有真实模型 Provider、外部 API 协议、Web/桌面/移动客户端、会话存储或质量评测结果。
- `agent-context` 已独立建 Crate，但上下文组装、裁剪、压缩和缓存接口均未定稿。

## 建议下一步

1. 由用户选择要开始的技术专题，再创建 `00-research-plan.md`；路线图中的候选顺序不代表已经批准。
2. 研究计划经用户确认后，按清单开展源码或运行取证，并记录实际阅读范围和停止条件。
3. 完成调研综合与审查后，设计最小公共契约，经用户确认再编写本项目验证代码。
4. 如果选择最小 Agent Loop 专题，明确 Mock Model、单个确定性工具、内存 Session 和最小 Context 的验证场景。
5. 用不访问真实模型的回归测试验证纵向实现，让 CLI 只通过 `AgentHost` 驱动。

若开展 DeepSeek Harness 的源码级研究，候选范围包括 `vendor/cordis/src/`、`packages/core/agent-loop/`、`packages/core/session/` 和 `packages/core/tools/`；实际范围以确认后的研究计划为准。

## 待决问题

- 首个技术专题及其研究范围是什么。
- 最小 Model 契约如何表达流式输出和工具调用。
- Session 使用何种事实模型、历史投影和恢复语义。
- Context 的最小输入输出，以及哪些处理策略值得独立验证。
- `AgentHost` 的命令、事件、审批和运行标识如何定义。
- 首个真实 Provider 及其使用场景是什么。
- Web 接入出现时，选择 SSE 还是其他事件传输方式。

## 新会话接续

先阅读根目录 `CLAUDE.md`，再回到本文件和 `WORKFLOW.md`。继续已有专题时读取对应 Topic；修改能力边界时读取相关 ADR。持久记忆只保存工作方式偏好和本文件的入口，具体进度以这里为准。
