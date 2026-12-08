# DeepSeek Harness：Agent Session 案例研究

## 基本信息

- 项目名称：DeepSeek Harness
- 仓库地址：https://github.com/deepseek-ai/deepseek-harness
- 许可证：MIT（固定版本 `LICENSE`）
- commit SHA：`841f76d3c51966375ebed9b25512ebce4ac02079`
- 调研日期：2026-12-06
- 关联 Topic 与研究计划：[AGENT-002：Agent Session 需求调研](../../../topics/AGENT-002-SESSION-REQUIREMENTS/00-research-plan.md)
- source_id：`deepseek-harness`
- 状态：已完成（只表示本案例的取证状态，不代替 Topic 权威状态）

## 研究问题与范围

本案例回答计划中的三个问题：Session 的概念边界与领域模型；创建、追加、继续、恢复、分支、结束、持久化及直接相关并发；这些行为能支持哪些功能和非功能需求候选。重点核对事实由谁持有、何时写入、怎样投影为模型历史，以及崩溃或并发访问时的可观察结果。

范围包括 `Session`、`SessionStore`、持久化服务与句柄、JSONL 主后端、检查点策略，以及 Agent、AgentLoop、Context 和 Runtime 交界所需的所有权与失效语义。Loop 只读事实写入和恢复组合，Tools 只读工具调用结果未知的恢复边界，不展开执行框架、工具实现、模型提供方或产品界面。

覆盖方式是固定版本路径核对。先核对固定 commit 的根目录和相关子树，再选读直接相关资料。既有 [Agent Loop 案例](agent-loop.md)只用于定位入口；本文中的 Session 结论均重新关联固定版本源码、测试静态断言或官方文档。

## 来源与永久链接

以下链接均固定到 `841f76d3c51966375ebed9b25512ebce4ac02079`。为便于正文引用，链接按资料分组列在“实际阅读记录”中；目录核对使用同一 commit 的 [仓库根树][tree]。

本地第三方源码的 `HEAD` 已核对为该 SHA，工作区无改动。本地是部分克隆，缺失的正文通过 GitHub 官方 Contents API 按同一 SHA 补读，不把本地缺失误判为固定版本不存在。没有使用搜索摘要代替正文。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对。
- 固定版本目录或树清单：已核对根目录、`packages/`、`packages/core/`、`packages/core/session/` 及其 `src/`、`tests/`、`packages/core/agent/`、`packages/core/agent-loop/`、`packages/session/`、`packages/session-query/`、`packages/storage/`、`packages/sdk/`、`packages/api/`、`docs/`、`docs/subsystems/`、`docs/user/`、`docs/persistence-changes/`，以及持久化抽象、JSONL、SQLite、checkpoint、format、projection 等相关子目录。
- 核心 Session 源码树核对到 `fork-error.ts`、`fork.ts`、`index.ts`、`known-event-types.ts`、`preparation.ts`、`repair.ts`、`request-header.ts`、`seq-ranges.ts`、`surface.ts`、`tool-history.ts`、`types.ts`、`validation.ts`。
- 目录不可用时的发现方法与覆盖限制：目录树可用；部分 blob 未在本地落盘，改用固定 SHA 的官方 API。没有声称读完全部仓库文件。

