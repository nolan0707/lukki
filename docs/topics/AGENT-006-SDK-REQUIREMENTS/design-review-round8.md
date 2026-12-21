# AGENT-006-SDK-REQUIREMENTS 方案设计独立审查记录（第八轮复评）

审查对象：`design.md`、`design-overview.excalidraw.md`、`design-system.excalidraw.md`、`design-overview.svg`、`design-system.excalidraw.svg`、`contract-verification/AGENT-006-sdk/`（代码、`tests/`、`mutation-check.sh`、`README.md`）、`contract-review.md`、`docs/research/implementations/rust-std/trait-design.md`
对照规范：`docs/WORKFLOW.md`（领域模型、方案设计、方案设计 rubric R1—R14、审查）
冻结需求基线：`requirements.md`（sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与第七轮记录一致，未改动）
审查立场：独立审查者，只尝试证伪，不润色文字。前七轮记录见 `design-review.md`、`design-review-round2.md` 至 `design-review-round7.md`。

## 结论

**不通过。**

用户在确认关卡提出的三点意见中，提供方 trait 按职责拆分并改名、`Conversation` 与运行组件内部会话实例分开这两点已有实质落实：`Engine`（5 个方法）与 `ConversationChannel`（5 个方法）拆分与 `contract.rs` 一致，DQ2 给出标准库范式对照与命名依据，DQ1 分别命名并写明两者对应关系，`c01_c1`—`c01_c3` 与 `app_caller_keeps_conversation_across_internal_session_swap` 有对应断言，重新运行的 84 个场景用例、14 个探针、6 个 `caller_roles` 测试函数与 41 项变异检查全部复现一致。

但以下四点未闭环：设计总图的正文嵌入链接指向不存在的文件，正文看不到图；图源文件与嵌入的 SVG、正文、契约之间存在实质性不一致（包括把被否决的 `session` 参数画回会话通道）；领域模型表没有按 `WORKFLOW.md`“领域模型”第 4 条逐对象写明关系；正文仍有四处把公开对象称作 `session` 并引用契约中不存在的字段 `e.session`。阻断项 B19—B22。

## 阻断项

- **B19 设计总图未嵌入正文，图片链接失效。**
  - 原文：`design.md:737`“两张图都嵌入在正文中，源文件在同目录”；`design.md:747`“![设计总图](design-overview.excalidraw.svg)”；`design.md:892`“两张图导出为 SVG 嵌入正文”。
  - 事实：`docs/topics/AGENT-006-SDK-REQUIREMENTS/` 中没有 `design-overview.excalidraw.svg`，只有 `design-overview.svg`（`design-system.excalidraw.svg` 存在，系统总体图可显示）。`find` 全仓库只有这一个 `design-overview*` 的 SVG。
  - 违反：用户第三点意见“正文可见的总体图（系统总体图与设计总图）存在”；R11“设计总图画出消费者、对外能力、关键流程、状态与终态、提供方端口，并与正文一致”；`WORKFLOW.md:189` 要求设计总图与正文逐项核对。
  - 阻断理由：读者在正文中看不到设计总图，文档对“两张图都嵌入”的陈述与磁盘不符。这是交付物缺失，不是排版问题。

