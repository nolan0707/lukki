# 方向与边界

## 问题方向

Agent 的 Loop（控制流程）怎样把一次工作拆成 Turn 与 Step，驱动模型请求、工具调用与结果回送，并处理停止、错误、重试和取消。方向来自 `docs/research/implementations/` 中 Codex、DeepSeek Harness、OpenCode、Pi Agent 四份 Loop 源码笔记与 Claude Code 的 Loop 核验笔记：各来源都有“模型响应—工具调用—再次请求”的控制流，但 Turn/Step 的边界、循环何时结束、重试与取消发生在哪一层、工具结果怎样回送，各来源的划分并不一致，需要比较后形成本项目的 Loop 能力要求。

## 服务的目标与决策

- 目标：明确 `agent-loop` 的职责、能力边界和需求清单，为它的公共契约与实现提供依据；它是阶段 1“最小 Agent 纵向验证”的第一个专题，后续验证使用 Mock Model 与确定性工具驱动一次可重复的任务。
- 决策：Turn 与 Step 如何定义、由谁开启和结束；模型请求、流式响应与工具调用的控制顺序；工具结果怎样回送并决定续步或结束；停止、取消、重试与错误的可观察结果；一次运行的结果与终态怎样表达；Loop 与 Model、Tools、Context、Session 以及 Runtime 的职责怎样分开；哪些行为作为调用方可依赖的承诺进入需求，哪些只是来源实现细节。
- 答案如何改变决策：若多个来源都把某类循环行为作为调用方可依赖的结果，就纳入需求；若某种行为只服务单一来源的产品层或特定 Provider，就不上升为通用需求；若某类错误或取消语义缺少可复核证据，只保留口径或登记缺口。

## 初始边界

- 负责：Turn 与 Step 的生命周期；模型请求与流式响应的循环控制；工具调用的发起、结果回送与续步判定；停止条件、取消、重试与错误语义；loop 侧可观察的状态、事件与结果；与相邻能力的交界。
- 不负责：具体模型 Provider 协议与传输、Tools 的注册与执行框架、Context 的组装与压缩算法、Session 的存储与恢复算法、Runtime 的命令/事件/审批/关闭外观、CLI 或界面；不设计多 Agent 协作、工作流编排或调度算法。
- 已知约束：按 `crates/README.md`，`agent-loop` 只依赖 `agent-core`、`agent-model`、`agent-tools`、`agent-session`、`agent-context`，不依赖 Runtime、CLI、HTTP 或具体 Provider；核心能力不读取 stdin、不打印 stdout、不弹出终端审批、不调用 `process::exit()`；API 调用与审批由上层组合，Loop 不感知前端交互。
- 初步来源：`docs/research/implementations/` 下五份 Loop 相关笔记（`codex/README.md`、`deepseek-harness/agent-loop.md`、`opencode/README.md`、`pi-agent/README.md`、`claude-code/README.md`）。这些笔记来自旧研究计划，链接指向的旧计划与旧专题目录已不存在，取证阶段需要按 v5 更新链接并核对覆盖范围。相邻专题 AGENT-002 至 AGENT-006 的需求基线与设计只作为交界参考，不在本专题复制结论。

## 失效条件

- 若调研发现 Loop 的控制流无法与 Model、Tools、Context、Session 或 Runtime 的职责分开，或来源的 Turn/Step 模型差异大到无法形成可判定的共同需求，则调整方向或收窄范围。
- 若缺少可复核来源证据（例如 Claude Code 未公开 Loop 实现）导致某类行为无法判定，则登记缺口或缩小问题范围，不用产品行为推测代替。
- 若现有来源笔记的覆盖范围不足以支持当前问题，且补证需要新来源或超出范围，则缩小问题范围并记录。
