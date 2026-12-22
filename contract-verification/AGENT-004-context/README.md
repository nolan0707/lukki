# AGENT-004 Context 契约验证

关联专题：[`AGENT-004-CONTEXT-REQUIREMENTS`](../../docs/topics/AGENT-004-CONTEXT-REQUIREMENTS/design.md)，方案设计阶段。

## 要验证的问题

设计中的对外契约能否支撑需求基线 F01—F07 的全部 57 个判定场景：应用调用方、指令与资料提供方、历史提供方、工具提供方、模型与 Provider、外部内容存储方、观察与评价方只用公开类型与 `ContextCaller`、`ContextObserver`、`ProviderView` 和六个提供方端口（`InstructionSource`、`MaterialSource`、`HistorySource`、`ToolSource`、`ModelSource`、`ExternalContentWriter`/`ExternalContentReader` 及其组合 trait `ExternalStore`），能否完成使用方代码里的操作，并得到设计写明的结果。同时检验设计约束 C01、C02：能力不依赖 Loop、Runtime 或具体 Provider 实现，核心能力不读取 stdin、不打印 stdout。

## 组成

| 文件 | 内容 |
| --- | --- |
| `src/contract.rs` | 公开类型、角色对象（`ContextCaller`、`ContextObserver`、`ProviderView`）与提供方端口（按职责拆分的五个 trait、外部存储读写两个 trait 与组合 trait `ExternalStore`） |
| `src/minimal.rs` | 最简实现：单把锁、同步返回，每条规则标注对应需求；只用于检验契约，不是任何能力 Crate 的实现 |
| `src/stubs.rs` | 提供方端口桩：可脚本化的指令、材料、历史、工具、模型能力与用量、外部存储成功/失败/失效/读取失败 |
| `tests/caller_roles.rs` | 设计文档“使用方代码”一节，按角色原样编译并运行 |
| `tests/use_cases.rs` | 场景用例 57 个，每条对应一个判定场景，用例名与注释带场景编号 |
| `tests/probes.rs` | 探针用例 14 个：未知步骤、尝试、材料、引用与模型的错误；空上下文报告；工具结果媒体占位；切换未知模型失败；外部化边界与重复外部化；尝试序号与状态；错误输入不创建步骤；取消与错误报告的终态保持（含失败后溢出报告与重复溢出报告）；`ConvertMedia` 与 `SynthesizeMissingResult` 投影；步骤级操作只作用于当前尝试 |
| `mutation-check.sh` | 变异检查：逐个破坏最简实现里的一条规则，确认有用例失败或挂住 |

## 运行

```bash
cargo test -p agent004-context-contract --locked
./contract-verification/AGENT-004-context/mutation-check.sh
```

不依赖外部 crate，不访问模型，不产生费用。

变异检查会临时改写 `src/minimal.rs`，结束或中断时恢复原文件；运行期间不要同时执行其他 cargo 命令。单个变异有 60 秒看门狗。

## 通过条件

- 全部场景用例与探针用例通过，使用方代码无需改写即可编译。
- 每个变异至少让一个用例失败或挂住。
- 用例不引用 `minimal` 模块中的任何东西。

## 当前状态

场景用例 57 个、探针用例 14 个、使用方代码 7 个角色已全部通过；`cargo fmt --all -- --check` 与 `cargo clippy -p agent004-context-contract --all-targets --locked -- -D warnings` 通过；变异检查 17 项全部被用例发现。契约评审三轮通过（最终阻断项 0），记录见专题目录的 `contract-review.md`，回应见 `design-revisions.md`；设计尚未经用户确认；本目录的最简实现不迁入目标 Crate。