- **B20 图源文件、嵌入的 SVG 与正文/契约不一致。**
  - 原文 1：`design-overview.excalidraw.md:83-87`
    ```
    ConversationChannel::submit
    (session, input_id,
    input, delivery) ^tx000060
    ```
    它与 `contract.rs:920` `fn submit(&self, input_id: &InputId, input: &Input, delivery: Delivery) -> Disposition;`、`design.md:575`“该会话通道的 `submit(input_id, input, delivery)`”、DQ2 候选比较 b“会话操作用 `self` 指明作用对象，不用再传标识”（`design.md:244`）矛盾；同目录本次嵌入的 `design-overview.svg` 写的是 `submit(input_id, input, delivery)`，没有 `session`。源文件把本轮改掉的问题（会话操作还要传会话标识）画了回来。
  - 原文 2：`design-system.excalidraw.svg` 的 `Client` 框第一行是“open / state / describe 查询”，而 `design.md:541` 的 `Client` 对外操作是 `open_with` 等 17 项，没有 `describe`；`describe` 是 `Engine` 的方法（`contract.rs:894`），`design.md:573` 也写“查询类操作经 `Engine::describe` 读取”。同一图的源文件 `design-system.excalidraw.md` 写的是“Client\nopen / state / 查询 / create_conversation / resume_conversation / close / respond”。
  - 原文 3：两份图源与对应 SVG 的文本多处不同，例如 `design-system.excalidraw.md`“内部会话实例 A → 内部会话实例 B（可更换）”对 SVG“……（压缩、内部重启或缓存替换时更换）”，SVG 另有源文件里没有的箭头标签“只用公开类型”“RawEventSink 回传”“一一对应”。`design.md:743`、`:749` 指定 `.excalidraw.md` 为“源文件”，但按源文件无法得到嵌入的图。
  - 违反：R11“设计总图……与正文一致”；`design.md:737` 自己声明的“与上文逐项核对以正文为准”；用户第三点意见。
  - 阻断理由：嵌入后正文可见的图与源文件、正文、契约三处不一致；其中 `session` 参数直接与本轮核心决策（DQ2 由职责拆分消除会话标识外泄）矛盾。

- **B21 领域模型没有按对象写明“关系”。**
  - 原文：`design.md:514`“每个对象写明存在理由、去掉或合并后的后果、身份与生命周期、关系与命名依据。”表头（`design.md:516`）是“对象 | 存在理由 | 必要性（去掉或合并会怎样） | 身份与生命周期 | 名称依据”，共 5 列，没有“与其他对象的关系”列。
  - 事实：表中只有 `Subscription`（“经 `Conversation::subscribe` 创建”）和 `ConversationChannel`（“与调用方会话一一对应”）、`Engine`（“SDK 持有”）、`EngineDescription`（`Engine::describe` 返回）等少数行顺带提到关系；`Client`、`Conversation`、`Submission`、`Input` 及各行值类型没有写明包含、引用还是引用计数，也没有写明一对多（例如一个 `Client` 持有多少个 `Conversation`、一个 `Conversation` 可有多少个 `Subscription`）。`WORKFLOW.md:121` 第 4 条要求“与其他对象的关系：包含、引用，一对一还是一对多”。
  - 违反：`WORKFLOW.md:116-122`“领域模型”（用户第二点意见明确要求核对“关系”）；R9“领域模型的每个对象写明存在理由、必要性、身份与生命周期、关系和命名依据”。
  - 阻断理由：文档声称写了关系和逐对象写明关系不一致；核心对象之间的关系只能从总体图和别处推断，不满足领域模型要求，也是本轮用户意见中唯一未被落实的书面条目。

- **B22 正文仍以 `session` 称呼公开会话对象，并引用契约中不存在的字段 `e.session`。**
  - 原文：`design.md:291`“`session.wait(&sub, timeout_ms())` 返回 `WaitOutcome::Completed(SettledOutcome{..})`”；`design.md:315`“F04-S1 断言 `e.session` 与 `e.input`”；`design.md:337`“`session.respond("req-2", Reply::Deny)` 会变成回调返回值”；`design.md:501`“`History { records, start, complete }`，`session.history()` 直接返回”。
  - 事实：公开类型是 `Conversation`（`contract.rs:1024`），方法为 `Conversation::wait`（`:1042`）、`Conversation::respond`（`:1066`）、`Conversation::history`（`:1056`）；事件字段是 `Event.conversation: ConversationId`（`contract.rs:641`），没有 `session` 字段。本设计 DQ1 候选比较 d 与本轮用户意见都把“公开对象与内部会话同名/同词”定为要消除的问题。
  - 违反：R9（领域模型、对外契约、类型相互一致）；审查阻断项 2（证据与结论矛盾：DQ4、DQ5、DQ6、DQ13 的候选比较引用的不是冻结契约里的名称）；用户第一、二点意见中“边界内外同词不同义已分别命名”。
  - 阻断理由：同一份设计文档一边论证必须用 `Conversation` 避免与会话实例混淆，一边在四处沿用 `session` 并写出不存在的 `e.session`。读者据正文写成代码会编译失败或重新引入被否决的命名。

