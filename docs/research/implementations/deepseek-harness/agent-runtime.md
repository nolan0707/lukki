# deepseek-harness：Agent Runtime 案例

## 基本信息

- `source_id`：`deepseek-harness`
- 仓库：`deepseek-ai/deepseek-harness`
- 固定版本：[`841f76d3c51966375ebed9b25512ebce4ac02079`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079)
- 调研日期：2026-12-10；各资料实际范围见[实际阅读记录](#实际阅读记录)
- 许可证：固定版本 [`LICENSE`](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/LICENSE) 为 MIT License，Copyright (c) 2026 DeepSeek。
- 本地固定树核验：HEAD 与固定提交一致，提交对象类型为 `commit`；最后复核时工作区仅有 `## HEAD (no branch)`，未显示文件改动。
- 覆盖方式：固定版本路径筛查和定向选读，不是整个仓库或相关包的完整覆盖。
- 运行状态：**未运行**。本次没有执行第三方构建、脚本、测试、网络服务或真实模型，也没有安装工具或修改第三方仓库。下文“测试预期”均指固定版本测试源码的静态阅读结果，不是测试通过事实。

本案例只回答 AGENT-005 的八个 Runtime 研究问题。既有 Loop、Session、Context、Tools 案例只用于定位，不继承其覆盖范围或行为结论。第三方文档和源码在这里只作为待核对资料；文档事实、源码事实、测试静态预期和调研推断分别标明。本次没有运行事实。

## 研究范围与证据边界

研究对象是前端无关的运行外观、Agent 与 Session 的关联、能力组装、输入与事件、取消、审批、补充输入、恢复和资源清理。为解释这些交界，读取了 Loop 的驱动和 inbox、Session 写句柄的关闭边界、Tools 的调用入口以及组合清单，但没有展开这些相邻能力的完整内部算法。

不展开完整 Model Provider 协议、CLI/HTTP 外部协议、多租户或分布式部署。`apps/cli` 只用于观察组合根和进程关闭期限，不用于设计外部命令或传输协议。

## 固定树筛查与候选处置

固定树筛查覆盖 `packages/core/agent/`、`packages/core/agent-loop/`、`packages/interaction/user-approval/`、`packages/interaction/user-questions/`、`packages/bundle/base/`、`packages/bundle/sdk-minimal/`、`apps/cli/src/`、`docs/`、`docs/subsystems/`、`vendor/cordis/src/` 及根目录 `BENCHMARK.md`、`LICENSE`。下列“采用”只表示列入本案例证据，不表示对应目录已经完整阅读。

| 候选 | 处置 | 理由与范围 |
| --- | --- | --- |
| `packages/core/agent/src/{index,runtime-types,types,dispatch,projection,archive-admission,consumed-work}.ts` 与中文 README | 采用 | 公开 Agent、Registry、Factory、Handle、命令、实时事件、输入结果与关闭交界；逐文件范围见实际阅读记录。 |
| `packages/core/agent-loop/src/{index,agent,inbox}.ts` 与中文 README | 采用 | 具体创建/恢复、单驱动、持久 inbox、turn/step 结算和资源清理主路径。 |
| `resource-lifecycle.spec.ts`、`shutdown-drain.spec.ts`、`input-lifecycle.spec.ts` | 采用 | 静态核对关闭、写句柄 drain、清理失败和发布边界；未执行。 |
| `cancel.spec.ts`、`resume.spec.ts`、`scope-lifecycle.spec.ts` | 采用，定向阅读 | 静态核对取消、恢复、写所有权、创建回滚和共同所有权；只读实际列出的前缀范围，未声称全文覆盖。 |
| `packages/interaction/user-approval/src/index.ts`、`docs/subsystems/approval.zh.md` | 采用 | 审批关联、策略、失败关闭、取消与迟到决定。 |
| `packages/interaction/user-questions/src/index.ts`、`docs/subsystems/user-questions.zh.md` | 采用 | 补充输入的等待点关联、迟到回复、重复校验与恢复投影。 |
| `packages/bundle/base/`、`packages/bundle/sdk-minimal/` 的入口和 `cordis.patch.yml` | 采用 | 组合根怎样选择 Loop、Session、Tools、Model 和交互能力；不展开 Provider 配置全集。 |
| `apps/cli/src/{process-shutdown,profile-boot,bin}.ts` | 采用，限定范围 | 只读取应用树启动、关闭和强制退出边界；`bin.ts` 仅入口前缀。 |
| `docs/subsystems/core.zh.md`、`docs/agent-lifecycle.zh.md`、`docs/cordis-primer.zh.md` | 采用 | 公开运行模型、持久事实与实时事件区分、Cordis 调用语义。 |
| `docs/event-producer-consumer.zh.md`、`docs/subsystems/session-telemetry.zh.md`、`docs/subsystems/boot.zh.md` | 采用，定向阅读 | 核对事件生产者/消费者矩阵、独立观测管线和组合根；生成 API 区块未继续。 |
| `BENCHMARK.md` | 采用 | 核查是否存在 Runtime 专用评价基线、样本、指标或实测结果。 |
| `vendor/cordis/src/{fiber,events,context}.ts` | 明确缺口 | 固定树中定位到路径，但本地 partial clone 缺少 blob，未能阅读；不声称核对了 Cordis 内部 dispose 或事件算法。 |
| 英文配对 README 和英文子系统文档 | 排除 | 中文页面已提供直接证据，未核对全部翻译同步状态，不把配对页面计作独立覆盖。 |
| 完整 Provider adapter、Tools、Session、Context 内部算法 | 排除 | 只保留解释 Runtime 交界所需入口，完整算法属于相邻专题。 |
| 完整 CLI/HTTP/SDK 外部协议、Web 产品和分布式部署 | 排除 | 属于本专题非目标；进程关闭和组合根除外。 |
| 既有 DeepSeek Harness Loop、Session、Context、Tools 案例 | 排除为证据来源 | 只用于定位，本案例的行为结论均重新关联固定版本资料。 |

## 实际阅读记录

下表区分全文、指定行段和文档返回全文。“返回全文”指该次读取工具返回了完整文档内容，不引申为同目录其他资料已覆盖。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- |
| `packages/core/agent/src/index.ts` | 1—690 行，全文 | 源码事实 | Registry、Factory、Handle、创建/恢复委托、同 ID 准入与公告。 |
| `packages/core/agent/src/runtime-types.ts` | 1—432 行，全文 | 源码事实 | Agent 命令、状态、事件 mode、流帧和扩展点。 |
| `packages/core/agent/src/types.ts` | 1—123 行，全文 | 源码事实 | Agent/Session 关系、inbox 与 turn 投影类型。 |
| `packages/core/agent/src/dispatch.ts` | 1—176 行，全文 | 源码事实 | scope carrier、emit 异常隔离和非等待语义。 |
| `packages/core/agent/src/projection.ts` | 1—59 行，全文 | 源码事实 | turn/step 边界投影。 |
| `packages/core/agent/src/archive-admission.ts` | 1—38 行，全文 | 源码事实 | 运行活动报告和 Session 停止触发取消。 |
| `packages/core/agent/src/consumed-work.ts` | 1—132 行，全文 | 源码事实 | 输入 consumed/noop/rejected/failed/stopped/droppedUnrun 分类。 |
| `packages/core/agent/README.zh.md` | 返回全文 | 文档事实 | 公开创建、恢复、所有权、取消和 `whenIdle()` 约定。 |
| `packages/core/agent-loop/src/index.ts` | 1—847 行，全文 | 源码事实 | AgentLoop 依赖、FactoryOwnership、初始化、恢复和 teardown。 |
| `packages/core/agent-loop/src/agent.ts` | 1—727 行，全文 | 源码事实 | ReactLoopAgent 状态机、驱动、turn/step、模型和工具调用交界。 |
| `packages/core/agent-loop/src/inbox.ts` | 1—319 行，全文 | 源码事实 | 持久 splice、认领、退回、清空和中断恢复。 |
| `packages/core/agent-loop/README.zh.md` | 返回全文 | 文档事实 | 默认 Loop、恢复边界、无内置轮次预算和已知关闭限制。 |
| `packages/core/agent-loop/tests/resource-lifecycle.spec.ts` | 返回全文 | 源码事实 | 活动退出前保留资源、清理失败聚合和最终关闭。 |
| `packages/core/agent-loop/tests/shutdown-drain.spec.ts` | 返回全文 | 源码事实 | 两种挂载顺序下 root dispose drain 已缓冲 turn 事件。 |
| `packages/core/agent-loop/tests/input-lifecycle.spec.ts` | 返回全文 | 源码事实 | 清空失败仍取消、maintenance 资源边界和发布等待。 |
| `packages/core/agent-loop/tests/cancel.spec.ts` | 从开头定向读至约 1008 行，未读完全文 | 源码事实 | idle no-op、keepInbox、唤醒窗口、取消结算和工具未派发结果。 |
| `packages/core/agent-loop/tests/resume.spec.ts` | 从开头定向读至约 950 行，未读完全文 | 源码事实 | 写所有权、interrupted closers、认领恢复、工具结果不明和损坏尾部。 |
| `packages/core/agent-loop/tests/scope-lifecycle.spec.ts` | 从开头定向读至约 880 行，未读完全文 | 源码事实 | serial 创建公告、回滚、同 ID 碰撞、Loop 共同所有权和重入清理。 |
| `packages/interaction/user-approval/src/index.ts` | 返回全文 | 源码事实 | ApprovalRequestId、审批事件、策略和 Promise 竞争。 |
| `docs/subsystems/approval.zh.md` | 返回全文 | 文档事实 | 审批词汇、ToolCallId 关联、失败关闭与审计。 |
| `packages/interaction/user-questions/src/index.ts` | 返回全文 | 源码事实 | live root 准入、continued 回复、重复排队防护和计时等待。 |
| `docs/subsystems/user-questions.zh.md` | 返回全文 | 文档事实 | open/continued、超时、迟到回复、恢复和无固定期限等待。 |
| `packages/bundle/base/src/index.ts`、`packages/bundle/sdk-minimal/src/index.ts` | 返回全文 | 源码事实 | 入口本身没有运行 API，实际组合位于 manifest。 |
| `packages/bundle/base/cordis.patch.yml`、`packages/bundle/sdk-minimal/cordis.patch.yml` | 返回全文 | 源码事实 | 两套独立组合树、服务依赖激活和 telemetry 限定配置。 |
| `apps/cli/src/process-shutdown.ts` | 返回全文 | 源码事实 | 5000ms 优雅关闭期限、重复调用合并和强制退出。 |
| `apps/cli/src/profile-boot.ts` | 返回全文 | 源码事实 | profile 组合、启动/关闭错误聚合和信号处理安装。 |
| `apps/cli/src/bin.ts` 及相邻入口输出 | 入口前 81 行及输出中相邻关闭、启动前缀 | 源码事实 | 只确认 CLI 调用组合根，不覆盖命令协议。 |
| `docs/subsystems/core.zh.md` | 1—450 行；后续生成 API 区块未继续 | 文档事实 | 无独立 Run 句柄、MessageId 和 `whenIdle()` 边界。 |
| `docs/agent-lifecycle.zh.md` | 返回全文 | 文档事实 | 持久 Session 事件与实时 `agent/*` 的分工、端到端时序。 |
| `docs/cordis-primer.zh.md` | 返回全文 | 文档事实 | inject/effect 与 emit/serial/waterfall 的调用语义。 |
| `docs/event-producer-consumer.zh.md` | 1—155 行 | 文档事实 | 事件 mode、生产者和消费者矩阵；不含所有应用监听者。 |
| `docs/subsystems/session-telemetry.zh.md` | 返回全文 | 文档事实 | 非阻塞入队、尽力投递、去重键和独立关闭期限。 |
| `docs/subsystems/boot.zh.md` | 1—130 行 | 文档事实 | profile/plugin 启动背景；后续生成 API 未读。 |
| `BENCHMARK.md` | 返回全文 | 文档事实 | 只链接 Python SDK 指南并建议独立 workspace/session ID，无 Runtime 评价结果。 |
| `LICENSE` | 返回全文 | 源码事实 | MIT License 与版权声明。 |

## 术语与事实持有者

- **AgentRegistry / `ctx.agents`**：活 Agent 的进程内注册表和创建/恢复入口，以 `SessionId` 为键。它不是本次资料中的一个独立 `AgentRuntime` 类，但承担了运行实例外观的大部分职责。
- **AgentFactory / AgentLoop**：Factory 是 Registry 与具体 Loop 之间的创建契约；AgentLoop 是默认实现和结构性共同所有者，负责组装、驱动和拆除。
- **Agent / ReactLoopAgent**：公开 Agent 是长寿命运行实例；ReactLoopAgent 是具体驱动。一个 Agent 关联一个同 ID Session，并可顺序执行多个 turn。
- **AgentHandle**：创建者持有的拆除能力。普通 `ctx.agents.get(id)` 只返回裸 Agent，不返回该能力。
- **Run**：本次阅读的公开 Agent、Registry 和 Loop 契约中未见独立 Run 标识或逐提交 Run 句柄。`MessageId` 标识输入和 inbox 事实，turn/step 编号标识持久执行边界，`whenIdle()` 等待整个 Agent 静止；三者不能拼成一个隐式 Run 契约。
- **Inbox**：Agent 的持久待处理输入，分为 `next-turn` 和 `next-step`。持久 splice 是事实，实时 inserted/claimed/discarded 是观察通知。
- **Session 日志**：持久事实源，保存输入、turn/step、assistant、审批等事件。`agent/*` 实时事件用于控制、观察和扩展，不等同于可回放日志。
- **ApprovalRequestId / ToolCallId**：审批请求有独立标识，工具调用标识把审批或用户问题关联到执行等待点；它们都不是 Run ID。
- **idle / running**：公开 Agent 状态。内部维护（maintenance）不是第三种公开状态，拆除（disposal）由 Registry 离开和 `agent/disposed` 表示。

## 八个研究问题的回答

### 问题 1：领域对象、边界、所有者、标识、基数和生命周期

**公开外观与具体 Loop 分离，但没有与 Agent 并列的独立 Runtime 对象。** [`AgentRegistry`][agent-index] 保存 `Map<SessionId, AgentEntry>` 语义的活实例表，`create()`、`resume()` 通过 [`AgentFactory`][agent-index] 委托给具体实现。`AgentLoop` 注入 `agents`、`sessions`、`llm`、`tools`、`systemPrompt`、`sessionProjections` 并提供该 Factory，因此消费方可以依赖 `ctx.agents`，组合根再选择具体 Loop。[`AgentLoop` 依赖声明][loop-index]

| 对象 | 标识与基数 | 所有者和生命周期 |
| --- | --- | --- |
| AgentRegistry | 进程内服务；一个 `SessionId` 至多一个已发布活 Agent | 随 Cordis 服务树存在；创建公告后可通过 `get/list` 观察，拆除时精确移除原 entry。 |
| Agent 与 Session | `agent.id === session.id`；本实现为一个活 Agent 对应一个同 ID Session | AgentLoop 创建两者；Agent scope、Session 写句柄和 Registry entry 是不同资源，分别清理。 |
| AgentHandle | 与一次创建/恢复得到的精确 Agent 关联 | 调用方 owner Context 与 Loop provider 共同构成所有权；handle dispose 或 provider unload 都可进入共享 teardown。 |
| 输入消息 | `MessageId`；一个 Agent 可有多条 next-turn/next-step 消息 | 持久 inbox 持有待处理消息；认领、退回、丢弃和取消由 splice 投影决定。 |
| turn / step | Agent 内编号；一个 Agent 可连续有多个 turn，一个 turn 可有多个 step | ReactLoopAgent 驱动创建并关闭；`turn/start`、`turn/end` 和 step 事件进入 Session 日志。 |
| 实时事件 | 以精确 Agent 为作用域载体（scope carrier）；assistant 帧另有 attemptId、revision、turn、step、index | 进程内发布；没有从该契约推出持久订阅或跨进程投递保证。 |
| 审批 | 独立 `ApprovalRequestId`，并关联 Agent、Session、ToolCallId 和 open turn | 由 user-approval 服务创建，一次性决定或取消结算，审计事件追加到 Session。 |
| 用户问题与回复 | ToolCallId 关联等待点；回复另成为带 MessageId 的用户消息 | open 问题在当前等待中结算；continued 问题可跨 turn 等回复，回复经 inbox 进入后续执行。 |

`AgentEntry` 的 detach 闭包捕获确切 entry，而不是只按 ID 删除，避免旧实例的迟到清理删掉后来同 ID 实例。创建公告采用 serial，公告进行中请求拆除会等待公告边界；已开始公告的创建即使后续监听器失败，也配对销毁通知。[Registry 准入与公告][agent-enter]

**生命周期不是单一状态字段。** 对外只有 idle/running；创建、公告、活动 turn、maintenance、disposal、写句柄关闭和 Registry 离开是不同事实。`whenIdle()` 是 Agent 级收敛等待，不给出某条消息对应哪个终态，也不替代持久 `turn/end` 查询。

### 问题 2：能力组合、单/多运行调度、公平性、背压和资源限制

**组合根选择能力，AgentLoop 在 Agent scope 内组装它们。** base 和 sdk-minimal 的 `src/index.ts` 都明确没有运行 API，实质组合在各自的 `cordis.patch.yml`。base 组合 Session、projection、Agent、AgentLoop、Tools、SystemPrompt、LLM、审批、用户问题和 persistence；sdk-minimal 是另一棵独立最小树，不是叠加 base。manifest 注释明确行顺序不表示加载顺序，激活由服务可用性驱动。[base 组合清单][base-patch] [sdk-minimal 组合清单][sdk-patch]

每次执行时，ReactLoopAgent 在 pre-step 调用 `ToolStep.capture()` 捕获工具步骤并组装 SystemPrompt，模型请求经 `llm` 能力进入，工具批次经 `tools.execute({ calls, signal, agent, log, maxParallelToolCalls, toolStep })` 执行。这里 Runtime 外观没有重新实现 Context 投影或 Tools 框架，而是通过 Loop 使用它们。[ReactLoopAgent 主流程][loop-agent]

**同 Session 与跨 Session 是两种不同调度。**

- 一个 ReactLoopAgent 只有一个驱动，`kick()` 可连续执行多个排队 turn。followup 进入 next-turn，steer 进入 next-step 并唤醒，inject 进入 next-step 但不唤醒。因此同一 Agent 的模型/工具控制流由持久 inbox 和 step 边界串行协调，不是每次提交都启动一个独立并发 Run。
- 不同 Session 可以各有 Agent 和驱动，在进程内独立推进。本次阅读未见跨 Agent 全局调度器、统一队列、配额、公平性算法或总容量上限。
- `maxParallelToolCalls` 默认 10，只限制单 Agent 单 step 的工具批次并行策略，不能解释为 Runtime 全局并发限制。[Loop 工具执行入口][loop-agent]
- inbox 是持久数组，本次实现未见容量上限或入队背压。splice 只检查两个待处理队列中的重复 MessageId，不构成全局命令幂等。[Inbox 实现][loop-inbox]

事件机制也影响调度，但三种 mode 不能混为一谈。官方 Cordis 说明中，`emit` 是非等待通知，`serial` 按序等待，`waterfall` 是环绕决策链。Agent dispatch 对 emit 的同步回调逐个调用并隔离异常，对返回 Promise 只记录 rejection、不等待完成。因此慢异步 emit 消费者不会反向阻塞生产者，同步消费者会占用生产者调用栈；serial/waterfall 的等待则可延迟创建、审批或 turn。[Agent dispatch][agent-dispatch] [Cordis primer][cordis-primer]

这些源码只说明机制，不证明公平性、吞吐、容量或事件交付可靠性。没有运行测量，不能给出相关保证。

### 问题 3：提交、取消、查询、订阅、审批和补充输入的可观察语义

| 操作 | 准入和顺序 | 重复、迟到与终止边界 |
| --- | --- | --- |
| `followup(message)` | 持久追加到 next-turn 并唤醒驱动；在已发布 Agent 上调用 | MessageId 只在当前两个 pending queue 中查重；已认领后的同 ID 再提交不因此获得全局幂等。 |
| `steer(message)` | 持久追加到 next-step 并唤醒；运行中在最近后续 step 边界认领 | 已进入某次 pre-step 批次的消息不会回头改写该批次。 |
| `inject(message)` | 持久追加到 next-step，不主动唤醒 | idle 时可一直等到后续 followup/steer；取消或关闭可丢弃 pending context。 |
| `cancel(cause, options)` | 首因生效，协作式 abort 当前活动；默认清 pending，`keepInbox` 保留待处理输入但仍取消当前活动 | idle 且无活动时是 no-op，不为未来输入预武装取消。取消信号后、新输入到达的窗口会按状态重分类并 latch 唤醒；disposal 后不再接纳新工作。 |
| 状态查询 | `status` 只有 idle/running；持久 turn 投影可查询边界 | idle 不等于某个指定消息已成功；maintenance 和 disposal 不能由该枚举完整表达。 |
| `whenIdle()` | 等待整个 Agent 的驱动及替代工作收敛 | 不是逐提交 Run 结算，也不单独证明写句柄已 close/drain。 |
| 实时订阅 | `agent/*` 以精确 Agent 为 scope；emit、serial、waterfall 各有等待语义 | emit 异常被记录并隔离；无异步慢消费者背压、持久回放或跨进程可靠性承诺。 |
| 审批决定 | 关联 open turn 和新 ApprovalRequestId，经 waterfall 请求决定 | 只有 `allowed-once` 放行；取消赢竞争后，迟到答案会因 Promise 已结算（settlement）而被丢弃。 |
| continued 问题回复 | exact live root Agent、continued projection 和完整未重复回答批次通过后才 `steer` | 同 callId 的重复排队回复以 `REPLY_QUEUED` 拒绝；原前台等待超时后，迟到回复仍可成为后续用户消息。 |

持久事件与实时事件需要分别观察。持久 assistant settlement 在 committed stream end 之前写入；abandoned end 没有对应持久 settlement。stream 帧的 attemptId/revision/index 可帮助识别一次生命周期内的顺序，但不能给实时监听器添加日志回放保证。[实时流帧契约][runtime-types]

`consumed-work.ts` 能把输入后续分类为 consumed、noop、rejected、failed、stopped、droppedUnrun，为“已接收后到底怎样结束”提供测量点。不过它不是一个带独立 Run ID 的命令句柄，也没有替代调用方关联请求与结果。

Session telemetry 是独立观测管线：后端 emit 要非阻塞入队，投递可能丢失或重复，接收端以 `(session.id, session.format_version, event.seq)` 去重；OTel 另有队列和关闭期限。这些限制和机制不能泛化为所有 Runtime 事件的保证。[Session telemetry][telemetry-doc]

### 问题 4：正常、失败、取消、超时、关闭、恢复和迟到结果的一致性

**正常 turn。** ReactLoopAgent 依次写 turn/start，执行 pre-step 决策，写 step/start，准备并调用模型，处理 assistant settlement 和工具结果，写 step/end；在 turn-stopping 扩展点之后重读 inbox，退回未开启 step 的认领，最后写 turn/end。来源支持的 turn 终态分支包括 `completed`、`max-tokens`、`blocked`、`error`、`aborted`、`interrupted`。终态属于持久 turn 边界，不等于所有实时监听者已处理完通知。

**失败与取消。** 模型失败可由 request-error waterfall 决定重试或终止；工具未派发、流式前缀和失败 attempt 都有相应持久修复路径。取消首先改变 signal 和待处理输入，再等待驱动协作退出，所以 `cancel()` 返回与“模型/工具已经停止”是两个时点。静态 cancel 测试预期覆盖取消后的 turn/step 平衡、未派发工具 `TOOL_ABORTED_BEFORE_DISPATCH`、流式前缀和 `whenIdle()` 收敛，但本次没有执行这些测试。

**超时。** 本次公开 Agent 契约中未见通用 Run 超时。user-questions 的前台计等待超时只返回 `{ pending: true, callId }`，不取消整个 turn；continued 问题没有固定期限。CLI 的 5000ms 是进程优雅关闭上限，不是任务超时。[用户问题实现][questions-source] [进程关闭实现][shutdown-source]

**创建与拆除。** AgentLoop 的共同初始化主路径是：准备 Session 和存储写句柄，进入 SessionStore 并公告 Session，恢复 interrupted inbox，执行扩展设置（setup）和发布前同步提交（commit），进入 AgentRegistry，串行等待 `agent/created`，最后返回 handle。共享 teardown 则先等待发布边界，以 disposed 原因取消，等待 `whenIdle()`，释放 Agent scope，关闭并排空（drain）Session 写句柄，再离开 Agent 和 Session Registry，最后解除 factory 跟踪。多个清理失败被收集并聚合，但后续清理仍继续。[AgentLoop 初始化与清理][loop-index]

静态测试给出了两组重要但不能当作运行事实的预期：

- resource-lifecycle、input-lifecycle 和 scope-lifecycle 覆盖活动未退出前不释放 scope、创建公告未结束不提前释放、同 ID 碰撞回滚、Loop unload 共同拆除以及多错误聚合。
- shutdown-drain 覆盖 backend-first 与 loop-first 两种挂载顺序下，root dispose 无显式 flush 也 drain 已缓冲 turn 事件并写出 completed turn/end。

官方 agent-loop README 同时保留限制：根 Context 关闭时，活跃 Agent 的最终 turn/end 可能只留在内存而未持久化。因而“teardown 返回”“turn/end 已生成”“事件已持久化”必须分开。CLI 在 5000ms 后、关闭失败或第二次 interrupt 时强制退出，也不保证无限等待清理。[AgentLoop 已知限制][loop-readme]

**恢复。** resume 先取得同 ID 写所有权，排除活写者；再读取日志、计算并追加 interrupted turn closers、重建 Session，之后进入共同初始化路径。持久 inbox 的 claim 在进程退出后可恢复，未开启 step 的认领输入会退回队列；已经发出但结果不明的外部副作用不会被盲目当作成功重试。静态 resume 测试预期还覆盖 `TOOL_OUTCOME_UNKNOWN`、torn physical tail、认领只恢复一次、fork 不复活父 claim 和 setup 失败保留 inbox。进程崩溃后的修复发生在恢复时，不能写成原进程已正常写出终态。

### 问题 5：审批和补充输入怎样关联并处理竞争

**审批是当前 open turn 内的一次性决策。** user-approval 生成全新 ApprovalRequestId，追加 `approval/asked`，再请求决定并追加 `approval/decided`。Agent 实例和 Session 提供运行归属，ToolCallId 提供具体工具调用关联，包裹在 turn 边界内的审计事件提供执行位置。`ApprovalPolicy='never'` 在 waterfall 之前确定性拒绝；`ask` 在没有应答者、应答异常或返回非法值时归一为 `unavailable`。只有 `allowed-once` 放行，其余结果失败关闭。[审批实现][approval-source] [审批文档][approval-doc]

abort 与 answer 竞争同一个 Promise 的结算：取消先赢时，迟到答案不再改变结果。这个机制避免同一等待点被重复结算，但不是跨进程通用幂等协议。

**用户问题与审批不是同一生命周期。** open 问题可在前台等待中结束；continued 问题允许原等待超时后仍接收迟到回复。`UserQuestionService.answer()` 要求 Registry 中仍是 exact same live root Agent，拒绝 subagent，并校验 continued projection、完整回答批次和重复答案。通过后创建 `user-question-reply` 用户消息，再经 `steer` 进入持久 inbox；同 callId 已排队回复用 `REPLY_QUEUED` 拒绝。inbox claimed/discarded、user/message 和 turn/end 用于释放 queuedReply 记录。[用户问题实现][questions-source]

因此，补充输入的正确路由同时依赖精确活实例、ToolCallId 等待点、continued 投影和 inbox 持久化，不能只按 SessionId 把消息交给任意同 ID 生命周期。

### 问题 6：使用场景的附加要求与失效后果

| 场景 | 本来源暴露的附加要求 | 主要失效后果 |
| --- | --- | --- |
| 一次性短任务 | 仍需区分消息终态、turn/end、whenIdle 和写句柄关闭 | 只等 idle 可能误把其他排队工作或未持久化尾部当作该任务结果。 |
| 持续 Agent / 长任务 | 需要持久 inbox、取消窗口、turn 边界、恢复和无内置轮次预算之外的部署控制 | 无界队列、长等待和模型/工具不响应取消会积累资源；本次没有容量实测。 |
| 单 Session 多输入 | 需要按 next-turn/next-step 和 claim 语义关联输入结果 | 把 MessageId 当 Run ID 会误关联终态；pending-only 查重不能阻止历史重复提交。 |
| 多 Session 并发 | 每个 Agent 独立驱动，部署方仍需决定总容量和调度策略 | 没有全局公平性或背压证据，可能出现饥饿、内存增长或资源争用。 |
| 有人监督 | 审批瀑布、审计事件和 open/continued 问题可支持交互 | 错路由、重复决定或迟到回复若缺少精确关联会作用于错误等待点。 |
| 无人值守 | `never` 策略可确定性拒绝；ask 无应答者失败关闭 | 若无明确策略，等待交互可能使任务无法推进；失败关闭不等于任务自动成功恢复。 |
| 协作取消 | 调用方要分别观察取消请求、turn 终态和 Agent 静止（quiescence） | 把 abort 当立即停止会过早释放资源或接受迟到副作用。 |
| 正常关闭 | 需要按 owner、Loop provider、scope、Session writer 和 Registry 的顺序清理 | 强制退出或已知根关闭窗口可能损失最终持久事件；清理错误可能聚合出现。 |
| 崩溃恢复 | 需要写所有权、日志修复、inbox claim 恢复和不明工具结果标记 | 活 Agent 被重复恢复、输入重复执行或副作用被误认成功。 |
| 慢事件消费者 | 需要按 emit/serial/waterfall 分别分析 | emit 可能丢失异步观察时点或堆积独立 Promise；serial/waterfall 会延长关键路径。 |

这些是由机制和研究问题共同得到的失效分析，不是本次运行中已经观察到的事故。

### 问题 7：可推导的功能和非功能需求证据

以下只是汇入专题的候选需求方向，不是本项目正式需求或接口决定。

**功能需求候选。**

1. 运行外观应创建、恢复、查询和拆除精确 Agent/Session 生命周期，并防止同 ID 活实例碰撞及旧实例误清理新实例。依据：Registry 和 AgentLoop 固定源码。
2. 提交接口应明确输入进入哪个队列、是否唤醒、何时认领和怎样观察后续结果，不能把持久入队等同于已开始或已完成。依据：followup/steer/inbox。
3. 若对外提供逐次 Run 语义，需要另建 Run 与 MessageId、turn/step 的关联；本来源没有可直接复用的公开 Run 句柄。此项是本质推导，不是来源已有功能。
4. 状态与事件契约应区分 Agent 级 idle/running、turn 终态、Agent 静止、持久化和 disposal。依据：runtime-types、Session 事件和 teardown。
5. 取消应提供首因、pending 保留策略、协作收敛和迟到输入处理，不能承诺同步立即停止。依据：ReactLoopAgent 和静态 cancel 测试。
6. 恢复应取得写所有权，修复 interrupted turn/tool/inbox 尾部，并保留结果不明副作用的不确定性。依据：AgentLoop resume 和静态 resume 测试。
7. 审批和补充输入应以精确活实例及稳定请求/调用标识路由，处理重复、拒绝、取消、超时和迟到回复。依据：user-approval、user-questions。
8. 组合根应选择具体 Loop、Session、Tools、Model 和交互能力，调用方依赖能力契约；拆除应由明确所有者负责。依据：AgentFactory、AgentLoop 和两份 manifest。

**非功能需求候选。**

- **正确性：** 同 ID 准入、精确 entry 清理、持久 turn/step 配对、审批一次结算和 inbox claim 恢复是可静态识别的不变量；仍需受控运行验证。
- **隔离与调度：** 单 Agent 串行驱动与多 Agent 独立驱动提供结构边界，但没有全局公平性、背压和总容量保证。部署策略与核心机制应分别评价。
- **生命周期清理：** owner 与 provider 共同所有、等待静止、释放 scope、drain writer、注销 Registry 和聚合清理错误是可检查机制；CLI 强制退出和官方已知窗口限制“必然清理”的表述。
- **可观察性：** 持久 Session 日志、实时 scope 事件、consumed-work 分类和独立 telemetry 提供不同观察面；任何一层都不能替代其余层。
- **可测试性：** 创建公告、取消、恢复、两种卸载顺序和多失败清理已有静态测试样本；本次未执行，且三个大文件只定向阅读。
- **性能与容量：** 当前只有工具批次并行默认值、无界 inbox 和 telemetry 队列等局部参数，没有 Runtime 端到端时延、吞吐、内存或公平性数据。
- **前端无关复用：** `ctx.agents` 与 AgentFactory 把消费方和具体 Loop 分开，CLI 仅作为组合与进程宿主；这支持结构上的复用候选，不等于已经验证多个前端。

### 问题 8：组合调度效果怎样评价，现有证据缺什么

**来源没有给出 Runtime 专用评价方案或结果。** `BENCHMARK.md` 只链接 Python SDK 指南并建议独立 workspace/session ID，没有基线、样本、指标计算、阈值或实测表。下列内容是从持久事件和生命周期边界提取的候选测量设计，属于调研推断；除“测量点存在”外，都不是来源已经实施的评价。

候选计数指标以条或次为单位，错误路由、重复结算、残留资源和未清理任务以零为候选门槛；时延以毫秒计，资源占用以个或字节计，均需报告样本量、中位数、尾部分位数和最大值，不能只报均值。时延和附加成本通常越低越好，但只有在正确性与清理门槛通过后才比较。按场景分组后分别汇总，不把持久日志、实时订阅和 telemetry 的观察结果合成一个“事件成功率”。

| 评价维度 | 来源支持的测量点与候选计算 | 分组、成本与判定顺序 | 当前缺口 |
| --- | --- | --- | --- |
| 命令准入和终态正确性 | 以持久 inbox splice 为接收事实，以 claimed/discarded、consumed-work 分类和 turn/end 为后续事实；按 MessageId 统计无终态、重复结算、错误分类数量，单位为条，越少越好 | 按 followup/steer/inject、是否取消、是否恢复分组；需关联日志和调用方请求，成本中等。先要求错路由和重复结算为零，再谈时延 | 没有独立 Run ID，也没有官方样本和判定阈值 |
| 事件丢失、重复、错序 | 持久侧按 SessionSeq；assistant 实时帧按 attemptId/revision/index；telemetry 按 session ID、format version、event.seq 去重。受控注入已知序列时，丢失数=应到数−唯一收到数，重复数=总收到数−唯一收到数，错序数按序号逆序次数计 | 分开持久日志、进程内实时订阅和 telemetry，不得混合计算；需额外记录发送与接收序列，成本随事件量增长 | 实时 emit 没有可靠投递承诺，来源没有丢失率或慢消费者实验 |
| 调度等待与公平性 | 可从 inbox 插入到 claimed/turn-start 计算等待时延；跨 Agent 比较等待分位数、最大连续服务差和吞吐分布 | 按单/多 Agent、队列长度、工具批次并行度和长/短任务分组；需受控负载和高精度时间戳 | 没有全局调度器证据，也没有公平性定义、基线或测量 |
| 取消与终态一致性 | 在调用方记录 cancel 请求时点，分别测量 abort 可观察、turn/end 持久化和 whenIdle 的时延；统计取消后仍开启的 turn/step | 按模型等待、工具执行、审批等待、idle、keepInbox 和 disposal 分组；清理门槛先于时延比较 | 未运行，不能给取消时延或“立即取消”保证 |
| 资源清理 | 拆除后检查 Registry entry、Agent scope、Session 写句柄和后台 continuation 是否残留；聚合清理错误单独计数 | 按正常、取消、setup 失败、监听器失败、scope/writer 失败和强制退出分组；需进程内诊断或资源探针 | 静态测试有预期，本次无运行结果；5000ms 强制退出可能截断清理 |
| 恢复一致性 | 对崩溃前日志、恢复追加的 closers、inbox claim 和工具未知结果做差分；统计重复认领、丢失输入和误置成功数量 | 按崩溃点、损坏尾部、fork、setup 失败和活写者冲突分组；需要故障注入 | 未执行恢复或崩溃实验，未覆盖所有相邻存储算法 |
| 审批与回复路由 | 按 ApprovalRequestId、ToolCallId、Agent 身份统计错误路由、重复决定、取消后迟到决定和 REPLY_QUEUED | 按 allowed-once/拒绝/never/unavailable、open/continued、超时与恢复分组；正确性优先于等待时延 | 没有并发决定或迟到回复的受控运行数据 |
| Runtime 附加成本 | 可在同一模型/工具负载下测量创建、入队、事件和关闭附加时延及内存；候选差值=运行外观路径成本−直接 Loop 路径成本，但对照基线和计入边界需另行定义 | 先固定正确性与清理门槛，再比较中位数/尾部分位数和资源峰值；测量本身会增加事件记录成本 | 来源没有直接 Loop 对照、样本规模、统计方法或结果 |
| 下游任务结果 | 候选成功率=达到预定义任务终态的样本数/已准入样本数，人工接管次数和成本另行计数；只有正确性、事件和清理门槛通过后才比较 | 按任务类型、长度、监督模式重复采样并报告波动；需要任务判定和人工记录，成本最高 | 本来源已读资料没有 Runtime 对照实验或下游结果 |

评价对象还应区分静态机制检查、受控运行测量和真实任务结果。静态测试能指出应守住的边界，不能替代后两者；平均时延不能掩盖错路由、重复副作用、事件丢失或资源泄漏。

## 端到端技术方案分析

### 创建、提交到终态

1. 消费方通过 `ctx.agents.create/resume` 调用 Factory；Registry 把调用方 Context 作为 ownerCtx 传入，具体 AgentLoop 决定实现。
2. AgentLoop 建立 Session 和写所有权，先公告 Session，再恢复 inbox、完成 setup/commit，最后发布 Agent 并等待 serial `agent/created`。这避免未完成的 scope 被普通消费者提前取得。
3. `followup` 持久写入 next-turn 并唤醒唯一驱动；`steer` 和 `inject` 写 next-step，只有 steer 主动唤醒。持久 splice 是“输入已接收”的关键事实。
4. 驱动开启 turn，认领输入，在 pre-step 允许扩展拒绝或替换准入批次；随后逐步组装 Context、调用模型、执行工具并持久化 assistant 和 step 事实。
5. turn-stopping 可等待扩展并重新读取 steer；未开启 step 的 claim 在 turn/end 前退回 next-turn。最终 turn/end 给出该 turn 的持久终态。
6. 驱动继续处理后续排队 turn，直到静止。调用方若只使用 `whenIdle()`，得到的是整个 Agent 的收敛，不是某条输入的专属结果。

### 取消、关闭和迟到工作

取消与拆除共享协作式路径，但语义不同。普通取消可以保留 inbox 并让 Agent 继续接受后续工作；disposal 先阻止新工作再等待当前驱动退出。取消信号之后到达的输入存在明确重分类和唤醒窗口，不能用“调用过 cancel”推断后续所有消息都被丢弃。

拆除的关键不变量是资源顺序，而不是某个单独 dispose 调用：驱动静止后才释放 scope，随后 drain/close Session writer，再注销两个 Registry。工厂所有权跟踪器（FactoryOwnership）同时跟踪创建/恢复后续任务（continuation）和 live Agent，provider unload 会停止接纳并等待所有 teardown settled。调用方 owner 与 Loop provider 任一方关闭都不能绕过这条共享路径。

CLI 进程边界在协作清理之外增加了有界等待：5000ms、关闭失败或第二次 interrupt 会强制退出。官方已知根关闭窗口也说明最终 turn/end 可能未落盘。因此持久恢复必须以实际日志为准，不能把内存中的终态当作已提交事实。

### 方案代价与限制

- 长寿命 Agent 加持久 inbox 能自然支持持续交互和恢复，但公开契约没有逐提交 Run 句柄，接入方若需要 Run 必须额外建立关联，不能误用 MessageId 或 whenIdle。
- 单 Agent 单驱动降低了同 Session 并发控制复杂度，也把跨 Agent 公平性、背压和总容量留给部署层；本来源没有回答这些策略。
- 持久日志与实时事件分离有利于恢复和低耦合观察，却要求消费者明确自己需要可回放事实还是进程内通知。
- serial/waterfall 提供有序初始化和决策扩展，但慢监听器会进入关键路径；emit 隔离异常但不等待异步工作。
- 精确 entry、写所有权、共享 teardown 和 interrupted 修复强化了失败语义，代价是创建/恢复/关闭流程和测试矩阵复杂。
- 本案例没有运行数据，不能判断这些机制在实际负载下的吞吐、时延、公平性或资源占用。

## 推断、假设与不可推广结论

- “`ctx.agents` 是 Runtime 外观”是基于其职责的调研归纳，不表示源码存在名为 `AgentRuntime` 的类。
- “没有独立 Run 句柄”只限于本次阅读的公开 Agent、Registry、Loop 和核心文档，不证明仓库所有外部协议都没有 Run 概念。
- 单 Agent 顺序、多 Agent 独立推进是源码结构事实；公平性、饥饿、背压和容量后果是待验证推断。
- 清理顺序、取消窗口和恢复分支有源码及静态测试支持；本次没有运行，不能写成测试已通过或所有环境均满足。
- telemetry 的丢失、重复、去重和关闭规则只属于该观测管线，不能推广为实时 `agent/*` 或持久 Session 日志的统一语义。
- base/sdk-minimal 的 manifest 能证明静态组合关系，不能证明具体 Provider 的产品行为或性能。

## 失败、差异与覆盖限制

1. 本地是 partial clone。一次固定树 `git grep` 因缺少 blob 触发 lazy fetch，网络连接失败；该搜索没有形成覆盖证据。后续禁止 lazy fetch 后，`vendor/cordis/src/fiber.ts`、`events.ts`、`context.ts` 均因 blob 不在本地而无法读取。Cordis 内部算法保留缺口，本案例只采用 AgentLoop/CLI 实际源码和 Cordis primer 文档事实。
2. `cancel.spec.ts`、`resume.spec.ts`、`scope-lifecycle.spec.ts` 只定向读取前缀范围；没有声称 agent-loop 包内测试全覆盖。其他未列测试也未纳入证据。
3. `core.zh.md`、`event-producer-consumer.zh.md`、`boot.zh.md` 只读指定前缀，后续生成 API 区块未继续；`bin.ts` 只读入口附近。
4. 没有执行构建、测试、取消、恢复、慢消费者、并发、容量或真实模型实验。静态预期、文档已知限制和源码不变量不能替代运行事实。
5. 没有完整读取 Provider、Tools、Session、Context 内部算法，也没有展开 CLI/HTTP 外部协议或分布式部署；相关结论只适用于 Runtime 交界。
6. 动态维护状态、其他版本差异和英文翻译同步状态未研究。本案例只描述固定提交，不推断当前上游已经改变或保持相同行为。
7. 官方 README 的最终 turn/end 持久化限制与 shutdown-drain 的静态测试预期适用于不同条件：后者不能被用来消除前者，也不能被解读为本次实测通过。

## 范围变化与停止

没有新增来源、资料类别或研究问题。阅读在同一固定 SHA 内从公开 Agent 外观补到直接相关的 Loop/inbox、审批、用户问题、组合清单、CLI 关闭边界和测试，均属于已确认计划的资料类型和范围。

停止理由是八个问题已有可区分的机制回答，直接相关候选已采用、排除或登记缺口；继续阅读相邻能力完整算法不会在不扩大范围的情况下补足 Runtime 运行证据。Cordis blob 缺失和未运行限制不能通过继续静态选读消除，因此以明确缺口停止，不声明整个来源完成覆盖。

## 可汇入专题的候选机制

1. **外观与实现分离：** 消费方依赖 Registry/Agent 契约，Factory 由具体 Loop 提供，组合根选择能力集合。
2. **精确活实例所有权：** Agent/Session 共 ID，但 handle、owner Context、Loop provider、scope 和 writer 分别承载不同的所有权与拆除能力；清理捕获精确 entry。
3. **持久输入队列：** 区分 next-turn 与 next-step、唤醒与不唤醒、认领与退回，并明确 pending-only 查重不是全局幂等。
4. **分层终态：** 分开输入接收、turn 终态、Agent 静止、Session 持久化和 disposal，不将 whenIdle 当作逐 Run 结果。
5. **协作取消：** 首因、keepInbox、唤醒窗口、disposal 停止接纳和 quiescence 等待应作为一组语义研究。
6. **可恢复事实：** 写所有权、interrupted closers、inbox claim 和结果不明工具副作用共同构成恢复边界。
7. **交互路由：** 审批按 ApprovalRequestId/open turn 一次结算；continued 回复按 ToolCallId、exact live root 和 inbox 路由，两者不能共用一个简化生命周期。
8. **事件分型：** 持久 Session 事实、实时 emit、有序 serial、决策 waterfall 和独立 telemetry 分别定义等待、异常和交付边界。
9. **有界关闭：** 协作 teardown、应用树 dispose 和进程强制退出是三层机制；评价要分别观察终态生成、持久化和资源释放。
10. **评价先正确后效率：** 先检查命令/事件/审批路由、turn 配对和清理，再比较时延、公平性、容量和下游任务结果；没有运行证据时只保留候选指标。

这些是供 AGENT-005 综合比较的来源机制，不是本项目公共接口、Crate 依赖或调度算法的预先决定。

[agent-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/index.ts#L157-L216
[agent-enter]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/index.ts#L485-L584
[runtime-types]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/runtime-types.ts#L129-L188
[agent-dispatch]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/dispatch.ts
[loop-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/index.ts#L289-L845
[loop-agent]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts#L167-L591
[loop-inbox]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/inbox.ts
[loop-readme]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/README.zh.md
[base-patch]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/base/cordis.patch.yml
[sdk-patch]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/bundle/sdk-minimal/cordis.patch.yml
[cordis-primer]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/cordis-primer.zh.md
[approval-source]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/interaction/user-approval/src/index.ts
[approval-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/approval.zh.md
[questions-source]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/interaction/user-questions/src/index.ts
[telemetry-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/session-telemetry.zh.md
[shutdown-source]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/apps/cli/src/process-shutdown.ts
