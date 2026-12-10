# ADR-0003：通过 AgentRuntime 支持多种接入端

- 状态：Accepted
- 日期：2026-12-02

## 背景

项目未来可能接入 CLI、Web、桌面端和手机端。如果 CLI 直接操作 Loop 内部对象，后续接入端会被迫复制运行管理、审批和事件处理逻辑。

不同客户端还需要不同的传输和交互方式，核心能力不应依赖其中任何一种。

## 决策

在 `agent-runtime` 中提供前端无关的 `AgentRuntime` 外观。概念上的职责包括：

- 提交和取消任务；
- 查询运行状态；
- 订阅运行事件；
- 提交工具审批和用户补充输入；
- 管理运行实例生命周期。

CLI 在进程内调用 Runtime。Web 和手机端默认通过未来的 `agent-server` 与版本化外部协议访问 Runtime。桌面端可以复用服务端协议，只有明确的本地需求才考虑嵌入 Rust。

CLI、Server 和未来的其他应用入口都是 Composition Root。

## 命名说明

2026-12-10 将原 `AgentHost` 统一更名为 `AgentRuntime`。新名称与 `agent-runtime` Crate 和 Agent Runtime 专题一致，直接表达完整 Agent 运行能力，避免 Host 被理解为插件宿主、容器宿主或网络主机。

这里的 Runtime 指应用层的运行协调和生命周期管理，不是语言运行时、Tokio 等异步运行时或部署平台。此次更名不改变职责、依赖方向和接入边界。

## 核心约束

Core、Model、Tools、Session、Context 和 Loop 不得：

- 读取 stdin 或直接打印 stdout；
- 弹出终端审批；
- 调用 `process::exit()`；
- 使用 CLI 参数或 HTTP 类型作为领域契约。

运行命令和事件需要明确的 Session、Run 和请求标识。外部重试所需的幂等语义、事件序号和断线恢复策略在 Server 专题中设计。

## 内外协议分离

内部领域类型不直接作为外部协议。Server 负责：

- 外部 DTO 与内部类型转换；
- 协议版本兼容；
- 认证、授权和限流；
- SSE 或 WebSocket 连接管理；
- 外部错误映射。

Web 和手机端依据公开协议接入，不依赖 Rust 内部 Crate。当前不提前创建 `agent-server`、协议文件或客户端 SDK。

## 影响

CLI 是 Runtime 的第一种接入方式，也是验证核心是否前端无关的测试消费者。新增 Web 接入时，理想情况是 Core、Model、Tools、Session、Context 和 Loop 不需要修改。

Runtime 的公共签名尚未定稿。它需要与 Session、Loop 的专题一起设计，避免把传输细节或过多内部状态暴露给接入端。

初期不同时实现 SSE 和 WebSocket，不引入 FFI，也不为每种客户端建立独立业务层。

## 重新审视的条件

- 出现必须在设备本地运行模型的明确需求；
- 单一 Runtime 无法表达不同接入端共有的大部分用例；
- Runtime 开始承担过多的应用编排，确有独立应用服务层的必要；
- 多用户、多租户或水平扩展要求改变运行状态边界。
