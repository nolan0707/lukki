# ADR-0001：按最小能力集组织 Rust Workspace

- 状态：Accepted
- 日期：2026-12-02

## 背景

项目既要研究单项 Agent 技术，也要把验证后的实现长期维护。单一 Crate 会让能力边界依赖开发者自觉；按设想的完整平台提前拆出大量 Crate，又会产生没有使用依据的接口和维护成本。

讨论后确定，初始拆分只覆盖当前需要独立研究和演进的能力，不提前建立记忆、工作流、评测、服务端或移动端 Crate。

## 决策

采用 Cargo Workspace，初始化以下 Crate：

```text
agent-core
agent-model
agent-tools
agent-session
agent-context
agent-loop
agent-runtime
agent-cli
```

`agent-context` 独立负责上下文处理，使上下文策略不再依附于 Loop。它可以读取 Session 投影、Tools 信息和 Model 约束，但不控制 Loop。

2026-12-06 补充工程工具边界：Agent 能力 Crate 仍放在 `crates/`；研究工作流、文档检查等工程工具使用独立顶层 `tools/<tool-name>/`，规划文档放在 `docs/tooling/`。`crates/agent-tools/` 只负责 Agent 运行时调用工具的能力，不得承载工程工具，双方不得互相依赖。该边界不授权提前创建工具 Crate，实际实现仍须经过对应设计确认。

能力 Crate 采用“契约 + 默认实现 + 测试工具”的组织方式。Provider 只有出现独立依赖、复用、构建或发布需求时才继续拆分。

依赖白名单以 [`crates/README.md`](../../../crates/README.md) 为准。核心约束是：

- Core 不依赖内部 Crate。
- Model、Tools、Session、Context 不依赖 Loop。
- Loop 不依赖 Runtime 和接入端。
- 能力 Crate 不依赖 Runtime。
- Consumer 不依赖可替换的具体 Provider。

## 理由

Loop、Session 和 Context 有不同的问题和变化原因：

- Loop 关注控制流程；
- Session 关注事实、投影和存储；
- Context 关注单次模型请求所需的信息。

将它们分开后，可以分别设计契约、Mock、测试和评测，也能替换某项实现而不改其他能力。

Context 当前允许依赖 Model、Tools 和 Session，是输入关系决定的，不代表这些依赖已经全部证明必要。正式接口设计时需要继续收敛。

## 影响

正面影响：

- 技术职责有明确的代码位置。
- 可以为每项能力独立建立契约测试。
- 新增 Provider 时，消费者不必修改。

成本：

- 跨 Crate 类型和错误转换会增加。
- 公共契约设计不当会放大修改成本。
- Workspace 的依赖规则当前由本地检查和代码评审维护；以后启用 CI 时再增加独立复核。

因此，初始化只写 crate-level 文档，不预先定义 `ModelService`、`ContextService`、`SessionService` 或 `AgentLoop` 的公共签名。

## 实验与目录

`experiments/` 不是正式代码的必经阶段。一次性实验可以留在其中；需要长期维护的实现直接在目标 Crate 中受控演进。

技术成熟后不强制迁移目录。Topic 按研究问题组织，Crate 按技术职责组织，两者不需要一一对应。

## 重新审视的条件

出现以下情况时，应修订本 ADR：

- 初始依赖方向阻碍已确认的使用场景；
- 某项能力没有独立消费者或替换需求，拆分成本明显高于收益；
- 某能力内部出现需要独立发布或隔离的 Provider；
- Context 的输入关系导致不必要的循环依赖或契约膨胀。
