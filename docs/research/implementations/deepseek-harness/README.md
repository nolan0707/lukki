# DeepSeek Harness 案例

## 研究信息

- 仓库：[deepseek-ai/deepseek-harness](https://github.com/deepseek-ai/deepseek-harness)
- 固定版本：[`841f76d3c51966375ebed9b25512ebce4ac02079`](https://github.com/deepseek-ai/deepseek-harness/tree/841f76d3c51966375ebed9b25512ebce4ac02079)
- 调研日期：2026-12-02
- 当前状态：初步官方文档调研

本次只阅读并核对了官方 Cordis 入门和架构文档，没有完成源码逐行分析、构建运行或性能评测。下面的结论据此限定范围。

## 已阅读资料

1. [Cordis 入门](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/cordis-primer.zh.md)
2. [DeepSeek Harness 架构](https://github.com/deepseek-ai/deepseek-harness/blob/841f76d3c51966375ebed9b25512ebce4ac02079/docs/architecture.zh.md)

## 官方文档中的实现事实

Cordis 以 vendor 方式引入 DeepSeek Harness。文档列出五个核心概念：

- 插件是实现 Service 的对象；
- Context 是服务容器，其他插件通过服务键查找能力；
- 插件通过 `inject` 声明依赖，并等待所需服务就绪；
- 服务通过类型化事件通信；
- 注册属于可逆副作用，reload 和 teardown 时可以撤销。

文档列出 `emit`、`waterfall`、`parallel`、`serial`、`bail` 五种事件分发方式，并建议直接能力调用使用服务方法，拦截和策略扩展优先使用事件。

架构文档还介绍了 Profile 和组合包。不同接入形态可以叠加不同插件组合，共享底层服务。核心包列表区分了 Session、Tools、Agent、Agent Loop 和 LLM 等职责。

## 对本项目的启发

本项目采用以下思想：

- 用 Definition、Provider、Consumer 表达能力边界；
- Consumer 通过强类型服务契约使用能力；
- 启动时显式声明和校验依赖；
- 服务注册和生命周期需要可撤销；
- 通知与主流程拦截分开处理；
- 不同接入端通过不同 Composition Root 复用核心能力。

这些启发已经转化为 [ADR-0002](../../../architecture/adr/0002-cordis-inspired-interaction.md) 和 [ADR-0003](../../../architecture/adr/0003-multi-surface-host.md)。

## 不直接照搬的部分

Rust 实现初期采用静态链接和静态组装，不实现 TypeScript 风格的字符串 Context、YAML 插件树、动态热更新或 HMR，也不要求所有产品部件都成为插件。

五种事件分发方式不全量预建。普通通知、服务调用和拦截管线按实际需求分别实现。

## 后续研究问题

1. Cordis 的 `Context`、Service 和 effect 在 vendored 源码中如何实现。
2. `core/agent-loop` 与 `core/session` 的实际接口和事务边界是什么。
3. 工具执行事件如何保证顺序、取消和错误恢复。
4. Profile 的组装方式有哪些可以转化为 Rust 静态配置。
5. 文档描述的语义有多少由类型和测试保证，有多少依赖运行约定。

后续源码分析仍应固定上述 commit，或另起版本对比记录。建议从 `vendor/cordis/src/`、`packages/core/agent-loop/`、`packages/core/session/` 和 `packages/core/tools/` 开始，阅读结果按文件补充永久链接。