## 建议项

- S31 `design.md:235` 把标准库 trait 命名观察（“已读 trait 名称是能力动词或承担者名词”）的判据标成“需求 C05”。C05 是分发与依赖声明约束，与 trait 命名、职责划分没有对应；建议改标 `C01`、`N02` 或 `本质推导`，或补充 C05 与本条的关系。
- S32 `design-system.excalidraw.svg` 的 `Conversation` 框写“id = ConversationId（SDK 签发，账期不变）”，“账期”应为“存续期间”（`design.md:519` 写“在句柄存续期间不变”）。
- S33 `design.md:580` 关键流程 8“入口内已在使用的同类会话返回 `Occupied`”中“同类会话”含义不明，建议改为“同一会话”。
- S34 `design.md:749` 设计总图说明只列“提供方接口（`Engine` 与 `ConversationChannel`）”，SVG 中还画了 `EngineDescription` 字段、`RawEventSink` 与九步关键流程，说明可与之对齐；`design-system.excalidraw.md:2/…`（源文件说明行）只写经 `Engine` 访问，SVG 写 `Engine / ConversationChannel`。
- S35 `design.md:617` 契约走查把 `Client::create_conversation`、`Client::resume_conversation` 与在 `Conversation` 上的 `replace` 并列为一行，`replace` 的所有者不同，建议分开列。
- S29、S30（前轮未处理，维持）：`contract-review.md` 只有七轮汇总没有逐轮原文；形态替身仍用 `for _form in 0..2`（`caller_roles.rs:1101`、`:1114`、`:1146`、`:1514`，`use_cases_n.rs:48`、`:97`），未标注两种形态。

## 用户三点意见与“领域模型”要求的逐项核对

1. **提供方 trait 按职责拆分、命名有依据、符合标准库范式与 SOLID：已落实。**
   - `contract.rs:891-930`：`Engine` 5 个方法（`start`、`describe`、`open`、`resume`、`shutdown`），`ConversationChannel` 5 个方法（`submit`、`interrupt`、`respond`、`history`、`replace`），`EngineDescription` 为值类型事实；`design.md:252` 实现记录与之一致。
   - `design.md:227-251`（DQ2）给出候选 a—d、`rust-std` 来源对照（标准库“一 trait 一能力”“工厂与产物分开”“只读事实用值类型”“抽象由使用方定义”“名称说能力不说架构位置”与 API Guidelines C-OBJECT/C-SEALED/C-GENERIC）、假设 A2 与推翻条件；`design.md:523-524` 写明 `Engine` 不叫 Port 的理由与 `ConversationChannel` 的命名依据。`rust-std` 笔记已登记在 `evidence.md:14`、`:25` 与 `docs/research/sources.md`，覆盖方式为固定版本路径核对加定向选读，未夸大为全覆盖。
   - 小问题见 S31。
2. **正文可见的总体图（系统总体图与设计总图）：未落实。** 系统总体图可显示，设计总图链接失效（B19）；图源与嵌入图、正文、契约不一致（B20）。
3. **`Conversation` 是调用方可见的持续会话，内部会话实例更换不影响句柄，不暴露内部对象：已落实。**
   - `contract.rs:1019-1027` 类型文档明确“不是运行组件内部的会话实例”；`RawEvent` 无会话字段（`:874-880`），所属会话由回退入口决定；`Engine::open/resume` 与 `ConversationChannel::replace` 只接收 SDK 签发的 `ConversationId` 与 `RawEventSink`（`:896-929`）；`ConversationChannel` 文档写明内部实例更换在通道背后，不改变序号与历史（`:910-917`）。
   - `design.md:519`、`:536`、`:567`、`:591` 写明身份、生命周期、同词不同义的对应与不变量；`tests/use_cases_n.rs:330-411` 的 `c01_c1`—`c01_c3` 与 `tests/caller_roles.rs:1911-1940` 有断言，全部通过。
   - 遗留的 `session` 称呼见 B22。
