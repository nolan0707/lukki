# Crate 边界与依赖规范

本目录保存需要长期维护的 Rust 代码。初始 Workspace 只建立能力边界，不包含已经定稿的 Agent 公共 API。

## 初始 Crate

| Crate | 负责 | 不负责 |
| --- | --- | --- |
| `agent-core` | 共享基础类型、微内核和能力间通用契约 | 具体模型、工具、存储、Loop 和接入逻辑 |
| `agent-model` | 模型能力契约、流式词汇和 Provider | Agent 控制流程 |
| `agent-tools` | Agent 运行时的工具契约、注册、校验和执行框架 | 决定 Agent 何时调用工具；研究工作流、文档检查和工程辅助 CLI |
| `agent-session` | 会话事实、历史投影、查询和存储契约 | 决定下一步模型或工具动作 |
| `agent-context` | 上下文组装、投影及后续经验证的处理策略 | 决定何时请求模型或执行工具 |
| `agent-loop` | Turn/Step 状态机、停止、重试、取消和能力协调 | 具体 Provider、存储和前端交互 |
| `agent-runtime` | `AgentRuntime`、运行实例、命令与事件、审批和生命周期 | Loop 算法、存储实现和传输协议 |
| `agent-cli` | CLI 适配和依赖组装 | 可被其他能力复用的业务逻辑 |

本目录只保存 Agent 能力 Crate。研究工作流、文档检查等工程工具使用独立顶层 `tools/<tool-name>/`，不得放入 `agent-tools` 或其他能力 Crate，也不得与能力 Crate 互相依赖；其规划文档位于 `docs/tooling/`。

## 依赖方向

| Crate | 允许依赖的内部 Crate |
| --- | --- |
| `agent-core` | 无 |
| `agent-model` | `agent-core` |
| `agent-tools` | `agent-core` |
| `agent-session` | `agent-core` |
| `agent-context` | `agent-core`、`agent-model`、`agent-tools`、`agent-session` |
| `agent-loop` | `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context` |
| `agent-runtime` | `agent-core`、`agent-loop`、`agent-session` |
| `agent-cli` | 上述 Crate |

依赖规则：

1. `agent-core` 不依赖其他内部 Crate。
2. Model、Tools、Session 和 Context 不依赖 Loop。
3. Loop 不依赖 Runtime、CLI、HTTP 或具体存储 Provider。
4. Runtime 不被任何能力 Crate 反向依赖。
5. Consumer 依赖能力契约，不依赖可替换的第三方 Provider。
6. CLI 和未来的 Server 是 Composition Root，可以同时依赖契约与具体实现完成组装。

`agent-context` 当前允许依赖 Model、Tools 和 Session，是因为它需要处理模型约束、工具信息和会话历史。接口设计时应检查每项依赖是否必要，不能借此把 Loop 控制逻辑搬进 Context。

## 外部依赖登记

外部依赖按需增加：在对应专题的方案设计阶段确定需要哪些外部 crate 及用途，在此登记后，实现阶段才能加入 `Cargo.toml`。未登记的依赖不得使用。

| Crate | 外部依赖 | 用途 |
| --- | --- | --- |
| `agent-tools` | `serde`、`serde_json` | 工具参数、结果结构化值与输入 schema 的 JSON 表示；调用事实的序列化与反序列化（见 AGENT-003 设计 DQ3、DQ9） |

## 能力 Crate 的组织方式

初期一个能力 Crate 包含：

```text
能力契约
默认实现
契约测试与测试工具
```

不预先拆成 `foo-api`、`foo-impl` 和多个 Provider Crate。出现以下实际需求时，才通过 ADR 考虑进一步拆分：

- 独立依赖或条件编译；
- 多个消费者的真实复用需求；
- 稳定的公共接口；
- 独立构建、发布或部署需求；
- 单 Crate 内已经出现需要强制约束的依赖问题。

Provider 拆分后，消费者仍依赖原能力 Crate 中的契约。例如，未来的 SQLite 会话实现可以独立为 `agent-session-sqlite`，Loop 不因此直接依赖 SQLite。

## 实验能力如何成熟

准备长期维护的能力直接放在目标 Crate 中，不经过 `experiments/` 搬迁。实验阶段可以使用私有接口或 Cargo feature 限制暴露，稳定后再调整可见性、文档和版本承诺。

Feature 按能力命名，不使用 `experimental-foo` 之类需要在转正时改名的生命周期名称。实验状态和稳定状态记录在专题文档中。

## 修改检查

修改依赖后至少运行：

```bash
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

改变 Crate 职责或依赖方向时，先更新对应 ADR，再修改 `Cargo.toml` 和本文。
