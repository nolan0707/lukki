# 方案设计

> 以冻结的需求基线（第 12 版）为输入，设计阶段不得修改需求基线；需求有缺陷时退回需求基线。先写使用方代码，再推导设计要求、比较候选、组装契约，最后用契约验证代码检验。先独立推导候选，再逐项对照来源机制；禁止以“来源这样做”作为唯一理由，也不跳过来源对照。

## 目标与非目标

**目标**：为 Agent 运行时提供工具能力（`agent-tools`）：装配配置方接入工具来源与处理器后，调用发起方从一组工具提交调用并得到结果，观察与记录方读取事实，恢复方在新进程中补写遗留调用的终态。

**非目标**：不实现模型调用协议、会话存储、进程调度或运行时；不约束模型服务自行执行的工具；不承诺恰好一次语义、取消时限或外部资源停止（见需求基线各边界）；不提供环绕执行或改写声明（需求基线未纳入，见后续待办）；不规定事实的物理格式和持久化兼容策略。

**本版设计原则**（来自用户反馈与需求基线）：

- 调用方拿到 tools 模块提供的具体类型直接完成判定场景，不实现 trait，也不按角色组合对象；面向角色的划分只用于需求基线的适用对象说明，不进入调用方契约。
- 每个对外签名表达使用方想做的一件事，名称不讲内部机制；外部输入出错（名称不在组内、参数非法、来源不可用、声明已变化）都是这次调用的结果。
- 调用方不需要记住额外义务：能从结构上保证的由结构保证（调用只能从交给模型的那组工具发出）。

## 使用方代码

以下代码是各角色按最想写的样子写的判定场景，标明对应场景编号。它不依赖任何已有实现，是候选评价的判据和对外契约的来源，之后以同一组对外操作与类型写进契约验证用例（`contract-verification/AGENT-003-tools/`）。

### 装配配置方（F01-S7、N01-S1、N02）

```rust
let tools = Tools::builder()
    .source(local_tools)          // 工具来源：声明与执行入口
    .source(mcp_source)
    .adjudicator(policy)          // 裁决方：准入、审批、策略版本、改写参数
    .result_rewriter(redactor)    // 扩展干预方：改写模型可见结果
    .events(recorder)             // 事件接收
    .facts(sqlite_store)          // 调用事实存储
    .timer(system_timer)          // 计时器
    .call_timeout(Duration::from_secs(30))
    .output_limit(64 * 1024)
    .build()?;                    // 有来源或事实存储缺失、上限为零时在这里报错

// 新增来源后取得工具组，看到新来源的声明与更新后的声明
tools.add_source(new_source);     // 新来源排在前面，同名工具以新来源为准
tools.set_visible("dangerous", false); // 从工具组移除
let offer = tools.offer();
for decl in offer.declarations() { /* 工具名、描述、输入 schema、副作用与可重试声明 */ }
```

### 模型编排调用发起方（F01、F02、F05、F06、F08、F09、F12、N02）

```rust
let offer = tools.offer();                      // 这一轮交给模型的一组工具
send_to_model(offer.declarations());

// 模型给出若干调用；每一次（包括名称不在组内、参数非法）都得到一个结果
for (name, args) in model_tool_calls {
    let outcome = offer.call(name, args).await; // Outcome，带调用标识
    feed_back(outcome.model_visible());         // 模型可见结果：内容或未执行原因
}

// 并发提交并按提交顺序取结果（F08-S1）
let batch = offer.call_many(model_tool_calls);
let outcomes = batch.outcomes().await;          // Vec<Outcome>，顺序与提交一致，各带标识

// 只等待第二个互斥调用，第一个继续推进（F08-S3）
let a = offer.call("write_file", json!({"path": "a"}));
let b = offer.call("write_file", json!({"path": "b"}));
let out_b = b.outcome().await;                  // a 在期间继续推进并结算
let out_a = a.outcome().await;

// 取消（F09）
let handle = offer.call("bash", json!({"cmd": "sleep 100"}));
handle.cancel();
let out = handle.outcome().await;               // 取消返回后终态已确定
assert!(matches!(out.state(), State::Cancelled { .. } | State::Aborted { .. }));

// 区分五种结果（F06-S4）
match out.state() {
    State::Succeeded { content } => { /* 内容 + 可选结构化数据 + 截断标记 */ }
    State::Failed { reason } => { /* 失败原因（已按模型可见版本改写） */ }
    State::Rejected(rejection) => { /* 未执行：原因与失败参数位置；改写成拒绝亦在此 */ }
    State::Cancelled { .. } | State::Aborted { .. } => { /* 取消或中止 */ }
    State::Unknown { .. } => { /* 结果无法确认，不自动重试 */ }
}
```

### 程序化调用发起方（F07、N03）

```rust
let outcome = tools.offer().call("read", json!({"path": "README.md"})).await;
let decl = tools.offer().declaration("read");       // 读副作用与可重试声明
if matches!(outcome.state(), State::Unknown { .. }) && decl.may_have_side_effects() {
    // 不自动重试；由调用发起方决定
}
```

### 嵌套调用发起方（工具执行器内部，F02-S3、F08-S4、N03-S2、N03-S4）

```rust
// 在工具执行入口内部
fn execute(args: &Value, ctx: &ExecutionContext) -> Result<RawResult, ToolFailure> {
    ctx.report_progress("grep: 扫描中");
    let child = ctx.call("grep", json!({"pattern": args["pattern"]}));   // 子调用，独立标识
    match child.state() {
        State::Succeeded { content } => Ok(RawResult::text(content.text())),
        State::Rejected(rejection) => Err(ToolFailure::failed(rejection.reason())),
        _ => Err(ToolFailure::failed("子调用未成功")),
    }
}

// 请求取消子调用并同步等待其终态（N03-S4）
let child = ctx.start_call("grep", json!({"pattern": "slow"}));
child.cancel();
let child_outcome = child.wait();
```

### 观察与记录方（F02、F05、F10、F12）

```rust
let sub = tools.subscribe(|event: &CallEvent| {
    // 建立、阶段变化、进度、部分结果、结算、诊断；每条带调用标识
    log(event.call_id(), event.kind());
});

let fact = tools.fact(&call_id)?.expect("已提交的调用有记录");   // Err 是读取失败，None 是没有记录
let raw = tools.raw_result(&call_id)?.expect("已执行调用有原始结果"); // 改写前的原始结果
assert_eq!(fact.terminal(), Some(Terminal::Succeeded));
drop(sub);                               // 退订
```

### 恢复方（F11、F07-S5）

```rust
// 新进程，只拿到同一份事实存储；不需要提供实例标识
let report = tools.recover();            // 补写终态：未开始执行 → Aborted，可能已开始 → Unknown
for item in report.terminalized() {
    log(item.call_id(), item.terminal());
}
```

### 工具提供方（F03、F07、F13、N01）

```rust
let source = LocalTools::new();
source.register(Tool::new("read", schema)
    .may_have_side_effects(false)
    .safe_to_retry(true)
    .execute(|args, ctx| { /* 返回结果、失败原因、进度与部分结果；可读 ctx.cancelled() */ }))?;
source.register(Tool::new("write_file", schema).may_have_side_effects(true).safe_to_retry(false)
    .exclusive_group("file-write")
    .execute(|args, ctx| { /* ... */ }))?;
```

### 裁决方与扩展干预方（F04、F13、F06、F12）

```rust
impl Adjudicator for Policy {
    fn policy_version(&self) -> PolicyVersion { /* 策略每变一次，版本不同 */ }
    fn decide(&self, call: &CallView) -> Decision {
        match call.tool_name() { "write_file" => Decision::require_approval(), _ => Decision::allow() }
    }
    fn approve(&self, request: &ApprovalRequest) -> Approval {
        // Approval::approve()、Approval::deny("原因")，可 with_args 改写参数
        Approval::approve()
    }
}

impl ResultRewriter for Redactor {
    fn rewrite(&self, call: &CallView, original: &RawResult) -> Rewrite {
        // 替换模型可见内容（文本、结构化数据、部分结果）、改为拒绝或失败、保持原样
        let mut content = original.model_content();   // 全部部分的副本
        content.set_text(redact(content.text()));
        Rewrite::replace(content)
    }
}
```

## 设计要求与设计问题

### 设计要求

设计要求从每条需求、设计约束、不变量和使用方代码推出。编号只在本文引用；对应的设计问题在下一节。

| 编号 | 来源 | 设计要求 |
| --- | --- | --- |
| DR1 | F01、N01 | 提供“工具组”对象：持有取得时的声明集合；调用按组内声明受理和执行；来源新增、可见性变化、声明替换在新取得的工具组中可见 |
| DR2 | F01、I3 | 名称不在组内、参数非法、来源不可用、声明在受理后改变都产生带标识的“未执行”结果，不调用执行入口；组外声明变化不影响已受理调用 |
| DR3 | F02、F11、I1 | 每次调用在受理时获得进程间不冲突的唯一标识，贯穿结果、事件与事实；恢复不需要实例标识 |
| DR4 | F03、I3 | 受支持 schema 子集在注册时确定并拒绝不支持的关键字；参数在准入前校验，错误带路径 |
| DR5 | F04、F13、I4 | 准入与审批是调用生命周期的一步；决定与审批记录带策略版本；等待互斥之后执行之前复核策略版本，变化则重新准入；改写参数后重新校验并重新准入，同值改写不循环，反复改写有终止规则 |
| DR6 | F05、F10、I1、I2 | 每次调用有阶段与终态；事件与事实按调用标识可读；未执行和取消的调用也保留标识与事实；读取区分无记录与失败 |
| DR7 | F06、F12、I6、I7 | 结果区分成功、失败、拒绝、取消、中止、未知；模型可见结果由原始结果、扩展改写和输出限界决定；原始结果独立保存；改写覆盖全部部分，改写方失败按原始结果结算并记诊断 |
| DR8 | F07、F11、I10 | 开始执行后无法确认的结果为未知，未开始为已中止；未知与恢复补写的调用不再交给执行入口；恢复只读事实存储并只补写未结算调用 |
| DR9 | F08、I5 | 批次按提交顺序交付并各自带标识；同互斥组不重叠；等待一个结果不阻塞其他调用；嵌套调用请求祖先持有的互斥组时立即以冲突结算 |
| DR10 | F09、I9 | 取消立即把未结算调用结算为确定终态（未开始中止、已开始取消），此后不调用执行入口也不再等待改写；已结算调用取消不改变终态；部分结果与终态分别可读 |
| DR11 | F10、I8、I12 | 观察者收到的每条事件带标识；观察者失败只影响自己并停止接收；进度、诊断、部分结果只进入事件或事实，不改变模型可见结果 |
| DR12 | F03、F07、F04、I12 | 工具声明含副作用、可重试与互斥组；工具提供方注册、执行入口与上下文回调；声明不合法注册时拒绝 |
| DR13 | N02、I11 | 调用时限从提交起覆盖准入、审批、互斥、执行、改写，超时结算为失败并阻止后续执行；输出限界作用于模型可见结果的每个部分并带截断标记，原始结果不受影响 |
| DR14 | N03 | 三种调用形态与不同工具提供方共用同一组操作和同一管线；嵌套调用有独立标识、事实与取消，结果可从父上下文取得 |
| DR15 | C01、C04 | 只依赖 `agent-core` 与登记的 `serde`、`serde_json`；不依赖 Loop、Runtime、Provider、异步运行时或终端 |
| DR16 | C02 | 公开类型是内部领域类型，不承担序列化协议承诺；只有事实为存储持久化需要序列化 |
| DR17 | C03 | 不读 stdin、不打印 stdout、不弹终端审批、不调用 `process::exit()` |
| DR18 | 使用方代码 | 调用发起方只持有具体类型 `Tools`、`ToolOffer`、`CallHandle`、`CallBatch`、`Outcome`、`CallFact`、`CallEvent`；工具提供方、裁决方、扩展干预方、观察与记录方各实现一个端口 trait；不按角色组合 trait |
| DR19 | 使用方代码 | 外部输入出错是结果：`offer.call` 不返回错误，总是给出 `Outcome`；只有配置错误在 `build()`、注册错误在 `register()`、读取错误在 `fact()`/`raw_result()` 出现 |
| DR20 | 使用方代码 | 同步执行入口通过 `ExecutionContext` 上报进度、部分结果与诊断、发起嵌套调用；工具执行器可以在阻塞代码中读取消标记 |

### 设计问题

