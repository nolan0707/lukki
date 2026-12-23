# 取证索引

> 来源笔记写入 `docs/research/`，本文件只登记索引与覆盖情况，不复制来源笔记，不评价方案。覆盖方式与结论边界见 [`../../workflow/evidence.md`](../../workflow/evidence.md)，验收标准见 [`../../rubrics/evidence.md`](../../rubrics/evidence.md)。

## 来源与覆盖

| 来源 | 固定版本或读取日期 | 覆盖方式 | 实际阅读范围 | 未读与排除范围 |
| --- | --- | --- | --- | --- |
| [claude-code](../../../research/implementations/claude-code/agent-runtime.md) | 官方动态文档，2026-12-10 读取；无固定 commit | 官方目录筛查，加直接相关正文定向选读 | 英文官方目录（53,837 字符、446 行、223 页）及采用页面正文：SDK 概览、headless、agent-loop、streaming 模式、SDK 与 CLI sessions、user-input、SDK permissions、streaming-output、TypeScript 与 Python SDK 契约、SDK configuration、hooks、interactive-mode、observability、monitoring-usage、cost-tracking、plugin-evals，及两篇官方工程文章 | 其余约 200 页正文；入门、迁移与排障材料；权限与安全策略全集；自定义工具、MCP、子代理、skills、plugins 等工具内部；托管与云、IDE、部署环境；非英文目录；私有实现；Loop、Session、Context、Tools 内部算法；动态文档与文章不能当作固定源码事实 |
| [codex](../../../research/implementations/codex/agent-runtime.md) | `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 固定版本路径核对 | 工作树缺失文件按同一 SHA 的 Git Blob 读取；`codex-rs/` 的 `core/src/`、`session/`、`tasks/`、`thread_manager/`、`core-api/src/`、`protocol/src/`、`app-server/` 三个请求处理文件、`core/tests/suite/` 直接相关测试与 `codex-rs/README.md`、`docs/protocol_v1.md` | `thread_manager/registry.rs`、`shutdown.rs` 的 Blob 补取失败；`resume.rs` 与 `bazel.md` 排除；app-server 其余协议、认证、连接与重放实现；Model、Tools、Context、rollout 内部算法与完整 Provider 协议；测试只作静态阅读，未执行 |
| [deepseek-harness](../../../research/implementations/deepseek-harness/agent-runtime.md) | `841f76d3c51966375ebed9b25512ebce4ac02079` | 固定版本路径核对，候选定向选读 | 固定树筛查 `packages/core/agent/`、`packages/core/agent-loop/`、`packages/interaction/user-approval/`、`user-questions/`、`packages/bundle/{base,sdk-minimal}/`、`apps/cli/src/`、`docs/`、`docs/subsystems/`、`vendor/cordis/src/` 及 `BENCHMARK.md`；上述路径中直接相关的 TypeScript 源码、中文文档与静态测试 | `vendor/cordis/src/{fiber,events,context}.ts` 的 Blob 未物化；英文配对文档；完整 Provider adapter、Tools、Session、Context 内部算法；完整 CLI/HTTP/SDK 外部协议、Web 产品与分布式部署；测试未执行 |
| [opencode](../../../research/implementations/opencode/agent-runtime.md) | 主版本 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 只核对元数据 | 固定版本路径核对 | `packages/core/src/session/` 与 `execution/`、`runner/`、`core/test/`、`bus.ts`、`instance.ts`、`location-lifecycle.ts`、`form.ts`、`permission.ts`、`packages/schema/src/`、`packages/server/src/routes.ts` 及直接相关测试 | `core/src/session.ts`、`location.ts`、`location-services.ts`、`location-service-map.ts`、`server/src/options.ts`、`core/perf/session.bench.ts` 与 `core/README.md`、`specs/v2/` 文档的 Blob 未取得；server 的 event-feed、权限与删除交互测试；其余 Session、Loop、Tools、Provider 实现与测试；补充版本未用于行为证据；测试未执行 |
| [pi-agent](../../../research/implementations/pi-agent/agent-runtime.md) | `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 固定版本路径核对，直接相关文件定向选读 | `packages/agent/{src,test}/`、`packages/coding-agent/{src/core,docs,test}/`、`packages/durable/{src/harness,docs,test}/` 中运行外观、调度、提交与持久恢复、取消和清理相关的源码、测试与随仓库文档 | `packages/durable/test/harness-cancellation-barrier.test.ts` Blob 未物化；`harness-{ownership,signals,idle-scopes}` 测试、`live.ts`、`prompt.ts`、`docs/suspendable/`、`packages/agent/README.md` 排除；完整 Provider、工具、TUI、RPC、MCP 与外部协议；`packages/evals/`；`SessionManager` 内部、压缩与存储算法；测试未执行 |