直接相关候选的采用或排除如下。采用不等于逐行读完文件，精确范围见下一节。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| 固定版本根树及 Session 直接相关子树 | 1、2、3 | 采用 | 用于确定模块分层和候选全集，见[实际阅读记录](#实际阅读记录) |
| `packages/core/session/src/` 的 `index.ts`、`types.ts`、`validation.ts`、`surface.ts`、`repair.ts`、`fork.ts`、`preparation.ts` | 1、2、3 | 采用 | 直接定义事实模型、投影、追加、恢复修复和分支；见[核心 Session 阅读](#实际阅读记录) |
| `packages/core/session/tests/append.spec.ts`、`fork.spec.ts` | 2、3 | 采用 | 静态核对批量准入、通知、重入、开放尾部和分支边界；未执行 |
| Agent、AgentLoop 及其 resume 测试 | 1、2、3 | 采用 | 只采用创建、恢复、事实写入、模型历史和销毁交界；不展开完整 Loop |
| `session-persistence` 的契约、错误、共享测试和 live-write 测试 | 2、3 | 采用 | 直接回答可见性、单写者、连续性、flush、close 和失败保留 |
| JSONL 的 `index.ts`、`storage.ts`、`lease.ts` 及关键测试 | 2、3 | 采用 | 主后端提供物理日志、写后缓冲、内核锁、撕裂尾部和格式拒绝证据 |
| `session-checkpoint-policy` | 2、3 | 采用 | 直接界定模型和工具副作用之前的持久化检查点 |
| Session、Persistence、Agent Lifecycle、Format Status 官方文档 | 1、2、3 | 采用 | 用于公共语义和版本说明；与源码冲突处单独登记 |
| `fork-delivery.spec.ts` | 2 | 采用 | 只采用普通、嵌套和子代理分支元数据跨恢复断言；交付标记协议不作为 Session 核心机制 |
| SQLite 后端完整实现与物理 schema | 2、3 | 排除 | 属于同一 `SessionPersistence` 契约的替代后端；官方 Persistence 文档已用于确认其存在，本文不声称覆盖其物理事务细节 |
| `session-query`、projection cache、turn outline、message quotes | 1、3 | 排除 | 属于派生查询或读模型优化；本文只保留 `stat/list` 修订号可支持派生缓存的契约边界 |
| 标题、遥测、上传、working-directory 等 Session 相邻包 | 1、2 | 排除 | 产品元数据或外围能力，不改变核心事实日志和恢复语义 |
| `docs/user/session-control.zh.md` | 1、2 | 排除 | 已读并判断为 Web 跨 Session 发送工具，属于产品控制，不作为核心 Session 证据 |
| 完整 SDK、API、CLI、Web、Runtime 与 Tools | 1、2、3 | 排除 | 超出计划非目标；只保留 Session 所需的外部事件和所有权交界 |
| `docs/persistence-changes/` 全量历史方案及 format 转换器全实现 | 2、3 | 排除 | 不展开历史设计过程；当前格式、迁移拒绝和源文件不变已有当前源码与测试证据 |

本次没有新增来源、资料类别或研究问题。持久化与 JSONL 路径虽超出结构化登记中的初始 `core/` 路径提示，但属于同一固定来源内、计划明确允许的 Session 持久化直接相关资料，因此登记覆盖后补读。

## 术语与阅读约定

- **Session**：一个由 `SessionId` 标识、具有独立头部和仅追加事件日志的会话实例。它保存“已经发生了什么”，不是一次模型请求，也不等同于正在运行的 Agent。
- **SessionEvent（会话事件）**：带 `type`、`seq`、`time`、`data` 的事实记录；可选 `surfaceOp`、`sourceEventSeqs` 和 `ignorable` 描述投影或兼容语义。`seq` 从 0 连续增长。
- **SessionHeader（会话头）**：事件体之外的元数据，包括 `version`、`id`、`createdAt`、`cwd`、`parentSession`、`isSeeded`、`origin`、`delegationDepth`、`agentPreset` 等。
- **SessionStore**：当前进程内活跃 Session 的注册表和生命周期协调者。它负责创建、准备、进入、宣告、查找、flush 和 fork，不是全局持久化数据库。
- **surface（消息表面）**：按事件顺序回放 `SurfaceOp` 得到的当前模型相关消息节点序列。它是事件日志的投影，不是另一份可独立修改的事实来源。
- **模型消息历史**：`deriveMessages()` 从 surface 派生、供下一次模型请求使用的消息数组。Turn、Step、请求元数据和失败 attempt 不会仅因存在于日志就进入该数组。
- **SurfaceOp**：surface 操作。`append` 追加消息；`replace` 用闭区间替换当前 surface 节点。替换改变后续模型可见历史，但不删除原始事件。
- **SessionPersistence / SessionHandle**：持久化服务与单会话访问句柄。服务负责 `create/open/stat/list/flush`；句柄负责 `read/append/flush/close`，并携带读或写访问权。
- **write-behind（写后缓冲）**：核心 Session 已提交的事件先进入后端句柄缓冲，稍后批量落盘。内存追加成功不等于已具备跨崩溃持久性。
- **inheritedEventCount**：子 Session 从父历史继承的精确事件前缀长度，与头部配套保存，不作为普通回放事件。
- **Turn / Step**：会话内的工作与迭代边界。Turn 可以完成、失败、取消、中断或因 fork 关闭；这些边界不自动成为 Session 的终态。

## 实际阅读记录

下表的“全文件”只覆盖所列文件；多个局部范围表示定向选读。测试内容均为源码事实和测试预期，不代表本次已运行。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [固定版本根树][tree] | 根树及“资料发现与覆盖记录”列出的子树 | 源码事实 | 固定版本、模块位置、候选发现 |
| [Session `index.ts`][session-index] | 1–94、172–185、269–432、499–809、812–1218；重点为 `Session`、`SessionStore` | 源码事实 | 事件日志、seed/restore、追加与通知、创建事务、flush、fork |
| [Session `types.ts`][session-types] | 全文件；重点 90–185、221–340、482–570 | 源码事实 | 格式 v4、Header、创建选项、Turn 原因、事件词汇、SurfaceOp |
| [Session `validation.ts`][session-validation] | 1–571，全文件 | 源码事实 | Header、事件信封、连续 seq、surface 回放、继承切点和恢复校验 |
| [Session `surface.ts`][session-surface] | 100–199、300–399、540–729 | 源码事实 | 消息派生、replacement 来源约束、隔离 fold、SurfaceManager |
| [Session `repair.ts`][session-repair] | 1–212，全文件 | 源码事实 | 开放 Turn/Step 扫描、工具结果未知、中断 closers |
| [Session `fork.ts`][session-fork] | 全文件，`buildForkSeed()` | 源码事实 | 精确前缀、继承标记、fork 关闭后缀 |
| [Session `preparation.ts`][session-preparation] | 全文件，`SessionPreparation` | 源码事实 | 未发布实例持有与幂等清理 |
| [Session `append.spec.ts`][append-spec] | 1–214，全文件 | 源码事实 | 批量全量校验、整组提交、非 JSON 拒绝、重入和创建否决 |
| [Session `fork.spec.ts`][fork-spec] | 1–473，全文件 | 源码事实 | 空前缀、历史切点、开放尾部、工具恢复、replacement 和 stale 实例 |
| [Agent `index.ts`][agent-index] | 1–240、380–640 | 源码事实 | Agent/Session 注册分离、创建与恢复发布、冲突边界 |
| [Agent `runtime-types.ts`][agent-runtime] | 130–310 | 源码事实 | Agent 的 `idle/running`、SessionStartSource、输入和 `whenIdle()` 交界 |
| [AgentLoop `index.ts`][loop-index] | 460–846；重点 534、625–628、693–846 | 源码事实 | 写句柄关闭、Session 进入/宣告、持久创建、恢复组合 |
| [AgentLoop `agent.ts`][loop-agent] | 300–420、470–585、636–724 | 源码事实 | 事实追加、请求准备、消息历史投影与 Loop 交界 |
| [AgentLoop `resume.spec.ts`][resume-spec] | 1–220、500–610、628–704、805–826、1064–1102、1206–1264 | 源码事实 | 恢复修复持久化、活跃写者拒绝、连续序号、Turn 编号、分支元数据 |
| [Persistence `index.ts`][persistence-index] | 1–236，全文件 | 源码事实 | 服务契约、parentSource、可见性、freshness、stat/list |
| [Persistence `handle.ts`][persistence-handle] | 1–117，全文件 | 源码事实 | read/append/flush/close、单写者、读取前缀和持久性边界 |
| [Persistence `errors.ts`][persistence-errors] 与 [`storage-contract.ts`][storage-contract] | 两文件全读 | 源码事实 | 错误词汇、版本拒绝、未知事件 fail-closed、追加快照 |
| [Persistence `contract.ts`][persistence-contract] | 全文件；重点 142–579 | 源码事实 | 单写者、延迟实体化、空 Session flush、连续性、未知词汇和撕裂尾部 |
| [Persistence `live-write-contract.ts`][live-write-contract] | 1–312，全文件 | 源码事实 | 实时路由、失败保留、flush 重试、dispose/close drain |
| [JSONL `index.ts`][jsonl-index] | 1–126、200–227、319–589、761–985、994–1160；其余仅目录级定位 | 源码事实 | 延迟实体化、create/open、物理前缀读取、append、迁移发布和锁获取 |
| [JSONL `storage.ts`][jsonl-storage] | 1–584，全文件 | 源码事实 | 每句柄串行链、200 ms 写缓冲、失败保留、close drain、事件路由 |
| [JSONL `lease.ts`][jsonl-lease] | 1–135，全文件 | 源码事实 | POSIX flock、Windows 内核信号量、崩溃释放、无租约超时 |
| [`lease.two-process.e2e.ts`][lease-test] | 1–70，全文件 | 源码事实 | 活进程互斥、并发读取、SIGKILL 后接管；未执行 |
| [`migration-refusal.spec.ts`][migration-refusal] | 1–528，全文件 | 源码事实 | 迁移失败不发布后继、不改源文件、不向旧版本回退 |
| [`fork-delivery.spec.ts`][fork-delivery] | 全文件；仅采用 38–65 的恢复断言 | 源码事实 | 分支历史、继承切点和 parentSession 跨读写恢复 |
| [Checkpoint Policy][checkpoint-policy] | 1–83，全文件 | 源码事实 | 模型、顶层工具和下一 pre-step 前的 fail-closed flush |
| [Session README][session-readme] | 全文件 | 文档事实 | Session 公共语义、追加、fork、flush 和限制 |
| [Session 子系统文档][session-doc] | 1–899 附近的机制正文；未展开后续生成 API 全量 | 文档事实 | Session 架构和事件说明；开放 Turn fork 描述与源码冲突 |
| [Persistence 子系统文档][persistence-doc] | 1–472，全文件 | 文档事实 | 句柄、write-behind、flush、恢复、格式和后端概览 |
| [Agent Lifecycle 文档][agent-lifecycle] | 全文件 | 文档事实 | Agent、Session 与外部生命周期事件交界 |
| [Session Format Status][format-status] | 全文件 | 文档事实 | finalized/released v4 与文档证据标签 |

## 运行验证

本次未运行第三方构建、脚本、安装、测试或网络服务，也未访问真实模型。原因是研究计划不默认授权第三方运行取证，本案例只需要固定版本源码、测试静态断言和官方文档。

因此，本文不把任何测试名称或断言写成“测试已通过”。跨进程锁、撕裂尾部、迁移拒绝和恢复流程均是实现及测试预期，不是本次运行事实。

## 对研究问题的回答

### 问题 1：Session 的概念、边界、领域模型和技术特征

DeepSeek Harness 把 Session 实现为事件溯源日志，而不是可变消息数组。私有事件数组是追加后的事实来源；`snapshotEvents()` 暴露快照，surface 与模型消息历史由它派生。[`Session` 构造与恢复][session-index]和[消息派生][session-surface]共同支持这一分层。

Session 与 Agent 共用 `SessionId`，但所有权不同。`SessionStore` 管理活跃 Session；AgentRegistry 管理 Agent 条目；AgentLoop 负责把输入转成事件并驱动模型和工具。Agent 公共运行状态只有 `idle/running`，不能替代 Session 的历史或持久化状态。[Agent 注册表][agent-index]与[运行类型][agent-runtime]表明二者可组合，却不是同一对象。

一次 Turn 可以包含多个 Step 和多次模型请求。核心事件词汇包括 `turn/start`、`turn/end`、`step/start`、`step/end`，`system/message`、`developer/message`、`user/message`、`assistant/message`、`assistant/attempt`，以及 `tool/call`、`tool/result`、`request/header`、`request/context`、`session/end-seed`。它们写入同一 Session 日志，但承担不同的事实或投影作用。Turn/Step 是日志中的结构边界，不是独立 Session。持续会话与一次性运行因此可以共用事实模型，差别在生命周期和使用方式，而不是必须换一套历史结构。这是该实现的选择，不自动成为其他项目的通用需求。

该模型还区分三类信息：

1. 原始事实：不可原地改写的 `SessionEvent[]`，包括无模型可见消息的 `assistant/attempt`。
2. 当前消息表面：通过 append/replace 回放形成，可被压缩或插件投影改变。
3. 模型线消息：只从当前 surface 消息事件派生，空内容和结构事件不进入。

这三层使“审计发生过什么”与“下一次向模型发送什么”可以不同，同时保留派生来源。[`sourceEventSeqs` 校验][session-surface]要求 replacement 覆盖全部被遮蔽节点，避免只改表面却留下不一致的来源关系。

### 问题 2：事实和生命周期机制

**创建。** `SessionStore.create()` 是普通活跃实例入口；`Session.create()` 可创建脱离 Store 的实例，`Session.fromRestore()` 接管恢复值。脱离实例没有 Store 的 `session/event` 广播，因此也不会仅凭追加自动进入实时持久化路由。组合创建使用 `prepare()`、`enter()`、`announce()`：先取得未发布实例，再进入注册表，最后对外宣告；失败路径由 Preparation 清理。`session/created` 是同步创建宣告，同步抛错可以否决并回滚；异步拒绝发生得太晚，只能记录日志。[创建与发布实现][session-index]和[实时写入契约][live-write-contract]明确区分“内存中创建”和“有活跃写句柄”。

**追加。** `Session.append()` 同步完成内存准入。输入先做无损 JSON 快照、校验和冻结，批量事件先全部验证，再一次性提交到日志与 surface，之后逐条通知。`seq` 必须从当前末尾连续增长。observer 失败不回滚已提交追加；发布期间重入 append 被拒绝。Store 宣告前或移除后的写入也受限制。[追加实现][session-index]及[追加测试][append-spec]支持这些边界。

**继续。** 同一活跃 Session 上继续工作，是在已有日志末尾追加新输入和后续事件，再由 Agent 使用当前派生历史发起工作。跨后端句柄继续则要求写打开成功，新事件从持久日志的 next-seq 接续；重复或跳跃序号整批拒绝。[共享契约测试][persistence-contract]覆盖了重新打开后的连续追加。

**恢复。** 主路径先以 `write` 打开，取得单写者所有权并读取有效连续日志；随后由 AgentLoop 计算中断修复，追加缺失工具结果、`step/end` 和 `turn/end { kind: 'interrupted' }`，再构造当前 Session，把构造器新增的 `session/end-seed` 等未存后缀写回，最后进入并宣告 Session、恢复相关运行时状态并发布 Agent。[恢复组合][loop-index]与[修复器][session-repair]表明：持久化层负责物理有效前缀，不负责决定怎样关闭一个语义上未完成的 Turn。

**分支。** `SessionStore.fork()` 从当前活跃源复制到指定 boundary 的精确前缀，默认当前末尾；随后添加继承标记，并给开放尾部补工具错误、Step 结束和 `turn/end { kind: 'forked' }`。子 Session 获得新 id、`isSeeded: true` 和精确 `inheritedEventCount`，继承 `cwd`；普通 fork 不写 `parentSession`。[分支构造][session-fork]和[分支测试][fork-spec]还支持在 replacement 前后切分，并拒绝无效边界或 stale 源实例。

**结束与清理。** 该实现没有统一的 Session 终态。Turn 有完成、失败、取消等原因，Agent 有空闲或运行状态，dispose 则取消并等待静止、释放 scope、关闭或 drain 写句柄并把 Session 移出注册表。`session/disposed` 与已经开始创建宣告的 Store 生命周期配对，是清理通知，不是新的事实终态。移除后禁止写入，但核心事实日志不会仅因 dispose 被删除。`turn/end`、`whenIdle()`、Session 移除和物理持久化完成是四个不同观察点。

**持久化。** `SessionPersistence` 将 Header 与事件体分开，提供 `create/open/stat/list/flush`；每个 Session 通过句柄读写。通用 `append` 只承诺接受、排序和同后端实例可见，只有成功的 `flush` 明确承诺跨崩溃持久性和其他进程可见。空 Session 在 `create` 后可以先只在本进程可观察；显式 flush 会把空日志实体化，未实体化且崩溃前从未 flush 的 Session 对其他进程等同于不存在。[句柄契约][persistence-handle]是这一区分的直接证据。

**并发。** 同一 Session 有单写者所有权，读句柄可与写句柄并存。写句柄上的修改串行化；写入成功后开始的读取至少看到该前缀，与写入并发的读取只保证有效连续前缀。JSONL 另用内核锁跨进程互斥，锁随进程死亡释放，但不给活锁设置超时。[句柄 freshness][persistence-handle]和[锁实现][jsonl-lease]共同限定了并发保证。

### 问题 3：可提取的功能与非功能需求候选

以下是该实现为专题综合提供的证据，不是本项目已确认的正式需求。

功能候选包括：稳定会话标识；独立保存不可变头部与连续事实日志；追加用户、模型、工具和结构事件；从事实派生当前模型历史；支持活跃会话继续和跨进程恢复；支持精确历史前缀分支；显式区分读、写和清理；提供按会话及全局 flush；在恢复时区分“工具未开始”与“工具结果未知”；对格式迁移、未知词汇和物理损坏给出可区分错误。

非功能候选包括：

- **事实完整性**：追加不得原地改写已提交事件，序号不得重复或断裂；无效批次不能留下半批内存事实。
- **持久性可观察**：调用方必须能区分内存提交、后端接受和 flush 完成；后台写失败不能静默丢弃缓冲区。
- **恢复安全性**：只从有效连续前缀恢复；语义修复作为新事实追加，不伪装成崩溃前已发生的事件。
- **副作用保护**：模型调用和顶层工具体执行前的检查点失败时，不继续触发相应副作用。
- **历史投影一致性**：替换只影响后续模型视图，原始事实仍可审计；派生来源必须可验证。
- **写者隔离**：同会话写入需要明确所有权；读取不能因另一个进程持有写锁而被一概禁止。
- **兼容与失败分类**：未知必需事件、未来版本、损坏和写所有权冲突应可区分；可忽略扩展可以保留并跳过。
- **资源释放**：close/dispose 要处理在途写入、释放写所有权，并暴露无法完成的最终 drain。

这些候选解决的具体失效包括：崩溃后重复追加同一序号、把未完成工具调用当成已成功、用压缩后的摘要覆盖审计事实、把后台写失败隐藏到进程结束、两个进程交叉写坏日志，以及遇到新格式时悄悄退回较旧副本。它们是否成为本项目需求，需要与其他来源和本质推导一起综合。

## 技术方案系统分析

### 1. 实现定位与分层

实际结构可分为五层：

1. `Session` 持有事件日志、头部和 surface，同步决定事实能否进入内存。
2. `SessionStore` 管理活跃实例和创建、宣告、flush、fork 等组合生命周期。
3. `SessionPersistence` / `SessionHandle` 定义存储无关的访问、可见性、freshness 和持久性契约。
4. JSONL 后端提供具体文件、写后缓冲、物理修复和跨进程锁；SQLite 是同一契约的另一后端，本文未展开。
5. AgentLoop 与 checkpoint policy 把事实写入、恢复和副作用前持久化接到运行路径。

**调研推断：** 这种分层的关键不是多了一层 Service，而是把“事实已发生”“运行对象已发布”“其他进程可观察”“崩溃后仍存在”拆成不同承诺。若只保留一个 `save()` 方法，这些差异很容易被调用方合并理解。

### 2. 端到端控制流与事实流

以持久化 Agent 的创建或恢复为例，主链路如下：

1. 调用方给出 Session id、创建元数据或恢复目标。
2. AgentLoop 创建或取得持久化写句柄；恢复时写打开先取得所有权。
3. 新 Session 先处于未发布准备态；恢复 Session 从有效连续前缀构造。
4. 恢复路径计算中断 closers，并将修复和构造器产生的新后缀追加到同一写句柄。
5. Session 进入 Store 并宣告；之后 Agent 才按精确条目发布，避免外部看到半初始化组合。
6. 输入、Turn/Step 边界、assistant 响应和工具事实同步追加到 Session。surface 同步更新，下一次请求从当前 surface 派生消息。
7. JSONL 后端监听已提交 `session/event`，按 Session id 路由到活跃写句柄，进入最长 200 ms 的写缓冲窗口。
8. 模型适配器调用前、顶层工具体前和下一 pre-step 前，checkpoint policy 调用 flush；失败则阻止对应下游动作。
9. dispose 时先让运行静止，再清理运行时对象；写句柄 close 排空缓冲并释放锁。最终 drain 失败可被记录，但不等于事实已经成功落盘。

恢复时还需处理两类工具边界。没有持久 `tool/call` 的调用属于 `TOOL_NOT_STARTED`；已有 `tool/call` 而没有持久结果的调用属于 `TOOL_OUTCOME_UNKNOWN`。后者只能补出中断或未知结果，不能据此认定原工具没有副作用并盲目重试。[修复器][session-repair]与[恢复测试][resume-spec]直接覆盖这一区分。

### 3. 状态、投影与不变量

事件信封以 `seq` 形成全序，Header 不进入事件序列。每个追加批次必须接续当前末尾；恢复、fork 和替换都仍受连续日志约束。Header 中的 `isSeeded` 必须与存储旁的 `inheritedEventCount` 配套，后者指向继承前缀的精确长度。[持久化元数据契约][persistence-index]明确该数字不是 replayable event。

surface 回放只接受消息事件的 surface 元数据。replacement 的来源必须早于当前事件、非空、不重复，并覆盖全部被遮蔽节点。批量追加可先在隔离 fold 上验证，再采用结果，从而避免批次后半段非法时污染前半段。[SurfaceManager][session-surface]是这一事务式内存准入的实现。

assistant 失败、重试或取消若没有模型可见消息，就记录 `assistant/attempt`，不伪造 assistant 消息。这使原始事实保留尝试，而模型历史只包含实际可见响应。**调研推断：** 该区分有助于同时满足审计和后续模型输入正确性，但也要求查询方明确自己读取的是哪一层。

### 4. 持久化、并发与失败策略

JSONL 写句柄用每句柄 Promise 链串行 append、flush 和 drain。实时事件在 `enqueueLive()` 中先 structured clone，再由单 flight drain 切出批次；失败时把原批次放回新到事件之前，暂停自动定时器。之后的 `session/flush` 重试同一顺序并向调用方抛错。[`JsonlSessionHandle`][jsonl-storage]因此没有把后台失败转成无序重试或静默丢失。

通用契约允许 append 缓冲，但 JSONL 的直接 `handle.append()` 在物理写入完成后才推进 cursor；Store 热路径并不等待它，而是走实时缓冲。对调用方而言，统一安全边界仍是 flush，不应根据某个后端的较强实现省略检查点。

写所有权分两层：进程内 tracker 拒绝第二个写者；JSONL 对已实体化或即将实体化的日志使用 POSIX `flock` 或 Windows 内核信号量。崩溃会由内核释放锁，活但卡住的进程则一直持有，避免超时抢锁后旧写者恢复并撕裂日志。POSIX 锁绑定 inode，实现还复核锁路径与已锁 inode；外部删除活 Session 的锁文件会破坏这一排除保证，源码明确说 Harness 自身不会这样做。

`SessionOwnershipLostError` 已在公共错误词汇中声明，但随附的进程内后端并未展示主动抛出该错误的运行路径，不能写成所有后端都已有租约丢失检测。JSONL 的跨进程锁有[双进程测试][lease-test]作为静态预期，本次未运行。

### 5. 物理恢复、格式与分支持久化

读取只返回有效连续前缀。普通 JSONL 的不完整尾行被忽略；写打开后的第一次新追加先持久截断撕裂尾部，再继续写入。Zstandard 编码还会从损坏的最后 frame 中抢救完整 JSONL 记录，先截断再把这些记录重写，最后写新批次。[`persistContiguous()`][jsonl-storage]展示了状态只在对应步骤成功后推进，失败可在下次修改重试。

当前 `SESSION_FORMAT_VERSION = 4`。未知且未标 `ignorable: true` 的事件会拒绝恢复；可忽略未知事件保留但不解释。未来版本要求升级 Harness，不支持的格式和物理损坏使用不同错误。历史迁移在构造当前 Session 前完成；[迁移拒绝测试][migration-refusal]要求失败时不修改源文件、不发布后继，也不在选定较新产物损坏后回退到较旧副本。

普通 `SessionStore.fork()` 只处理当前活跃源。持久化 Agent 创建还可传 `parentSource`：复制型后端写完整子历史，共享型后端只写子后缀，但要求父前缀至少持久化到指定长度。这样把“内存 fork”与“持久父前缀是否足够”分开。[`SessionPersistenceCreateOptions`][persistence-index]给出共享或复制两种合法实现，不应把 JSONL 的复制方式当成唯一模型。

### 6. 方案怎样解决问题，以及代价

这套组合通过单写者和连续 seq 防止交叉追加，通过原始日志与 surface 分离避免压缩破坏审计事实，通过恢复 closers 让中断成为新事实，通过显式 flush 让持久性可等待，通过副作用前检查点缩小“外部动作已发生但会话没有记录”的窗口。

代价也很具体：

- 调用方必须理解内存提交、事件通知、后端 append、flush 和 close 的不同语义。
- 原始日志不会因 surface replacement 缩短，长期会话仍需独立考虑存储增长；本次未核对配额或回收机制。
- 写后缓冲提高热路径响应性，却把后台错误保留、重试和最终 drain 变成必须维护的状态机。
- 单写者内核锁避免双写，但活锁不超时意味着故障接管需要外部进程管理；读一致性也只在契约限定的前缀和调用顺序内成立。
- 恢复修复依赖 AgentLoop 理解事件语义，持久化层不能独立把所有有效日志变成可继续运行的 Agent。
- Header、继承切点、surface 来源和格式迁移增加不变量数量，需要各后端共享校验和契约测试。

## 推断与假设

- **调研推断：** 原始事件、surface 和模型消息三层可分别支撑审计、历史编辑和模型请求，但其他项目可能用不可变快照、数据库投影或只保存当前上下文达到相近目标，不能据此认定事件溯源是必需方案。
- **调研推断：** `prepare/enter/announce` 的价值在于把跨对象初始化变成可回滚的发布过程，而不是单纯增加生命周期事件。该判断来自创建和恢复的组合顺序，仍需在综合中与其他实现比较。
- **调研推断：** checkpoint policy 只能缩小崩溃窗口，不能证明任意外部工具副作用与 Session 写入具有全局原子性。工具结果未知状态仍需保留。
- **假设：** 若部署方直接删除 POSIX `session.lock` 或绕过句柄写文件，源码所述排除和恢复保证可能失效。本文没有把这类外部破坏列为 Harness 已处理场景。
- 需要进一步证据的内容：SQLite 的物理事务与共享父前缀实现、完整格式转换算法、生产负载下的延迟和资源增长，以及各测试在固定 commit 的真实运行结果。

## 失败、差异与限制

1. **未运行验证。** 所有测试结论都是静态阅读，未得到本机执行结果。
2. **文档与源码冲突。** [Session 子系统文档][session-doc]约 719–723 行称 fork API 会拒绝结束于开放 Turn 内的前缀；固定版本的 `SessionStore.fork()`、`buildForkSeed()` 和 [`fork.spec.ts` 258–419][fork-spec]明确接受开放尾部并合成 `forked` closers。本文以该固定版本的实现与测试为直接行为证据，并保留文档冲突，不将其静默改写为一致。
3. **格式状态口径。** [Format Status][format-status]记录 `latestFinalizedVersion: 4`、`latestReleasedVersion: 4` 和 `evidenceTag: dsh-v0.2.0-rc.2`。本次源码固定 commit 本身是另一个提交点，不能用该文档标签替换本文 SHA。
4. **后端覆盖有限。** JSONL 是直接阅读的主后端；SQLite 只通过公共契约与官方概览确认边界，没有物理 schema、事务或跨进程实现结论。
5. **未展开派生产品。** 查询缓存、标题、遥测、上传、消息引用、工作目录、Web 跨 Session 控制等未进入核心分析。
6. **物理编码未全读。** JSONL 的 `format.ts`、`generation.ts` 和压缩工具没有逐文件全读；本文只采用已在 `index.ts`、`storage.ts` 和测试中直接看到的尾部处理与版本发布行为。
7. **无统一 Session 终态。** 不应从 Turn 完成、Agent 空闲或 Store 移除推导“日志已归档”“可删除”或“已持久化”。
8. **错误类型不等于普遍运行行为。** 公共错误枚举声明了 `SessionOwnershipLostError`，但本次没有证据证明每个后端都会主动检测并抛出它。

## 范围变化与停止

没有新增来源、资料类别、研究问题，也没有进入计划排除的完整 Loop、Runtime 或产品研究。同一固定来源内增加了持久化抽象、JSONL 主后端及直接测试的阅读，原因是核心 Session 文档本身不能证明实际落盘、锁和恢复行为；覆盖已在上文登记。

停止原因：固定树和相关子树已核对；三个研究问题均有源码、测试静态断言或官方文档支撑；直接相关候选已有采用、排除或明确边界。继续阅读标题、查询、完整 SDK 或历史方案不会增加核心抽象、不变量和失效语义的信息。

本案例建议结构化来源结论使用 `complete`。这里的“完成”表示覆盖动作、候选处置、证据和缺口可核查，不表示所有文件已读、测试已运行或所有替代后端已展开。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，具体实现链见[技术方案系统分析](#技术方案系统分析)：

1. 用仅追加事实日志与派生模型历史分离“真实发生”与“后续请求可见”，并明确 replacement 不删除事实。
2. 将 Session、Turn、Step、模型请求和 Agent 运行状态建成不同层次，避免用单一 `status` 表示全部生命周期。
3. 把创建拆成准备、进入注册表和对外宣告，以支持跨 Session、Agent、持久化句柄的组合初始化与失败清理。
4. 区分内存追加、后端接受、flush 持久性和 close/drain；对后台写失败保留顺序并显式重试。
5. 采用单写者、连续序号和读前缀保证；跨进程实现可用内核锁，但需同时说明活锁、崩溃和外部篡改边界。
6. 恢复先读有效连续前缀，再以新事件追加语义修复；工具结果未知时不得假定无副作用。
7. 分支保存精确继承前缀和独立子身份；普通 fork、显式父子关系和存储共享前缀是不同概念。
8. 在模型与顶层工具副作用前设置可失败关闭的检查点，但不把它夸大为外部副作用与日志的分布式事务。
9. 对未知事件、格式版本、物理损坏、所有权冲突和句柄关闭使用可区分的失败；可忽略扩展应保留原事实。
10. 将 Header、事件、surface 来源和继承切点作为一组校验不变量，而不是只验证消息内容是否能反序列化。

这些机制是专题综合的候选证据。是否采用、采用哪一层以及如何形成正式需求，需与其他来源和本质推导共同决定。

[tree]: https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079
[session-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/index.ts
[session-types]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/types.ts
[session-validation]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/validation.ts
[session-surface]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/surface.ts
[session-repair]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/repair.ts
[session-fork]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/fork.ts
[session-preparation]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/src/preparation.ts
[append-spec]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/tests/append.spec.ts
[fork-spec]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/tests/fork.spec.ts
[agent-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/index.ts
[agent-runtime]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent/src/runtime-types.ts
[loop-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/index.ts
[loop-agent]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/src/agent.ts
[resume-spec]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/agent-loop/tests/resume.spec.ts
[persistence-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence/src/index.ts
[persistence-handle]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence/src/handle.ts
[persistence-errors]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence/src/errors.ts
[storage-contract]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence/src/storage-contract.ts
[persistence-contract]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence/tests/contract.ts
[live-write-contract]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence/tests/live-write-contract.ts
[jsonl-index]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence-jsonl/src/index.ts
[jsonl-storage]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence-jsonl/src/storage.ts
[jsonl-lease]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence-jsonl/src/lease.ts
[lease-test]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence-jsonl/tests/lease.two-process.e2e.ts
[migration-refusal]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence-jsonl/tests/migration-refusal.spec.ts
[fork-delivery]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-persistence-jsonl/tests/fork-delivery.spec.ts
[checkpoint-policy]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/session/session-checkpoint-policy/src/index.ts
[session-readme]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/packages/core/session/README.zh.md
[session-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/session.zh.md
[persistence-doc]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/subsystems/persistence.zh.md
[agent-lifecycle]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/agent-lifecycle.zh.md
[format-status]: https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/session-format-status.zh.md
