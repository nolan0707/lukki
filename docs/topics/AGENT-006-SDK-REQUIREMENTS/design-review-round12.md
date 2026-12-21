# 方案设计独立审查记录（第十二轮）

审查对象：`docs/topics/AGENT-006-SDK-REQUIREMENTS/design.md`（冻结版本，revision 6，sha256 `7a83b241…2c4da`）、`contract-verification/AGENT-006-sdk/`、两张图源文件与 SVG；对照冻结需求基线 `requirements.md`（第 9 版，revision 9，sha256 `2884bdb6…8d9d3`）、`docs/rubrics/common.md`、`design-process.md`（R1—R7）与 `design-contract.md`（R8、R9、R15—R23）；只读取冻结产物与 rubric，未读取作者推理。

结论：**不通过。** 第十一轮阻断项 B24—B28 均已闭环。本轮新增阻断项 4 项（B29—B32），建议项 5 项新增（S49—S53），另维持前轮建议项 S47（契约评审记录未同步）。变异检查脚本按主控指示未重新运行，记为“未复现”，只做静态核对。

## 阻断项

### B29 变异检查数量自相矛盾（45 与 46），规则清单遗漏新增变异（可执行证据：结果与记录不一致）

- 引用原文：`design.md:832`“变异检查 46 项均为可编译的行为变异且全部被用例发现”；`design.md:844`“`mutation-check.sh` 破坏 `minimal.rs` 中 45 条规则……45 项全部为有效变异且被用例发现（失败方式均为用例失败，无超时）”，其后规则清单未列无效交互请求结算一条；`design.md:1011`（第 9 版补充记录）“变异检查 46 项（新增无效交互请求结算一条变异）”；`README.md:41` 记 46 项。
- 代码事实：`mutation-check.sh` 含 46 个 `run_mutation` 调用（第 17 行为函数定义），最后一条（第 288 行起）标题为“无效交互请求不结算为错误结果”，把 `OutcomeFailure::Error` 改为 `OutcomeFailure::Denied`。
- 违反的标准：`common.md` 可执行证据规则——产物记录的检查结果与登记命令/实物不一致；同一文档内两处对同一检查给出不同数字（与第十一轮 B28 同类）。
- 为何阻断：读者无法判断以 45 还是 46 为准，且 45 的规则清单漏掉了本轮新增、直接对应 F05-S9 判定的变异；文档声称的“全部通过”在数项上不成立。应把 844 改为 46 并在规则清单补入该条。

### B30 运行组件不支持并行 `NewWork` 的拒绝类别在设计中互相矛盾（`Engine` 与 `Unsupported`）

- 引用原文：`design.md:285`（DQ3）“运行组件不支持同一会话并行工作时对 `NewWork` 返回 `Rejected{kind: Engine}`”；`design.md:360`（DQ14）“运行组件不支持并行时以 `Rejected{kind: Engine}` 拒绝”。对照：`design.md:290`“`RejectedKind` 区分……`Engine`、`Unsupported`（形态或运行组件不支持请求的补充语义）”；`design.md:726` 表行“`Engine` 与 `Unsupported`（补充语义不支持）由运行组件拒绝”；`contract.rs:459-462` 明确 `Engine` 为“运行组件拒绝该输入”、`Unsupported` 为“运行组件或当前形态不支持请求的补充语义；原因说明不支持的语义”；`requirements.md:277`（N01-S5）“不支持该语义的形态，应用调用方看到明确的不支持及原因”。
- 违反的标准：R15 一词一义、R17 选了就知道后果、R22（拒绝类别是调用方据此改正或停止等待的依据，同一情形不得指向两个类别）。
- 为何阻断：同一情形（运行组件不支持补充语义）在 DQ3/DQ14 正文中指向 `Engine`，在实现记录、枚举表和契约注释中指向 `Unsupported`。按 `Engine` 实现的运行组件会让调用方按 F03 无法区分“输入被拒绝”与“该形态不支持此语义”，N01-S5 的“明确的不支持及原因”无从保证。需统一为 `Unsupported` 并同步 285、360 两处；现有 `n01_s5` 只覆盖 `AfterCurrent` 的 `Unsupported`，未覆盖 `NewWork` 分支（见 S52）。

### B31 公开枚举表 `RawEventKind` 遗漏 `InvalidInteractionRequest`（设计表与契约代码不一致）