4. **`WORKFLOW.md`“领域模型”要求：部分落实。** 存在理由、必要性、身份与生命周期、命名依据逐行有写，未以来源同名或对齐作理由（`design.md:516-532`）；“关系”项缺失（B21）；同词不同义的两组对象已单列并写明对应（`design.md:534-537`）。

## 已核对项（R1—R14）

- R1（通过）：`requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，与第七轮一致；设计只引用 F/N/C 编号。
- R2（通过）：四类角色均有使用方代码；`app_caller_uses_sdk` 内含 69 个不重复的判定场景编号，覆盖全部 69 个；其余四个角色函数 6 个测试函数与 `design.md:21` 一致。
- R3（通过）：设计要求表（`design.md:160-180`）对 F01—F10、N01—N03、C01—C05 与六条不变量均有对应行。
- R4（通过）：13 个 DQ 均有候选与最简基线；DQ2 有 a—d 四个候选。
- R5（通过）：13 个 DQ 均有来源对照与判据类型；DQ2 增加了 `rust-std` 对照。
- R6（通过，除 S31 的标签问题）：硬约束淘汰、使用方代码比较、假设 A1—A13 登记保持。
- R7（通过）：各决策有选择、拒绝理由、后果与风险、推翻条件、实现记录。
- R8（通过）：公开类型均有使用者；枚举变体可达；`Cargo.toml` 无外部依赖。
- R9（**不通过**）：B21（领域模型缺“关系”）、B22（名称与契约不一致）。其余对象说明、同词不同义处理符合要求。
- R10（通过）：对外操作、返回值/错误/枚举变体、公开类型构造/读取方、调用方义务完整；`Contract` 客户端操作与 `design.md:541-545` 一致。
- R11（**不通过**）：B19（设计总图未嵌入）、B20（图与正文/契约不一致）。
- R12（通过）：见“可执行证据”；复跑结果与 `design.md:753`、`:757`、`:761`、`:765`、`:893` 及 `README.md` 一致。
- R13（通过）：非目标、未解决限制、外部依赖、后续待办明确。
- R14（通过）：高风险决策有推翻条件与对应验证场景；第七轮 B1—B18 均已闭环。

## 可执行证据

运行前 `pgrep -fl "cargo|rustc"` 过滤 `.cargo` 路径的无关进程后无匹配。

1. `cargo test -p agent006-sdk-contract --locked`（仓库根目录）：**已复现**。
   - 结果：lib 0、`caller_e2e` 1、`caller_roles` 6、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 13，全部通过，0 失败。
   - 场景用例 40+31+13 = 84，与 `design.md:757`、`:893`、`README.md`“场景用例 84 个”一致；其中 69 个判定场景各有对应命名用例（脚本按 `requirements.md` 的 69 个场景编号比对，无缺失），另有 15 个约束用例（含 `c01_c1`—`c01_c3`）；探针 14 个与 `design.md:761` 一致；`caller_roles.rs` 6 个测试函数与 `design.md:21`、`:757` 一致。
2. `bash contract-verification/AGENT-006-sdk/mutation-check.sh`：**已复现**。
   - 41 条变异全部输出“已发现 …（用例失败）”；无“无效变异”“未发现”“跳过”；脚本退出 0。
   - 运行前后 `src/minimal.rs` sha256 均为 `f68a390a0eccc363298cbd4bfd2822f003f4a7aa4fa1942142bf73cfa23d12d7`，文件已恢复。
   - 与 `design.md:753`、`:765`、`:893`、`README.md` 的“41 项全部为有效变异且被用例发现”一致。
3. `design.md:24-154` 嵌入的 `caller_e2e` 原文与 `contract-verification/AGENT-006-sdk/tests/caller_e2e.rs` 逐字比对：**一致**。
4. 图表文件核对：**发现不一致**。
   - `docs/topics/AGENT-006-SDK-REQUIREMENTS/design-overview.excalidraw.svg` 不存在（B19）；`design-overview.svg` 存在。
   - `design-overview.excalidraw.md:83-87` 的 `(session, input_id, input, delivery)` 与 `contract.rs:920` 不一致（B20）。
   - `design-system.excalidraw.svg` 的 `Client` 框含 `describe`，源文件 `design-system.excalidraw.md` 与正文均无 `Client::describe`（B20）。
5. `requirements.md` sha256 为 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5`，未改动。
6. 代码核对：`contract.rs:891-930` 的 trait 方法数（5+5）与 `design.md:252` 一致；`contract.rs:641` `Event.conversation` 与 `design.md:315` 的 `e.session` 不一致（B22）；`contract.rs:1024-1074` 的 `Conversation` 方法与 `design.md:543` 一致。

