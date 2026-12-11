# OpenCode Agent Runtime 案例研究

## 基本信息

- 项目名称：OpenCode
- 仓库地址：https://github.com/anomalyco/opencode
- 许可证：MIT License，[固定版本许可证](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE)
- commit SHA：`ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`
- 固定树：`0c41781009f0834baf82ba108a8c2e91a8dc29a9`；提交时间 `2026-12-04T10:00:53-05:00`
- 调研日期：2026-12-10 至 2026-12-11
- 关联 Topic 与研究计划：[AGENT-005 Agent Runtime 需求调研](../../../topics/AGENT-005-RUNTIME-REQUIREMENTS/00-research-plan.md)
- source_id：`opencode`
- 状态：已完成本次固定版本路径核对和定向选读，保留明确缺口；不表示整个 OpenCode 来源已覆盖，也不代替 Topic 权威状态

## 研究问题与范围

本案例回答研究计划中的八个问题，重点还原 Session 运行外观、能力组装、持久输入准入、同 Session 与跨 Session 调度、事件观察、审批与补充输入、取消、关闭、恢复和清理。允许资料为固定版本源码、直接测试的静态源码和仓库内官方文档。

固定提交为 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`，`packages/core/package.json` 在该提交中的版本为 `2.4.4`。主提交已有直接测试源码，足以核对本案例采用的静态预期，因此没有使用补充测试提交 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd`。

只读 `packages/server` 中解释服务组合的 `routes.ts`，不展开完整外部协议、认证、多租户、断线重连或部署。Loop 控制算法、Session 存储与投影、Context、Tools、Model Provider 只保留解释 Runtime 交界所需的部分。不执行第三方构建、脚本、测试、服务或真实模型。

## 来源与永久链接