各来源 README 只用于定位和确认来源版本，不提供事实条目。各笔记中的推断与假设保留在原文“推断与假设”“失败、差异与限制”等小节，不在此重复。

## 事实条目与证据定位

| 编号 | 事实 | 类型 | 来源与证据定位 |
| --- | --- | --- | --- |
| E1 | Claude Code 公开资料区分 Run/Query、turn、Session、后台任务运行和审批请求的标识与生命周期，不能用其中一个替代其余 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”1 |
| E2 | Claude Code 的公开契约把提交、准入、开始、结果、流结束和进程退出作为独立语义；未公开处只保留为设计问题 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”2 |
| E3 | Claude Code 的事件消费者需要处理重复状态、迟到任务消息、结果序号检查和特定全量快照修复；公开资料没有宣称全事件可靠投递 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”3 |
| E4 | Claude Code 的中断契约分别表达当前 response、仍排队输入、旧消息 drain、后台工作和外部副作用 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”4 |
| E5 | Claude Code 将权限前置裁决与宿主审批路由分开，重复请求幂等和跨进程 deferred 等待各有适用条件 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”5 |
| E6 | Claude Code 将 Session 事实恢复与进程、后台任务、Monitor 和其他运行资源的恢复分开，并显式处理同 Session 多写者 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”6 |
| E7 | Claude Code 的观察性数据同时记录关联 ID、进程作用域和测量缺口；可能丢失的遥测导出不能替代权威运行事实 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”7 |
| E8 | Claude Code 资料中的评价线索先检查错路由、未结算、结果缺口和残留资源，再比较调度时延、资源效率与下游任务结果；异常和不可比样本单独报告 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-runtime.md)“汇入专题的候选机制”8 |
| E9 | Codex 将命令入队、路由准入、TurnStarted 和 Turn 终态作为不同的可观察阶段 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”1 |
| E10 | Codex 使用 Session 级活动槽协调 start 与 steer，pending、admitted 和 finishing 可区分 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”2 |
| E11 | Codex 分离 Thread、Submission、Turn、root Turn、审批和补充输入的关联 ID；`Event.id` 不承担唯一事件序号职责 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”3 |
| E12 | Codex 拒绝输入时不记录、不进入执行队列、不应用设置；已入队命令不因回复 waiter 消失而自动撤销 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”4 |
| E13 | Codex 使用有界命令通道传播接收背压，无界事件通道的慢消费者代价需要单独评估 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”5 |
| E14 | Codex 用 originating Turn、可选 expected Turn 和一次性 oneshot 等待者路由审批与补充输入，未知或重复回复不重复解决 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”6 |
| E15 | Codex 的旧任务完成必须通过活动槽和对象身份检查，不能结算替代它的新 Turn | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”7 |
| E16 | Codex 的取消组合协作令牌、有限宽限、强制 abort、自定义清理、等待者清理和终态发布；配置宽限不等于取消时延保证 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”8 |
| E17 | Codex 的关闭区分执行停止、后台资源清理、持久化关闭和 ShutdownComplete；批量关闭超时不等于清理完成 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”9 |
| E18 | Codex 区分冷加载、显式恢复同 Turn、挂起移交和进程崩溃，不把历史恢复自动等同于任务恢复 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”10 |
| E19 | Codex 资料中的评价线索先检查错路由、重复终态和残留资源，再比较等待、取消时延和 Runtime 附加成本；静态测试不能替代这些运行测量 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-runtime.md)“汇入专题的结论”11 |
| E20 | DeepSeek Harness 让消费方依赖 Registry/Agent 契约，Factory 由具体 Loop 提供，由组合根选择能力集合 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”1 |
| E21 | DeepSeek Harness 中 Agent 与 Session 共用 ID，但 handle、owner Context、Loop provider、scope 和 writer 分别承载不同的所有权与拆除能力，清理捕获精确 entry | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”2 |
| E22 | DeepSeek Harness 的持久输入队列区分 next-turn 与 next-step、唤醒与不唤醒、认领与退回，并明确 pending-only 查重不是全局幂等 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”3 |
| E23 | DeepSeek Harness 分开输入接收、turn 终态、Agent 静止、Session 持久化和 disposal，不将 `whenIdle` 当作逐 Run 结果 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”4 |
| E24 | DeepSeek Harness 的协作取消包含首因、keepInbox、唤醒窗口、disposal 停止接纳和 quiescence 等待 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”5 |
| E25 | DeepSeek Harness 的恢复边界由写所有权、interrupted closers、inbox claim 和结果不明工具副作用共同构成 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”6 |
| E26 | DeepSeek Harness 的审批按 ApprovalRequestId 或 open turn 一次结算，continued 回复按 ToolCallId、exact live root 和 inbox 路由，两者生命周期不同 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”7 |
| E27 | DeepSeek Harness 将持久 Session 事实、实时 emit、有序 serial、决策 waterfall 和独立 telemetry 分型，分别定义等待、异常和交付边界 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”8 |
| E28 | DeepSeek Harness 把协作 teardown、应用树 dispose 和进程强制退出作为三层关闭机制，评价分别观察终态生成、持久化和资源释放 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”9 |
| E29 | DeepSeek Harness 的评价线索先检查命令、事件、审批路由、turn 配对和清理，再比较时延、公平性、容量和下游任务结果；没有运行证据时只保留候选指标 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-runtime.md)“可汇入专题的候选机制”10 |
| E30 | OpenCode 分离命令持久准入、执行唤醒、Started 和 busy period 终态，不把提交返回值兼作完成通知 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”1 |
| E31 | OpenCode 以 Session ID 为串行键并允许不同键并行，公平性、全局容量和背压留作独立策略 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”2 |
| E32 | OpenCode 用持久 inbox 区分 steer、queue 和 control，并用 doorbell 合并执行唤醒 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”3 |
| E33 | OpenCode 区分 volatile subscribe 与 durable replay/follow，用 aggregate seq 和 synced 水位支持核对，但不宣称可靠外部传输 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”4 |
| E34 | OpenCode 将 interrupt 接受、执行终态和 awaitIdle 清理完成分开，并处理清理期新输入与 successor | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”5 |
| E35 | OpenCode 用写前 claim 发现未完成执行，shutdown 保留、正常终态释放并设置恢复预算；恢复只提供至少一次语义，外部副作用需另行处理 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”6 |
| E36 | OpenCode 按 Location 结算内存中的 Permission/Form 等待点，按 Session inbox 路由补充输入，不混淆内存等待点和持久执行恢复 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”7 |
| E37 | OpenCode 的评价线索先验证命令、事件、终态和清理，再比较时延与资源开销，并针对没有独立 Run ID、持久化可配置和无界实时队列设计额外观察 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-runtime.md)“汇入专题的结论”8 |
| E38 | Pi Agent 的低层 `packages/agent` 提供单 active run 包装和异步监听者结算，可观察同实例并发与监听者背压 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-runtime.md)“汇入专题的结论”1 |
| E39 | Pi Agent 的 coding-agent 层区分 Run、settled 和 Session 替换，并呈现准备期 busy、自动活动完成边界、Session 历史恢复及 abort→dispose→rebind 清理 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-runtime.md)“汇入专题的结论”2 |
| E40 | Pi Agent 的 Durable 层以 Submission、TaskInvocation 和持久恢复处理命令去重、持久队列、跨重开执行、调用失效、后台所有权和 join 后资源释放 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-runtime.md)“汇入专题的结论”3 |
| E41 | Pi Agent 笔记留下四类待研究问题：Run 的公共标识与终态模型；公共事件与内部背压的分层；审批决定的稳定标识、超时和重复语义；跨 Session 调度、公平性、容量和运行效果的直接验证 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-runtime.md)“汇入专题的结论”末段 |

来源笔记中的推断与假设保留在原笔记的“推断与假设”“失败、差异与限制”等小节，不在此重复。
