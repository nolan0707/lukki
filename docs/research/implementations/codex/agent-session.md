# Codex：Agent Session 案例研究

## 基本信息

- 项目名称：Codex
- 仓库地址：https://github.com/openai/codex
- 许可证：Apache-2.0（固定版本 `LICENSE`）
- commit SHA：`bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`
- 调研日期：2026-12-06 至 2026-12-07
- 关联 Topic 与研究计划：[AGENT-002：Agent Session 需求调研](../../../topics/AGENT-002-SESSION-REQUIREMENTS/00-research-plan.md)
- source_id：`codex`
- 状态：已完成固定版本路径核对和直接相关候选处置，保留明确实现缺口；不代替 Topic 权威状态

## 研究问题与范围

本案例回答计划中的三个问题：Session 的概念边界与领域模型；创建、追加、继续、恢复、分支、结束、持久化及直接相关并发；这些行为能支持哪些功能和非功能需求候选。重点核对 Codex 的 `Thread` 与 Core `Session` 是否同一概念、事实日志与模型历史怎样分离，以及进程内恢复和跨进程恢复分别重建什么。

范围包括 TypeScript SDK 的会话包装器，Core 的 `ThreadManager`、`Session`、启动与恢复组合，`history` 的上下文投影，`rollout` 的持久记录类型，以及 `thread-store` 的存储中立契约和本地创建、分支、回退实现。Loop 只读输入入队、事实记录、Turn 终态和 Session 关闭的交界，不展开模型适配器、工具实现、完整 App Server 协议或终端界面。

覆盖方式是固定版本路径核对。既有 [Codex 来源索引](README.md)中的 Agent Loop 研究记录只用于定位入口；此前因范围排除的会话存储在本次补读。本文中的结论均重新关联固定 commit 的源码或测试静态断言，不把旧案例的职责概述当成当前 API 证据。

## 来源与永久链接

以下链接均固定到 `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05`。目录核对使用同一 commit 的 [`codex-rs/` 树][tree]，文件链接集中列在文末。

本地第三方仓库的 `HEAD` 已核对为该 SHA。该仓库是部分克隆，部分未缓存 blob 在读取时会触发 Git 按需联网补取；多次补取因超时或 HTTP/2 错误失败，GitHub 与 raw.githubusercontent.com 网页正文也因访问环境的安全验证不可用而未取得。本文只使用实际读到的固定版本正文，没有用文件名、目录名、搜索摘要或旧案例补齐实现细节。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对。
- 固定版本目录或树清单：已核对仓库根树、`codex-rs/` 完整文件树，并筛查 `core/`、`core/src/session/`、`core/src/state/`、`core/src/tasks/`、`history/`、`rollout/`、`thread-store/`、`app-server/`、`sdk/typescript/` 及会话、rollout、resume、fork、revert、recovery 相关路径。
- 目录不可用时的发现方法与覆盖限制：目录树可用；部分实现正文不可取得，精确缺口列在候选表和“失败、差异与限制”中。没有声称读完全部 `codex-rs/` 文件。