以下链接全部固定到 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`。搜索只用于定位，行为结论来自实际阅读的正文。测试中的断言和等待条件只记为静态测试预期。

核心证据入口：

- [Session 外观](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts#L41-L426)
- [SessionExecution](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution.ts#L20-L237)
- [SessionRunCoordinator](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts#L35-L184)
- [SessionInbox](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/inbox.ts#L178-L628)
- [Bus](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts#L146-L890)
- [SessionRestart](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts#L100-L892)
- [Session 事件 Schema](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-event.ts)

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对。
- 官方目录或导航及读取日期：2026-12-10 核对固定树根目录、`packages/` 和 `specs/v2/`。`packages/core/README.md`、`specs/v2/README.md`、`session.md`、`event-stream-architecture.md` 的固定 Blob 未物化；从同一官方仓库、同一提交补取静态正文又遇到网络连接重置，故官方设计文档保留缺口。
- 固定版本目录或树清单：根目录、`packages/`、`packages/core/`、`packages/core/src/`、`packages/core/test/`、`packages/core/perf/`、`packages/core/src/session/`、`session/execution/`、`session/runner/`、`packages/server/src/`、`packages/server/test/`、`packages/schema/src/`、`specs/v2/`。
- 目录不可用时的发现方法与覆盖限制：固定树可列出文件名，不代表对应 Blob 已在本地物化。所有后续 Git 读取禁用 lazy fetch，避免把缺失 Blob 误读为固定版本缺少实现。原始正文补取只尝试同一 `anomalyco/opencode` 官方仓库和同一 SHA，没有更换版本或新增来源。
- 版本结构：本提交使用 `packages/core`、`packages/schema`、`packages/server`；`packages/core/src/session.ts` 与 `packages/core/src/session/session.ts` 是不同文件。本案例实读后者，前者未取得，不以旧 `packages/opencode` 路径推断当前结构。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `core/src/session/session.ts` | 1—5 | 采用 | Session 外观、输入准入、唤醒、等待、中断和 inbox 命令；R2 |
| `core/src/session/execution.ts` | 1—4、6、8 | 采用 | 忙碌期执行、写前 claim、终态、shutdown 保留和恢复入口；R3 |
| `core/src/session/run-coordinator.ts` | 2—4、6 | 采用 | Session ID 键控串行、跨键并发、doorbell、取消和迟到 wake；R4 |
| `core/src/session/inbox.ts` | 1—6 | 采用 | 持久准入、steer/queue/control 范围、去重、提升和取消；R5 |
| `core/src/session/runner/index.ts` | 1、2、4 | 采用（限交界） | drain 位置、输入到达范围和 Runner 契约；不展开 Loop 算法；R6 |
| `core/src/bus.ts` | 3、4、6、8 | 采用 | volatile 订阅、durable log、replay/follow、无界队列和 sliding wake；R7 |
| `core/src/instance.ts`、`instance/service.ts` | 1、2、4 | 采用 | Location 能力图、替换、Session 到能力的提供交界和关闭 finalizer；R8 |
| `core/src/location-lifecycle.ts`、`session/interaction-settlement.ts` | 4—6 | 采用 | move/delete/close 的表单与权限结算、关闭顺序；R9 |
| `core/src/form.ts`、`permission.ts` | 3—6 | 采用 | 内存等待点、重复回复、批量拒绝、保存规则和 close；R10、R11 |
| `core/src/session/execution/restart.ts` | 2、4、6、8 | 采用（定向） | 孤儿 claim 恢复、至少一次限制、恢复预算、后台工作和父子顺序；R12 |
| `core/src/session/background.ts`、`store.ts` | 1、4、6 | 采用（定向） | outstanding 合并、claim/release/resume 计数；R13、R14 |
| `schema/src/session-event.ts`、`session-inbox.ts`、`event.ts` | 1、3、5、8 | 采用 | 输入类型、执行与步骤事件、事件 ID/时间/序号信封；R15、R16 |
| `server/src/routes.ts` | 1、2、4 | 采用（限组合边界） | 服务节点、Bus persist 配置入口和依赖释放顺序注释；R24 |
| `core/src/session.ts` | 1、2、4 | 排除并留缺口 | 固定树已发现，Blob 未物化且同 SHA 网络补取失败；上层公共组合未读 |
| `core/src/location.ts`、`location-services.ts`、`location-service-map.ts` | 2、4 | 排除并留缺口 | 固定树已发现，Blob 未取得；不推断生产缓存、获取和逐出算法 |
| `server/src/options.ts` | 2、3 | 排除并留缺口 | 固定 Blob 未取得；生产事件 payload 持久化默认值未确认 |
| `core/perf/session.bench.ts` | 8 | 排除并留缺口 | 固定树已发现，Blob 未取得；不能声称已读基准场景或结果 |
| `core/README.md`、`specs/v2/` 直接文档 | 1—4 | 排除并留缺口 | Blob 与同 SHA 网络正文均未取得；不以文档名推断设计承诺 |
| `core/test/session-run-coordinator.test.ts` | 2—4、6 | 采用（静态） | 同键 join、跨键并发、wake 合并、取消清理窗口和忙碌期一次终态；R17 |
| `core/test/session-execution.test.ts` | 2、4、6 | 采用（定向静态） | claim、恢复预算、迟到子结果和 interrupt-with-continue；R18 |
| `core/test/session-prompt.test.ts` | 3—5 | 采用（定向静态） | 持久准入、ID 去重、wake、queue/steer 和取消后再准入；R19 |
| `core/test/session-inbox-plan.test.ts` | 2、3、5 | 采用（静态） | 各 reach 下的提升、停住和控制顺序；R20 |
| `core/test/bus.test.ts`、`bus-unpersisted.test.ts` | 3、6、8 | 采用（定向静态） | replay/follow 交接、synced 水位、wake 合并且读全事件、默认不编码不保存 payload；R21 |
| `core/test/permission.test.ts` | 5、6 | 采用（定向静态） | 单次解决、重复请求 ID、拒绝和同批 sibling；R22 |
| `core/test/session-background.test.ts`、`session-decline-restart.test.ts` | 4、6 | 采用（静态） | outstanding 去重、取消后代排除、用户拒绝不误恢复；R23 |
| server 的 event-feed、权限和删除交互测试 | 3—5 | 排除 | 固定 Blob 未取得，且完整外部协议属于非目标；核心语义由 core 源码和测试支撑 |
| 其余 Session、Loop、Tools、Provider 测试及实现 | 非目标或重复证据 | 排除 | 不展开相邻能力内部算法；未将文件名列表当成正文覆盖 |

## 术语与阅读约定

- **Session**：会话及其持久历史的标识。`Session.make` 在宿主 Scope 构造共享服务，`forSession(id)` 返回绑定 Session ID 的句柄。父子 Session 可表示子代理关系，但子执行仍有自己的 Session ID。
- **Execution / busy period**：执行协调器中的一个忙碌期。一个 busy period 可以包含多次 `drain`，期间的新 wake 会合并成后续 drain；整个忙碌期只有一组 Started 和一个终态观察。它是最接近“一次运行”的机制，但源码没有为 durable Execution 事件提供独立 Run ID，不能直接等同于其他项目的 Run 或 Turn。
- **drain**：`SessionRunner` 从已记录 Session 历史继续处理一段符合当前边界的持久工作。`Position` 区分 `Fresh`、`Continue`、`BetweenTurns`；一次 drain 不等于整个 busy period，也不等于单次模型请求。
- **SessionInbox**：Session 的持久待处理输入。`steer` 可在当前工作中的下一边界送达，`queue` 等待下一轮输入边界；`Reach` 另有内部 `control` 范围，用于压缩、移动等控制项。
- **doorbell / pendingWake**：门铃式唤醒标记。它合并重复 wake，并封闭最后一次输入资格检查与转入 idle 之间的竞态窗口，不是逐条输入队列。
- **Location**：Session 执行所在的目录或工作环境引用。`Instance` 按 Location 构造能力图，执行时通过 `Instance.Service.provide(session)` 取得相应能力。
- **durable event / ephemeral event**：持久事件与瞬时事件。durable 事件属于一个 aggregate，并有该 aggregate 内的序号；瞬时事件只进入实时订阅，不进入 durable log。
- **claim**：写前执行声明。执行开始时持久记录“工作正在或曾经进行”，正常终态释放；shutdown 留下的 claim 供下次启动判断是否有未完成执行。
- **Form / Permission**：表单和权限审批等待点。本案例核对的 pending 状态位于 Location 内存 Cache 或 Map，回复通过 `Deferred` 唤醒等待者；不能据此声称它们可跨进程自动恢复。
- **准入（admission）**：输入被持久记录到 pending inbox。`prompt` 返回 admitted 项，不代表执行已开始或完成。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R1 [`core/package.json`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/package.json)、[`LICENSE`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE) | 全文 | 文档事实 | 包版本 `2.4.4`、MIT 许可证 |
| R2 [`core/src/session/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts#L41-L426) | 1—429 | 源码事实 | 宿主服务、Session 句柄、prompt 准入、wait/resume/interrupt 和 inbox 命令 |
| R3 [`core/src/session/execution.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution.ts#L20-L256) | 1—257 | 源码事实 | 写前 claim、drain、interrupt 接受语义、settled、终态事件和 shutdown 保留 |
| R4 [`core/src/session/run-coordinator.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/run-coordinator.ts#L1-L207) | 1—207 | 源码事实 | 每 key 串行、跨 key 并发、busy period、doorbell、successor、awaitIdle |
| R5 [`core/src/session/inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/inbox.ts#L35-L653) | 1—661 | 源码事实 | 持久 pending、首次准入、delivery 修改、plan/promote、事件投影和 wake 退役 |
| R6 [`core/src/session/runner/index.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/runner/index.ts#L20-L64) | 全文 | 源码事实 | drain 位置、reach 计算、停止原因和 Runner 交界 |
| R7 [`core/src/bus.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/bus.ts#L146-L890) | 1—935 | 源码事实 | 实时与持久流、每 aggregate 序号、事务提交、无界 PubSub、容量 1 sliding wake |
| R8 [`core/src/instance.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/instance.ts#L64-L204)、[`instance/service.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/instance/service.ts#L1-L19) | 两文件全文 | 源码事实 | 能力节点、Location Layer、host globals、finalizer、启动日志测量点 |
| R9 [`core/src/location-lifecycle.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/location-lifecycle.ts#L57-L88)、[`session/interaction-settlement.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/interaction-settlement.ts#L1-L32) | 两文件全文 | 源码事实 | move/delete 的交互结算和 permission/forms/rpc 关闭顺序 |
| R10 [`core/src/form.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/form.ts#L100-L236) | 1—379 | 源码事实 | Form Cache、Deferred、回复/取消状态、重复错误和 close |
| R11 [`core/src/permission.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/permission.ts#L181-L451) | 1—504 | 源码事实 | 权限 pending Map、策略、请求 ID、批次拒绝、always 和 close |
| R12 [`core/src/session/execution/restart.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/execution/restart.ts#L100-L329) | 100—329、620—911 | 源码事实 | 至少一次恢复、owner 死亡前提、恢复预算、后台扫描和恢复并发策略 |
| R13 [`core/src/session/background.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/background.ts#L26-L83) | 全文 | 源码事实 | running background 与持 claim 后代的 outstanding 合并 |
| R14 [`core/src/session/store.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/store.ts#L83-L104) | 83—104、263—325 | 源码事实 | claim/release/countResume 契约和 SQL 更新，不展开其他存储算法 |
| R15 [`schema/src/session-event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-event.ts)、[`session-inbox.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/session-inbox.ts) | 两文件全文 | 源码事实 | Inbox、Execution、Step、Text、Tool 等事件的 durable/ephemeral 分类和字段 |
| R16 [`schema/src/event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/schema/src/event.ts) | 全文 | 源码事实 | Event ID、created、aggregateID、seq、version 和事件定义 |
| R17 [`core/test/session-run-coordinator.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-run-coordinator.test.ts) | 全文 | 源码事实 | 同键 join、跨键并行、wake 合并、失败清理、取消接受先于清理、successor |
| R18 [`core/test/session-execution.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-execution.test.ts#L139-L243) | 60—243、462—644、1686—1794、2191—2330 | 源码事实 | claim 释放/保留、恢复预算、queued 停住、迟到子结果和 continue |
| R19 [`core/test/session-prompt.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts#L338-L391) | 338—391、938—1124、1246—1272、1362—1415、1474—1548 | 源码事实 | 先持久准入、ID 去重、默认 wake、排队边界和 inbox 命令 |
| R20 [`core/test/session-inbox-plan.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-inbox-plan.test.ts) | 全文 | 源码事实 | steer 优先、queued input 单条提升、control 与 move 边界、reach |
| R21 [`core/test/bus.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/bus.test.ts#L651-L741)、[`bus-unpersisted.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/bus-unpersisted.test.ts) | bus 651—741、1282—1408；unpersisted 全文 | 源码事实 | replay/follow 交接、synced、跨页、sliding wake 合并且读全事件、默认不保存 payload |
| R22 [`core/test/permission.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/permission.test.ts#L755-L892) | 755—892 | 源码事实 | 单次解决、重复 pending ID 不替换、拒绝 defect 和 sibling 结算 |
| R23 [`core/test/session-background.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-background.test.ts)、[`session-decline-restart.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-decline-restart.test.ts) | 两文件全文 | 源码事实 | outstanding 去重、取消后代排除、拒绝工具后释放 claim 且重启不续跑 |
| R24 [`server/src/routes.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/routes.ts) | 全文 | 源码事实 | 应用服务节点、Bus configured、依赖顺序注释和嵌入组合入口 |

## 运行验证

未运行 OpenCode 构建、脚本、测试、服务、基准或真实模型，也未安装工具。原因是本任务只授权固定版本静态取证。下文所有“测试预期”都是测试源码中的断言或等待条件，不表示测试通过，不形成取消时延、事件可靠投递、恢复一致性、公平性、容量或性能等运行结论。没有运行输出文件。

## 对研究问题的回答

### 1. 领域对象和能力边界

OpenCode 的核心外观由 Session 服务、SessionExecution、SessionInbox、Bus、Instance 和 SessionRestart 共同形成，而不是一个名为 Runtime 的单一类。`server/routes.ts` 负责把这些节点与 Database、Job、Project、LocationServiceMap 等组合起来；核心执行仍由 SessionExecution 和 SessionRunner 交界完成。[R2—R8、R24]

主要基数和标识如下：

- 一个 Session 可同时有多个 pending inbox 项和一串 durable 事件，但在一个协调器内最多一个活动 busy period。
- 一个 busy period 可包含多个 drain；每个 drain 可按位置处理多个步骤。Started、Succeeded、Failed、Interrupted 是 busy period 级事件，Step.Started/Ended 等才是步骤级事件。
- Execution 事件只有 `sessionID`，没有独立 Run ID。协调器 started hook 会关联 Job generation，但该内部关联不能把 Session ID 当成任意多次运行的永久唯一标识。[R3、R15]
- Event 自身有 Event ID、`created`、`aggregateID`、`seq` 和 schema version；Session 事件的 aggregate 是 Session ID。durable seq 只在对应 aggregate 内表达顺序，不是全局总序。[R7、R15、R16]
- Permission 请求保留 Session、source message 和工具调用 ID；Form 用 Form ID 关联等待点。补充输入用 inbox/message ID，并属于一个 Session。[R5、R10、R11、R15]

Runtime 交界不替代相邻能力：SessionStore 保存事实和 claim，SessionRunner 执行局部控制循环，Instance 提供 Location 的 Model、Tools、Permission、Context 等能力，Bus 负责事件提交和读取。上层 `session.ts` 未取得，因此本案例不声称已覆盖所有公共 Session 方法。

### 2. 能力组合和调度

`Instance.graph` 静态列出 App、Location、Config、Provider、Model、AISDK、Plugin、Permission、Tool、SessionRunnerModel、SessionCompaction、SessionTitle、SessionContext、SessionRunnerLLM 等节点。`Instance.layer(ref, options)` 以 Location ref 和 replacements 编译能力图，可继承 host globals，并注册 Location shutdown finalizer。执行 drain 前，SessionExecution 重新读取 Session，再经 `instances.provide(session)` 选择能力，因而移动后的 Location 能进入后续 drain。[R3、R6、R8]

调度规则是“每个 key 串行，不同 key 可并发”，key 为 Session ID：

1. idle 时 `run` 或 `wake` 创建执行；活动时的 `run` join 当前执行，`wake` 只合并 doorbell。
2. 当前 drain 结束后若仍有 pending wake，协调器启动后续 drain，但仍属于同一 busy period。
3. 最后 settle 时若出现新 wake，则启动 successor busy period；否则删除 key 并唤醒等待者。
4. `awaitIdle` 递归检查 successor，避免只等待旧执行而漏掉清理期间的新工作。[R4]

持久 inbox 决定每次 drain 能取得哪些输入。steer 优先于较早 queued input；没有 steer 时，只有 `input` 范围能把队首 queued prompt 提升一条；`control` 范围可以处理队首控制项，但不能越过 queued prompt 取后面的控制项。move 是不可跨越的顺序边界。queued 不等于全局 FIFO，steer 优先和单 Session 串行也不能推出跨 Session 公平性。[R5、R6、R20]

实时订阅使用无界 PubSub，typed 每订阅者队列也无界。durable follow 的 wake 是容量 1 的 sliding PubSub，但它只提示消费者重新读取数据库，不承担事件历史。源码没有统一的全局并发上限、跨 Session 调度配额或实时消费者背压；恢复扫描的一处 `concurrency: "unbounded"` 也只是该扫描的启动策略，不能推广为整个运行时无限并发保证。[R4、R7、R12]

### 3. 命令和事件的可观察语义

`prompt` 的可观察阶段必须分开：

1. **请求校验与重复核对**：读取 Session、`requireOpen`，确定 message ID，并调用 `admission.reconcile`。
2. **准备与持久准入**：`SessionPrompt.prepare` 成功后提交 staged revert，再 `admission.admit` 发布 InboxEnqueued。相同 ID 的匹配重试返回第一次准入；静态测试还预期同 Session、同 user 类型但不同文本或 delivery 的重试保留第一次内容。
3. **接受交接**：默认 `resume` 时调用 `execution.wake`，随后执行 `onAccepted`。`resume: false` 只记录，不唤醒。
4. **执行开始**：协调器实际启动 busy period 后才发布 Execution.Started，并与 claim 在同一提交中写入。
5. **忙碌期终态**：Succeeded、Failed 或 Interrupted 表示整个 busy period 的结算，不是某个 inbox 项或模型步骤的单独完成。[R2—R5、R15、R17—R19]

`wait` 只是 `awaitIdle`，不是提交命令；`resume` 是显式启动或 join，不追加一条用户消息。`interrupt` 返回是否接受中断，清理仍在执行 fiber 中异步完成；调用方需要再 `awaitIdle` 才能等待结算。[R2—R4]

Bus 提供两种不同观察语义：

- `subscribe` 是 volatile live channel，只包含订阅后的实时事件，不含历史或断线期间事件。
- `log` 读取 durable aggregate log。`follow: false` 在日志末尾完成；`follow: true` 先 replay 再转 live。两者都发 `log.synced`，其中带有已捕获水位；follow 在 replay 前订阅 durable wake，避免历史读取和实时切换之间漏掉提交。[R7]

durable commit 在数据库事务中运行 projector、commit hook、序号分配和可选 EventTable 写入，提交后才通知实时订阅者。`publishAll` 要求同一 aggregate，并在同一事务中分配连续 seq。静态测试预期 replay 期间发生的事件出现在 synced 之后，sliding wake 可合并但消费者仍读全 64 个事件。[R7、R21]

这些是进程内领域事件机制，不等于可靠外部传输。核心 Bus 默认 `persist=false`，测试也明确“不保存就不编码 payload”；server 虽把 `options.events?.persist` 传入 Bus，但 `options.ts` 未取得，因此不能断言具体生产部署是否保存 payload，也不能把 replay 能力推广到所有配置。[R7、R21、R24]

### 4. 失败、取消、关闭和恢复的一致性

正常执行和失败都经过 settled hook。每个 busy period 只产生一个终态观察，终态事件与 settlement commit 关联；成功、普通失败和用户中断释放 claim。shutdown 中断则保留 claim 和 running Job，并发布 reason 为 shutdown 的 Interrupted，使下次启动能识别未完成执行。[R3、R14、R17、R18]

取消不是立即停止。协调器先标记 stopping、清掉取消前 doorbell，再 fire-and-forget 中断 fiber；返回值只表示接受。清理期间到来的新 wake 属于新准入，可在 settle 后启动 successor。若中断发生在终态 settlement 窗口，它会取得已记录 wake，使这个旧意图不再启动 successor。静态测试分别覆盖这两种边界。[R4、R17]

`interrupt(..., { resume: true })` 又有独立的继续策略：后续 drain 只带 `steer` 范围，queued 下一轮 prompt 保持停住；若只有 queued prompt 则不再启动。队首 queued compaction 可作为 control 继续，但不能越过排在前面的 queued prompt。[R6、R18、R20]

恢复以持久 claim 为依据，而不是“Session 存在就恢复”。`resumeSuspendedSessions` 扫描未释放 claim，先持久增加 resume count，再写入恢复 synthetic notice，然后续跑。默认最大尝试次数为 10，这是配置值，不是实测恢复次数；预算耗尽会发布 Failed 并原子释放 claim，避免 crash loop。静态测试还预期已经终态化的用户拒绝路径不保留 claim，下一次启动不会误恢复。[R12、R14、R18、R23]

源码明确把恢复限定为 **at-least-once**：进程内协调防止同一进程并发 drain，不能防止崩溃后的外部副作用重复。恢复 sweep 假设孤儿 claim 的 owner 已死亡；managed-server 协议负责这个前提，嵌入方需要在启动时显式调用，服务本身在调用前不会自动完成扫描。[R12]

Location shutdown 的顺序是不可中断且幂等等待的 `permission.close`、`forms.close`、`rpc.close`、发布 LocationEvent.Shutdown；Instance Layer 注册相应 finalizer。Session move/delete 通过 InteractionSettlement 取消表单、拒绝权限。不过本案例没有在已读 Location shutdown 中看到 SessionExecution `awaitIdle`，生产 LocationServiceMap 也未取得，因此不能宣称 Location 关闭已等待全部执行清理。[R8—R11]

迟到结果有两类处理：进程内的新 wake 在清理后形成 successor；持久后台结果则通过恢复扫描交给父 Session。静态测试预期重启前已完成的子代理结果只唤醒父级、不重跑子级，outbox 快照可在启动时投递。[R4、R12、R18]

### 5. 审批和用户补充输入

Permission 在 Location 内保存 pending Map，每个请求由 Deferred 等待决定。重复 pending request ID 返回 AlreadyExistsError，不替换原请求；未知、重复或已结算回复返回 NotFoundError。拒绝一个请求还会拒绝同 Session、同 source messageID 的其他 pending 请求，另一 message 的请求保持 pending。`always` 可保存规则并重新评估其他 pending，但 required 等保护分支不能因此被自动解决。[R11、R22]

权限评估先处理配置 deny 和 managed policy deny，再考虑 saved policy、hook 和 unattended；无人值守时，未明确允许的 ask 转 deny。Runtime 交界只负责请求关联、决定和等待点结算，不能绕过 Tools 自身的准入和副作用语义。[R11]

Form 同样是 Location 内存状态：pending 不过期，terminal 保留 10 分钟；重复回复或对非 pending 取消返回 AlreadySettledError。等待被中断时取消表单，close 取消全部 pending。Session delete、move 和 Location close 都会进入交互结算。10 分钟是内存保留配置，不是持久恢复承诺。[R9、R10]

补充输入进入持久 inbox，而不是直接写入某个模型调用。调用方可把 pending 项从 queue 改为 steer，这会唤醒执行；改回 queue 不额外唤醒。重复 steer 已处于 steer 的项会产生冲突，取消 pending 后同一 ID 可再次准入。提升时还会合并发布期间新到的 steer，使同一边界不遗漏刚到达的补充输入。[R2、R5、R19]

### 6. 场景和失效后果

| 场景或失效 | 固定版本机制 | 后果与边界 |
| --- | --- | --- |
| 同 Session 重复提交 | message ID reconcile 与持久首次准入 | 匹配重试不重复入队；不同 payload 也保留第一次，调用方不能假定后写覆盖 |
| 同 Session 连续 steer | pendingWake 合并，promote 时并入新 steer | 减少无意义 drain；不保证每个 wake 对应一次模型调用 |
| 多 Session 并发 | 每 Session key 独立 Execution，测试预期两个 key 可同时开始 | 支持并行，但没有全局公平性、容量或 SLA 证据 |
| 慢实时消费者 | 每订阅者无界 PubSub | 不直接施加背压；积压内存风险见“推断与假设” |
| replay 与 live 交接 | replay 前订阅 wake，synced 水位，容量 1 sliding wake | 防止交接窗口漏醒；只适用于 durable log 和相应持久配置 |
| 取消中收到新输入 | 清理期 wake 形成 successor | 新准入不会因旧取消而静默丢失；等待方需 awaitIdle 覆盖 successor |
| 用户拒绝工具 | 以 user stop 结算并释放 claim | 避免下一次启动把用户终态误判为崩溃续跑 |
| 进程中断或崩溃 | 写前 claim、恢复预算、至少一次续跑 | 可发现未完成执行，但外部副作用可能重复，需相邻能力自行幂等或接管 |
| Session move/delete | 取消源 Location 的表单并拒绝权限 | 避免交互等待者悬挂；移动后新建交互不由源 Location 结算 |
| 无人值守审批 | ask 在无明确 allow 时转 deny | 避免无限等待，但策略组合仍需按配置验证 |
| 事件 payload 未持久化 | 默认 Bus 不编码不保存 payload | 实时事件可发布不等于后续可完整 replay；部署配置必须单独确认 |

### 7. 可提炼的需求方向，不是本项目已确认需求

该实现提供以下候选机制证据：分离输入持久准入、执行唤醒和 busy period 终态；以 Session ID 为串行键并允许跨键并行；用持久 inbox 区分 steer、queue 和 control；用 doorbell 与 successor 处理空闲和清理竞态；分离 volatile 实时事件与 durable replay/follow；让取消接受和清理完成具有不同等待契约；以写前 claim 支持恢复，同时公开至少一次副作用边界；让 Location 关闭结算内存审批和表单；为恢复设置持久预算，避免无限 crash loop。

是否成为本项目需求、是否需要独立 Run ID、是否采用相同事件存储和 Effect 风格，都留待专题综合与设计确认。本案例不把 OpenCode 的类型或技术栈直接转为项目接口。

### 8. 效果评价线索

固定源码提供的直接测量点包括：Event `created` 和每 aggregate seq，InboxEnqueued/Delivered，Execution Started/terminal，Step.Started 的 request dispatch 时间、FirstToken、Streamed、Ended/Failed，以及 Location services booted 的 `durationMs` 日志。它们可以构造指标，但不是已采集数据。`session.bench.ts` 未取得，因此没有本来源的基准场景或数值结果。[R8、R15、R16]

| 候选维度 | 指标定义与计算 | 对象、单位、方向 | 基线、样本、分组与汇总 | 成本与候选判定 |
| --- | --- | --- | --- | --- |
| 命令正确性 | 按 message ID 对账请求、InboxEnqueued、Delivered、cancel/conflict；统计错 Session、重复准入、拒绝后副作用 | 命令，计数，异常越低越好 | 对照无持久准入；覆盖精确重试、异 payload 同 ID、并发 prompt、queue/steer 改换，按命令类型分组后汇总 | 需命令日志和数据库检查；错路由、未授权副作用或非预期重复准入先阻断效率比较 |
| 忙碌期终态 | 每次 Started 对应 Succeeded/Failed/Interrupted 的数量；claim release 与终态原因一致性 | busy period，计数，缺失或重复终态越低越好 | 覆盖成功、失败、用户取消、shutdown、settlement 期间 wake；按原因分组 | 需关联同一 Session 的 busy period 边界；没有 Run ID 时实验要附加观察代次，不能只凭事件负载跨重启配对 |
| 事件正确性 | 在 persist 开启时按 aggregate seq 检查缺口、重复、乱序；synced 前后与生产者提交日志对账 | 事件流，计数，异常越低越好 | 对照 volatile-only；覆盖跨页 replay、replay 中提交、慢读和未知类型，按 aggregate 和事件类型分组 | 需保存原始事件与游标；只在 durable log 适用范围判定，不要求 volatile subscribe 补历史 |
| 调度等待与公平性 | 单项等待为 Delivered.created 减 Enqueued.created；idle 唤醒另测 Started.created 减触发 wake 的 Enqueued.created；报最大等待和饥饿项 | inbox 项/唤醒，ms，尾延迟和饥饿越低越好 | 对照无 steer 或单队列；固定到达率，按 steer/queue/control、Session 数和忙碌状态分组，报中位数、P95/P99、最大值 | 需统一时钟和负载生成；busy period 已开始时不能用 Started 计算后到输入等待，避免负值和错配 |
| 取消与清理 | 分别测 interrupt 接受到 Interrupted.created、到 awaitIdle 返回、到 pending interaction 清空的时间；统计 successor 和残留 | 取消请求/Session，ms 与计数，时延和残留越低越好 | 对照只中断 fiber；覆盖长 drain、终态窗口、清理期新 wake、shutdown，按阶段汇总 | 需在调用方和 finalizer 插桩；接受返回不能记作清理完成，successor 存在时不能提前记 idle |
| 恢复一致性 | 启动前后 claim、resume_attempts、恢复 notice、父级通知和外部副作用标记对账；统计误恢复、漏恢复和重复副作用 | Session/Job/工具调用，计数，误恢复和漏恢复越低越好 | 对照无恢复扫描；在 claim 后、notice 后、drain 中、终态提交前后注入故障，按恢复次数分组 | 需可控故障和副作用日志；至少一次语义下重复副作用必须分类，不能一律记为实现错误，也不能忽略 |
| 审批与补充输入路由 | 请求、有效回复、重复/未知回复、同批 sibling 拒绝、取消清理计数；回复到等待者唤醒时延 | Permission/Form/inbox 项，计数与 ms，误唤醒和悬挂越低越好 | 对照只按 Session 路由；覆盖同 ID、跨 Session、同 message 多请求、move/delete/close，按交互类型分组 | 需可控 Deferred 和事件观察；先验证零误唤醒、零非预期悬挂，再比较时延 |
| Runtime 附加成本 | 有无持久事件、inbox、claim 和恢复扫描时的 CPU、内存、队列积压与时延差；Location 启动可单测 durationMs | Session/事件流，ms、字节、CPU 时间，开销越低越好 | 相同模型和工具脚本 A/B，按事件量、pending 数、Session 数分组，报告分布和峰值 | 测量会改变调度与持久化；必须同时报告实时队列积压和数据库成本，不能只报平均任务时延 |

候选评价顺序是先检查命令、终态、事件和清理正确性，再比较调度时延、资源开销和下游任务结果。正确性门槛可设为零错路由、零非预期重复终态、零无法解释的 durable seq 异常，以及各关闭路径达到其契约规定的清理状态；具体数值阈值需由后续评价设计确定。上述规则均未执行，不构成本项目的量化保证。

## 技术方案系统分析

### 实现定位与分层

```text
Composition Root / server routes
  -> Session 服务：Session 句柄、命令外观、持久输入准入
    -> SessionInbox：pending 项、delivery、提升和事件投影
    -> SessionExecution：写前 claim、busy period 终态、恢复入口
      -> SessionRunCoordinator：按 Session ID 串行、跨键并行、wake 与取消
        -> Instance.Service.provide(session)：选择 Location 能力图
          -> SessionRunner.drain：从持久历史执行一段局部控制循环
            -> Model / Tools / Context / Permission 等相邻能力
    -> Bus：durable 事实事件与 volatile 实时事件
  -> SessionRestart：孤儿 claim、后台结果和恢复预算
```

`server/routes.ts` 是组合入口，不是核心调度器。SessionExecution 是持久执行协调层，SessionRunner 是局部执行交界，SessionRunCoordinator 则只负责进程内键控生命周期。三层名称相近，但职责不能合并。[R2—R8、R12、R24]

### 端到端命令事件流

```text
调用方 prompt / synthetic
  -> get + requireOpen + admission.reconcile
     [匹配重试返回第一次，冲突报错]
  -> SessionPrompt.prepare
  -> 提交 staged revert，admission.admit
     [InboxEnqueued = 持久准入]
  -> execution.wake（resume 默认开启）
     [onAccepted 只表示接受交接]
  -> SessionRunCoordinator 在 idle 时创建 busy period
  -> started hook：Execution.Started + store.claim 同一提交
     [执行已开始]
  -> store.get -> instances.provide(session) -> SessionRunner.drain
       -> 按 Position 与 Reach 从 inbox 提升 steer/queue/control
       -> 模型与工具执行需要审批时，Permission/Form 注册 Deferred
       <- reply 唤醒对应等待点；拒绝或 close 使其失败/取消
       -> Step/Tool/Text 等 durable 或 ephemeral 事件经 Bus 发布
  -> drain 完成；有 pending wake 则后续 drain，否则进入 settle
     [清理期新 wake 可产生 successor]
  -> 成功/失败/用户取消：终态并释放 claim
     shutdown：Interrupted(shutdown)，保留 claim
  -> awaitIdle 等 busy period 与 successor 全部结算
  -> 下次启动由显式 resumeSuspendedSessions 扫描孤儿 claim
```

[R2—R7、R9—R19]

### 状态与事实持有

| 状态或事实 | 持有者 | 生命周期与可观察边界 |
| --- | --- | --- |
| Session、parent、Location、claim、resume count | SessionStore / Session 表 | 跨执行持久；claim 只表达未完成执行意图，不保存全部运行上下文 |
| pending 输入与 delivery | SessionInbox 事件投影和 pending 表 | Enqueued 后存在，Delivered 或 Cancelled 后删除；按 enqueued_seq 排序 |
| 活动 busy period、pendingWake、stopping | SessionRunCoordinator 内存 Map | idle settle 删除；successor 可接替；进程崩溃后不直接恢复内存结构 |
| Location 能力图与 finalizer | Instance 及 Location 服务组合 | 由 Location ref 构造；生产缓存算法未读 |
| Permission/Form 等待者 | Location 内存 Map/Cache 与 Deferred | reply、reject、cancel、close 结算；不自动跨进程恢复 |
| durable 事件与 aggregate seq | Bus 事务、事件序号和可选 EventTable | 提交后可 replay/follow；payload 是否落表取决于配置 |
| ephemeral delta/progress | 实时 PubSub | 只供在线观察，不是后续 replay 的完整事实源 |
| 后台工作与结果 | Job、后代 claim、outbox 和 synthetic inbox | 恢复时合并 outstanding，已保存结果可通知父级而不重跑子级 |

[R3—R16、R18]

### 调度、审批和终态的关键策略

- **串行键与门铃分离**：输入逐条持久化，执行唤醒却可合并。这样既能保留输入事实，又避免每个 wake 都启动一次 drain；代价是调用方不能以 wake 次数推断工作量。[R4、R5]
- **Reach 限制输入边界**：继续中的 turn 不取 queued 下一轮输入，steer 和 control 各有可达范围。这把“补充当前工作”和“排下一轮”变成不同语义，而不是依赖客户端延时发送。[R5、R6、R20]
- **Busy period 终态**：多个 drain 共用一个 Started/terminal，减少每次唤醒都制造运行终态的噪声；代价是缺少独立 Run ID 时，跨重启和跨 busy period 的精确关联需要额外代次信息。[R3、R4、R15]
- **接受与结算分离**：interrupt 先确认接受，awaitIdle 再等清理和 successor，避免把长清理阻塞塞进取消接受返回；调用方必须理解两个等待点。[R3、R4、R17]
- **写前 claim 与恢复预算**：先记录执行意图再工作，shutdown 保留、终态释放；持久计数限制重复恢复。它解决孤儿执行发现和 crash loop，不解决任意外部副作用精确一次。[R3、R12、R14、R18]
- **交互 Location 化**：权限和表单跟随 Location 关闭，Session move/delete 主动结算等待者；这样避免内存等待悬挂，但与持久 inbox/claim 的恢复语义不同。[R9—R11]

### 方案如何解决问题

持久准入和 Session 键控执行共同维持请求一致性：输入先成为可重读事实，协调器再决定何时处理，重复 ID 不会重复入队。doorbell 和 successor 处理“刚检查完空闲又来输入”以及“取消清理中又来输入”两个容易丢失的窗口。durable seq、synced 和 replay 前订阅 wake 则处理事件历史与实时交接，而不是把实时 PubSub 当作完整日志。[R4、R5、R7、R21]

取消、拒绝和 shutdown 使用不同 claim 结果，避免把用户已经结束的 turn 在下次启动时误恢复。审批与表单按请求 ID 和 Location 结算，补充输入按 Session inbox 排序，三者没有共用一个不区分类型的等待通道。[R9—R12、R18、R23]

### 代价、替代路径与边界

这套结构引入多种必须同时理解的状态：持久 pending、内存 busy period、doorbell、Location 交互、durable event、claim 和 Job。它们分别解决不同问题，但也增加观察和测试成本。特别是 busy period 没有公开 Run ID，Event seq 又只在 aggregate 内有序，跨 Session 或跨重启性能分析需要额外关联信息。[R3—R7、R12、R15]

无界实时队列把可靠性压力转移给 durable log 和消费者选择；容量 1 sliding wake 只减少唤醒积压，不限制实时事件队列。持久化和投影同事务提高事实一致性，却把数据库写入放在事件提交关键路径。Location 能力图提供替换和组合灵活性，但生产缓存、逐出和完整关闭组合因 Blob 缺失仍未核实。[R7、R8、R24]

可独立借鉴的是准入/唤醒/终态分层、Session 键控串行、取消接受与清理等待分离、恢复至少一次边界和交互结算顺序。是否采用 Effect Layer、事件溯源、无界 PubSub、相同 inbox 规则或不设 Run ID，则是项目特定选择，不是由这些问题必然推出的方案。

## 推断与假设

以下内容是调研推断，不是 OpenCode 的运行承诺：

1. **慢实时消费者可能增加内存占用。** 依据是实时和 typed PubSub 均无界，且没有对应容量拒绝或丢弃策略。未测量积压增长速度、内存上限或 OOM 条件。[R7]
2. **busy period 可作为 Run 抽象的对照，但不宜直接复用。** 它具有开始、终态和取消清理边界，却可由多个输入和 drain 延续，且 durable 事件没有独立 Run ID。后续设计若要稳定 Run 关联，需要另证标识和基数。[R3、R4、R15]
3. **持久 inbox 有利于崩溃后保留未处理输入，但不等于所有输入都会自动续跑。** 是否处理还受 claim、Position、Reach、queue/steer 和显式恢复扫描约束。[R5、R6、R12、R18]
4. **跨 Session 并行不推出公平性或无限容量。** 两个 key 可同时执行的静态测试只证明协调器没有强制全局单槽；公平调度、资源限额和负载下行为需要部署配置与受控实验。[R4、R17]
5. **生产事件 replay 能力取决于配置。** 核心默认不保存 payload，server 留有配置入口，但生产默认值未读。评价或设计不能把 durable 类型标记等同于所有部署都有完整事件正文。[R7、R21、R24]

## 失败、差异与限制

1. 本地 partial clone 中多份固定 Blob 未物化。初次 `packages/core/README.md` 读取触发 lazy fetch，出现 HTTP/2 framing 和 Blob fetch 错误；后续固定 Git 读取均设置 `GIT_NO_LAZY_FETCH=1`。缺失文件包括上层 `session.ts`、Location 组合文件、`server/options.ts`、`session.bench.ts` 和直接 specs。
2. 对同一官方 raw 仓库、同一 SHA 的静态正文补取均以 `curl: (35) Recv failure: Connection reset by peer` 失败；WebFetch 也因无法验证 raw.githubusercontent.com 而失败。未改用其他版本、镜像或新增来源。
3. 一次跨 core/server 的广泛 `git grep` 产生大量 missing Blob 错误，不能视为完整搜索证据。后续行为结论均回到已成功读取的固定版本正文；搜索摘要只用于定位。
4. `restart.ts` 实读 100—329、620—911 行，不是全文；未读区段可能包含其他恢复辅助细节。`store.ts` 只读 claim 相关区段，未展开 Session 存储算法。
5. 未读生产 LocationServiceMap、上层公共 Session 组合、server options、性能基准和官方 specs，受影响的是完整公共外观、生产缓存与关闭组合、持久化默认值、基准场景和官方设计解释。核心执行链仍有直接源码与测试支撑，但这些缺口不能被案例完成状态掩盖。
6. 未运行任何第三方代码或测试。公平性、慢消费者、取消与清理时延、恢复副作用、资源容量和性能开销均没有运行证据。
7. server 只读组合文件，未展开事件传输、认证、多客户端、断线重连和外部协议；不能把 Bus 的事件发布写成可靠外部传输。

## 范围变化与停止

没有新增来源、资料类别或研究问题。补充正文请求仍属于同一 OpenCode 官方来源、同一固定提交和原计划资料类型，且全部失败，因此没有形成额外正文证据。补充测试 SHA 未使用。

固定树核对、主要执行链、直接测试静态预期和候选评价测量点已完成。继续读取同类 Session/Runner 内部细节不会替代缺失的生产组合与官方文档，故按研究计划的“关键资料无法取得时保留明确缺口”条件停止。本案例只完成 OpenCode 单来源的本次定向取证，不表示整个来源完整覆盖，不表示 Topic 已进入调研审查或设计。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制及其边界如下：

1. **分离命令持久准入、执行唤醒、Started 和 busy period 终态**，避免用一个提交返回值兼作完成通知；见[端到端命令事件流](#端到端命令事件流)。
2. **以 Session ID 为串行键，允许不同键并行**，同时把公平性、全局容量和背压留作独立策略；见[能力组合和调度](#2-能力组合和调度)。
3. **用持久 inbox 区分 steer、queue、control，并用 doorbell 合并执行唤醒**，兼顾运行中补充输入和下一轮排队；见[调度、审批和终态的关键策略](#调度审批和终态的关键策略)。
4. **明确 volatile subscribe 与 durable replay/follow 的差异**，以 aggregate seq 和 synced 水位支持可核对的观察，但不宣称可靠外部传输；见[命令和事件的可观察语义](#3-命令和事件的可观察语义)。
5. **把 interrupt 接受、执行终态和 awaitIdle 清理完成分开**，并处理清理期新输入和 successor；见[失败、取消、关闭和恢复的一致性](#4-失败取消关闭和恢复的一致性)。
6. **用写前 claim 发现未完成执行，shutdown 保留、正常终态释放，并设置恢复预算**；恢复只提供至少一次语义，外部副作用需另行处理；同上及[状态与事实持有](#状态与事实持有)。
7. **按 Location 结算内存 Permission/Form，按 Session inbox 路由补充输入**，不混淆内存等待点和持久执行恢复；见[审批和用户补充输入](#5-审批和用户补充输入)。
8. **效果评价先验证命令、事件、终态和清理，再比较时延与资源开销**，并针对没有独立 Run ID、持久化可配置和无界实时队列设计额外观察；见[效果评价线索](#8-效果评价线索)。

这些机制是后续综合的证据，不是本项目已确认的公共接口或最终设计。