阻断项总数：4（B19、B20、B21、B22）
建议项总数：5 新增（S31—S35），另有前轮维持 2 项（S29、S30）

---

## 复评结论（第九轮，revision 39）

审查对象：`design.md`（sha256 `1abb8d10fade8afee8c369f7d3348fde1564e601bb8ef17ebfea88ba8dab53cd`，revision 3，状态 revision 39）、`design-overview.excalidraw.md`、`design-system.excalidraw.md`、`design-overview.svg`、`design-system.excalidraw.svg`。冻结需求基线 `requirements.md` sha256 未变（`9ac1dff3…`）。契约验证代码全部文件 sha256 与第八轮相同，未改动。

### 结论

**不通过。** 剩余阻断项 1 项（B23）。第八轮阻断项 B19、B21、B22 已闭环；B20 的 `session` 参数、`Client::describe`、`账期` 与系统总体图源/图不一致已处理，但设计总图的图源文件内部仍保留修订前的旧图数据，未闭环。建议项 S31—S35 已处理；S29、S30 维持。

### 阻断项

- **B23 设计总图源文件 `design-overview.excalidraw.md` 的 Drawing 数据仍是修订前场景，与同文件的 Text Elements 段和嵌入的 `design-overview.svg` 不一致。**
  - 原文：`design.md:750`“源文件 `design-overview.excalidraw.md`”；`design.md:737`“与上文逐项核对以正文为准”。该文件 `excalidraw-plugin: parsed`，其 `## Drawing` 的 `compressed-json` 解码后（130 个元素、77 个文本）的标题是“消费者经由对外能力使用 SDK，通过 RuntimePort 访问运行组件；下方为关键流程与状态机”，提供方接口是“提供方端口 / RuntimePort / info / start / effective_config / extensions / set_sink / open_session / resume_session / replace_session / submit / interrupt / respond / history / shutdown”，关键流程是“RuntimePort::start”“Session::submit”“RuntimePort::submit”“(session, input_id, …”“RuntimePort::respond”“resume_session”“SessionState”“create_session：Client::create_session → RuntimePort::open_session → Session{id}”“取消：Session::interrupt → CancelOutcome{…}；Client::cancel_scope 查询 CancelScope{Session, Client}”。
  - 事实：同一文件的 `## Text Elements` 段已是新名称（`Engine`、`ConversationChannel`、`Conversation`、`open(conversation, sink)`、`ConversationChannel::submit (input_id, input, delivery)` 等），`design-overview.svg` 也与新名称一致；但 Drawing 数据是 revision 2 以前的 `RuntimePort`/`Session`/`open_session` 场景。按 `design.md:750` 指定的源文件在 Obsidian/Excalidraw 中打开，看到的是已被否决的 19 方法单接口与会话同名方案，不是嵌入正文的图。
  - 违反：R11“设计总图……并与正文一致”；用户第三点意见（图与正文一致）；`WORKFLOW.md:189`“图与正文不一致时以正文为准，并修正其中错的一方”；`design.md:737` 的“源文件在同目录”说明。
  - 阻断理由：源文件不是嵌入图的来源，且其可见内容与冻结契约的核心决策（DQ2 拆分、DQ1 命名）相反；这是图源本身的事实错误，不是排版问题。

### 建议项

- S36 `design-overview.svg` 写 `open(conversation, sink)`，`design.md:574` 关键流程 2 写 `Engine::open(id, sink)`（`contract.rs:896` 参数名是 `conversation`）；`design.md:580` 与 SVG 的 `resume` 用 `id`。建议正文与图统一参数名，或统一以 `id` 指 `ConversationId`。
- S37 `design-system.excalidraw.svg` 的 `Client` 框写 `open`，正文与契约的入口是 `open_with`（`design.md:541`、`contract.rs:942`）；建议与正文一致。
- S38 `design-overview.excalidraw.md` 的 Text Elements 标题行写“通过提供方接口 Engine 访问运行组件”，SVG 写“Engine / ConversationChannel”；建议一致。

### 第八轮阻断项与建议项逐项核对

- B19：**已闭环**。`design.md:748` 改为 `![设计总图](design-overview.svg)`，文件存在（sha256 `033d0ace…`，21235 字节）；`:737`“两张图都嵌入在正文中”与 `:893` 的“两张图导出为 SVG（`design-system.excalidraw.svg`、`design-overview.svg`）嵌入正文”与磁盘一致。
- B20：**部分闭环**。`design-overview.excalidraw.md` 的 Text Elements 段第 83—87 行改为 `ConversationChannel::submit (input_id, input, delivery)`，与 `contract.rs:920` 一致；`design-system.excalidraw.svg` 的 Client 框改为“open / state / 查询”，无 `describe`；`账期不变` 改为 `存续期间不变`；`design-system.excalidraw.md` 的 Drawing 文本与 SVG 文本逐项比对只剩换行与副标题差异，可视为一致。未闭环部分：设计总图源文件的 Drawing 数据仍为旧场景，另立 B23。
- B21：**已闭环**。`design.md:516-532` 表头新增“与其他对象的关系”列，15 行逐行写明关系：`Client`“持有 0..多个 `Conversation` 与注入的 `Engine`”；`Conversation`“由 `Client` 创建……0..多个 `Subscription`……对应一个 `ConversationChannel`（一对一）”；`Subscription`、`Submission`、`Input`、`Engine`、`ConversationChannel`、`EngineDescription`、状态、值类型、交互四阶段、事件、历史、Raw 类型、错误类型均有包含/引用与数量关系，符合 `WORKFLOW.md:121` 第 4 条与 R9。
- B22：**已闭环**。`design.md:291`、`:337`、`:501` 改为 `conversation.wait/respond/history`，`:315` 改为 `e.conversation`；全文检索 `session` 只剩来源引文（OpenCode `session.interrupt`、Codex `~/.codex/sessions`）、测试函数名与第八轮记录本身，没有以 `session` 称呼公开对象的残留。
- S31：**已处理**。`design.md:235` 改标“本质推导，与需求 N02 的‘由组合根选择实现’一致”，不再挂 C05。
- S32：**已处理**。`design-system.excalidraw.svg` 改为“存续期间不变”。
- S33：**已处理**。`design.md:580` 改为“入口内已在使用的同一会话返回 `Occupied`”。
- S34：**已处理**。`design.md:744` 补“图中箭头标出调用方只用公开类型、经提供方接口调用与 `RawEventSink` 回传”；`:750` 补“对外能力（`Client`、`Conversation`、`Subscription`）……`EngineDescription` 字段、`RawEventSink` 回传、关键流程、状态与终态”。
- S35：**已处理**。`design.md:617` 只列 `Client::create_conversation`/`resume_conversation`，新增独立行 `Conversation::replace`。
- S29、S30：维持前轮说明，未处理（`contract-review.md` 仍只有汇总；`for _form in 0..2` 仍在 `caller_roles.rs:1101`、`:1114`、`:1146`、`:1514` 与 `use_cases_n.rs:48`、`:97`）。

### 已核对项（仅列本轮有变化的 rubric 项，其余同第八轮）

- R1（通过）：`requirements.md` sha256 `9ac1dff3215d6efd77cc7e014c4b9db8599b0bae901f013a14a62511e48fa2b5` 未变。
- R9（通过）：B21、B22 闭环后，领域模型、契约与正文名称一致。
- R11（**不通过**）：B23。
- R12（通过）：契约验证代码与第八轮逐字节相同（`contract.rs` `0c41db8c…`、`minimal.rs` `f68a390a…` 等 sha256 一致），本轮重新运行 `cargo test -p agent006-sdk-contract --locked`，7 个测试二进制共 105 个测试全部通过；第八轮的变异检查结果适用于同一份代码。
- R2—R8、R10、R13、R14：同第八轮，通过；未发现本轮修改引入的新问题。

### 可执行证据（本轮）

1. `shasum -a 256 docs/topics/AGENT-006-SDK-REQUIREMENTS/design.md`：`1abb8d10…`，与 `state/state.json` 中 design.md revision 3 的 sha256 一致，状态 revision 39。
2. `cargo test -p agent006-sdk-contract --locked`：**已复现**，105 个测试全部通过（lib 0、`caller_e2e` 1、`caller_roles` 6、`probes` 14、`use_cases_f01_f05` 40、`use_cases_f06_f10` 31、`use_cases_n` 13）。代码文件 sha256 与第八轮相同，未重跑变异检查，沿用第八轮已复现的 41 项结果。
3. 解码 `design-overview.excalidraw.md` 的 `compressed-json`（LZString，只读）得到 130 个元素、77 个文本，含 `RuntimePort`、`Session`、`open_session`、`SessionState`、`(session, input_id,` 等修订前名称；同文件 Text Elements 段与 `design-overview.svg` 为新名称（B23）。
4. `design-system.excalidraw.md` 的 Drawing 文本与 `design-system.excalidraw.svg` 文本比对：除换行拆分与副标题外一致；SVG 中已无 `describe 查询` 与 `账期`。
5. `design-overview.svg` 与 `design.md:748` 链接路径一致，文件存在。

第九轮阻断项总数：1（B23）
第九轮建议项总数：3 新增（S36—S38），另有前轮维持 2 项（S29、S30）

---

## 复评结论（第十轮，revision 40）

审查对象：`design.md`（sha256 `c89f1db2608806c4ff3487f0981b8a0b02a8b8d2d6737da78cf72fb11947bd51`，revision 4，状态 revision 40）、`design-overview.excalidraw.md`（sha256 `7417dcff…`）、`design-overview.svg`（sha256 `033d0ace…`，未变）、`design-system.excalidraw.md`（sha256 `ac3701e6…`）、`design-system.excalidraw.svg`（sha256 `376a25f1…`）。冻结需求基线 `requirements.md` sha256 未变（`9ac1dff3…`）。契约验证代码全部文件 sha256 与第八、九轮相同，未改动。

### 结论

**通过。** 第九轮阻断项 B23 已闭环，无剩余阻断项。建议项 S36 部分处理、S38 部分处理，另有新的图表措辞差异记为 S39—S41；S29、S30 维持前轮说明。

### 阻断项

无。

### 建议项

- S39 设计总图源 Drawing 数据与嵌入的 `design-overview.svg` 在若干文本上仍不同（名称与内容均与正文一致，不影响使用）：Drawing 有“ConversationChannel::submit (input_id, input, delivery)”与“ConversationChannel::respond”“SDK 分配公开序号”“关联、换算”“取消：Conversation::interrupt → …”，SVG 对应位置写“ConversationChannel / submit(input_id, input, delivery)”“respond(request, reply)”“SDK 负责公开序号、分发、过滤”，另有 Drawing 没有的流程步骤标签“打开 / 创建会话 / 提交 / 执行观察 / 交互”和 `EngineDescription` 字段清单。建议从 Drawing 重新导出 SVG，或把 Drawing 文本补齐到与 SVG 一致。
- S40 参数名仍未完全统一：`design.md:574`、`:580` 与 `design-overview.svg` 写 `open(conversation, sink)`、`resume(conversation, sink)`，而 `design-system.excalidraw.md:47-48` 与 `design-system.excalidraw.svg` 仍写 `open(id, sink)`、`resume(id, sink)`（`contract.rs:896`、`:902` 参数名是 `conversation`）。S36 只改了正文与设计总图，建议系统总体图同步。
- S41 设计总图副标题标点仍不同：Drawing 与 Text Elements 为“使用 SDK，通过提供方接口 Engine / ConversationChannel 访问运行组件”，SVG 为“使用 SDK；通过提供方接口 Engine / ConversationChannel 访问运行组件”。S38 已把 Text Elements 与 Drawing 对齐，建议连同 SVG 一起统一。
- S29、S30（前轮维持，未处理）：`contract-review.md` 只有七轮汇总没有逐轮原文；形态替身仍用 `for _form in 0..2`（`caller_roles.rs:1101`、`:1114`、`:1146`、`:1514`，`use_cases_n.rs:48`、`:97`）。

### 第九轮阻断项与建议项逐项核对

- B23：**已闭环**。按 LZString 解码 `design-overview.excalidraw.md` 的 `compressed-json`，仍为 130 个元素、77 个文本；77 个文本中匹配 `RuntimePort|Session|open_session|resume_session|replace_session|create_session` 的为 0。文本为 `Engine / ConversationChannel`、`Conversation`、`open(conversation, sink)`、`resume(conversation, sink)`、`ConversationChannel::submit`、`Conversation::submit`、`Client::open_with`、`CancelScope{Conversation, Client}`、`create_conversation：Client::create_conversation → 签发标识与回传入口 → Engine::open → Conversation{id}` 等。Text Elements 段与 Drawing 文本逐个（去空白）比对无缺无余；`tx000042`（“经提供方接口调用”）与 `tx000058`（“ConversationChannel::submit”）已补齐；副标题与 Drawing 一致。
- S36：**部分处理**。`design.md:574` 改为 `Engine::open(conversation, sink)`，`:580` 改为 `Engine::resume(conversation, sink)`，设计总图 SVG 与 Drawing 已是 `open(conversation, sink)`/`resume(conversation, sink)`；系统总体图仍为 `id`，见 S40。
- S37：**已处理**。`design-system.excalidraw.svg` 与 `design-system.excalidraw.md` 的 `Client` 框均为“open_with / state / 查询 …”。
- S38：**部分处理**。`design-overview.excalidraw.md` 的 Text Elements 副标题与 Drawing 一致，但与 SVG 标点仍不同，见 S41。

### 已核对项（仅列本轮有变化的 rubric 项，其余同第九轮）

- R1（通过）：`requirements.md` sha256 `9ac1dff3…` 未变。
- R11（通过）：设计总图源文件 Drawing 数据已是正文名称，与正文一致；嵌入链接 `design-overview.svg` 有效；系统总体图源与 SVG 已对齐（换行与副标题差异外）。
- R12（通过）：契约验证代码未改动（`contract.rs` `0c41db8c…`、`minimal.rs` `f68a390a…` 等 sha256 与第八、九轮一致），本轮未重跑测试与变异检查；第八、九轮已复现的结果（105 个测试全通过、41 项变异全部被用例发现）适用于同一份代码。
- R2—R10、R13、R14：同第九轮，通过；本轮未改动正文的契约、领域模型与决策内容。

### 可执行证据（本轮）

1. `shasum -a 256`：`design.md` `c89f1db2…`，与 `state/state.json` 中 design.md revision 4 一致，状态 revision 40；`requirements.md` `9ac1dff3…` 未变。
2. 解码 `design-overview.excalidraw.md` 的 `compressed-json`（LZString，只读）：130 个元素、77 个文本，无 `RuntimePort`/`Session`/`open_session` 等修订前名称；与 Text Elements 段逐个（去空白）比对一致。
3. `design-system.excalidraw.svg` 与 `design-system.excalidraw.md` 的 `Client` 行均为 `open_with / state / 查询`。
4. 契约验证代码文件 sha256 与第八、九轮相同。

第十轮阻断项总数：0
第十轮建议项总数：3 新增（S39—S41），另有前轮维持 2 项（S29、S30）