| 编号 | 问题 | 服务需求 | 合格判据 | 硬约束 | 可自由选择 |
| --- | --- | --- | --- | --- | --- |
| DQ1 | 对外能力的组织形态 | F01—F13、N01—N03、C01 | 各角色只用具体类型或单个端口 trait 完成使用方代码 | 调用方不实现能力 trait、不按角色组合（用户约束）；DR18 | 类型名、内部字段 |
| DQ2 | 工具组与声明如何绑定到调用 | F01、N01 | 组内声明决定执行；声明变化、移除、新增可观察 | DR1、DR2 | 快照表示、比较方式 |
| DQ3 | 参数校验的位置与 schema 子集 | F03、F13 | 非法参数不执行、错误带路径、不支持关键字注册时拒绝 | DR4 | 子集边界、错误文本 |
| DQ4 | 调用身份何时建立、如何跨进程唯一 | F02、F05、F11 | 未执行调用也有标识与事实；恢复后新调用不冲突 | DR3、DR6 | 标识格式 |
| DQ5 | 准入、审批、策略版本与重新准入 | F04、F13 | 审批后策略变化不沿用旧审批；改写参数重新校验重新准入；终止规则 | DR5 | 策略版本类型、重新准入时点 |
| DQ6 | 结果改写与原始结果、终态的分离 | F06、F12 | 改写覆盖全部部分；原始结果保留；执行真相与调用方可见状态都可读 | DR7 | 改写接口形状 |
| DQ7 | 并发、批次与互斥 | F08 | 顺序交付、互斥不重叠、不互相卡住、嵌套不自锁 | DR9 | 执行载体、等待队列顺序 |
| DQ8 | 取消与超时 | F09、N02 | 取消/超时返回即有终态；后续不执行不再等待改写；时限覆盖全程 | DR10、DR13 | 取消信号形式、计时实现 |
| DQ9 | 事件、订阅与事实 | F10、F11 | 事件带标识、观察者隔离、读取区分无记录与失败、恢复只读存储 | DR6、DR11、DR8 | 存储端口形状、事件载体 |
| DQ10 | 未知结果与恢复 | F07、F11 | 执行后无法确认为未知；恢复按是否已开始补写；不再执行 | DR8 | 开始执行记录方式 |
| DQ11 | 来源接入与提供方端口 | N01、N03、C01 | 新来源不改调用方代码；提供方实现端口；内置来源提供有意义实现 | DR12、DR14、DR18 | 端口数量、默认实现 |
| DQ12 | 嵌套调用 | F02、F08、N03 | 嵌套调用经过同一管线、独立标识与事实、可取消 | DR9、DR14、DR20 | 同步/异步入口 |
| DQ13 | 输出限界与截断 | N02 | 每个模型可见部分受限并带标记；原始结果不受影响 | DR13 | 截断位置、结构化数据截断形式 |
| DQ14 | 调用方义务与结构保证 | 全部 | 能由结构保证的不留给调用方；留下的义务逐条可检查 | DR18、DR19 | 标记方式 |

## 决策记录

每条决策写明：设计问题、候选（含最简基线）、来源对照、评价、选择与拒绝理由、后果与风险、推翻条件。评价中的依据类型标为〔来源事实〕〔本质推导〕〔假设〕〔项目约束〕；来源事实的位置引用 `docs/research/implementations/*/agent-tools.md` 的行号。

### DQ1 对外能力的组织形态

**候选**

- A（最简基线）：单一 `Tools` 具体类型提供全部操作，提供方与观察方通过函数参数（闭包）接入，没有 trait。
- B：具体类型 `Tools`、`ToolOffer`、`CallHandle`、`CallBatch` 作为调用方入口；提供方侧（来源、裁决方、扩展干预方、事件、事实存储、计时器）各一个单职责端口 trait，模块提供 `LocalTools` 与裁决方、改写方的默认实现。
- C：四个能力 trait（目录、调用、观察、恢复）由 `Tools` 实现，调用方持有 `Roles` 组合。
- D：只有一个 `ToolHandler` trait，把准入、执行、改写、观察合在一个处理器链上（来源多数采用处理器链）。

**来源对照**

- Codex：声明与执行器分离，`ToolRouter` 组合声明与处理器，`ToolCallRuntime` 管生命周期，并行与审批在编排器一侧〔来源事实，codex L120、L144、L154、L166〕。对应 B 的 `ToolSource` 与工具调用管线分开。
- DeepSeek Harness：`ToolDefinition` 注册，pre/post-execute 包装链是核心扩展点〔来源事实，deepseek-harness L130、L232〕。处理器链（D）在来源存在，但来源的包装链没有统一失败规则：包装器可替换取消信号、可伪造结果〔来源事实，deepseek-harness L172；claude-code L261〕。
- Pi Agent：扩展通过 handler 顺序执行并可在 afterToolCall 修改结果〔来源事实，pi-agent L231〕。同 D 的代价。
- Claude Code：hooks、权限规则、SDK callback、mod 多种主体挂在不同位置〔来源事实，claude-code L115、L165、L243〕。
- 旧设计 C 经过一轮审查：调用方要自己组合角色 trait，且四个 trait 把“拿工具组”“等待结果”“订阅”拆到不同对象上〔项目约束：用户反馈〕。来源没有对应的“角色组合”形态。

**评价**

- A 的调用方代码最直接，但闭包参数没有名称，装配配置方只能按位置记参数；来源与事实存储需要可替换，闭包无法表达“同一来源被多个 Tools 共享”和恢复方只依赖存储的实际结构〔本质推导〕；违反 DR18 中对提供方端口可替换的要求〔DR18〕。淘汰。
- C 被用户反馈直接淘汰：契约要求调用方理解并组合四个能力〔项目约束〕，而且观察与恢复操作分散，使用方代码要先拼装角色。
- D 的处理器链让外部处理器包住执行，导致超时、取消、改写都由处理器决定，模型可见结果依赖处理器顺序，与 DR7、DR11、DR13 的“核心决定结算与可见结果”冲突〔本质推导；来源事实反例见上〕。淘汰。
- B 保留每个端口单一职责和独立使用角色（来源实现 `ToolSource`、裁决方实现 `Adjudicator`、扩展干预方实现 `ResultRewriter`、观察方实现 `EventSink`、存储实现 `FactStore`、计时实现 `Timer`），调用方只用具体类型。代价是端口 trait 数量多；但每个都有需求中的独立角色（`ToolSource`：工具提供方与 N01；`Adjudicator`：裁决方与 F04；`ResultRewriter`：扩展干预方与 F12；`EventSink`：观察与记录方与 F10；`FactStore`：F10、F11；`Timer`：N02 的可测试性），不属于过度设计〔本质推导〕。

**选择**：B。

**后果与风险**：调用方与提供方两侧各有一组类型；端口 trait 的方法必须保持对象安全（用 `Arc<dyn ...>` 持有）。假设：装配配置方愿意为每种端口写一个小实现（登记为假设 H1，验证阶段用桩覆盖）。

**推翻条件**：如果实现阶段出现某个端口没有独立使用方，或调用方仍要组合多个类型才能完成一次操作，重新评估合并该端口。

### DQ2 工具组与声明如何绑定到调用

**候选**

- A（最简基线）：`offer()` 只返回声明列表，调用时按当前来源重新解析并执行。
- B：`ToolOffer` 是取得时的声明快照；提交时核对当前组与声明，执行前再核对一次；任何不一致以未执行结果结算。
- C：每个调用携带声明的稳定版本号，来源负责维护版本；调用只比较版本。
- D：工具组的声明永久固定，来源变化只影响新 `Tools` 实例。

**来源对照**

- DeepSeek Harness：声明快照加分发前按对象身份重新解析，单次快照不足以防注册替换〔来源事实，deepseek-harness L132、L142〕→ 支持 B 的两次核对。
- Pi Agent：请求前比较 transcript 声明与可执行集合，声明与可执行集合分离〔来源事实，pi-agent L120、L192〕→ 支持“组内声明与实际执行来源分别保存、调用时比较”。
- OpenCode：请求快照，同名替换有静态测试〔来源事实，opencode L142〕→ 支持快照。
- Codex：声明与执行器分离，外部工具重名跳过并保留先注册者，可信工具重名走错误处理〔来源事实，codex L132〕→ 同名冲突需要规则。
- 来源无“声明版本号由来源维护”的做法；版本在来源原地修改时不可靠〔本质推导〕。

**评价**

- A 无法满足 F01-S5（受理后声明替换必须不执行）与 N01-S2（旧组按新声明执行要说明声明已变化）〔需求〕。淘汰。
- C 把版本维护义务推给每个来源，来源漏增版本就绕过检查〔本质推导〕；与 DR19（结构保证）冲突；且不支持“来源未提供版本”的新来源（N01）〔需求〕。淘汰。
- D 与 F01-S7（已有工具声明被更新后新工具组可见）冲突〔需求〕。淘汰。
- B 满足全部场景；阅读使用方代码时 `offer.call` 不需要携带绑定对象，工具组自己承担绑定。代价：声明比较需要内容等价（规范化 JSON），`Declaration` 必须可比较〔本质推导〕。

**选择**：B。同名规则：来源按装配顺序排列，`add_source` 加入的来源排在最前；同一来源内注册同名工具替换旧声明（用于声明更新）；已可见的来源排在前面时以它为准。

**后果与风险**：`ToolOffer` 持有取得时的声明副本，长期持有旧 offer 的调用方会看到“声明已变化”的结果，这是需求要求的行为。风险：声明在两次核对之间被替换又换回不会被发现（拉取式核对）；登记为限制。

**推翻条件**：如果来源能对每次声明变化给出可靠的单调版本，且 N01 的第三方来源都愿意维护，可以简化为比较版本。

### DQ3 参数校验的位置与 schema 子集

**候选**

- A（最简基线）：交给执行入口自行校验，Tools 只保证 JSON 可解析。
- B：Tools 在注册时校验 schema 属于受支持子集，准入前按声明校验参数，返回带路径的违规列表；改写后的参数再次校验。
- C：只做 serde 反序列化，报告解析器遇到的首个错误。

**来源对照**

- DeepSeek Harness：受支持 JSON Schema 子集、路径化违规；直接注册的原始定义不自动获得校验〔来源事实，deepseek-harness L144、L148〕→ 支持 B，同时说明“直接注册绕过校验”是反例。
- Pi Agent：有校验工具；扩展改参后不重新校验〔来源事实，pi-agent L132、L231〕→ 反例，支持 B 的改写后重新校验。
- Claude Code：校验失败不开始执行；输入可在校验之后被替换〔来源事实，claude-code L188、L279〕→ 支持在改写后重新校验。
- OpenCode：原始 JSON Schema 直接放行，codec 构造失败时按原值传递〔来源事实，opencode L140〕→ 反例，放行任意 schema 会漏掉 F03-S3。
- Codex：把原始载荷留给 handler 解析〔来源事实，codex L136〕→ 对应 A，不满足 F03-S1/S2 的可定位要求。
- serde 反序列化首错（C）在来源只有 Codex 类似路径，定位能力弱于 B〔来源事实〕。

**评价**

- A 不满足 F03-S1/S2（参数非法必须在执行前拒绝且错误指向位置）〔需求〕。淘汰。
- C 无法给出嵌套路径且只报首个错误〔本质推导〕；与 F03-S2 不匹配。淘汰。
- B 满足 F03 与 F13-S2；代价是子集边界要写清楚。子集取：`type`（object、array、string、number、integer、boolean、null）、`properties`、`required`、`items`、`additionalProperties`（布尔）、`enum`、`description`。其余关键字在 `register` 时返回 `RegistrationError::UnsupportedSchema { keyword, path }`〔本质推导〕。

**选择**：B。

**后果与风险**：想使用 `oneOf`、`pattern` 等关键字的来源要在工具提供方一侧预校验或等待后续扩展。风险低。

**推翻条件**：如果实际来源的 schema 大量使用子集外关键字，需要扩大子集或提供“原样放行”开关（属于新需求）。

### DQ4 调用身份与受理时点

**候选**

- A（最简基线）：执行器调用成功后才分配标识，未执行调用不建立事实。
- B：受理时分配标识并写入初始事实，之后阶段更新；标识由进程随机种子加计数器生成。
- C：标识由调用方提供；或进程提供实例标识加序号。

**来源对照**

- Codex 在准入前预留调用身份并启动可中止任务〔来源事实，codex L216〕；DeepSeek Harness 在准备前建立执行身份〔来源事实，deepseek-harness L130〕；OpenCode 在权限判定前创建执行对象〔来源事实，opencode L148〕→ 支持 B。
- 旧设计用实例标识加序号，并登记“同一存储只供一个存活实例”〔项目约束：上一轮审查〕；F11 要求恢复方不需要实例标识〔需求〕→ 淘汰 C 中的实例标识。
- 调用方提供标识（C 的另一半）把唯一性义务转给调用方，嵌套调用和多调用方难以保证〔本质推导〕。

**评价**

- A 不满足 F05-S2/S3（未执行调用同样有标识与最终状态）〔需求〕。淘汰。
- C 违反 DR3（恢复不需要实例标识；标识不冲突）。淘汰。
- B 满足 F02、F05、F11-S4。随机种子取 `std::collections::hash_map::RandomState` 的进程随机性，不引入随机数依赖〔本质推导〕；与存储中已有标识的冲突概率可忽略；恢复时把已读到的标识登记为已用，新标识避让，作为防御性措施〔本质推导〕。

**选择**：B。

**后果与风险**：事实存储写入失败时标识仍存在但事实可能缺失（见未解决限制）。风险：随机碰撞概率极低，不作为安全边界。

**推翻条件**：如果需要标识可读、可按时间排序的运维需求，可改为前缀时间戳，行为不变。

### DQ5 准入、审批、策略版本与重新准入

**候选**

- A（最简基线）：执行前一次性调用裁决方，审批在一个阻塞调用里完成；没有策略版本，没有重新准入。
- B：准入循环：校验 → 裁决 `decide` → 需要审批时进入 `AwaitingApproval` 并调用 `approve` → 放行后等待互斥组 → 占有互斥组后比较 `policy_version`，变化则用新策略重新裁决；参数改写最多生效一次，同值改写忽略，不同值的第二次改写以 `RevisionLimit` 拒绝。
- C：与 B 相同，但策略版本只在审批返回时比较一次。
- D：只保留“准入结果”回调，把审批与策略变化完全交给调用发起方。

**来源对照**

- Codex：PreToolUse 可在 handler 前阻止；审批后沙箱拒绝可触发新的审批和第二次尝试〔来源事实，codex L150、L154〕→ 支持“条件变化后重新准入”。
- DeepSeek Harness：prepare 内的 pre-execute 与审批；不提供替换参数的决定；缺审批通道失败关闭〔来源事实，deepseek-harness L146、L181、L231〕→ 支持 B 的循环，同时说明“不改参”是不同取舍。
- Claude Code：PreToolUse 可完整替换输入，后续权限检查使用修改后的值；`canUseTool` 的 allow 可修改输入〔来源事实，claude-code L262、L263、L279〕→ 支持改写后重新准入。
- OpenCode：`execute.before` 可修改或拒绝调用，在 decode 之前运行〔来源事实，opencode L146、L205〕→ 改写后可重新校验。
- Pi Agent：before 改参后不重新校验〔来源事实，pi-agent L132、L231〕→ 反例，不采用。
- 来源没有“审批决定附策略版本并在等待互斥后复核”的直接做法；Codex 的重新审批是最接近的机制〔本质推导〕。