- 引用原文：`design.md:750`“| `RawEventKind::{Started, Progress, InteractionRequested, InteractionResolved, Outcome, StateChanged}` | 运行组件经 sink 送原始事件（不含 `Submitted`） | SDK 转发为公开事件 |”。对照：`contract.rs:904-909` 有 `InvalidInteractionRequest { request, reason }` 变体；`design.md:733`“无效请求不经此类型到达回复方，由 `InvalidInteractionRequest` 结算为错误结果（F05-S9）”；`design.md:884` 追踪表列出 `RawEventKind::InvalidInteractionRequest`；`design.md:1013`“运行组件接口 `RawEventKind` 增加 `InvalidInteractionRequest`”；`minimal.rs:413-432` 按该变体结算。
- 违反的标准：公开契约对象表须与 `contract.rs` 一致（R9 对象清单、common.md 文档—代码一致）；提供方以该表为实现依据。
- 为何阻断：本表是 `RawEventKind` 的唯一变体清单，按表实现的运行组件不会发出 `InvalidInteractionRequest`，F05-S9 的“请求没有被静默通过”就剩下 SDK 侧无法触发的路径。补入该变体及其载荷即可。

### B32 新判定场景未写进对应角色的使用方代码，R2 角色覆盖出现缺口

- 引用原文：`design.md:21`“`app_caller_covers_requirement_scenarios_round_nine` 覆盖需求基线第 9 版新增的 28 个判定场景……未列入后三角色的场景由应用调用方的对应段覆盖，场景用例另有独立断言”；同段列出 `observer_reads_events_and_history` 覆 F04-S1—S6、F02-S8、F10-S3、N01-S4；`observer_sees_close_and_failure_outcomes` 覆 F06-S4、F06-S5、F08-S1、F08-S2、F08-S5—S7、N03-S1、N03-S3；`approver_answers_requests` 覆 F05-S1—S7、F08-S5；`extension_provider_declares_and_reads_effect` 覆 F09-S5、F09-S7、F10-S2、F10-S3。
- 需求适用对象（`requirements.md`）：F04-S7、F04-S8 为观察与记录方（113—114 行）；F05-S8 只列审批与回答方（138 行）；F05-S9 含观察与记录方（139 行）；F08-S8 为观察与记录方（209 行）；F09-S9、F09-S10 为扩展提供方（238—239 行）；F10-S5 为观察与记录方（257 行）；F10-S6 为扩展提供方与观察与记录方（258 行）。
- 代码事实：`caller_roles.rs` 的四个角色函数未包含上述 9 个场景中的任何一个（仅 `app_caller_covers_requirement_scenarios_round_nine` 中出现）；其中 F08-S8 段（2200—2215 行）只断言 `conversation.outcome(...)`，未通过订阅/历史展示“从事件流或持久记录看到取消结果及原因”，而需求要求的观察者是看事件或记录，不是看 `outcome` 查询。
- 违反的标准：R2“每个角色都有使用方代码，覆盖它的全部判定场景；只写角色要做的事和要看到的结果”。
- 为何阻断：设计以应用调用方函数代写后三角色的场景，直接与 R2 的逐角色覆盖要求冲突；且 F08-S8 的现有写法没有展示需求指定的观察路径。把 9 个场景移入或复制到对应角色函数，F08-S8 改为经订阅或 `history` 断言即可。

## 建议项

### S49 F08-S9 与 N01-S8 只构造 `SdkError` 值，未经过运行组件返回结构化错误的路径

`use_cases_f06_f10.rs:893-911`（`f08_s9`）、`use_cases_n.rs`（`n01_s8`）与 `caller_roles.rs:2219-2226` 均以 `SdkError::new(...).with_code(...).with_correlation(...)` 直接构造值并断言字段，没有一条路径证明运行组件返回的结构化错误经 SDK 保留到调用方。构造路径可接受（前几轮对同类写法如此处理），但设计第 9 版补充记录（`design.md:1011-1015`）未像前轮那样写明测试形态，建议补一句说明，或增加一条桩返回结构化错误的用例。

### S50 R16 自检声称“未出现队列”，正文仍有“排队”

`design.md:805` 写“未出现队列、steer、Port 等内部或来源词”，而 `design.md:836` 写“`f03_default_policy` 默认排队”、`design.md:936` 写“按策略拒绝或排队”。建议改为与契约一致的措辞（如“按策略等待”），或如实说明场景名残留。

### S51 测试与桩中仍有旧词残留

