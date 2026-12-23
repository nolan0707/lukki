# 证伪审查记录（第二轮）

- 审查对象：`docs/topics/AGENT-001-AGENT-LOOP-REQUIREMENTS/synthesis.md`（冻结 revision 2，sha256 `5704e49c0ba9b3658d02a19d22926bf423907d5335a6c86acc4337269d64dbcc`）
- 判据：`docs/rubrics/common.md`、`docs/rubrics/synthesis.md`
- 核对范围：冻结产物 `synthesis.md`（revision 2）、`evidence.md`（revision 1）、`questions.md`（revision 2）、`direction.md`（revision 1）；上一轮审查记录 `review.md`；来源笔记 `docs/research/implementations/claude-code/README.md`、`codex/README.md`、`deepseek-harness/agent-loop.md`、`opencode/README.md`、`pi-agent/README.md`
- 工具检查：`./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS` 返回 `result: ok`，`diagnostics: []`，阶段为“证伪审查”，revision 15；四个冻结产物的 sha256 与状态记录一致。机械项不重复列为阻断项，以下只判语义质量。

## 第一轮问题处理情况

| 第一轮编号 | 处理结果 | 说明 |
| --- | --- | --- |
| B1 失败/废弃尝试与 E21 相反 | 已处理 | 第 103、139 行改为“成功消息或失败 Attempt 先追加到历史再发布 committed end，无法写入时为 abandoned”，第 181 行补入“失败但已提交的 Attempt 是否参与后续模型历史”未决问题，与 E21 一致。但第 40 行仍残留“提交、废弃或失败”并列的写法，见本轮建议项 1。 |
| B2 长度上限时是否执行工具与三条证据相反 | 已处理 | 第 111、122、158、181 行统一为不执行本批工具并单列 OpenCode 持久化 Runner 的续写策略；`questions.md` P04 已修订并登记修订记录。但 OpenCode 持久化 Runner 的“结算未完成工具”仍未登记，见本轮 B3。 |
| B3 DeepSeek 交互方列入不存在的“审批/问题扩展” | 已处理 | 第 81 行改为“request-error 扩展”。 |
| 建议 1 Turn 命名依据 | 已处理 | 第 24 行改为语义命名，来源 Turn 只作对照。 |
| 建议 2 OpenCode Turn 引证 | 部分处理 | 第 21 行改为“通用 `ai.loop` 没有 Turn 类型，持久化 Runner 在 Session 内以执行组织（E29、E30）”，不再以 E30 冒充 Turn 证据；但 OpenCode 笔记的持久化 Turn（durable Idle 划界）仍未被登记，见本轮建议项 2。 |
| 建议 3 Pi Agent 无 Attempt 概念 | 已处理 | 第 39 行改为“Pi Agent 笔记未出现 Attempt 概念”。 |
| 建议 4 终态后迟到事件 | 已处理 | 第 58 行只引 E2。 |
| 建议 5 模型提供方重试位置 | 部分处理 | 第 91 行改为“重试策略因来源而异（位置见候选表）”；但候选表第 155 行仍把 Codex、OpenCode 列入“Loop 不内置固定退避与次数”，见本轮 B2。 |
| 建议 6 DeepSeek 取消发起方 | 已处理 | 第 95 行改为“调用方 abort（默认清空 Inbox，可保留未开始输入）”。 |
| 建议 7 失效段补 DeepSeek | 已处理 | 第 122 行补入 E23。 |
| 建议 8 Claude Code Turn 口径 | 已处理 | 第 25 行补入公开 Turn 口径与不可直接等同声明；所引笔记小节名有误，见本轮建议项 3。 |
| 建议 9 事件候选的 Codex 来源 | 已处理 | 第 160 行改为“Codex 只有终态事件与无界通道”。 |
| 建议 10 步数还是 Turn 数 | 已处理 | 第 105 行改为“最大 Turn 数或预算（Claude Code `max_turns` 按 Turn 计数，E2、E6）”；计数单位的证据定位仍不准确，见本轮建议项 7。 |

## 逐项核对结果

