# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第七轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`contract-verification/AGENT-006-sdk/`（代码、`tests/`、`mutation-check.sh`、`README.md`）、`contract-review.md`
对照规范：`docs/WORKFLOW.md`（方案设计一节、方案设计 rubric R1—R14、审查一节）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与第六轮记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。前六轮记录见 `design-review.md`、`design-review-round2.md` 至 `design-review-round6.md`。

## 结论

**通过。**

第六轮阻断项 B18 已真正闭环：`observer_reads_events_and_history` 的 F02-S8 段（`tests/caller_roles.rs:1282-1377`）对两次接受输入分别断言了 `EventKind::Submitted` 的会话与输入关联及处置——`first` 为 `Disposition::Started { delivery: EffectiveDelivery::Normal }`（`:1295-1304`），`second` 为 `Disposition::Queued`（`:1305-1312`）——与 `design.md:840` 第六轮回应的描述一致；完成结果、被拒输入无 `Outcome` 且带 `Submitted{Rejected}`、历史无被拒输入记录等原有断言保持不变。重新运行全部测试与 37 项变异检查，结果与 `design.md`、`README.md` 记录一致。按 R1—R14 逐项复查未发现新的阻断项。

建议项 S28 已处理（`tests/use_cases_f06_f10.rs:795-796` 注释改为“被拒绝的扩展不引入任何工具：生效集合与桩报告的一致”，断言改为与桩报告集合相等，不再恒真）；S29、S30 维持，见下。

## 阻断项

无。

## 建议项

- S29（原 S25 维持）`design.md:3`、`:726`、`:814` 仍写“记录见同目录 `contract-review.md`”，而该文件只有七轮汇总表，没有逐轮审查原文。建议改为“作者汇总结论”（`design.md:829` 已说明无原文可附）。
- S30（原 S27 维持）形态替身写法仍不统一：`tests/caller_roles.rs:1083`、`:1096`、`:1128`、`:1496` 与 `tests/use_cases_n.rs:48`、`:97` 用 `for _form in 0..2` 重复同一配置，未区分或标注两种形态；`tests/use_cases_n.rs:12-17` 的 `n01_s1` 用两个具名独立桩表示两形态。建议把 `_form` 循环统一为具名两形态替身写法，并在 N01-S4 段注明两次运行分别代表哪种形态。

## 第六轮阻断项与建议项逐项核对

- B18：**已闭环**。
  - `requirements.md:59`：“F02-S8：给定会话完成两次输入；观察与记录方读取持久记录或事件流，按会话与输入关联看到两次输入的接受与完成结果；另有一次输入被拒绝时，记录中该输入没有结果。”
  - `tests/caller_roles.rs:1287-1291`：`first`（`Delivery::Unspecified`）、`second`（`Delivery::Queue`）两次实际提交，随后 `reject_next_submit` 后被拒输入 `rejected`。
  - `tests/caller_roles.rs:1295-1312`：对 `first` 断言存在 `EventKind::Submitted { disposition: Disposition::Started { delivery: EffectiveDelivery::Normal } }` 且 `e.session == session_h.id()`、`e.input == Some(first.input_id)`；对 `second` 断言存在 `EventKind::Submitted { disposition: Disposition::Queued }` 且会话与输入关联相同。两次接受输入的接受事件均已按会话与输入关联断言。
  - `:1313-1334`：两次输入各有 `Outcome` 事件且会话/输入关联与结果文本匹配；被拒输入无 `Outcome` 事件、有 `Submitted{Rejected}`；`:1335-1377`：`history()` 断言两条 `Outcome` 记录关联正确、不含被拒输入，`outcome(&rejected.input_id)` 为 `None`。
  - `design.md:840`：“F02-S8 段补 `first` 的 `Submitted{Started{Normal}}` 与 `second` 的 `Submitted{Queued}` 断言；测试通过。”与代码一致。
  - 第六轮“必须如何改”中要求的事件流断言已全部落实；持久记录一侧仍只断言 `RecordKind::Outcome` 与不含被拒输入，第六轮原文为“如读取持久记录，可同时补对应 `RecordKind::Submitted` 记录”，属可选措辞，不构成未闭环。
