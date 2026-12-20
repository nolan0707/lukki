# 设计审查（revision 92）

> 审查者：独立审查者（独立上下文）。只接收冻结产物、规范与 rubric，没有读取作者的对话或推理过程。不修改设计、契约验证代码和状态文件，不替作者补写正文。

## 审查对象与范围

审查对象是工作流 revision 92 的冻结方案设计，共三部分：`design.md`、设计总图 `design-overview.excalidraw.md`（含 `/tmp/agent003-design-overview/design-overview.png` 导出图）、契约验证代码 `contract-verification/AGENT-003-tools/`。

实际通读的文件：

- `docs/WORKFLOW.md`（审查、方案设计方法、防污染与持久状态、方案设计 rubric R1—R13）。
- `design.md` 全文；`requirements.md` 全文；上一轮审查记录（revision 90）。
- 设计总图的 `## Text Elements` 一节和 PNG 导出图。压缩的绘图数据没有解码，图中连线只按 PNG 目视核对。
- `contract-verification/README.md`；`AGENT-003-tools/` 下的 `README.md`、`Cargo.toml`、`src/lib.rs`、`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/caller_e2e.rs`、`mutation-check.sh`。
- `crates/README.md` 全文；根 `Cargo.toml` 只看了 Workspace 成员一行。

只做了定向检索、没有通读的文件：五份来源笔记 `docs/research/implementations/{codex,pi-agent,deepseek-harness,opencode,claude-code}/agent-tools.md` 和 `synthesis.md`。来源对照的抽查范围见“来源对照抽查”一节。

未能复现或未能核实的部分：

- 我不能运行命令。8.3 记录的“30 个测试通过”“22 个变异全部被发现”“工作区检查通过”都是作者记录，审查者没有复现。下文对用例和变异的判断全部来自读代码。
- R1 的“未修改需求基线”只读了 `requirements.md` 当前内容，没有做摘要比对。
- `requirements.md` 内嵌的审查记录只覆盖 F01—F11，F12、F13 是否经过需求基线阶段的独立审查，在本轮读到的文件里看不出来，不在本轮范围，只在这里记一笔。
- 本文件直接写入，没有经过 `obsidian` CLI 和 `humanizer-zh` 流程（审查者没有命令执行能力）。

行号 `Lnnn` 指 `design.md` revision 92 的行号；代码行号指对应源文件。

## 上一轮阻断项闭环情况

| 上一轮阻断项（revision 90） | 结论 | 依据 |
| --- | --- | --- |
| 1 F01 在“模型看到声明到调用被接受”之间没有判定规则；`declaration_version` 无语义；同名注册无规则 | 已闭环 | 请求改为必须携带 `DeclarationBinding`（L174、L557—L560），`declaration_version` 已从请求中删去；接受时核对，失配返回 `ToolError::DeclarationChanged`（L175、L667）；同名保留先到者、来源内重复身份保留第一个、注册身份按来源限定（L177）；来源对照补了 Codex、DeepSeek Harness、OpenCode 的同名处理（L187—L192）；8.1 的 D03 增加 T02（L953）。摘要失配这一半规则没有用例，见本轮阻断项 2 |
| 2 `CallFact` 读不出、存不下；`CallId` 跨重启唯一性；`recover` 与在途调用；恢复输入来源 | 已闭环 | `CallFact` 补齐 14 个访问器并声明 `Serialize + Deserialize`（L685—L701、L719）；`CallId` 为实例标识加序号（L156、L504）；`recover()` 自己读 `load_all` 并跳过本实例事实（L366、L464）；`facts()` 对在途读内存、对已结算读存储（L474）；依赖用途已登记事实序列化（L1076，`crates/README.md` L50）。实例标识不重复、同一存储只供一个存活实例使用，登记为限制（L1087、L1092） |
| 3 轮询推进模型与 I1、立即结算、互斥互相矛盾 | 已闭环 | I1 改写并加入“丢弃即结算”（L154、L916、L925）；互斥组占有与释放时点写明（L318、L926）；不再有晚到结果，候选 G 写了拒绝理由（L281、L285）；`CallHandle` 不再提供阶段查询（L155、L474）。轮询进行中被取消的例外写进 I11，并登记为限制（L926、L1090） |
| 4 执行器、改写方、嵌套调用一侧无法构造或没有产出路径的公开类型 | 已闭环 | `OriginalResult::new`、`RewriteContent::new`（L765、L788）；`ModelProjection::content`、`is_error`（L628—L629）；嵌套调用经 `ExecutionContext::nested_call`，`ParentContext` 与 `depth` 已删（L753、L593）；部分结果经 `report_partial`（L751、L811）；`OutputSchema` 已删并记入后续待办（L1105） |
| 5 来源对照一处事实错误、一处未写明的分歧 | 已闭环 | Durable 接管改归 OpenCode（L267、L374）；4.11 的对照按来源分列，写明对已开始执行的遗留调用采用 DeepSeek Harness 的“结果未知”、拒绝 OpenCode 的“一律 aborted”及理由（L372—L373）。两处都与笔记一致（opencode 笔记 L160，deepseek-harness 笔记 L116、L236） |

上一轮 13 条建议项：

| 建议 | 处理情况 |
| --- | --- |
| 1 设计问题编号在 §3.3 与 §4 错位，没有硬约束列 | 已处理。§3.3 的 Q1—Q12 与 4.1—4.12 一一对应，增加“硬约束”列（L82—L95） |
| 2 没有标出最简基线；部分评价未标依据类型 | 部分处理。基线已标（L99 及各节决策段）；仍有评价没有标判据编号或依据类型，如 L108 候选 B、L146 候选 B、L263 候选 C。并入本轮建议项 14 |
| 3 `record` 写入失败没有通道 | 已处理。`record` 返回 `Result`，三个时点的失败各有规则（L362—L363、L797） |
| 4 声明版本的遗留细节 | 已处理。`SourceVersion` 已删；摘要为规范化 JSON 文本，版本只在进程内比较、不写入事实；写明拉取式检测（L178） |
| 5 §7.1 状态表的矛盾 | 已处理。`Pending` 不再进入 `Unknown`；增加“恢复补写”列；写明审批后回到 `Pending`、事实阶段只有三个值（L907—L910、L361）。遗留细节见本轮建议项 10 |
| 6 参数改写后的重新准入没有终止规则 | 已处理。只允许一轮改写，再次改写结算为 `Rejected`，改写后校验失败为 `Failed`（L251、L940） |
| 7 `Unknown` 由谁判定、标志的取值来源 | 已处理。由执行器报告或执行器 panic；`Settlement::started` 与注解分工写明（L289—L290） |
| 8 审批绑定指纹使用汇总版本 | 已处理。指纹已删，改为比较策略版本加执行前绑定复核（L227、L1036） |
| 9 不支持的关键字的诊断路径 | 已处理。错误直接返回工具提供方（L204）。4.12 候选 B 还留着旧说法，见本轮建议项 11 |
| 10 §8.1 没有覆盖的断言 | 已处理。D04、多来源汇总与 `DeclarationsChanged`、并发大于 1 的批次保序、取消与互斥组、执行器返回 `Unknown` 都有用例（T06、T04、T13、T25、T12）。超时与互斥组的组合仍没有用例 |
| 11 §10 覆盖表 F07、F11 的落点 | 已处理（L1053、L1057） |
| 12 来源对照的遗漏 | 已处理。Pi Agent 的 transcript 比较、Codex 的重新审批、OpenCode 的权限拒绝和原始 JSON Schema 放行都已列出（L191、L236、L239、L211） |
| 13 草图笔误 | 已处理（L710—L716） |

## 按 rubric 的结论

| 编号 | 结论 | 说明 |
| --- | --- | --- |
| R1 | 未见问题，未做摘要比对 | 设计只引用需求编号，没有改写需求条文 |
| R2 | 通过 | DR1—DR13 覆盖 F01—F13、N01—N03、C01—C04；I1—I12 有对应关系（L929）。I10 对到 DR13 不准，见建议项 11 |
| R3 | 通过 | §3.3 每个问题有判据、硬约束和相关要求 |
| R4 | 通过 | 每个问题至少两个候选并标了基线。4.11 的基线认定见建议项 14 |
| R5 | 通过，有建议 | 见建议项 14 |
| R6 | 通过 | 4.13 每个决策有后果、风险和推翻条件 |
| R7 | 通过 | 没有发现不可达的变体或没有使用者的类型。声明摘要这条规则是否保留，取决于阻断项 2 的处置 |
| R8 | 不通过 | 阻断项 1 |
| R9 | 通过 | 外部依赖已登记（`crates/README.md` L50）；非目标、限制和后续待办齐全 |
| R10 | 待阻断项闭环 | |
| R11 | 通过（抽查） | 每个问题都有来源对照；抽查没有发现事实错误，措辞问题见建议项 12 |
| R12 | 不通过 | 阻断项 3 |
| R13 | 不通过 | 阻断项 2。用例通过与变异结果未复现 |

## 阻断项

### 阻断项 1（F04：审批通过之后、等待互斥组期间的策略变化不会触发重新准入）

- 引用原文：
  - L227“审批通过后比较 `Adjudicator::policy_version()` 与要求审批时的版本，不同则重新准入。”
  - L934 流程 2“准入（必要时审批；改写参数后重新校验并重新准入一次）→ 等待并占有互斥组 → 复核绑定 → 写入事实（`Executing`）”。
  - L319“占有互斥组的调用如果被持有而不轮询，同组调用会一直等待，直到它被取消或丢弃”。
  - L919 I4“未通过校验、准入和必要审批的参数不进入执行；审批后策略版本变化重新准入，被调用工具的声明变化则不执行。”
  - L176“复核放在最后一个可能等待的步骤之后，所以一次就覆盖‘接受之后、执行之前’的全部等待，包括等待审批和等待互斥组”。
  - L1027（8.3）“执行前的绑定复核排在等待互斥组之前，等待期间的声明变化不会被发现……复核移到占有互斥组之后”。
  - `src/minimal.rs` L1045—L1058 在审批返回时比较策略版本后跳出循环，L1064—L1072 才等待互斥组，之后不再读取策略版本。
- 违反的标准：R8（不变量、流程相互一致）；R2（F04 的设计要求 DR5“审批后条件变化必须重新准入”没有被流程完整覆盖）；审查阻断类型第 1 条（8.1 的 D05 断言“审批后策略版本变化会重新准入”在这一窗口没有证据支持）。
- 为什么阻断：
  1. F04 的可观察结果是“准入条件在审批后发生变化时，调用必须重新获得准入，原审批不直接导致执行”。设计只在审批返回的那一刻比较一次策略版本。审批通过后调用还要等待互斥组，这段等待没有上限（L319）；策略版本在这段时间变化，调用拿到互斥组后直接执行，沿用的正是旧策略下的审批。
  2. 设计对声明变化已经认识到同一个问题，并在 8.3 记录了回改：把绑定复核移到“最后一个可能等待的步骤之后”。策略版本的比较没有做同样的调整。I4 把“策略版本变化重新准入”和“声明变化不执行”并列为同一条不变量，两者覆盖的时间范围却不同，I4 对策略版本的那一半在等待互斥组的窗口里不成立。
  3. T08 只在等待审批期间改变策略版本（`tests/caller_e2e.rs` L452—L453），覆盖不到这个窗口；变异“审批后不比较策略版本”同样覆盖不到。
  4. 相关但不在 F04 明文之内：没有经过审批的调用（准入直接 `Allow`）在等待互斥组期间策略变化，同样不会重新准入。设计需要说明这是有意的选择。