`use_cases_f01_f05.rs` 中 `f03_s1_queued_supplement_runs_after_first`、`f03_s2_steer_marks_relation_in_outcome`、`f03_default_policy_treats_unspecified_as_queue`、变量 `let steer`/`let queued`；`use_cases_n.rs` 能力名 `"queue"`；`stubs.rs` 参数名 `session`。不影响语义，建议在下次改动时清理，以免被当作公开词汇。

### S52 N01-S5 未覆盖 `NewWork` 不支持的分支

`use_cases_n.rs:458-474` 与 `caller_roles.rs:2349-2360` 只验证 `AfterCurrent` 的 `Unsupported`。配合 B30 修正措辞后，建议补一条 `NewWork` 在能力不支持时返回 `Rejected{kind: Unsupported, reason}` 的断言。

### S53（维持前轮 S47）契约评审记录未同步第 7 轮后的契约变更

`contract-verification/AGENT-006-sdk/` 下契约评审记录尚未反映 `Outcome::Cancelled{reason}`、`SdkError` 的 `code`/`correlation`、`ExtensionState::Failed{reason}`、`RejectedKind::Unsupported`、`RawEventKind::InvalidInteractionRequest`、期限参数与 `EventObserver` 约定。本轮只审设计，不作为阻断。

## 可执行证据

1. `cargo test -p agent006-sdk-contract --locked`（只读）：全部通过。二进制计数：`caller_e2e` 1、`caller_roles` 7、`probes` 21、`use_cases_f01_f05` 53、`use_cases_f06_f10` 41、`use_cases_n` 18；场景用例合计 112，探针 21，与 `design.md:836`、`design.md:840` 及 `README.md:19`、`README.md:41` 一致。B28（README 探针数）闭环。
2. `./target/debug/research-workflow check --topic AGENT-006-SDK-REQUIREMENTS`：`result: ok`，`diagnostics: []`。requirements revision 9、design revision 6 的 sha256 与冻结记录一致。按审查规则，结构关联机械项以工具通过为准，未重复列为阻断。
3. `mutation-check.sh`：**未复现**。主控明确要求不运行（脚本会改写 `src/minimal.rs`）。静态核对：`run_mutation` 调用 46 个，末条为“无效交互请求不结算为错误结果”（`mutation-check.sh:288` 起），与 `design.md:832`、`design.md:1011`、`README.md:41` 一致，与 `design.md:844` 的 45 矛盾（B29）。
4. 场景覆盖核对（只读脚本）：97 个判定场景编号在 `tests/` 中各有独立测试函数，无缺失；`caller_roles.rs` 各函数包含的场景编号与 `design.md:21` 声称一致（`app_caller_uses_sdk` 69、`app_caller_covers_requirement_scenarios_round_nine` 28、`observer_reads_events_and_history` 9、`observer_sees_close_and_failure_outcomes` 9、`approver_answers_requests` 8、`extension_provider_declares_and_reads_effect` 4），角色归属缺口见 B32。
5. `design.md` 使用方代码块与 `tests/caller_e2e.rs` 逐行比对：141 行完全一致。
6. 图源与 SVG：`design-overview.excalidraw.md` 的 77 条文本在 `design-overview.svg` 中全部存在（规范化比对 0 缺失），无 `RuntimePort`/`interrupt`/`Queue`/`steer` 旧名；`design-system.excalidraw.md` 与 SVG 文本一致，参数为 `open(conversation, sink)`、`resume(conversation, sink)`、`submit(input_id, input, delivery)`。S45、S46 已闭环。
7. 第十一轮阻断项逐条复核：B24（关闭/恢复期限与完成点：`contract.rs:980-989`、`1071-1077`、`1112-1114`，`design.md:409-413`、`441`、`807`，`probes.rs:259-266`、`299-374`）、B25（期限参数一致：`contract.rs:1071`、`1112`、`1147`、`1169`，`design.md:811`）、B26（`on_item` 线程与并发约定：`contract.rs:738-751`、`1019-1021`、`1127`，`design.md:343`、`809`，`probes.rs:377-418`）、B27（空闲 `AfterCurrent` 一致：`contract.rs:414-433`，`stubs.rs:613-628`，`minimal.rs:558-581`，`probes.rs:174-190`，`design.md:285`、`645`）、B28（`README.md:19`、`41` 与实跑一致）——均已闭环。

阻断项总数：4（B29—B32）
建议项总数：5 新增（S49—S53），其中 S53 维持前轮 S47；第十一轮 B24—B28 已闭环
