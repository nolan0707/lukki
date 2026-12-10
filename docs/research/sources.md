# 资料来源索引

本文件登记跨专题引用的一手资料。开源项目的详细分析放在 `implementations/`，这里只提供来源和状态索引。计划阅读、实际阅读和运行验证分别记录，不用登记来源代替取证。

受控 Topic 的 `control/sources.json` 保存结构化覆盖判定，案例 Markdown 保存实际阅读证据与技术分析，本文件只保存跨专题索引。三者通过相同的 `source_id` 和案例路径关联。`待确认` 阶段可以准备来源标识；只有唯一关联的 Topic 处于 `待确认` 或计划确认有效的 `调研中` 时，宿主才允许修改本索引，避免无法判断变更属于哪个专题。

| 资料 | 类型 | 固定版本 | 调研日期 | 使用情况 |
| --- | --- | --- | --- | --- |
| [DeepSeek Harness 仓库](https://github.com/deepseek-ai/deepseek-harness) | 开源项目 | `841f76d3c51966375ebed9b25512ebce4ac02079` | 2026-12-02；2026-12-04 更新；Session 于 2026-12-06 取证；Context 于 2026-12-10 取证 | `source_id: deepseek-harness`；初步官方文档调研和 [Agent Loop 源码调研](implementations/deepseek-harness/agent-loop.md)已完成；[AGENT-002 Session 案例](implementations/deepseek-harness/agent-session.md)已完成固定版本路径核对，未运行测试；[AGENT-003 Tools 案例](implementations/deepseek-harness/agent-tools.md)已于 2026-12-09 完成核心固定树核对、官方文档阅读和定向选读，保留超时策略资料缺失、部分选读、外部协议及运行验证边界；[AGENT-004 Context 案例](implementations/deepseek-harness/agent-context.md)已完成固定版本递归树筛查和直接相关源码、测试及文档选读，保留包内测试、Provider 与 TokenMeter 实现、语义和下游评价、权限隐私及运行验证边界 |
| [Cordis 入门](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/cordis-primer.zh.md) | 官方文档 | 同上 | 2026-12-02 | 已阅读并核对核心概念 |
| [DeepSeek Harness 架构](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/architecture.zh.md) | 官方文档 | 同上 | 2026-12-02 | 已阅读并核对服务、事件和核心包说明 |
| [Claude Code 仓库](https://github.com/anthropics/claude-code) | 官方仓库 | `310ef75bcc816862fb61543c309ac7a5ebdb15eb` | 2026-12-04；Session 动态文档于 2026-12-06 读取；Context 动态资料于 2026-12-10 读取 | `source_id: claude-code`；[Loop 来源核验](implementations/claude-code/README.md)：公开 mods 不是核心 Loop，源码来源已停止；[AGENT-002 Session 官方资料案例](implementations/claude-code/agent-session.md)已完成公开目录筛查，私有实现缺口保留；[AGENT-003 Tools 官方资料案例](implementations/claude-code/agent-tools.md)已于 2026-12-09 完成英文官方目录筛查和直接相关正文阅读，保留私有实现、运行验证、版本兼容和实验功能边界；[AGENT-004 Context 官方资料案例](implementations/claude-code/agent-context.md)已完成英文目录筛查和直接相关资料阅读，保留私有实现、动态一致性、投影评价、运行验证及定向选读边界 |
| [Building effective agents](https://www.anthropic.com/research/building-effective-agents) | Anthropic 官方文章 | 2024-12-19 | 2026-12-04 | 已核对 Agent/Workflow 边界、基本 Loop、停止与测试原则 |
| [Effective harnesses for long-running agents](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents) | Anthropic 官方文章 | 2025-11-26 | 2026-12-04 | 已核对长时运行、恢复和完成判定的实验事实及适用限制 |
| [Building agents with the Claude Agent SDK](https://www.anthropic.com/engineering/building-agents-with-the-claude-agent-sdk) | Anthropic 官方文章 | 2025-09-29 | 2026-12-05 | 已核对三阶段反馈 Loop、上下文与工具职责、三类验证方式及其限制；不作源码证据 |
| [Claude Code: Best practices for agentic coding](https://www.anthropic.com/research/claude-code-best-practices) | Anthropic 官方文章 | 2025-04-18；页面声明已停止维护 | 2026-12-05 | 已阅读相关章节及维护声明；只保留历史使用建议，当前行为以现行文档为准 |
| [Claude Code 官方文档索引](https://code.claude.com/docs/llms.txt) | 官方动态文档索引 | 无固定 commit | 2026-12-05 | 已筛查英文目录并补入四份直接相关 SDK 文档及现行最佳实践；索引不作行为证据 |
| [How Claude Code works](https://code.claude.com/docs/en/how-claude-code-works) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对 Loop、工具反馈、会话、压缩、Esc 和排队输入的公开产品行为 |
| [Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对 SDK 与 Claude Code 的关系和公开能力边界；未运行 SDK |
| [How the agent loop works](https://code.claude.com/docs/en/agent-sdk/agent-loop) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对公开控制流、Turn 与消息、工具执行、并行、限制、结果和 hooks 交界 |
| [Send messages to a running agent](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对运行中输入、逐响应结果、interrupt 及未读消息保留 |
| [Work with sessions](https://code.claude.com/docs/en/agent-sdk/sessions) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对 continue、resume、fork、本地事实与跨主机恢复边界 |
| [Handle approvals and user input](https://code.claude.com/docs/en/agent-sdk/user-input) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对审批暂停、allow/deny 回送、拒绝反馈及 defer 入口 |
| [Best practices for Claude Code](https://code.claude.com/docs/en/best-practices) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对验证反馈、Stop hook 有界续跑、运行中纠正和无人值守限制 |
| [Hooks reference](https://code.claude.com/docs/en/hooks) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对工具前后、批次结算、权限、停止、失败、会话结束及异步 hook 的控制语义 |
| [Run Claude Code programmatically](https://code.claude.com/docs/en/headless) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对后台工作退出、SIGTERM、API retry 事件和会话继续 |
| [CLI reference](https://code.claude.com/docs/en/cli-reference) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对 continue、resume、fork、预算、输入输出与权限相关参数 |
| [Manage sessions](https://code.claude.com/docs/en/sessions) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对恢复内容、后台工作、并发写入、fork 和 transcript 存储边界 |
| [Permissions](https://code.claude.com/docs/en/permissions) | 官方动态文档 | 无固定 commit | 2026-12-05 | 已核对 allow/ask/deny、权限模式及 hooks 优先级；未展开完整权限产品策略 |
| [Pi Agent 仓库](https://github.com/earendil-works/pi) | 开源项目，MIT | `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 2026-12-04；Session 于 2026-12-06 至 2026-12-07 取证；Context 于 2026-12-10 取证 | `source_id: pi-agent`；[Agent Loop 源码调研](implementations/pi-agent/README.md)已完成；[AGENT-002 Session 案例](implementations/pi-agent/agent-session.md)已完成固定树核对，区分低层 Agent、coding-agent 与 Experimental Durable，未运行测试；[AGENT-003 Tools 案例](implementations/pi-agent/agent-tools.md)已于 2026-12-09 完成固定树核对和直接相关源码、测试及文档选读，保留五份 Blob 缺失、恢复语义、外部执行及运行验证边界；[AGENT-004 Context 案例](implementations/pi-agent/agent-context.md)已完成固定树核对和低层 Agent、coding-agent、Durable 及 evals 定向选读，保留九份 Blob 缺失、投影语义评价、运行验证及覆盖范围边界 |
| [Codex 仓库](https://github.com/openai/codex) | 开源项目，Apache-2.0 | `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 2026-12-04 至 2026-12-05；Session 于 2026-12-06 至 2026-12-07 取证；Context 于 2026-12-10 取证 | `source_id: codex`；[Agent Loop 源码调研](implementations/codex/README.md)已完成；[AGENT-002 Session 案例](implementations/codex/agent-session.md)保留 recorder、本地恢复读取和 writer lock 等正文缺口，未运行测试；[AGENT-003 Tools 案例](implementations/codex/agent-tools.md)已于 2026-12-09 完成固定树核对和直接相关源码、测试选读，保留三份 Blob 缺失、统一校验、外部副作用恢复及运行验证边界；[AGENT-004 Context 案例](implementations/codex/agent-context.md)已完成固定树筛查和直接相关源码、测试及 README 定向阅读，保留 ContextManager、指令模板、截断实现和多份测试缺失，以及投影评价、运行验证和文档覆盖边界 |
| [OpenCode 仓库](https://github.com/anomalyco/opencode) | 开源项目，MIT | 主要 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充测试 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` | 2026-12-04 至 2026-12-05；Session 于 2026-12-06 至 2026-12-07 取证；Context 于 2026-12-10 取证 | `source_id: opencode`；[Agent Loop 源码调研](implementations/opencode/README.md)已完成，未运行测试；[AGENT-002 Session 案例](implementations/opencode/agent-session.md)已完成主版本固定树核对和定向选读，保留部分投影、事件版本、旧格式迁移和跨进程运行缺口；补充版本只核对元数据，未作为 Session 行为证据；[AGENT-003 Tools 案例](implementations/opencode/agent-tools.md)已于 2026-12-09 完成主版本固定树核对和定向选读，补充版本未使用；保留缺失 blob、运行验证及通用互斥、超时、重试和背压边界；[AGENT-004 Context 案例](implementations/opencode/agent-context.md)已完成主版本固定树核对和直接相关源码、测试及规范选读，补充版本未用于行为证据；保留本地压缩实现、多份规范和 Blob 缺失、截断语义待核对差异、投影评价及运行验证边界 |

## 后续登记

新增资料必须服务于已确认的 Topic 研究计划，并说明它补充的证据。案例笔记统一使用 [`_template/case-study.md`](_template/case-study.md)，区分文档事实、源码事实、运行事实、推断和假设。资料登记不等于来源覆盖证明；覆盖方式、直接相关候选的采用或排除、未读边界和动态文档日期在案例笔记中核对。同一来源内补全已确认资料类型的覆盖不需要重新登记为新来源。

选择新版本继续研究时保留旧记录，并说明版本差异，避免无声替换已有结论的依据。后续研究 Codex 或其他 Agent 项目时按同样格式登记，不因路线图中出现项目名称就提前创建研究实例。