- 修正方向：把策略版本的比较也放到占有互斥组之后（与绑定复核同一位置，版本变化则回到准入），并补一个“审批通过后、等待互斥组期间改变策略版本”的用例；或者明确规定比较只发生在审批返回时，把这一窗口写进 I4 的限定、4.13 的 D05 风险和第 12 节，由用户接受风险。

### 阻断项 2（R13：D03 的“声明变化”没有用例；另有几条写进流程并已实现的规则，破坏后没有用例失败）

- 引用原文：
  - L175“绑定的注册身份已不存在或声明摘要不同，返回 `ToolError::DeclarationChanged`”；L953（8.1 D03）“从模型看到声明到开始执行，注册被替换或声明变化时调用不会执行”。
  - L177“同一来源内重复的注册身份只保留第一个并发出 `Diagnostic`……注册身份按来源限定，不同来源用了相同的值不冲突。”
  - L935 流程 3“任一失配则整批不接受”“批内某个调用的初始事实写入失败时，`call_batch` 返回 `FactStoreUnavailable`，此前已建立的批内调用按第 6 条结算为 `Cancelled`（`Abandoned`）”；L1032（8.3）把后一条列为“已回改”。
  - L474“存储读取失败时返回 `None` 并发出 `Diagnostic`”。
  - L229、L816“裁决方在准入或审批中失败（panic）时调用不执行，结算为 `Failed`”。
  - L1015“22 个变异，每个破坏最简实现里的一条规则，全部被用例发现”。
- 违反的标准：R13（每个可被推翻的断言有对应用例；变异检查）；`docs/WORKFLOW.md` 方案设计方法第 6 步“没有用例失败的规则，要么补用例，要么说明它对调用方为什么不可观察并从设计中删去”。
- 为什么阻断：下面每一条都是设计里写明、最简实现里有、但读遍 T01—T29 找不到会因它被破坏而失败的用例，变异列表里也没有对应项。
  1. 声明摘要失配。T02、T03 替换注册时都换了注册身份（`read-r1` 换成 `read-r2`，`tests/caller_e2e.rs` L211、L251），全部用例里没有“注册身份不变、声明内容改变”的情形。把 `src/minimal.rs` L425 的摘要比较删掉，没有用例会失败；变异 1、2 破坏的是整个核对，靠注册身份的变化就能发现，检验不到摘要。F01 说的是“声明一致”，来源原地修改描述或 schema 而不换身份时，摘要是唯一的防线。8.1 的 D03 断言里“声明变化”这一半因此没有用例。如果设计的意思是来源修改声明也必须换注册身份（L504 只说“替换同名注册时必须给出新身份”），那么摘要比较对调用方不可观察，按第 6 步应当删去或说明。
  2. 注册身份按来源限定。没有用例让两个来源使用相同的 `RegistrationId`；去掉 `src/minimal.rs` L422 对来源的比较，没有用例失败。
  3. 同一来源内重复的注册身份只保留第一个并发出 `Diagnostic`（`src/minimal.rs` L359—L365）。没有用例。
  4. 批次任一绑定失配则整批不接受（`src/minimal.rs` L120—L128）。T13 只检验了空批次。删掉预先核对的循环后，失配的批次会先建立前面的调用再把它们丢弃结算，没有用例能发现。
  5. 批次建立到一半时初始事实写入失败。8.3 把它记为代码暴露并已回改的问题，但规则写进流程 3 之后没有用例；`MemoryFactStore::fail_on` 按阶段注入失败，会让批内第一个调用就失败，现有的桩造不出“建立到一半”的情形。
  6. 存储读取失败返回 `None` 并发出 `Diagnostic`（`src/minimal.rs` L759—L771）。`MemoryFactStore` 没有读取失败的注入点，没有用例。
  7. 裁决方失败。T26 只让 `admit` panic。`approve` 的 panic 没有用例；`policy_version()` 的 panic 在最简实现里没有隔离（`src/minimal.rs` L1007、L1045 直接调用），会从结果 Future 的轮询里传出去，与 L816 的规则不一致。
  8. “任一祖先”的互斥自锁。T14 只有直接父调用占有互斥组的情形，祖先链的遍历（`src/minimal.rs` L727—L733）没有被检验。
- 修正方向：为第 1 条补“注册身份不变、声明改变后用旧绑定提交”和“接受后声明改变”的用例及对应变异，或者明确来源的义务并删去摘要比较。其余各条逐条补用例和变异，或者按第 6 步说明不可观察并从设计中删去。第 7 条要先决定 `policy_version()` 失败算不算“裁决方失败”，再让最简实现与规则一致。补完后重新运行并更新 8.3。

### 阻断项 3（R12：6.9 契约走查没有覆盖第 6 节的全部公开类型和枚举）

- 引用原文：L851“每个公开类型都要能回答三件事：谁构造、谁读取、是否需要持久化后重建。答不出来的类型不能留在契约里。”L886“每个枚举变体的产生路径”。
- 违反的标准：R12（每个公开类型写明构造方、读取方和是否持久化，每个枚举变体写明产生路径）。
- 为什么阻断：逐项对照第 6 节与 6.9 的两张表，下列条目缺失。
  - 类型表（L853—L884）缺 12 个公开类型：`Tools`、`ToolsBuilder`、`ToolsConfig`、`SideEffects`、`RequestOrigin`、`CallOrigin`、`CallPhase`、`TerminalState`、`RejectionSource`、`CancelCause`、`CancelAck`、`DecisionKind`。其中 `CallOrigin`、`CallPhase`、`TerminalState`、`RejectionSource`、`CancelCause`、`DecisionKind` 随 `CallFact` 或 `Settlement` 持久化，是否持久化这一栏正是走查要回答的内容。
  - 变体表（L888—L899）缺 5 个枚举：`SideEffects`（`None`、`Possible`）、`RequestOrigin`（`Model`、`Programmatic`）、`CallPhase`（四个阶段）、`DecisionKind`（`Admission`、`Approval`）、`StoreError`（`Unavailable`）。`CallPhase` 的含义在 7.1 有表，但 6.9 没有写各变体的产生路径，也没有交代 `AwaitingApproval` 是可序列化类型的变体却不会出现在事实里这件事。
- 说明：我逐个核对过，上述类型和变体在正文其他位置都能找到答案，没有发现答不出来的条目。这一项是走查表不完整，补表即可闭环，不涉及契约本身的改动。按 rubric 字面仍属阻断项，由作者补齐或由用户接受。

## 建议项

1. 没有隔离的端口 panic 之后，调用处于什么状态没有定义。L816、L1091 规定 `DeclarationSource`、`CallFactStore`、`Timer` 的 panic“会传给正在调用 Tools 的一方”。执行前的绑定复核、`Executing` 事实写入和计时器启动都发生在占有互斥组之后，panic 从这些位置传出后，调用是否结算、互斥组是否释放没有写；I1 列举的结算触发条件里也没有这一条。最简实现在这种情况下 `polling` 标志不会复位（`src/minimal.rs` L524—L533），之后 `cancel` 返回 `Accepted` 但收尾被永久推迟（L571—L575），丢弃结果 Future 也一样，互斥组不再释放。建议写明规则（例如按丢弃处理，结算为 `Cancelled`），并让最简实现一致。
2. I1、I2 与第 12 节有一个没有写进不变量的例外。结算时事实写入失败，调用发起方拿到 `Succeeded`，之后恢复把同一调用补写为 `Unknown`（L1089）。同一个 `CallId` 对调用发起方和对观察方、恢复方是两个不同的终态。建议在 I1、I2 里写出这个例外，并写进 4.13 的 D11 已知风险（L417 现在只说“要等下次恢复”），让用户确认时能看到。
3. `cancel` 在轮询进行中到达时，终态“立即确定”，但事实写入、事件和互斥组释放都推迟到那次轮询返回（L926）。这段时间里 `CallObserver::state`、`facts` 返回什么没有定义；最简实现返回的仍是 `Executing` 且没有终态，而第二次 `cancel` 已返回 `AlreadySettled`。8.1 的 D08 断言“`cancel` 返回即有终态”对观察方在这个窗口并不成立，建议写明。
4. 设计总图与正文的差异，逐处列出。没有发现与正文相反的画法，都是遗漏或口径不同：
   - 4.1 的 trait 表把 `ToolCatalog` 的使用角色写成“模型、调用发起方、装配配置方”（L118）；图中装配配置方只连到 `ToolsBuilder`，模型经调用发起方转交，没有直接使用 `ToolCatalog`。T24 里也没有装配配置方使用 `ToolCatalog` 的消费者函数。正文和图需要统一。
   - 批次流程（流程 3：整批接受、并发上限、按提交顺序交付）在图中只有 `call_batch` 这个方法名，没有画出流程。F08 的关键规则在图上看不到。
   - `CallObserver` 对已结算调用读取 `CallFactStore`（L474）在图中没有连线。
   - 事件一侧只标了“事件：结算，以及各阶段变化”。`CallCreated`（步骤 1）、`Progress` 与 `PartialResult`（步骤 7）、`DeclarationsChanged` 和 `Diagnostic` 没有标出。
   - 执行器经 `ExecutionContext` 回调 Tools（上报、取声明、嵌套调用）只写在步骤 7 的文字里，没有连线。
   - 流程 2 里“以下步骤只在结果 Future 被轮询时推进”的分界（步骤 1 与步骤 2 之间）在图中只体现在 Tools 框的标题上。
   - 步骤 3 在等待审批时可进入 `Failed`（裁决方失败）图中已画，7.1 的表却没有列，见建议项 10。
