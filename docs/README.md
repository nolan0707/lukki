# 文档导航

## 新会话阅读顺序

1. [`CURRENT_STATUS.md`](CURRENT_STATUS.md)：了解已经完成的工作、限制和下一步。
2. [`WORKFLOW.md`](WORKFLOW.md)：查看研究阶段、确认关卡和文档维护规则。
3. [`../README.md`](../README.md)：了解项目目标、能力边界和基本命令。
4. [`architecture/overview.md`](architecture/overview.md)：查看模块职责和交互方式。
5. [`architecture/adr/README.md`](architecture/adr/README.md)：修改架构前阅读相关决策。
6. 当前专题目录：继续具体研究或实现。

仓库根目录的 [`CLAUDE.md`](../CLAUDE.md) 还记录了 Claude Code 的协作约束。

## 文档分工

| 位置 | 记录内容 | 不应记录 |
| --- | --- | --- |
| `CURRENT_STATUS.md` | 当前进度、验证状态、下一步和待决问题 | 完整架构说明或历史流水账 |
| `WORKFLOW.md` | 研究流程、阶段确认和 Obsidian 操作规则 | 当前专题进度或具体设计 |
| `roadmap.md` | 阶段目标和候选专题 | 已经完成的功能清单 |
| `architecture/` | 当前工作架构及其决策原因 | 未经验证的接口细节 |
| `research/` | 外部资料、源码分析和证据 | 本项目最终设计 |
| `topics/` | 本项目的计划、方案、实验、交付和状态 | 大段重复的源码阅读笔记 |
| `tooling/` | 工程辅助工具的规划、规则、状态机和开发流程 | 技术研究专题或已经实现的功能声明 |
| `../experiments/` | 一次性实验及复现说明 | 必须长期维护的正式实现 |
| `../evals/` | 评测方法、数据和结果约定 | 普通单元测试 |

## Obsidian 与写作分工

仓库根目录同时是 Obsidian Vault。所有现有和新增的项目 Markdown 都按 `obsidian:obsidian-cli` 技能流程创建和维护，具体操作、写入限制及现有文档基线见 [`WORKFLOW.md`](WORKFLOW.md#obsidian-文档维护)。

长文或含反斜杠的内容按该技能规定直接写入笔记文件，再使用 CLI 读取、搜索和维护链接；这不改变统一的管理入口。重命名和移动使用 CLI，保留相对 Markdown 链接，不批量转换成 WikiLink。

新建或重写的中文 Markdown 文档使用 `humanizer-zh` 技能处理最终稿。该技能安装在 `~/.claude/skills/humanizer-zh`，版本见 `CURRENT_STATUS.md`。

润色时保留技术含义、事实强度、时间、条件和完成状态，不修改代码、命令、路径、链接目标和显式 ID。技术文档不需要强行口语化，也不通过自评分或 AI 检测结果判断质量。

如果当前 Claude Code 进程尚未加载该技能，先读取安装后的 `SKILL.md` 并按其中规则处理，不能把未加载说成已调用。

## 文档更新

- 完成一个阶段后更新 `CURRENT_STATUS.md`，不必逐条记录聊天过程。
- 改变 Crate 职责、依赖或交互规则时更新对应 ADR。
- 引用开源实现时记录仓库版本，优先使用带 commit SHA 的链接。
- 将计划、正在验证和已经实现分开写，避免读者误判项目状态。
