# OpenCode：Agent Session 源码案例

## 基本信息

- 项目名称：OpenCode
- 仓库地址：[anomalyco/opencode](https://github.com/anomalyco/opencode)
- 许可证：MIT，见固定版本 [`LICENSE`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE#L1-L21)
- commit SHA：主版本 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`，提交时间 `2026-12-04T15:00:53Z`；已登记补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 只核对了提交元数据，未用于本案例的行为证据
- 调研日期：2026-12-06 至 2026-12-07
- 关联 Topic 与研究计划：[AGENT-002：Agent Session 需求调研](../../../topics/AGENT-002-SESSION-REQUIREMENTS/00-research-plan.md)
- source_id：`opencode`
- 状态：已完成（只表示本案例的固定版本筛查、定向阅读、候选处置和缺口记录已完成，不代替 Topic 权威状态）

## 研究问题与范围

本案例回答研究计划中的三个问题：OpenCode 怎样划分 Session、Turn、Loop、Context、Runtime 与产品接入；Session 保存哪些事实，怎样创建、追加、继续、恢复、fork、删除、持久化和处理直接相关的并发；这些实现能为后续功能与非功能需求提供什么证据。

允许使用的资料是固定提交中的官方仓库规范、Schema、Core、Protocol、Server、生产装配和测试源码。先通过 GitHub Git Trees API 核对主提交的完整递归树，返回 `truncated=false`，再按 Session 研究问题选择路径。网站文档目录也做了筛查，但当前公开产品文档没有替代 V2 源码语义的直接证据。

非目标是完整 Agent Loop、Context 压缩算法、Tools、Provider、Runtime、UI、权限产品、部署拓扑和数据库选型。Runner 与模型消息转换只读到 Session 交界，不展开 Loop 策略。既有 [OpenCode Loop 案例](README.md) 绑定 AGENT-001，只用作定位线索；其中明确排除的 Session 存储投影，本案例已补读 `store.ts`、`history.ts`、`projector.ts`、`sql.ts`、`inbox.ts` 和 `bus.ts`，没有沿用旧案例的覆盖结论。

## 来源与永久链接

除“版本差异”一节外，本文所有源码和测试链接均固定到 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`。行号是该提交的行号，不是当前开发分支的行号。

证据分为四类：仓库 `specs` 中的描述记为文档事实；实现文件记为源码事实；测试文件只提供测试静态证据；跨文件组合出的解释和权衡标为调研推断。本次没有执行 OpenCode，因此没有运行事实。

## 资料发现与覆盖记录

- 覆盖方式：固定版本完整树核对，加直接相关源码、测试和生产装配的定向选读。
- 官方目录或导航及读取日期：[GitHub 仓库固定提交树](https://github.com/anomalyco/opencode/tree/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa)，2026-12-06 核对；递归 Git Trees API 返回 `truncated=false`。2026-12-06 至 2026-12-07 继续筛查 `packages/core`、`packages/schema`、`packages/protocol`、`packages/server`、`packages/cli` 和网站文档路径。
- 固定版本目录或树清单：完整树用于发现；实际正文范围以“实际阅读记录”为准，未把树清单当成已读文件。
- 目录不可用时的发现方法与覆盖限制：主树可取得。部分 `raw.githubusercontent.com` 请求连接被重置，改用同一固定 SHA 的 GitHub Contents API；本地 `external/opencode` 状态异常，未修复、清理或修改，也未把它当作阅读快照。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| [`specs/v2/session.md`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/specs/v2/session.md) | 1、2、3 | 采用 | V2 Session 公共操作、Schema、Core、事件日志、执行与恢复的总览；1–118 全文 |
| [`schema/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session.ts) | 1、2 | 采用 | `Session.Info`、列表过滤和游标；1–147 全文 |
| [`schema/session-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-message.ts) | 1、2 | 采用 | 消息联合类型、Assistant、Tool、Idle；1–354 全文 |
| [`schema/session-event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-event.ts) | 1、2、3 | 采用但限定 | durable 定义、序号、Forked、Tool 与 Execution 事件；实读 1–245、484–610、665–754，未读中段全部定义 |
| [`schema/session-inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-inbox.ts) | 1、2 | 采用 | Delivery、四类 Inbox Item 和持久形状；1–102 全文 |
| [`schema/session-fork.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-fork.ts) | 2 | 采用 | fork 的 `before` / `through` 边界；1–10 全文 |
| [`schema/session-id.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-id.ts) | 1、2 | 采用 | `ses_` 前缀和 descending ID 生成；1–12 全文 |
| [`schema/session-legacy.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-legacy.ts) | 2、3 | 采用但限定 | 只核对旧 event/message/part 升级入口和符号，未读完整转换；不据此声明所有迁移规则 |
| [`core/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session.ts) | 1、2 | 采用 | 公共 Core 接口、创建、fork、删除、日志、Context 和执行委托；45–609 |
| [`core/session/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts) | 1、2 | 采用 | ID-bound Handle、prompt、resume、wait、interrupt；45–206、279–426 |
| [`core/session/inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/inbox.ts) | 2、3 | 采用 | 准入、重试协调、投递、提升计划和并发；91–228、324–441、487–639 |
| [`core/session/store.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/store.ts) | 1、2、3 | 采用 | 当前投影读取、分页、claim、release 和恢复计数；1–344 全文 |
| [`core/session/history.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/history.ts) | 1、2、3 | 采用 | active history、压缩边界、Part 折叠、旧行升级和 settled 前缀；1–406 全文 |
| [`core/session/projector.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/projector.ts) | 2、3 | 采用但限定 | fork 复制、消息插入、Execution 摘要、Inbox 与 Revert 投影；35–634、800–1240，未读 635–799 |
| [`core/session/sql.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/sql.ts) | 1、2、3 | 采用 | `session_v2`、message、part、inbox 表及唯一约束；1–216 全文 |
| [`core/session/stored.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/stored.ts) | 1、2 | 采用 | Blob 引用与持久化 User/Payload 形状；1–44 全文 |
| [`core/session/move.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/move.ts) | 2 | 采用但限定 | 只记录 idle 直移、active 经 Inbox 交接和子 Session 递归；1–210 全文，不展开 Location 产品 |
| [`core/session/context.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/context.ts) | 1、2 | 采用但限定 | Session、Agent、Model、指令、Tool 和 active history 快照；45–89、162–260 |
| [`runner/to-llm-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/to-llm-message.ts) | 1、2 | 采用但限定 | 只读历史到模型输入的转换和 native 数据限制；1–341 全文 |
| [`runner/llm.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts) | 1、2、3 | 采用但限定 | 只读输入边界、Context 重载、Physical Attempt 和遗留 Tool 结算；44–320、429–516 |
| [`core/session/execution.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution.ts) | 2、3 | 采用 | claim、执行终态、shutdown 保留和 interrupt；1–256 全文 |
| [`core/session/run-coordinator.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts) | 2、3 | 采用 | 每 Session 串行、wake 合并、resume join 和 settle；1–207 全文 |
| [`core/session/execution/restart.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts) | 2、3 | 采用 | 至少一次恢复、预算、sweep、子 Agent 与后台结果；35–912，文件头未读 |
| [`core/bus.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts) | 2、3 | 采用 | aggregate 锁、immediate 事务、投影、序号、可选事件表和日志衔接；205–236、305–493、554–670、704–726、784–892 |
| [`protocol/groups/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/session.ts) | 1、2 | 采用但限定 | prompt 重试与排队返回、active context、Inbox、Turn 和 interrupt 的公开描述；382–413、584–635、752–771 |
| [`server/handlers/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/session.ts) | 1、2 | 采用但限定 | 外部错误映射及 create/remove/fork/prompt/log/interrupt 入口；37–115、190–230、295–330、625–642 |
| [`server/routes.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/routes.ts) | 2、3 | 采用 | 生产 `Bus.configured` 和 Database 装配；节点清单匹配行及 155–195 |
| [`server/options.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/options.ts) | 2、3 | 采用 | `events.persist` 是可选部署项；1–80 全文 |
| [`server/process.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/process.ts) | 2、3 | 采用 | 生产 Composition Root、启动恢复 sweep 与 Bus 获取；1–283 全文 |
| [`cli/server-process.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/cli/src/server-process.ts) | 2、3 | 采用 | CLI 启动 Server 时未设置 `events`；1–252 全文 |
| [`cli/commands/handlers/run.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/cli/src/commands/handlers/run.ts) | 1、2 | 采用但限定 | 一次性 run 复用 Server 连接；1–43 全文，不展开非交互渲染 |
| `session-create.test.ts` | 2、3 | 采用 | 创建、fork、ID 重用、事件重放等选定正文，范围见实际阅读记录 |
| `session-prompt.test.ts` | 2、3 | 采用 | 准入、重试、resume、并发提升、queue 与 interrupt 的选定正文 |
| `session-projector.test.ts` | 2、3 | 采用 | 顺序、分页、损坏行、Inbox 消费和 Execution 摘要的选定正文 |
| `session-execution.test.ts` | 2、3 | 采用 | claim 生命周期、并发恢复、恢复预算和 shutdown 的选定正文 |
| `session-store.test.ts`、`session-move-fork.test.ts` | 2、3 | 排除出行为证据 | 只定位测试名称；对应机制已有实现正文及上述测试覆盖，未把测试名称当断言 |
| `session-run-coordinator.test.ts`、`session-step.test.ts` | 2、3 | 排除出本案例证据 | 旧 Loop 案例在补充版本读过部分段落；主版本实现和 Session 测试已足够，本次没有继承其补充版本证据 |
| 网站当前产品文档、CLI/SDK 产品页 | 1、2 | 排除 | 目录筛查未发现能替代本提交 V2 Session 内部语义的直接正文；公开 API 交界由同提交 Protocol 和 Server 核对 |
| `services/site/src/docs/v1` | 1、2 | 排除 | V1 产品文档与本次 V2 实现版本和层次不一致，避免混用 |
| Provider、Tools、Compaction 算法、UI、权限和部署产品资料 | 1—3 | 排除 | 计划非目标；仅保留与 Session 历史、恢复或输入边界直接相关的已列文件 |

没有新增来源、资料类别或研究问题。排除表示不作为本案例行为证据，不表示对应模块没有价值。

## 术语与阅读约定

- **Session**：由 `Session.ID` 标识的持久聚合。它关联消息、执行摘要、项目位置、Agent、Model、权限和元数据，不等于一次进程运行。
- **Execution**：一个进程内持续推进某 Session 工作的繁忙期间。同一 Session 同时只有一个执行 fiber；Execution 结束不等于 Session 被删除。
- **Turn**：由持久 `Idle` 消息划分的工作边界。运行中 steer 输入可以进入当前 Turn；shutdown 不写普通 Idle，因此重启可以继续同一 Turn。
- **Logical Step / Physical Attempt**：前者是一次逻辑模型迭代，后者是一次实际模型请求。一个 Logical Step 可以包含多个 Physical Attempt。
- **Inbox**：已经持久准入、但尚未投递为可见消息的工作项。`steer` 在下一安全 Step 边界生效，`queue` 等当前工作结束。
- **durable event**：参与持久投影并拥有 aggregate 序号的事件。durable 不自动表示事件正文写入可重放的 `EventTable`，后者由 `persist` 配置控制。
- **当前投影**：`session_v2`、`session_message`、`session_part`、`session_inbox` 等 SQLite 表表达的当前可读取状态。
- **active Session History**：供 Runner 和模型请求使用的历史投影，受压缩边界和消息状态约束，不等于完整消息表。
- **claim**：执行开始前写入的持久恢复记录，用来发现进程遗留下的工作。它不是跨进程分布式锁，也不提供 fencing token。
- **fork**：把父 Session 的选定历史前缀复制到新 ID。它不同于用 `parentID` 建立的父子执行关系，也不同于 Revert。
- **Replay**：把已保存事件重新输入 Bus 和 projector。只有部署保存了事件表，才有这种事件级重放来源；当前投影本身不需要开启该选项就能持久化。

下文中的“测试显示”只表示测试源码包含相应场景和断言，不表示本次运行通过。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [`specs/v2/session.md`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/specs/v2/session.md) | 1–118 全文 | 文档事实 | Session 公共语义、模块职责、输入、执行和恢复边界 |
| [`schema/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session.ts) | 1–147 全文 | 源码事实 | Info 字段、busy/idle/viewed/archive 时间、列表和游标 |
| [`schema/session-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-message.ts) | 1–354 全文 | 源码事实 | 消息类型、Tool 状态、Assistant 内容与 Idle outcome |
| [`schema/session-event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-event.ts) | 1–245、484–610、665–754 | 源码事实 | aggregate、版本、Forked、Tool、Execution 与持久序号 |
| [`schema/session-inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-inbox.ts) | 1–102 全文 | 源码事实 | Delivery、User/Synthetic/Compaction/Move 和 pending row |
| [`schema/session-fork.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-fork.ts) | 1–10 全文 | 源码事实 | fork Boundary |
| [`schema/session-id.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-id.ts) | 1–12 全文 | 源码事实 | Session ID 形状与生成器 |
| [`schema/session-legacy.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-legacy.ts) | 符号索引与升级入口 | 源码事实 | 旧形状存在升级入口；不覆盖完整转换 |
| [`core/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session.ts) | 45–609 | 源码事实 | 创建、fork、remove、log、context 与执行接口 |
| [`core/session/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts) | 45–206、279–426 | 源码事实 | prompt 顺序、resume、wait、interrupt 和 ID-bound Handle |
| [`core/session/inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/inbox.ts) | 91–228、324–441、487–639 | 源码事实 | 准入协调、投递事务、steer/queue 提升和并发合并 |
| [`core/session/store.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/store.ts) | 1–344 全文 | 源码事实 | 消息分页、投影读取、claim/release/countResume |
| [`core/session/history.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/history.ts) | 1–406 全文 | 源码事实 | active history、压缩边界、settled 前缀和旧行升级 |
| [`core/session/projector.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/projector.ts) | 35–634、800–1240 | 源码事实 | fork、消息、Execution、Inbox、Revert 投影；635–799 未读 |
| [`core/session/sql.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/sql.ts) | 1–216 全文 | 源码事实 | 四张核心表、主键、唯一约束和 claim 字段 |
| [`core/session/stored.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/stored.ts) | 1–44 全文 | 源码事实 | 持久化 Payload 与 Blob 引用 |
| [`core/session/move.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/move.ts) | 1–210 全文 | 源码事实 | idle 与 active 移动路径 |
| [`core/session/context.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/context.ts) | 45–89、162–260 | 源码事实 | Context select/load 的 Session 输入 |
| [`runner/to-llm-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/to-llm-message.ts) | 1–341 全文 | 源码事实 | active history 到模型消息的转换及排除项 |
| [`runner/llm.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts) | 44–320、429–516 | 源码事实 | drain 边界、请求重试重载和遗留 Tool 结算 |
| [`core/session/execution.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution.ts) | 1–256 全文 | 源码事实 | claim 与 Started 同事务、终态释放、shutdown 保留 |
| [`core/session/run-coordinator.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts) | 1–207 全文 | 源码事实 | 同 Session 串行、wake 合并、resume join 和后续 Execution |
| [`core/session/execution/restart.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts) | 35–912 | 源码事实 | 至少一次恢复、默认预算 10、托管协议假设和 sweep |
| [`core/bus.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts) | 205–236、305–493、554–670、704–726、784–892 | 源码事实 | `persist=false` 默认、事务、序号、事件表和日志读取 |
| [`protocol/groups/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/session.ts) | 382–413、584–635、752–771 | 源码事实 | 外部 prompt、active context、Inbox、Turn 与 interrupt 语义 |
| [`server/handlers/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/session.ts) | 37–115、190–230、295–330、625–642 | 源码事实 | Server 存在性检查、操作委托与错误映射 |
| [`server/routes.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/routes.ts) | 节点清单匹配行、155–195 | 源码事实 | `Bus.configured({ persist: options.events?.persist })` |
| [`server/options.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/options.ts) | 1–80 全文 | 源码事实 | `events.persist` 可选 |
| [`server/process.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/process.ts) | 1–283 全文 | 源码事实 | 生产服务装配和启动恢复 |
| [`cli/server-process.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/cli/src/server-process.ts) | 1–252 全文 | 源码事实 | CLI 服务启动参数未设置 `events` |
| [`cli/commands/handlers/run.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/cli/src/commands/handlers/run.ts) | 1–43 全文 | 源码事实 | 一次性 run 复用 Server 连接 |
| [`session-create.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-create.test.ts) | 170–600、634–694、826–1032、1051–1173 | 源码事实 | 创建继承、fork 边界、运行中消息、ID 重用、并发重试与重放 |
| [`session-prompt.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts) | 289–360、906–1125、1183–1273、1362–1417 | 源码事实 | interrupt 分层、持久准入、resume、幂等、冲突、并发与 queue |
| [`session-projector.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-projector.test.ts) | 364–490、846–896 | 源码事实 | 序号顺序、分页、损坏行、投递投影和 Execution 时间 |
| [`session-execution.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-execution.test.ts) | 139–269、462–640 | 源码事实 | claim、用户取消、shutdown、并发恢复、预算和本地活跃跳过 |

## 运行验证

未运行 OpenCode 的构建、脚本、安装、网络服务或测试，未调用真实模型，也未安装额外工具或产生 API 费用。研究计划不默认授权第三方运行，本案例的问题是固定版本实现语义，可以通过源码与测试静态阅读回答。

因此，本文没有测试通过率、性能、延迟、崩溃恢复实测或真实 Provider 副作用等运行事实。测试文件中的 `it.effect`、断言和注释均只作为测试静态证据。

## 对研究问题的回答

### 问题一：概念、能力边界与领域模型

OpenCode 的 Session 是以 `Session.ID` 为持久身份和事件聚合键的会话，不是消息数组本身。[`Session.Info`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session.ts#L31-L63) 包含可选 `parentID`、fork 来源和边界、项目、Agent、Model、成本、Token、最近 Execution outcome、created/updated/busy/idle/viewed/archived 时间、标题、Location、metadata、permissions 和 revert。`Session.ID` 使用 `ses_` 前缀和 descending 标识生成器（[`session-id.ts` 1–12](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-id.ts#L1-L12)）。

Session 有四种相关但不能互换的表示：

1. durable 事件定义和 aggregate 序号表达已提交事实；只有开启 `persist` 时才把事件正文写入 `EventTable`（[`bus.ts` 305–449](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts#L305-L449)）。
2. `session_v2`、`session_message`、`session_part` 保存当前投影；Message ID 是全局主键，`(session_id, seq)` 唯一，Part 以 `(message_id, ordinal)` 为主键（[`sql.ts` 28–128](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/sql.ts#L28-L128)）。
3. `session_inbox` 保存已准入但尚未成为可见历史的输入，不能把它当成已发送给模型的消息（[`sql.ts` 130–153](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/sql.ts#L130-L153)）。
4. active Session History 根据压缩边界、Part 状态和 Runner 快照生成；公开协议也把 active context 描述为最后一次 compaction 之后的消息（[`history.ts` 193–334](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/history.ts#L193-L334)；[`protocol` 584–586](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/session.ts#L584-L586)）。

消息不是单一的 user/assistant 对。`SessionMessage.Info` 联合类型包含 Agent/Model/Location 切换、User、Synthetic、System、Skill、Shell、Assistant、Compaction 和 Idle；Assistant Part 包含 text、reasoning、tool，Tool 状态包括 streaming、running、completed、error（[`session-message.ts` 76–186、224–254、300–354](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-message.ts#L76-L186)）。这些类型说明 Session 事实还包括执行控制和工作结果，但它们不必全部进入模型输入；[`to-llm-message.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/to-llm-message.ts#L1-L341) 会排除 Idle、Agent 切换等记录，并处理不同 Provider 对 native 数据的重放限制。

职责边界如下：

| 相邻概念 | 本提交中的职责交界 |
| --- | --- |
| Session / Store / Projector | 持有身份、持久事实、Inbox、当前投影、fork 和恢复记录。 |
| Loop / Runner | 决定输入提升、Step、实际请求、工具结算和继续；从 Session 读取历史，不拥有完整存储契约。 |
| Context | `select` 固定 Session、Agent、指令源和 Tool 快照，`load` 追加 Model 与 active history（[`context.ts` 45–89、162–260](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/context.ts#L45-L89)）。 |
| Execution / Runtime | Coordinator 管理进程内 fiber、wake 和取消；持久 claim 与 Restart 处理进程交界，但不构成通用分布式锁。 |
| Protocol / Server | 提供外部操作、存在性检查和错误映射；不把内部表或领域类型直接等同于所有产品界面。 |

### 问题二：事实与生命周期

**创建。** 调用方可提供 ID，否则生成新 ID。已存在 ID 直接返回已记录 Session，即使再次创建时传入不同 Location、Agent 或 Model；并发完全相同的重试也只留下一个 Session（[`core/session.ts` 308–362](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session.ts#L308-L362)；[`session-create.test.ts` 1000–1030](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-create.test.ts#L1000-L1030)）。带 `parentID` 创建要求父 Session 存在，并继承 Location、metadata、permissions。这与 fork 是两条不同路径。

**追加输入。** `Session.prompt` 先协调已有记录，准备附件等输入，必要时提交 staged revert，再写入 Inbox，最后按 `resume` 决定是否 wake（[`session/session.ts` 166–206](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts#L166-L206)）。公开协议明确：返回表示输入已排队，不表示 Agent 完成；`resume=false` 只加入 Inbox（[`protocol` 382–410](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/session.ts#L382-L410)）。因此持久准入与执行调度是两个独立结果。

调用方提供 Message ID 时，同 Session、同类型的 User/Synthetic 重试采用第一次准入的内容和 delivery，即使重试文本不同也不追加第二条；并发相同重试只写一条。相同 ID 跨 Session、跨消息类型或撞到已可见的其他消息会冲突。未提供 ID 时，每次输入生成不同消息（[`session-prompt.test.ts` 959–1124、1183–1243](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts#L959-L1124)）。

**投递与继续。** `steer` 在下一安全 Step 边界进入，`queue` 等当前工作结束。pending row 删除与可见 message 插入在同一个 durable 事件事务中完成（[`inbox.ts` 324–389](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/inbox.ts#L324-L389)）。测试静态证据还表明，并发提升同一消息只产生一次 Delivered，多个 steer 按准入顺序进入；queue 不会被 steer 提升（[`session-prompt.test.ts` 1100–1124、1362–1414](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts#L1100-L1124)）。

`resume(sessionID)` 启动或加入已有执行，不追加 prompt，也不复制 Inbox 项（[`session-prompt.test.ts` 938–956](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts#L938-L956)）。同一 Turn 中可以有多个 Step 和运行中 steer；Idle 才是 Turn 边界。shutdown 不写普通 Idle，重启后的继续仍属于被中断的 Turn（[`schema/session-message.ts` 300–311](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-message.ts#L300-L311)；[`session-projector.test.ts` 846–894](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-projector.test.ts#L846-L894)）。

**fork。** 默认选最新消息，指定 `before` 时排除该消息，`through` 则包含它。父 Session 完全没有消息会报 `ForkEmptyError`，但 `before` 第一条消息可以产生空分支。projector 只复制 completed Assistant 以及非 running 的 Shell/Compaction 等已结算前缀，不复制 running Assistant。新分支获得新 Message ID，保留原 seq，并在复制后预留新 aggregate 序号；新行 `parent_id=null`，`fork_session_id` 和 `fork_boundary` 记录来源，cost/token 清零（[`core/session.ts` 363–416](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session.ts#L363-L416)；[`projector.ts` 122–322](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/projector.ts#L122-L322)）。测试还显示父分支之后各自追加、互不改写（[`session-create.test.ts` 634–694、826–998](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-create.test.ts#L634-L694)）。

fork 事件携带父 Session 当前的 instructions 与 instruction entries，不是重建边界时点的全部指令快照。这是本实现的具体选择，不能推广为“fork 必然恢复历史配置”。

**结束与删除。** Execution Succeeded/Failed/Interrupted、Turn 的 Idle、Session remove 和 archive 是不同观察面。`remove` 会 interrupt 并等待 idle，取消 Job、关闭 transport，删除父及子 Session 和事件日志（[`core/session.ts` 424–438](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session.ts#L424-L438)）。本案例只从 Schema 确认 archive/revert 字段及 Revert 投影入口，未把所有归档、回滚或关闭产品路径读成统一生命周期。

**持久化。** Bus 对 durable event 使用 aggregate keyed mutex，在 SQLite immediate 事务中执行 projector、可选 commit hook、aggregate 序号推进和可选 `EventTable` 写入（[`bus.ts` 305–493、554–670](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts#L305-L493)）。这里有两种持久性：投影和序号始终落库；可重放事件正文由配置决定。

生产 Server 把 `options.events?.persist` 传给 Bus（[`routes.ts` 184–188](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/routes.ts#L184-L188)），Bus 默认 `false`（[`bus.ts` 205–230](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts#L205-L230)）。CLI 的服务启动参数没有设置 `events`（[`cli/server-process.ts` 101–151](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/cli/src/server-process.ts#L101-L151)），所以这条生产路径沿用默认值。测试中的事件重放显式使用 `Bus.configured({persist:true})`，不能据此声称默认部署保存完整事件日志（[`session-create.test.ts` 1095–1169](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-create.test.ts#L1095-L1169)）。

**恢复。** Execution 在 drain 开始前，把 claim 与 Execution.Started 放在同一事务中；成功、失败和用户中断释放 claim，shutdown 保留 claim（[`execution.ts` 84–166](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution.ts#L84-L166)）。托管 Server 启动时调用 `resumeSuspendedSessions`（[`server/process.ts` 276–283](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/process.ts#L276-L283)）。

Restart 先持久增加恢复次数，再写 Synthetic 继续指令并启动执行；默认 `DEFAULT_MAX_ATTEMPTS=10`，超过预算写 Execution.Failed 并 release，避免无限 crash-loop。恢复时先处理后台结果和未结算调用，再恢复直接 Session 和子 Agent；queue 输入仍等 Turn 结束（[`restart.ts` 128–189、647–893](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts#L128-L189)；[`session-execution.test.ts` 462–640](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-execution.test.ts#L462-L640)）。

恢复是至少一次，不保证 Provider 请求或工具副作用 exactly-once。Runner 会把遗留 streaming/running Tool 结算为失败，而不是盲目重放不确定副作用（[`llm.ts` 459–483](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/llm.ts#L459-L483)）。Restart 注释还明确了托管服务协议假设：前进程已经死亡、注册锁以及未注册共享数据库服务不被 sweep。这些假设是部署边界，不是 claim 自身提供的跨进程互斥证明。

**并发。** 同一 aggregate 的 durable 发布由 keyed mutex 串行化；同一 Session 的 Execution 串行，resume 加入现有执行，活动期间的 wake 合并，settle 期间的新 wake 可启动后继 Execution；不同 Session 可以并行（[`run-coordinator.ts` 1–207](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts#L1-L207)）。这套机制覆盖进程内执行所有权和 SQLite 写入顺序，不应被改写为任意多进程安全协议。

### 问题三：功能与非功能需求的证据

以下只是供专题综合的候选，不是本项目已确认需求：

- 稳定身份与创建重试：Session ID 关联后续事实；重复创建应定义返回已有记录还是参数冲突，OpenCode 选择前者。
- 输入准入与执行分离：输入先获得持久结果，再独立决定是否启动；公开“已排队”不能冒充“已完成”。
- 幂等和冲突边界：调用方 ID 需要明确作用域、类型和第一次写入获胜规则；无 ID 重试不会自动去重。
- 多种历史读取：完整当前消息、pending Inbox、active history 和模型消息应分别定义，避免把压缩投影当完整事实。
- 分支隔离：fork 使用新身份并限定可复制状态；父子执行、fork、revert、archive、remove 不应合并成一个操作。
- 生命周期可观察性：Turn、Execution、进程、Session 记录各有终态；interrupt 接受与清理完成也要分开。
- 并发所有权：同 Session 串行与跨 Session 并行是进程内机制；跨进程恢复需要额外部署协议，不能由 ID 或 claim 字段自动推出。
- 恢复边界：写前 claim、恢复预算、遗留调用结算和 queued input 保留共同限制 crash-loop 与错误重放；仍不能保证外部副作用恰好一次。
- 存储与重放配置：当前投影持久化和事件日志持久化是不同能力，测试重放条件必须纳入部署证据。
- 失败与兼容性：损坏投影行会产生明确解码错误；旧行和旧事件有升级入口，但本案例没有覆盖完整迁移矩阵。

正式需求还需在专题综合中补齐适用对象、触发条件、处理行为、可观察结果和边界，并与其他来源比较。上述机制的存在不自动证明它们是通用最小需求。

## 技术方案系统分析

### 1. 实现定位与分层

本提交的主路径不是“Session 等于消息列表”，而是以下分层组合：

1. Protocol 与 Server 接收外部命令，检查 Session 是否存在并转换错误。
2. `Session` Core 接口与 ID-bound Handle 提供创建、读取、prompt、resume、fork、remove 等能力；Handle 只保存 ID，不缓存投影或 Runner。
3. Inbox 与 Bus 负责持久准入、aggregate 顺序和事务投影。
4. Store、SQL、Projector、History 负责当前状态、分页、active history 与 fork 复制。
5. Coordinator、Execution、Restart 负责进程内执行所有权和启动恢复。
6. Runner 与 Context 在边界内消费 Session 事实，形成实际模型请求。

产品生产装配位于 Server routes/process；CLI 通过 ServerProcess 启动同一服务图。一次性 `run` 也通过 Server 连接执行，不是另建一套无 Session 的内存消息主路径（[`cli/commands/handlers/run.ts` 6–43](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/cli/src/commands/handlers/run.ts#L6-L43)）。

### 2. 端到端控制流

```text
外部 create / prompt / resume / fork
  → Server 做存在性检查与错误映射
  → Session 协调重试并准备输入
  → Inbox 持久准入；resume=false 时在此停止调度
  → wake 创建或合并进程内 Execution
  → claim 与 Execution.Started 同事务提交
  → Runner 修复遗留状态，按 Position / Boundary 提升允许的输入
  → Context 读取 Session、Agent、Model、指令、Tool 和 active history
  → 一个 Logical Step 可包含多个 Physical Attempt；重试重读 Context，不重复提升输入
  → Assistant / Tool / Idle 等 durable 事件更新投影与 aggregate 序号
  → 无可继续工作时发布 Execution 终态并释放 claim
  → shutdown 保留 claim，下一次托管启动按预算恢复
```

fork 不走上述执行链：它读取父当前投影和最新 instructions，写一个 Forked 事件，由 projector 在新 aggregate 中复制已结算历史前缀。remove 则先停止执行和关联资源，再删除记录。三条路径不能混成“加载历史后继续”。

### 3. 状态与事实流

用户输入在准入阶段先成为 Inbox 事实，只有 Delivered 后才成为可见 Session Message。Assistant 和 Tool 的生命周期事件继续更新 message/part 表；Execution 事件更新 Session 的 busy、idle、最近 outcome 等摘要。`SessionStore.messages` 返回消息投影并叠加临时展示状态，`context` 与 Runner 使用 active history。二者读取目的不同，不能以一个接口的结果推断另一个接口必然相同。

每次模型请求并不直接读取整张消息表。Runner 在 Logical Step 和 Physical Attempt 边界重新加载 Context，History 选择压缩后的 active 范围，再经 `to-llm-message` 转成 Provider 可接受的消息。跨请求一致性来自持久事实、aggregate 序号和快照重载，而不是长期保存一个可变数组成员。

fork 复制的是选定投影前缀，生成新消息身份并清空用量汇总；它不是字节级复制事件表。事件级 replay 则是另一条路径：保存的事件被重新输入 Bus，在 fresh database 中先形成 Inbox，再由 Delivered 形成可见消息。两种“从历史产生状态”具有不同输入和保证。

### 4. 关键策略及归属

| 策略 | 实现归属与边界 |
| --- | --- |
| 创建幂等 | Core create 与投影竞争处理；同 ID 不同参数也返回第一次记录。 |
| 输入幂等 | Inbox reconcile/admit；同 Session 同类型第一次准入获胜，跨 Session 或类型冲突。 |
| 输入时效 | Runner/Boundary 决定 steer 与 queue 何时可提升；准入本身不保证立即进入模型。 |
| 顺序 | Bus 以 aggregate keyed mutex 和 immediate transaction 推进 seq；消息读取按 durable seq，而非 Event ID 字典序。 |
| 执行并发 | RunCoordinator 每 Session 一个执行 fiber，合并 wake；不同 Session 可并行。 |
| 取消 | interrupt 只表示已接受或本进程是否有活动；`awaitIdle` 才等待清理。Server 先检查 Session，Core 可直接委托未记录 ID。 |
| 恢复 | Execution claim、Restart sweep 和预算；至少一次，受托管部署协议约束。 |
| 不完整工作 | Runner 将遗留 Tool 置为失败；fork 只复制 settled 前缀。 |
| 持久化与重放 | 投影和序号始终持久；事件正文是否写入 EventTable 由部署配置决定。 |
| 历史裁剪 | History 处理 compaction 与 settled 前缀；完整压缩算法不在本案例范围。 |
| 兼容性 | Schema/History/Bus 有旧形状升级入口；完整迁移覆盖未核对。 |

### 5. 方案如何解决问题

这套组合用 Session ID 和 Message ID 保持事实归属，用 Inbox 把输入持久化从执行调度中拆开，用 aggregate seq 与事务避免“pending 已删除但可见消息未插入”的中间状态，用 active history 限制模型所见范围，用新分支 ID 隔离 fork 后的写入。

执行侧用进程内 Coordinator 避免同 Session 并发 drain，用写前 claim 发现进程遗留工作，用恢复预算阻止无限重启，用遗留 Tool 失败结算避免把不确定副作用当作可安全重放。Server 层的存在性检查与 Core 层的直接委托分别服务外部协议和内部组合，不能只读其中一层就概括所有调用路径。

这些机制维持的是特定条件下的一致性，不是无条件 exactly-once。持久化输入成功不代表模型执行成功，Execution 成功不代表所有外部系统已提交，claim 存在也不证明另一个进程一定已经死亡。

### 6. 代价、替代路径与边界

**调研推断：** 事件、当前投影、Inbox、active history 分层能分别服务重放、查询、运行中输入和模型请求，但增加了 Schema 解码、事件版本、投影一致性、旧行升级和部署配置的理解成本。尤其 `persist=false` 时仍能恢复当前投影，却不能把事件重放当成默认能力；运维方必须明确自己需要哪一种持久性。

**调研推断：** fork 采用“复制已结算前缀并重新标识”的方式，可以避免两个分支共享消息主键，也把 running 工作和用量汇总排除在外。代价是分支不是父历史的字节级镜像，最新 instructions 与边界历史之间也可能存在语义差异。需要完整审计或精确历史配置复现的系统，应另行评估，而不能直接照搬这一策略。

**调研推断：** 每 Session 一个进程内 fiber 简化了执行推理，跨 Session 并行仍共享 SQLite 与 Bus。aggregate mutex 和 immediate transaction 提供明确写入边界，但没有给出高负载下的队列容量、延迟或资源上限。本案例没有性能运行证据。

可独立成立的替代路径包括只用当前投影而不保存事件日志、只持久化输入而不自动恢复、以 fork 代替原 Session 回滚、或由外部托管系统提供跨进程互斥。OpenCode 选择了它们的特定组合，不表示其他 Agent 必须采用 Effect、Drizzle ORM、SQLite、fiber 或相同事件名。

## 推断与假设

1. **调研推断：Session 的核心不是单一消息数组，而是身份、事实、读取投影和执行所有权的组合。** 依据是四类数据表示及独立 Coordinator/Restart。不能据此推断所有产品元数据都属于最小 Session。
2. **调研推断：持久准入应先于调度。** `resume=false`、重试恢复已提交消息和 Inbox 事务共同支持这一边界。其他项目可采用不同存储，但仍需回答崩溃窗口中的输入去向。
3. **调研推断：历史事实与模型上下文应分别定义。** active history、压缩边界和 `to-llm-message` 说明全量事实不直接进入请求。具体压缩算法不是该推断的必要条件。
4. **调研推断：fork、父子执行和回滚需要分别建模。** 它们在新身份、历史复制、执行关系和资源清理上的行为不同。
5. **调研推断：恢复语义必须包含外部副作用边界。** 至少一次恢复与遗留 Tool 失败结算表明，仅保存消息不足以提供 exactly-once。
6. **配置边界：所读 CLI 启动路径未开启事件写入，不表示所有嵌入部署都关闭事件持久化。** 嵌入方可以通过 `events.persist=true` 开启；既有数据库也可能含有其他部署写入的事件，本案例未检查实际数据库。
7. **未验证假设：本案例不假定 claim 能阻止两个独立进程同时执行同一 Session。** 是否安全还取决于 Restart 注释中的注册与前进程死亡协议；未做跨进程故障运行验证。

## 失败、差异与限制

- **规范与 Core 的 interrupt 层次不同。** `specs/v2/session.md` 描述公共 interrupt 对未知 ID 返回 NotFound。Core `Session.interrupt` 直接委托执行器，对应测试明确覆盖未记录 Session 的委托；Server 入口则先调用 `requireSession`，Protocol 也声明 `SessionNotFoundError` 和 `interrupted=false`（[`session-prompt.test.ts` 298–335](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts#L298-L335)；[`server/handlers/session.ts` 625–637](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/session.ts#L625-L637)）。因此不是同一层实现相互矛盾，但不能省略 Server 检查而沿用公共语义。
- **durable 与事件落库不同。** Bus 默认不保存 EventTable；测试重放显式开启 persist。这是本案例核对生产装配后确认的配置边界，不把规范中的“事件日志”直接当成默认部署事实。
- **版本差异未展开。** 主提交测试已足够回答本案例问题，因此没有读取 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 的测试正文，也没有把旧 Loop 案例在该提交的结论复制过来。本文不能声明两个提交的所有 Session 文件完全相同。
- **事件版本只局部核对。** 默认 durable aggregate 为 `sessionID`、version=1；Deleted/Forked/Tool.Success/Tool.Failed 等定义有 version=2。未读 `session-event.ts` 全部中段，未建立完整事件版本清单。
- **projector 未读 635–799。** 已读 fork、消息、Execution、Inbox 和 Revert 的直接相关分派，但不能声称覆盖每个事件的全部投影细节。
- **旧格式迁移未完整阅读。** `session-legacy.ts` 和 History 只确认升级入口及部分旧行处理，没有验证所有历史版本、损坏数据和向前兼容组合。
- **未覆盖所有产品生命周期。** archive、revert、move、background、子 Agent 和权限只在直接交界出现；未读完整 UI、CLI 命令和权限产品，不把它们合并成单一 Session 状态机。
- **本地与网络取证限制。** 本地异常工作树未修改；部分 raw 请求连接重置，改用固定 SHA Contents API。主树和所用正文最终可取得，未把失败请求当成源码缺口。
- **没有运行事实。** 未验证实际崩溃窗口、SQLite 竞争、多进程死亡时序、性能、背压、恢复延迟和真实工具副作用。

## 范围变化与停止

本案例没有新增来源、资料类别或研究问题。相对旧 Loop 案例，补读 Session 存储投影、Inbox、Bus、生产 Server 装配和主提交 Session 测试，属于已确认计划内的范围补全；这些文件正是回答事实持久化、历史投影和恢复边界所需，不构成完整产品研究扩张。

停止时，主提交完整树已核对，直接相关候选均有采用、限定采用或排除记录；创建、追加、继续、fork、删除、持久化、恢复和进程内并发已有源码及选定测试静态证据。继续读取同类 UI、Provider 或完整 Loop 文件不会增加本案例的 Session 抽象信息。

仍有明确缺口：完整事件版本与旧格式迁移、projector 635–799、所有产品生命周期以及跨进程运行验证。这些不妨碍当前定向案例停止，但禁止把“已完成”理解为整个 OpenCode 来源已全覆盖。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制及其证据链如下：

1. **身份、消息与聚合顺序**：Session ID 聚合持久事实，Message ID 全局唯一，aggregate seq 决定历史顺序。见[问题二](#问题二事实与生命周期)和[状态与事实流](#3-状态与事实流)。
2. **准入、投递与执行三段分离**：输入先进入 Inbox，Delivered 后成为可见消息，resume/wake 独立控制执行。见[端到端控制流](#2-端到端控制流)。
3. **事实、当前投影和 active history 分离**：完整消息读取、pending 输入和模型请求各有范围，压缩不是删除原始事实的同义词。见[问题一](#问题一概念能力边界与领域模型)。
4. **幂等必须写明作用域与第一次写入规则**：创建和输入的重试策略不同，跨 Session 或跨类型冲突不能静默吞并。见[问题二](#问题二事实与生命周期)。
5. **分支不是原历史继续**：fork 更换身份、复制 settled 前缀、清零用量并隔离后续追加；parentID、revert、remove 各有语义。见[fork 与结束段落](#问题二事实与生命周期)。
6. **执行所有权与持久身份分离**：进程内同 Session 串行、wake 合并，持久 claim 用于恢复；跨进程安全仍依赖托管协议。见[关键策略及归属](#4-关键策略及归属)。
7. **恢复是有预算的至少一次过程**：写前 claim、Synthetic 继续指令、遗留调用失败结算和 queue 保留共同限制恢复；不承诺外部副作用 exactly-once。
8. **事件重放是可选部署能力**：投影与序号持久化不等于 EventTable 持久化，案例和测试必须记录配置条件。见[持久化段落](#问题二事实与生命周期)及[失败、差异与限制](#失败差异与限制)。
9. **非功能证据边界**：事务、唯一约束、解码错误和恢复预算提供可解释性，但本案例没有性能、容量、跨进程故障或真实副作用运行证据。

专题综合应保留这些机制之间的事实流和限制，再与其他来源比较。本案例不建议直接复制 OpenCode 的 Effect 服务图、SQLite 表、事件名、默认恢复次数或具体 fork 投影作为本项目公共设计。