5. L174 写“绑定只能从快照取得，所以每个调用都指向调用发起方和模型实际看到的那份声明”。这个“所以”不成立：绑定指向的是调用发起方取得的某一份快照，是不是交给模型的那一份，Tools 无法保证。这是调用发起方的义务，建议在 D03 和 6.3 写成对调用发起方的明确要求。`tests/caller_e2e.rs` L123—L130 的辅助函数 `request` 在提交时才重新取快照，注释却写“调用发起方的常规做法”，这恰好是会绕开 F01 的用法；T02 的写法才是正确示范。
6. I12“绑定的注册或声明一旦变化，调用不会执行”（L927）比机制强。检测是拉取式的，只在接受时和执行前两个时点核对；注册在两次核对之间换掉又换回，不会被发现。建议把 I12 改成按核对时点表述。
7. 限界的范围建议写明。计时只覆盖执行器 Future（L937），结果改写方不返回时调用没有超时；等待审批和等待互斥组同样不计时。`OutputLimit` 只作用于原始结果的内容（L288），结构化值、部分结果和 `RewriteContent` 都不受限，改写方可以把超过上限的内容交给模型。
8. `src/contract.rs` 给许多类型派生了第 6 节没有写的能力，用例依赖其中一部分：`Event`、`Settlement`、`ModelProjection`、`ToolError`、`SchemaError`、`ConfigError`、`DecisionKind`、`RewriteDecision` 的相等比较，`DeclarationVersion` 的大小比较（T04），`CallFact`、`ToolRegistration` 的克隆。用例改为针对真实实现运行时需要这些能力，建议在第 6 节写明哪些类型可比较、可克隆。
9. 用例依赖了设计没有写明的行为，建议回改设计或放宽断言：
   - T20 断言改写方失败时 `fact.rewrite()` 为 `Some(Keep)`、`fact.diagnostics()` 恰有一条。哪些诊断写入事实的诊断列表、没有配置改写方与改写方返回 `Keep` 时 `rewrite()` 各是什么，6.6 没有写。
   - T11 断言失败投影的内容等于执行器给出的原因（`tests/caller_e2e.rs` L636），设计只说是“带 `is_error` 的说明文本”。
   - T19 断言恢复报告条目的顺序，设计没有规定。
   - T19 让实例 B 的观察方读到其他实例遗留调用的阶段，L474 只写了“在途读内存、已结算读存储”，没有写其他实例未结算事实的读取。
   - 8.2 的 T11 写“同一调用在有无订阅者时各跑一次”，实际每个 `Setup` 都通过 `event_sink` 装了一个观察者，比较的是多一个订阅者与否。“未提供 `EventSink`”这条路径（L847）没有用例。
10. 7.1 的状态表：`AwaitingApproval` 的正常终态只列了 `Rejected`、`Cancelled`（L908），裁决方在审批中失败会从这个阶段进入 `Failed`；最简实现在审批拒绝时先回到 `Pending` 再结算，与表中“`AwaitingApproval` 可进入 `Rejected`”的写法不同，观察方会多收到一个 `PhaseChanged`。
11. 几处陈旧或不准的文字：
    - L388 候选 B 仍写“不可映射的声明不暴露并给出诊断”，与 L204“错误直接返回给工具提供方，Tools 不参与”不一致。
    - L409 的 D03 已知风险写“声明一变，已取得的绑定全部失效”，与 L168“只对被调用的工具敏感”、T04“先前取得的绑定仍然有效”不一致，建议写成“某个工具的声明一变，该工具已取得的绑定失效”。
    - L417 写“每个调用至少三次存储写入”，执行前就被拒绝或失败的调用只写两次。
    - L929 把 I10 对到 DR13；不启动后台任务来自 C01，对应的是 DR1。
    - L177 的“先到者”实际是 `add_source` 的顺序，即来源优先级。排在前面的来源后来新增同名工具，会把后面来源已经可见的工具挤掉，“新增来源不会改变或破坏已有工具”只对排在后面的来源成立。
12. 来源对照的措辞（抽查没有发现事实错误）：
    - L267“Claude Code 的 `tool_decision` 与 `tool_result` 分开，拒绝不产生 `tool_result`”说的是遥测事件（claude-code 笔记 L305）；同一份笔记 L267 写明权限拒绝会以结果块回送模型。建议注明是遥测事件。
    - L267、L374 以“超出 F11 的限定”拒绝 Durable 接管。F11 的限定写的是“Durable 式接管是否属于首版待设计”，把决定留给了设计；可引用的是 F11 的边界“不承诺可接管的长时间任务重放”。
    - L297“各来源都把取消信号向下传给执行”只列了四个来源，Claude Code 的中断（笔记 L204）没有列。
    - L210 采用 DeepSeek Harness 的“执行前校验、路径化错误”，没有提同一来源的反例：直接注册的原始定义不经过这层校验，执行前策略可能看到未校验的调用（deepseek-harness 笔记 L144）。
    - L189 只写了 Codex 外部工具重名的处理，可信工具重名走错误处理（codex 笔记 L132）没有提。
13. 几处没有定义的边角：同一来源内同名但注册身份不同的两个注册（最简实现按同名排除）；`call_batch` 两轮核对之间来源发生变化；父调用结算之后执行器仍持有 `ExecutionContext` 并调用 `nested_call`；两个父调用的嵌套调用交叉等待对方的互斥组（目前要靠父调用超时解开）；等待互斥组的多个调用的先后顺序（最简实现不排队）。
14. 4.11 把“Tools 拥有存储并负责恢复循环”认定为最简基线（L359），它比选定的方案多出存储实现，不像“最少类型、最少抽象”的基线；真正的最简候选可能是“只发事件、不记录事实”。部分评价仍没有标判据编号或依据类型（L108、L146、L263）。
15. `CallFact` 的序列化形式由私有字段的名字决定，事实又要跨重启读取，升级前后的兼容实际上落在这个形式上。建议在 6.6 或第 12 节写明是否承诺兼容。`CallObserver::subscribe` 没有退订，观察者只增不减，建议注明。
16. `mutation-check.sh` 的变异 2 把失败分支换成 `unreachable!()`，靠 panic 被发现，没有真的让调用按旧绑定继续执行。建议改成跳过复核继续执行的变异，这样检验的是“执行器未被调用”这条断言。

## 来源对照抽查

抽查范围：对设计 4.1—4.12 来源对照里引用的事实，在五份来源笔记中按关键词检索并读了命中段落，没有通读笔记，也没有回到来源原文。核对到的条目如下，括号内是笔记行号。

- Codex：外部工具重名跳过并保留先注册者（L132）；`ToolDefinition`、`ToolExecutor`、`RegisteredTool`、`ToolRouter`、`ToolCallRuntime` 的分工（L120）；`ToolCallState` 位于可中止任务之外（L216）；读写锁（L144）；`finishes_on_cancellation`（L146）；迟到回复不进入模型上下文的测试断言（L203）；`ToolOrchestrator` 的重新审批（L154）；`ExecutedToolCalls` 是有界、可缺失的观察元数据（L158、L185）；PostToolUse 不能撤销副作用（L150）；笔记中没有执行前改参的事实（检索无命中）。
- DeepSeek Harness：不同对象同名失败关闭（L142）；ToolStep 捕获与分发前重新解析（L132）；pre 阶段不改写参数（L146）；缺审批通道失败关闭（L181、L231）；默认并行上限 10、互斥屏障、连续就绪前缀（L179、L210）；超时在独立包、核心不内建 deadline（L234）；取消等待已启动的工作（L233）；`projectContent` 与 `PostToolDecision`（L212）；观察前冻结、观察者异常只记日志（L214）；Session repair 区分未开始与结果未知（L116、L236）；受支持的 schema 子集与带路径的违规（L148）。
- OpenCode：原始 JSON Schema 放行与 codec 回退（L140）；请求快照与同名替换的静态测试（L142）；`execute.before`、`execute.after`（L146、L205）；权限拒绝停止兄弟调用（L154）；5 秒协作取消（L156）；普通恢复补写 aborted 与 Durable 接管（L160）；持久事件与临时事件（L91）；无上限并发（L168）；输出截断并保留全文（L244）。
- Pi Agent：请求前比较 transcript 声明与可执行工具（L120、L192）；before 改参后不重新校验（L132、L231）；任一 sequential 使整批顺序执行（L223）；核心没有超时器（L227）；替换 content 时丢弃旧的 structuredContent（L221）；`runToolCall` 返回 outcome（L211）。
- Claude Code：列表刷新失败继续使用旧列表（L182）；校验失败不开始执行（L188）；替换输入后权限检查使用修改后的值（L279）；`readOnlyHint` 不是强制隔离（L293）；断线时返回结果不确定错误（L295）；PostToolUse 超时保留原结果（L297）；大结果写文件并替换为路径（L299）；transcript 异步写入（L283）；拒绝不生成 `tool_result` 遥测事件（L305）。

没有核对的条目：4.2 中“四者都把推进交给运行时或事件循环，结果被放弃时由运行时收尾”的后半句（属于概括，没有逐来源定位）；4.10 中 Codex“原始输出保留”的定位（需求基线引用了笔记 L266，本轮没有读到该行）；4.12 中 OpenCode“把工具编译为定义和 codec”的定位。抽查范围之外的来源表述不等于已经核实。

## 结论

上一轮 5 项阻断项全部闭环；13 条建议里 12 条已处理，1 条（评价的依据类型标注）部分处理。

本轮阻断项 3 项：

1. F04 在“审批通过之后、等待互斥组期间”没有重新准入的规则，策略版本只在审批返回时比较一次，与设计对绑定复核的处理和 I4 不一致。
2. D03 的“声明变化”（摘要失配）没有用例和变异；另有同来源重复注册身份、注册身份按来源限定、批次整批接受、批次中途写入失败、存储读取失败、裁决方在 `approve` 与 `policy_version` 失败等规则，破坏后没有用例失败。
3. 6.9 契约走查缺 12 个公开类型和 5 个枚举的条目。

建议项 16 项。阻断项闭环或由用户明确接受风险之前，不得冻结设计或送用户确认。

**阻断项总数：3**
**建议项总数：16**

# 设计审查（revision 108）

> 审查者：独立审查者（独立上下文）。只读了 `docs/WORKFLOW.md`（规范 v3）、`.claude/agents/independent-reviewer.md`、需求基线第 12 版、冻结方案设计 `design.md`、设计总图 `design-overview.excalidraw.md` 的 Text Elements、`contract-verification/AGENT-003-tools/` 全部源码与用例，以及按引用抽查的 `docs/research/implementations/*/agent-tools.md`。没有读取作者的对话或推理过程，没有修改设计、代码或状态文件。

## 审查对象与范围

- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design.md`（revision 108，全文通读，行号 `Lnnn` 指该文件）。
- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/requirements.md`（第 12 版，全文通读）。
- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design-overview.excalidraw.md`（只读了 `## Text Elements`；压缩绘图数据未解码，连线未核对）。
- `contract-verification/AGENT-003-tools/`：`README.md`、`Cargo.toml`、`src/lib.rs`、`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/common/mod.rs`、`tests/probes.rs`、`tests/use_cases_f01_f07.rs`、`tests/use_cases_f08_f13.rs`、`tests/use_cases_n.rs`、`tests/caller_e2e.rs`、`mutation-check.sh`（代码行号指对应文件）。
- 来源对照抽查：在五份来源笔记中按设计引用的行号读取了命中行（Codex、DeepSeek Harness、OpenCode、Pi Agent、Claude Code），抽查范围内与设计表述一致。

未能复现的部分：`mutation-check.sh` 被自动权限模式拦截，没有运行（见“可执行证据”）。

## 按 rubric 的结论