**评价**

- A 不满足 F04-S3/S5（审批后策略变化必须重新准入）与 F13-S3/S4（改写后重新准入、同值不循环）〔需求〕。淘汰。
- C 正是上一轮审查的阻断项 1：审批后等待互斥的窗口里策略变化不被发现〔项目约束：审查记录〕。淘汰。
- D 把审批与策略版本推给调用发起方，调用发起方需要知道等待互斥与执行的内部时点，与 DR18“调用方不实现能力”冲突，且无法在嵌套调用中复用〔本质推导〕。淘汰。
- B 覆盖全部场景；实现上，裁决方、改写参数、校验与重新准入都在一个循环内。对“直接放行”的调用同样在占有互斥后复核策略版本，这是对 F04 的有意扩展〔需求〕；若新策略要求审批，原放行不再有效，进入审批〔本质推导〕。

**选择**：B。

**后果与风险**：策略版本每次变化都触发重新裁决，变化频繁的策略可能让调用反复等待；不承诺最终准入的时限（受 N02 的调用时限约束）。裁决方在 `decide`、`approve`、`policy_version` 中 panic 时调用以 `Failed` 结算并记诊断，执行入口不调用〔本质推导〕。

**推翻条件**：如果验证发现“直接放行也复核”造成与需求不一致的行为（例如 F04-S5 之外期望旧放行直接执行），把复核限定在审批过的调用。

### DQ6 结果改写与原始结果、终态的分离

**候选**

- A（最简基线）：扩展改写方直接修改结果对象；失败原因不经改写。
- B：执行结果保存为 `RawResult`；改写方返回 `Keep`、完整替换内容 `Replace(ModelContent)`、`Reject` 或 `Fail`；调用方 `Outcome::state()` 反映模型可见版本，事实保留原始结果、执行终态（`Terminal`）与改写记录；改写方 panic 时按原始结果结算并记诊断。
- C：改写方返回局部补丁（只改文本或只改结构化数据）。

**来源对照**

- Codex PostToolUse 可阻止或替换模型可见结果，保留原始输出用于日志，不回滚副作用〔来源事实，codex L150、L266〕→ 支持 B 保留原始结果。
- DeepSeek Harness `projectContent` 与 `PostToolDecision` 可替换结果，失败不能换成成功值〔来源事实，deepseek-harness L212、L235〕→ 支持替换；“失败不能换成成功”与 F12 的拒绝/失败改写不冲突（F12 只允许成功改成拒绝/失败，不允许失败改成功）。
- Pi Agent：替换 content 时可能丢弃旧的 structuredContent〔来源事实，pi-agent L221〕→ 反例，说明 C 的补丁方式容易保留旧字段，B 要求完整内容。
- Claude Code PostToolUse 可替换模型看到的内容，不能撤销副作用〔来源事实，claude-code L200〕→ 支持。

**评价**

- A 违反 F06-S1（失败原因也要改写）与 F12-S6（覆盖结构化数据与部分结果）〔需求〕。淘汰。
- C 让“没有改的字段沿用旧值”成为合法结果，正是 Pi Agent 反例〔来源事实〕；与 F12 前提“扩展干预方给出完整的结果内容”冲突〔需求〕。淘汰。
- B 满足全部场景。拆分 `Terminal`（执行真相）与 `State`（调用方可见状态）：改写为拒绝时 `Terminal::Succeeded`、`State::Rejected(RewriterRejected)`，观察方区分得开〔需求〕。

**选择**：B。

**后果与风险**：事实存储仍保存完整原始结果，可能包含敏感内容；需求不规定原始结果保留多久，设计只要求存储保留，清理策略留待后续〔本质推导〕。

**推翻条件**：如果后续需求要求可配置的原始结果保留策略，`FactStore` 端口可承载。

### DQ7 并发、批次与互斥

**候选**

- A（最简基线）：所有调用串行执行；批次就是一个接一个调用。
- B：每个调用在工作线程上运行自己的管线；批次按提交顺序收集结果；声明可带互斥组，同一组同时只允许一个调用持有；嵌套调用与祖先持有的组冲突时立即以 `Rejected` 结算。
- C：固定大小线程池加全局调度队列与并发上限。
- D：批次内互斥时整批串行（Pi Agent 的 sequential 语义）。

**来源对照**

- Codex：`parallel.rs` 读写锁与互斥；并行能力由工具级声明与运行时准入共同决定〔来源事实，codex L144、L166〕→ 支持 B 的声明互斥组。
- DeepSeek Harness：批次顺序与并行上限、互斥屏障〔来源事实，deepseek-harness L179、L210〕→ 支持批次保序；并发上限属于来源参数，需求边界“不承诺并发上限”（F08 边界）→ 不采用 C 的全局上限。
- OpenCode：结果按调用顺序写回，无上限并发〔来源事实，opencode L168〕→ 支持按提交顺序交付。
- Pi Agent：任一 sequential 使整批顺序执行〔来源事实，pi-agent L223〕→ D 会降低无关调用的并行度，F08-S1 要求三个互不互斥的调用有重叠执行，D 若整批串行则冲突〔需求〕。
- Claude Code 并行文档〔来源事实，claude-code L186 附近〕未给出互斥组的机制。

**评价**

- A 不满足 F08-S1（互不互斥的调用执行重叠）〔需求〕。淘汰。
- C 的全局并发上限不由需求要求，且引入调度器与队列的维护成本〔本质推导〕；淘汰。
- D 与 F08-S1 冲突（若批次含一个互斥工具整批串行，其余调用不重叠）〔需求〕。淘汰。
- B 满足 F08-S1—S4。等待一个结果不阻塞其他调用，因为每个调用独立线程推进〔本质推导〕；批次只是按提交顺序收集 `Outcome`。互斥组只在执行区间内持有，结算前释放。

**选择**：B。

**后果与风险**：每个调用一个线程，长时间大量并发调用的资源消耗未界定；需求不承诺并发上限与资源配额，登记为限制。等待互斥组的多个调用按提交顺序获得互斥组（先提交先获得）；重新准入的调用回到队首。

**推翻条件**：如果验证暴露线程数与实际场景不匹配，可在不改对外契约的情况下换成线程池或异步任务。

### DQ8 取消与超时

**候选**

- A（最简基线）：取消只设置标记，等执行器返回后才结算。
- B：取消在调用锁内立即确定终态：尚未开始执行为 `Aborted`，已开始执行为 `Cancelled`，写入事实、发出事件并唤醒等待者；执行器通过 `ctx.cancelled()` 协作退出，迟到返回值丢弃。调用时限由 `Timer` 从提交起计时，到点时按超时结算为 `Failed`，覆盖等待准入、审批、互斥、执行与改写。
- C：取消立即结算，但超时只覆盖执行阶段，等待审批与等待互斥不计时。

**来源对照**

- Codex：取消令牌，取消转为工具错误；取消不保证外部进程停止〔来源事实，codex L204 附近、L223〕→ 支持 B 的“终态立即确定、外部资源不保证”。
- OpenCode：协作取消最多等 5 秒后强制中断〔来源事实，opencode L156〕→ A 类似，会阻塞调用方，不满足 F09（取消返回即有确定终态）〔需求〕。
- DeepSeek Harness：信号向下传播；核心不内建 deadline，超时在独立包〔来源事实，deepseek-harness L170、L234〕→ 超时是包装层；本设计由装配配置方设置调用时限，核心按 N02 执行（需求要求，来源取舍不同）。
- Pi Agent：signal，核心没有超时器〔来源事实，pi-agent L227〕→ 同 DeepSeek 的反例。
- Claude Code 取消文档〔来源事实，claude-code L204、L213〕→ 支持取消信号与“结果不确定”区分。

**评价**

- A 不满足 F09-S1（执行器永不返回时取消返回即有终态）〔需求〕。淘汰。
- C 不满足 N02-S2/S3/S4（等待审批、准入、互斥期间超时）〔需求〕。淘汰。
- B 满足 F09-S1—S7 与 N02-S1—S5。超时与取消共用结算函数，计时器由 `Timer` 端口提供以便测试〔本质推导〕。

**选择**：B。取消前已开始执行的调用终态为 `Cancelled`（即使执行器永不返回），未开始的为 `Aborted`；恢复补写未开始为 `Aborted`、已开始为 `Unknown`。

**后果与风险**：取消后执行器线程可能继续运行到返回（协作取消），其返回值被丢弃；外部进程或远程资源是否停止不保证（F09 前提）。超时不计较执行器抢占。

**推翻条件**：如果验证要求“取消后不得再占用后台线程”，需要执行器实现配合，属于新需求。

### DQ9 事件、订阅与事实

**候选**

- A（最简基线）：Tools 只发进程内回调事件，不保存事实。
- B：`EventSink` 端口与 `tools.subscribe(闭包)` 两种订阅，每条事件带标识；每个观察者的回调在 `catch_unwind` 中执行，panic 后从订阅列表移除；事实通过 `FactStore` 端口保存，`fact()` 区分 `Ok(None)` 与 `Err(ReadError)`；`raw_result()` 返回原始结果。
- C：Tools 自己实现内置内存存储并提供持久化到文件。

**来源对照**

- OpenCode：持久化工具事件与临时事件并存〔来源事实，opencode L91、L158〕→ 支持 B 的事件与事实分开。
- DeepSeek Harness：观察前冻结、观察者异常只记日志〔来源事实，deepseek-harness L214〕→ 支持 B 的观察者隔离。
- Pi Agent：事件消费者与 transcript 分开〔来源事实，pi-agent L215、L221〕→ 支持。
- Claude Code：流式观察者与 telemetry；会话 JSONL〔来源事实，claude-code L283、L305〕→ 支持。
- 来源没有“读取区分无记录与读取失败”的明确做法；F10-S2/S5 由需求规定〔需求〕。

**评价**

- A 无法满足 F10-S2/S5（按标识读事实、区分读取失败）与 F11（恢复读存储）〔需求〕。淘汰。
- C 让 Tools 拥有具体存储，违反 C01 的依赖边界思路（存储实现可能依赖具体数据库）并降低可替换性〔本质推导；项目约束〕。淘汰。
- B 满足；`FactStore` 的使用方是观察与记录方和恢复方，使用 T10/T11 的读取路径验证〔本质推导〕。

**选择**：B。事件只在内存中分发；事实由 `FactStore` 保存，每次事实变化（建立、阶段、终态）写入存储。观察方在 `tools.fact()` 读到的是最近一次写入的事实。

**后果与风险**：事实存储写入失败时不阻断调用（记诊断），此时 `fact()` 可能读到旧阶段或缺失，F05 的可观察性依赖存储正常；登记为限制。订阅不支持按调用筛选，观察方自己过滤。

**推翻条件**：如果存储写入失败必须阻断调用，需要新增需求；本节不自行扩大。

### DQ10 未知结果与恢复

**候选**

- A（最简基线）：执行器返回 `Err` 一律为失败；进程重启后不处理遗留调用。
- B：执行器返回 `ToolFailure::unknown(reason)` 或开始执行后 panic 为 `Unknown`；返回 `ToolFailure::failed(reason)` 为 `Failed`。事实记录执行开始时间；`recover()` 读取存储中无终态的调用：有执行开始时间的补写 `Unknown`，没有的补写 `Aborted`；已结算调用不改写。恢复不调用执行入口。
- C：恢复时接管未完成的执行（Durable 接管）。

**来源对照**

- OpenCode：普通恢复把遗留调用补写为 aborted，Durable 调用由新进程接管〔来源事实，opencode L160、L162〕→ B 采用普通恢复；C 超出 F11 边界“不承诺接管长时间任务”〔需求〕。
- DeepSeek Harness：Session repair 区分未开始与结果未知〔来源事实，deepseek-harness L116、L236〕→ 支持 B 的分类。
- Codex：`executed_tool_calls` 是可能有缺失的观察元数据〔来源事实，codex L158〕→ 说明恢复只能依赖存储事实，不能依赖外部记录。
- Claude Code：断线时返回结果不确定错误；只允许对只读或幂等调用自动重放一次〔来源事实，claude-code L213、L295〕→ 反例：自动重放不由 Tools 做（F07 明确不自动重新提交）。

**评价**

- A 违反 F07-S1（执行后失败须为未知）与 F11（恢复补写）〔需求〕。淘汰。
- C 与 F11 边界冲突且成本高〔需求；本质推导〕。淘汰。
- B 满足 F07、F11。开始执行的判断依据事实中的执行开始时间，在调用执行入口之前写入（见流程）〔本质推导〕。

**选择**：B。

**后果与风险**：进程在执行开始记录写入之后、调用执行入口之前中断时，恢复补写为 `Unknown`，是保守分类〔本质推导〕。

**推翻条件**：如果事实存储提供原子写事务，可把“开始执行标记”与执行入口调用之间的窗口缩小。

### DQ11 来源接入与提供方端口

**候选**

- A（最简基线）：只支持内置 `LocalTools`，没有来源端口。
- B：`ToolSource` 端口加内置 `LocalTools` 实现；裁决方、扩展干预方、事件、事实存储、计时器各为端口并提供默认实现（裁决默认放行、改写默认保持、计时使用系统时钟）。
- C：来源用枚举（本地、MCP、扩展）区分，处理器用固定顺序的处理器链。

**来源对照**

