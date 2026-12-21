# Lukki Agent

Lukki Agent 用于研究 AI Agent 的关键技术，并把经过验证的方案沉淀为 Rust 实现。仓库同时保存开源项目调研、技术方案、实验记录、评测材料和工程代码。

项目初始化已经完成。仓库已有 Cargo Workspace、能力边界和文档工作流，尚无模型接入、Agent Loop、会话存储或上下文处理的实际实现。

## 项目目标

- 阅读业界 Agent 项目的源码和一手文档，记录可核对的实现事实。
- 围绕具体技术问题比较候选方案，说明适用条件和取舍。
- 用实验和评测检验方案，不以单个成功案例代替验证。
- 将需要长期维护的实现放进能力 Crate，并保留设计、测试和交付记录。
- 让 CLI、Web、桌面端和手机端复用同一套 Agent 能力，而不是分别实现业务逻辑。

## 工作方式

技术工作按下面的顺序推进（速查路径只做取证与结论）：

```text
方向与边界 → 取证 → 问题校准 → 综合 → 证伪审查
→ 需求基线 → 方案设计 → 验证 → 实现 → 交付验收
```

用户确认针对决策、结论与风险（方向、需求基线、设计、交付、范围扩大与不可逆投入）。阶段交接契约、确认语义、审查与回溯规则见 [研究工作流](docs/WORKFLOW.md)；阶段细则见 [docs/workflow/](docs/workflow/README.md)，验收 rubric 见 [docs/rubrics/](docs/rubrics/README.md)。

文档分为两类：

| 位置 | 内容 |
| --- | --- |
| `docs/research/` | 按资料来源记录事实，例如某个开源项目的架构和关键代码 |
| `docs/topics/` | 按研究问题记录本项目的需求、方案、验证结果和交付状态 |

专题模板按阶段提供 `direction.md`、`evidence.md`、`questions.md`、`synthesis.md`、`review.md`、`requirements.md`、`design.md`、`validation.md`、`delivery.md`，速查使用 `quick-check.md`。研究专题与 Crate 不做一一对应：一个专题可以涉及多个能力，一个能力也会经历多个专题。

准备长期维护的代码直接在目标 Crate 中演进，通过可见性、Cargo feature、测试、文档和 SemVer 表达成熟程度。`experiments/` 只放一次性、可丢弃的验证项目，不要求其中的代码毕业后搬目录。

## 初始能力边界

```text
agent-cli
  └─> agent-runtime
        ├─> agent-loop
        │     ├─> agent-context ─┐
        │     ├─> agent-model ───┤
        │     ├─> agent-tools ───┤
        │     └─> agent-session ─┤
        └─> agent-session ───────┤
                                 ▼
                           agent-core
```

上图用于展示能力关系，准确依赖方向以 [`crates/README.md`](crates/README.md) 和各 Crate 的 `Cargo.toml` 为准。

| Crate | 职责 |
| --- | --- |
| `agent-core` | 跨能力共享的基础类型和微内核边界，不依赖其他内部 Crate |
| `agent-model` | 模型请求、响应、流式输出和 Provider 契约 |
| `agent-tools` | 工具定义、注册、参数校验和执行 |
| `agent-session` | 会话记录、历史投影、查询和存储边界 |
| `agent-context` | 将会话历史、指令、工具信息和模型约束处理成模型上下文 |
| `agent-loop` | 协调模型、上下文、工具和会话，负责 Turn/Step、停止、重试与取消 |
| `agent-runtime` | 提供前端无关的 `AgentRuntime`，处理命令、运行事件、审批和生命周期 |
| `agent-cli` | CLI 接入端和 Composition Root，选择并组装具体实现 |

这些名称和边界是初始架构决策，不代表接口已经定稿。`ModelService`、`ContextService`、`AgentLoop`、`SessionService` 等公共契约要在对应专题完成设计后实现。

### 能力之间如何调用