| 编号 | 结论 | 说明 |
| --- | --- | --- |
| R1 | 通过 | 设计只引用第 12 版需求编号，未改写需求条文；需求编号与覆盖表一致 |
| R2 | 通过 | 八个角色的使用方代码与需求适用对象对应；个别场景（F11 新提交、F09 工具侧读取消）只在用例里写出，见建议项 1 |
| R3 | 不通过 | 阻断项 5：设计要求表的“来源”列没有任何不变量，追踪段与 I1—I12 定义错位 |
| R4 | 通过 | 每个 DQ 至少两个实质候选并标出最简基线 A |
| R5 | 通过（抽查） | 每个 DQ 有来源对照并标明采用、调整、拒绝或“来源无对应”；抽查引用与笔记一致 |
| R6 | 通过 | 候选评价标明需求、来源事实、本质推导、假设或项目约束；假设 H1 已登记 |
| R7 | 通过 | 每个 DQ 有选择、拒绝理由、后果与风险、推翻条件（DQ14 写“无”，见建议项 5） |
| R8 | 通过（有说明） | 设计内元素均能对应需求或约束；契约代码多出的元素归阻断项 4 |
| R9 | 不通过 | 阻断项 3、6：不变量与流程矛盾，流程与最简实现不一致 |
| R10 | 不通过 | 阻断项 4：契约走查没有覆盖 `contract.rs` 的全部公开类型、错误与变体 |
| R11 | 通过 | 总图 Text Elements 画出消费者、对外能力、关键流程、Phase 八个值、Terminal 六个值与六个提供方端口，与正文一致 |
| R12 | 不通过 | 阻断项 1、2、7：变异结果未记录，部分流程规则未实现或无对应用例 |
| R13 | 通过 | 非目标、未解决限制、外部依赖、后续待办齐全；`serde`、`serde_json` 已登记在 `crates/README.md` L50 |
| R14 | 不通过 | revision 92 阻断项 2、3 未完全闭环（见阻断项 1、4、7）；旧阻断项 1 已闭环 |

## 阻断项

### 阻断项 1（R12：变异检查结果未记录，且脚本有一条失效锚点）

- 引用原文：
  - L979“脚本已写好，但本次会话中自动权限模式阻止了脚本执行，运行结果待补。”
  - L1057（对 revision 92 阻断项 2 的回应）“变异检查 16 项逐条破坏规则，包括声明复核、互斥组、策略版本复核、取消、超时、截断标记等”。
  - `mutation-check.sh` L72—L75 的变更锚点 `'if new_args != argument {'`；`src/minimal.rs` L1389—L1391 实际写的是 `if let Some(new_args) = revised` / `&& new_args != argument`。
- 违反的标准：R12“变异检查结果已记录，未被发现的变异有处置”；审查阻断类型第 1 条（结论没有证据支持）。
- 为什么阻断：
  1. 设计自己写明变异运行结果待补，因此对旧阻断项 2 的“16 项逐条破坏规则”回应没有可执行证据；R12 要求的“变异检查结果已记录”在产物中不存在。
  2. 离线核对 16 条锚点，15 条在 `minimal.rs` 中唯一存在，“改写同值也视为改写”的锚点在 `minimal.rs` 中不存在（实际代码是 `&& new_args != argument` 且前面有 `if let Some(new_args) = revised`）。脚本遇到不唯一或不存在的锚点时打印“跳过（锚点失效）”并直接返回，不计入 `FAILED`，该变异不会被检验，脚本仍可能以 0 退出。这使“16 条规则”的说明不成立。
  3. 审查者本轮的运行被自动权限模式拒绝（原因：分类器判定危险，未给出说明），按规范记为“未复现”，不写成已核实。

### 阻断项 2（R12：父调用结算时取消未结算子调用，设计三处写明但最简实现没有这条路径，也没有用例）

- 引用原文：
  - L560（DQ12 选择 B）“父调用结算时取消其未结算的子调用”。
  - L799 流程 3 第 4 步“结算：……取消该调用的未结算子调用”。
  - L805 流程 4“`cancel()` 与超时都取消该调用的未结算子调用”。
  - L823 流程 7 第 3 步“父调用结算时取消仍处于未结算的子调用”。
  - `src/minimal.rs` L777—L779 在 `settle` 中遍历 `cell.children` 调用 `cancel_call`，但 `children` 只在 L27 声明、L720/L753 取出、L889/L934/L998 初始化为空，`submit`（L841—L1042）与 `start_nested_call`（L595—L603）从未把子调用标识登记到父调用的 `children`。
- 违反的标准：R12（契约验证代码与设计的对外契约一致；代码暴露的问题回改设计）；R9（关键流程与实现一致）。
- 为什么阻断：这是设计反复写明的规则，最简实现里实际不可达，80 个场景用例与 12 个探针用例没有一个让父调用在子调用未结算时结算（`n03_s4` 是父执行器主动取消子调用）。把 L777 的循环删掉，没有用例会失败；按现有代码，父调用结算后子调用继续运行到自身结算，与设计说的行为不同。

### 阻断项 3（R9：不变量、终态表、决策记录与流程或实现互相矛盾）

- 引用原文与矛盾点：
  1. L838 I12“提供方端口 panic 被隔离：裁决方与执行器按失败结算……”；L796 流程 3“执行器 panic → `Unknown`”；`src/minimal.rs` L1591—L1608 执行器 panic 结算为 `Unknown`。I12 与流程、实现相反。设计总图“⑦ 执行 执行器 panic → Unknown”也与 I12 相反。
  2. L366（DQ5 后果）“裁决方在 `decide`、`approve`、`policy_version` 中 panic 时调用以 `Failed` 结算并记诊断”；`src/minimal.rs` L1314、L1320、L1354、L1359、L1495 的 `settle_failed` 不写诊断（L822—L839 的 `diagnostic: None`）。
  3. 终态与调用方状态表 L766—L773：`Terminal::Failed` 只列 `State::Failed { reason }`；L797 流程 3 却写改写方 `Reject { reason }` → 调用方状态 `Rejected(RewriterRejected)`、终态“`Succeeded`（或原终态）”。工具确定失败后改写方返回 `Reject` 时，`minimal.rs` L1647—L1651、L1676—L1691、L1712—L1724 产生 `Terminal::Failed` + `State::Rejected(RewriterRejected)`，表中没有这一组合，也没有用例。
  4. L423（DQ7 后果）“等待互斥组的多个调用不规定先后顺序”；L987“用例暴露并回改：提交时登记等待队列，按提交顺序获得互斥组”；`tests/probes.rs` L142—L168 `probe_exclusive_waiters_fifo` 断言 FIFO；L1030 未解决限制又说“保证互斥组的提交顺序语义不因此改变”。三处对同一行为给出互相矛盾的规定。
  5. L331（DQ4）“恢复时仍避开已读到的标识”；`src/minimal.rs` L178—L232 的 `recover()` 只读 `list()` 后补写终态，标识由 L65—L68 的随机前缀加计数器生成，没有避让已读标识的逻辑。
  6. L788 流程 2 第 1 步“`Allow` → `Approved`”/“`Approve` → `Approved`”，第 2 步“回到步骤 1 重新裁决一次”；但阶段表 L758 规定 `Approved` 只能进入 `AwaitingExclusive` 或 `Executing`，没有回到 `AwaitingAdmission` 的路径。`minimal.rs` L1389—L1421 在改写循环结束后才写 `Approved`，与流程文字不同。
  7. L796 流程 3 第 1 步“`ctx.report_progress`、`ctx.report_partial`、`ctx.report_diagnostic` 发出事件并更新事实”；`minimal.rs` L1081—L1107 的进度与部分结果只发事件，`CallFact`（`contract.rs` L1090—L1106）没有进度或部分结果字段，部分结果在结算时才并入原始结果。
- 违反的标准：R9“领域模型、对外契约、类型与状态、错误、关键流程……相互一致”；R10（终态与状态的对应关系不完整）。
- 为什么阻断：同一份设计对执行器 panic、改写后失败结果的状态、互斥等待顺序、恢复避让标识、Approved 的转移、进度是否写入事实给出不一致的规则；实现只取其中一种，用户确认设计决策和风险时无法判断采用哪一条。

### 阻断项 4（R10：契约走查没有覆盖 `contract.rs` 的全部公开类型、错误与变体；契约骨架含设计没有的元素）

- 引用原文：L851 起“契约走查”三张表；L907—L929 公开类型表；L878—L905 返回值、错误与枚举变体表；L1058 对旧阻断项 3 的回应“契约走查三张表按 `contract.rs` 的实际公开类型、错误与枚举变体逐项列出”。
- 违反的标准：R10（每个公开类型写明构造方、读取方和是否持久化；每个返回值、错误和变体写明产生路径和调用方处置）；R12（契约骨架与设计中的对外契约一致）。
- 为什么阻断：
  1. `src/contract.rs` 的公开类型 `RejectionKind`（L510—L519）、`OutcomeFuture`（L428）、`BatchFuture`（L457）、`ToolFn`（L108）、`AllowAll`（L313）、`KeepOriginal`（L329）、`SystemTimer`（L337）都不在 L909—L929 的公开类型表中；`RejectionKind` 只在变体表 L891 以“七个变体”出现，没有构造方、读取方、是否持久化三栏。
  2. `contract.rs` L209—L218 与 `minimal.rs` L347 有公开枚举变体 `RegistrationError::MissingExecutor { tool }`，但设计的公开类型 L659 只写 `UnsupportedSchema { tool, keyword, path }`，变体表 L884 也没有它。这是契约骨架比设计多出的对外错误。
  3. 设计 L722 只写 `RecoveryReport; // terminalized() -> &[Terminalized]`，流程 6 第 1 步 L815 却引用 `RecoveryReport::diagnostics`；`contract.rs` L1246 有该访问器，公开类型表与返回值表都没有它。
  4. `Outcome` 与 `ModelVisible` 本身没有返回值表的行（L885—L890 只列 `State` 的六个变体），它们作为调用发起方和模型的主要返回值，没有“产生路径 / 调用方处置”的走查答案；用例依赖的访问器（`Outcome::partials`、`Outcome::content`、`ModelVisible::*`、`Partial::as_str` 等）也没有在公开类型注释（L672、L687、L688）中列出。
- 说明：这些元素的语义在正文其他位置大多能找到，问题在于走查表没有按实际契约覆盖，且契约代码比设计多出了 `MissingExecutor` 与两个具名 Future 类型；对旧阻断项 3 的回应因此不成立。

### 阻断项 5（R3/R9：不变量没有对应的设计要求，追踪段与 I1—I12 的定义错位）

- 引用原文：
  - L176“设计要求从每条需求、设计约束、不变量和使用方代码推出。”
  - L178—L199 设计要求表的“来源”列：DR1—DR20 只引用 F、N、C 编号和使用方代码，没有一条引用 I1—I12。
  - L1017“不变量 I1—I12 由场景用例与探针用例分别覆盖：I1—I3（声明快照与校验）见 F01、F03、F13；I4—I6（唯一标识、一次结算、终态不变）见 F02、F05、F09-S7；I7—I8（互斥与祖先冲突）见 F08；I9（策略版本复核）见 F04-S3、F04-S5；I10（原始结果保留）见 F12、N02-S6；I11（事件与事实一致）见 F10；I12（恢复不重复执行）见 F07-S5、F11。”
- 违反的标准：R3“每条需求、设计约束和不变量都有对应设计要求”；R9（追踪与正文一致）。
- 为什么阻断：L827—L838 的 I4 是执行前条件、I7 是原始结果不受改写影响、I9 是取消或超时的终态已确定、I11 是调用时限覆盖全程、I12 是端口 panic 隔离，与 L1017 的“唯一标识、一次结算、终态不变”“策略版本复核”“事件与事实一致”“恢复不重复执行”不对应。照这段文字，I11（时限）与 I12（panic 隔离）都被声称覆盖却指向无关场景；按 I 的实际内容，I12 至少缺裁决方与执行器 panic 的用例（见阻断项 7）。不变量这一层在设计要求与追踪两端都没有成立。