- Codex：`ToolRouter` 组合声明与处理器，动态工具与外部工具进入同一个路由〔来源事实，codex L120、L156〕→ 支持 B 的 `ToolSource`。
- DeepSeek Harness：根注册表选择来源，包装链是扩展点〔来源事实，deepseek-harness L134、L232〕→ C 的处理器链见 DQ1 的反例。
- Pi Agent：`registerTool` 与扩展〔来源事实，pi-agent L150、L209〕→ 支持 B。
- Claude Code：多种工具来源与多种 hook 主体〔来源事实，claude-code L165、L243〕→ 支持 B。
- 枚举（C）每增加一种来源要改 Tools 核心，违反 N01 的“工具提供方按同一套约定接入”〔需求〕。

**评价**

- A 不满足 N01（新增来源不改调用方代码、同一套提供方约定）〔需求〕。淘汰。
- C 让扩展来源需要改核心，且处理器链违反 DR7〔需求；本质推导〕。淘汰。
- B 满足；默认实现让只做本地工具的装配配置方不必提供裁决方与改写方〔本质推导〕。

**选择**：B。`LocalTools` 是模块提供的 `ToolSource` 有意义实现；裁决与改写各提供一个默认实现类型（`AllowAll`、`KeepOriginal`）。

**后果与风险**：端口 trait 是公开的扩展面，变更会破坏第三方来源；设计只承诺本契约，不承诺跨版本兼容。

**推翻条件**：如果 N01 的验证只覆盖单一来源，需要重新检查端口是否存在无使用方的部分（按 R8）。

### DQ12 嵌套调用

**候选**

- A（最简基线）：不支持嵌套，工具执行器不能发起调用。
- B：`ExecutionContext` 提供 `call(name, args) -> Outcome`（阻塞到子调用结算）与 `start_call(name, args) -> CallHandle`（可取消、可取结果）；子调用复用父调用所在的工具组，经过与顶层调用相同的校验、准入、互斥与时限；独立标识与事实；父调用结算时取消其未结算的子调用。
- C：嵌套调用绕过校验与准入，直接调用执行器。

**来源对照**

- Pi Agent：`runToolCall` 走与模型调用相同的参数准备、schema 校验、before、execute、after 管线〔来源事实，pi-agent L122、L211、L292〕→ 支持 B。
- OpenCode：嵌套路径不适用顶层 Durable 接管〔来源事实，opencode L162〕→ 与恢复无关，B 的恢复补写不依赖父调用。
- 来源中只有 Pi Agent 有“复用同一管线”的证据；C 无来源支持且绕过 F03、F04〔本质推导〕。

**评价**

- A 不满足 F02-S3、N03-S2/S4〔需求〕。淘汰。
- C 违反 F03、F04（校验、准入对所有调用有效）〔需求〕。淘汰。
- B 满足。单线程执行器里 `ctx.call` 同步等待，其他调用由各自线程推进，不会互相卡住；子调用请求祖先持有的互斥组立即以冲突结算（F08-S4）〔本质推导〕。

**选择**：B。

**后果与风险**：同步执行器调用 `ctx.call` 期间占用一个线程；子调用时限独立从提交起算，父调用结算时取消子调用。风险：工具执行器在父调用结算后继续使用 `ExecutionContext` 发起的子调用按 `Aborted` 结算（见流程）。

**推翻条件**：如果引入异步运行时，可新增异步入口，不改既有语义。

### DQ13 输出限界与截断

**候选**

- A（最简基线）：不限制输出，交给模型侧处理。
- B：`output_limit` 是字节上限，对成功结果模型可见内容的每个部分分别应用：文本截断到字节上限的字符边界，结构化数据按紧凑 JSON 序列化超出时替换为截断后的 JSON 字符串值，部分结果逐条截断；被截断时 `truncated` 为 true；原始结果不变。截断在改写之后应用；失败、拒绝、取消、中止、未知的说明文本与改写后的失败原因不受截断。
- C：结构化数据整块丢弃并只留截断标记。

**来源对照**

- OpenCode：输出截断并保留全文〔来源事实，opencode L244〕→ 支持 B 的“原始结果完整”。
- Claude Code：大结果写文件并替换为路径〔来源事实，claude-code L299〕→ 不同做法，需求要求模型可见部分受限并带标记，不要求写文件。
- DeepSeek Harness：Session 持久事件只保存模型内容、错误和 meta〔来源事实，deepseek-harness L82、L182、L221〕→ 说明会话侧与模型可见结果可能不同，本设计把原始结果放在事实一侧。
- 来源没有对结构化数据部分逐项截断的机制；C 丢弃整块会丢失可用信息〔本质推导〕。

**评价**

- A 不满足 N02-S6/S7〔需求〕。淘汰。
- C 满足“受限并带标记”，但丢弃了上限内的有效数据〔本质推导〕；B 保留前缀更有用，代价是截断后的结构化数据不再是原对象形状，调用方由 `truncated` 得知〔本质推导〕。
- B 满足全部场景。

**选择**：B。

**后果与风险**：截断后的结构化数据是字符串值，调用方需要检查 `truncated`；`output_limit` 必须是正数，否则 `build()` 返回错误。

**推翻条件**：如果模型侧要求结构化数据永远保持对象形状，需要改为只截断文本字段并把结构化数据作为文本序列化的一部分。

### DQ14 调用方义务与结构保证

**候选**

- A（最简基线）：把“同一份声明交给模型、把结果交回模型、按顺序处理批次、不重复提交未知结果”等全部写成调用方义务。
- B：结构能保证的由结构保证：工具组不可变、批次结果按提交顺序返回、未知结果没有自动重试入口、调用只能从 `ToolOffer` 发出、取消返回即有终态。留下的义务逐条列出：调用发起方把 `offer.declarations()` 交给模型并从同一 `offer` 提交；裁决方如实报告策略版本；扩展干预方给出完整内容；工具提供方如实声明副作用与可重试；观察与记录方处理事件不能占用过长时间（回调同步执行）。

**来源对照**

- 来源普遍把“声明交给模型”和“结果回填模型”留给 Loop 或 Session〔来源事实，codex L124、L199；deepseek-harness L134；claude-code L169〕→ 这条义务无法由 Tools 保证（F01 前提）。
- Pi Agent 的 `runToolCall` 返回 outcome 给程序化调用方〔来源事实，pi-agent L292〕→ 调用方对未知结果的决定属于调用方。

**评价**

- A 把可由类型表达的事写成文字义务，容易写错〔本质推导〕。淘汰。
- B 只留下边界外不可观察的义务；每条说明违反时调用方看到什么（见契约走查）〔本质推导〕。

**选择**：B。

**后果与风险**：低。

**推翻条件**：无应用内可推翻条件；若验证发现结构仍留下可由类型消除的义务，或某条义务违反时调用方看不到可检查的结果，重新评估。

## 领域模型与对外契约

### 概念与关系

- **工具组（`ToolOffer`）**：装配配置方配置下的可见工具集合在取得时的声明快照。一个工具组可以提交多次调用；组内的每个工具名对应一份声明。
- **工具声明（`Declaration`）**：名称、描述、输入 schema、是否可能产生副作用、是否可安全重试、可选互斥组。
- **工具调用（`CallHandle` / `CallBatch`）**：从工具组提交的一次或一批调用；受理即获得 `CallId`，产生 `CallFact`。
- **执行上下文（`ExecutionContext`）**：工具执行器在本次调用内上报进度、部分结果、诊断，读取消标记，发起嵌套调用。
- **原始结果（`RawResult`）**：工具提供方交回的内容、结构化数据、部分结果或失败原因，也是扩展干预方改写前看到的内容。
- **调用结果（`Outcome`）**：调用发起方拿到的终态（`State`）与模型可见结果（`ModelVisible`）。
- **调用事实（`CallFact`）**：观察与记录方按标识读到的事实：声明、原始参数、最终参数、阶段、执行终态、调用方可见状态、原始结果、改写记录、决定与审批记录、诊断、执行起止时间。
- **调用事件（`CallEvent`）**：订阅者收到的建立、阶段变化、进度、部分结果、结算、诊断通知。
- **提供方端口**：`ToolSource`、`Adjudicator`、`ResultRewriter`、`EventSink`、`FactStore`、`Timer`。

### 对外操作（调用方侧）

| 角色 | 操作 | 签名 |
| --- | --- | --- |
| 装配配置方 | 组装 | `Tools::builder() -> ToolsBuilder`，`ToolsBuilder::{source, adjudicator, result_rewriter, events, facts, timer, call_timeout, output_limit, build}` |
| 装配配置方 | 增加来源 | `Tools::add_source(&self, source: impl ToolSource + 'static)` |
| 装配配置方 | 可见性 | `Tools::set_visible(&self, tool: &str, visible: bool)` |
| 调用发起方、装配配置方 | 取得工具组 | `Tools::offer(&self) -> ToolOffer` |
| 调用发起方 | 读声明 | `ToolOffer::declarations(&self) -> Vec<Declaration>`，`ToolOffer::declaration(&self, name: &str) -> Option<Declaration>` |
| 调用发起方 | 提交单个调用 | `ToolOffer::call(&self, name: impl Into<String>, args: Value) -> CallHandle` |
| 调用发起方 | 提交批次 | `ToolOffer::call_many(&self, calls: impl IntoIterator<Item = (String, Value)>) -> CallBatch` |
| 调用发起方 | 取结果 | `CallHandle::outcome(self) -> impl Future<Output = Outcome>`，`CallHandle: IntoFuture<Output = Outcome>`，`CallHandle::wait(self) -> Outcome`，`CallHandle::call_id(&self) -> &CallId` |
| 调用发起方 | 取消 | `CallHandle::cancel(&self)` |
| 调用发起方 | 批次结果 | `CallBatch::outcomes(self) -> impl Future<Output = Vec<Outcome>>`，`CallBatch::wait(self) -> Vec<Outcome>` |
| 观察与记录方 | 订阅 | `Tools::subscribe(&self, handler: impl Fn(&CallEvent) + Send + Sync + 'static) -> Subscription` |
| 观察与记录方 | 读事实 | `Tools::fact(&self, id: &CallId) -> Result<Option<CallFact>, ReadError>` |
| 观察与记录方 | 读原始结果 | `Tools::raw_result(&self, id: &CallId) -> Result<Option<RawResult>, ReadError>` |
| 恢复方 | 恢复 | `Tools::recover(&self) -> RecoveryReport` |

### 公开类型

```rust
// 标识与版本
pub struct CallId(/* 不透明 */);            // Clone, Eq, Hash, Display, Serialize, Deserialize
pub struct PolicyVersion(u64);              // Clone, Copy, Eq, Ord, Display
pub struct Timestamp(u64);                  // Unix 纪元纳秒，Clone, Copy, Eq, Ord

// 配置与构造错误
pub struct ToolsBuilder;
pub struct Tools;
pub struct BuildError;                      // NoSource | NoFacts | ZeroCallTimeout | ZeroOutputLimit
pub struct RegistrationError;               // UnsupportedSchema { tool, keyword, path } | MissingExecutor { tool }

// 声明与工具提供方
pub struct Declaration { /* name, description, input_schema, may_have_side_effects, safe_to_retry, exclusive_group */ }
pub struct LocalTools;                      // Clone; register(&self, Tool) -> Result<(), RegistrationError>
pub struct Tool;                            // Tool::new(name, schema).description(..).may_have_side_effects(..).safe_to_retry(..).exclusive_group(..).execute(..)；may_have_side_effects 与 safe_to_retry 默认 false；未调用 execute 时 register 返回 MissingExecutor
pub type ToolFn = dyn Fn(&Value, &ExecutionContext) -> Result<RawResult, ToolFailure> + Send + Sync;
pub struct ToolFailure;                     // ToolFailure::failed(reason) | unknown(reason)
pub struct ArgumentError { path: String, message: String }

// 调用方入口
pub struct ToolOffer;
pub struct CallHandle;                      // IntoFuture<Output = Outcome>
pub struct OutcomeFuture;                   // impl Future<Output = Outcome>
pub struct CallBatch;
pub struct BatchFuture;                     // impl Future<Output = Vec<Outcome>>
pub struct Outcome { call_id, state, model_visible, partials } // call_id(), state(), model_visible(), partials(), content()
pub enum State {
    Succeeded { content: Content },
    Failed { reason: String },
    Rejected(Rejection),
    Cancelled { reason: String },
    Aborted { reason: String },
    Unknown { reason: String },
}
pub struct Content { /* text, structured, partials, truncated */ }
pub struct Rejection { /* kind, reason, errors */ }
pub enum RejectionKind {
    NotInGroup, DeclarationChanged, Unavailable, InvalidArguments,
    NotAdmitted, RevisionLimit, RewriterRejected,
}
pub struct ModelVisible { /* text, structured, partials, is_error, truncated */ } // text(), structured(), partials(), is_error(), truncated()
pub struct Partial;                         // Partial::text(..), as_str()

// 执行上下文与原始结果
pub struct ExecutionContext;                // Clone; call_id, report_progress, report_partial, report_diagnostic, cancelled, call, start_call
pub struct RawResult;                       // text(..), failed(..), with_structured(..), with_partials(..), model_content()
pub struct ModelContent;                    // new(..), set_text, with_structured, with_partials

// 裁决方与扩展干预方
pub struct CallView;                        // call_id, tool_name, args
pub struct Decision;                        // allow(), require_approval(), reject(reason), with_args(value)
pub enum Verdict { Allow, RequireApproval, Reject { reason: String } }
pub struct ApprovalRequest;                 // call: CallView
pub struct Approval;                        // approve(), deny(reason), with_args(value)
pub enum ApprovalVerdict { Approve, Deny { reason: String } }
pub enum Rewrite { Keep, Replace(ModelContent), Reject { reason: String }, Fail { reason: String } }

// 观察与事实
pub struct CallEvent { call_id, kind, at }
pub enum EventKind { Created, PhaseChanged(Phase), Progress(String), Partial(Partial), Settled(Terminal), Diagnostic(Diagnostic) }
pub enum Phase {
    Accepted, AwaitingAdmission, AwaitingApproval, Approved,
    AwaitingExclusive, Executing, AwaitingRewrite, Settled(Terminal),
}
pub enum Terminal { Succeeded, Failed, Rejected, Cancelled, Aborted, Unknown }
pub struct Diagnostic { message: String }
pub struct CallFact;                        // call_id, tool_name, declaration, original_args, final_args, phase, phases, terminal, state, original_result, rewrite, admission, approval, diagnostics, execution
pub struct PhaseEntry { phase: Phase, at: Timestamp }
pub struct AdmissionRecord { decision: Verdict, policy_version: PolicyVersion }
pub struct ApprovalRecord { decision: ApprovalVerdict, policy_version: PolicyVersion }
pub struct ExecutionWindow { started_at: Timestamp, ended_at: Timestamp }
pub enum RewriteRecord { Kept, Replaced, Rejected { reason: String }, Failed { reason: String }, RewriterFailed }
pub struct Subscription;                    // Drop 时退订
pub struct ReadError;                       // Display, Error
pub struct StoreError;                      // Display, Error
pub struct RecoveryReport;                  // terminalized() -> &[Terminalized], diagnostics() -> &[Diagnostic]
pub struct Terminalized { call_id: CallId, terminal: Terminal }

// 提供方端口
pub trait ToolExecutor: Send + Sync { fn execute(&self, args: &Value, ctx: &ExecutionContext) -> Result<RawResult, ToolFailure>; }
pub trait ToolSource: Send + Sync {
    fn declarations(&self) -> Vec<Declaration>;
    fn lookup(&self, name: &str) -> ToolLookup;
}
pub enum ToolLookup { Found { declaration: Declaration, executor: Arc<dyn ToolExecutor> }, Unavailable { reason: String }, NotFound }
pub trait Adjudicator: Send + Sync {
    fn policy_version(&self) -> PolicyVersion;
    fn decide(&self, call: &CallView) -> Decision;
    fn approve(&self, request: &ApprovalRequest) -> Approval;
}
pub trait ResultRewriter: Send + Sync { fn rewrite(&self, call: &CallView, original: &RawResult) -> Rewrite; }
pub trait EventSink: Send + Sync { fn handle(&self, event: &CallEvent); }
pub trait FactStore: Send + Sync {
    fn put(&self, fact: &CallFact) -> Result<(), StoreError>;
    fn get(&self, id: &CallId) -> Result<Option<CallFact>, StoreError>;
    fn list(&self) -> Result<Vec<CallFact>, StoreError>;
}
pub trait Timer: Send + Sync { fn after(&self, delay: Duration, fire: Box<dyn FnOnce() + Send + Sync>); }
```