交互设计参考 DeepSeek Harness 使用的 Cordis，但采用 Rust 的强类型和静态组装方式：

- Service Definition 定义能力接口，Service Provider 提供实现，Consumer 只依赖定义。
- 有明确请求和响应的能力调用使用服务方法。
- 日志、指标和界面通知使用类型化事件。
- 需要修改或拒绝主流程时使用显式拦截管线；出现真实需求后再实现。
- 插件声明依赖，注册可以撤销，关闭顺序与依赖关系一致。
- 接入端负责组装具体实现，能力 Crate 不依赖接入端。

初期不实现字符串服务定位、动态链接插件、配置热更新或 Cordis 的全部事件分发模式。调研记录见 [DeepSeek Harness 案例](docs/research/implementations/deepseek-harness/README.md)。

### 面向多种接入端

```text
CLI ───────────────────────────┐
                               │
Web / Desktop / Mobile ──> 外部协议 ──> agent-server
                               │             │
                               ▼             ▼
                         agent-runtime::AgentRuntime
```

`agent-server` 是未来的接入 Crate，目前尚未创建。Web 和手机端默认通过版本化协议访问服务端；CLI 在进程内调用 `AgentRuntime`。内部领域类型不直接作为外部协议，避免内部重构破坏客户端兼容性。

核心能力不得读取 stdin、打印 stdout、弹出终端审批或调用 `process::exit()`。用户审批和补充输入通过 Runtime 命令与事件表达。

## 仓库布局

```text
.
├── crates/                    # Rust 能力 Crate 与接入端
├── docs/
│   ├── architecture/          # 当前架构与 ADR
│   ├── research/              # 来源和开源项目调研
│   ├── topics/                # 专题计划、设计、验证与交付
│   ├── tooling/               # 工程辅助工具的规划与开发流程
│   ├── WORKFLOW.md            # 研究工作流核心规范
│   ├── workflow/              # 各阶段细则（按需加载）
│   ├── rubrics/               # 各阶段验收 rubric（独立、按需加载）
│   ├── CURRENT_STATUS.md      # 当前进度和下一步
│   └── roadmap.md             # 阶段规划
├── experiments/               # 一次性验证项目
├── contract-verification/     # 方案设计阶段的契约验证代码
├── tools/                     # 独立工程工具链
├── evals/                     # Agent 质量评测约定与后续数据
├── .github/workflows/         # CI
├── Cargo.toml                 # Cargo Workspace
├── justfile                   # 可选命令快捷方式
└── CLAUDE.md                  # 新会话和协作入口
```

## 本地验证

需要 Rust 1.100.0。工具链版本写在 `rust-toolchain.toml` 中。

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p agent-cli --locked
```

CLI 当前只输出骨架提示，用于验证二进制入口，不会启动 Agent。

如果已安装 `just`，也可以运行：

```bash
just ci
```

## 文档入口

仓库根目录同时是 Obsidian Vault，现有和新增的项目 Markdown 统一遵循 `obsidian:obsidian-cli` 技能流程。长文和含反斜杠的内容按技能规定直接写文件，再使用 CLI 读取和维护；详细规则见 [项目文档维护](docs/tooling/document-maintenance.md)。

- [当前状态与下一步](docs/CURRENT_STATUS.md)
- [研究工作流](docs/WORKFLOW.md)
- [项目文档维护](docs/tooling/document-maintenance.md)
- [文档导航](docs/README.md)
- [架构说明](docs/architecture/overview.md)
- [架构决策记录](docs/architecture/adr/README.md)
- [路线图](docs/roadmap.md)
- [调研方法](docs/research/README.md)
- [专题工作流](docs/topics/README.md)
- [Crate 依赖与演进规则](crates/README.md)

开始新的技术专题前，先读当前状态和工作流，再起草研究计划供用户确认；修改架构时同步更新决策记录，不用 README 代替详细设计。
