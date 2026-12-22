# AGENT-002 Session 契约验证

关联专题：[`AGENT-002-SESSION-REQUIREMENTS`](../../docs/topics/AGENT-002-SESSION-REQUIREMENTS/design.md)，方案设计阶段。

## 要验证的问题

设计中的对外契约能否支撑需求基线 F01—F09 的全部 79 个判定场景：应用调用方、观察与记录方、并发访问方、运行组件只用公开类型与 `SessionStore`、`SessionHandle`、`RuntimeInstance`、`SessionReader`、`SessionStorage`，能否完成使用方代码里的操作，并得到设计写明的结果。同时检验设计约束 C01、C02：能力不依赖 Loop、Runtime 或具体存储实现，核心能力不读取 stdin、不打印 stdout。

## 组成

| 文件 | 内容 |
| --- | --- |
| `src/contract.rs` | 公开类型、对外对象（`SessionStore`、`SessionHandle`、`RuntimeInstance`、`SessionReader`、`CloseHandle`、`ResponseDraft`、`WorkHandle`）与存储提供方端口（五个原子能力 trait 加组合 trait `SessionStorage`） |
| `src/minimal.rs` | 最简实现：单把锁、同步阻塞，每条规则标注对应需求；只用于检验契约，不是任何能力 Crate 的实现 |
| `src/stubs.rs` | 存储提供方桩 `StubStorage`：可脚本化的失败、异常、持久读取与配置覆盖，并记录已刷写记录 |
| `tests/caller_roles.rs` | 设计文档“使用方代码”一节，按四个角色原样编译并运行 |
| `tests/common/mod.rs` | 用例共用的构造辅助；不替调用方履行义务 |
| `tests/use_cases.rs` | 场景用例 79 个，每条对应一个判定场景，用例名带场景编号 |
| `tests/probes.rs` | 探针用例 14 个，记录重复、迟到、失效、超时、共享句柄并发、中断在途工作、观察方读失败与只恢复历史的处置 |
| `mutation-check.sh` | 变异检查：逐个破坏最简实现里的一条规则，确认有用例失败或挂住 |

## 运行

```bash
cargo test -p agent002-session-contract --locked
./contract-verification/AGENT-002-session/mutation-check.sh
```

不依赖外部 crate，不访问模型，不产生费用。

变异检查会临时改写 `src/minimal.rs`，结束或中断时恢复原文件；运行期间不要同时执行其他 cargo 命令。单个变异有 60 秒看门狗。

## 通过条件

- 全部场景用例与探针用例通过，使用方代码无需改写即可编译。
- 每个变异至少让一个用例失败或挂住，或在设计文档里说明为等价变异。
- 用例不引用 `minimal` 模块中的任何东西。

## 当前状态

场景用例 79 个、探针用例 14 个、使用方代码 4 段已全部通过；`cargo fmt --all -- --check` 与 `cargo clippy -p agent002-session-contract --all-targets --locked -- -D warnings` 通过。契约评审四轮完成，第三、四轮阻断项 0 项；修改后变异检查 14 项重新运行，全部被用例发现，结果通过。设计尚未经用户确认；本目录的最简实现不迁入目标 Crate。