默认实现：`AllowAll`（实现 `Adjudicator`，固定 `PolicyVersion(0)`，全部放行）、`SystemTimer`（实现 `Timer`，用线程睡眠到点调用 `fire`）、`KeepOriginal`（实现 `ResultRewriter`，返回 `Keep`）、`LocalTools`（实现 `ToolSource`）。

能力：`CallId` 实现 `Clone`、`Eq`、`Hash`、`Display`、`Serialize`、`Deserialize`；`PolicyVersion`、`Timestamp` 实现 `Clone`、`Copy`、比较、`Display`；`Declaration`、`Outcome`、`ModelVisible`、`State`、`Content`、`Rejection`、`ArgumentError`、`CallFact`、`PhaseEntry`、`AdmissionRecord`、`ApprovalRecord`、`ExecutionWindow`、`RewriteRecord`、`RawResult`、`Partial`、`Diagnostic`、`Terminal`、`Phase`、`Verdict`、`ApprovalVerdict`、`RejectionKind` 实现 `Clone` 与相等比较；`ExecutionContext` 实现 `Clone`，可在父调用结算后继续发起子调用（按 `Aborted` 结算）；事实及其组成类型另实现 `Serialize`、`Deserialize`。

### 状态与终态

`Phase` 是阶段，`Terminal` 是终态，`State` 是调用方可见的结果状态。三者的关系：

| 阶段 `Phase` | 进入条件 | 可进入的下一阶段或终态 |
| --- | --- | --- |
| `Accepted` | 调用受理，写入初始事实 | `AwaitingAdmission`、`Settled(Rejected)`（名称、声明、来源不可用、参数非法） |
| `AwaitingAdmission` | 参数校验通过，开始裁决 | `AwaitingApproval`、`Approved`、`Settled(Rejected)`、`Settled(Failed)`（裁决方失败或超时）、`Settled(Aborted)`（取消） |
| `AwaitingApproval` | 裁决要求审批 | `AwaitingAdmission`（改写参数后重新裁决）、`Approved`、`Settled(Rejected)`、`Settled(Failed)`（裁决方失败或超时）、`Settled(Aborted)`（取消） |
| `Approved` | 决定或审批通过且无待处理改写，记录最近一次决定的策略版本 | `AwaitingExclusive`（工具声明互斥组时）或 `Executing`；`Settled(Rejected)`（执行前复核：声明变化、来源不可用）；等待期间可 `Settled(Aborted)`、`Settled(Failed)`（超时） |
| `AwaitingExclusive` | 等待互斥组 | `AwaitingAdmission`（策略版本变化重新准入）、`Executing`、`Settled(Rejected)`（互斥冲突、重新准入拒绝、执行前复核的声明变化或来源不可用）、`Settled(Failed)`（超时）、`Settled(Aborted)`（取消） |
| `Executing` | 占有互斥组并调用执行入口前写入执行开始时间 | `AwaitingRewrite`、`Settled(Succeeded)`、`Settled(Failed)`（失败或超时）、`Settled(Unknown)`、`Settled(Cancelled)`（取消） |
| `AwaitingRewrite` | 执行结束，等待扩展干预方 | `Settled(Succeeded)`、`Settled(Failed)`（失败或超时）、`Settled(Cancelled)`（取消） |
| `Settled(T)` | 结算写入 | 不再变化 |

终态与调用方可见状态：

| 终态 `Terminal` | 调用方 `State` | 说明 |
| --- | --- | --- |
| `Succeeded` | `Succeeded { content }`，或改写后 `Rejected(RewriterRejected)` / `Failed { reason }` | 工具已执行并成功；改写记录说明模型可见版本 |
| `Failed` | `Failed { reason }`，或工具确定失败后改写方拒绝时 `Rejected(RewriterRejected)` | 确定失败（含超时、工具返回确定失败、裁决方失败）或改写为失败；成功结果改写为失败时终态仍为 `Succeeded`（见上），工具确定失败后改写为拒绝时终态仍为 `Failed` |
| `Rejected` | `Rejected(rejection)` | 未执行：名称、声明、来源、参数、准入、改写后参数、反复改写 |
| `Cancelled` | `Cancelled { reason }` | 已开始执行后取消 |
| `Aborted` | `Aborted { reason }` | 尚未开始执行时取消，或恢复补写 |
| `Unknown` | `Unknown { reason }` | 开始执行后无法确认，或恢复补写 |

`State::Failed` 包含工具执行失败、超时、裁决方失败；`State::Rejected` 包含所有未执行结果。

### 关键流程

**流程 1：受理**（`ToolOffer::call` 同步完成到 `Accepted`）

1. 分配 `CallId`，建立 `CallFact`（组内声明、原始参数、阶段 `Accepted`），写入事实存储并发出 `Created`。
2. 名称不在工具组（含已隐藏）→ `Rejected(NotInGroup)`。当前来源查不到（被来源删除）→ `Rejected(NotInGroup)`；来源给出与工具组不同的声明 → `Rejected(DeclarationChanged)`；来源不可用 → `Rejected(Unavailable)`。
3. 校验原始参数（DQ3），失败 → `Rejected(InvalidArguments(errors))`。校验与步骤 2 的顺序：先名称与声明，再参数。
4. 进入 `AwaitingAdmission`，启动推进（工作线程）并启动调用时限计时。

**流程 2：推进（准入到执行）**

1. `decide`（在 `catch_unwind` 中调用，panic → `Failed` 并记诊断）。`Reject` → `Rejected(NotAdmitted)`。`Allow` 记录决定与策略版本。`RequireApproval` → `AwaitingApproval`，调用 `approve`（panic → `Failed` 并记诊断）：`Deny` → `Rejected(NotAdmitted)`；`Approve` 记录审批决定与作出决定时的策略版本。
2. 决定或审批带参数改写：与当前参数相同则忽略改写；不同且已用过改写 → `Rejected(RevisionLimit)`；否则校验新参数（失败 → `Rejected(InvalidArguments)`），更新最终参数，回到步骤 1 重新裁决一次。
3. 无待处理改写时进入 `Approved`，记录最近一次决定或审批的策略版本。有互斥组时进入 `AwaitingExclusive`，等待其他调用释放；嵌套调用请求任一祖先持有的组时立即 `Rejected(NotAdmitted, "互斥冲突")`。占有后：比较当前 `policy_version` 与最近一次决定的版本，不同则释放互斥组、回到队首并用当前参数回到步骤 1。
4. 执行前复核：重新查来源与工具组，声明不一致或缺失 → `Rejected(DeclarationChanged)`，来源不可用 → `Rejected(Unavailable)`。
5. 写入 `Executing` 与执行开始时间，调用执行入口。

**流程 3：执行与结算**

1. 执行器运行；`ctx.report_progress` 发出进度事件；`ctx.report_partial` 发出部分结果事件并记入调用，结算时并入原始结果与调用方部分结果；`ctx.report_diagnostic` 加入事实并发出诊断事件。执行器 panic → `Unknown`；返回 `Err(ToolFailure::failed)` → `Failed`；`Err(ToolFailure::unknown)` → `Unknown`；`Ok(RawResult)` 得到原始结果。
2. 执行结束后记录执行结束时间。进入 `AwaitingRewrite`，调用 `rewrite`（默认 `KeepOriginal`）：`Keep` → 模型内容取原始结果；`Replace(content)` → 替换；`Reject { reason }` → 调用方状态 `Rejected(RewriterRejected)`、终态保持原终态（成功为 `Succeeded`，工具确定失败为 `Failed`）；`Fail { reason }` → 调用方状态 `Failed`、终态保持原终态。改写方 panic → 按原始结果，诊断加入事实。
3. 输出限界（DQ13）作用于成功结果的模型可见内容（文本、结构化数据、部分结果）；失败、拒绝、取消、中止、未知的说明文本与改写后的失败原因不受截断。
4. 结算：写入终态、调用方状态、原始结果、改写记录、执行窗口与结束时间，发出 `Settled`，释放互斥组，唤醒等待者，取消该调用的未结算子调用。结算只发生一次；取消、超时与正常结算竞争时谁先写入谁决定终态。

**流程 4：取消与超时**

- `cancel()` 在锁内检查：已结算则不变；未结算则：尚未开始执行（`Accepted` 到 `AwaitingExclusive`）→ `Aborted`，已开始执行（`Executing`、`AwaitingRewrite`）→ `Cancelled`；写入事实、发出事件、唤醒等待者。`cancel()` 返回时终态已写入。
- 计时器到点：已结算则无效果；`Executing` 之前（含等待准入、审批、互斥）→ `Failed("调用超时")`，之后执行器不会再被调用；`Executing` 或 `AwaitingRewrite` → `Failed("调用超时")`，迟到的执行或改写结果丢弃。
- `cancel()` 与超时都取消该调用的未结算子调用。

**流程 5：批次**

1. `call_many` 按提交顺序对每个调用执行流程 1（受理），返回 `CallBatch`。
2. `outcomes()` 按提交顺序等待每个调用并收集 `Outcome`；各调用独立推进。
3. 空批次返回空列表。

**流程 6：恢复**

1. `recover()` 读取 `FactStore::list()`；读取失败时报告为空并记入恢复报告的诊断（见 `RecoveryReport::diagnostics`）。
2. 对每个无终态的调用：`ExecutionWindow` 已记录开始时间 → 补写 `Unknown`；否则 → `Aborted`；写入事实并发出 `Settled`。已结算调用不动。
3. 返回补写的条目。不调用任何执行入口。

**流程 7：嵌套调用**

1. `ctx.call(name, args)` 等价于 `ctx.start_call(name, args).wait()`。
2. 子调用使用父调用所在工具组，按同一流程 1—4 运行；时限从子调用提交起独立计时。子调用在内部关联父调用，用于祖先互斥冲突判断与取消，不写入公开的 `CallFact`。子调用请求的互斥组已被父调用或其任一祖先持有 → `Rejected(NotAdmitted, "互斥冲突")`。
3. 父调用结算时取消仍处于未结算的子调用。
4. 父调用结算后再经其 `ExecutionContext` 发起的子调用按 `Aborted` 结算，不调用执行入口。

### 不变量

- I1 每个受理的调用在任何结果出现前已有唯一 `CallId` 与初始事实；未执行的调用同样有终态事实。
- I2 终态只写入一次，之后事实中的阶段、终态、原始结果与改写记录不变；恢复只补写无终态的调用。
- I3 参数不符合声明（含改写后）、未获准入、审批被拒、声明变化或来源不可用的调用，不调用执行入口。
- I4 执行前满足：声明与工具组一致、参数已校验、最近一次策略版本下已获准入（必要时审批）、已占有互斥组（如有）、策略版本变化已重新准入。
- I5 同互斥组的执行区间不重叠；嵌套调用不与祖先持有的互斥组等待。
- I6 模型可见结果只由原始结果（或改写返回的内容）、改写决定与输出限界决定，与订阅者、进度、诊断无关。
- I7 事实中的原始结果、原始参数、诊断不受改写与截断影响。
- I8 观察者回调失败只影响该观察者。
- I9 取消或超时返回时终态已确定；之后执行器或改写方的返回不改变终态。
- I10 `Unknown` 的调用与恢复补写的调用不重新交给执行入口。
- I11 调用时限从受理起算，覆盖等待准入、审批、互斥、执行与改写。
- I12 裁决方、执行器、改写方与观察者的 panic 被隔离：裁决方 panic 结算为 `Failed` 并记诊断，执行器 panic 结算为 `Unknown`，改写方 panic 按原始结果结算并记诊断，观察者 panic 后被移除且不影响其他观察者，均不向调用 API 泄漏 panic。来源、存储与计时器端口不在此列，其 panic 不属于本契约保证。

