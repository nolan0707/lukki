# 证伪审查记录（第三轮）

- 审查对象：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/synthesis.md`（冻结 revision 3，sha256 `d44cd48de79f3f3ee373bc79f9a72261f0837a6747981e9ed429d09035985671`）
- 判据：`docs/rubrics/common.md`、`docs/rubrics/synthesis.md`
- 核对范围：冻结产物 `synthesis.md`（revision 3）、`evidence.md`（revision 2）、`questions.md`（revision 3）、`direction.md`（revision 1）；前两轮审查记录 `review.md`、`review-round2.md`；来源笔记 `docs/research/implementations/claude-code/README.md`、`codex/README.md`、`deepseek-harness/agent-loop.md`、`opencode/README.md`、`pi-agent/README.md`
- 工具检查：`./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS` 返回 `result: ok`，`diagnostics: []`，阶段为“证伪审查”，revision 22；四个冻结产物的 sha256 与状态记录一致。机械项不重复列为阻断项，以下只判语义质量。

## 第二轮问题处理情况

| 第二轮编号 | 处理结果 | 说明 |
| --- | --- | --- |
| B1 待处理输入持有与提供方与 E39、DeepSeek 笔记相反 | 已处理 | 第 66—68 行改为“输入队列由谁持有因来源而异（Loop 驱动器或相邻能力），持久化是否由 Session 承担也未在所有来源说明”，关系写“由 Session 或 Loop 驱动器提供（因来源而异）”；交互方表（第 81 行）与角色表（第 93 行）把 DeepSeek 的 Inbox 归到 `ReactLoopAgent`；第 148 行写明所有权作为项目约束在需求与设计阶段确定。与 E19、E39、DeepSeek 笔记“领域模型”`ReactLoopAgent` 持有 Inbox 及 Pi Agent 第 48 行一致。 |
| B2 重试候选与 E12、E35 相反 | 已处理 | 第 155 行改为“重试位置与策略因来源而异：扩展点（DeepSeek request-error）、不自动重试（Pi Agent 低层）、Step 内或 Runner 重试模块内置分类与退避（Codex 采样层、OpenCode Runner）”；第 91 行同步改为“重试策略因来源而异（位置见候选表）”；`questions.md` P05 已修订并登记修订记录。与 E12、E25、E35、E45 一致。 |
| B3 长度截断对 OpenCode 持久化 Runner 过度概括 | 已处理 | 第 111、122、158、181 行区分“通用 Loop 不执行本批工具”与“持久化 Runner 结算未完成工具并在连续截断时续写”；E36 已补“结算未完成工具”；`questions.md` P04 已修订为分别登记两种截断行为。与 E23、E36、E42 及 OpenCode 笔记第 141—142 行一致。 |
| 建议 1 Attempt 生命周期并列失败 | 已处理 | 第 40 行改为“以提交（committed）或废弃（abandoned）结束，失败是流终止原因、可与提交并存”，引证改为 E20、E41。 |
| 建议 2 OpenCode Turn 证据 | 已处理 | 新增 E49“Turn 由 durable Idle 消息划界”，与 OpenCode 笔记“领域模型”Turn 行一致；第 21 行改为通用 `ai.loop` 无 Turn、持久化 Runner 以 durable Idle 划界。残留一处措辞问题见本轮建议 6。 |
| 建议 3 claude-code 小节名 | 已处理 | E2、E6 与第 25 行均改为“公开 Loop 与控制流”；该节（笔记第 73—96 行）确含 Turn 定义、ResultMessage 后系统事件、结果子类型与预算检查。 |
| 建议 4 模型提供方超时 | 已处理 | 第 91 行改为“已确认的超时多为传输层或 Provider/SDK 的请求超时（E16、E38、E45）”。 |
| 建议 5 `awaitIdle` 不是发起方 | 已处理 | 第 95 行改为“OpenCode `interrupt`（以 `awaitIdle` 等待收敛）”。 |
| 建议 6 场景 4 的 E42 | 已处理 | 第 104 行改为“不含工具调用时 Step 结束，Turn 按停止条件结束或继续（E10、E22、E43）”。 |
| 建议 7 `max_turns` 计数单位 | 已处理 | 第 105 行改为“`max_turns` 按 Turn 计数，claude-code 笔记‘公开 Loop 与控制流’”；笔记第 88 行确写明计数包含每个含工具调用的 Turn 和最后一次纯文本响应。 |
| 建议 8 事件关联标识 | 部分处理 | 第 117 行把“Turn 归属”改为“事件关联标识”，但引证仍只有 E21、E14；E14 未记录 Codex `Event { id, msg }` 的 submission/turn ID 关联，该事实只在 codex 笔记“领域模型”Event 行（第 80 行），未进入 `evidence.md`。见本轮建议 3。 |
| 建议 9 E47 与有限宽限 | 已处理 | 第 120 行拆开写“Codex 与 OpenCode 设有限宽限（E13、E34）；Pi Agent 只发出协作信号，监听器未完成不等同于静止（E44、E47）”。 |
| 建议 10 取消有界等待 | 已处理 | 第 127 行改为“已有宽限的来源设有限等待”。 |
| 建议 11 输入持久化引证 | 已处理 | 第 148 行改为“运行外观、会话存储与恢复由相邻能力承担（E29、E30）；输入队列的所有权因来源而异，作为项目约束……”。 |
| 建议 12 通用 `ai.loop` 内存列表 | 已处理 | 第 164 行改为“不进入持久会话，提交边界退化为内存消息列表”。 |
| 建议 13 P05 追踪缺 E28、E35 | 已处理 | 第 180 行改为“E12、E13、E25、E26、E28、E34、E35、E44、E47、E48”，与 `questions.md` P05 证据依据一致。 |
| 建议 14 E41 `prepareNextTurn` | 已处理 | E41 已拆为“后续 Turn 前可执行 prepareNextTurn……每次模型请求前可执行 prepareRequest……”，与 pi-agent 笔记第 100 行一致。 |
| 建议 15 Turn 产生时机 | 已处理 | 第 22 行改为“在本次 Turn 的模型请求之前产生”。 |
| 建议 16 Pi Agent sequential 候选归属 | 已处理 | 第 156 行代价列改为“Pi Agent 的响应完成后再执行与 sequential 规则属于另一候选”。 |
| 建议 17 next-step / next-turn 归属 | 已处理 | 第 23 行改为“next-step 输入进入当前 Turn 的下一 Step，next-turn 输入属于下一 Turn（E19）”。 |

## 逐项核对结果

| 判据（synthesis rubric） | 结果 | 说明 |
| --- | --- | --- |
| 结论链接问题与证据 | 满足 | 各节标注 P、E 编号；E1—E49 与五个来源笔记逐条比对，事实条目与原文一致，第二轮三处证据矛盾均已消除。残留的索引与引证小缺口（E49 未纳入抬头范围与 Turn 来源事实、事件关联标识无证据条目、个别引证缺项）列为建议项。 |
| 共用领域模型的每个对象写明存在理由、必要性、身份与生命周期、关系和命名依据 | 满足 | 七个对象六项字段齐全；待处理输入的持有与提供方已改为因来源而异，与 E19、E39 和 DeepSeek 笔记一致。 |
| 没有以与来源同名或对齐作为设立或命名的理由 | 满足 | 七个对象的命名依据均为语义说明，来源名只作对照或证据。 |
| 问题域与解决方案域分开 | 满足 | 问题域写来源事实、失效与需求线索；解决方案域与两域评价标注条件性；输入队列所有权已作为项目约束留在解决方案域。 |
| 机制不冒充需求 | 满足 | 需求线索以可观察承诺为主，未引入具体实现结构。 |
| 候选有适用条件、代价与反例 | 满足 | 七行候选均含来源、适用条件、代价与反例；重试候选已按来源分列扩展点、无自动重试与内置策略；长度截断候选分别写明通用 Loop 与持久化 Runner。 |
| 交互方角色从来源事实识别，列出各来源对应方与证据定位，缺口照实标出 | 满足 | 六类角色与逐来源枚举表均有对应方与 E 编号，DeepSeek Inbox 归属已更正，缺口段与笔记一致。 |
| 条件性内容按需 | 满足 | 解决方案域、两域评价均标注条件性；未把候选写成已确认设计。 |
| 覆盖范围不虚报 | 满足 | 逐来源覆盖与未读范围对应笔记“证据缺口与范围限制”“特定机制与证据缺口”，未把定向选读写成完整覆盖；五个来源均无运行验证与笔记一致。 |

逐条证据核对（摘要）：E1—E7 对应 Claude Code 笔记“基本 Loop 与停止条件”“公开 Loop 与控制流”“工具与权限交界”“输入、中断与退出”“公开方案的证据边界”；E8—E16 对应 Codex“定义与职责边界”“领域模型”“执行流程”“控制语义”；E17—E28 对应 DeepSeek Harness“定义与边界”“领域模型”“执行流程”“异常、重试、取消与并发”；E29—E38、E49 对应 OpenCode“两层 Loop 与职责边界”“领域模型”“执行流程”“控制语义”；E39—E48 对应 Pi Agent“定义与职责边界”“领域模型”“执行流程”“控制语义”。除下文建议项所列不对应处外，均与原文一致。

## 阻断项

无。

## 建议项

1. 抬头注释（第 3 行）“结论链接问题 P01—P07 与证据条目 E1—E48”与“功能与非功能需求线索”（第 126 行）“（E9—E48）”未纳入新增的 E49；E49 已在第 21 行引用。建议把范围改为 E1—E49（功能线索相应改为 E9—E49）。
2. 第 25 行 Turn 的“来源事实”列为“E9、E18、E19、E23、E40”，未列出必要性（第 21 行）引用的 E29、E49（OpenCode 通用 `ai.loop` 无 Turn、持久化 Runner 的 Turn 由 durable Idle 划界）。建议补入。
3. 第 117 行“来源用 committed end、废弃与事件关联标识避免（E21、E14）”中 E14 未记录 `Event { id, msg }` 的 submission/turn ID 关联；该事实只在 codex 笔记“领域模型”Event 行（第 80 行），`evidence.md` 无对应条目。第二轮建议 8 只改了措辞。建议补一条 Codex 事件关联的证据条目，或收窄为 committed end 与 TurnAborted/TurnComplete 终态。
4. 第 127 行“已有宽限的来源设有限等待”所在句的引证为“E20、E21、E27、E37、E47、E48”，未引宽限证据 E13（Codex 100 毫秒）、E34（OpenCode 5 秒）。建议补入或单独标注。
5. 第 93 行历史与输入提供方“Pi Agent：包装器持有消息与输入队列”的引证“E5、E10、E20、E21、E41”漏 E39（Pi Agent 包装器持有消息、两个输入队列与 ActiveRun）。建议补 E39。
6. 第 21 行“OpenCode 通用 `ai.loop` 没有 Turn 类型”：E29 只记“不含会话、输入队列、所有权或恢复”，未提 Turn，结论来自笔记未见。建议按 E40 对 Pi Agent 的写法改为“笔记未出现 Turn 类型”，或注明属笔记范围内未见。
7. 第 68 行“被循环运行在 Step 边界领取”：Pi Agent 没有公共 Step（E40），其 steering 在当前 Turn 的工具结束后注入、follow-up 在自然停止前取出；Claude Code 的运行中输入在工具结束后进入同一 Turn（E5）。建议改为“下一请求前 / Step 或 Turn 边界”，避免暗示所有来源都按 Step 领取。
8. 第 22 行“通常有 Turn 标识（Codex Turn ID、DeepSeek 的 live Turn、Pi 的 turn 事件）”：`turn` 事件是生命周期事件而非标识。建议把 Pi Agent 的对应项改写为“turn_start/turn_end 事件”并注明不是标识，或只保留前两项。
9. 第 112 行失败结束列出“fatal 工具错误”，引证 E14、E24、E48 未含 E15（Codex“fatal 错误向 Turn 传播”）。建议补 E15。
10. “追踪与未决问题”段部分 P 的证据编号少于 `questions.md` 的“证据依据”：P01 缺 E8、E17、E29、E30、E39；P03 缺 E3、E4、E10、E15、E22、E24、E42；P04 缺 E29（第二轮建议 13 只补齐了 P05）。若非有意只列代表性条目，建议补齐或注明综合追踪只列主要条目。
11. 第 181 行未决问题“OpenCode 持久化 Runner 的截断行为与通用 Loop 不同，是否纳入需求待定（E36）”与 P04 修订后的“分别登记两种截断行为”措辞略有出入。建议统一为“需求阶段分别登记两种截断行为并确定取舍”。

## 可执行证据

不适用。综合产物未引用用例结果、测试通过或变异检查结果，五个来源笔记均声明未运行验证。审查期间只读运行了 `./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS`（`result: ok`，无诊断）和 `shasum -a 256` 核对四个冻结产物，结果与状态记录一致：synthesis `d44cd48de79f3f3ee373bc79f9a72261f0837a6747981e9ed429d09035985671`、evidence `6bd44f1f001661f026c8588734acbf788daeffa0303c443b021b95f1827edd0b`、questions `b567d11985923673e753156a4c4a39849f62735c4d5dcbbc0588524f51cb174b`、direction `8948f6de1337db38e104b7506dcc1f004b70dfaec5017aecf6e07515ec3d64a4`。

阻断项总数：0
建议项总数：11
