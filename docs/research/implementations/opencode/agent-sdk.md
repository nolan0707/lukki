# OpenCode Agent SDK 案例研究

## 基本信息

- 项目名称：OpenCode
- 仓库地址：https://github.com/anomalyco/opencode
- 许可证：MIT License，[固定版本许可证](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE)
- commit SHA：`ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`
- 固定树：`0c41781009f0834baf82ba108a8c2e91a8dc29a9`；提交时间 `2026-12-04T10:00:53-05:00`
- 调研日期：2026-12-11
- 关联 Topic 与研究计划：[AGENT-006 Agent SDK 需求调研](../../../topics/AGENT-006-SDK-REQUIREMENTS/00-research-plan.md)
- source_id：`opencode`
- 状态：已完成本次固定版本路径核对和定向选读，保留明确缺口；不表示整个 OpenCode 来源已覆盖，也不代替 Topic 权威状态

## 研究问题与范围

本案例回答研究计划的八个问题，重点还原远程客户端、进程内 SDK、由 SDK 管理本地服务三种形态，以及客户端创建、Session 关联、输入准入、事件订阅、错误、取消、恢复、关闭、类型生成和 Server 转换边界。允许资料为固定版本源码、测试源码和仓库内官方文档。

主提交中的 `@opencode/sdk`、`@opencode/client`、`@opencode/protocol`、`@opencode/server` 版本均为 `2.4.4`。本案例只读取解释 SDK 公共契约所需的 Server 和 Core 交界，不展开完整 Server、认证、部署、Loop、Session 存储或 Provider 算法。事件流的局部游标和持久日志机制不得提升为完整断线重连、恰好一次或自动恢复保证。

## 来源与永久链接

除特别说明外，本文链接全部固定到 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`。搜索只用于定位，行为结论来自实际读取的正文。测试中的断言只记为静态测试预期，不表示测试已经运行或通过。

核心证据入口：

- [SDK README](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/README.md)
- [SDK 公共入口](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/opencode.ts)
- [进程内宿主](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/internal/host.ts)
- [远程 Promise 客户端](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/generated/client.ts#L388-L535)
- [共享事件订阅](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/shared-events.ts)
- [Session 协议](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/session.ts)
- [事件协议](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/event.ts)
- [Server Session 转换](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/session.ts)
- [Server 事件转换](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/event-feed.ts)

本地 partial clone 能读取固定提交和目录树，但多份 SDK 文件 Blob 未物化。正文优先从同一官方 GitHub API、同一 SHA 补读；API 返回的首份 SDK manifest 同时核对到主树 Blob ID `148104a63bba927618a815f24af69668bc3a0927`。`raw.githubusercontent.com` 和 GitHub 页面请求被连接重置，未改用其他版本、镜像或新增来源。

## 资料发现与覆盖记录

- 覆盖方式：固定版本路径核对。
- 固定版本目录或树清单：2026-12-11 核对根树、`packages/`、`docs/`、`packages/sdk/`、`packages/client/`、`packages/protocol/`、`packages/server/` 及其 `src/`、`test/`，另核对 SDK 的 `src/internal/`、`src/effect/`，client 的 `src/promise/`、`src/effect/`、`src/solid/` 和生成目录，protocol 的 `src/groups/`，server 的 `src/handlers/`。根树还出现 `sdks/`，继续核对后只有 `sdks/vscode/`。
- 目录结论：主提交的根树没有 `docs/`，这不是 Blob 缺失。`docs/` 因而不存在可采用的仓库内文档；实际官方说明来自固定版本的包 README。
- 本地检出限制：工作区当前检出补充提交 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd`，且没有这些包的工作文件。本文没有把这个检出当作主版本行为证据。
- 补充测试版本：主提交的 SDK、client、protocol 测试树未物化，确有补充直接测试的必要，因此尝试读取已登记补充提交的对应测试。这些 Blob 同样未取得；没有读到正文，也没有用补充提交替代主版本行为证据。