### 模块边界

- `agent-tools` 只依赖 `agent-core`（本设计暂不直接使用其类型）与 `serde`、`serde_json`；不依赖 Loop、Runtime、Provider、异步运行时（C01、DR15）。
- 契约验证 crate `contract-verification/AGENT-003-tools` 是工作区成员 `agent003-tools-contract`，依赖 `serde`、`serde_json`。
- 内部划分（实现阶段参考）：`contract` 公开类型、`pipeline` 执行与结算、`schema` 子集校验、`store` 事实端口与内存实现、`codec` 序列化；本设计不规定文件布局。
- 公开类型不实现对外协议序列化（C02）；只有 `CallId`、`CallFact` 及其组成类型为 `FactStore` 持久化实现 `Serialize`、`Deserialize`。

### 配置

| 配置项 | 依据 | 默认 |
| --- | --- | --- |
| `call_timeout` | N02 用例与 N02 触发条件（装配配置方设置） | 无默认，未设置表示不限时（与 N02 触发条件一致：设置了上限时适用） |
| `output_limit` | N02 | 无默认，未设置表示不截断 |
| 来源、裁决方、改写方、事件、事实存储、计时器 | F01、F04、F12、F10、F11、N02 | 来源与事实存储必须提供；裁决方默认 `AllowAll`，改写方默认 `KeepOriginal`，计时器默认 `SystemTimer`，事件默认为空 |

## 契约走查

### 对外操作

| 操作 | 角色想做的事 | 名称评价 |
| --- | --- | --- |
| `Tools::builder()` | 装配配置方组装工具能力 | 名词加构造动词，表达组装 |
| `ToolsBuilder::source / adjudicator / result_rewriter / events / facts / timer / call_timeout / output_limit / build` | 装配配置方接入来源与处理器、设置上限 | 每个方法一个配置项；`call_timeout` 说“调用时限”，不说内部计时器；`build` 给出配置错误 |
| `Tools::add_source` | 装配配置方新增来源 | 表达“加入来源”；新来源优先写在文档 |
| `Tools::set_visible` | 装配配置方改变工具是否进入工具组 | 表达可见性 |
| `Tools::offer` | 调用发起方、装配配置方取得工具组 | 表达“取得一轮可用的工具” |
| `ToolOffer::declarations / declaration` | 调用发起方读声明 | 直接读数据 |
| `ToolOffer::call / call_many` | 调用发起方提交调用或批次 | 表达提交调用；不返回 `Result`，错误是结果（DR19） |
| `CallHandle::outcome / wait / cancel / call_id` | 调用发起方取结果、取消、读标识 | `outcome` 等待结果；`wait` 是同步入口；`cancel` 表达请求取消 |
| `CallBatch::outcomes / wait` | 调用发起方按提交顺序取批次结果 | 表达取结果 |
| `Tools::subscribe` | 观察与记录方订阅事件 | 表达订阅；返回 `Subscription` 在 Drop 时退订 |
| `Tools::fact / raw_result` | 观察与记录方读取事实与原始结果 | 读数据；`Result<Option<_>, ReadError>` 区分读取失败与没有记录 |
| `Tools::recover` | 恢复方补写遗留调用终态 | 表达恢复动作 |
| `LocalTools::new / register` | 工具提供方建立来源并注册工具 | `new` 建立空来源；`register` 表达注册；schema 不支持或缺少执行入口时返回错误 |
| `PolicyVersion::new / get` | 裁决方构造与报告策略版本 | 直接构造与读取数值 |
| `Tool::new(...).execute(...)` | 工具提供方定义工具声明与执行入口 | 链式描述声明与执行 |
| `ExecutionContext::{report_progress, report_partial, report_diagnostic, cancelled, call, start_call, call_id}` | 嵌套调用发起方在调用内上报、读取消、发起子调用 | 表达能力；`cancelled` 读取消标记 |
| 端口 trait 方法 | 裁决方、扩展干预方、观察方、存储、计时器实现 | 各一个职责 |

### 返回值、错误与枚举变体

| 元素 | 产生路径 | 调用方处置 |
| --- | --- | --- |
| `BuildError::NoSource / NoFacts` | `build()` 时未配置 | 修正装配配置 |
| `BuildError::ZeroCallTimeout / ZeroOutputLimit` | 设置的上限为零 | 修正装配配置 |
| `RegistrationError::UnsupportedSchema { tool, keyword, path }` | `LocalTools::register` 时 schema 含子集外关键字 | 工具提供方修改声明；该工具不在来源声明中 |
| `RegistrationError::MissingExecutor { tool }` | `LocalTools::register` 时 `Tool` 未设置执行入口 | 工具提供方补上 `.execute(..)` 后重新注册 |
| `Outcome` | 调用结算时由 `Tools` 构造；`CallHandle::outcome`/`wait`、`CallBatch::outcomes`/`wait` 返回 | 读 `call_id()`、`state()`、`model_visible()`、`partials()`、`content()`；模型经调用发起方得到 `model_visible()` |
| `Content`、`Partial` | 成功结果由 `Tools` 截断后构造；`Partial::text` 由工具提供方或扩展干预方构造 | 调用发起方经 `State::Succeeded` 读 `text()`、`structured()`、`partials()`、`truncated()`；`Partial::as_str()` |
| `RawResult`、`ModelContent` | `RawResult` 由工具提供方或 `RawResult::failed` 构造；`ModelContent` 由 `RawResult::model_content()` 或扩展干预方构造 | 扩展干预方读 `RawResult`；观察方经 `CallFact::original_result()` 读；`ModelContent` 经 `Rewrite::Replace` 交回 `Tools` |
| `ModelVisible` | `Outcome::model_visible()`，由调用方状态决定 | 调用发起方交回模型；读 `text()`、`structured()`、`partials()`、`is_error()`、`truncated()` |
| `State::Succeeded { content }` | 执行成功且改写保持或替换 | 读内容、结构化数据、部分结果；检查 `content.truncated()` |
| `State::Failed { reason }` | 工具返回确定失败；超时；裁决方失败或 panic；改写为失败 | 按失败原因处理；重试由调用方决定 |
| `State::Rejected(Rejection)` | 名称不在组（`NotInGroup`）、声明变化（`DeclarationChanged`）、来源不可用（`Unavailable`）、参数非法（`InvalidArguments`，含 `errors` 路径）、准入拒绝（`NotAdmitted`）、反复改写（`RevisionLimit`）、改写为拒绝（`RewriterRejected`） | 读 `kind` 与 `reason`；`InvalidArguments` 读 `errors`；可作为未执行回送模型 |
| `State::Cancelled { reason }` | 执行开始后取消 | 终态确定；外部副作用不保证停止 |
| `State::Aborted { reason }` | 尚未执行时取消 | 未执行，可安全重新提交 |
| `State::Unknown { reason }` | 执行开始后执行器 panic 或返回未知；恢复补写 | 不自动重试；调用方按声明决定 |
| `RejectionKind::{NotInGroup, DeclarationChanged, Unavailable, InvalidArguments, NotAdmitted, RevisionLimit, RewriterRejected}` | 随 `State::Rejected` 产生，来源同上 | 读 `kind()` 分支处理 |
| `ArgumentError { path, message }` | 参数校验失败 | 回送模型定位 |
| `Terminal` 六个变体 | 事件 `Settled`、`Phase::Settled`、事实 `terminal()`、恢复报告 | 取终态分类 |
| `Phase` 八个变体 | `PhaseChanged` 事件与事实阶段记录 | 展示与判断等待位置 |
| `EventKind::{Created, PhaseChanged, Progress, Partial, Settled, Diagnostic}` | 受理、阶段变化、`report_progress`、`report_partial`、结算、`report_diagnostic` 或内部诊断 | 观察与记录方记录；不进入模型可见结果 |
| `RewriteRecord::{Kept, Replaced, Rejected, Failed, RewriterFailed}` | 改写方返回 `Keep`、`Replace`、`Reject`、`Fail`、panic | 观察与记录方判断模型可见版本来源 |
| `Verdict::{Allow, RequireApproval, Reject}` | 裁决方 `decide` 返回 | 进入准入流程；`Reject` 原因写入 `Rejection` |
| `ApprovalVerdict::{Approve, Deny}` | 裁决方 `approve` 返回 | 放行或拒绝；`Deny` 原因写入 `Rejection` |
| `ToolLookup::{Found, Unavailable, NotFound}` | `ToolSource::lookup` | Tools 内部消费；`Unavailable` 产生 `Rejected(Unavailable)`，受理时 `NotFound` 产生 `NotInGroup`，执行前复核 `NotFound` 产生 `DeclarationChanged` |
| `Rewrite::{Keep, Replace, Reject, Fail}` | 扩展干预方返回 | Tools 内部消费，转成模型可见结果与 `RewriteRecord` |
| `ReadError` | `fact()`、`raw_result()` 读存储失败（含不存在调用时存储读失败） | 记录错误，不等同于“没有记录” |
| `StoreError` | 端口内部错误，转成 `ReadError` 或诊断 | 存储实现处置 |
| `ToolFailure::{failed, unknown}` | 执行器返回 | `failed` 转 `Failed`，`unknown` 转 `Unknown` |
| `RecoveryReport::terminalized()` | `recover()` 补写的条目 | 恢复方记录；为空表示无遗留 |
| `RecoveryReport::diagnostics()` | `recover()` 读取事实存储失败时 | 恢复方记录读取失败，不当作“没有遗留调用” |
| `Terminalized { call_id, terminal }` | 同上 | 同上 |

### 公开类型

| 类型 | 谁构造 | 谁读取 | 是否持久化后重建 |
| --- | --- | --- | --- |
| `CallId` | `Tools`（受理时） | 全部角色 | 是（事实、事件、恢复） |
| `PolicyVersion` | 裁决方 | Tools、事实 | 是（决定与审批记录） |
| `Timestamp` | `Tools` | 观察方 | 是（阶段记录、执行窗口） |
| `ToolsBuilder`、`Tools` | 装配配置方 | 装配配置方、调用发起方、观察方、恢复方 | 否 |
| `BuildError`、`RegistrationError` | `build()`、`register()` | 装配配置方、工具提供方 | 否 |
| `Declaration`、`Tool`、`LocalTools` | 工具提供方 | 装配配置方、调用发起方（经 `Declaration`）、Tools | `Declaration` 随事实持久化 |
| `ToolFailure`、`ArgumentError` | 工具提供方、校验 | Tools、调用方 | `ArgumentError` 随拒绝状态持久化 |
| `ToolOffer`、`CallHandle`、`CallBatch`、`OutcomeFuture`、`BatchFuture` | `Tools` | 调用发起方 | 否 |
| `Outcome`、`State`、`Content`、`Rejection`、`RejectionKind`、`ModelVisible`、`Partial` | `Tools`（结算） | 调用发起方、模型（经调用发起方） | `State`、`Rejection`、`RejectionKind`、`Partial` 随事实持久化 |
| `ExecutionContext` | `Tools`（执行时） | 工具提供方 | 否 |
| `RawResult`、`ModelContent` | 工具提供方、扩展干预方、`RawResult::model_content` | 扩展干预方、观察方、Tools | `RawResult` 随事实持久化；`ModelContent` 否 |
| `CallView`、`Decision`、`ApprovalRequest`、`Approval`、`Verdict`、`ApprovalVerdict`、`Rewrite` | 裁决方、扩展干预方、Tools | Tools | `Verdict`、`ApprovalVerdict` 随记录持久化；其余否 |
| `CallEvent`、`EventKind`、`Phase`、`Terminal`、`Diagnostic` | `Tools` | 观察与记录方 | `Phase`、`Terminal`、`Diagnostic` 随事实持久化；`CallEvent` 否 |
| `CallFact`、`PhaseEntry`、`AdmissionRecord`、`ApprovalRecord`、`ExecutionWindow`、`RewriteRecord` | `Tools` | 观察与记录方、恢复方 | 是 |
| `Subscription` | `Tools::subscribe` | 观察与记录方（Drop） | 否 |
| `ReadError`、`StoreError` | `Tools`、事实存储 | 观察与记录方 | 否 |
| `RecoveryReport`、`Terminalized` | `Tools::recover` | 恢复方 | 否 |
| `ToolLookup`、`ToolFn` | `ToolSource` 实现、工具提供方 | Tools | 否 |
| `AllowAll`、`KeepOriginal`、`SystemTimer` | 模块提供；装配配置方显式使用或由 `build()` 默认选用 | Tools | 否 |
| 端口 trait | 装配配置方传入实现 | Tools | 端口实现不随事实持久化 |

### 调用方义务