直接相关候选的采用或排除如下。“采用”只表示实际阅读范围可为对应问题提供证据，不表示文件每行都已阅读。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| 固定版本根树、`codex-rs/` 完整树及 Session 直接相关子树 | 1、2、3 | 采用 | 确定模块分层和候选范围，见[实际阅读记录](#实际阅读记录) |
| `sdk/typescript/` 的 README、`Codex`、`Thread` | 1、2 | 采用 | 核对 SDK 创建、恢复包装器和持续 Turn 的公共入口 |
| `core/src/thread_manager.rs`、构建器与相关测试 | 1、2、3 | 采用 | 进程内注册、创建、warm/cold resume、fork 和重验证的直接证据 |
| `core/src/session/` 的 Session、启动、重建、daemon recovery、handlers | 1、2、3 | 采用 | 运行时状态、事实记录、恢复与关闭交界；handlers 只读关闭相关范围 |
| `core/src/state/session.rs`、`tasks/mod.rs`、`codex_thread.rs` | 1、2 | 采用 | 只采用单运行任务、输入队列和 Session/Turn 交界 |
| `history/` 的上下文、初始化与 rollout 载荷转换 | 1、2、3 | 采用 | 区分持久事实、重建历史和模型可见投影 |
| `rollout/src/lib.rs`、`policy.rs` | 1、2、3 | 采用 | 核对 `RolloutItem`、记录策略与持久化语义；底层 recorder 实现另列缺口 |
| `thread-store/` 的公共契约、活动句柄和内存实现 | 1、2、3 | 采用 | 存储中立的生命周期、revision、writer ownership、append/flush/shutdown |
| `thread-store/src/local/` 的创建、分页分支和回退 | 2、3 | 采用 | 核对 copied/referenced fork、lineage 和不可变 rollout 切换 |
| `app-server/.../resume_permit.rs` | 2、3 | 采用 | 只采用恢复入口的进程内许可与重入保护 |
| `thread-store/src/local/` 的 resume/read、SQLite 指针和 writer lock 具体实现 | 2、3 | 采用但有缺口 | 固定树已定位；部分正文因部分克隆联网补取失败而未读，不能声称其物理算法已覆盖 |
| 底层 rollout recorder、文件写入与锁实现 | 2、3 | 采用但有缺口 | 已由公共类型和调用方确认存在；正文未全部取得，不能从接口推导 fsync、原子写或崩溃恢复保证 |
| App Server 完整 Thread/Turn 请求处理与协议全集 | 1、2 | 排除 | 只保留 `ResumePermit` 交界；完整外部协议和路由超出核心 Session 范围 |
| 完整模型 Loop、Tools、MCP、审批、压缩算法 | 1、2、3 | 排除 | 计划非目标；只在事实写入、关闭或恢复直接影响 Session 时保留交界 |
| CLI、TUI、IDE、云端产品和远程连接完整实现 | 1、2 | 排除 | 产品入口与部署能力，不替代核心会话语义 |
| 其他存储后端、遥测、标题、内存产品和查询优化 | 2、3 | 排除 | 外围或替代实现；本文不声称覆盖其物理保证 |

本次没有新增来源、资料类别或研究问题。会话存储、分支、回退和恢复属于计划内同一固定来源的直接相关资料，虽不在旧 Loop 案例的阅读范围内，本次按补充覆盖登记后阅读。

## 术语与阅读约定

- **Thread**：跨多个连续 Turn 的逻辑会话身份。TypeScript SDK 的 `Thread` 是调用方持有的包装器；Core 的 `ThreadManager` 以同一 thread id 管理活跃 Core `Session`。
- **Core `Session`**：一次加载的运行时会话对象，持有上下文、活动 Turn、输入队列和服务集合。它不等同于 SDK 包装器，也不等同于磁盘上的全部历史。
- **Turn**：Thread 内一次工作边界。一个 Thread 可连续执行多个 Turn；Turn 完成、失败或中断不自动结束 Thread。
- **ContextManager**：维护模型可见历史及其投影的 Core 组件。它可以包含从 rollout 重建的内容，但不是原始持久事件流本身。
- **InitialHistory**：启动时交给 Core 的初始历史形态，包括 `New`、`Cleared`、`Resumed`、`Forked`。这些值描述初始化来源，不是对外统一的 Session 状态机。
- **RolloutItem / RolloutLine**：可持久化的会话事实项及其 JSONL 行封装。具体项与会话元数据、模型响应项、压缩和 Turn 上下文等有关；不能把所有项都直接当作下一条模型消息。
- **ThreadStore**：存储中立的会话存储契约，覆盖创建、读取、恢复、分支、回退和活动写句柄等能力。
- **LiveThread**：活动 Thread 的持久化句柄，提供 `append`、`persist`、`flush`、`shutdown` 等不同操作。`LiveThreadInitGuard` 负责启动失败或取消时的 writer ownership 清理。
- **PersistContext**：一次持久化操作的上下文，包括 `ThreadPreparation`、`Standard`、`SubagentSpawn`、`TurnStart`、`SteeredUserInput` 等。它说明写入原因，不是统一事务边界。
- **best-effort 持久化**：尽力写入。失败会留下错误信号，但普通调用路径可以继续，不代表写入已经成功，也不自动回滚内存状态或事件投递。
- **CAS**：比较并交换（compare-and-swap）。只有当前值仍等于调用方预期时才更新，用于检测并发修改。
- **warm resume / cold resume**：本文用于区分进程内复用已注册 `Session` 与重新加载历史构造新 `Session`，对应实现路径，不另造公共协议状态。
- **copied / referenced fork**：复制历史的分支与引用源历史的分支。引用型分支依赖 lineage 和源位置，不应简化为一份普通消息数组拷贝。
- **writer ownership**：活动写者所有权。它限制谁能持久写入，与 Session 内“最多一个 running task”是两层不同并发约束。

## 实际阅读记录

下表的“全文件”只覆盖所列文件。测试内容均为源码事实和测试预期，不代表本次已运行。固定 SHA 永久链接见表内和文末。

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| [固定版本 `codex-rs/` 树][tree] | 完整文件树及直接相关子树筛查 | 源码事实 | 固定版本、模块位置、候选发现 |
| [TypeScript SDK README][sdk-readme] | 全文件 | 文档事实 | 公开创建、恢复、连续 Turn 和流式运行入口 |
| [SDK `codex.ts`][sdk-codex] | 全文件；重点 `startThread`、`resumeThread` | 源码事实 | SDK 包装器创建与按 id 恢复 |
| [SDK `thread.ts`][sdk-thread] | 全文件；重点 `Thread`、`run`、`runStreamed` | 源码事实 | Thread 标识、Turn 调用和事件交界 |
| [`thread_manager.rs`][thread-manager] | 全文件；重点创建、resume、fork、registry | 源码事实 | warm/cold resume、同 id 对象关系、恢复重验证 |
| [`thread_manager_tests.rs`][thread-manager-tests] | 全文件 | 源码事实 | 活跃实例复用、冷恢复、写入竞争和分支预期；未执行 |
| [`thread_rollout_truncation.rs`][rollout-truncation] | 全文件 | 源码事实 | 历史截断与模型上下文交界；未执行 |
| [`thread_store_builder.rs`][store-builder] | 全文件 | 源码事实 | Core 对存储实现的组合边界 |
| [Session `session.rs`][session] | 全文件；重点 `record_conversation_items`、`persist_rollout_items`、事件持久化 | 源码事实 | 内存历史、best-effort 写入、observer 通知顺序 |
| [Session `startup.rs`][startup] | 全文件 | 源码事实 | 新会话、恢复和分支的启动组合 |
| [`rollout_reconstruction.rs`][reconstruction] | 全文件 | 源码事实 | rollout 到初始历史和运行时对象的重建 |
| [`daemon_recovery.rs`][daemon-recovery] | 全文件 | 源码事实 | daemon 重启后可恢复与不可恢复的本地 Turn 设置 |
| [Session `handlers.rs`][handlers] | 481–642、1150–1162 的关闭路径；其余未展开 | 源码事实 | 停止准入、中断任务、延迟输入落盘、资源清理和 `LiveThread::shutdown` |
| [Session `mod.rs`][session-mod] | 全文件或 Session 组合直接相关范围 | 源码事实 | Session 模块与运行组合关系 |
| [`state/session.rs`][session-state] | 全文件 | 源码事实 | `active_turn`、关闭状态和 Turn 归属 |
| [`tasks/mod.rs`][tasks] | 全文件；重点任务准入与结束 | 源码事实 | 单 running task 和 Turn 终态交界 |
| [`codex_thread.rs`][codex-thread] | 全文件 | 源码事实 | Core Thread 外观与 Session/Turn 的组合 |
| [`history/src/lib.rs`][history] | 全文件；重点 `ContextManager` | 源码事实 | 模型可见历史、记录与投影 |
| [`history/src/initialization.rs`][history-init] | 全文件 | 源码事实 | `InitialHistory` 及初始化形态 |
| [`history/src/rollout_payload.rs`][history-payload] | 全文件 | 源码事实 | rollout 载荷与上下文项转换 |
| [`rollout/src/lib.rs`][rollout] | 全文件 | 源码事实 | `RolloutItem`、`RolloutLine` 与 recorder 公共交界 |
| [`rollout/src/policy.rs`][rollout-policy] | 全文件 | 源码事实 | 哪些事件进入持久记录的存储策略 |
| [`thread-store/src/store.rs`][store] | 全文件 | 源码事实 | `ThreadStore` 契约和恢复、分支、回退入口 |
| [`thread-store/src/types.rs`][store-types] | 全文件 | 源码事实 | `ForkSnapshot`、`ForkPersistence`、`HistoryPosition`、lineage 等类型 |
| [`thread-store/src/live_thread.rs`][live-thread] | 全文件 | 源码事实 | 活动写句柄、持久化屏障和初始化 guard |
| [`thread-store/src/in_memory.rs`][memory-store] | 全文件 | 源码事实 | 存储契约的一种进程内实现；不外推为本地文件保证 |
| [`local/create_thread.rs`][create-thread] | 全文件 | 源码事实 | 本地创建、初始元数据和 writer ownership 组合 |
| [`local/paginated_fork.rs`][paginated-fork] | 全文件 | 源码事实 | 分页复制、源位置 reservation、lineage 和引用分支 |
| [`local/revert_thread.rs`][revert-thread] | 全文件 | 源码事实 | 新不可变 rollout 与 SQLite 指针 CAS 切换 |
| [`resume_permit.rs`][resume-permit] | 全文件 | 源码事实 | App Server 恢复许可和重复恢复防护 |

## 运行验证

本次未运行第三方构建、脚本、安装、测试或网络服务，也未访问真实模型。研究计划不默认授权第三方运行取证，本案例只进行固定版本源码和测试静态阅读。

因此，本文不把测试名称或断言写成“测试已通过”。writer ownership、分页 fork、CAS 回退、恢复重验证和关闭行为均是实现或测试预期，不是本次运行事实。

## 对研究问题的回答

### 问题 1：Session 的概念、边界、领域模型和技术特征

Codex 至少有三个不能混用的会话层次。SDK `Thread` 是面向调用方的逻辑会话包装器，保存 thread id，并提供连续 `run` 或 `runStreamed` 调用；Core `Session` 是已加载的运行时对象；`ThreadStore` 与 rollout 则负责持久事实及其生命周期。`Codex.resumeThread(id)` 只根据已有 id 构造 SDK 包装器，不能据此推断它当场恢复了原进程中的 Tokio task、模型连接或全部运行时服务。[SDK 实现][sdk-codex]与 [Core 管理器][thread-manager]共同说明“逻辑身份继续”和“运行对象复用”是不同问题。

Core `ThreadManager` 用 thread id 注册活跃 `Session`。恢复已注册 id 时可以返回同一 `Arc<Session>`；冷恢复则从存储和历史重新构造对象，得到同一逻辑 id 下的新 `Arc` 和新 `Session`。因此 Thread 是跨加载、跨进程可继续的逻辑边界，Core `Session` 是其中一次加载。一次 Session 内最多有一个 running task，而 `active_turn`、输入队列和关闭标志属于运行时状态，不是持久历史本身。

事实与历史也不是同义词。`RolloutItem` 是可持久事实词汇，`RolloutLine` 是其记录封装；`ContextManager` 维护后续模型请求使用的历史投影。启动时的 `InitialHistory` 明确区分新建、清空、恢复和分支。由 rollout 重建上下文需要筛选和转换，不应把每条事件、Turn 元数据或失败通知都直接作为模型消息。[上下文实现][history]和[重建实现][reconstruction]支持这一分层。

Turn 是 Thread 内的结构边界。一次持续会话可包含多个 Turn，每个 Turn 又可能涉及多次模型或工具活动；本文没有展开 Loop 内部。Turn 终态、Session shutdown、持久化 flush 和逻辑 Thread 的可继续性分别由不同机制决定，不能压缩成一个 `status` 字段。

### 问题 2：事实和生命周期机制

**创建。** SDK `startThread` 建立没有既有 id 的包装器；Core 启动路径创建 `Session`、上下文和服务，并通过 `LiveThread` 或 `LiveThreadInitGuard` 接管活动持久化资源。`InitialHistory::New` 与 `Cleared` 都不会被写成从旧 rollout 恢复。创建对外可见、writer ownership 获取和首条事实持久化是组合步骤，不能仅凭 SDK 已返回包装器就认定所有资源已初始化完成。

**追加与事实记录。** `Session::record_conversation_items` 先把项目写入内存 `ContextManager`，再 best-effort 持久化，随后通知 observer。`persist_rollout_items` 失败会记录错误并返回 `false`，普通调用方可以忽略该结果。带持久化的事件发送路径先 append 再投递事件，append 失败不阻止事件投递。因此“内存已接收”“持久层已接受”“观察方已收到”不是同一提交点，更不是统一事务。

**继续。** 同一活跃 Thread 上继续，是向现有 Session 提交新输入并启动下一 Turn；模型历史来自当前 `ContextManager`，新事实继续进入 rollout。跨加载继续则需要恢复路径重新读取持久历史并构造上下文。两种继续共享逻辑 thread id，但运行时对象是否相同由 warm/cold 路径决定。

**恢复。** `ThreadManager` 的恢复不能只做一次启动前快照。`resume_thread` 在 writer ownership 下重新纳入 acquisition 之前已经提交的写入，并重新验证 snapshot/revision；旧快照或旧 revision 不能替代获取所有权后的检查。这是避免“读到旧历史后又覆盖其他写者新追加”的关键边界。[恢复实现][thread-manager]及[管理器测试][thread-manager-tests]提供直接证据。

冷恢复会重建 `Session` 和模型历史，不代表未完成的旧任务自动继续。`daemon_recovery.rs` 只恢复部分本地 Turn 设置；远程身份和配置没有证据表明可跨 daemon restart 原样保存，本次也没有看到自动重跑所有未完成 Turn 的保证。恢复历史、恢复配置和恢复执行应分别描述。

**分支。** `ForkSnapshot` 包括 `TruncateBeforeNthUserMessage` 和 `Interrupted`，说明分支切点既可按用户消息位置选择，也可针对中断状态构造。`ForkPersistence` 分为 `Copied`、`CopiedDeferred`、`Referenced`：复制可以立即或延后完成，引用则保留对源历史的依赖。分页复制使用 `HistoryPosition`、lineage 和 source reservation，避免在长时间复制期间把源位置当成不受并发影响的静态数组。

**回退。** 本地 `revert_thread` 不是直接覆盖原 rollout 文件。它创建新的不可变 rollout，再通过比较并交换（CAS）切换 SQLite 中的当前指针。这个实现把“历史内容不可变”和“Thread 当前指向哪段历史”分开。CAS 失败意味着当前指针已变化，调用方不能把回退当成无条件覆盖。[回退实现][revert-thread]支持该结论；未读的物理 schema 和事务细节不在本文保证范围内。

**结束与清理。** Turn 有完成、失败或中断等边界，但不构成统一 Thread 终态。Session 关闭路径先停止准入并设置 `shutting_down`，中止预热和全部任务，处理仍待保存的注入或代理通信，再清理异步压缩、hooks、进程、MCP 等资源；随后调用 `LiveThread::shutdown`。`shutdown` 与普通 `flush` 是不同操作，关闭失败会被记录，不能据此声称所有事实都已成功落盘。线程历史也不会仅因运行时对象关闭而在逻辑上消失。

**持久化。** `LiveThread` 将 append、persist、flush、shutdown 分开。Turn 终态前的 flush 意图是让客户端随后能立即重读，但失败只记录 warning，不构成强事务或 exactly-once 保证。`PersistContext` 标明准备、普通写入、子代理派生、Turn 开始和被转向用户输入等原因，使策略能按场景处理，而不是把每次写都解释为相同屏障。

**并发。** 至少有四层约束：Core `Session` 的状态锁和单 running task；`ThreadManager` 的进程内 registry；`ThreadStore` 的 writer ownership 与 revision revalidation；App Server 的 `ResumePermit`。它们分别防止任务交叉、活跃实例歧义、持久写者竞争和恢复请求重入。不能由其中一层存在就推导出跨进程线性一致、所有后端互斥或多写者支持。

### 问题 3：可提取的功能与非功能需求候选

以下是该实现为专题综合提供的证据，不是本项目已确认的正式需求。

功能候选包括：用稳定 thread id 跨多个 Turn 和多次加载标识逻辑会话；区分 SDK 包装器、活跃运行时对象和持久历史；创建、追加、继续、warm/cold resume、fork、revert 和 shutdown；从 rollout 重建模型历史；支持复制型与引用型分支；在恢复时重新验证写所有权和 revision；为不同写入原因携带持久化上下文；为恢复入口提供防重入许可。

非功能候选包括：

- **身份与实例分离**：同一 thread id 可以对应不同加载实例，调用方不能依赖对象地址判断逻辑身份。
- **事实与投影分离**：持久事实可用于审计和重建，模型历史只包含经过策略筛选的投影。
- **持久性可观察**：内存记录、append、persist、flush 和 shutdown 必须有不同语义；best-effort 失败不得被描述为强持久保证。
- **恢复不重丢写入**：取得写所有权后必须重新验证历史位置和 revision，不能使用过期的 acquisition 前快照。
- **分支来源明确**：复制、延迟复制和引用需要可区分；引用分支必须保存足够的 lineage 和源位置。
- **回退不原地改史**：以新不可变历史和原子指针切换实现回退时，应处理 CAS 冲突。
- **并发约束分层**：单任务、实例注册、写者所有权和外部恢复许可分别解决不同竞争。
- **失败边界诚实**：事件已投递或 Turn 已结束不证明 flush 成功；关闭路径也不能掩盖最终持久化失败。
- **恢复范围可辨认**：历史恢复、运行时配置恢复和未完成工作重试不是同一承诺。

这些候选对应的失效包括：冷恢复覆盖另一写者刚追加的事实、把摘要或压缩投影当作原始事实、把 SDK 的 id 恢复误当成任务续跑、复制长历史时源位置变化、两个回退并发覆盖，以及调用方在事件已收到后误判磁盘持久化已完成。

## 技术方案系统分析

### 1. 实现定位与分层

实际结构可分为六层：

1. TypeScript SDK `Thread` 提供调用方会话句柄和 Turn 入口。
2. Core `ThreadManager` 管理 thread id 到活跃 `Session` 的关系，并组合创建、恢复和分支。
3. Core `Session` 持有运行时状态、`ContextManager`、任务和输入队列，把事实写入接到运行路径。
4. `history` 与 `rollout` 分别定义模型历史投影和持久事实词汇。
5. `ThreadStore` / `LiveThread` 提供存储中立的生命周期和持久化契约，本地实现负责创建、分页分支和回退。
6. App Server 等 Consumer 在边界上增加恢复许可等部署控制，不替代 Core 的会话语义。

**调研推断：** 这套分层的主要价值，是让“同一个逻辑 Thread”可以同时拥有包装器、活跃实例和持久历史三种视图。若只用单个 Session 类承载全部职责，warm resume、进程重启恢复和引用型分支很容易被合并成一种含义不清的 `load()`。

### 2. 端到端控制流与事实流

新建并继续一个持久 Thread 的主链路如下：

1. SDK 创建 `Thread` 包装器，Core 启动路径构造 `Session` 和初始 `ContextManager`，并取得相应活动持久化资源。
2. 调用方提交输入，Core 在 Session 的单任务约束下启动 Turn。
3. 会话项目先进入内存历史，再按策略 best-effort 写入 rollout，随后通知 observer；事件发送可以先 append 再投递，但 append 失败不撤销投递。
4. 后续模型请求使用 `ContextManager` 的当前历史，而不是无条件重放完整 rollout。
5. Turn 终态附近可请求 flush，使客户端具备立即重读的意图；调用方仍需处理 flush 失败。
6. 下一 Turn 可复用同一 Session；Thread 关闭时则停止任务、保存特定待处理输入、清理服务并 shutdown 活动句柄。

冷恢复主链路是：按 thread id 找到持久历史，取得 writer ownership，重新读取或验证已提交写入与 revision，重建 `InitialHistory::Resumed` 和 `ContextManager`，再构造新 Core `Session`。若 id 已在进程内注册，warm 路径可返回现有 `Arc`。SDK 的 `resumeThread` 本身只建立包装器，具体 Core 加载发生在后续组合路径。

分支不是单一复制操作。复制型分支可分页搬运历史并记录精确位置；延迟复制把物理工作推迟；引用型分支保存 lineage 并依赖源历史。回退则生成新历史并切换当前指针。三者都不应简化成“把消息数组截断后另存”。

### 3. 状态、投影与不变量

逻辑 thread id 在 warm/cold resume 间保持稳定，但 Core 对象身份不保持。一个活跃 Session 最多一个 running task，关闭时先停止新准入再取消已有任务，避免取消后又接收新工作。

持久历史与模型历史的转换是有选择的。`InitialHistory` 表示来源，rollout reconstruction 决定怎样形成运行时初始历史，`ContextManager` 再维护后续请求所需状态。**调研推断：** 这种设计允许压缩、恢复或分支改变后续模型输入，同时保留足够的持久事实来重建，但调用方必须明确查询的是事实流还是模型视图。

writer ownership 与 revision revalidation 共同形成恢复不变量：开始基于某段历史写入前，写者必须确认自己拥有写权，并且取得所有权后看到的历史包含此前已提交追加。`resume_thread` 的实现说明 acquisition 前读取只能作为候选快照，不能作为最终写入依据。

### 4. 持久化与失败策略

`record_conversation_items` 和事件发送路径都表明，普通事实记录偏向运行可用性：持久化失败会留下错误信号，但不会统一回滚内存历史或阻止事件投递。终态前 flush 提供更强的重读意图，却仍可能只 warn。**调研推断：** 这是一种分层持久性策略，而不是全局 fail-closed 事务；需要强持久性的调用方必须显式等待并检查相应屏障，不能从普通 `record` 推导。

`PersistContext` 把写入原因传给存储层，允许准备、Turn 开始、转向输入等场景采用不同处理。本文没有取得所有策略分支的完整实现，因此不声称每种 context 都有不同物理保证。

底层 recorder 的 JSONL 写入、文件同步、锁和崩溃尾部处理没有完整阅读。现有证据只能支持“存在 append/flush/shutdown 分层和 best-effort 调用路径”，不能支持“每次 append 已 fsync”“记录不会撕裂”或“崩溃后自动修复”的结论。

### 5. 分支、回退与恢复并发

分页 fork 引入 `HistoryPosition` 和 source reservation，说明复制不是一次性内存拷贝。复制过程中需要知道已经处理到哪里，并防止源历史位置在操作期间失去有效性。`CopiedDeferred` 进一步把逻辑分支建立与物理复制完成分开，调用方不能仅凭分支 id 已存在就认定全部历史已复制。

`Referenced` 分支以 lineage 保留来源关系。它减少立即复制，但带来源历史可用性、位置解析和生命周期依赖。本文没有完整读取引用解析和删除策略，因此不推导源 Thread 可否删除、引用是否可跨后端迁移。

回退通过新不可变 rollout 加 CAS 指针切换，避免两个并发回退都以为成功覆盖同一当前历史。它与 fork 的差别是：fork 建立另一逻辑分支，revert 改变当前 Thread 指向的历史。二者可以复用不可变记录，却不应合并成同一公共操作。

### 6. 方案怎样解决问题，以及代价

这套组合用稳定 thread id 支持持续会话，用 warm/cold 区分避免不必要重建，用事实与投影分离支持恢复和历史处理，用 writer ownership 加重验证缩小旧快照覆盖窗口，用不可变历史和 CAS 支持可冲突检测的回退。

代价也很具体：

- 调用方需要区分 Thread、Core Session、Turn、rollout 和 ContextManager，概念数量明显多于单一会话对象。
- warm resume 与 cold resume 的对象、配置和执行恢复程度不同，公共文档若只说“resume”容易掩盖差异。
- best-effort 持久化让热路径不被每次写失败阻断，但调用方必须处理内存状态、事件投递和磁盘状态可能暂时或永久不一致。
- 引用和延迟复制减少启动成本，却增加 lineage、源位置、完成度和故障处理。
- writer ownership 防止竞争，但不能代替 Session 内任务互斥，也不能自动解决外部副作用与事实日志的原子性。
- 新不可变 rollout 加指针切换避免原地改史，同时带来旧产物保留、存储回收和 CAS 冲突处理成本；本次未核对回收实现。
- 多层恢复保护需要各层协作，单个 `ResumePermit` 或 registry 不能提供端到端跨进程保证。

## 推断与假设

- **调研推断：** Thread 与 Core Session 的分离，主要解决逻辑身份跨加载延续与运行时资源一次性持有之间的矛盾，不代表所有 Agent 都必须同时提供 SDK 包装器和 registry。
- **调研推断：** rollout 与 ContextManager 分离可以同时服务审计、恢复和模型输入，但其他实现也可用事件日志加独立投影达到相近目标，不能据此要求采用 Codex 的具体类型。
- **调研推断：** 获取 writer ownership 后重读和重验证是恢复正确性的关键，不只是性能优化；否则 acquisition 期间的新写入可能被旧快照恢复者遗漏。
- **调研推断：** `CopiedDeferred` 和 `Referenced` 表明“分支已创建”不必等于“全部物理历史已复制”，但具体完成度和可用性条件仍需对应实现正文。
- **调研推断：** best-effort 记录与终态 flush 能缩小持久性窗口，不能证明模型或工具副作用与日志写入具有全局原子性。
- **假设：** 若部署方绕过 ThreadStore 直接修改 rollout、SQLite 指针或锁文件，本文所述 writer ownership 和 CAS 边界可能不再成立；没有证据表明实现能防住任意外部篡改。
- 需要进一步证据的内容：底层 recorder 的文件写入和崩溃恢复、本地 resume/read 的完整流程、writer lock 的跨进程算法、引用分支的源生命周期、SQLite 物理 schema，以及固定 commit 各测试的真实运行结果。

## 失败、差异与限制

1. **未运行验证。** 所有测试结论都是静态阅读，未得到本机执行结果。
2. **部分正文不可取得。** 本地部分克隆缺 blob 时，Git 按需补取多次超时或出现 HTTP/2 错误；GitHub 网页与 raw 正文也未通过访问环境的安全验证。相关缺口没有用文件名或推测补齐。
3. **recorder 实现缺口。** `RolloutItem`、调用方和持久化屏障已读，但底层 JSONL 写入、fsync、撕裂尾部和崩溃修复算法未完整核对。
4. **本地恢复与锁缺口。** 固定树已定位本地 resume/read 和 writer lock 相关文件，但未取得全部正文。本文只采用 `ThreadManager` 重验证、公共 writer ownership 契约和已读本地操作，不声称覆盖跨进程锁算法。
5. **App Server 范围有限。** 只读 `ResumePermit`，没有展开完整请求处理、外部协议错误或连接恢复。
6. **无统一 Session 终态。** 不应从 Turn 完成、Session shutdown 或 SDK 包装器不再使用推导“历史已归档”“可删除”或“已持久化”。
7. **恢复不等于续跑。** 历史与部分本地配置可以恢复，不代表旧 Tokio task、远程身份、模型连接或未完成 Turn 会自动恢复执行。
8. **存储后端不可互相外推。** 内存实现、本地文件 rollout 和 SQLite 当前指针承担不同角色；本文没有用内存实现证明物理持久性，也没有用 CAS 回退证明所有写入都是 CAS。
9. **文档范围有限。** TypeScript SDK README 是已读官方文档；本次没有取得更多官方网页正文，不能据此声称官方目录中的其他 Session 文档已覆盖。

## 范围变化与停止

没有新增来源、资料类别或研究问题，也没有进入计划排除的完整 Loop、Tools、Runtime 或产品研究。同一固定来源内补读了旧 Loop 案例曾排除的会话存储、分页分支、回退和恢复交界，因为这些路径直接回答 Session 的事实、所有权和跨进程恢复问题；覆盖已在上文登记。

停止原因：固定版本完整树和直接相关子树已核对；三个研究问题已有可核查的源码与测试静态证据；直接相关候选均已采用、排除或标明未读边界。网络补取反复失败后，继续重试同一批不可取得正文不会增加证据，且可能扩大时间和访问范围。

本案例建议结构化来源结论使用 `explicit_gap`。这里的“明确缺口”表示已完成的阅读可支持概念和主要机制分析，但 recorder、本地恢复读取、writer lock 等直接相关物理实现尚未完整取得，不能把本案例标为无缺口完成。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制如下，具体实现链见[技术方案系统分析](#技术方案系统分析)：

1. 区分逻辑 Thread、一次加载的 Core Session、Turn 和持久 rollout，避免用一个对象或状态表示全部生命周期。
2. 将持久事实与 `ContextManager` 的模型可见历史分开，恢复需要显式重建和筛选，不是把日志无条件塞回模型。
3. warm resume 可复用同一活跃实例，cold resume 只保持逻辑身份并重建运行时对象；公共恢复语义不得承诺原任务或连接续存。
4. 把内存记录、append、persist、flush 和 shutdown 建成不同承诺；普通 best-effort 写失败不能被隐藏成成功持久化。
5. 恢复写入前取得 writer ownership，并在 acquisition 后重新纳入已提交写入、重验证 revision，避免旧快照覆盖。
6. 分支至少区分立即复制、延迟复制和引用来源，并保存精确位置与 lineage；分支创建不自动等于物理复制完成。
7. 回退可写新不可变历史并 CAS 切换当前指针，把内容不变性与当前位置变更分开，同时暴露冲突。
8. 将 Session 单任务、进程内 registry、存储写者所有权和外部恢复许可分层设计，不用单一锁替代全部并发约束。
9. 关闭路径先停止准入、取消任务、保存明确的待处理事实，再清理资源和关闭写句柄；最终持久化失败仍需可观察。
10. 明确恢复历史、恢复配置、恢复执行是不同能力，工具或模型外部副作用仍需独立处理未知结果。

这些机制是专题综合的候选证据。是否采用、采用哪一层以及如何形成正式需求，需与其他来源和本质推导共同决定；物理持久化和跨进程锁的未读部分不得进入确定结论。

[tree]: https://github.com/openai/codex/tree/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs
[sdk-readme]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/README.md
[sdk-codex]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/src/codex.ts
[sdk-thread]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/sdk/typescript/src/thread.ts
[thread-manager]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_manager.rs
[thread-manager-tests]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_manager_tests.rs
[rollout-truncation]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_rollout_truncation.rs
[store-builder]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/thread_store_builder.rs
[session]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/session.rs
[startup]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/startup.rs
[reconstruction]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/rollout_reconstruction.rs
[daemon-recovery]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/daemon_recovery.rs
[handlers]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/handlers.rs
[session-mod]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/session/mod.rs
[session-state]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/state/session.rs
[tasks]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/tasks/mod.rs
[codex-thread]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/core/src/codex_thread.rs
[history]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/history/src/lib.rs
[history-init]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/history/src/initialization.rs
[history-payload]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/history/src/rollout_payload.rs
[rollout]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/rollout/src/lib.rs
[rollout-policy]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/rollout/src/policy.rs
[store]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/store.rs
[store-types]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/types.rs
[live-thread]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/live_thread.rs
[memory-store]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/in_memory.rs
[create-thread]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/local/create_thread.rs
[paginated-fork]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/local/paginated_fork.rs
[revert-thread]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/thread-store/src/local/revert_thread.rs
[resume-permit]: https://github.com/openai/codex/blob/bbf8782c142d4b2718eb78bdb55d5ec3ba751d05/codex-rs/app-server/src/request_processors/thread_processor/resume_permit.rs