| 候选资料或资料类别 | 对应计划内问题 | 采用 / 排除 | 理由、实际阅读位置或未读边界 |
| --- | --- | --- | --- |
| `packages/sdk/package.json`、`README.md` | 1、2、4、5、6、8 | 采用 | 包版本、导出、依赖、进程内示例、配置、插件实例和关闭；R1、R2 |
| `sdk/src/index.ts`、`contracts.ts`、`opencode.ts` | 1、2、4、5 | 采用 | 公共导出、Schema 类型、CreateOptions、别名、关闭和 asyncDispose；R3 |
| `sdk/src/internal/promise.ts`、`host.ts`、`fetch.ts` | 1—6 | 采用 | 同一客户端外观、内存路由、默认数据库、请求取消、关闭和资源所有权；R4—R6 |
| `sdk/src/internal/instances.ts`、Effect 和 Workerd 实现 | 2、4、6 | 排除并留缺口 | 固定树已发现但正文未取得；实例缓存、Effect 转换和 Workerd 生命周期的实现结论只采用 README，不从名称补造 |
| SDK 的 `embedded`、`transport`、`request-retention`、`promise`、`instances-*`、`contract-identity`、`import-boundaries` 等测试 | 2—6、8 | 排除并留缺口 | 主提交与必要的补充提交均未取得 Blob；没有声称读过或直接验证这些预期 |
| `packages/client/package.json`、`README.md` | 1、4、5 | 采用 | 客户端分层、生成来源、依赖裁剪、Effect 示例和生成一致性命令；R7 |
| `client/src/promise/` 的入口、工厂、API 类型和 RPC | 1—4 | 采用 | 客户端组合、公开对象、请求选项、RPC 调用与事件选择；R8、R12、R13 |
| `client/src/promise/generated/` | 2—5 | 采用（定向） | 生成方法、结构类型、HTTP/SSE、错误与废弃别名；不是生成目录全文覆盖；R9—R11 |
| `client/src/shared-events.ts` | 2、3、5、6 | 采用 | 共享底层流、每订阅者过滤、容量、取消和结束；R12 |
| `client/src/promise/service.ts` 及 `service.ts` 类型交界 | 1、4、6 | 采用 | 本地服务发现、确保、替换和停止；版本比较算法未读；R14 |
| client 的 Effect、Solid 实现和 PTY 专用传输 | 1、2、4 | 排除并留缺口 | README 提供 Effect 公共契约；实现未读。Solid 属 UI 状态适配，PTY 属专用传输，不展开 |
| client 的 `promise`、`shared-events`、`service-*`、`deprecated-aliases`、生成一致性等测试 | 2—6、8 | 排除并留缺口 | 固定 Blob 未取得；不把测试文件名当成已验证行为 |
| `protocol/package.json`、`src/errors.ts` | 4、5 | 采用 | 协议包分发、结构化错误和 HTTP 状态；R1、R15 |
| `protocol/src/groups/session.ts`、`event.ts`、`server.ts` | 1—4、6 | 采用（定向于 Session） | 公共 Session、事件、日志、等待、中断、版本与能力发现；R16—R18 |
| protocol 的 `openapi.json`、生成脚本和其他业务组 | 4、5 | 排除 | 生成文件与已读端点重复；完整协议和生成器算法超出本案例需要，未声称覆盖 |
| protocol 的 `event`、`session-cursor`、`openapi-*` 等测试 | 3—5、8 | 排除并留缺口 | 固定 Blob 未取得；游标和兼容检查没有直接测试正文证据 |
| `server/src/routes.ts` | 1、2、4 | 采用（限组合边界） | 嵌入路由、无监听器、无默认 Basic auth、应用服务和中间件组合；R19 |
| `server/src/handlers/session.ts`、`session-error.ts` | 2—4、6 | 采用 | 外部 DTO 到核心 Session 的转换、错误映射、等待、中断和日志入口；R20、R21 |
| `server/src/handlers/event.ts`、`event-feed.ts` | 2、3、6 | 采用 | SSE 首帧、心跳、事件筛选、编码、每订阅者队列和溢出；R22、R23 |
| `server/src/server-info.ts`、`fetch.ts` 和 Server 直接测试 | 1、3、4、6、8 | 排除并留缺口 | 固定 Blob 未取得；版本信息生产填充、内存 HTTP 细节和静态测试预期未覆盖 |
| `core/src/session/session.ts`、`core/test/session-prompt.test.ts` 直接区段 | 2、3、6、8 | 采用（限 SDK 交界） | 持久准入、唤醒、等待、中断及 durable log 静态预期；不展开 Loop 或存储算法；R24、R25 |
| 上层 `core/src/session.ts` | 2、3 | 排除并留缺口 | 固定 Blob 未取得，Server 上层 Session 服务到低层外观的完整委托链未读 |
| `sdks/vscode/` | 非本案例 SDK 主线 | 排除 | 固定树显示为 VS Code 扩展包，未据此推断通用 SDK 能力 |
| 完整认证、部署、多租户、Provider、Loop、Tools 和 Session 存储 | 非目标 | 排除 | 只保留解释 SDK 交界所需的证据 |

## 术语与阅读约定

- **Promise / Effect**：Promise 入口返回 JavaScript Promise 和 `AsyncIterable`；Effect 入口使用 Effect 程序的依赖、错误和资源作用域。这里说的是两套调用风格，不是两种 Agent 执行语义。
- **Client**：`@opencode/client` 中的远程客户端。Promise 根入口使用 `fetch`，不依赖 Core 或 Effect 运行时；Effect 入口消费 canonical decoded values，即经 Schema 解码的规范领域值。
- **Embedded host**：`@opencode/sdk` 创建的进程内宿主。它在内存中执行 Server 已组装的路由，不打开监听器，也不增加网络跳转，但仍复用客户端与协议外观。
- **Local background service**：由 `@opencode/client/service` 查找、启动、替换或停止的本地后台服务。它是进程管理能力，不等于进程内宿主。
- **Session**：Agent 会话及其持久历史的外部标识。公共操作以 `sessionID` 关联，SDK 还为它提供 `sessions` 别名。
- **Inbox item**：Session 的待处理输入项。`prompt` 返回 `SessionInbox.User`，表示输入已经入队，不表示 Agent 已完成。
- **Execution**：协议中的 `session.execution.*` 执行事件。已读事件只有 `sessionID`，没有独立 Run ID；不能直接当成其他项目的 Run 或 Turn。
- **Volatile event stream**：`/api/event` 的实时事件流。协议明确说明慢消费者会使流溢出失败，断线期间事件会遗漏。
- **Session log**：`/api/experimental/session/:sessionID/log` 的实验性持久日志，以 aggregate sequence，即会话聚合内序号，读取历史并可继续跟随实时事件。它与 volatile stream 是两条不同观察路径。
- **Admission**：输入被记录到持久 inbox 的准入点。准入、执行唤醒、开始事件、执行终态和资源清理由不同机制表达。

## 实际阅读记录