| 判据（synthesis rubric） | 结果 | 说明 |
| --- | --- | --- |
| 结论链接问题与证据 | 部分不满足 | 各节普遍标注 P、E 编号；E1—E48 与五个来源笔记逐条比对，绝大多数一致。但待处理输入的持有方与所引 E39 相反（B1），重试候选的来源列与 E12、E35 相反（B2），长度截断的结论对 OpenCode 持久化 Runner 过度概括（B3）。 |
| 共用领域模型的每个对象写明存在理由、必要性、身份与生命周期、关系和命名依据 | 部分不满足 | 七个对象六项字段齐全；但“待处理输入”的持有与提供方结论与来源事实相反（B1）。 |
| 没有以与来源同名或对齐作为设立或命名的理由 | 满足 | 各对象命名依据均为语义说明，来源名称只作对照。 |
| 问题域与解决方案域分开 | 基本满足 | 解决方案域整节标注条件性；但“待处理输入由 Session/Runtime 提供”属于设计边界判断，被写入共用领域模型并当下来源事实（见 B1）。 |
| 机制不冒充需求 | 满足 | 需求线索以可观察承诺为主，未引入具体实现结构。 |
| 候选有适用条件、代价与反例 | 部分不满足 | 七行候选均含来源、适用条件、代价与反例；但重试候选把内置固定策略的 Codex、OpenCode 列为“不内置固定退避与次数”的来源（B2）。 |
| 交互方角色从来源事实识别，列出各来源对应方与证据定位，缺口照实标出 | 部分不满足 | 六类角色均有各来源对应方与 E 编号，缺口段与笔记一致；但 DeepSeek 的 Inbox 被归到 Session、待处理输入被统归 Session/Runtime（B1）。 |
| 条件性内容按需 | 满足 | 解决方案域、两域评价均标注条件性，未把候选写成已确认设计。 |
| 覆盖范围不虚报 | 满足 | 取证缺口逐来源对应笔记“证据缺口与范围限制”“特定机制与证据缺口”，未把定向选读写成完整覆盖；“五个来源均无运行验证”与笔记一致。 |

逐条证据核对（摘要）：E1—E7 对应 Claude Code 笔记“基本 Loop 与停止条件”“公开 Loop 与控制流”“工具与权限交界”“输入、中断与退出”“公开方案的证据边界”（E2、E6 所引“消息与结果”小节名不存在，见建议项 3）；E8—E16 对应 Codex“定义与职责边界”“领域模型”“执行流程”“控制语义”；E17—E28 对应 DeepSeek Harness“定义与边界”“领域模型”“执行流程”“异常、重试、取消与并发”；E29—E38 对应 OpenCode“两层 Loop 与职责边界”“领域模型”“执行流程”“控制语义”（E36 漏记持久化 Runner“结算未完成工具”，见 B3）；E39—E48 对应 Pi Agent“定义与职责边界”“领域模型”“执行流程”“控制语义”（E41 把 prepareNextTurn 写成每次请求前可执行，见建议项 14）。除下文所列不对应处外，均与原文一致。

## 阻断项

### B1 待处理输入的持有与提供方写成 Session/Runtime，与所引 E39 及 DeepSeek 笔记相反

- 引用原文（`synthesis.md` 第 66—68 行，待处理输入·必要性、身份与生命周期、与其他对象的关系）：“输入的持久化和所有权属于 Session/Runtime，但“何时领取、进入哪个请求”是 Loop 的决策。”“由相邻能力持有和标识，Loop 只按接口领取；领取后进入 Turn 或 Step 的输入集合。”“由 Session/Runtime 提供；被循环运行在 Step 边界领取。”
- 引用原文（`synthesis.md` 第 81 行，交互方与场景表）：“DeepSeek Harness | Agent 工厂与生命周期服务、Session（历史、事件、Inbox）、Tools 调度器、LLM 适配器、request-error 扩展、Assistant 流观察者 | E17、E19、E20、E21、E25、E26、E27”。
- 引用原文（`synthesis.md` 第 93 行，角色表）：“历史与输入提供方 | 提供派生历史供请求快照使用，提供待处理输入，并接收已提交消息 | DeepSeek Harness：Session；……Pi Agent：包装器持有消息；…… | E5、E10、E20、E21、E41”。
- 引用原文（`evidence.md` E39）：“Pi Agent 有低层 `agentLoop`/`agentLoopContinue`（返回事件流，结果是本次新增消息）与有状态 `Agent` 包装器（持有消息、工具、两个输入队列、监听器与 ActiveRun）”。
- 引用原文（`deepseek-harness/agent-loop.md`“领域模型”Agent / Session 行）：“`ReactLoopAgent` 驱动一个 Session，两者共用 `SessionId`；实例持有 Session、模型、Inbox、scope 和内部 phase”；`pi-agent/README.md` 第 48 行：“有状态 `Agent` 包装器持有消息记录、工具、模型配置、两个输入队列、监听器和当前活动运行（ActiveRun）”。
- 违反的标准：`common.md` 阻断项 1（结论没有证据支持）、阻断项 2（证据与结论矛盾）；`synthesis.md` 阻断项“结论链接问题与证据”“交互方角色从来源事实识别，列出各来源对应方与证据定位”。
- 为何阻断：待处理输入的必要性同一句所引的 E39 就写明 Pi Agent 包装器持有两个输入队列，DeepSeek 笔记写明 Inbox 由 `ReactLoopAgent`（Loop 驱动器）持有，而不是 Session；交互方表又把 DeepSeek 的 Inbox 归到 Session。方向与 P07 明确把“输入队列所有权是否属于 Loop”列为待决策的边界，综合却在共用领域模型里把它写成来源事实，且与同段引用证据相反。需求基线会据此把输入队列所有权写成相邻能力的既定职责，与 Pi Agent、DeepSeek Harness 两个来源的实现相悖。应区分“持久化归 Session”与“队列持有方因来源而异”，或把该边界判断移入解决方案域并标明是项目选择。

