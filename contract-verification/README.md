# 契约验证

本目录保存方案设计阶段的契约验证代码。组成、三类用例和规则见 [`../docs/workflow/contract-verification.md`](../docs/workflow/contract-verification.md)，本文件只说明目录约定。

它和另外两处代码的区别：

| 位置 | 内容 | 何时可以写 |
| --- | --- | --- |
| `contract-verification/<专题>/` | 契约骨架、端口桩、最简实现和用例 | 方案设计阶段，设计确认之前 |
| `crates/` | 能力 Crate 的实际实现 | 设计经用户确认之后 |
| `experiments/` | 一次性、可丢弃的实验 | 设计经用户确认之后 |

目录约定：

- 每个专题一个子目录，目录名用专题编号加能力名，例如 `AGENT-003-tools/`。子目录是根 Workspace 的成员，随 `cargo test --workspace` 运行。
- 使用方代码、场景用例和探针用例分开放，文件名能看出是哪一类；场景用例标明判定场景编号。
- 子目录的 README 写明要验证的问题、文件组成、运行命令和通过条件；结果记录在专题设计文档里，不在这里另存一份。
- 研究工作流的写入 Hook 暂不检查本目录。
