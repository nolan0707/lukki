# 取证索引

> 来源笔记位于 `docs/research/implementations/`，本文件只登记索引与覆盖情况，不评价方案。来源事实、本质推导、假设与项目约束在综合阶段分别标注。

## 来源与覆盖

| 来源 | 固定版本或读取日期 | 覆盖方式 | 实际阅读范围 | 未读与排除范围 |
| --- | --- | --- | --- | --- |
| Claude Code（`claude-code`） | 官方动态文档，读取日期 2026-12-09；无固定 commit | 官方目录筛查 | 官方文档索引与直接相关页面：自定义工具声明与 schema、工具注册与延迟加载、权限/审批/hooks、MCP 工具交界、流式输入、取消、并行、进度、Code Mode（experimental，仅作替代路径） | 私有实现未读；未运行验证；公开资料无法证明私有分发、实际并发上限、取消及时性、外部资源释放、崩溃恢复和副作用恰好一次；Code Mode 不作为稳定核心契约 |
| Codex（`codex`） | commit `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 固定版本路径核对，定向阅读源码与测试 | `codex-rs/tools/src/` 共享声明/输入/执行/输出/错误契约；`codex-rs/core/src/tools/` 注册、路由、并行、生命周期、编排、审批交界、已执行调用记录、handlers；`function_tool.rs` 取消转换 | 部分克隆缺固定 blob 且远端取件失败（`spec_plan.rs`、`registry_tests.rs`、`mcp_tool_call.rs` 等）；遥测与追踪测试排除；第三方测试未运行 |
| DeepSeek Harness（`deepseek-harness`） | commit `841f76d3c51966375ebed9b25512ebce4ac02079` | 固定版本路径核对，按研究问题定向阅读源码与测试 | `packages/core/tools/` 契约、注册组合、声明快照、共享执行流水线、批次调度、结果与直接测试；`packages/guard/timeout-policy/` 源码；Loop/Session 直接交界（`agent.ts`、`repair.ts`、`tool-history.ts`） | 超时策略中文 README 与测试 blob 缺失且取件网络失败；部分测试排除（`execution-signal-types`、`gen-tool-catalog`、`guidance`、`schema` 等）；未读远程分发实现；未运行验证 |
| OpenCode（`opencode`） | 主要 commit `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充测试 commit 未使用 | 固定版本路径核对 | `packages/ai/src/tool.ts`、`tool-runtime.ts`；`packages/core/src/tool.ts`、`tool/runtime.ts`；`packages/schema/src/tool.ts`；`session/runner/step.ts`、`session/runner/llm.ts`（425—489 行，遗留调用结算）、`publish-stream-event.ts`；`model-request.ts`、`execution/restart.ts`、`tool-output.ts`；`specs/v2/tools.md` 与直接测试 | 部分固定版本 blob 无法取得（如输出投影内部实现）；`tool-output.test.ts` 等补充覆盖未读；未运行验证；补充测试 commit 未使用 |
| Pi Agent（`pi-agent`） | commit `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 固定版本路径核对加直接相关文件定向阅读 | `packages/agent/` 工具契约、声明与可执行集合、参数校验、批次执行、结果关联、事件、取消、`Agent` 包装；`packages/coding-agent/` 注册表、曝光策略、扩展准入、嵌套调用交界；`packages/ai/` 直接依赖的校验与类型 | `nested-tool-calls.ts` 与相关测试、`tools-manager.test.ts`、`coding-agent/package.json` 等缺 blob 且取件网络失败；未覆盖模型服务已执行的工具与外部协议服务端执行；未运行验证 |

## 事实条目与证据定位

以下条目只登记来源笔记中的定位入口，具体事实与证据类型以来源笔记为准：

- **Claude Code**：声明/注册/调用/结果、权限与审批、hooks、MCP 交界、取消与并行、可观察性、Code Mode 替代路径——见 `docs/research/implementations/claude-code/agent-tools.md` 的“对研究问题的回答”“实际阅读记录”。
- **Codex**：共享工具声明与执行契约、注册与路由、并行、生命周期与编排、审批交界、取消转换、MCP 输出投影、结果归属——见 `docs/research/implementations/codex/agent-tools.md` 的“按研究问题的回答”“端到端调用与结果流”“实际阅读记录”。
- **DeepSeek Harness**：工具契约、注册表与批次、声明快照、执行流水线、信号与取消、JSON Schema 受支持子集与路径化违规、超时策略、Session 缺失结果修复——见 `docs/research/implementations/deepseek-harness/agent-tools.md` 的“对研究问题的回答”“技术方案系统分析”“实际阅读记录”。
- **OpenCode**：通用内存工具运行时与 Core 持久化执行器、请求级工具快照、持久化工具事件、权限拒绝、取消、恢复、结果输出限界、并发与结果顺序——见 `docs/research/implementations/opencode/agent-tools.md` 的“对研究问题的回答”“技术方案系统分析”“实际阅读记录”。
- **Pi Agent**：工具类型与校验、声明与可执行集合、批次执行、事件、取消、扩展钩子、嵌套调用复用准入——见 `docs/research/implementations/pi-agent/agent-tools.md` 的“对研究问题的回答”“技术方案系统分析”“实际阅读记录”。

## 范围调整后的证据登记

2026-12-18 方向范围调整（扩展对调用的干预纳入；由模型服务自行执行的工具不纳入）。本次没有新增来源，也没有新读资料；相关事实都在上表的实际阅读范围内，这里只登记定位和缺口。行号指 `docs/research/implementations/<来源>/agent-tools.md`。

- **扩展干预的事实定位**：Codex 执行前阻止与执行后拒绝或改写（L150、L266）；DeepSeek Harness 执行前决定、环绕执行包装链与超时策略包、执行后结果替换（L146、L172、L212、L231—L235）；OpenCode 请求 hook 改写定义、`execute.before` 与 `execute.after`（L144、L146）；Pi Agent `beforeToolCall`、`afterToolCall` 与扩展 `tool_call`、`tool_result`（L106、L231）；Claude Code hooks、mod 与权限回调（L200、L261—L263、L279）。
- **扩展干预的缺口**：Codex 笔记没有写明 hook 由谁提供；OpenCode 只读了插件的公共 hook 形状（`packages/plugin/src/effect/tool.ts`）；Claude Code 的 Hooks guide 未读、Mods reference 已排除，mod 与 hook 的事实只来自已读的事件与参考页面；五个来源都没有运行验证。
- **由模型服务自行执行的工具**：Codex、OpenCode、Claude Code 的笔记有交界事实（Codex L59、L122；OpenCode L136；Claude Code L172），DeepSeek Harness 与 Pi Agent 未覆盖。方向已明确不纳入，不再补证。

## 未读与缺口汇总

- 五个来源均无运行验证结果，只有静态源码/文档事实。
- Codex、DeepSeek Harness、OpenCode、Pi Agent 存在部分固定版本 blob 缺失；这些缺口只限制对应文件的结论范围。
- Claude Code 只读动态官方文档，未读私有实现，覆盖边界为文档事实。