### B2 重试候选把内置固定策略的 Codex、OpenCode 列为“Loop 不内置固定退避与次数”的来源，且写错 OpenCode 重试位置

- 引用原文（`synthesis.md` 第 155 行，候选机制与取舍第 2 行）：“| 重试作为尝试层扩展点，Loop 不内置固定退避与次数 | DeepSeek、Pi Agent、Codex 采样层、OpenCode 传输层 | 重试策略依赖错误分类与 Provider | 调用方需自行提供策略；无扩展时失败直接结束 |”
- 引用原文（`evidence.md` E12）：“重试位于单次 Step 的采样请求层，可重试错误经分类、退避并在等待时仍响应取消”；`codex/README.md` 第 128 行：“stream_max_retries 限制普通流重试……可重试错误经过分类、退避和 服务端重试建议”。
- 引用原文（`evidence.md` E35）：“OpenCode 模型重试按错误类型、已有输出和恢复分类决定，退避等待可取消；具体次数、退避与上限数值是项目特定策略”；`opencode/README.md` 第 146 行：“通用预算为 10 次、2 秒指数退避、单间隔上限 10 秒并加随机抖动（jitter）”；该行阅读记录位于 `session/runner/retry.ts`、`model-retry.ts`，不在传输层。
- 引用原文（`questions.md` P05）：“若来源都把重试放在 Provider 或扩展层、Loop 不内置固定退避和次数，则重试作为扩展点而非 Loop 承诺”。
- 违反的标准：`common.md` 阻断项 2（证据与结论矛盾）、阻断项 4（问题前提不成立）；`synthesis.md` 阻断项“结论链接问题与证据”“候选有适用条件、代价与反例”。
- 为何阻断：按本综合自己的归属，Codex 的采样请求层就是 Step 内、Loop 侧，且内置错误分类、退避、`stream_max_retries`；OpenCode 的重试在持久化 Runner 的重试模块（不是“传输层”），内置按错误类型分类和固定次数、指数退避。两者都与候选定义“Loop 不内置固定退避与次数”相反，只有 DeepSeek（扩展点）和 Pi Agent（无自动重试）支持该候选。这是第一轮建议 5 未处理完的残留。P05 的条件“来源都把重试放在 Provider 或扩展层”同样不成立，需求基线若据此把重试写成纯扩展点并引四个来源，会把两个内置策略的来源误写成反例。

### B3 “长度上限的 Step 不执行本批工具”对 OpenCode 持久化 Runner 过度概括，与来源笔记的对比表述相反

