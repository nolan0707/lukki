# AGENT-001 Agent Loop 契约验证

关联专题：[`AGENT-001-AGENT-LOOP-REQUIREMENTS`](../../docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/design.md)，方案设计阶段。

## 要验证的问题

设计中的对外契约能否支撑需求基线 F01—F08 的判定场景：驱动方通过 `Loop::start`、`Run::submit_input / cancellation / events / wait_cleanup / wait` 完成发起、输入、取消与观察；模型、工具、历史与输入提供方通过端口注入；观察者按来源读取事件。用例同时检验请求冻结、重试同请求、提交与废弃、工具批次结算、长度截断、取消分层与事件保序这些约定是否自洽。

## 组成

| 文件 | 内容 |
| --- | --- |
| `src/contract.rs` | 公开类型、`Loop`、`Run`、`Events` 与五个端口；`Cancellation` 可跨线程 |
| `src/minimal.rs` | 最简实现：一运行一线程，每条规则标注对应需求；只用于检验契约，不是能力实现 |
| `src/stubs.rs` | 端口桩：脚本化模型、可记录工具网关、内存历史与输入队列、固定重试策略 |
| `tests/caller_roles.rs` | 设计“使用方代码”一节按角色编译运行 |
| `tests/use_cases.rs` | 场景用例 40 个，用例名带场景编号；F05-S7 与 F07-S3 的强制分支不提供，用例断言对应的结束分支 |
| `tests/probes.rs` | 探针用例 12 个：结算缺项与重复、`max_turns(0)` 与 `resume()` 零输入、结束后取消、结束后提交、取消先于请求、未收敛时等待清理超时、失败尝试在下一请求中映射为助手内容、`derive` 失败、空文本响应提交、阻塞式事件读取 |
| `mutation-check.sh` | 变异检查：逐个破坏最简实现里的一条规则，确认有用例失败或挂住 |

## 运行

```bash
cargo test -p agent001-loop-contract --locked
./contract-verification/AGENT-001-loop/mutation-check.sh
```

不依赖外部 crate，不访问模型，不产生费用。