### 阻断项 6（R9/R12：流程 1 对“来源查不到”的拒绝种类与最简实现不一致，且没有用例）

- 引用原文：L782 流程 1 第 2 步“当前来源查不到（被来源删除）或声明与工具组不同 → `Rejected(DeclarationChanged)`”；走查 L899“`NotFound` 产生 `NotInGroup` 或 `DeclarationChanged`”；`src/minimal.rs` L954—L961 受理时 `Current::NotFound` 一律 `Rejected(NotInGroup)`，只有执行前复核（L1521—L1530）才产生 `DeclarationChanged`。
- 违反的标准：R12（契约验证代码与设计的对外契约一致）；R9（流程与实现一致）。
- 为什么阻断：工具在取得工具组之后被来源删除，是 F01、DQ2 明确要处理的分支。设计说受理时给 `DeclarationChanged`，实现给 `NotInGroup`；没有任何用例覆盖“来源在取得工具组后删除了该工具”（`f01_s8` 是隐藏，走隐藏分支）。按 §8 的规则，代码暴露的契约缺口应回改设计，不能留在代码里。

### 阻断项 7（R12：设计写明且可被推翻的多个断言没有用例）

- 引用原文与缺项：
  1. L789“不同且已用过改写 → `Rejected(RevisionLimit)`”、L344 候选 B“不同值的第二次改写以 `RevisionLimit` 拒绝”：没有用例让裁决方两次给出不同改写；`RejectionKind::RevisionLimit` 在全部用例中不出现。
  2. L366 裁决方 `decide`、`approve`、`policy_version` panic（`minimal.rs` L1293、L1317、L1351 实现了隔离）与 L796 执行器 panic（`minimal.rs` L1588）都没有用例；I12 的“均不向调用 API 泄漏 panic”对裁决方与执行器无证据。
  3. L811 流程 5 第 3 步“空批次返回空列表”：没有空 `call_many` 的用例。
  4. L788 `ApprovalVerdict::Deny { reason }` → `Rejected(NotAdmitted)`：没有用例，`Approval::deny` 未被使用。
  5. L569（DQ13）“对模型可见结果的每个部分分别应用”与 N02-S6/S7：工具确定失败的原始原因不经改写时（`minimal.rs` L1698—L1705，`replaced` 为假）直接作为 `State::Failed.reason` 成为 `ModelVisible.text`，不受 `output_limit` 截断；没有用例检查失败原因的超长文本。
  6. L815 流程 6 第 1 步“读取失败时报告为空并记入恢复报告的诊断（见 `RecoveryReport::diagnostics`）”：`MemoryStore::list` 在 `set_fail_reads` 时失败，但没有用例调用读取失败状态下的 `recover()` 并断言 `diagnostics()`。
  7. L747“默认实现：……`KeepOriginal`（返回 `Keep`）、`SystemTimer`”：没有用例配置这两个默认实现或用 `Rewrite::Keep`/`RewriteRecord::Kept`。
  8. 确定失败结果经改写方 `Reject` 的组合（见阻断项 3 第 3 点）：没有用例。
- 违反的标准：R12“每个判定场景和每个可被推翻的断言有用例”；工作流“没有用例失败的规则，要么补用例，要么说明对应规则对使用方为什么不可观察并把它从设计中删去”。
- 为什么阻断：这些是设计流程、状态与决策记录里的可观察规则，破坏后没有用例会失败（例如删掉 `RevisionLimit` 分支、删掉裁决方 `catch_unwind`、删掉失败原因截断、删掉空批次处理），也没有按规则 6 说明不可观察。

## 建议项

1. L19、L954 写“使用方代码按原样写进用例”，但用例用 `block_on(...)` 替代 `.await`、用 `common` 中的 `standard_tools`/`assemble` 装配，没有任何片段是逐字粘贴。建议把“原样”限定为“同一组对外操作与类型”，或列出每段使用方代码对应的用例位置与改动。
2. L843“契约验证 crate `contract-verification/AGENT-003-tools` 独立于工作区成员之外？否：是工作区成员”保留了一问一答的草稿句式，建议改写为陈述句。
3. L713 `pub struct CallFact; // 全部访问器见下` 的“见下”没有对应内容（下一行是 `PhaseEntry`）；下方只有“公开类型”表的构造/读取/持久化三栏。建议列出 `CallFact` 的访问器或把注释指向契约走查节。
4. L760 `Executing` 行的下一阶段列表里 `Settled(Failed)` 出现两次（正常失败与超时），建议合并或区分写法。
5. L612（DQ14）“推翻条件：无”与 R7“每个决策有推翻条件”的形式要求不合；建议写明“无应用内可推翻条件，若出现……重新评估”之类的依据。
6. L243（DQ1 候选 A 评价）把“违反 DR18 中对提供方端口可替换的要求”标为 `〔DR15〕`；DR15 是依赖边界，端口可替换对应 DR18，建议改正编号。
7. L1069 对旧建议 15 的回应说“未解决限制保留存储形式未承诺兼容”，实际这句话在 L9 非目标（“不规定事实的物理格式和持久化兼容策略”），不在“未解决限制”节；建议让引用指向一致。
8. `src/lib.rs` L8 注释仍写“用例在 `tests/caller_e2e.rs`，只经四个能力 trait 和公开类型操作”，是 revision 92 的遗留（`caller_e2e.rs` 已是空占位文件，现在没有四个能力 trait）。建议更新或删除。
9. 设计 L651—L653 只给 `CallId`、`PolicyVersion`、`Timestamp` 标了 `Clone`/比较/序列化能力，但用例依赖 `Declaration`、`Outcome`、`ModelVisible`、`State`、`CallFact`、`PhaseEntry` 等的 `Clone`/`PartialEq`（`contract.rs` 派生了这些）。建议在公开类型节写明各类型的比较、克隆与序列化能力。
10. `tests/use_cases_n.rs` L264 的 `n02_s4` 用 `setup.timer.fire_all()`，同时触发了占用互斥组的第一个调用的计时器，导致第一个调用也以超时结算；N02-S4 的设定是“互斥调用随后结算”，不是超时。建议让 `ManualTimer` 能单独触发等待者的回调，或说明该用例的取舍。
11. `tests/common/mod.rs` L160—L172 的 `is_cancel_or_abort`、`rejected_kind` 把终态判断封装成辅助函数，而 L954 说 `common` “不替调用方……判断终态”。它们是断言助手，不履行契约义务，但建议在 `common/mod.rs` 首行注释里点明，避免与“原样”说明冲突。
12. `src/contract.rs` 的公开类型字段直接包含 `crate::minimal::{GroupSnapshot, Shared}`（L15、L382—L395 等），与 README“`contract.rs` 只放设计第 6 节的公开类型、trait、访问器”的划分略有出入（骨架与最简实现共享内部句柄）。建议在 `contract.rs` 或设计“契约验证”节注明这种耦合只存在于验证代码。
13. 设计没写 `Tool::new` 不带 `.execute` 时注册的行为（`contract.rs` 的 `MissingExecutor`），且 `Tool::new` 默认 `may_have_side_effects=false`、`safe_to_retry=false`（`contract.rs` L126—L128）；建议在工具提供方一节写明默认值与缺执行入口的错误，供使用方判断。

## 可执行证据

| 命令 | 运行结果 | 与设计记录比对 |
| --- | --- | --- |
| `cargo test -p agent003-tools-contract --locked` | 通过。`tests/probes.rs` 12 个通过；`tests/use_cases_f01_f07.rs` 35 个通过；`tests/use_cases_f08_f13.rs` 30 个通过；`tests/use_cases_n.rs` 15 个通过；`caller_e2e.rs` 与单元测试 0 个；无失败。用例名覆盖 F01-S1 到 N03-S4 的全部 80 个场景编号 | 一致。设计 L956 记“全部通过（场景用例 80 个、探针用例 12 个）” |
| `./contract-verification/AGENT-003-tools/mutation-check.sh` | **未复现**。自动权限模式分类器拒绝执行该脚本（判定为危险，未给出说明）；审查者没有用其他方式绕过。只做了只读静态核对：16 条锚点中 15 条在 `src/minimal.rs` 中唯一存在，1 条（`if new_args != argument {`）不存在，运行时会被“跳过（锚点失效）”且不计入失败 | 设计 L979 记“运行结果待补”，与“未复现”一致；但 L1057 声称 16 项逐条破坏无结果支持，且锚点缺失使实际可执行变异只有 15 项（见阻断项 1） |

`design-overview.excalidraw.md` 只核对了 Text Elements，没有解码绘图数据；图与正文连线的一致性未核实。

## 结论

revision 92 的三项阻断项中，阻断项 1（审批后等待互斥组期间策略版本变化重新准入）已闭环（DQ5、流程 2 第 3 步、`minimal.rs` L1493—L1515、`f04_s3`/`f04_s5`）；阻断项 2（无用例的规则）在覆盖面上有明显改进，但变异检查结果缺失且多个流程规则仍无用例，未完全闭环；阻断项 3（契约走查覆盖）不成立，走查表仍未覆盖全部公开类型与变体，且契约代码多出设计没有的公开元素。建议项 16 条中多数已处理，见本轮建议项 1—13。

本轮阻断项 7 项：

1. 变异检查结果未记录，脚本有一条失效锚点（R12）。
2. 父调用结算时取消未结算子调用的规则没有实现路径也没有用例（R12）。
3. 不变量、终态表、决策记录与流程或实现相互矛盾（R9）。
4. 契约走查没有覆盖 `contract.rs` 的全部公开类型、错误与变体，契约骨架含设计没有的元素（R10/R12）。
5. 不变量没有对应设计要求，追踪段与 I1—I12 定义错位（R3/R9）。
6. 流程 1“来源查不到”的拒绝种类与最简实现不一致且无用例（R9/R12）。
7. 多条可被推翻的设计断言没有用例（R12）。

建议项 13 条。阻断项闭环或由用户明确接受风险之前，不得冻结设计或送用户确认。

**阻断项总数：7**
**建议项总数：13**

# 设计审查（revision 109）

> 审查者：独立审查者（独立上下文）。只读了 `docs/WORKFLOW.md`（规范 v3）、`.claude/agents/independent-reviewer.md`、需求基线第 12 版（抽查 F02、F08、N03 的嵌套调用条文）、冻结方案设计 `design.md`（专题状态 revision 109，其中 design.md 产物 revision 17）、`design-overview.excalidraw.md` 的 Text Elements、`contract-verification/AGENT-003-tools/` 的 `README.md`、`src/lib.rs`、`src/contract.rs`、`src/minimal.rs`、`src/stubs.rs`、`tests/common/mod.rs`、`tests/probes.rs`、`tests/use_cases_*.rs` 与 `mutation-check.sh`。没有读取作者的对话或推理过程，没有修改设计、代码或状态文件。

## 审查对象与范围

- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design.md`（revision 109，全文通读，行号 `Lnnn` 指该文件）。
- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/requirements.md`（第 12 版，未变；本轮只复核与流程 7 相关的 F02-S3、F08-S4、N03-S2、N03-S4 条文）。
- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design-overview.excalidraw.md`（只抽查 `## Text Elements` 中状态、阶段与“执行器 panic → Unknown”的条目；压缩绘图数据未解码）。
- `contract-verification/AGENT-003-tools/` 全部源码、用例与脚本（代码行号指对应文件）。
- 来源笔记未重新抽查：本轮修订不涉及来源对照段落。

未能复现的部分：`mutation-check.sh` 再次被自动权限模式拦截，没有运行（见“可执行证据”）。

## 按 rubric 的结论

| 编号 | 结论 | 说明 |
| --- | --- | --- |
| R1 | 通过 | 设计仍只引用第 12 版需求编号，需求基线未修改 |
| R2 | 通过 | 使用方代码与上一轮相同；F11、F09 工具侧场景仍在用例中写出 |
| R3 | 通过 | 设计要求表“来源”列已含 I1—I12（L178—L199）；追踪段 L1045 按 I1—I12 实际定义重写，抽查一致 |
| R4 | 通过 | 每个 DQ 仍有两个以上实质候选与最简基线 |
| R5 | 通过 | 来源对照未改动；抽查引用在上一轮已核对 |
| R6 | 通过 | 依据类型与假设 H1 仍在 |
| R7 | 通过 | 每个 DQ 有选择、拒绝理由、后果、风险、推翻条件（DQ14 已写重新评估情形） |
| R8 | 通过 | 设计元素均能对应需求或约束；流程 7 的 `parent` 记录与契约类型不符，归阻断项 3 |
| R9 | 不通过 | 阻断项 2、3：阶段表与流程 2、实现不一致；流程 7 与 `CallFact` 类型不一致 |
| R10 | 通过（有说明） | 三张走查表已补齐上一轮遗漏的公开类型、错误与变体；仍有少量操作/返回值行未列，见建议 3、7 |
| R11 | 通过 | 总图 Text Elements 的 Phase 八个值、Terminal 六个值与“执行器 panic → Unknown”与正文一致 |
| R12 | 不通过 | 阻断项 1、3：变异检查结果仍未记录；DQ12 的父结算后子调用规则无用例 |
| R13 | 通过 | 非目标、未解决限制、外部依赖、后续待办齐全；`serde`、`serde_json` 登记未变 |
| R14 | 不通过 | revision 108 阻断项 1 仍未闭环（见阻断项 1） |

## 阻断项

### 阻断项 1（R12：变异检查结果仍未记录）

- 引用原文：
  - L1002“脚本的 16 条锚点已按当前 `minimal.rs` 核对；本次会话中自动权限模式阻止了脚本执行（运行脚本被判定为危险操作），运行结果尚未记录，待用户放行后运行并补入本节。”
  - L1085（对 revision 92 阻断项 2 的回应）“变异检查脚本写有 16 项，锚点已核对，运行结果待权限放行后记录”。
  - L1104（对 revision 108 阻断项 1 的回应）“修正‘改写同值也视为改写’锚点为 `&& new_args != argument`；脚本运行仍被自动权限模式阻止，结果待放行后运行并记录”。
- 违反的标准：R12“变异检查结果已记录，未被发现的变异有处置”；审查阻断类型第 7 条。
- 为什么阻断：revision 108 阻断项 1 的另一半（失效锚点）已闭环。`mutation-check.sh` L73 的锚点改为 `&& new_args != argument`，审查者只读核对当前 `src/minimal.rs`：16 条锚点各出现 1 次（16/16），与 L1002 的说法一致。但 16 个变异从未运行，设计引用的“16 项逐条破坏规则”仍没有可执行证据；审查者本轮重试仍被自动权限模式拒绝（记为“未复现”）。按规范 L248，这部分证据由用户在确认时决定是否接受；在运行结果补入之前 R12 不满足。作者在 L1002 的披露属实，没有把未运行写成已通过。

### 阻断项 2（R9：阶段表缺少流程 2 第 4 步与最简实现实际发生的转移）

- 引用原文：
  - L760 `Accepted` 行“可进入的下一阶段或终态：`AwaitingAdmission`、`Settled(Rejected)`（名称、声明、来源不可用）”。流程 1 第 3 步 L788 规定参数校验失败 → `Rejected(InvalidArguments)`；`minimal.rs` L990—L998 在 `Accepted` 阶段直接结算（`f01_s3`），表里没有这条转移。
  - L763 `Approved` 行“可进入的下一阶段或终态：`AwaitingExclusive`（工具声明互斥组时）或 `Executing`；等待期间可 `Settled(Aborted)`、`Settled(Failed)`（超时）”。流程 2 第 4 步 L796 规定执行前复核声明与来源：声明不一致 → `Rejected(DeclarationChanged)`、来源不可用 → `Rejected(Unavailable)`。非互斥工具（如 `read`）在 L1476 进入 `Approved`，L1578—L1606 复核失败后 `settle_rejected` 把阶段推进到 `Settled(Rejected)`：`f01_s5`（非互斥的 `read`）实际产生的阶段日志是 `Accepted → AwaitingAdmission → Approved → Settled(Rejected)`，表里没有 `Approved → Settled(Rejected)`。
  - L764 `AwaitingExclusive` 行“`Settled(Rejected)`（互斥冲突、重新准入拒绝、声明变化）”。流程 2 第 4 步同样规定互斥工具在 `AwaitingExclusive` 阶段可因来源不可用结算 `Rejected(Unavailable)`（`minimal.rs` L1589—L1592），括注缺“来源不可用”。
- 违反的标准：R9“领域模型、对外契约、类型与状态、错误、关键流程……相互一致，足以指导实现”。
- 为什么阻断：阶段表是设计给出的唯一状态机（L756“三者的关系”，列名“可进入的下一阶段或终态”）。按表 `Approved` 不能进入 `Settled(Rejected)`，`Accepted` 的拒绝原因也不含参数非法；流程 2 第 4 步、最简实现和场景用例 `f01_s5` 都产生表外的转移。revision 108 阻断项 3 第 6 点修了改写后回到 `AwaitingAdmission`，但“执行前复核失败”这条路径仍与表不一致。

### 阻断项 3（R9/R12：流程 7 的 `parent` 记录在契约类型中不存在；DQ12 的父结算后子调用规则没有流程和用例）

- 引用原文：
  - L827 流程 7 第 2 步“子调用使用父调用所在工具组，按同一流程 1—4 运行，记录父调用标识 `parent`；时限从子调用提交起独立计时”。L716 `CallFact` 的字段列表（call_id、tool_name、declaration、original_args、final_args、phase、phases、terminal、state、original_result、rewrite、admission、approval、diagnostics、execution）、公开类型表 L933 与 `src/contract.rs` L1090—L1106 都没有 `parent` 字段。`src/minimal.rs` 只在内部 `Cell.parent`（L28）保存，不进入事实。需求基线 F02-S3、N03-S2 只要求子调用有独立标识与事实、结果可从父上下文取得，不要求事实记录父标识。
  - L560（DQ12 后果与风险）“工具执行器在父调用结算后继续使用 `ExecutionContext` 发起的子调用按 `Aborted` 结算（见流程）”。流程 7（L824—L828）没有这条规则；`minimal.rs` L923—L957、L1007—L1040 实现了父调用已结算时子调用按 `Aborted` 结算，但全部用例没有覆盖“父调用结算后再发起子调用”（`ctx.call`/`ctx.start_call` 只出现在 `use_cases_n.rs` L375、L461、`use_cases_f08_f13.rs` L134、`use_cases_f01_f07.rs` L270、`probes.rs` L188、L469，父调用都在执行中）。
- 违反的标准：R9（关键流程与类型一致）；R12（每个可被推翻的断言有用例，未被用例发现的规则要么补用例，要么说明对使用方不可观察）。
- 为什么阻断：实现者按流程 7 会去找或新增 `CallFact.parent`，这要同时改公开类型表、走查表、序列化范围和契约骨架；不新增又与流程 7 的文字不符。DQ12 的“见流程”指向的规则在流程中不存在；删掉 `submit` 的 `parent_settled` 分支（L1003—L1040）与 L915—L958 不会有任何用例失败。

## 建议项

1. L19 仍写“之后原样放进契约验证用例”，与 L964 改后的“以同一组对外操作与类型写进用例……等待用无运行时的 `block_on` 代替 `.await`”不一致；`tests/use_cases_f01_f07.rs` L1 注释也仍写“按设计第 2 节原样写成”。建议统一为 L964 的表述（revision 108 建议 1 未完全处理）。
2. L766 `AwaitingRewrite` 行的下一阶段列表里 `Settled(Failed)` 出现两次（正常失败与超时），与 L765 已合并的写法不一致，建议合并（revision 108 建议 4 的同类问题移到了这一行）。
3. “对外操作”表 L864—L881 没有 `LocalTools::new()`（使用方代码 L138 使用）和 `PolicyVersion::new` / `PolicyVersion::get`（裁决方实现需要构造版本，`stubs.rs` L190、`probes.rs` L308 使用），建议补入。
4. `probe_recover_avoids_read_ids`（`probes.rs` L539—L550）只断言新调用标识不同于旧标识；`reopen` 生成的 `Tools` 使用新的随机前缀（`minimal.rs` L305—L311、L329），删掉 `recover` 登记已读标识的 L197—L202 该探针仍会通过。DQ4 L331 的“避开已读到的标识”在随机前缀下不可观察，建议在 DQ4 写明它是防御性措施，或让探针能触发同前缀冲突。
5. DR11 L190“进度、诊断、部分结果只进入事件与事实”与流程 3 第 1 步 L801（进度只发事件，`CallFact` 没有进度字段）不完全一致，建议改为“只进入事件或事实”。
6. I12 L843 以“提供方端口 panic 被隔离”起句，但只列裁决方、执行器、改写方、观察者；`ToolSource::lookup` / `declarations`、`FactStore::put` / `get` / `list`、`Timer::after` 在 `minimal.rs`（L555—L566、L1061、L1074）没有 `catch_unwind`，panic 会传给调用方或终止工作线程。建议把 I12 限定为列出的端口，或补上其余端口的处置。
7. “返回值、错误与枚举变体”表 L885—L914 没有 `RawResult`、`Content`、`Partial`、`ModelContent` 的行（它们只在公开类型表 L928—L930 出现）；它们经 `Outcome`、`CallFact::original_result`、`RawResult::model_content` 返回给调用方，建议补行或注明在公开类型表走查。
8. L1045 追踪段 I4 只列 F04-S3、F04-S5；I4 还含声明一致（F01-S5）、参数已校验（F03）、占有互斥组（F08-S2），建议补全或写明“主要见”。
9. “用例暴露并回改的问题”表 L1006—L1018 混合了设计回改（L1015）和最简实现/桩的代码修正（L1008—L1014、L1016—L1018）；建议在“处理”列区分“回改设计”和“修正最简实现”，避免把代码缺陷读成设计缺陷。

## 对 revision 108 审查意见的核对

