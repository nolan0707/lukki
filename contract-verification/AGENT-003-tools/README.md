# AGENT-003 Tools 契约验证

关联专题：[`AGENT-003-TOOLS-REQUIREMENTS`](../../docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design.md)，方案设计阶段。

## 要验证的问题

设计第 6 节的对外契约能否支撑需求基线第 12 版 F01—F13、N01—N03 的判定场景：各角色只用公开类型、`Tools`、`ToolOffer`、`CallHandle`、`ExecutionContext` 和端口 trait，能否完成设计第 2 节使用方代码里的操作，并得到设计写明的结果。

## 组成

| 文件 | 内容 |
| --- | --- |
| `src/contract.rs` | 设计第 6 节的公开类型、trait、访问器与默认实现 |
| `src/minimal.rs` | 最简实现：单把锁、每调用一线程，只用于检验契约，不是 `agent-tools` 的实现 |
| `src/stubs.rs` | 端口桩：事实存储、计时器、裁决方、改写方、事件记录、门闩、另一个工具提供方和手工轮询驱动 |
| `tests/common/mod.rs` | 用例共用的装配、等待与读取辅助；不替调用方履行义务 |
| `tests/use_cases_f01_f07.rs`、`tests/use_cases_f08_f13.rs`、`tests/use_cases_n.rs` | 场景用例 80 个，编号对应需求判定场景 |
| `tests/probes.rs` | 探针用例 26 个，检查设计中的可被推翻断言 |
| `mutation-check.sh` | 变异检查：逐个破坏最简实现里的一条规则，确认有用例失败或挂住 |

## 运行

```bash
cargo test -p agent003-tools-contract --locked
./contract-verification/AGENT-003-tools/mutation-check.sh
```

用例用手工轮询和线程唤醒驱动 Future，不使用异步运行时。依赖只有 `serde` 和 `serde_json`。不访问模型，不产生费用。

变异检查会临时改写 `src/minimal.rs`，结束或中断时恢复原文件；运行期间不要同时执行其他 cargo 命令。个别变异会让用例挂住，脚本用 60 秒看门狗终止并记为“被发现”。

## 通过条件

- 全部场景用例与探针用例通过。
- 每个变异至少让一个用例失败或挂住。
- 用例不引用 `minimal` 模块中的任何东西。

## 当前状态

结果记录在设计文档“契约验证”。场景用例 80 个与探针用例 26 个已全部通过；变异检查 16 项已运行，全部被发现（13 项用例失败、3 项挂住由看门狗终止）。设计尚未经用户确认；确认后这批用例改为针对 `crates/agent-tools` 的真实实现运行，本目录的最简实现不迁入目标 Crate。