| 义务 | 为什么不能由结构保证 | 违反时调用方看到什么 |
| --- | --- | --- |
| 调用发起方把同一 `ToolOffer::declarations()` 交给模型，并从同一 offer 提交模型给出的调用 | Tools 无法观察模型实际看到哪些声明（F01 前提） | 模型可能调用 offer 外的工具，得到 `NotInGroup`；或按旧声明参数得不到预期结果 |
| 调用发起方把 `Outcome::model_visible()` 交回模型 | Tools 不接触模型 | 模型看不到结果 |
| 裁决方如实报告策略版本并如实给出决定与改写参数 | 策略由外部提供（F04 前提） | 旧审批可能被沿用；观察记录与策略不一致 |
| 扩展干预方返回完整内容（`Replace` 带上全部部分） | 内容语义只有扩展干预方知道（F12 前提） | 未提供的部分为空，不沿用旧值 |
| 工具提供方如实声明副作用、可重试与互斥组 | 只有工具作者知道（F07 前提） | 调用发起方可能错误重试；互斥不生效 |
| 工具提供方在开始执行后无法确认结果时返回 `ToolFailure::unknown` | Tools 只能从 panic 或返回判断 | 返回确定失败会被记为 `Failed`，可能被调用方重试 |
| 观察与记录方的回调同步执行，应尽快返回 | 事件分发与调用推进共用线程（实现选择） | 回调阻塞会推迟同一时刻其他事件的送达 |
| 装配配置方在 `build()` 前完成必要配置，并在收到 `BuildError` 后修正 | 构造期检查 | 得到 `BuildError` |

## 设计总图

见 `design-overview.excalidraw.md`。图中消费者、对外能力、关键流程、状态与终态、提供方端口与本节正文逐项对应；不一致时以正文为准。

## 契约验证

验证代码在 `contract-verification/AGENT-003-tools/`，是工作区成员 `agent003-tools-contract`，依赖只有 `serde`、`serde_json`。它由三部分组成：`src/contract.rs` 只放设计第 6 节的公开类型、trait 与访问器（内部句柄引用 `minimal` 的共享状态，这种耦合只存在于验证 crate，不是 `agent-tools` 的划分）；`src/minimal.rs` 是单把锁的最简实现，只用于检验契约，不是 `agent-tools` 的实现；`src/stubs.rs` 放端口桩（事实存储、计时器、裁决方、改写方、事件记录、门闩、另一个工具提供方）和手工轮询驱动。

### 场景用例

`tests/use_cases_f01_f07.rs`、`tests/use_cases_f08_f13.rs`、`tests/use_cases_n.rs` 共 80 个用例，按需求基线第 12 版的判定场景编号命名（`f01_s1_...` 到 `n03_s4_...`），覆盖 F01—F13、N01—N03 的全部场景。设计第 2 节的使用方代码以同一组对外操作与类型写进用例：调用发起方只经 `Tools::builder`、`Tools::offer`、`ToolOffer`、`CallHandle`、`ExecutionContext` 与公开类型操作，等待用无运行时的 `block_on` 代替 `.await`；`tests/common/mod.rs` 只做装配、轮询等待、读取和断言辅助，不替调用方校验参数、重试或履行契约义务。

运行结果：`cargo test -p agent003-tools-contract --locked` 全部通过（场景用例 80 个、探针用例 26 个）。

### 探针用例

`tests/probes.rs` 的 26 个探针用例检查设计中的可被推翻断言：

| 探针 | 检查的性质 |
| --- | --- |
| `probe_cancel_after_settle_is_noop` | 已结算调用再取消不改变终态（F09-S7） |
| `probe_rewriter_panic_keeps_raw_result` | 改写方 panic 时模型看到原始内容、事实保留原始结果并有一条诊断（F12-S5） |
| `probe_no_subscriber_same_visible_result` | 有无事件接收方时模型可见结果相同（F06-S2） |
| `probe_reader_distinguishes_missing_and_error` | 读取失败与没有记录可区分（F10-S2、F10-S5） |
| `probe_recover_does_not_reexecute` | 恢复不调用执行入口（F11-S1） |
| `probe_truncation_keeps_raw_result` | 截断只影响模型可见内容，原始结果不变（N02-S6） |
| `probe_sink_panic_does_not_starve_other_sinks` | 一个事件接收方 panic 不影响其他接收方（F10-S3） |
| `probe_exclusive_waiters_fifo` | 互斥组等待者按提交顺序获得组（F08-S2） |
| `probe_nested_child_cancel_visible_in_parent` | 父调用上下文取得子调用取消后的终态（N03-S4） |
| `probe_outcome_future_drivable` | `CallHandle` 与 `CallBatch` 的 Future 可被手工轮询驱动 |
| `probe_fact_state_matches_outcome` | 结算结果与事实中的状态一致（F02-S2） |
| `probe_build_errors` | 装配缺失与零上限返回对应 `BuildError` |
| `probe_revision_limit_rejects_second_different_rewrite` | 不同值的第二次改写以 `RevisionLimit` 拒绝（DQ5、流程 2） |
| `probe_same_value_rewrite_is_ignored` | 同值改写不触发重新裁决（DQ5） |
| `probe_adjudicator_panics_settle_failed_with_diagnostic` | 裁决方 `policy_version`、`decide`、`approve` panic 时结算 `Failed`、记诊断、不执行（I12、DQ5） |
| `probe_executor_panic_is_unknown` | 执行器 panic 结算 `Unknown`（I12、流程 3） |
| `probe_empty_batch_returns_empty` | 空批次返回空列表（流程 5） |
| `probe_approval_deny_is_rejected` | 审批拒绝产生 `Rejected(NotAdmitted)` 且不执行（流程 2） |
| `probe_failed_reason_not_truncated` | 失败原因不受输出限界截断（DQ13、流程 3） |
| `probe_recover_read_failure_reports_diagnostic` | 恢复读取失败时报告为空并记诊断（流程 6） |
| `probe_defaults_keep_original_and_system_timer` | 默认 `KeepOriginal` 记录 `Kept`，默认 `SystemTimer` 到点触发超时 |
| `probe_failed_result_rewritten_to_reject_keeps_failed_terminal` | 工具确定失败后改写为拒绝时终态保持 `Failed`、状态为 `Rejected(RewriterRejected)`（终态与状态表） |
| `probe_parent_settle_cancels_unsettled_child` | 父调用结算取消未结算子调用（DQ12、流程 7） |
| `probe_source_deleted_after_offer_is_not_in_group` | 取得工具组后来源删除工具，受理时产生 `Rejected(NotInGroup)`（流程 1） |
| `probe_recover_avoids_read_ids` | 恢复后新调用不复用存储中已有标识（DQ4） |
| `probe_child_started_after_parent_settled_is_aborted` | 父调用结算后经其上下文发起的子调用按 `Aborted` 结算（DQ12、流程 7） |

### 变异检查

`mutation-check.sh` 逐个破坏 `minimal.rs` 中 16 条规则，每次运行全部用例并期望至少一个失败或挂住，结束后恢复原文件。单次运行有 60 秒看门狗。2026-12-20 由用户运行，退出码 0，16 项全部被发现：

| 变异 | 结果 |
| --- | --- |
| 受理时不校验参数 | 用例失败 |
| 执行前不复核声明 | 用例失败 |
| 策略拒绝仍继续执行 | 用例失败 |
| 改写参数后不重新校验 | 挂住，看门狗终止 |
| 改写同值也视为改写 | 用例失败 |
| 互斥组不生效 | 用例失败 |
| 取消不生效 | 挂住，看门狗终止 |
| 超时不生效 | 挂住，看门狗终止 |
| 未知失败按确定失败处理 | 用例失败 |
| 恢复不区分是否已开始执行 | 用例失败 |
| 改写方不参与 | 用例失败 |
| 改写方 panic 后丢弃原始内容 | 用例失败 |
| 事实不保留原始结果 | 用例失败 |
| 输出截断不标记 | 用例失败 |
| 故障事件接收方不被移除 | 用例失败 |
| 占有互斥组后不复核策略版本 | 用例失败 |

脚本在输出非空前修正过一处问题：`$label（` 在全角括号前被 bash 解析为变量名的一部分，已改为 `${label}（`。运行后契约测试全部通过。

### 用例暴露并回改的问题

| 问题 | 暴露用例 | 处理 |
| --- | --- | --- |
| 工具返回确定失败时绕过了扩展干预方，`Rewrite::Replace` 无法替换失败原因（违反 F06-S1、F12-S4） | `f06_s1`、`f12_s4` | 修正最简实现：确定失败改为构造原始失败结果后走同一改写流程；未知失败仍直接结算 |
| `Rewrite::Replace` 用于失败结果时模型仍看到原始失败原因 | `f06_s1` | 修正最简实现：失败状态的原因取改写后的文本 |
| 互斥组按线程到达顺序而非提交顺序获得，第二个互斥调用可能先执行（违反 F08-S2） | `f08_s2` 偶发失败 | 修正最简实现：提交时登记等待队列，按提交顺序获得互斥组；设计 DQ7 同步写明 |
| 等待互斥组期间策略版本变化后，重新准入时不再排入等待队列导致挂起 | `f04_s5` | 修正最简实现：释放互斥组时把调用放回队首 |
| 注册时 `UnsupportedSchema` 的工具名与路径为空或缺少 schema 位置 | `f03_s3` | 修正最简实现：校验函数带上工具名，路径按 `properties.<名>` 与 `items[]` 拼接 |
| 来源把暂不可用的工具从声明列表过滤掉，导致调用得到“不在组内”而非“暂不可用”（违反 F01-S4） | `f01_s4` | 修正桩来源：在声明列表保留工具，仅在查找时返回不可用 |
| 父调用结算时未取消未结算的子调用：子调用标识没有登记到父调用（违反 DQ12、流程 7） | `probe_parent_settle_cancels_unsettled_child` | 修正最简实现：受理时把子调用标识登记到父调用，结算时取消 |
| 受理时来源已删除工具却按 `NotInGroup` 结算，流程 1 原写 `DeclarationChanged` | `probe_source_deleted_after_offer_is_not_in_group` | 回改设计：流程 1 与 `ToolLookup` 行改为受理时 `NotFound` 产生 `NotInGroup` |
| 裁决方 panic 结算 `Failed` 但未记诊断（违反 DQ5） | `probe_adjudicator_panics_settle_failed_with_diagnostic` | 修正最简实现：`settle_failed` 写入诊断 |
| 默认改写方为空，未按配置表默认 `KeepOriginal` | `probe_defaults_keep_original_and_system_timer` | 修正最简实现：装配时默认使用 `KeepOriginal` |
| 改写为失败的文本被输出限界截断，与“失败原因不受截断”的规定不一致 | `probe_failed_reason_not_truncated` | 回改设计并修正最简实现：失败原因不受输出限界截断 |

## 需求覆盖与追踪

| 需求 | 主要决策 | 契约元素 | 场景用例 |
| --- | --- | --- | --- |
| F01 按声明执行或给出未执行原因 | DQ2、DQ3、DQ5 | `ToolOffer`、`Declaration`、`RejectionKind`、`LocalTools::register` | F01-S1—S8 |
| F02 结果可追溯到唯一调用 | DQ4、DQ9 | `CallId`、`Outcome::call_id`、`CallFact` | F02-S1—S4 |
| F03 非法参数执行前拒绝且错误可定位 | DQ3 | `ArgumentError`、`RegistrationError::UnsupportedSchema` | F03-S1—S3 |
| F04 未获准入不执行、审批可观察 | DQ5 | `Adjudicator`、`Decision`、`Approval`、`AdmissionRecord`、`ApprovalRecord` | F04-S1—S5 |
| F05 全程状态可观察、未执行调用可关联 | DQ4、DQ9 | `Phase`、`PhaseEntry`、`CallFact::phases`、`Tools::fact` | F05-S1—S5 |
| F06 结果状态可区分、模型可见结果稳定 | DQ6、DQ9 | `State`、`ModelVisible`、`ResultRewriter`、`Rewrite` | F06-S1—S5 |
| F07 未知结果可识别且不自动重复执行 | DQ10 | `ToolFailure::unknown`、`Terminal::Unknown`、`Declaration` 副作用与可重试 | F07-S1—S5 |
| F08 并发结果按序归属、互斥不重叠 | DQ7 | `CallBatch`、`ToolOffer::call_many`、`Declaration::exclusive_group`、`ExecutionWindow` | F08-S1—S4 |
| F09 取消后进入确定终态 | DQ8 | `CallHandle::cancel`、`State::Cancelled`、`State::Aborted` | F09-S1—S7 |
| F10 事实可观察且不改变模型可见结果 | DQ9 | `EventSink`、`Tools::subscribe`、`FactStore`、`Tools::fact`、`Tools::raw_result` | F10-S1—S5 |
| F11 中断恢复后遗留调用有确定状态 | DQ10、DQ4 | `Tools::recover`、`RecoveryReport`、`Terminalized` | F11-S1—S4 |
| F12 改写后原始结果可取得、仍记为已执行 | DQ6 | `RawResult`、`ModelContent`、`RewriteRecord`、`CallFact::original_result` | F12-S1—S6 |
| F13 参数改写记录与实际执行一致 | DQ5 | `Decision::with_args`、`CallFact::original_args`、`CallFact::final_args` | F13-S1—S4 |
| N01 新增来源不改变既有调用契约 | DQ2、DQ11 | `ToolSource`、`ToolLookup`、`Tools::add_source`、`LocalTools` | N01-S1—S4 |
| N02 超时与输出超限有可观察结果 | DQ8、DQ13 | `ToolsBuilder::call_timeout`、`ToolsBuilder::output_limit`、`Content::truncated` | N02-S1—S7 |
| N03 不同调用发起方与工具提供方语义一致 | DQ1、DQ11、DQ12 | `ToolOffer`、`CallHandle`、`ExecutionContext`、`ToolSource` 端口 | N03-S1—S4 |
| C01 不依赖异步运行时 | DQ1、DQ14 | `std` 线程、`Future` 实现、`Timer` 端口 | 全部用例在无异步运行时下编译运行 |
| C02 内部领域类型不作外部协议 | DQ9 | 仅 `CallFact` 及其组成类型实现序列化 | 契约走查“公开类型” |
| C03 核心能力不读 stdin、不打印、不退出 | DQ1 | 公开契约不暴露终端交互 | 契约走查“对外操作” |
| C04 不依赖 Loop、Runtime、Provider | DQ1、DQ11 | `ToolSource`、`Adjudicator`、`ResultRewriter` 端口 | `crates/README.md` 依赖白名单 |