- S28：**已处理**。`tests/use_cases_f06_f10.rs:788-805` 的 `f10_s3` 注释改为“被拒绝的扩展不引入任何工具：生效集合与桩报告的一致”，断言改为 `effective_tools() == BTreeSet::from(["read"])`，不再对未提供的 `deploy` 做恒真断言；与观察与记录方段（`tests/caller_roles.rs:1454-1475`，桩提供 `read`、`deploy` 并断言长度为 2）互补。
- S29：未处理，维持。
- S30：未处理，维持。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与第六轮一致；设计只引用 F/N/C 编号，未改写需求。
- R2（通过）：四类角色均有使用方代码；`app_caller_uses_sdk` 覆盖 69 个判定场景；观察与记录方 F02-S8 现同时覆盖两次输入的接受（`Submitted` 关联与处置）与完成结果、被拒输入无结果，F04-S1—S6、F10-S3、N01-S4 均有断言；`observer_sees_close_and_failure_outcomes`、`approver_answers_requests`、`extension_provider_declares_and_reads_effect` 覆盖清单与 `design.md:21` 一致；未发现新缺口。
- R3（通过）：设计要求表对 F01—F10、N01—N03、C01—C05 与六条不变量均有对应行（`design.md:160-179`），无悬空要求；机制未写成要求。
- R4（通过）：13 个 DQ 均有候选与最简基线。
- R5（通过）：13 个 DQ 均有逐来源采用/调整/拒绝与判据类型。
- R6（通过）：硬约束淘汰、使用方代码比较、假设 A1—A13 登记保持。
- R7（通过）：各决策有选择、拒绝理由、后果与风险、推翻条件、实现记录。
- R8（通过）：公开类型均有使用者或为调用方公开输入；枚举变体可达。
- R9（通过）：状态、错误、流程、类型一致。
- R10（通过）：对外操作表、返回值/错误/枚举变体产生路径、公开类型构造/读取方、调用方义务完整。
- R11（通过）：总图与正文一致（`design-overview.excalidraw.md` 本轮未改动，第六轮已逐项核对）。
- R12（通过）：实跑 81 个场景用例（40+31+10）、14 个探针、1 个 `caller_e2e`、5 个 `caller_roles` 测试函数全部通过，与 `design.md:714`、`README.md:18`、`README.md:41` 计数一致；使用方代码原样编译；`mutation-check.sh` 本轮实际运行，37 条变异全部输出“已发现 …（用例失败）”，“无效变异”“未发现”“跳过”计数均为 0，脚本退出 0，与 `design.md:710`、`:722`、`README.md:41` 一致；运行后 `src/minimal.rs` 已恢复原内容。
- R13（通过）：非目标、未解决限制、外部依赖、后续待办明确；`Cargo.toml` 无外部依赖。
- R14（通过）：高风险决策有推翻条件与对应验证场景；第一至第六轮阻断项 B1—B18 均已闭环。

## 可执行证据

运行前 `pgrep -fl "cargo|rustc"` 过滤路径含 `.cargo` 的无关进程后无匹配，没有并发 `cargo`/`rustc`。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：**已复现**。
   - 结果：lib 0、`caller_e2e` 1、`caller_roles` 5、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 10，全部通过，0 失败。
   - 场景用例 40+31+10 = 81，与 `design.md:714`、`README.md:18`、`README.md:41` 一致；探针 14 个、调用方文件 2 个（测试函数 1+5）与 `design.md:714`、`:718` 一致。
2. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：**已复现**。
   - 37 条变异全部输出“已发现 …（用例失败）”；“无效变异”“未发现”“跳过”计数均为 0；日志中唯一含“超时”的一行是变异名“等待超时被当作错误（用例失败）”，不是看门狗超时；脚本退出 0。
   - 与 `design.md:710`、`:722`、`README.md:41` 的 37 项全部有效且被发现的记录一致。
   - 运行前后 `src/minimal.rs` sha256 均为 `1c2e992bca66b3de298aa42aa1b27f702e4ed1ae561f391a79589eb3adb274c9`，文件已恢复。
3. 代码核对（`tests/caller_roles.rs` sha256 `7d0efe0381fc207852ee0513cc2d8f6c7c2d4169aefc23442780aa1ae70ebf0d`，较第六轮 `d0c4d291…` 有改动，改动位于 F02-S8 段）：
   - 逐行阅读 `:1282-1377`（F02-S8），断言内容见“第六轮阻断项与建议项逐项核对”。
   - `:1454-1475`（F10-S3）、`:1477-1525`（N01-S4）未改；`:1496` 仍为 `for _form in 0..2`（S30）。
4. `tests/use_cases_f06_f10.rs:775-805`（`f10_s3`）：注释已按 S28 改写，断言改为集合相等；测试通过。
5. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，未改动。

阻断项总数：0
建议项总数：2（S29、S30；均为前轮延续，S28 已处理）