- 引用原文（`synthesis.md` 第 111 行，结果·受限结束）：“长度上限的 Step 不执行本批工具（E23、E36、E42），OpenCode 持久化 Runner 对连续截断另有续写策略（E36）。”
- 引用原文（`synthesis.md` 第 122 行，失效）：“长度截断后继续执行工具造成状态不一致：DeepSeek Harness、OpenCode 与 Pi Agent 都不执行本批工具（E23、E36、E42）。”
- 引用原文（`evidence.md` E36）：“通用 Loop 在输出长度上限时不执行该 Step 的工具；持久化 Runner 连续截断时尝试续写，最近三条 Assistant 都为 length 后以 output-limit 失败”。
- 引用原文（`opencode/README.md`“控制语义”通用 Loop 停止行、Runner 输出截断行）：“长度达到上限时不执行该 Step 的工具，测试确认没有工具结果。”“与通用 Loop 不同，Runner 会结算未完成工具，并在连续长度截断时尝试继续”。
- 引用原文（`evidence.md` E32）：“本地工具在模型流期间启动独立 fiber，可与响应流及其他工具并行，但下一模型 Step 前必须读完响应流并等待工具结算”；`questions.md` P04：“且长度截断的 Step 都不执行本批工具，则要求结束原因可区分、长度截断的 Step 不执行工具”。
- 违反的标准：`common.md` 阻断项 2（证据与结论矛盾）、阻断项 1（结论没有证据支持）；`synthesis.md` 阻断项“结论链接问题与证据”。
- 为何阻断：来源笔记明确把持久化 Runner 与通用 Loop 对比——“与通用 Loop 不同，Runner 会结算未完成工具”，而本地工具在模型流期间就已启动 fiber（E32），所以 Runner 在长度截断时并不是“跳过本批工具”；无论“结算”的结果是完成还是错误，笔记的对比都说明两者行为不同。E36 漏记了“结算未完成工具”这半句，综合第 111、122 行又把 OpenCode 整体写成“不执行本批工具”，P04 的条件也把它当作全来源一致。需求基线会据此写出“长度截断的 Step 一律不执行工具”的通用承诺，与 OpenCode 产品主路径（持久化 Runner）的事实冲突。应分别登记通用 Loop 与持久化 Runner 的截断行为。

## 建议项

