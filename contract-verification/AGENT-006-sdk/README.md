# AGENT-006 SDK 契约验证

关联专题：[`AGENT-006-SDK-REQUIREMENTS`](../../docs/topics/AGENT-006-SDK-REQUIREMENTS/design.md)，方案设计阶段。

## 要验证的问题

设计中的对外契约能否支撑需求基线 F01—F10、N01—N03 的全部判定场景：应用调用方、审批与回答方、观察与记录方、扩展提供方只用公开类型、`Client`、`Conversation`、`Subscription`，能否完成使用方代码里的操作，并得到设计写明的结果；运行组件一侧只实现 `Engine` 与 `ConversationChannel`，能否承接这些操作。另外检验设计约束 C01：运行组件内部更换会话实例时，调用方持有的会话是否不受影响。

## 组成

| 文件 | 内容 |
| --- | --- |
| `src/contract.rs` | 公开类型、提供方接口（`Engine`、`ConversationChannel`、`EngineDescription`）、访问器与对外对象 |
| `src/minimal.rs` | 最简实现：单把锁、条件变量等待，每条规则标注对应需求；只用于检验契约，不是任何能力 Crate 的实现 |
| `src/stubs.rs` | 运行组件桩 `StubEngine`：脚本化启动结果、自述、事件、信号、历史与关闭报告，并可模拟内部会话实例更换 |
| `tests/caller_e2e.rs` | 设计文档“使用方代码”一节，原样编译并运行 |
| `tests/common/mod.rs` | 用例共用的事件收集与构造辅助；不替调用方履行义务 |
| `tests/use_cases_f01_f05.rs`、`tests/use_cases_f06_f10.rs`、`tests/use_cases_n.rs` | 场景用例 112 个（97 个判定场景加 15 个补充约束用例），编号对应需求判定场景与设计约束 |
| `tests/probes.rs` | 探针用例 21 个，记录重复、迟到与失效操作的处置 |
| `mutation-check.sh` | 变异检查：逐个破坏最简实现里的一条规则，确认有用例失败或挂住 |

## 运行

```bash
cargo test -p agent006-sdk-contract --locked
./contract-verification/AGENT-006-sdk/mutation-check.sh
```

不依赖外部 crate，不访问模型，不产生费用。

变异检查会临时改写 `src/minimal.rs`，结束或中断时恢复原文件；运行期间不要同时执行其他 cargo 命令。单个变异有 60 秒看门狗。

## 通过条件

- 全部场景用例与探针用例通过，调用方代码无需改写即可编译。
- 每个变异至少让一个用例失败或挂住，或在设计文档里说明为等价变异。
- 用例不引用 `minimal` 模块中的任何东西。

## 当前状态

场景用例 112 个、探针用例 21 个、调用方代码 2 个文件（`caller_e2e.rs` 与 `caller_roles.rs`）已全部通过；变异检查 46 项全部为有效变异且被用例发现。设计尚未经用户确认；本目录的最简实现不迁入目标 Crate。