| revision 108 项 | 状态 | 依据 |
| --- | --- | --- |
| 阻断项 1：变异结果未记录，脚本有一条失效锚点 | 未闭环（锚点已修，运行结果仍缺） | `mutation-check.sh` L73；当前 `minimal.rs` 16 条锚点各唯一；L1002、L1104；见本轮阻断项 1 |
| 阻断项 2：父调用结算取消未结算子调用无实现路径与用例 | 闭环 | `minimal.rs` L1055—L1059 登记子调用、L766 取出、L790—L792 取消；`probes.rs` L454—L496 `probe_parent_settle_cancels_unsettled_child` 通过；L804、L828 |
| 阻断项 3：不变量、终态表、决策记录与流程或实现矛盾（7 个子点） | 闭环（阶段表另有本轮阻断项 2） | I12 L843；终态表 L774；DQ7 L423；恢复避让 L197—L202；流程 2 L795 与阶段表 L762；流程 3 L801；`probe_adjudicator_panics_settle_failed_with_diagnostic`、`probe_failed_result_rewritten_to_reject_keeps_failed_terminal` 通过 |
| 阻断项 4：契约走查遗漏公开类型与变体 | 闭环 | `MissingExecutor` L659、L890；`RejectionKind` L686—L689、L899；`OutcomeFuture`/`BatchFuture` L672—L674、L927；`ToolFn` L665、L937；`AllowAll`/`KeepOriginal`/`SystemTimer` L750、L938；`RecoveryReport::diagnostics` L725、L913；`Outcome`/`ModelVisible` L891—L892；能力说明 L752；`Tool::new` 默认值 L664 |
| 阻断项 5：不变量没有对应设计要求，追踪段错位 | 闭环 | L178—L199“来源”列含 I1—I12；L1045 按 I1—I12 定义重写 |
| 阻断项 6：流程 1“来源查不到”的拒绝种类不一致且无用例 | 闭环 | L787、L907；`probes.rs` L520—L536 `probe_source_deleted_after_offer_is_not_in_group` 通过；`minimal.rs` L969—L975 |
| 阻断项 7：多条可被推翻断言无用例 | 闭环 | `probes.rs` L261—L550 的 13 个新探针全部通过；L972—L998 探针表与 `--list` 的 25 个探针名一致 |

revision 108 的 13 条建议项中，11 条已处理（2、3、5、6、7、8、9、10、11、12、13；建议 12 只在 L1122 的回应表注明，契约验证节 L960 未提），2 条部分处理（建议 1 见本轮建议 1，建议 4 见本轮建议 2）。

## 可执行证据

| 命令 | 运行结果 | 与设计记录比对 |
| --- | --- | --- |
| `cargo test -p agent003-tools-contract --locked` | 通过。unittests 0 个；`caller_e2e.rs` 0 个；`tests/probes.rs` 25 个通过；`tests/use_cases_f01_f07.rs` 35 个通过；`tests/use_cases_f08_f13.rs` 30 个通过；`tests/use_cases_n.rs` 15 个通过；无失败。`--list` 核对 25 个探针名与设计 L972—L998 一致，场景用例覆盖 F01-S1 到 N03-S4 的 80 个编号 | 一致。设计 L966 记“全部通过（场景用例 80 个、探针用例 25 个）” |
| `./contract-verification/AGENT-003-tools/mutation-check.sh` | **未复现**。自动权限模式分类器再次拒绝执行（判定为危险操作，未给出说明）；审查者没有用其他方式绕过。只读静态核对：16 条锚点在当前 `src/minimal.rs` 中各出现 1 次（16/16），包括修改后的 `&& new_args != argument`（`minimal.rs` L1447，脚本 L73） | 设计 L1002 记“16 条锚点已按当前 minimal.rs 核对；运行结果尚未记录”，与静态核对和“未复现”一致；没有运行结果可比对（见阻断项 1） |

## 结论

revision 108 的 7 项阻断项中，6 项闭环（阻断项 2—7），阻断项 1 只闭环了失效锚点，变异运行结果仍缺；13 条建议项中 11 条已处理、2 条部分处理。本轮复核在阶段表与流程 7 发现 2 项不一致，加上变异结果 1 项，共 3 项阻断项：

1. 变异检查结果仍未记录（R12）。
2. 阶段表缺少流程 2 第 4 步与最简实现实际发生的转移（R9）。
3. 流程 7 的 `parent` 记录在契约类型中不存在；DQ12 的父结算后子调用规则没有流程和用例（R9/R12）。

建议项 9 条。阻断项闭环或由用户明确接受风险之前，不得冻结设计或送用户确认。

**阻断项总数：3**
**建议项总数：9**

# 设计审查（revision 110）

> 审查者：独立审查者（独立上下文）。只读了 `docs/WORKFLOW.md`（规范 v3）、需求基线第 12 版（未变，抽查与嵌套调用、阶段有关的 F02、F08、N03 条文）、冻结方案设计 `design.md`（专题状态 revision 110，其中 design.md 产物 revision 18）、`contract-verification/AGENT-003-tools/` 的 `src/contract.rs`（`ExecutionContext` 段）、`src/minimal.rs`（未变，只读核对锚点）、`tests/probes.rs` 新增探针、`tests/use_cases_f01_f07.rs` 头注释与 `mutation-check.sh`。没有读取作者的对话或推理过程，没有修改设计、代码或状态文件。

## 审查对象与范围

- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design.md`（revision 110，重点复核 revision 109 之后改动的段落：L19、L190、L331、L694、L752、L758—L767、L824—L829、L844、L865—L895、L964—L1023、L1050、L1130—L1145；其余段落沿用上一轮通读结论，本轮未改）。
- `contract-verification/AGENT-003-tools/` 中本轮改动的文件：`src/contract.rs`（L618 `#[derive(Clone)]`）、`tests/probes.rs`（L553—L575 新探针）、`tests/use_cases_f01_f07.rs`（L1 头注释）；`src/minimal.rs`、`src/stubs.rs`、`tests/common/mod.rs`、`mutation-check.sh` 与 revision 109 时相同。
- 未能复现的部分：`mutation-check.sh` 再次被自动权限模式拦截，没有运行（见“可执行证据”）。

## 按 rubric 的结论

| 编号 | 结论 | 说明 |
| --- | --- | --- |
| R1 | 通过 | 设计仍只引用第 12 版需求编号，需求基线未修改（状态 sha `455ae8001a3b`，未变） |
| R2 | 通过 | 使用方代码未变；用例头注释改为“同一组对外操作与类型”，与 L19、L964 一致 |
| R3 | 通过 | 设计要求表与追踪段未变；I12 的限定与追踪段 L1050 的标签略有出入，见建议 3 |
| R4 | 通过 | 每个 DQ 仍有两个以上实质候选与最简基线，未改 |
| R5 | 通过 | 来源对照未改动 |
| R6 | 通过 | 依据类型与假设 H1 仍在；DQ4 L331 的“防御性措施”标为〔本质推导〕，恰当 |
| R7 | 通过 | 每个 DQ 有选择、拒绝理由、后果、风险、推翻条件，未改 |
| R8 | 通过 | 流程 7 第 2 步已改为内部关联父调用、不写入公开 `CallFact`，与 `CallFact` 字段列表 L716 和 `src/contract.rs` 的 `CallFact` 一致 |
| R9 | 通过 | revision 109 阻断项 2、3 已闭环：阶段表 L760、L763、L764 补全转移；流程 7 L827、L829 与 DQ12 L560、最简实现和用例一致 |
| R10 | 通过 | 走查表补入 `LocalTools::new / register`（L879）、`PolicyVersion::new / get`（L880）、`Content`、`Partial`（L894）、`RawResult`、`ModelContent`（L895）；公开类型注释未写 `ExecutionContext` 的 `Clone`，见建议 1 |
| R11 | 通过 | 总图未变，Phase 八个值、Terminal 六个值与“执行器 panic → Unknown”仍与正文一致；本轮无相关改动 |
| R12 | 不通过 | 阻断项 1：变异检查结果仍未记录；revision 109 阻断项 3 要求的子调用用例已补并运行通过 |
| R13 | 通过 | 非目标、未解决限制、外部依赖、后续待办齐全；验证节的内部耦合说明（L964）已补 |
| R14 | 不通过 | revision 109 阻断项 1 仍未闭环（见阻断项 1）；阻断项 2、3 已闭环 |

## 阻断项

### 阻断项 1（R12：变异检查结果仍未记录）

- 引用原文：
  - L1007（变异检查节）“脚本的 16 条锚点已按当前 `minimal.rs` 核对；本次会话中自动权限模式阻止了脚本执行（运行脚本被判定为危险操作），运行结果尚未记录，待用户放行后运行并补入本节。”
  - L1131（对 revision 109 阻断项 1 的回应）“16 条锚点已静态核对唯一；脚本运行被自动权限模式阻止，结果待用户放行后运行并补入本节”。
- 违反的标准：R12“变异检查结果已记录，未被发现的变异有处置”；审查阻断类型第 7 条。
- 为什么阻断：本轮设计未记录任何变异运行结果，作者在第 1130 节的回应也如实写“结果待用户放行后运行并补入本节”，没有把未运行写成已通过。审查者本轮再次重试 `mutation-check.sh`，仍被自动权限模式拒绝（记为“未复现”）；只读静态核对 16 条锚点在当前 `src/minimal.rs` 中各出现 1 次（16/16），与 L1007 的说法一致。按规范 L248，这部分证据由用户在确认时决定是否接受；在运行结果补入之前 R12 不满足，阻断项保持“未闭环”。

## 建议项

1. L694 公开类型代码块的 `ExecutionContext` 注释只列 `call_id, report_progress, report_partial, report_diagnostic, cancelled, call, start_call`，没有像 L651、L663 那样注明 `Clone`；L752 的能力段已写“`ExecutionContext` 实现 `Clone`”，`src/contract.rs` L618 也已加 `#[derive(Clone)]`。建议在 L694 注释补 `// Clone; ...`，使公开类型节与能力段一致。
2. 对 revision 92 的回应表 L1100 仍写“设计第 2 节使用方代码原样进入用例”，而 L19、L964 与 `use_cases_f01_f07.rs` L1 已统一为“同一组对外操作与类型”。历史回应表保留原文可以接受，但若作为现行约定阅读会与正文冲突，建议加注“已按 revision 110 修订”或改写措辞。
3. L1050 追踪段仍以“I12（端口 panic 隔离）”称呼 I12，而 L844 已把范围限定为裁决方、执行器、改写方与观察者，并明确“来源、存储与计时器端口不在此列，其 panic 不属于本契约保证”。建议改为“I12（裁决方、执行器、改写方、观察者 panic 隔离）”，避免与不变量正文相反。

## 对 revision 109 审查意见的核对