1. 第 40 行 Attempt 生命周期“以提交（committed）、废弃（abandoned）或失败结束”把流终止原因“失败”与提交边界“提交/废弃”并列，而 E21 明确失败 Attempt 也会先追加到 Session 再发布 committed end，重新引入了第一轮 B1 的混淆。建议改为“以提交或废弃结束；失败是流终止原因，可与提交并存”。同句“已发出的请求不被后续输入改写（E20、E21）”的 E21 不支持该事实，E20、E41 才支持。
2. 第 21 行 Turn 必要性以 OpenCode 作为“没有 Turn 归属”的对照，但 `opencode/README.md`“领域模型”明确有 Turn：“由 durable Idle 消息划界：自上一个 Idle 以来的所有 Step 属于同一 Turn”。`evidence.md` 没有对应条目。建议补一条 OpenCode Turn 定义证据，并把必要性改为 OpenCode 持久化 Runner 同样以 Turn 归属 Step 与输入提升。
3. E2、E6 与 `synthesis.md` 第 25 行引用的 claude-code 笔记小节“消息与结果”不存在；ResultMessage 后迟到事件、结果子类型、Turn 定义与预算检查位于“公开 Loop 与控制流”（笔记第 88—92 行）。建议统一改为该小节名。
4. 第 91 行模型提供方“超时多数是 Provider/SDK 的请求超时（E45）”：只有 E45 这样表述；Codex 的 SSE 空闲超时（E16）、OpenCode 的 WebSocket chunkTimeout（E38）同属传输层，DeepSeek 无内置超时（E28）。“多数”缺少引用支持，建议补 E16、E38 或改为“已确认的超时多为传输层超时”。
5. 第 95 行取消发起方把 OpenCode 的 `awaitIdle` 列为发起方；`awaitIdle` 是等待静止的接口，不是取消发起方。建议改为“`interrupt`（以 `awaitIdle` 等待收敛）”。
6. 第 104 行场景 4“不含工具调用时 Step 结束，Turn 按停止条件结束或继续（E10、E22、E42）”中的 E42 只说明 stopReason 为 error/aborted 时不执行工具、不读 follow-up，以及 length 时生成错误结果，不支持“不含工具调用时结束”。建议改引 E10、E22、E43 或删去 E42。
7. 第 105 行“`max_turns` 按 Turn 计数，E2、E6”：计数单位（每个含工具调用的 Turn 加最后一次纯文本响应）在 claude-code 笔记“公开 Loop 与控制流”（第 88、92 行），E2、E6 条目未记录。建议补证据条目或在正文标明笔记定位。
8. 第 117 行“来源用 committed end、废弃与 Turn 归属避免（E21、E14）”中的“Turn 归属”在 E14 中没有对应内容；Codex 笔记的 `Event { id, msg }` 以 submission/turn ID 关联（第 80 行）未进入证据。建议补证据或收窄表述。
9. 第 120 行“来源区分取消接受与静止，并设有限宽限（E13、E34、E47）”：E47 讲的是监听器完成语义，不是取消宽限；Pi Agent 也没有有界宽限（笔记第 160 行“永不 settle 的工作无法仅靠 abort 保证及时完成”）。建议把 E47 与“有限宽限”分开写。
10. 第 127 行非功能线索“取消有界等待”：只有 Codex（100 毫秒，E13）与 OpenCode（5 秒，E34）有有界宽限；DeepSeek 等待已启动调用收敛但未给出时限（E26），Pi Agent 是协作式 AbortSignal 且无超时（E44、E45）。建议限定为“已有宽限的来源设有限等待”，不写成跨来源共性。
11. 第 148 行“输入持久化、运行外观、会话存储与恢复由相邻能力承担（E19、E29、E30）”：E19 描述的是 DeepSeek 的 Inbox（由 `ReactLoopAgent` 持有），E29 说明 OpenCode 通用 Loop 没有会话与输入队列，都不支持“输入持久化由相邻能力承担”。建议只引 E29、E30 支持会话/恢复，或改写为项目约束并去掉 E19。
12. 第 164 行“若某来源不把结果写入历史（OpenCode 通用 `ai.loop` 在内存列表上操作，E29）”：E29 说明通用 Loop 会把 assistant 与 tool 消息组成下一请求，结果确实进入内存消息列表，只是不进入持久会话。建议改为“提交边界退化为内存消息列表”。
13. 第 180 行 P05 追踪只列“E12、E13、E25、E26、E34、E44、E47、E48”，`questions.md` P05 的证据依据还包含 E28、E35。建议补齐 E28、E35。
14. `evidence.md` E41“每次模型请求前可执行 prepareNextTurn、prepareRequest……”：按 `pi-agent/README.md` 第 84、100 行，prepareNextTurn 在后续 Turn 前执行，prepareRequest 才在每次模型请求前执行。建议拆开表述。
15. 第 22 行 Turn“在首个 Step 之前产生”：Pi Agent 的 Turn 是一次助手响应及其工具结果（E40），Claude Code 公开 Turn 是一次模型输出及可能的工具执行（笔记第 88 行），都没有“首个 Step 之前”的层次。建议限定为有独立 Step 的来源或改为“在本次 Turn 的模型请求之前产生”。
16. 第 156 行候选第 3 行代价“Pi Agent 只在整批顺序声明下退化”：Pi Agent 的工具在模型响应完成后才执行（`pi-agent/README.md` 第 101 行），并不属于“响应完成前启动工具”的来源，放在该行代价列容易误读。建议说明 Pi Agent 的并行默认与 sequential 退化属于另一候选，或删去。
17. 第 23 行 Turn“可携带输入（next-turn 与 next-step，E19）”：按 DeepSeek 笔记，next-step 输入进入当前 Turn 的下一 Step，next-turn 输入属于下一 Turn，不是由当前 Turn 携带。建议写清两种输入分别进入当前 Turn 的 Step 还是下一 Turn。

## 可执行证据

不适用。综合产物未引用用例结果、测试通过或变异检查结果，五个来源笔记均声明未运行验证。审查期间只读运行了 `./target/debug/research-workflow check --topic AGENT-001-AGENT-LOOP-REQUIREMENTS`（`result: ok`，无诊断）和 `shasum -a 256` 核对四个冻结产物，结果与状态记录一致：synthesis `5704e49c0ba9b3658d02a19d22926bf423907d5335a6c86acc4337269d64dbcc`、questions `86e06860f9940e0e7ffb1d5f96e3f9251608eab660b1428cfb2e9600dbeaa9b5`、evidence `d0f8e6ad4e4e4cc0e301b9b30d7a53dfd1fdc1ed92aa24d85712ae46f48eae5e`、direction `8948f6de1337db38e104b7506dcc1f004b70dfaec5017aecf6e07515ec3d64a4`。

阻断项总数：3
建议项总数：17
