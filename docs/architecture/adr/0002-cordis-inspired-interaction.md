# ADR-0002：采用 Cordis 启发的强类型能力交互

- 状态：Accepted
- 日期：2026-12-02

## 背景

能力 Crate 会随研究和实现增加。如果每个模块自行选择直接导入、字符串事件或全局状态，调用关系会很快失去约束。

DeepSeek Harness 使用 Cordis 组织插件、服务、事件和生命周期。官方文档明确了服务容器、依赖注入、类型化事件和可逆副作用，也区分了直接能力调用与策略拦截。

本项目借鉴这些交互思想，不移植 TypeScript 实现。

## 决策

跨能力调用采用 Definition、Provider、Consumer 三种角色：

```text
Consumer ──> Definition <── Provider
```

Consumer 只依赖 Definition。Composition Root 同时了解 Definition 和具体 Provider，并负责组装。

交互方式按语义选择：

1. 直接能力调用使用强类型服务方法。
2. 观察已经发生的事实使用类型化事件。
3. 修改或拒绝主流程使用显式拦截管线，出现实际需求后实现。

服务通过强类型键和句柄获取。容器内部可以使用类型擦除，业务层不处理任意 `Any`，也不在 Loop 中反复查询服务。

初期使用静态插件和静态配置组装。每个注册都有对应的注销方式，启动时校验缺失依赖和循环依赖，停止时按依赖反序清理。

## 理由

强类型契约可以利用 Rust 编译器检查大部分调用错误，同时保留 Provider 替换能力。把通知与拦截分开，可以避免普通事件订阅者无意中改变主流程。

静态组装足以支持初期研究和多接入端需求，也避开 Rust 动态库的 ABI 兼容问题。

## 影响

新增能力时，需要先明确接口归属、Provider 和消费者，再决定代码位置。接入端承担组装工作，能力 Crate 不自行构造可替换的外部 Provider。

公共接口必须记录错误、取消和生命周期语义。事件需要记录所有者、触发时机、顺序和错误策略。

本决策不要求实现 Cordis 的 `emit`、`waterfall`、`parallel`、`serial`、`bail` 全部模式。没有消费者时，不建设通用事件框架。

## 暂不采用

- 字符串服务查找；
- 全局可变单例；
- 动态链接插件和热更新；
- 任意字符串加 JSON 的内部事件；
- 为了形式提前拆出 `api`、`impl` 和多个 Provider Crate。

未来确有外部插件需求时，再评估进程隔离或 WASM，不默认使用 Rust 动态库 ABI。

## 参考

DeepSeek Harness 调研版本和官方文档链接见 [案例记录](../../research/implementations/deepseek-harness/README.md)。该记录目前属于官方文档调研，尚未完成 Cordis 源码级验证。