| revision 109 项 | 状态 | 依据 |
| --- | --- | --- |
| 阻断项 1：变异检查结果仍未记录 | 未闭环 | L1007、L1131；脚本未运行（自动权限模式拒绝）；16/16 锚点静态核对一致；见本轮阻断项 1 |
| 阻断项 2：阶段表缺少流程 2 第 4 步与最简实现实际发生的转移 | 闭环 | 阶段表 L760 `Accepted` 行补“参数非法”；L763 `Approved` 行补“`Settled(Rejected)`（执行前复核：声明变化、来源不可用）；等待期间可 `Settled(Aborted)`、`Settled(Failed)`（超时）”；L764 `AwaitingExclusive` 行括注补“执行前复核的声明变化或来源不可用”；L766 `AwaitingRewrite` 行合并重复的 `Settled(Failed)`。与流程 2 第 4 步 L796、`minimal.rs` L990—L998 与 L1578—L1606 的结算路径一致，`f01_s3`、`f01_s5` 用例覆盖 |
| 阻断项 3：流程 7 的 `parent` 记录在契约类型中不存在；DQ12 的父结算后子调用规则没有流程和用例 | 闭环 | 流程 7 第 2 步 L827 改为“子调用在内部关联父调用，用于祖先互斥冲突判断与取消，不写入公开的 `CallFact`”，与 L716 `CallFact` 字段和 `src/contract.rs` L1090—L1106（无 `parent` 字段）一致；第 4 步 L829 补“父调用结算后再经其 `ExecutionContext` 发起的子调用按 `Aborted` 结算，不调用执行入口”；L752 能力段写明 `ExecutionContext` 实现 `Clone` 及该行为；`src/contract.rs` L618 加 `#[derive(Clone)]`；新探针 `probes.rs` L553—L575 `probe_child_started_after_parent_settled_is_aborted` 在父调用 `Succeeded` 后取回保存的 `ExecutionContext` 发起 `ctx.call("read", ...)`，断言状态为 `State::Aborted` 且 `counts.get("read") == 0`，本轮运行通过；探针表 L1003 已列该探针，总数 26 与运行一致 |

revision 109 的 9 条建议项全部已处理：

- 建议 1：L19 与 `use_cases_f01_f07.rs` L1 改为“同一组对外操作与类型”。
- 建议 2：L766 合并为“失败或超时”。
- 建议 3：L879、L880 补入 `LocalTools::new / register`、`PolicyVersion::new / get`。
- 建议 4：DQ4 L331 写明“恢复时把已读到的标识登记为已用，新标识避让，作为防御性措施〔本质推导〕”。
- 建议 5：DR11 L190 改为“只进入事件或事实”。
- 建议 6：I12 L844 限定为“裁决方、执行器、改写方与观察者”，并注明来源、存储与计时器端口不在此列。
- 建议 7：L894、L895 补入 `Content`、`Partial` 与 `RawResult`、`ModelContent` 行。
- 建议 8：L1050 追踪段 I4 补“声明一致见 F01-S5、参数已校验见 F03、占有互斥组见 F08-S2”。
- 建议 9：L1013—L1023 “用例暴露并回改的问题”表“处理”列逐条标明“修正最简实现”“修正桩来源”“回改设计”“回改设计并修正最简实现”。

## 可执行证据

| 命令 | 运行结果 | 与设计记录比对 |
| --- | --- | --- |
| `cargo test -p agent003-tools-contract --locked` | 通过。unittests 0 个；`caller_e2e.rs` 0 个；`tests/probes.rs` 26 个通过（含新增 `probe_child_started_after_parent_settled_is_aborted`）；`tests/use_cases_f01_f07.rs` 35 个通过；`tests/use_cases_f08_f13.rs` 30 个通过；`tests/use_cases_n.rs` 15 个通过；无失败 | 一致。设计 L970 记“全部通过（场景用例 80 个、探针用例 26 个）”，实际场景 35 + 30 + 15 = 80 个、探针 26 个 |
| `./contract-verification/AGENT-003-tools/mutation-check.sh` | **未复现**。自动权限模式分类器再次拒绝执行（判定为危险操作，未给出说明）；审查者没有用其他方式绕过。只读静态核对：16 条锚点在当前 `src/minimal.rs` 中各出现 1 次（16/16） | 设计 L1007 记“16 条锚点已按当前 minimal.rs 核对；运行结果尚未记录”，与静态核对和“未复现”一致；没有运行结果可比对（见阻断项 1） |

## 结论

revision 109 的 3 项阻断项中，阻断项 2、3 已闭环，阻断项 1（变异检查结果未记录）仍未闭环；9 条建议项全部已处理。本轮对阶段表、流程 7、公开类型能力、走查表、追踪段与回应表的复核没有发现新的阻断项，只留 3 条措辞或注释一致性的建议：

1. 变异检查结果仍未记录（R12）。

建议项 3 条。阻断项闭环或由用户明确接受风险之前，不得冻结设计或送用户确认。

**阻断项总数：1**
**建议项总数：3**

# 设计审查（revision 112）

> 审查者：独立审查者（独立上下文）。只读了 `docs/WORKFLOW.md`（规范 v3）、冻结方案设计 `design.md`（专题状态 revision 112，其中 design.md 产物 revision 20）、`contract-verification/AGENT-003-tools/` 的 `mutation-check.sh`、`src/minimal.rs`（只读核对锚点与恢复状态）与测试运行输出。没有读取作者的对话或推理过程，没有修改设计、代码或状态文件。

## 审查对象与范围

- `docs/topics/AGENT-003-TOOLS-REQUIREMENTS/design.md`（revision 112，复核本次改动的 L1005—L1028“变异检查”节、L1109—L1121 的回应表文字、L1170—L1176“对 revision 110 审查意见的回应”表，以及 L694、L1071 对应 revision 110 建议 1、3 的改动；其余段落沿用 revision 110 的复核结论）。
- `requirements.md` 第 12 版未变（sha `455ae8001a3b`，未 stale）。
- `contract-verification/AGENT-003-tools/mutation-check.sh`（L32、L36、L41、L43 改为 `${label}`）与 `src/minimal.rs`（未变，16 条锚点各唯一）。

未能复现的部分：`mutation-check.sh` 再次被自动权限模式拦截，没有运行（见“可执行证据”）；16 项变异结果来自用户运行，按规范 L248 作为用户提供的证据核对。

## 按 rubric 的结论

| 编号 | 结论 | 说明 |
| --- | --- | --- |
| R1 | 通过 | 需求基线未修改 |
| R2 | 通过 | 使用方代码与用例未变 |
| R3 | 通过 | 设计要求表与追踪段未变；I12 标签 L1071 已改为“裁决方、执行器、改写方与观察者 panic 隔离”，与 L844 一致 |
| R4 | 通过 | DQ 未改 |
| R5 | 通过 | 来源对照未改 |
| R6 | 通过 | 依据类型与假设未改 |
| R7 | 通过 | DQ 未改 |
| R8 | 通过 | 本次改动只涉及验证记录与回应表，未改设计元素 |
| R9 | 通过 | 变异检查节与脚本行为、用例套件一致；其余状态机与流程沿用 revision 110 结论 |
| R10 | 通过 | 走查表未改；L694 `ExecutionContext` 注释已补 `Clone`，与 L752 能力段和 `contract.rs` L618 一致 |
| R11 | 通过 | 总图未改，与正文一致 |
| R12 | 通过 | 16 项变异结果已记录：退出码 0，13 项用例失败、3 项挂住由看门狗终止；与设计表逐行一致；锚点 16/16 唯一的静态核对一致 |
| R13 | 通过 | 外部依赖、后续待办未改 |
| R14 | 通过 | revision 110 阻断项 1 与 3 条建议项均已闭环 |

## 阻断项

无。

## 建议项

无。

## 对 revision 110 审查意见的核对

| revision 110 项 | 状态 | 依据 |
| --- | --- | --- |
| 阻断项 1：变异检查结果仍未记录（R12） | 闭环 | L1005—L1028 记录用户运行结果：退出码 0，16 项变异全部被发现；表内 16 行与 `mutation-check.sh` 的 16 个 `run_mutation` 标签一一对应，其中 13 行为“用例失败”、3 行为“挂住，看门狗终止”（改写参数后不重新校验、取消不生效、超时不生效），数量与用户运行说明一致。L1130、L1155、L1172 的回应表同步引用该节。审查者重跑被自动权限模式拒绝，记为“未复现”；按规范 L248，用户运行结果由用户在确认时接受，记录本身已完备 |
| 建议 1：L694 公开类型注释未写 `ExecutionContext` 的 `Clone` | 闭环 | L694 改为“Clone; call_id, report_progress, report_partial, report_diagnostic, cancelled, call, start_call” |
| 建议 2：旧回应表仍写“原样进入用例” | 闭环 | L1121 改为“设计第 2 节使用方代码以同一组对外操作与类型进入用例”；全文剩余“原样”只在代码注释 L164、推翻条件 L311 和历史回应描述 L1137、L1158 中，均非现行约定表述 |
| 建议 3：追踪段 I12 标签与限定范围不符 | 闭环 | L1071 改为“I12（裁决方、执行器、改写方与观察者 panic 隔离）” |

## 对本次修改引入矛盾的检查

- `mutation-check.sh` 只改 L32、L36、L41、L43 的 `$label（` → `${label}（`，16 个 `run_mutation` 调用与锚点未变；当前 `src/minimal.rs` 中 16 条锚点各出现 1 次（16/16），文件已恢复原状（`cargo test` 全部通过）。
- “变异检查”节的“单次运行有 60 秒看门狗”“结束后恢复原文件”与脚本描述一致；3 项挂住对应改写后重新校验、取消、超时三条规则，与脚本用例的等待结构相容，未与流程或阶段表冲突。
- L1028 的“脚本在输出非空前修正过一处问题”是对本次脚本修正的记录，不改变契约验证结论；未发现与公开类型、流程或走查表的矛盾。

## 可执行证据

| 命令 | 运行结果 | 与设计记录比对 |
| --- | --- | --- |
| `cargo test -p agent003-tools-contract --locked` | 通过。unittests 0 个；`caller_e2e.rs` 0 个；`tests/probes.rs` 26 个通过；`tests/use_cases_f01_f07.rs` 35 个通过；`tests/use_cases_f08_f13.rs` 30 个通过；`tests/use_cases_n.rs` 15 个通过；无失败 | 一致。设计 L970 记“场景用例 80 个、探针用例 26 个”；L1028 记“运行后契约测试全部通过” |
| `./contract-verification/AGENT-003-tools/mutation-check.sh` | **未复现**。自动权限模式分类器再次拒绝执行（判定为危险操作，未给出说明）；审查者没有用其他方式绕过。只读静态核对：16 条锚点在当前 `src/minimal.rs` 中各出现 1 次（16/16）；脚本 16 个变异标签与设计 L1010—L1026 表格逐行一致，13 项“用例失败”、3 项“挂住，看门狗终止” | 设计 L1007 记用户运行“退出码 0，16 项全部被发现”，表格与本轮静态核对一致；审查者未独立运行，结果按用户提供的证据记录（见 R12） |

## 结论

revision 110 的剩余阻断项 1 已由用户运行结果与设计记录闭环，3 条建议项均已处理；本次修改未引入矛盾。本轮无阻断项、无建议项。设计可进入用户确认；16 项变异结果源自用户运行，审查者本人未复现，用户确认时自行决定是否接受该证据。

**阻断项总数：0**
**建议项总数：0**