不变量 I1—I12 由场景用例与探针用例分别覆盖：I1（唯一标识与初始事实）见 F02、F05、N02；I2（终态只写一次）见 F09-S7、F11、`probe_cancel_after_settle_is_noop`；I3（不合法、未准入、声明变化、来源不可用不执行）见 F01、F03、F04、F13；I4（执行前条件与策略版本复核）主要见 F04-S3、F04-S5，声明一致见 F01-S5、参数已校验见 F03、占有互斥组见 F08-S2；I5（互斥不重叠、嵌套不与祖先冲突等待）见 F08-S1—S4、`probe_exclusive_waiters_fifo`；I6（模型可见结果只由原始结果、改写与输出限界决定）见 F06-S2、F10-S4、`probe_no_subscriber_same_visible_result`；I7（原始结果、原始参数、诊断不受改写与截断影响）见 F12、N02-S6、`probe_truncation_keeps_raw_result`、`probe_rewriter_panic_keeps_raw_result`；I8（观察者失败只影响自己）见 F10-S3、`probe_sink_panic_does_not_starve_other_sinks`；I9（取消或超时返回时终态已确定）见 F09-S1—S7、N02-S1—S5；I10（未知与恢复补写不再执行）见 F07-S5、F11、`probe_recover_does_not_reexecute`；I11（时限覆盖全程）见 N02-S1—S5；I12（裁决方、执行器、改写方与观察者 panic 隔离）见 F10-S3、F12-S5、`probe_rewriter_panic_keeps_raw_result`、`probe_adjudicator_panics_settle_failed_with_diagnostic`、`probe_executor_panic_is_unknown`。

## 外部依赖

| 依赖 | 版本 | 用途 | 登记位置 |
| --- | --- | --- | --- |
| `serde`（`derive`） | 1.0.229 | 调用事实及组成类型的序列化与反序列化（DQ9） | `crates/README.md` |
| `serde_json` | 1.0.154 | 工具参数、结果结构化值、输入 schema 的 JSON 表示（DQ3、DQ9） | `crates/README.md` |

不引入异步运行时、HTTP、数据库驱动或其他外部 crate。契约验证 crate 使用同样的两个依赖。

## 未解决限制

- 每次调用占用一个线程（DQ7、DQ12），并发上限与线程资源开销未界定；实现阶段需要确定线程来源（线程池或调用方提供），并保持互斥组按提交顺序获得的语义。
- 声明在“受理时”和“执行前”两次核对（DQ2），执行期间声明再次变化不中断执行；调用方要更强的绑定需在工具执行入口自行核对。
- 事实存储写入失败不阻断调用推进（DQ9），观察与记录方可能读不到最新事实；失败只体现为读取结果或诊断。
- 原始结果按调用完整保留在内存与事实中（DQ6、DQ13），长期运行的存储增长与清理策略未规定。
- 取消只保证终态确定（DQ8），不停止已在执行的外部资源或线程；执行入口可通过 `ExecutionContext::cancelled` 主动协作。
- 输出上限按字节截断（DQ13），结构化数据截断后变成字符串值，不再是原结构；需要保留结构语义的调用方应设置足够大的上限或改用改写。
- 嵌套调用共享父调用提交时的工具组快照（DQ12），父调用执行期间新增来源对子调用不可见。

## 后续待办

以下事项在需求基线中未纳入，设计不为其预留接口；重新纳入时按 `docs/WORKFLOW.md` 回到需求基线：

| 事项 | 来源 | 重新纳入条件 |
| --- | --- | --- |
| 环绕执行（执行前后钩子） | 取证中的中间件机制 | 出现“同一工具调用需要多次干预且不改变声明”的需求场景 |
| 扩展干预方改写工具声明 | 取证中的声明改写机制 | 出现“按调用上下文调整声明”的需求且不与 F01 声明快照冲突 |
| 动态工具与延迟加载 | 取证中的工具发现机制 | 工具数量使一轮声明超出模型上下文，需要按需加载声明 |
| 原始结果清理与保留策略 | DQ6、DQ13 的限制 | 出现存储容量约束或隐私保留期限的需求 |
| 可配置截断策略（按 token 或按字段） | DQ13 | 模型上下文预算要求截断按 token 计 |

## 对 revision 92 审查意见的回应

本设计按需求基线第 12 版重新推导，旧契约（四个能力 trait + `Roles`、绑定摘要、T01—T29）整体废弃。旧审查的 3 项阻断项与 16 条建议在新设计中逐条对应如下：

| 旧审查意见 | 新设计中的处置 |
| --- | --- |
| 阻断项 1：审批通过后等待互斥组期间策略变化不重新准入 | DQ5：占有互斥组后复核策略版本，变化则释放互斥组并重新准入；F04-S3、F04-S5 场景用例与变异“占有互斥组后不复核策略版本” |
| 阻断项 2：声明变化无用例；写进流程的规则破坏后无用例失败 | 契约验证 80 个场景用例与 26 个探针用例覆盖各规则；变异检查 16 项全部被发现 |
| 阻断项 3：契约走查未覆盖全部公开类型与枚举 | “契约走查”三张表按 `contract.rs` 的实际公开类型、错误与枚举变体逐项列出（revision 108 审查后又补齐遗漏项，见下节） |
| 建议 1：端口 panic 后的状态未定义 | DQ5、DQ9：裁决方、改写方、执行器 panic 均转为确定状态或诊断；事件接收方 panic 被移除且不影响其他接收方（F10-S3、F12-S5、probe_sink_panic_does_not_starve_other_sinks） |
| 建议 2：事实写入失败导致终态不一致 | “未解决限制”：事实存储写入失败不阻断调用推进，观察方可能读到旧事实；读取失败以 `ReadError` 与“没有记录”区分 |
| 建议 3：取消时事实与事件推迟 | DQ8：取消在 `cancel()` 返回前完成结算、写事实、发事件和释放互斥组 |
| 建议 4：状态图与表不一致 | “状态与终态”表与“关键流程”一致；`Phase` 八个值、`Terminal` 六个值 |
| 建议 5：绑定是否就是交给模型的那份是调用方义务 | DQ2、DQ14：`ToolOffer` 是声明快照，调用方从同一 offer 提交；写入“调用方义务” |
| 建议 6：拉取式核对比机制弱 | DQ2：明确只在受理时和执行前两次核对；F01-S5、F01-S6 |
| 建议 7：限界范围 | DQ8：时限覆盖准入、审批、互斥等待、执行与改写；DQ13：输出上限覆盖文本、结构化数据与部分结果，改写后仍截断；N02-S1—S7 |
| 建议 8：契约类型的能力（比较、克隆、序列化） | “公开类型”表标明构造、读取与持久化；`CallFact` 及其组成类型实现 `Serialize`、`Deserialize` |
| 建议 9：用例依赖未写明的行为 | 设计第 2 节使用方代码以同一组对外操作与类型进入用例；`tests/common/mod.rs` 只做装配、等待、读取与断言辅助 |
| 建议 10—14：文档细节与来源措辞 | 随整体重写消除；来源对照按当前来源笔记行号重写 |
| 建议 15：事实序列化兼容与退订 | 非目标“不规定事实的物理格式和持久化兼容策略”；DQ9：`Subscription` 在 Drop 时退订 |
| 建议 16：变异靠 panic 被发现 | 变异改为改变行为后继续执行（如跳过声明复核），检验“执行入口未被调用”等断言 |

## 对 revision 108 审查意见的回应

| 审查意见 | 处置 |
| --- | --- |
| 阻断项 1：变异检查结果未记录，脚本有一条失效锚点 | 修正“改写同值也视为改写”锚点为 `&& new_args != argument`；16 项变异运行结果见“变异检查”节 |
| 阻断项 2：父调用结算取消未结算子调用无实现路径与用例 | `submit` 把子调用标识登记到父调用，父调用结算时取消；补 `probe_parent_settle_cancels_unsettled_child` |
| 阻断项 3：不变量、终态表、决策记录与流程或实现矛盾 | I12 改为裁决方 panic → `Failed` 并记诊断、执行器 panic → `Unknown`；`settle_failed` 写诊断；终态表补 `Failed` + `Rejected(RewriterRejected)`；DQ7 改为按提交顺序获得互斥组；恢复登记已读标识并在 `new_id` 避让；流程 2 与阶段表改为改写后回到 `AwaitingAdmission`、无改写才进 `Approved`；流程 3 按进度、部分结果、诊断分别写明事件与事实去向 |
| 阻断项 4：契约走查遗漏公开类型与变体 | 公开类型与变体表补 `MissingExecutor`、`RejectionKind`、`OutcomeFuture`、`BatchFuture`、`ToolFn`、`AllowAll`、`KeepOriginal`、`SystemTimer`、`RecoveryReport::diagnostics`、`Outcome`、`ModelVisible` 及其访问器；公开类型节补能力说明与 `Tool::new` 默认值 |
| 阻断项 5：不变量没有设计要求，追踪段错位 | 设计要求表补 I1—I12 来源；追踪段按 I1—I12 实际定义重写 |
| 阻断项 6：流程 1“来源查不到”的拒绝种类不一致且无用例 | 流程 1 与 `ToolLookup` 行改为受理时 `NotFound` 产生 `NotInGroup`；补 `probe_source_deleted_after_offer_is_not_in_group` |
| 阻断项 7：多条可推翻断言无用例 | 补探针：`RevisionLimit`、同值改写、裁决方三种 panic、执行器 panic、空批次、审批拒绝、失败原因不受截断、恢复读取失败诊断、默认 `KeepOriginal`/`SystemTimer`、失败后改写拒绝、父结算取消子调用 |
| 建议 1：使用方代码“原样”表述 | 改为“同一组对外操作与类型”，说明 `block_on` 替代 `.await` |
| 建议 2：模块边界保留问答句式 | 改为陈述句 |
| 建议 3：`CallFact` 访问器“见下” | 列出访问器名 |
| 建议 4：`Executing` 下一阶段重复 `Settled(Failed)` | 合并为“失败或超时” |
| 建议 5：DQ14 推翻条件“无” | 写明无应用内可推翻条件及重新评估情形 |
| 建议 6：DQ1 引用编号错误 | 改为〔DR18〕 |
| 建议 7：旧建议 15 的引用位置 | 改为指向非目标节 |
| 建议 8：`lib.rs` 遗留注释 | 更新为当前用例位置与公开类型 |
| 建议 9：类型能力说明 | 公开类型节补 `Clone`、比较与序列化能力 |
| 建议 10：`n02_s4` 计时器同时触发第一个调用 | `ManualTimer` 增加 `fire_last`，用例只触发等待者的计时器，第一个调用正常成功 |
| 建议 11：`common` 中的断言助手 | `common/mod.rs` 首行说明这些助手只读 `Outcome`、不改变调用方义务 |
| 建议 12：`contract.rs` 引用 `minimal` 内部句柄 | 契约验证代码中骨架与最简实现共享内部句柄，只存在于验证 crate，不是 `agent-tools` 的划分 |
| 建议 13：`Tool::new` 默认值与缺执行入口 | 公开类型节与变体表写明默认 `false` 与 `MissingExecutor` |

## 对 revision 109 审查意见的回应

| 审查意见 | 处置 |
| --- | --- |
| 阻断项 1：变异检查结果仍未记录 | 16 条锚点已静态核对唯一；16 项变异由用户运行，全部被发现，结果见“变异检查”节 |
| 阻断项 2：阶段表缺少流程 2 第 4 步与实际转移 | `Accepted` 行补“参数非法”；`Approved` 行补执行前复核的 `Settled(Rejected)`；`AwaitingExclusive` 行括注补“来源不可用” |
| 阻断项 3：流程 7 的 `parent` 记录与 `CallFact` 不符；父结算后子调用规则无流程与用例 | 流程 7 改为内部关联父调用、不写入公开 `CallFact`；流程 7 补第 4 步；`ExecutionContext` 实现 `Clone`；补 `probe_child_started_after_parent_settled_is_aborted` |
| 建议 1：L19 与用例注释的“原样”表述 | 改为“同一组对外操作与类型” |
| 建议 2：`AwaitingRewrite` 行重复 `Settled(Failed)` | 合并为“失败或超时” |
| 建议 3：对外操作表缺 `LocalTools::new`、`PolicyVersion::new/get` | 补入 |
| 建议 4：恢复避让标识在随机前缀下不可观察 | DQ4 写明是登记已读标识的防御性措施 |
| 建议 5：DR11 与流程 3 不完全一致 | 改为“只进入事件或事实” |
| 建议 6：I12 范围未限定端口 | 限定为裁决方、执行器、改写方与观察者，注明其他端口不在此列 |
| 建议 7：返回值表缺 `RawResult`、`Content`、`Partial`、`ModelContent` | 补行 |
| 建议 8：追踪段 I4 覆盖不全 | 补 F01-S5、F03、F08-S2 |
| 建议 9：“用例暴露并回改的问题”未区分回改设计与修正实现 | “处理”列逐条标明回改设计或修正最简实现/桩来源 |

## 对 revision 110 审查意见的回应

| 审查意见 | 处置 |
| --- | --- |
| 阻断项 1：变异检查结果仍未记录 | 锚点 16/16 静态核对唯一；16 项变异由用户运行，全部被发现，结果见“变异检查”节 |
| 建议 1：公开类型注释未写 `ExecutionContext` 的 `Clone` | 注释补 `Clone` |
| 建议 2：旧回应表仍写“原样进入用例” | 改为“以同一组对外操作与类型进入用例” |
| 建议 3：追踪段 I12 标签与限定范围不符 | 改为“裁决方、执行器、改写方与观察者 panic 隔离” |
