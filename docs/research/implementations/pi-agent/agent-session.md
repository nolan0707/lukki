# Pi：Agent Session 固定版本案例

## 基本信息

- 项目名称：Pi（`earendil-works/pi`）
- 仓库地址：[https://github.com/earendil-works/pi](https://github.com/earendil-works/pi)
- 许可证：MIT，见固定版本 [LICENSE](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/LICENSE) 及各包 `package.json`
- commit SHA：`35690c6ded0c2f8bd5d53055694c794efd028dc0`
- 调研日期：2026-12-06 至 2026-12-07
- 关联 Topic 与研究计划：[AGENT-002：Agent Session 需求调研](../../../topics/AGENT-002-SESSION-REQUIREMENTS/00-research-plan.md)
- source_id：`pi-agent`
- 状态：已完成（仅表示本案例已完成固定版本树筛查、直接相关候选处置和定向阅读，不代替 Topic 权威状态）

## 研究问题与范围

本案例回答计划中的三个问题：Session 的概念、边界和领域模型；创建、追加、继续、恢复、分支、结束、持久化与直接相关的并发语义；这些实现能为后续功能和非功能需求提供什么证据。

阅读范围覆盖同一仓库中三个不能混用的层次：`packages/agent` 的进程内有状态 Agent 包装器，`packages/coding-agent` 的单对话 JSONL Session 及产品/SDK 组合层，以及 `packages/durable` 的实验性持久执行 Session。Loop、Context、Runtime、Tools 只读到与 Session 所有权、事实投影、替换和恢复直接相关的交界。

非目标包括完整 Agent Loop、完整 coding-agent 产品、模型 Provider、权限、界面、导出分享、数据库选型和多租户部署。既有 [pi-agent README](README.md) 属于 AGENT-001 的 Loop 调研，只用作定位线索；本文另行核对了 Session 与 Durable 的实际源码、文档和测试，不把既有 Loop 结论直接当作 Session 事实。

## 来源与永久链接

所有具体实现结论都指向上述 commit 的 GitHub 永久链接。固定版本包清单显示三个包的版本均为 `1.8.0`：[@earendil-works/pi-agent-core](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/package.json)、[@earendil-works/pi-coding-agent](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/package.json) 和 [@earendil-works/pi-durable](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/package.json)。其中 Durable README 明确标为 Experimental，API 可能无通知变化，见 [README 1–5](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/README.md#L1-L5)。

下文区分“文档事实”“源码事实”和“调研推断”。测试也归入源码事实，但它只证明固定版本中存在相应测试及断言；本次没有执行它们，因此不写成运行事实。

## 资料发现与覆盖记录

- 覆盖方式：固定版本完整树核对，加直接相关源码、测试和官方文档的定向选读。
- 固定版本树清单：通过 [GitHub Git Tree API](https://api.github.com/repos/earendil-works/pi/git/trees/35690c6ded0c2f8bd5d53055694c794efd028dc0?recursive=1) 于 2026-12-06 核对。返回 SHA 与计划一致，`truncated=false`，共 7,045 个条目；筛查范围为 `packages/`，并检查 `apps/p2` 等产品层候选以决定排除。
- 本地访问限制：本地 `external/pi-mono` 是稀疏过滤克隆。已有 Agent Blob 使用带 `RESEARCH_TOPIC=AGENT-002-SESSION-REQUIREMENTS` 的只读 Git 命令；缺失 Blob 的按需抓取因网络失败，后续改用同一 SHA 的 GitHub Contents API。没有修改第三方仓库。
- 覆盖边界：完成的是与本专题直接相关路径的覆盖，不是 7,045 个条目的逐文件阅读。未展开项均在下表登记；未读取的产品和相邻能力不用于反推 Session 行为。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/coding-agent/docs/session-format.md` | 1、2、3 | 采用 | 单会话 JSONL 格式、Entry 类型、树、投影、压缩与迁移；全文，见实际阅读记录 |
| `packages/coding-agent/docs/sessions.md` | 1、2 | 采用 | CLI 创建、continue、resume、tree、fork、clone 和 cwd；全文 |
| `packages/coding-agent/docs/sdk.md` | 1、2、3 | 采用 | `AgentSession`、`SessionManager`、Runtime 替换、并发输入和 settled 交界；全文 |
| `packages/agent/src/agent.ts`、`types.ts` | 1、2 | 采用但限定 | 只用于证明低层内存状态、队列、Run 和 Provider `sessionId` 的边界，不展开 Loop |
| `packages/coding-agent/src/core/session-manager.ts` | 1、2、3 | 采用 | SessionManager 的主要事实源；类型、加载、写入、投影、分支、fork 和静态入口 |
| `packages/coding-agent/src/core/agent-session.ts` | 1、2、3 | 采用但定向 | 组合层的事件持久化、 finalized context、prompt 并发、abort、settled 和树导航；未声称读完 4,616 行全部工具与扩展逻辑 |
| `packages/coding-agent/src/core/agent-session-runtime.ts` | 1、2 | 采用 | 当前 Session 替换、切换、fork、import、旧资源失效与退出清理；全文 |
| coding-agent Session 文件、迁移、投影、分支和并发测试 | 2、3 | 采用 | 交叉核对写入失败回滚、损坏行、活动分支、压缩和并发 guard；实际范围见下表 |
| `session-file-invalid.test.ts`、CLI selector/share/export 测试 | 2 | 排除 | CLI 错误呈现、文件选择和分享不增加核心机制；无效文件保留行为已由 `file-operations.test.ts` 覆盖 |
| `load-entries.test.ts`、`save-entry.test.ts`、`tree-traversal.test.ts` | 2 | 排除出正文证据 | 只核对测试索引；预加载、标签和遍历细节与已采用实现及测试重复，未读正文 |
| coding-agent examples、session picker、session-share、session-export | 1、2 | 排除 | 示例和展示/导出层不改变核心事实与恢复机制；未展开 |
| `packages/durable/README.md` | 1、2、3 | 采用 | Durable 的概念、公开生命周期、busy、fork、Storage 和失败语义；定向读取直接相关章节 |
| `packages/durable/docs/spec.md` | 1、2、3 | 采用但定向 | 核心不变量、记录模型、commit、Submission、fork、恢复和 Storage 契约；选读直接相关段落 |
| `packages/durable/docs/group-commit.md` | 2、3 | 采用但降级 | 文档标为 design、revision 2；只作设计背景，当前行为由 `writer.ts`、spec 和测试交叉证明 |
| `packages/durable/src/session/session.ts` | 1、2、3 | 采用 | mutation line、提交、失败闩锁、关闭、观察和 deferred commit 路径 |
| `transaction.ts`、`writer.ts`、`forks.ts` | 1、2、3 | 采用 | 原子批次组装、Conversation/Entry 写入、fork 文档选择、分组存储与顺序发布 |
| `src/harness/harness.ts`、`scheduler.ts` | 1、2、3 | 采用但定向 | Harness.open、resume、任务恢复、restart limit、句柄和关闭交界；未展开完整调度器 |
| `src/harness/context.ts`、`submissions.ts` | 1、2、3 | 采用 | 活动历史到模型 Context 的推导，以及 Submission 准入、去重和 busy 分支 |
| `src/storage/jsonl/storage.ts` | 2、3 | 采用 | Durable JSONL 的 main/sidecar、提交标记、torn line 修复和只读打开 |
| Durable fork、deferred、group commit、generation recovery、storage failure、JSONL 测试 | 2、3 | 采用 | 只读测试源码，交叉核对关键不变量和故障窗口；未运行 |
| `session-definitions.test.ts` | 1、2 | 排除 | 测试索引显示重点是 Document 类型和版本定义，未读正文；不用于证明 Session 生命周期 |
| Memory、IndexedDB、SQLite、Cloudflare Storage 的逐后端实现 | 2、3 | 排除 | 本案例需要共同 Storage 契约和一种文件恢复实现，不比较数据库或部署后端 |
| 完整 Durable Task、Tool、信号、遥测和 benchmark | 1—3 | 排除 | 只保留 Task 恢复与 Session 提交线的直接交界，其余超出范围 |
| `apps/p2`、插件、同步原型和 Session UI | 1、2 | 排除 | 产品/应用层候选，不是上述核心 Session 机制的必要证据；未展开 |
| 完整 Loop、Context、Tools、Runtime、Provider 和前端资料 | 1—3 | 排除 | 计划非目标；已读文件中也只采用 Session 直接交界 |

本次没有新增来源、资料类别或研究问题。固定树中补读的 Durable 路径属于原计划允许的源码、测试和官方文档范围，已逐项登记，不构成范围扩张。

## 术语与阅读约定

- **低层 `Agent`**：`packages/agent` 的进程内包装器，持有 `AgentState`、消息数组、运行中队列和一个活动 Run。它的 `sessionId` 只是转发给 Provider 的缓存标识，不是持久 Session 的证据，见 [agent.ts 182–226](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L182-L226)。
- **`AgentState`**：低层 Agent 的可变状态，含 system prompt、模型、thinking level、tools、messages 和流式/错误状态。`messages` 表示当前 transcript，但该层没有文件或跨进程恢复，见 [types.ts 382–420](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/types.ts#L382-L420)。
- **`SessionManager`**：coding-agent 中一个会话的事实和投影管理者。一个持久实例对应一个 JSONL 文件；条目通过 `id`/`parentId` 构成树，`leafId` 指向当前活动路径末端。
- **活动路径（active branch）**：从当前 leaf 沿 parent 链到根的路径。完整 Entry 树、活动历史和发送给模型的消息不是同一个集合。
- **`AgentSession`**：coding-agent 的产品/SDK 组合对象，把一个低层 Agent、SessionManager、设置、扩展、压缩、重试和输入队列组合成一个可交互会话。
- **`AgentSessionRuntime`**：当前 `AgentSession` 及 cwd 相关服务的持有者。新建、切换、fork、import 会替换活动对象，而不是让所有旧句柄透明指向新会话。
- **Durable `Session`**：`packages/durable` 中一个 Storage 上的原子变更与恢复边界，包含多个 Conversation、Entry、Task、Submission 和 Document。它不是 coding-agent 的 `SessionManager` 别名。
- **Durable `Conversation`**：一个不可变 Entry transcript 的逻辑视图。handle 主要携带 ID；Conversation 可通过 `parent.conversationId` 和 `parent.at` 指向分支来源。
- **Durable `Entry`**：已提交、不可变的会话记录，可带模型消息、head 标记和 context edits。原始 Entry 保留，活动上下文由 head 和编辑规则推导。
- **Durable `Submission`**：一次输入、continue 或 write 的持久准入记录。准入成功只说明工作已被接受，不说明模型运行已经完成。
- **Durable `Task` / `Document`**：Task 是可恢复执行及其状态；Document 是 Session、Conversation 或 Task 作用域内的持久结构化状态。二者都属于 Session 的提交边界，但不等于对话消息。
- **head marker**：Durable 用来确定活动上下文起点的 Entry。reset 和 compaction 改变后续投影，不删除旧 Entry。
- **JSONL**：逐行 JSON 的统称。本仓库至少有 coding-agent 的单会话 Entry 文件和 Durable 的 main/sidecar 存储两种不同格式，不能互换。

## 实际阅读记录

下表只声明实际读取范围。行号均属于固定 SHA；“全文”指该次取得的固定版本正文全文。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| 固定版本 Git Tree | 完整树元数据，7,045 条目 | 源码事实 | 树完整性、包分布、候选采用与排除 |
| 三个包的 `package.json` | 全文 | 源码事实 | 包名、版本、MIT、导出和 Durable 实验包定位 |
| `packages/agent/src/agent.ts` | 137–263、340–420、430–565、569–623 | 源码事实 | 内存状态、队列、Run 重入、快照、reset、事件折算和 Provider sessionId |
| `packages/agent/src/types.ts` | 382–420 | 源码事实 | `AgentState` 字段及内存 transcript |
| `coding-agent/docs/sessions.md` | 全文 1–82 | 文档事实 | 自动保存、临时会话、continue/resume、tree/fork/clone 和 cwd |
| `coding-agent/docs/session-format.md` | 全文 1–293 | 文档事实 | v1/v2/v3、Entry 类型、活动路径、compaction、context edit 和投影 |
| `coding-agent/docs/sdk.md` | 全文 1–147 | 文档事实 | 权威 finalized context、Runtime 替换、并发 prompt、agent_end 与 agent_settled |
| `core/session-manager.ts` | 41–250、264–593、612–686、999–1900 | 源码事实 | Entry/Header、迁移、加载、写入、回滚、投影、branch、createBranchedSession、create/open/continue/inMemory/forkFrom |
| `core/agent-session.ts` | 431–585、1000–1115、1125–1339、1518–1577、1965–2251、2309–2326、2640–2681、4180–4373 | 源码事实 | Agent 与 Manager 组合、事件持久化、投影回写、settled、prompt 准入、abort/idle、树导航 |
| `core/agent-session-runtime.ts` | 全文 1–488 | 源码事实 | 替换前 abort、持久化收尾、服务重建、fork/import 和资源失效 |
| `session-manager/file-operations.test.ts` | 25–140、436–590 | 源码事实 | 损坏行、末尾换行、无效文件保留、首次落盘、追加失败回滚 |
| `session-manager/migration.test.ts` | 全文 1–78 | 源码事实 | v1 线性记录迁移为树、v3 标识和幂等性 |
| `session-manager/build-context.test.ts` | 126–200、225–319 | 源码事实 | 最新压缩、活动分支、branch summary、孤儿和缺失 leaf 行为 |
| `agent-session-concurrent.test.ts` | 50–180、291–335、483–630 | 源码事实 | 运行中 prompt 拒绝或排队、完成后可再 prompt、慢扩展下的事件持久顺序 |
| `agent-session-branching.test.ts` | 90–156 | 源码事实 | 从用户消息 fork、内存 fork、中段 fork 后的上下文 |
| `durable/README.md` | 1–5、46–272、484–762、876–1100 | 文档事实 | Experimental、Conversation、恢复、busy、fork、Storage、单写者和错误 |
| `durable/docs/spec.md` | 36–540、650–939、1070–1181、1390–1464、1803–2097、3093–3322、5128–5334、6640–7352 | 文档事实 | 领域记录、状态机、commit、fork、deferred、上下文、Storage 和非目标 |
| `durable/docs/group-commit.md` | 全文 1–299 | 文档事实 | 分组提交的设计意图；不单独作为当前运行证明 |
| `durable/src/session/session.ts` | 130–420、437–570、779–830、901–970、1079–1140、1924–2129 | 源码事实 | Session 创建、mutation line、读写 gate、失败、close、观察和 deferred admission |
| `durable/src/session/transaction.ts` | 340–480、790–870 | 源码事实 | Conversation fork、Entry append、原子组装、失败撤销和 holdable 限制 |
| `durable/src/session/writer.ts` | 全文 1–361 | 源码事实 | group commit、按 line 顺序发布、部分前缀、失败传播和 outcome gate |
| `durable/src/session/forks.ts` | 全文 1–97 | 源码事实 | fork 点可见性、asOf/current Document 选择和冲突检查 |
| `durable/src/harness/harness.ts` | 1–200、230–390、540–633 | 源码事实 | Conversation 操作、Harness.open、openTasks、resume、submission 和关闭交界 |
| `durable/src/harness/scheduler.ts` | 470–525、2000–2045、3360–3401 | 源码事实 | running→pending reconciliation、readOnly、restartLimit 和 Task 状态改写 |
| `durable/src/harness/context.ts` | 全文 1–382 | 源码事实 | head/tail 范围、最新 edit、失败响应排除、工具结果排序和缺失结果补错 |
| `durable/src/harness/submissions.ts` | 全文 1–319 | 源码事实 | Submission 持久准入、requestId 去重、busy/idle、continue 和队列 |
| `durable/src/storage/jsonl/storage.ts` | 262–430、657–760、850–945 | 源码事实 | main/sidecar 提交、poison、fsync 条件、恢复截断、只读打开和损坏检测 |
| `durable/test/session-forks.test.ts` | 394–422、632–688 | 源码事实 | 不可见 fork 点拒绝、Session/Task Document 不复制 |
| `durable/test/session-deferred-commits.test.ts` | 188–230、637–661 | 源码事实 | 仅特定文档可延迟、其他写立即落盘、崩溃只保留已存状态 |
| `durable/test/session-group-commit.test.ts` | 169–199、389–439、697–719、919–947 | 源码事实 | 批量存储、顺序 outcome、失败前缀、发布间隔和 256 背压 |
| `durable/test/harness-generation-recovery.test.ts` | 41–166 | 源码事实 | prepare/request/partial 三种中断后的重开恢复 |
| `durable/test/harness-storage-failure.test.ts` | 84–154 | 源码事实 | 首个 Storage 错误、后续 SessionFailed、watch/idle/task 收尾 |
| `durable/test/jsonl-storage.test.ts` | 419–484、1146–1231、1333–1512 | 源码事实 | torn append、已确认前缀、缺失 sidecar、批量恢复和只读不写 |

## 运行验证

未运行 Pi、第三方构建、安装、脚本或测试，也未调用真实模型服务。研究计划不默认授权这些操作；本案例的测试结论来自固定版本测试源码，而非本机执行。未产生 API 费用。本地稀疏克隆的 Blob 抓取失败只影响取证方式，已通过同一 SHA 的官方 GitHub API 补读；没有把网络失败或测试名称写成运行结果。

## 对研究问题的回答

### 问题一：概念、能力边界与领域模型

这个仓库没有一个贯穿所有层的统一 Session 定义，至少有三个层次。

| 层次 | 实际持有者 | 事实和生命周期 | 明确边界 |
| --- | --- | --- | --- |
| 低层 Agent | `Agent.state`、活动 Run、steering/follow-up 队列 | 一次进程内 Agent 的当前 transcript 和运行状态；`prompt()`、`continue()`、`reset()` 在活动 Run 中拒绝重入 | 没有 Session Store、文件恢复或树分支 API；`sessionId` 是 Provider 缓存标识，[源码](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L182-L226) |
| coding-agent Session | `SessionManager`；由 `AgentSession` 和 Runtime 组合 | 一个对话的 Entry 树、活动 leaf、配置变化、压缩和编辑；可持久化到单个 JSONL，也可只在内存 | 不等于一次低层 Run，也不包含多个独立 Conversation 的持久任务系统 |
| Durable Session | `SessionImpl` 与 `HarnessImpl`，位于一个 Storage 上 | 多 Conversation、Entry、Task、Submission、Document 的原子提交、发布、关闭和重开恢复 | Experimental；明确不做跨进程多写者合并，见 [spec 7336–7352](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L7336-L7352) |

coding-agent 的 SDK 文档把 SessionManager 称为 finalized model context 的权威来源；直接赋值 `session.agent.state.messages` 不会替换持久上下文。源码中 `_refreshFinalizedContext()` 反而从 `SessionManager.buildSessionProjection()` 重建并写回 `agent.state.messages`，见 [agent-session.ts 1025–1031](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1025-L1031)。因此低层消息数组是当前使用中的投影缓存，不是产品会话的唯一事实源。

Durable 又把“会话事实”扩大到 Conversation 之外的 Task、Submission 和 Document。`Session` 的公开接口围绕 `commit`、`close`、`closed`、观察和快照，而不是简单消息数组，见 [spec 1390–1464](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L1390-L1464)。这说明同名 Session 可以表示对话记录，也可以表示更大的持久执行边界，不能只看类名归并。

### 问题二：事实、生命周期、持久化和并发

#### 创建、追加与继续

coding-agent 新建 Session 时生成 UUIDv7、v3 Header、cwd 和可选 `parentSession`，内存树与 leaf 同时初始化，见 [SessionManager.newSession 1077–1103](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1077-L1103)。持久文件不是构造时立即创建：只有出现 user 或 assistant 消息才首次写入，模型和 thinking 设置等空会话只留内存；首个 user 消息就触发落盘，避免第一轮没有 assistant 时丢失输入，见 [1188–1217](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1188-L1217) 和 [测试 525–569](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/session-manager/file-operations.test.ts#L525-L569)。

每个新 Entry 以当前 leaf 为 parent，追加后推进 leaf。`AgentSession` 在低层 `message_end` 后把 system、user、assistant、toolResult 或 custom message 写入 Manager，见 [1233–1259](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1233-L1259)。模型选择、thinking level、usage、compaction、context edit、label 和自定义状态使用各自 Entry 类型，而不是全部伪装成聊天消息。

这里三个“继续”含义不同：

- 低层 `Agent.continue()` 推进当前内存 Run 的后续请求，不负责恢复文件。
- coding-agent `SessionManager.continueRecent()` 选择最近文件，找不到则新建；CLI `--continue` 与 `--resume` 的差别主要是选择策略，见 [1830–1838](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1830-L1838) 和 [sessions.md](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/sessions.md)。
- Durable `Submission.type="continue"` 是会话运行准入：busy 时拒绝且不写入；idle 时放置已有队列项并启动 Run，不为 continue 自身追加一个输入 Entry，见 [submissions.ts 266–275](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/submissions.ts#L266-L275)。

#### 原始事实、活动历史与模型上下文

coding-agent 的 Header 不属于树，其他 Entry 具有 `id`、`parentId` 和时间戳。`buildSessionPath()` 沿 parent 链取活动路径；`buildContextEntries()` 再应用最新 compaction；`buildSessionProjection()` 对活动路径应用每个 target 的最后一个 context edit；`buildSessionContext()` 最终生成消息、模型和 thinking level。源码链见 [390–416](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L390-L416)、[476–514](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L476-L514) 和 [546–576](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L546-L576)。

`custom` Entry 不进入 LLM Context，`custom_message` 进入；compaction 不删除原始 Entry；context edit 只改未来模型投影，不改原始历史、UI、导出或统计。这些类型和边界见 [session-format.md](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/docs/session-format.md)。投影仍保留 `sourceEntry` 关联，使恢复逻辑能追踪被替换或省略消息的来源。

Durable 使用另一条推导链：先在 Session line 上固定最新 head 和 tail，再扫描该范围；每个 target 的最新 edit 生效；stop reason 为 `aborted`、`error`、`deferred` 的 assistant 消息不进入后续模型上下文。工具结果按 assistant 的调用顺序重排，缺失结果会合成错误 toolResult，未匹配结果被丢弃，见 [context.ts 132–158](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/context.ts#L132-L158)、[282–289](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/context.ts#L282-L289) 和 [344–382](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/context.ts#L344-L382)。原始失败或中止响应仍可存在于 Entry 中，但不能直接等同于后续请求输入。

#### 分支、fork 与恢复

coding-agent 有两种分支操作：

1. `branch()` 只移动当前 leaf，下一条 Entry 形成新子节点，旧 Entry 不修改或删除；`resetLeaf()` 允许从根前重新编辑。需要保留被放弃路径的摘要时，`branchWithSummary()` 在新位置追加 `branch_summary`，见 [1612–1664](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1612-L1664)。`AgentSession.navigateTree()` 在流式运行、prompt preflight 或 compaction 期间拒绝导航，成功后重建 finalized context，见 [4191–4202](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L4191-L4202) 和 [4318–4351](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L4318-L4351)。
2. `createBranchedSession()` 创建新 Session ID 和新文件，只保留根到指定 leaf 的路径，并重接被移除 label 所造成的父子关系；Header 的 `parentSession` 指向旧文件，见 [1671–1765](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1671-L1765)。`forkFrom()` 则把另一项目目录的完整历史复制到目标 cwd 的新 Session。内存模式可以复制路径但不产生文件。

Durable 的 fork 不移动父 Conversation 的指针，而是在原子事务中创建带 `parent={conversationId,at}` 的新 Conversation。fork 点必须对父 Conversation 可见，见 [transaction.ts 374–425](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/transaction.ts#L374-L425)。Entry 历史经 parent.at 继承；Conversation Document 按定义选择 `asOf` 或 `current`，`initial` 文档不复制，Session Document 保持共享，Task 及其 Document 不复制，见 [forks.ts 25–97](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/forks.ts#L25-L97) 和 [spec 1803–1851](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/docs/spec.md#L1803-L1851)。这和 coding-agent 的同文件分支不是同一种状态迁移。

#### 序列化、写入与损坏处理

coding-agent 的当前格式是 v3 JSONL。v1 是线性历史，加载时补 `id`/`parentId` 形成树；v2 已有树；v3 把 `hookMessage` 改为 `custom`。迁移会重写文件；普通追加则每行序列化一个 JSON 对象。首次写入使用 `openSync(...,"wx")`，后续使用 `appendFileSync`。追加前先更新内存，写失败会移除刚加的 Entry、删除索引并恢复旧 leaf，见 [1220–1234](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1220-L1234)。

加载会跳过 malformed 行；已有有效 Header 且文件末尾缺换行时，会补换行，包括末尾是 malformed fragment 的情况。非空但没有有效 Session Header 的文件会拒绝打开并保持原内容，见 [file-operations.test.ts 86–126](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/session-manager/file-operations.test.ts#L86-L126) 和 [468–489](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/test/session-manager/file-operations.test.ts#L468-L489)。迁移重写直接使用 `openSync(...,"w")`，在已读路径中没有看到临时文件原子替换，见 [session-manager.ts 1144–1155](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/session-manager.ts#L1144-L1155)。因此不能把普通追加失败回滚扩大解释为全文件崩溃一致性保证。

Durable JSONL 是目录存储：`main.jsonl` 保存严格递增的 commit marker，Document 和部分 Task 内容位于 sidecar。提交先写 sidecar，再把同组 marker 一次追加到 main；在 marker 确认前，sidecar 尾部不算已提交。可写打开会截断 torn final line 和未确认 sidecar 尾部；只读打开只在内存跳过它们，不创建目录、不修复文件，见 [storage.ts 292–390](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/storage/jsonl/storage.ts#L292-L390) 和 [657–695](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/storage/jsonl/storage.ts#L657-L695)。已确认 sidecar 缺失、顺序倒退或完整行 malformed 会作为损坏报错，而不是静默跳过，见 [903–945](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/storage/jsonl/storage.ts#L903-L945) 及 [测试 1210–1231](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/jsonl-storage.test.ts#L1210-L1231)。

`fsync` 是可配置条件，不应省略。开启时，源码在 marker 前刷新 sidecar 及必要目录项；关闭时不能据此声称掉电持久性，见 [storage.ts 393–425](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/storage/jsonl/storage.ts#L393-L425)。

#### 结束、重开和崩溃恢复

coding-agent 的低层 `agent_end` 只表示一次 Run 结束。组合层还可能自动重试、压缩、处理队列或运行 settle 前扩展；`_startRun()` 在这些后续动作完成后才发出 `agent_settled`，见 [agent-session.ts 1980–2024](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L1980-L2024)。`waitForIdle()` 等待的是组合层 idle，不是文件删除或 Session 永久终止。

Runtime 替换 Session 时先 `await session.abort()`，确保 outgoing turn 的中止消息和 tool results 持久化，再关闭扩展、拆除 UI 并 dispose，见 [agent-session-runtime.ts 186–197](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session-runtime.ts#L186-L197)。替换后旧订阅和扩展上下文失效，需要重新绑定；这属于运行资源生命周期，不等于原 JSONL 历史被关闭或删除。

Durable `Harness.open()` 创建组合对象并执行 `openTasks()`，但不会仅因 open 就自动 resume 调度；`resume()`、submit 和 wait 等操作会请求推进，见 [harness.ts 608–632](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/harness.ts#L608-L632) 和 [submissions.ts 90–119](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/submissions.ts#L90-L119)。可写恢复把遗留 `running` Task 改为 `pending` 并增加 restart 计数，保留 waiting/sleeping；readOnly 只加载，不做这项改写。达到 `restartLimit` 的任务会在之后预留时终止，避免无限崩溃循环，见 [scheduler.ts 478–523](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L478-L523) 和 [2016–2030](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/scheduler.ts#L2016-L2030)。

恢复不是简单“重新播放消息”。固定测试分别覆盖准备提交前中断后重做 prepare、请求前无 partial 时使用固定请求重发、已提交 partial 转为 aborted Entry 后用相同消息重发，见 [harness-generation-recovery.test.ts 41–166](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/harness-generation-recovery.test.ts#L41-L166)。Submission 可在重开后按 ID 重新取得；同一 Conversation 内相同 `requestId` 的重试返回已有 Submission，类型不同则报错，见 [submissions.ts 220–237](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/harness/submissions.ts#L220-L237)。

`close()` 先封禁新准入，再等待已接纳提交、invocation 和进行中的 Storage 调用收尾，保存可保存的 held document 并关闭后端。正常和失败结束分别通过 `closed={kind:"closed"}` 与 `{kind:"failed",error}` 观察，见 [session.ts 779–830](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/session.ts#L779-L830)。重开后旧句柄不能假定为仍有效，需要重新取得。

#### 并发与可见性

低层 Agent 和 coding-agent 的组合层都是单活动 Run 模型。coding-agent 在异步 prompt preflight 期间增加计数，防止树导航穿插；真正启动前再次检查 streaming，避免两个同 tick prompt 都启动 Run。运行中调用 `prompt()` 必须显式选择 `steer` 或 `followUp`，否则抛错，见 [agent-session.ts 2200–2251](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2200-L2251) 和 [2309–2326](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/coding-agent/src/core/agent-session.ts#L2309-L2326)。这是进程内准入和队列语义，不是跨进程文件锁。

Durable 把所有变更放在一条 mutation line 上，事务回调成功后形成一个原子批次。Writer 可以把存储调用进行中接纳的多个提交合并到一次 `Storage.commit()`，但仍按 line 顺序逐个发布和交付 outcome。读取若触及尚未发布的 key，会等待其 publication；因此批量 I/O 不改变逻辑顺序，见 [writer.ts 71–97](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/writer.ts#L71-L97) 和 [160–199](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/writer.ts#L160-L199)。Session 还限制最多 256 个已启动但未交付 outcome 的 job，形成背压，见 [session-group-commit.test.ts 919–947](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/session-group-commit.test.ts#L919-L947)。

分组提交失败时，Storage 已确认的前缀可以发布，拒绝项及其后续项不发布；后续调用得到 `SessionFailed`。这意味着“一个 Storage 调用包含多批”不等于“所有批次的最终可见性同时发生”，见 [writer.ts 201–305](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/writer.ts#L201-L305) 和 [测试 414–437](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/session-group-commit.test.ts#L414-L437)。

Durable 明确要求一个 Storage 同时只有一个写入进程，没有跨进程锁或 CRDT 合并。readOnly viewer 可以观察另一个进程写入的 Storage，但这不是多写者支持。coding-agent 的已读 SessionManager/Runtime 路径也未提供跨进程追加协议；本案例不据此断言整个产品绝无外部协调，只确认核心 Manager 的同步文件写入本身没有提供这种保证。

### 问题三：可供需求综合的证据

以下是候选能力和正确性问题，不是 AGENT-002 已确认需求，也不要求本项目照搬类名或存储格式。

**功能侧候选：**

- 区分新 Session、同 ID 续接、单次 Run 继续和崩溃后恢复。coding-agent 的 `continueRecent()` 与 Durable 的 idle-only `continue` 已证明“继续”不是足够精确的通用契约。
- 分离完整事实、活动历史和模型投影。两条实现都保留原始记录，同时通过分支、compaction/head 和 edits 决定后续模型输入。
- 给分支明确身份和来源。同文件移动 leaf、新文件复制路径、Durable 新 Conversation 的 parent.at 具有不同隔离和存储代价。
- 把输入准入、Run 结束、组合层 settled、Session close 和进程退出分开观察。coding-agent 的 `agent_end`/`agent_settled` 与 Durable 的 Submission/Task/Session 状态提供了反例。
- 支持临时 Session 与持久 Session，并明确首次持久化时点。coding-agent 只有设置的空会话不留文件，首个用户输入即保存。
- 如果需要重试安全，定义请求标识和去重作用域。Durable 的 `requestId` 只在同一 Conversation 内查找已有 Submission，不能推广成全局去重。
- 分支时明确哪些非消息状态继承。Durable 对 Session、Conversation、Task Document 采用不同规则，说明“复制历史”不足以描述完整分支语义。

**非功能侧候选：**

- 写入失败后的内存与存储一致性。coding-agent 回滚当前 Entry 及 leaf；Durable 在 Storage 故障后使整个 Session 失效并关闭。两者的恢复策略不同。
- 原子性、持久性和可见性分别定义。Durable 单事务原子组装、分组 I/O、顺序发布和 deferred progress 不是同一个保证。
- 不完整写入与真正损坏分别处理。coding-agent 会跳过 malformed 行；Durable 对 torn tail 可恢复，但对已确认数据缺失报错，不能混写为统一容错策略。
- 背压和资源上限。Durable 的 256 outstanding job 上限和 Document retention 是可观察的边界；coding-agent 的进程内队列并不等于无限安全缓冲。
- 单写者所有权。文件可恢复不证明两个进程能同时写；只读 viewer 也不证明多写者合并。
- 可重开恢复需要保存执行检查点，而不仅是消息。Durable 对 prepare/request/partial 的不同处理表明，恢复动作取决于最后提交的执行阶段。

## 技术方案系统分析

### 1. 实现定位与分层

coding-agent 的主路径是 Runtime 拥有当前 AgentSession，AgentSession 协调低层 Agent 与 SessionManager，Manager 负责 Entry 事实和投影。低层 Agent 可以独立用于一次性内存运行；Manager 也有 `inMemory()`，因此“有状态 Agent”“有会话模型”和“启用持久化”是三个可分开的选择。

Durable 的主路径则是 Harness 组合 SessionImpl、TaskScheduler、Submissions 和 ConversationViews。SessionImpl 负责原子变更线、Document 缓存、发布和失败；Harness 负责把 Conversation 输入转为 Submission 和 Task。Conversation handle 不持有完整可变状态，真正状态从已提交记录和 Document 推导。

**调研推断：**这两种分层对应不同问题。coding-agent 优先服务交互式对话历史和分支编辑；Durable 优先服务可恢复执行、任务及多 Conversation 状态。把 Durable 的全部对象强加给轻量 Manager 会增加复杂度，反过来只用消息数组也无法表达 Durable 的恢复边界。

### 2. 端到端控制流

coding-agent 的 Session 相关流程如下：

1. Runtime 选择新建、打开、continue、fork 或 import，并建立当前 AgentSession 及 cwd 相关服务。
2. prompt 经扩展输入处理、模板展开、模型和认证检查；若已有 Run，则按 steer/followUp 入队或拒绝。`_startRun()` 在任何 `await` 前先标记活动状态，堵住并发启动窗口。
3. AgentSession 从 Manager 的投影准备 finalized context，低层 Agent 为一次 Run 创建消息和工具的顶层数组快照。模型响应、工具结果和其他消息以事件返回。
4. `message_end` 触发 Manager 追加，leaf 前移；失败写入回滚当前 Entry。模型、thinking、usage、compaction 和 context edit 由对应路径另行追加。
5. 低层 Run 结束后，组合层决定重试、压缩、继续排队输入或执行 settle 前边界；全部不再自动继续后才发 `agent_settled`。
6. 切换 Session 时先 abort 并等待收尾，再释放旧资源。文件继续存在，可在之后重新打开并投影。

低层快照只复制 messages/tools 顶层数组，见 [agent.ts 469–474](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/agent/src/agent.ts#L469-L474)。它不复制 Session 文件，也不是跨进程一致性协议。

Durable 的流程不同：

1. `Harness.open()` 在 Storage 上建立 Session，加载存活 Task；可写模式将 running Task 调回 pending，但不自动开始执行。
2. submit 在 Session line 上运行事务。相同 requestId 可直接返回已有记录；否则根据 idle/busy、input/write/continue 和 queue policy 追加 Entry、更新 Inbox/Live Document、创建 Submission，必要时启动 Task，全部作为一个原子批次。
3. Writer 存储已接纳批次，并按顺序更新缓存、内部观察者和宿主 outcome。外部副作用不在事务回调内执行。
4. 调度器从已提交 checkpoint 推进 generation。每次响应形成 Entry；活动 Context 由 head、edit 和工具结果配对规则重新推导。
5. Submission 的 placed/done/unanswered、Task 的 pending/running/waiting/sleeping/terminal、Conversation idle 和 Session closed 分别表示不同生命周期。
6. close 停止新准入，等待已接纳提交与 invocation 收尾；Storage 错误则失败闩锁生效，旧 Session 不再继续使用，调用方重开后从已提交状态恢复。

### 3. 状态与事实流

coding-agent 中，原始事实位于 `fileEntries` 和 JSONL，索引 `byId`、label 映射和 leaf 是加载后重建的派生状态；活动路径和模型 Context 又可再次派生。`AgentSession` 保存不属于持久事实的运行中状态，例如 preflight 计数、重试、压缩控制器、待送达输入和 idle waiters。Runtime 保存当前对象及资源，不代替历史。

Durable 中，Conversation/Entry/Task/Submission/Document 都是 Storage 记录；`LiveDoc`、`InboxDoc`、`AgentDoc` 等内建 Document 承载运行和配置状态。SessionImpl 的 line、Writer gate、Document tracker 和 waiters 是进程内协调状态，不能当作已恢复事实。测试中的 partial generation 之所以能恢复，是因为 Live 状态和 Entry/checkpoint 已按协议提交，而不是因为旧 JS 对象仍然存在。

**调研推断：**两种实现都说明“可观察”需要限定观察面。coding-agent 的 UI 事件、Manager 条目和模型请求可以依次更新；Durable 还区分内部 memory publication、Storage publication 和宿主 observeCommits。单用一个 `updated` 事件难以表达这些差别。

### 4. 生命周期、恢复与关键策略

| 策略 | coding-agent | Durable | 代价或边界 |
| --- | --- | --- | --- |
| 历史组织 | 单文件 Entry 树和 leaf | Conversation 的不可变 Entry 序列及 parent.at | 前者适合树导航；后者便于跨 Conversation 恢复，但记录类型更多 |
| 上下文缩减 | 最新 compaction + context edit | 最新 head + edit；失败/中止响应排除 | 都保留原事实；调用方不能把投影长度当成历史长度 |
| 输入并发 | 一个活动 Run；steer/followUp 或拒绝 | 持久 Submission；busy 时 steer/followUp/reject，continue busy 必拒绝 | 一个是进程内 guard，一个是可恢复准入记录 |
| 写入 | 同步逐行 append；当前 Entry 失败回滚 | 原子事务、group commit、顺序发布 | coding-agent 较简单，但崩溃和多写者保证较弱；Durable 协议和故障处理更复杂 |
| 取消与结束 | abort 等待组合层 idle；Runtime 替换前持久化中止现场 | abort Submission/Task；close 封准入并 drain | Turn/Submission/Task/Session 不能共用一个完成位 |
| 恢复 | 重新加载 Entry、迁移并投影；未见执行检查点状态机 | Task reconciliation、固定请求重发、partial 转 aborted、restart limit | Durable 能恢复执行，但依赖 Registry、模型和 Storage 在重开时仍可用 |
| 存储错误 | 当前 append 抛错并回滚内存 | 首个错误使 Session 失效，后续 SessionFailed，需重开 | Durable 避免在未知写状态下继续，但可用性依赖外部重建 |
| 多进程 | 核心 Manager 未提供安全多写者协议 | 明确单写者；readOnly viewer 不写 | 持久化不等于并发合并 |

### 5. deferred commit 这个显式例外

Durable 不能概括成“所有状态都先持久化再可见”。`Transaction.holdable()` 只允许所有写入都作用于已存在、`history="latest"`、`fork="initial"` 的 Conversation Document，且没有版本迁移时，deferred commit 才可先被内存采用。Entry、Task、Submission、新 Document、retire 或其他作用域都会强制立即存储，见 [transaction.ts 840–862](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/src/session/transaction.ts#L840-L862)。

held change 会按顺序对 Session 自己的观察者可见，但 `observeCommits()` 不把它当成已存储提交。后续读写、到期、unload 或 close 会触发落盘。崩溃测试只保留最后已存值，重开后没有 held 状态，见 [session-deferred-commits.test.ts 637–661](https://github.com/earendil-works/pi/blob/35690c6ded0c2f8bd5d53055694c794efd028dc0/packages/durable/test/session-deferred-commits.test.ts#L637-L661)。因此这里存在明确的可丢失进度窗口，调用方不能用“已看见”推导“已持久”。

### 6. 方案如何解决问题，以及引入的代价

coding-agent 用父指针和 leaf 把分支变成轻量指针移动，同时保留完整历史；用追加 Entry 表示压缩和编辑，避免重写旧消息。其代价是任何读取方都必须理解树、最新压缩和编辑规则，不能只顺序播放 JSONL。同步写使实现直接，但进程崩溃、文件锁和跨进程交错不在普通 append 回滚的保证范围内。

Durable 用单 mutation line 和原子批次保证相关记录一起成功或失败，用 requestId、Task checkpoint 和恢复 reconciliation 处理重复输入与中断。group commit 降低调用次数，却增加部分已提交前缀、发布顺序、读写 gate 和失败归因的复杂度。deferred commit 减少高频进度写入，又明确引入崩溃丢失窗口。Document 的作用域和 fork 策略保留灵活状态模型，同时要求调用方理解复制、共享和不复制的区别。

**调研推断：**可独立成立的是“原始事实与投影分离”“输入准入与执行完成分离”“存储与运行资源分离”这些边界；具体采用 Entry 树、parent.at、JSONL sidecar、256 job 上限或某类 Document 策略则是项目选择，不能仅凭该案例提升为通用要求。

## 推断与假设

- **调研推断：**低层 Agent 适合一次性或内存运行，coding-agent SessionManager 适合单对话历史，Durable Session 适合多对象持久执行。这是按持有状态和恢复语义作出的比较，不是官方对适用场景的完整分类。
- **调研推断：**coding-agent 的普通追加失败回滚不足以证明崩溃原子性。依据是同步 append、`openSync("w")` 迁移重写和缺少跨阶段提交协议；真实断电行为未运行验证。
- **调研推断：**Durable 的恢复能力依赖最后提交的执行检查点，不能由 Entry 消息单独推导。需要进一步研究具体 Task 实现，才能覆盖所有自定义任务的恢复行为。
- **未验证假设：**不同 Storage 后端在真实进程崩溃、断电和操作系统 I/O 错误下是否完全符合共同契约，本次未验证。
- **未验证假设：**coding-agent 的所有外围宿主都不会额外加锁或串行化文件写入。核心已读路径没有这种协议，但未展开所有应用和部署代码。
- **证据需求：**若要形成跨进程并发或掉电持久性的正式强保证，需要另行确认运行取证范围，并记录环境、故障注入点和原始输出。

## 失败、差异与限制

1. 本次没有运行任何第三方测试或真实模型，所以“测试覆盖”均指阅读测试源码，不是测试通过。
2. 本地稀疏克隆缺少部分 Blob，Git 按需抓取多次因网络超时、连接失败或 HTTP/2 错误退出 128。改用固定 SHA 的 GitHub Contents API 后取得正文；没有把失败路径当作不存在。
3. `AgentSession`、Durable spec、scheduler 和大型测试文件采用定向阅读，没有声称全文覆盖。未读段可能包含更多扩展、调度和存储细节，但本文没有据此扩展结论。
4. `group-commit.md` 是设计文档，不单独证明当前实现。本文相关行为以 `writer.ts`、`session.ts`、spec 和测试源码交叉支持。
5. coding-agent 与 Durable 的 JSONL 格式、Session 粒度和恢复目标不同。任何共享术语都只是对照，不表示文件兼容或 API 可互换。
6. Durable 是 Experimental，固定版本行为不能自动代表后续版本。coding-agent 的 v3 迁移也表明旧文件需要版本处理。
7. 未研究完整应用层锁、外部协调服务、导出分享、UI 和部署拓扑；因此不对这些层作有无保证的绝对判断。
8. 已读 coding-agent 测试未提供真实崩溃一致性证明；Durable 的故障注入测试源码比其普通 append 更具体，但仍未在本机执行。

## 范围变化与停止

固定版本完整树已在正文阅读前核对，直接相关候选均有采用、排除或限制说明。后续在同一来源内补读了 Durable 的 Session、Harness、Storage 和恢复测试，原因是既有 AGENT-001 README 没有覆盖这些 Session 证据；这些资料属于原计划允许的类别，没有新增来源或研究问题。

在三种 Session 语义、事实/投影分离、两条 JSONL 写入路径、两类分支模型、运行中输入、关闭与重开、失败和并发边界均已有一手证据后，继续阅读 UI、更多 Storage 后端或完整 Loop 不再增加本专题所需的抽象差异，因此停止。案例覆盖动作已完成，但运行事实、真实故障行为和未展开产品层仍是明确限制，不是已完成验证。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，具体证据和实现链见上文的[对研究问题的回答](#对研究问题的回答)与[技术方案系统分析](#技术方案系统分析)：

1. 不把 Session 简化为消息数组；先确定它是内存 Agent 状态、单对话事实，还是包含 Task/Submission/Document 的持久执行边界。
2. 把原始事实、活动历史、模型投影和运行中瞬态分开，并为投影保留来源关联。
3. 分开新建、追加、Run 内继续、选择旧会话、崩溃恢复、同文件分支、跨文件 fork 和关闭。
4. 分开输入准入、Run 结束、组合层 settled、Task 完成、Submission 完成和 Session close。
5. 明确首次写入、追加失败回滚、原子提交、顺序可见、deferred 丢失窗口和重开后的句柄失效。
6. 明确单活动 Run、busy 输入策略、requestId 去重作用域、背压和单写者边界，不能由“已持久化”推导“支持多写者”。
7. 分支需要说明非消息状态的继承规则；压缩、reset 和 context edit 不应被误写成删除原始事实。
8. 恢复设计需要区分最后提交发生在输入准入、prepare、request、partial response、tool result 或 Task checkpoint 的哪个阶段。
9. 损坏处理需要区分可截断尾部、可跳过记录和已确认数据缺失，并公开是否修改原文件。
10. 上述均为来源支持的候选机制。正式需求还需在专题综合中逐项写明适用对象、触发条件、处理行为、可观察结果和边界，并标出来源事实、本质推导或项目约束；本案例不替本项目作最终设计。
