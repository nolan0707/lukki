# 架构决策记录

ADR 记录已经作出的架构决策、背景和后果。当前实现进度见 [`../../CURRENT_STATUS.md`](../../CURRENT_STATUS.md)，研究和设计的阶段确认见 [`../../WORKFLOW.md`](../../WORKFLOW.md)。

| 编号 | 决策 | 状态 |
| --- | --- | --- |
| 0001 | [最小能力 Workspace 与原地演进](0001-capability-workspace.md) | Accepted |
| 0002 | [Cordis 启发的强类型能力交互](0002-cordis-inspired-interaction.md) | Accepted |
| 0003 | [通过 AgentRuntime 支持多接入端](0003-multi-surface-host.md) | Accepted |

修改 Crate 职责、依赖或交互规则时，检查是否需要新增或修订 ADR，并同步更新 [`../../../crates/README.md`](../../../crates/README.md)。ADR 中描述的职责不等于对应 API 已经实现。
