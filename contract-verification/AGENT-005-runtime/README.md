# AGENT-005 Runtime 契约验证

关联专题：[`AGENT-005-RUNTIME-REQUIREMENTS`](../../docs/topics/AGENT-005-RUNTIME-REQUIREMENTS/design.md)，方案设计阶段。

## 要验证的问题

设计中的对外契约能否支撑需求基线 F01—F08 的全部 37 个判定场景：应用调用方、前端与观察方、审批与补充输入提供方、能力提供方、持久存储方、运行组件与后台工作方、观察与评价方只用公开类型、`Runtime` 的操作和四个提供方端口（`CapabilityProvider`、`DurableStore`、`RunWorker`、`TelemetrySink`）及运行组件的 `RunReporter` 报告入口，能否完成使用方代码里的操作，并得到设计写明的结果。同时检验“同步返回、不引入执行器、回调可同步重入”的约定是否自洽。

## 组成

| 文件 | 内容 |
| --- | --- |
| `src/contract.rs` | 公开类型、`Runtime` trait 给出的操作面与提供方端口；全部操作同步返回 |
| `src/minimal.rs` | 最简实现：单把锁、同步返回，每条规则标注对应需求；只用于检验契约，不是任何能力 Crate 的实现 |
| `src/stubs.rs` | 端口桩：脚本化运行组件、记录型能力提供方、内存存储、可配置丢失的遥测导出、记录型实时观察者 |
| `tests/caller_roles.rs` | 设计文档“使用方代码”一节，按角色原样编译并运行 |
| `tests/use_cases.rs` | 场景用例 37 个，每条对应一个判定场景，用例名带场景编号（F04-S4 另含清理完成、持久化失败与关闭后重新评估的组合） |
| `tests/probes.rs` | 探针用例 14 个：重复中断、清理先于终态报告、旧回放游标复用、两个线程同时回复只结束一次、重复撤回、重复关闭、运行结束后到达的补充回复、回复类型不符、观察者回调中读取状态、观察者回调中提交命令并嵌套送达、无历史会话的 `Continue`、存储写入失败进入 `undurable`、未知与已终态运行的中断拒绝、关闭回调中重入关闭 |
| `mutation-check.sh` | 变异检查：逐个破坏最简实现里的一条规则，确认有用例失败或挂住 |

## 运行

```bash
cargo test -p agent005-runtime-contract --locked
./contract-verification/AGENT-005-runtime/mutation-check.sh
```

不依赖外部 crate，不访问模型，不产生费用。

变异检查会临时改写 `src/minimal.rs`，结束或中断时恢复原文件；运行期间不要同时执行其他 cargo 命令。单个变异有 60 秒看门狗。

## 通过条件

- 全部场景用例与探针用例通过，使用方代码无需改写即可编译。
- 每个变异至少让一个用例失败或挂住。
- 用例不引用 `minimal` 模块的内部结构。

## 当前状态

场景用例 37 个、探针用例 14 个、使用方代码 7 个角色已全部通过；`cargo fmt --all -- --check` 与 `cargo clippy -p agent005-runtime-contract --all-targets --locked -- -D warnings` 通过；变异检查 24 项全部被用例发现。契约评审记录与结论见专题目录的 `contract-review.md` 与 `design.md`“契约验证”小节；设计尚未经用户确认；本目录的最简实现不迁入目标 Crate。