| 文件或文档 | 阅读范围 | 证据类型 | 支持的事实 |
| --- | --- | --- | --- |
| R1 [`sdk/package.json`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/package.json)、[`client/package.json`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/package.json)、[`protocol/package.json`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/package.json)、[`server/package.json`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/package.json)、[`LICENSE`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/LICENSE) | 五文件全文 | 文档事实 | 四包版本 `2.4.4`、导出、依赖、生成检查脚本和 MIT 许可证 |
| R2 [`sdk/README.md`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/README.md) | 全文 1—148 | 文档事实 | 进程内路由、Promise/Effect 一致性、示例、插件实例、持久数据库、恢复和关闭 |
| R3 [`sdk/src/index.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/index.ts)、[`contracts.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/contracts.ts)、[`opencode.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/opencode.ts) | 三文件全文 | 源码事实 | 公共类型重导出、CreateOptions、Interface、废弃别名、create/close/asyncDispose |
| R4 [`sdk/src/internal/promise.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/internal/promise.ts) | 全文 | 源码事实 | 创建宿主、以 `http://opencode.local` 和宿主 fetch 构造同一 Promise client |
| R5 [`sdk/src/internal/host.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/internal/host.ts) | 全文 | 源码事实 | 默认内存数据库、ManagedRuntime、嵌入路由、运行环境隔离、Automation 和 close |
| R6 [`sdk/src/internal/fetch.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/sdk/src/internal/fetch.ts) | 全文 | 源码事实 | 请求 AbortController、响应体跟踪、关闭时中止并等待请求、释放宿主 |
| R7 [`client/README.md`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/README.md) | 全文 | 文档事实 | 由权威 Effect HttpApi 生成、Promise/Effect 分层、规范值和生成一致性检查 |
| R8 [`client/src/promise/index.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/index.ts)、[`api.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/api.ts)、[`client.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/client.ts) | 三文件全文 | 源码事实 | 生成类型重导出、OpenCodeClient、事件共享和 RPC 组合 |
| R9 [`client/src/promise/generated/client-error.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/generated/client-error.ts) | 全文 | 源码事实 | Transport、UnexpectedStatus、UnsupportedContentType、MalformedResponse、SseEventTooLarge |
| R10 [`client/src/promise/generated/client.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/generated/client.ts#L388-L535) | 388—535、660—825、930—1018、2757—2785、3180—3335 | 源码事实 | 创建参数、请求构造、JSON/SSE、Session 方法、错误和废弃别名；不是全文覆盖 |
| R11 [`client/src/promise/generated/types.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/generated/types.ts#L3729-L3820) | 1320—1535、3650—3835 | 源码事实 | Session 输入输出、事件信封、执行事件字段和结构化错误类型 |
| R12 [`client/src/shared-events.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/shared-events.ts) | 全文 | 源码事实 | 懒启动共享连接、类型过滤、4096 项订阅者队列、abort/return 和错误结束 |
| R13 [`client/src/promise/rpc.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/rpc.ts) | 全文 | 源码事实 | 按定义生成 RPC 方法、按 `rpc.<id>.<event>` 过滤、错误扁平化和取消 |
| R14 [`client/src/promise/service.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/client/src/promise/service.ts) | 全文 | 源码事实 | discover/ensure/stop、注册文件、健康与版本检查、进程替换和 SIGTERM/SIGKILL |
| R15 [`protocol/src/errors.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/errors.ts) | 全文 | 源码事实 | TaggedError、标识字段、消息、data 和 HTTP 状态 |
| R16 [`protocol/src/groups/event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/event.ts) | 全文 | 源码事实 | `/api/event`、SSE Schema、类型过滤、server.connected 和 volatile 限制 |
| R17 [`protocol/src/groups/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/session.ts#L382-L410) | 1—225、382—414、530—543、728—775；另做符号定位 | 源码事实 | PublicSessionInfo、创建与 prompt 幂等 ID、等待、持久日志和中断语义 |
| R18 [`protocol/src/groups/server.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/protocol/src/groups/server.ts) | 全文 | 源码事实 | ServerInfo.version、可选 capabilities、`/api/info`；配对和认证部分不采用 |
| R19 [`server/src/routes.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/routes.ts#L140-L154) | 全文 | 源码事实 | createEmbeddedRoutes、无监听器、访问控制归属、服务节点和 HTTP 中间件组合 |
| R20 [`server/src/handlers/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/session.ts#L304-L343) | 全文 | 源码事实 | Session DTO 转换、核心错误到协议错误、prompt/wait/log/interrupt 入口 |
| R21 [`server/src/handlers/session-error.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/session-error.ts) | 全文 | 源码事实 | NotFound、SkillLoad 和带日志 ref 的 UnknownError 转换 |
| R22 [`server/src/handlers/event.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/handlers/event.ts) | 全文 | 源码事实 | server.connected 首帧、15 秒心跳、SSE 响应头和流结束策略 |
| R23 [`server/src/event-feed.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/server/src/event-feed.ts) | 全文 | 源码事实 | 公共事件白名单、JSON 编码、4096 容量、溢出失败和扩展事件边界 |
| R24 [`core/src/session/session.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/src/session/session.ts#L166-L210) | 全文 | 源码事实 | 低层 Session 外观的准入、wake、awaitIdle、interrupt 和 inbox 命令 |
| R25 [`core/test/session-prompt.test.ts`](https://github.com/anomalyco/opencode/blob/ba9db8e75524c7f8fa9306582dc3ca1805aec6fa/packages/core/test/session-prompt.test.ts#L905-L1026) | 905—1026，另做测试名定位 | 源码事实 | durable log 顺序与 after 游标、无 ID 重复输入和精确重试的静态预期；未运行 |

## 运行验证

未运行 OpenCode 的构建、脚本、测试、服务、示例或真实模型，也未安装工具。本任务只授权固定版本静态取证。`check:generated` 等命令只作为仓库提供的验证入口记录，不表示已经执行。R25 的断言和等待条件只是静态测试预期，不构成测试通过、事件可靠投递、取消时延、恢复一致性、容量或性能结论。没有运行输出文件。

## 对研究问题的回答

### 1. 调用方、SDK 形态与能力边界

OpenCode 在同一固定版本中提供三种入口，调用方和资源所有权不同：

| 形态 | 实际入口 | 适用调用方与职责 | 明确边界 |
| --- | --- | --- | --- |
| 远程客户端 | `OpenCode.make({ baseUrl, fetch?, headers? })`，来自 `@opencode/client` | 浏览器或 Node 等调用方通过 HTTP 使用既有 Server；Promise 根入口无 Core 和 Effect 运行时依赖 | 客户端不持有 Server 的 Session 事实；通用客户端不展开 PTY 专用传输 |
| 进程内 SDK | `await OpenCode.create()`，来自 `@opencode/sdk` | 应用在当前进程嵌入完整能力，仍调用 `sessions`、`events` 等客户端外观 | 内存执行 Server 路由，不开监听器；默认数据库为内存，嵌入方负责访问控制 |
| 本地服务管理 | `@opencode/client/service` 的 `discover`、`ensure`、`stop` | 调用方发现、复用、启动、按版本替换或停止本地后台服务 | 管理进程不是执行 Agent 的另一套 Loop；返回 Endpoint 后仍由客户端访问服务 |

`@opencode/sdk` 依赖 client、core、plugin、schema、server、util 和 Effect，因此是完整的进程内组合包；`@opencode/client` 只依赖 schema 和 protocol，Effect 与 Solid 是可选 peer dependency。协议和 Server 是外部契约及转换边界，不应与供应用调用的客户端包混为一层。[R1、R2、R4、R5、R7、R10、R14、R19]

### 2. 公共领域对象和操作契约

Promise 客户端以 `OpenCodeClient` 组织多个资源组，本案例主线使用 `session`、`event`、`permission`、`form` 和 `rpc`。进程内 SDK 复用同一外观，增加 `sessions`、`events` 别名、函数式插件注册、`close` 和 `Symbol.asyncDispose`。旧 `session`、`event` 名称以及若干旧实验方法标记为下一 minor 删除。[R3、R8、R10]

Session 是主要聚合句柄：

- `session.create` 接受可选 `id`、`parentID`、Location、metadata、Agent、Model 和权限。相同 Session ID 的重试返回既有 Session；`parentID` 建立父子关系。
- `session.prompt` 接受 `sessionID`、可选消息 `id`、文本、附件、delivery 和 `resume`。返回值是 inbox 用户项。
- `session.get/list/remove/fork/update/move` 管理会话；`session.inbox.list/cancel/update` 管理待处理输入，`delivery` 区分 `steer` 和 `queue`。
- `session.wait` 是实验接口，等待当前 Server 进程中的 Session Agent 停止；`session.interrupt` 返回 `interrupted` 布尔值，表示是否中断当前进程拥有的活动执行。
- Permission 和 Form 都有公共回复入口。Form 以 `sessionID` 和 `formID` 回复，Server 还核对其所属 Session，避免跨 Session 回复。Permission 的 `requestID` 只在生成类型和错误中定位到，参数正文未读，不展开完整契约。[R10、R15、R17、R20]

已读公共 API 没有独立 Run 对象或 Run ID。`session.execution.started/succeeded/failed/interrupted` 事件的 data 只有 `sessionID`，失败事件另有结构化错误，中断事件另有原因。因而一个 prompt 的消息 ID、一个 Session 的执行事件和一次底层忙碌期不能直接拼成通用 Run 生命周期。[R11、R17]

### 3. 调用、事件与失败的可观察语义

`prompt` 至少分成三个观察点：返回 inbox 项表示准入，默认唤醒表示交接执行，`session.execution.*` 才表示执行开始或终态。协议明确写着“返回时只是 queued，不是 Agent 完成”；调用方可等待实验性的 wait、观察执行事件，再读取消息。`resume:false` 只入队，不启动 Agent。[R17、R20、R24]

请求关联依赖调用方提供的稳定 ID，而不是自动重试：

- Session ID 支持安全创建重试。
- prompt 消息 ID 的精确重试返回第一次准入的项；跨 Session 或跨输入种类复用会冲突。R25 还给出静态预期：不提供 ID 的两次相同文本会形成不同项，精确重试即使原输入已从 pending 提升，也能从已记录消息核对。
- 通用 `RequestOptions` 只有 `signal`、`headers` 和 `onActivity`，没有自动 idempotency key 或重试策略。
- 事件有 Event ID、创建时间、可选 Location 和 durable 聚合序号；执行事件没有请求 ID。实时事件和持久日志的关联字段不能替代独立 Run 标识。[R10、R11、R16、R17、R25]

实时事件链的契约是有限且有失败出口的：

1. Server 在 `/api/event` 首帧发送 `server.connected`，之后每 15 秒发 SSE 心跳。
2. EventFeed 只接收协议认可的原生事件和 RPC 事件，按订阅类型过滤并编码为 SSE JSON。
3. Server 每订阅者队列容量为 4096，无法继续入队时以溢出错误失败该流；协议明确断线期间事件丢失。
4. Promise 客户端把 SSE 解析为 `AsyncIterable`，单个缓冲事件上限为 16 MiB，心跳只触发 `onActivity`，不产生领域事件。
5. SharedEvents 让多个订阅者共享一个底层连接，各自有 4096 项待读队列；某个订阅者超限只结束该订阅者。`types` 过滤始终保留 `server.connected`，供调用方识别连接并自行重新同步。[R10、R12、R16、R22、R23]

SharedEvents 在底层流结束或出错后结束现有订阅者，已读实现没有为旧订阅者自动重建连接的循环。新订阅可在旧连接清理后建立新连接，但这不等于自动重连或补回历史。需要历史时，实验性 Session log 提供 `after` 排他序号和 `follow:true`；R25 的静态预期覆盖按序读取以及从序号后继续。该日志只覆盖 Session durable event，不改变 `/api/event` 的 volatile 契约，也不证明所有生产配置都保存完整 payload。[R12、R16、R17、R20、R25]

传输错误可能留下未知结果。生成客户端不会自动重试；取消 `fetch` 也不等于取消 Agent。调用方要用稳定消息 ID 核对已准入事实，用独立 `session.interrupt` 请求停止执行，再等待相应终态或 wait。不能把 HTTP 请求结束、流取消和业务执行取消合并为一个状态。[R6、R10、R17、R24]

### 4. 配置、扩展、错误和版本演进

`OpenCode.create` 接受应用与 Server 配置、日志、导入的插件和按 Session 选择的实例配置。默认数据库是 `:memory:`；README 要求需要重启后恢复 Session 时配置持久 `database.path`。实例选择器由应用根据 Session metadata 生成稳定 key，并在缓存未命中时重建插件配置。README 明确它不是授权或存储隔离边界；实例实现未读，因此这里不进一步声明缓存算法。[R2、R3、R5]

错误分为两类：

- **协议声明错误**：Protocol 用 `Schema.TaggedError` 定义 `_tag`、关联标识、message、可选 data 和 HTTP 状态。Server handler 显式把核心错误映射为外部错误，例如 PromptConflict 转 409 Conflict，核心 NotFound 转 SessionNotFound；内部消息解码和快照失败只向调用方暴露日志 ref，不直接暴露内部错误细节。
- **客户端错误**：Promise 客户端用 `ClientError` 区分 Transport、UnexpectedStatus、UnsupportedContentType、MalformedResponse 和 SseEventTooLarge。声明错误响应则转为普通 Error，并保留响应字段，调用方可按 `_tag` 或 `name` 缩窄。[R9、R10、R15、R20、R21]

Promise 成功响应和 SSE 数据在已读代码中经 `JSON.parse` 后断言为生成类型，没有逐值运行 Schema 解码；Effect 文档则说明使用 Schema 的规范解码值。这是两种客户端表示的明确差异。Effect 具体转换实现未读，不推断其全部验证和错误行为。[R7、R10]

四个包共享版本 `2.4.4`，但版本策略并不只靠包号：`ServerInfo` 提供 version 和可选 capabilities，可选层级用于读取较早 Server；本地服务发现会检查 ready、compatible 和版本匹配，必要时替换服务。`matchesVersion` 的算法和生产 ServerInfo 填充未读，不能据此声称存在通用协议协商。实验接口明确可不作兼容保证，废弃别名则标注下一 minor 删除。[R1、R3、R10、R14、R17、R18]

### 5. 集成、分发和验证支持

SDK 和 client 都以公开 npm 包配置发布，入口直接指向 TypeScript 源文件，同时声明 build/pack 脚本，发布文件清单为 `dist`；构建脚本正文未读。client 的 Promise、Effect、Solid 和 service 入口分开，便于避免把 Core 或可选 UI/Effect 依赖带入 Promise 调用方。仓库提供 `generate` 和 `check:generated`，后者重新生成并用 Git diff 检查提交产物漂移；进程内 SDK 另有 `verify:package` 脚本。脚本存在只证明验证入口存在，不证明当前产物通过。[R1、R7]

最小示例覆盖两条路径：进程内 `await using` 创建宿主并创建 Session；远程 Effect 示例构造 `baseUrl`、Location 和规范 Prompt。SDK README 还给出持久数据库、按 Session 选择插件、日志和 Workerd 示例。示例均未执行。[R2、R7]

本案例没有取得 SDK、client、protocol 和 Server 的直接测试正文，因此不能声称它们已有何种测试替身、契约覆盖或回归保证。实际采用的直接测试只有 Core prompt/log 的指定区段。测试缺口是评价本来源验证能力的主要限制。[R25]

### 6. 场景和主要失效模式

| 场景或失效 | 固定版本机制 | 可观察后果与边界 |
| --- | --- | --- |
| 进程内一次性或持续调用 | 同一 OpenCode Interface，默认内存数据库 | 集成路径短；进程退出后默认不保留 Session，持久恢复须显式配置数据库 |
| 多客户端远程观察 | `/api/event` 每流有独立 Server 队列，client 可共享底层流再分发 | Server 与客户端各有 4096 项上限；任一层慢消费都可能出错，不能把共享连接当成无限缓冲 |
| 断线或底层流错误 | volatile 协议、server.connected、实验性 Session log | 实时流明确遗漏；已读 SharedEvents 不为旧订阅者自动重连，恢复要另行选择重读事实或日志 |
| 请求超时或 AbortSignal | fetch 信号、ClientError(Transport)；嵌入宿主另有请求中止和响应体取消 | 只取消调用或传输，不证明 Agent 已停止；副作用和准入结果可能仍需查询 |
| 取消业务执行 | `session.interrupt` 返回 interrupted，wait 等当前进程空闲 | 取消接受不等于全部清理完成；远程服务重启后的所有者关系未由本案例覆盖 |
| 重复提交 | 调用方提供 Session/message ID，Server 持久核对 | 精确重试可取回第一次事实；无 ID 的相同文本不是幂等请求 |
| 进程内关闭 | OwnedFetch 记录活动请求，close 中止并等待，再 dispose ManagedRuntime | close 幂等返回同一 Promise；关闭后新 fetch 拒绝，资源释放依赖宿主 Scope |
| 远程客户端结束订阅 | AbortSignal 或迭代器 return | 只结束相应订阅；已读远程 `OpenCode.make` 没有整客户端 close，服务停止由独立 service API 负责 |
| 本地服务版本错配或无响应 | ensure 检查注册与健康，可替换或终止进程 | 进程恢复不等于 Session 或事件恢复；部分替换路径明确不能保留持久终端 |
| 内部解码或快照失败 | UnknownError 带日志 ref | 外部错误避免泄露内部细节，但调用方需服务端日志才能继续诊断 |

[R2、R5、R6、R10、R12、R14、R16、R17、R20、R22—R25]

### 7. 可提炼的需求方向，不是本项目已确认需求

该来源提供的候选机制包括：分开远程客户端、进程内宿主和本地进程管理；进程内复用外部客户端外观以减少语义漂移；分开输入准入、执行等待和执行事件；要求调用方提供稳定 ID 以支持安全核对；为实时流和持久日志保留不同契约；区分传输取消、业务中断、订阅结束和宿主关闭；在 Server 集中完成内部错误到外部错误的转换；把实验能力、废弃周期、版本和能力发现显式暴露。

这些机制不能推出本项目必须采用 TypeScript、Effect、HTTP/SSE、相同包拆分或相同事件存储。是否需要 Run ID、Promise 成功值是否运行校验、哪些能力进入稳定协议，仍需专题综合和设计确认。

### 8. 效果评价线索

固定版本提供的是可构造评价的机制，不是量化结果：

| 候选维度 | 可静态定义的检查或指标 | 基线、分组与判定限制 |
| --- | --- | --- |
| 生成契约一致性 | 运行 `check:generated` 后检查生成目录差异；比较 Server API、Protocol 投影和客户端方法 | 以手工维护客户端为对照；本次未运行，也没有生成漂移计数 |
| 请求关联正确性 | 按 Session/message ID 对账重复响应、首次准入、冲突和副作用 | 分组覆盖无 ID、精确重试、跨 Session 同 ID、准入后断线；不能把重复副作用一律当作 SDK 错误 |
| 事件可诊断性 | 统计序号缺口、溢出、SSE 解析错误、server.connected 后重同步结果 | volatile 与 durable log 分开判定；不以实时流历史缺失作为实现缺陷 |
| 取消与关闭 | 分别记录请求 abort、interrupt 接受、执行终态、wait 返回和 close 完成 | 不以 HTTP 返回替代业务清理；远程和嵌入分组，具体时延阈值需另行设计 |
| 兼容与迁移 | 按旧别名、实验接口、ServerInfo version/capabilities 和服务版本匹配检查组合 | 未读版本比较算法，未做旧新组合实验，不能给出兼容率 |
| 依赖与资源成本 | 比较 Promise client 与完整 SDK 的依赖图；观察活动请求、订阅队列和宿主关闭残留 | 4096 和 16 MiB 是配置或代码上限，不是实测容量、内存或 SLA |

评价应先检查请求关联、错误转换、事件边界和关闭正确性，再比较时延、资源和下游任务结果。本案例没有开发者评价、基准、兼容性实验或下游效果数据，不能给出量化收益或阈值结论。

## 技术方案系统分析

### 实现定位与分层

```text
远程应用
  -> @opencode/client OpenCode.make
    -> 生成的 Promise 方法 / Effect 客户端
    -> Protocol 的端点、Schema 和错误契约
    -> Server handlers：外部 DTO <-> 核心 Session 服务
    -> Core 执行与事实；本案例不展开内部算法

进程内应用
  -> @opencode/sdk OpenCode.create
    -> EmbeddedHost.create：组装 createEmbeddedRoutes 和 ManagedRuntime
    -> ServerFetch + OwnedFetch：进程内请求和响应生命周期
    -> @opencode/client OpenCode.make(baseUrl=http://opencode.local, fetch=host.fetch)
    -> 与远程 Promise 客户端相同的值、错误和 AsyncIterable 外观

本地进程管理调用方
  -> @opencode/client/service discover / ensure / stop
    -> 注册文件、健康与版本探测、进程竞争者和终止
    -> 得到 Endpoint 后仍交给远程客户端
```

[R2、R4、R5、R7、R10、R14、R19、R20]

### 端到端 SDK 调用与事件、资源流

```text
OpenCode.create(options)
  -> EmbeddedHost.create
     [未传 database.path 时使用 :memory:]
  -> 构造路由、ManagedRuntime 和插件；启动 Automation
  -> OwnedFetch.make(served, runtime.dispose)
  -> OpenCode.make({ baseUrl: "http://opencode.local", fetch: host.fetch })
  -> 返回带 sessions/events 别名、close、asyncDispose 的 SDK

调用方 sessions.create / 远程 client.session.create
  -> 生成方法构造 HTTP 描述符，合并 headers 并 JSON 编码
  -> 进程内 host.fetch 或远程 fetch
  -> Protocol 解码输入；Server handler 调核心 Session 服务
  -> PublicSessionInfo 等公共 DTO 编码响应
  -> Promise 客户端检查状态、解析 JSON、剥离 data 后返回

调用方 sessions.prompt({ sessionID, id?, text, resume? })
  -> Server session.prompt -> 核心 Session 服务
  -> 低层外观核对 ID、准备并持久准入；默认 wake，resume=false 只入队
  -> 返回 SessionInbox.User = 已准入，不是执行完成
  -> 调用方观察 session.execution.* / 实验 wait / Session log
  -> 需要停止时调用 interrupt；需要结束传输时 abort，两者不可互换

事件订阅 events.subscribe({ types?, signal? })
  -> SharedEvents 在首次 next 时懒启动共享连接
  -> GET /api/event -> EventFeed.subscribe
  -> server.connected 首帧；原生/RPC 事件筛选并编码；15 秒心跳
  -> 客户端 SSE 解析 -> 每订阅者过滤和 4096 项队列
  -> return/abort 结束订阅；底层错误或溢出结束相应流
  -> 若需 Session 历史，另走实验 session.log(after, follow)

进程内 close / await using 离开作用域
  -> 拒绝新请求并中止活动请求
  -> 等待已登记请求和响应体结束
  -> ManagedRuntime.dispose 释放路由、Location 服务、fiber 和插件作用域
```

[R2、R4—R6、R10—R12、R16、R17、R19、R20、R22—R25]

### 类型、状态与事实持有者

| 类型、状态或事实 | 持有者 | 生命周期与转换边界 |
| --- | --- | --- |
| 公共 Schema 与规范领域值 | `@opencode/schema`，由 SDK contracts 和 Effect client 重导出 | Effect 调用方使用解码值；Promise 使用生成结构类型 |
| 端点、公共 DTO 和声明错误 | `@opencode/protocol` | `PublicSessionInfo` 以 `Location.PublicRef` 替换内部 Location；Server 负责编解码和错误映射 |
| Promise 请求描述符和响应类型 | client 生成目录 | 从权威 Effect HttpApi 生成；已读 Promise 路径对 JSON 只解析不运行 Schema 校验 |
| Session、消息、inbox 和执行事实 | Server 侧核心 Session 服务及其相邻存储 | 客户端只得到 DTO 和事件；上层 Session 服务与存储算法未读 |
| 客户端配置与稳定 ID | 应用调用方 | 远程客户端不替调用方生成幂等键或自动重试 |
| 共享连接、订阅者和每订阅者队列 | client `SharedEvents` | 首次读取建立，最后订阅者离开时停止；底层结束后当前连接清除 |
| Server 公共事件订阅者队列 | `EventFeed` | Scope 关闭时删除并 shutdown；溢出或编码错误使流失败 |
| 活动进程内请求与关闭 Promise | `OwnedFetch` | 请求响应体结束或取消后删除；close 中止、等待并 dispose |
| 进程内路由、插件、fiber 和 Scope | `ManagedRuntime` / EmbeddedHost | 与宿主同生命周期；不继承调用方服务、时钟和 trace |
| 本地服务注册和进程身份 | `@opencode/client/service` 与注册文件 | discover/ensure/stop 管理；不是 Session 事实的持有者 |
| 版本和可选能力 | ServerInfo / 本地服务探测 | 用于发现与匹配；没有据此证明通用协商 |

[R5、R6、R7、R10—R12、R14、R15、R17—R20、R23]

### 关键策略及归属

- **同一外观跨传输**：进程内 SDK 在宿主 fetch 上构造同一个 Promise client，而不是另写 Session 方法。这样减少远程与嵌入语义分叉；代价是嵌入调用也承担 HTTP 描述符、JSON 和声明错误的表示成本。[R2、R4、R10]
- **Schema 与生成类型分层**：Protocol 和 Effect 侧持有规范 Schema，Promise 侧保持无 Core/Effect 的结构类型。这降低客户端依赖，但已读 Promise 路径把运行时格式错误归入 JSON/content-type 等通用错误，不能提供与 Schema 解码相同的字段级保证。[R7、R10、R11、R17]
- **稳定 ID 取代盲目重试**：Session 和 prompt 把幂等核对放在持久事实上，通用客户端不自动重试。这样处理未知结果时有据可查；代价是调用方必须保存 ID，并理解无 ID 请求不具备相同语义。[R10、R17、R25]
- **实时观察与持久恢复分路**：`/api/event` 明确 volatile，Session log 才提供按序号读取。这样不会把心跳或 `server.connected` 误当成历史完整性；代价是调用方要组合两种 API，且日志仍是实验能力。[R16、R17、R22、R23、R25]
- **两层有界事件队列**：Server 和 client 各自限制 4096 项并显式失败。它避免订阅者无限积压，但慢消费者会丢失本次流服务；已读机制没有自动补回全部遗漏。[R12、R23]
- **传输取消与业务中断分开**：AbortSignal 管理请求和流，interrupt 管理 Agent。嵌入 close 还等待活动请求并释放运行时。这能表达不同资源边界；代价是调用方必须等待正确阶段，不能把任一返回值当作全局完成。[R6、R10、R17、R24]
- **Server 集中转换错误**：内部 NotFound、Conflict、Skill、Snapshot 等错误在 handler 转为协议错误，内部故障用日志 ref 关联。这样外部契约不直接泄漏内部类型；代价是部分诊断必须回到服务端日志。[R15、R20、R21]

### 方案如何解决问题

这套组合用同一 Protocol 和客户端生成链维持远程与进程内调用的一致性，再由 Server handler 把外部 DTO 和错误映射到核心服务。输入 ID 和持久准入处理“响应没收到但请求可能已保存”的未知结果；执行事件和 wait 处理“输入已经保存但尚未完成”的后续观察。两者都不需要客户端把一次 HTTP 成功误当成 Agent 终态。[R4、R10、R17、R20、R24、R25]

事件侧把实时通知、连接活动、订阅者背压和 Session 历史拆开。`server.connected` 与心跳让调用方看到连接和活动，4096 上限把慢消费变成显式错误，after 序号提供可核对的历史起点。由于 SharedEvents 没有为旧订阅者自动重连，且 Session log 是实验接口，这套机制只提供恢复所需的局部构件，不构成完整恢复方案。[R12、R16、R17、R22、R23、R25]

### 代价、替代路径与边界

同一 HTTP 外观降低维护两套 API 的成本，同时让进程内调用继承网络协议的包装、JSON 表示和外部错误模型。Promise 客户端轻量且易于跨环境使用，但成功响应缺少已读代码中的运行 Schema 校验；Effect 客户端提供更规范的值，却引入 Effect 依赖和不同输入表示。是否接受这种差异，是公共契约选择，不是生成器自然保证。[R1、R2、R7、R10]

Session 中心模型减少公共对象数量，但缺少独立 Run ID 会增加多次执行、并发调用方和跨重启对账的难度。事件有聚合序号，不等于全局总序；prompt 有消息 ID，不等于执行 ID。后续设计若需要稳定 Run 外观，必须另证标识、基数和终态语义。[R11、R16、R17]

本地服务管理把进程发现、健康检查和版本替换从远程请求中独立出来，可复用于长时间运行的桌面或终端场景。它也引入注册文件、进程竞争者、PID 终止和终端交接等部署状态。本案例只读 Promise service 主文件，没有把这些机制概括成完整高可用或跨机器恢复。[R14]

## 推断与假设

以下内容是调研推断，不是 OpenCode 的运行承诺：

1. **进程内复用客户端可能降低远程与嵌入的契约漂移。** 依据是二者使用同一个 `OpenCode.make` 和生成类型；未运行等价性测试，也没有读取 Effect 的全部转换实现。[R4、R7]
2. **缺少 Run ID 会增加精确执行对账成本。** 依据是 prompt 返回 inbox 项，执行事件只有 Session ID；实际影响取决于一个 Session 的执行串行规则和调用方场景，完整上层服务未读。[R11、R17]
3. **Promise 的字段级响应错误可能较难诊断。** 依据是已读成功路径使用 JSON.parse 和类型断言，MalformedResponse 主要覆盖解析和内容类型；这只是一种可能，未测量实际错误率或诊断时间。[R9、R10]
4. **有界队列把可靠性责任转移给恢复策略。** 4096 上限可限制单订阅者待读积压，但溢出会结束流；内存降低幅度、溢出频率和恢复成本均未测量。[R12、R23]
5. **持久 Session log 可作为重同步构件，但不能假设所有事件都可取回。** 它只覆盖 Session durable event，且为实验接口；生产持久化配置、payload 完整性和跨进程所有者语义需另行核对。[R16、R17、R20、R25]

## 失败、差异与限制

1. 本地 partial clone 的 SDK、client、protocol 和多份测试 Blob 未物化。`GIT_NO_LAZY_FETCH=1` 下读取返回 `bad object`；工作区也没有这些包的实际文件。根树和目录树可读不等于 Blob 已取得。
2. 同一官方 raw 仓库和 GitHub 页面的正文请求出现 `Recv failure: Connection reset by peer`，WebFetch 也无法验证域名。改用同一官方 GitHub API 后取得主要正文，但匿名 core 额度随后耗尽，后续请求为 403。本机没有 `gh`，未安装工具或使用镜像。
3. 因主版本直接测试未取得，确有补充测试的必要；对补充提交 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 的 SDK/client/Server 测试读取仍全部失败。没有采用其正文，也没有把它作为主版本行为证据。
4. 实际采用的测试只有 `core/test/session-prompt.test.ts` 的 905—1026 行和定位结果。SDK 的 transport/close/request retention、client 的 Promise/SharedEvents/reconnect、Protocol 的 OpenAPI/事件以及 Server 的 event-feed/SSE 测试均保留缺口。
5. `core/src/session.ts`、`server/src/server-info.ts`、`server/src/fetch.ts`、SDK 的实例实现、Effect/Workerd 实现和生成脚本未读。受影响的是上层 Session 委托、生产版本信息、进程内 HTTP 细节、实例缓存、Effect 转换和生成器内部算法。
6. 生成的 client/types 只读本案例列出的区段，不是全部标准 HTTP 组或全部事件字段的覆盖。Protocol Session 也为定向阅读；完整 Server、认证、部署和相邻能力属于非目标。
7. 未运行任何第三方代码或测试。生成产物一致性、示例可用性、跨版本组合、断线重连、取消时延、关闭残留、事件容量和性能均没有运行证据。
8. 既有 Runtime 案例只用于定位。本案例的 SDK 结论来自上述重新读取的固定版本正文，没有继承其来源覆盖或运行结论。

## 范围变化与停止

没有新增来源、资料类别或研究问题。根树筛查发现 `sdks/vscode/` 后只核对目录并排除扩展包；主树没有 `docs/`。同一官方 API 补读仍属于已确认来源和资料类型。补充提交只在主版本直接测试无法取得时尝试，未形成正文证据。

固定根树、计划要求的 `packages/` 与 `docs/` 路径、SDK/client/protocol/server 直接候选树均已核对，三种 SDK 形态及主要调用、事件、错误和关闭链已有直接源码支撑。继续阅读同类业务端点不会替代缺失的直接测试、Effect 实现和生成器证据，故按“关键资料无法取得时保留明确缺口”停止。本案例只完成 OpenCode 单来源的本次定向取证，不表示整个来源完整覆盖，不表示 Topic 已进入调研审查或设计。

## 汇入专题的结论

可供 `01-research.md` 综合的候选机制及边界如下：

1. **把远程客户端、进程内宿主和本地进程管理分为三种入口**，分别说明传输、资源所有权和部署责任；见[调用方、SDK 形态与能力边界](#1-调用方sdk-形态与能力边界)。
2. **进程内宿主复用远程客户端外观和 Protocol**，由 Server handler 集中转换公共 DTO 与错误，避免另建一套 Agent 调度器；见[实现定位与分层](#实现定位与分层)。
3. **区分输入持久准入、执行唤醒、执行事件、等待和消息读取**，不以 prompt 返回代表 Agent 完成；见[端到端 SDK 调用与事件、资源流](#端到端-sdk-调用与事件资源流)。
4. **让调用方提供稳定 Session/message ID 核对未知结果**，通用客户端不盲目自动重试；无 ID 的相同文本不是幂等请求；见[调用、事件与失败的可观察语义](#3-调用事件与失败的可观察语义)。
5. **分别表达 volatile 实时流和 durable Session log**，公开容量、溢出、序号和实验性边界，不把 server.connected 或心跳写成可靠重连；同上。
6. **分开传输取消、业务中断、订阅结束、宿主关闭和服务停止**，为每类操作规定可观察完成点；见[场景和主要失效模式](#6-场景和主要失效模式)。
7. **区分 Promise 结构类型与 Effect 规范解码值**，明确生成产物、运行校验和依赖裁剪的差异；见[配置、扩展、错误和版本演进](#4-配置扩展错误和版本演进)及[类型、状态与事实持有者](#类型状态与事实持有者)。
8. **把实验能力、废弃周期、Server 版本和可选能力纳入兼容策略**，但不从本地版本匹配推出通用协议协商；见[配置、扩展、错误和版本演进](#4-配置扩展错误和版本演进)。
9. **评价先检查请求关联、事件、错误和关闭正确性，再比较成本与下游结果**；本来源没有量化效果，直接测试缺口必须进入评价限定；见[效果评价线索](#8-效果评价线索)。

这些机制是后续综合的证据，不是本项目已确认的公共接口或最终设计。
