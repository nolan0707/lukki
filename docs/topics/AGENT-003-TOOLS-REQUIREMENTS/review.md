# 证伪审查：AGENT-003 综合阶段

> 审查对象：`synthesis.md`（冻结综合，revision 3）、`questions.md`（冻结问题）、`evidence.md`（冻结取证索引）。依据：`docs/WORKFLOW.md` 的审查阻断项与综合阶段 rubric，并对照 `docs/research/implementations/*/agent-tools.md` 的固定版本证据。只列阻断项与建议项，不修改正文。

## 阻断项

### B1 “执行尝试”的定义与所引来源矛盾

- 引用原文（`synthesis.md` revision 1，共用领域模型“执行尝试”）：  
  “**执行尝试（Tool Attempt）**：一次获准执行的实际过程，拥有开始、执行中、结算等可观察状态；执行句柄只在获得执行许可后出现。来源事实：Codex 生命周期与编排；OpenCode 持久化执行与重启；Pi Agent 执行管线。”
- 违反的标准：`WORKFLOW.md` 审查阻断项 1（结论没有证据支持）与 2（证据与结论矛盾）；综合 rubric“结论链接问题与证据”。
- 为何阻断：三处所引来源都在准入或审批之前就建立了执行对象或执行任务。
  - Codex 来源笔记的端到端流程写明 `ToolCallRuntime` 先“预留调用身份、记录尝试……并启动可中止的 Tokio 分发任务”，之后任务才“等待工具 readiness，再按能力获取读锁或写锁”完成准入与互斥；状态所有权表也把单次调用状态放在“可中止 dispatch 任务之外”。
  - DeepSeek Harness 的来源笔记把“固定根注册表、ToolStep 与执行身份”列在 `prepare` 之前，而 pre-execute、审批和 guards 都在 `prepare` 内。
  - OpenCode 的来源笔记写明“非 providerExecuted 调用创建独立 Fiber 和 Cancel → 请求快照 executeTool”，权限拒绝是执行路径内以 defect 恢复的。
  因此“执行句柄只在获得执行许可后出现”与已引证据相反。该定义决定准入失败或拒绝时是否已有可关联的执行尝试，会直接影响需求基线对生命周期分段的表述，必须先修正。
- 处理结果（revision 2）：**部分解决。** 共用领域模型已改写为“执行尝试的存在不取决于是否获得执行许可，准入失败或拒绝同样可以归属于一次执行尝试”，并分别列出 Codex、DeepSeek Harness、OpenCode 在准入前建立执行对象或身份的时点，与来源笔记一致。但问题域“调用过程与结果”仍写“一次调用从声明可见开始，经过调用请求、参数校验、准入与审批、执行尝试、结算”，把“执行尝试”排成准入之后的阶段，与修订后的定义（执行尝试涵盖准备、准入、执行和结算，且在准入前建立）矛盾。
- 处理结果（revision 3）：**已解决。** “调用过程与结果”已改为“请求后即建立执行尝试，依次经历准备、参数校验、准入与审批、执行和结算……准入失败或拒绝同样归属到已建立的执行尝试”，与共用领域模型一致，不再存在阶段顺序矛盾。

### B2 “未知结果”把 Pi Agent 的嵌套调用返回值写成来源事实

- 引用原文（`synthesis.md` revision 1，共用领域模型“未知结果”）：  
  “**未知结果（Unknown Outcome）**：调用可能已产生副作用但无法确认结果的状态；需要与确定失败、取消区分，供重试或恢复判断。来源事实：Codex `executed_tool_calls`；DeepSeek Harness Session repair；OpenCode 重启恢复；Pi Agent 失败以 outcome 返回。”
- 违反的标准：审查阻断项 1（结论没有证据支持）；综合 rubric“结论链接问题与证据”。
- 为何阻断：Pi Agent 来源笔记中的 `outcome` 只是 `runToolCall` 向程序化嵌套调用方返回的执行结局（“工具失败以 outcome 返回”），与“可能已产生副作用但无法确认结果的状态”无关；同一笔记明确写明 `replay` 注释提到 durable intent 和未知结果恢复，但“已读低层执行路径没有消费它”，并且“结果不确定时的对账仍未解决”。这条引文不能让读者以为 Pi Agent 为“未知结果”提供了来源依据。应删除该引文，或改为该笔记中真实存在的边界说明（Pi 不提供恢复／重放证据）。
- 处理结果（revision 2）：**已解决。** “未知结果”的来源事实改为 Codex、DeepSeek Harness、OpenCode，并新增“边界”说明 Pi Agent `replay` 未被消费、结果不确定对账未解决、不能作为该概念来源依据，与来源笔记一致。

### B3 参数校验候选把 Codex 列为“返回带路径的全部违规”的证据

- 引用原文（`synthesis.md` revision 1，候选机制表第 2 行）：  
  “| 执行前参数校验，返回带路径的全部违规 | P03 | 错误可定位，执行前拒绝非法参数 | 只支持受支持 schema 子集时需明确拒绝不支持关键字 | DeepSeek Harness、Pi Agent、Codex |”
- 违反的标准：审查阻断项 2（证据与结论矛盾）；综合 rubric“结论链接问题与证据”。
- 为何阻断：Codex 来源笔记明确写“本次所读调用路径没有证明所有工具在每次执行前后统一做 JSON Schema 校验。正确结论是‘声明 schema、Serde 参数解析和结果协议分别存在’，而不是‘已有统一参数与结果校验’”，并说明共享 `parse_arguments<T>` 只是 `serde_json::from_str`，失败变成可回送模型的参数解析错误；笔记中没有“带路径的全部违规”的来源事实。把 Codex 与 DeepSeek Harness 的受支持子集、路径化违规并列在同一行证据中，夸大了 Codex 的能力范围。应移除 Codex，或拆成“执行前参数校验”与“路径化全部违规”两个候选并分别标注来源。
- 处理结果（revision 2）：**已解决。** 已拆为两行：“执行前参数校验（受支持 schema 子集，返回带路径的违规）”只引 DeepSeek Harness 与 Pi Agent，并把 Codex 作为反例；“参数解析错误作为可回送模型的错误结果”只引 Codex `parse_arguments` 与动态工具/MCP 解析，与 Codex 笔记一致。

### B4 候选机制缺少“适用条件”，反例不足

- 引用原文（`synthesis.md` revision 1，候选机制表表头与示例行）：  
  “| 候选方向 | 解决哪些问题 | 收益 | 代价与反例 | 证据 |”  
  “| 持久化工具事件与恢复修复 | P07、P08 | 重启后可判断未完成调用与未知结果 | 与 Session 契约耦合，成本高 | OpenCode、DeepSeek Harness |”
- 违反的标准：综合 rubric 阻断项“候选有适用条件、代价与反例”。
- 为何阻断：表中没有任何字段说明各候选在什么条件下适用、在什么场景下不适用或不应采用；“解决哪些问题”是被解决的问题编号，不是适用条件。反例也只在个别行出现（如“简单场景可能过重”“无法保证外部副作用停止或取消及时性”），多数行只写实现代价（如“与 Session 契约耦合，成本高”“需要调用方和持久层配合”）。读者无法判断例如“持久化工具事件与恢复修复”只适用于跨进程或重启场景、单次本地同步调用不适用。应补充“适用条件／不适用场景”列或备注，并逐行给出至少一个代价之外的反例，或明确写“本次取证未发现反例”。
- 处理结果（revision 2）：**已解决。** 候选表新增“适用条件与不适用场景”列，八行均写明适用与不适用场景，并在“代价与反例”列逐行补充反例（如 DeepSeek dispatch 前重解析、Pi Agent 无审批重新准入、Codex 无统一 schema 校验、Pi Agent 未消费 `replay`、OpenCode 5 秒协作取消）。满足 rubric 要求。

## 建议项

1. **领域模型条目缺少问题编号与笔记内定位。** 共用领域模型各条只列来源项目名（如“来源事实：Codex 声明与执行器分离”），没有链接到 `P` 编号或来源笔记的具体小节、行范围。问题域和候选表已能回溯到 `P` 编号，建议领域模型也补到具体小节定位，便于核对。  
   处理（revision 2）：部分处理，已补 `P` 编号，但括号中的小节名不是来源笔记中实际存在的小节标题。  
   处理（revision 3）：**已处理。** 括号内容改为来源笔记的真实小节标题（抽查：Codex／DeepSeek 的“2. 声明、注册、发现、校验和调用”“3. 生命周期与失效语义”“端到端调用与结果流”“状态与事实所有权”“失败、差异与限制”，OpenCode 的“问题 3：生命周期与失效语义”，Pi Agent 的“问题2：……”“问题3：执行生命周期与失效语义”，Claude Code 的“2. 工具怎样被声明、注册、发现、校验和调用？”“3. 工具执行需要哪些生命周期与失效语义？”均与对应笔记一致）。另：个别定位可再精确，如 DeepSeek“未知结果”“工具事件”指向“失败、差异与限制”，该节主要列证据限制而非 repair／事件本身；属可接受的标题级定位。
2. **“来源事实、本质推导与假设分开标注”未在正文落实。** 冻稿头部声明“来源事实、本质推导与假设分开标注”，但正文没有出现“本质推导”或“假设”标注；领域模型本身的概念划分、失效与后果等多为综合推导，建议逐条标明，避免被读成直接来源事实。  
   处理（revision 2）：**已处理。** 头部改为“条目分别标注来源事实与本质推导”，共用领域模型每条均标“本质推导，Pxx”，候选机制与设计约束分别标明为候选和项目约束；“假设”承诺已去掉。
3. **候选表“证据”列对复合机制合并列来源，归属不清。** 例如“生命周期分段：准备、准入、审批后重新准入、开始执行、结算”把 Pi Agent 列为证据，但 Pi 已读核心只有 before 准入，没有审批与重新准入阶段；“声明与执行器分离，调用前形成工具快照/视图”中 Pi 是请求前比较 transcript 声明与可执行集合，并非固定快照。建议拆分复合机制，或注明各来源支持的子部分。  
   处理（revision 2）：**已处理。** “生命周期分段”证据列只保留 Codex 与 DeepSeek Harness，Pi Agent 无审批阶段写入反例列；“声明快照或视图”行在反例列注明 Pi Agent 只是请求前比较而非固定快照。
4. **需求方向中部分表述尚不可外部判定。** “调用方需要在恢复和诊断场景下获得足够的调用事实（P08）”的“足够”和“质量目标需要覆盖可扩展性、资源边界和兼容性（P09）”没有可观察判定方式。作为方向性表述可以保留，但进入需求基线时应按四项检验具体化为外部可观察的行为或质量目标。  
   处理（revision 2）：**已处理。** P08 条目补“具体可观察内容在需求基线中明确”，未决问题新增“P08、P09 需求方向……进入需求基线时按四项检验具体化”。
5. **“候选设计约束”混入限定。** “运行验证限制：五个来源均未运行测试或外部工具，所有运行保证均需本项目验证”属于证据限定，不是设计约束，建议移到证据缺口或未决问题；后续需求基线中的设计约束应使用 `C` 编号并标明“项目约束”来源。  
   处理（revision 2）：**已处理。** 该限定已从设计约束移出，并入“证据缺口”；设计约束小节改题为“设计约束（项目约束，供后续设计参考，不进入需求）”。`C` 编号留待需求基线阶段。另该句与“所有来源均无运行验证”语义重复，可合并。
6. **术语未解释或未定义。** 候选表和“未知结果”条目使用英文 `outcome`，首次出现未用中文解释；“执行句柄”（领域模型）和“副作用知识”（P07）在全文没有定义，影响理解，建议统一中文表述并保留准确源码名。  
   处理（revision 2）：**部分处理。** 候选表后新增 `outcome` 的中文注释，“执行句柄”已从领域模型删除。`questions.md` 的 P07“副作用知识”仍未定义（该文件本轮未改），如后续需求基线沿用该表述需补充解释。
7. **取证索引与来源笔记阅读记录不一致。** `evidence.md` 的 OpenCode 行未列出实际阅读并用于“普通恢复”结论的 `packages/core/src/session/runner/llm.ts`；建议在索引摘要中补上，使索引与来源笔记的“实际阅读记录”一致。  
   处理（revision 2）：**未处理**（本轮 `evidence.md` 未改，可留待后续整理）。

---

## 闭环状态（revision 3 复核）

- 阻断项总数：4
- 已解决：4（B1、B2、B3、B4）
- 部分解决：0
- 未解决：0
- 建议项总数：7（已处理 5：1、2、3、4、5；部分处理 1：6；未处理 1：7）

---

## 第二轮审查：交互方与场景（synthesis 第 4 版）

> 审查对象：`synthesis.md` 第 4 版中新写的“问题域 / 交互方与场景”一节、“需求方向”新增的工具提供方条目、“追踪与未决问题”新增的两条未决问题。依据：`docs/WORKFLOW.md` 的六类审查阻断项与综合阶段 rubric，对照五份来源笔记的行号。阻断项编号接续第一轮（B5 起），建议项编号接续第一轮（8 起）。括号内 L 行号均指 `docs/research/implementations/<来源>/agent-tools.md`。只列问题，不修改正文。

### 阻断项

#### B5 取证缺口第 1 条“五个来源都没有主体名称”与来源笔记矛盾

- 引用原文（“取证缺口”第 1 条）：  
  “准入策略和扩展干预的处理器由谁注册，五个来源的笔记都只有扩展点名称，没有主体名称。”
- 违反的标准：审查阻断项 2（证据与结论矛盾）。
- 为何阻断：至少三个来源的笔记写明了注册主体，只有 Codex 确实未命名。
  - Claude Code L243：“应用用 TypeScript/Python SDK 创建工具、权限 callback 和 hooks，并消费消息流……宿主持有自定义 handler 和审批 UI”；L115 区分“SDK callback、settings command/HTTP hook 与 mod handler”三种来源；L116 把 mod 定义为进程内插件；L327 写明 mod“能短路权限前路径、直接伪造结果、显式重试或在事后隐瞒结果”。
  - Pi Agent L186：“扩展提供可信进程内准入和结果改写”；L106：“coding-agent 将它们接到扩展的 `tool_call` 和 `tool_result` 事件”；L231 同。
  - OpenCode L55、L146：`execute.before` / `execute.after` 是 `packages/plugin` 的公共 hook 形状，主体是插件。
  - DeepSeek Harness L172、L232：超时策略是“独立包中的一个 wrapper”。
  同一节“取证缺口”第 2 条又写“Claude Code 是宿主 callback”，两条自相矛盾。这条缺口的后果是：向 Tools 提供准入与干预处理器的一方（宿主应用、扩展或插件、管理配置）在角色表里没有位置，也没有被判断是否并入装配配置方；需求基线的“适用对象”要用本节的角色名，缺这一判断会直接漏掉对象。应按来源逐项写明已命名的主体，只把 Codex 留作缺口，并说明这一方归入哪个角色或为何不设角色。

#### B6 把“已排除、未读”写成“只在某来源出现”

- 引用原文一（“未归为角色的条目”）：  
  “沙箱只在 Codex 出现且未展开语义（L235），归入工具提供方的执行环境。”
- 引用原文二（“取证缺口”第 3 条）：  
  “远程协议服务端只在 Codex 与 Claude Code 出现（L207；L172），且两者的服务端行为都未读。”
- 违反的标准：审查阻断项 3（范围虚报）；原文一的后半句另违反阻断项 1（结论没有证据支持）。
- 为何阻断：
  - 沙箱：Claude Code L97 把“sandboxing、sandbox environments、checkpointing”登记为“排除（类别归并）”，L370 写“未展开完整权限产品、auto 分类器、沙箱、组织管理和插件平台”。它在 Claude Code 是存在但未读的资料，不是“没有出现”。
  - “归入工具提供方的执行环境”没有来源支持，且与 Codex 笔记相反：L67 把沙箱选择放在 `ToolOrchestrator`（“审批、沙箱选择与限定重试编排”），L154 写沙箱拒绝会触发“新的审批和第二次尝试”，L183 把“审批和沙箱编排”单列一层。按这些行，沙箱由编排一侧选择，它的拒绝会重新进入审批，和工具提供方不是同一方；L38 又说明沙箱语义本身未展开。这里应写成缺口或标为假设，不能直接归并。
  - 远程协议服务端：DeepSeek Harness L136 写明存在 Native 与 PTC 两种根，“本案例没有展开 PTC 的远程分发、MCP 传输”，L183 写“未读远程分发实现”，L22 把 PTC 与 MCP 列为不展开；Pi Agent L26、L87 把完整 MCP 列为非目标，L188 写外部协议工具“不对 MCP 服务端生命周期作结论”；OpenCode L77 把完整 MCP 列为排除。三个来源都是“有而未读”，不是“未出现”。
  `WORKFLOW.md` 明确“不能由路径缺失推断项目没有对应运行时能力”。这两句会让读者以为沙箱和远程服务端是个别来源的特例，从而影响它们是否进入角色表和需求范围的判断。应改写为各来源的实际覆盖状态（已读、已排除未读、已读范围未涉及）。

#### B7 准入策略方与审批方的关系列和所引的行不一致

- 引用原文（角色表）：  
  “| 准入策略方 | 得到待判定的调用，自动给出允许、拒绝或要求审批 | Codex PreToolUse hook 与自动 review（L150、L155）；……OpenCode `execute.before` 与权限（L146、L154）；Pi Agent `beforeToolCall` 与扩展 `tool_call`（L200、L231）；Claude Code hooks、权限规则与模式（L168、L200、L263） |”  
  “| 审批方 | 得到需要审批的调用，给出审批决定 | Codex 人工 review，不能被 hook 或自动 review 代替（L155、L235）；…… |”  
  “| 扩展干预方 | 在声明、执行或结果环节改写 Tools 的行为：改写声明、环绕执行、改写结果 | …… |”
- 违反的标准：审查阻断项 2（证据与结论矛盾）。
- 为何阻断：
  1. 漏掉“改写调用参数”。表中引用的行本身就写了这项交互：OpenCode L146“`execute.before` 可以修改或拒绝调用”；Pi Agent L231“可阻止或原地修改已校验输入……修改后不重新校验”；Claude Code L200“完整替换输入”、L263“callback allow 也可修改输入”、L279“PreToolUse、PermissionRequest 或 `canUseTool` 可完整替换输入”。DeepSeek Harness L146 是明确的反向设计（“不提供替换参数的决策”）。三个来源有、一个来源明确禁止，这是需要比较的差异，但三个角色的关系列里都没有它；扩展干预方只列了声明、执行、结果三个环节。P05 的问题原文包含“拒绝、修改、审批后重新准入如何表达”，“修改”在本节没有任何角色关系可以承接。
  2. 决定的取值被写成封闭的三种。DeepSeek Harness L146 是 `allow/deny/cancel/ask`，Claude Code L262 是 `deny > defer > ask > allow`，“取消”和“延迟”都不在“允许、拒绝或要求审批”之内。
  3. Codex 自动 review 的归属与本节的划分标准矛盾。Codex L84、L155、L221、L235 把自动 review 写成审批请求的一种 reviewer：它收到的是需要审批的调用，给出的是带来源的审批决定，与人工 review 是同一种关系。本节声明角色按“向 Tools 提供什么、从 Tools 得到什么”划分，并写“本综合不把审批方等同于用户”，却把自动 review 放进准入策略方、把人工 review 放进审批方，实际是按“是否自动”拆开了同一种关系。Claude Code 的 `canUseTool` 是宿主回调，同样可以由程序自动作答，按“是否自动”也无法稳定归类。
  应补上“改写调用参数”这项关系并注明各来源的差异，把决定的取值写全或写成不封闭，并统一准入策略方与审批方的划分标准。

#### B8 新增需求方向“工具提供方需要收到已通过校验的参数……”没有证据支持，并与多个来源矛盾

- 引用原文（“需求方向”最后一条）：  
  “工具提供方需要收到已通过校验的参数、可用于关联的调用标识和取消请求（P03、P04、P06）。”
- 违反的标准：审查阻断项 1（结论没有证据支持）与 2（证据与结论矛盾）；综合 rubric“结论链接问题与证据”“机制不冒充需求”。
- 为何阻断：
  - 条目只链接问题编号，没有证据。本节角色表里支持“得到参数、调用标识和取消请求”的行，也没有一行说参数“已通过校验”。
  - “已通过校验的参数”在五个来源里只有两处正面证据（Claude Code L178“handler 接收经过校验的参数”；Pi Agent L199—L201 的校验后参数），反面证据更多：Codex L136、L230 把原始载荷留到具体 handler 自己解析，“参数错误发生较晚”；DeepSeek Harness L144 写“直接注册原始 `ToolDefinition` 不会自动获得这层 DSL 校验”；OpenCode L140 写原始 JSON Schema 在通用层直接放行、Core 构造失败回退为原值；Pi Agent L231 写 hook 改参后不重新校验；Claude Code L279 写输入可在校验之后被完整替换。
  - 这条把“由 Tools 在交给提供方之前完成校验”定成了问题域承诺，而 P03 把“由外部工具自行校验”列为会改变决策的答案，本综合候选表也把“执行前参数校验”列为候选机制并注明“不适用：schema 超出受支持子集或由外部服务自行校验”。同一份综合里，问题域承诺与候选机制的适用条件相互冲突。
  - “取消请求”对 Claude Code 没有证据：L348 把“取消能否及时到达每种 handler”列为未验证假设。
  应给出证据链接和反例，把“已通过校验”改成带条件的表述或移入未决问题，并说明取消请求在哪些来源有证据。调用标识一项在四个源码来源中有证据（Codex L62、DeepSeek Harness L130、OpenCode L148、Pi Agent L184），可以保留。

#### B9 场景“嵌套调用……复用同一校验与执行管线”把单一来源的机制写进了问题域

- 引用原文（“场景”第 3 条）：  
  “嵌套调用或程序化调用：嵌套调用发起方的调用复用同一校验与执行管线（P02、P04）。”
- 违反的标准：审查阻断项 1（结论没有证据支持）；综合 rubric“问题域与解决方案域分开”。
- 为何阻断：“复用同一管线”只有 Pi Agent 一处证据（L211、L292），而且 L211 自己写明底层 `nested-tool-calls.ts` 未读，保留缺口（L88、L89）。OpenCode L148 只证明调用上下文里有嵌套调用入口，L162 反而写嵌套路径不适用顶层 Durable 接管语义；Claude Code L217 只说 Code Mode 可在代码里组合多个调用，没有说走同一管线，且是 experimental；Codex 的 Code Mode 已排除未读（L51）；DeepSeek Harness 没有对应内容。场景应描述发生了什么交互，“复用同一管线”是一种解决方案，写在问题域里会被需求基线直接继承为“来源这样做”式的需求。应把场景改成对交互的描述，机制移到候选表并标明来源与缺口。

### 建议项

8. **图与表不一致。** （1）嵌套调用发起方和取消发起方在表中都“得到”结果或终态，图中只有指向 Tools 的单向线。（2）扩展干预方要改写就得先拿到声明、调用或结果，图中没有 Tools 指向它的线。（3）装配配置方的连线写“工具集合与限额”，表中是“工具来源、可见或激活、部署级开关”，没有“限额”；并行上限在 DeepSeek Harness 是由 Loop 随批次传入的（L210）。（4）图例说虚线表示不经过 Tools 边界，但“事实记录方 → 恢复方”不经过 Tools 却画成实线。（5）“恢复方 → Tools：补终态或接管”与来源不完全相符：DeepSeek Harness 的 repair（L174）和 OpenCode 的 `settleStaleToolCalls`（L160）是把终态补写到会话事实里，只有 Durable 接管和 Claude Code 的恢复执行才重新进入工具执行。
9. **“结果的程序消费方”与其他角色重叠。** 它不向 Tools 提供任何东西，只按“得到哪种结果视图”成立。Pi Agent 的证据（L221、L292、L299）说的就是嵌套调用的发起方；Codex L64 的消费者是 hooks 和 Code Mode；Claude Code L282 是读取消息流的宿主。建议说明它是提交调用的一方或观察方收到的一种视图，还是确有独立的一方。
10. **声明的去向没有写全。** 调用编排方的关系列没有“得到声明”，图中却有“声明与结果”。DeepSeek Harness L134 把接收声明的一方写成 Context/SystemPrompt，与 Loop 分开；Codex L128 是 `build_prompt`；Pi Agent L182、L192、L298 把声明变化写进 transcript，DeepSeek Harness L134、L219 也由 Session 历史重建声明序列，而事实记录方的关系列只写了“调用与结果事实”。
11. **部分引用指向的行偏弱，建议换成更直接的行。** 调用编排方的 Claude Code L198 只顺带提到 Loop，L169 或 L267 更直接；工具提供方的 Pi Agent L198 讲的是 `prepareArguments`，L184 或 L231 更直接；模型一行的 Pi Agent“assistant 消息”在 L186 而不在 L215；装配配置方的 OpenCode 只引了 Durable 开关（L162），决定可见集合的是注册表与请求 hook（L142、L144）；模型一行的 Codex L122 讲的是模型可见不等于可调用，声明进入采样在 L124、L128。
12. **嵌套调用一行对 DeepSeek Harness 的说法可以更准确。** 笔记虽未命名发起方，但写了 PTC（程序化工具调用，L22、L136，未展开）和 `rootCallId`（L130），建议与 Codex 一样写成“有线索、未展开”。
13. **恢复方一行的措辞。** “Codex 与 Pi Agent 的已读范围没有恢复动作的证据”只对遗留调用成立：Pi Agent 有声明与 loadout 的恢复（L244、L316），DeepSeek Harness 有声明序列的恢复（L134）。另外 Codex 的 `ExecutedToolCalls`（L158、L185、L222）是有界、可缺失的调用观察记录，没有出现在事件观察方或事实记录方的 Codex 对应方里。
14. **场景清单没有覆盖 P03、P06、P09。** 五份来源笔记在“场景”部分都列了单个与并行、短任务与长任务、本地与远程，本节的五个场景里没有并发与取消、长任务与后台化、远程执行；取消发起方没有对应场景，而“需求方向”第 4 条引用了“并发与取消场景”。
15. **“客户端执行的工具只在 Codex 出现”可再斟酌。** Claude Code 的 SDK 自定义工具 handler 运行在宿主应用进程，CLI 是另一个子进程，经本地 pipe 通信（L172、L244、L247），形态上接近由客户端执行。
16. **其余六条需求方向仍用“调用方”。** 本节写明需求基线的“适用对象”使用角色名称，但“调用方”不是本节的角色，建议逐条对应到角色。

### 已核对的引用

核对方式：Codex、DeepSeek Harness、OpenCode、Pi Agent 四份笔记通读全文；Claude Code 笔记核对了 L104—L121、L159—L220、L237—L332 以及 L97、L348、L370。Claude Code 笔记的 L221—L236 和 L333 以后没有逐行读。审查过程中有若干次读取落到了指定输入之外的一个同名文件上，本节所有 Claude Code 行号均以指定路径下的检索输出为准。

| 角色或条目 | 实际核对的来源与行号 | 结果 |
| --- | --- | --- |
| 模型 | Codex L122；DeepSeek Harness L140；OpenCode L132、L134；Pi Agent L215、L221；Claude Code L166、L182 | 对应方存在；Pi Agent 与 Codex 的行偏弱，见建议 11 |
| 调用编排方 | Codex L199、L219；DeepSeek Harness L134、L168、L214；OpenCode L132；Pi Agent L186；Claude Code L198 | 成立；Claude Code 的行偏弱，见建议 11 |
| 嵌套调用发起方 | OpenCode L148；Pi Agent L211、L292；Claude Code L217；Codex L51；DeepSeek Harness L22、L130、L136 | 成立；实证主要来自 Pi Agent，见 B9、建议 12 |
| 取消发起方 | Codex L62、L148；DeepSeek Harness L170；OpenCode L156；Pi Agent L227；Claude Code L204 | 成立 |
| 工具提供方 | Codex L60、L146；DeepSeek Harness L130、L134、L170；OpenCode L148、L164；Pi Agent L186、L198；Claude Code L165、L178、L198 | 对应方存在；“已通过校验的参数”不成立，见 B8 |
| 装配配置方 | Codex L132、L214；DeepSeek Harness L134、L136；OpenCode L162；Pi Agent L186、L209；Claude Code L110、L165 | 成立；OpenCode 的行偏弱，见建议 11 |
| 准入策略方 | Codex L150、L155；DeepSeek Harness L146、L231；OpenCode L146、L154；Pi Agent L200、L231；Claude Code L168、L200、L263 | 对应方存在；关系列与所引行不一致，见 B7 |
| 审批方 | Codex L155、L235；DeepSeek Harness L181、L231；Claude Code L263；OpenCode L154；Pi Agent L242 | 三个来源明确，两个来源不完整，表中已如实注明；Codex 的拆分见 B7 |
| 扩展干预方 | Codex L150、L266；DeepSeek Harness L172、L212、L232、L235；OpenCode L144、L146；Pi Agent L209、L231；Claude Code L200、L261 | 所列三种改写均有来源；缺“改写调用参数”，见 B7 |
| 结果的程序消费方 | Codex L64；OpenCode L134；Pi Agent L221；Claude Code L216；DeepSeek Harness L258 | 引用属实，DeepSeek Harness 已注明是调研推断；角色重叠见建议 9 |
| 事件观察方 | Codex L181；DeepSeek Harness L161、L214；OpenCode L158、L231；Pi Agent L215、L221；Claude Code L186、L216 | 成立 |
| 事实记录方 | Codex L199、L219；DeepSeek Harness L134、L206；OpenCode L132、L158；Pi Agent L215；Claude Code L119 | 成立；声明事实未列，见建议 10 |
| 恢复方 | DeepSeek Harness L174；OpenCode L160、L162；Claude Code L206、L215；Codex L158；Pi Agent L229、L244 | 三个来源成立，表中已如实注明另两个来源无证据；措辞见建议 13 |
| 边界外：模型服务 | Codex L59、L122、L207；OpenCode L136；Claude Code L172；DeepSeek Harness L136；Pi Agent L28、L188 | 成立 |
| 边界外：外部系统 | Codex L223、L267；DeepSeek Harness L222；OpenCode L156、L164；Pi Agent L227；Claude Code L204、L213 | 成立 |
| 未归为角色：传输与消息缓冲 | Claude Code L198 | 成立 |
| 未归为角色：沙箱 | Codex L38、L67、L154、L183、L235；Claude Code L97、L370 | 不成立，见 B6 |
| 取证缺口 1 | Claude Code L115、L116、L243、L327；Pi Agent L106、L186、L231；OpenCode L55、L146；DeepSeek Harness L172、L232 | 不成立，见 B5 |
| 取证缺口 2 | Codex L155、L235；DeepSeek Harness L181；Claude Code L243、L263；OpenCode L154；Pi Agent L242 | 成立 |
| 取证缺口 3 | Codex L156、L203、L207；Claude Code L172；DeepSeek Harness L22、L136、L183；Pi Agent L26、L87、L188；OpenCode L77 | 后半句不成立，见 B6；前半句见建议 15 |
| 新增未决问题：扩展干预 | 五个来源的改写结果行（同扩展干预方一行）；`direction.md` 的“负责”清单 | 成立 |
| 新增未决问题：模型服务已执行的工具 | Codex L122、L207；OpenCode L136；Claude Code L172；`direction.md` 的“不负责”清单 | 成立 |

完整性核对没有发现表外完全未提及的新一方；找到的问题是已有条目的归类和缺口表述（B5、B6）以及关系缺失（B7）。

### 本轮计数

- 阻断项总数：5（B5、B6、B7、B8、B9）
- 建议项总数：9（8—16）

---

## 第三轮审查：B5—B9 闭环复核与范围调整后的综合（synthesis 第 5 版）

> 审查对象：`synthesis.md` 第 5 版（冻结）。范围：第二轮阻断项 B5—B9 的闭环；“交互方与场景”一节；“失效与后果”新增的两条；“需求方向”八条；“候选机制与取舍”表末尾新增的四行；“追踪与未决问题”。依据：`docs/WORKFLOW.md` 的六类审查阻断项、综合与证伪审查两行 rubric，对照 `direction.md`、`evidence.md`、`questions.md` 和五份来源笔记。下文“综合 L”指 `synthesis.md` 第 5 版的行号，其余 L 行号指 `docs/research/implementations/<来源>/agent-tools.md`。只列问题，不修改正文。闭环判定以第二轮写明的阻断理由为准，不以作者是否改过那段文字为准。本节是人工逐行核对的结果，不代表任何工具对语义的自动通过。

### B5—B9 闭环判定

#### B5：已解决

- 第 5 版原文（综合 L93）：“准入裁决方、审批方和扩展干预方背后的主体，各来源的写法（来源事实）：Claude Code 是宿主应用的 SDK callback、settings 中配置的 hook 和进程内插件 mod 三种（L115、L116、L243）；Pi Agent 是扩展（L106、L186）；OpenCode 是插件（L55）；DeepSeek Harness 的超时策略是独立包里的包装器（L172、L232），其余处理器的提供者笔记未写明；Codex 笔记没有写明 hook 由谁提供。这些主体不另设角色：它们与 Tools 的关系就是上表三个角色的关系，同一个扩展可以同时扮演其中几个，也可以同时是工具提供方。”
- 核对：Claude Code L115（SDK callback、settings command/HTTP hook 与 mod handler）、L116（mod 是进程内插件）、L243（宿主应用创建工具、权限 callback 和 hooks）；Pi Agent L106、L186；OpenCode L55、L105、L146；DeepSeek Harness L83（只称“扩展点”）、L172、L232；Codex 全文检索“hook”“扩展”，没有一处写提供者，L182 的扩展执行器是工具提供一侧。逐项属实。
- 判断：第二轮要求三件事：按来源写明已命名的主体，只把 Codex 留作缺口，说明这一方归入哪个角色或为何不设角色。三件都有了。“五个来源都只有扩展点名称”的说法已删除；“取证缺口”第 1 条（综合 L106）的“Claude Code 是宿主 callback”与本段不再矛盾。
- 遗留：谁决定挂上哪些干预处理器、按什么顺序生效，仍没有落到某个角色的关系列里，见建议 25。

#### B6：已解决

- 第 5 版原文（综合 L107）：“沙箱：Codex 的沙箱选择在审批与限定重试的编排一侧，沙箱拒绝可触发新的审批和第二次尝试，沙箱语义未展开（L67、L154）；Claude Code 的沙箱资料已排除未读（L97）；Pi Agent 只写明扩展和工具与宿主同进程、同 OS 权限运行，权限交界不是沙箱（L231）；DeepSeek Harness 与 OpenCode 的笔记没有沙箱的来源事实。沙箱与 Tools 是什么关系，本综合不作归并。”
- 第 5 版原文（综合 L108 后半）：“远程协议服务端在五个来源都有线索，覆盖程度不同：Codex 的 MCP 调用由下层执行，下层入口取件失败，细节不作事实（L47、L207）；Claude Code 文档写到远程 MCP 工具由 server 执行、服务端任务可跨客户端退出运行，server 是否真正停止未验证（L172、L212、L348）；DeepSeek Harness 未读远程分发实现（L22、L183）；Pi Agent 不对 MCP 服务端生命周期作结论（L188）；OpenCode 的完整 MCP 资料已排除（L77）。”
- 核对：沙箱一句对应 Codex L38、L67、L154、L183，Claude Code L97，Pi Agent L231。在 DeepSeek Harness 与 OpenCode 两份笔记里全文检索“沙箱”“sandbox”，零命中，“笔记没有沙箱的来源事实”说的是笔记的覆盖状态，没有由此推断项目没有沙箱。远程服务端一句对应 Codex L47、L207，Claude Code L172、L212、L348，DeepSeek Harness L22、L136、L183，Pi Agent L188，OpenCode L77。逐项属实。
- 判断：“只在 Codex 出现”“只在 Codex 与 Claude Code 出现”两句都改成了各来源的实际覆盖状态；“归入工具提供方的执行环境”已删除，“未归为角色的条目”（综合 L102）只剩传输与消息缓冲；未决问题（综合 L187）与之一致。

#### B7：已解决

- 第 5 版原文（角色表，综合 L86 关系列）：“得到每一个待执行的调用，给出放行、拒绝或转交审批等决定；部分来源允许随决定改写调用参数”。
- 第 5 版原文（综合 L87）：“只得到被转交审批的调用，给出审批决定”；Codex 对应方：“Codex 作出审批决定的一方，审批来源区分用户与自动 review；必须人工的检查点不能由 hook 或自动 review 代替（L155、L235）”。
- 核对：
  1. 改写调用参数已写入准入裁决方的关系列，并逐来源注明差异：DeepSeek Harness“不能改写参数”（L146、L231）；OpenCode“可修改或拒绝调用”（L146）；Pi Agent“可原地修改已校验输入且不重新校验”（L231）；Claude Code“完整替换输入”（L262）；审批方一行写了 `canUseTool` 的 allow 可修改输入（L263）。场景（综合 L114）也写了“准入裁决方或审批方改写调用参数”。
  2. 决定的取值写成“等决定”，并列出 DeepSeek Harness 的 allow、deny、cancel、ask（L146）和 Claude Code 的 allow、deny、ask、defer（L262）。
  3. Codex 自动 review 已归入审批方（L155、L235），准入裁决方一行的 Codex 只剩 PreToolUse hook（L150）。两个角色现在按“得到每一个待执行的调用”和“只得到被转交审批的调用”区分，不再按是否自动区分。
- 遗留：审批方的关系列和图上的连线没有带上“改写后的调用参数”，见建议 25、26。

#### B8：已解决

- 第 5 版原文（综合 L145）：“工具提供方需要收到可用于关联的调用标识（Codex L62；DeepSeek Harness L130；OpenCode L148；Pi Agent L184）和取消请求（Codex L62；DeepSeek Harness L170；OpenCode L156；Pi Agent L184；Claude Code 的取消能否到达 handler 是未验证假设，L348）（P04、P06）。参数在交给工具提供方之前是否已经校验，来源不一致，见未决问题。”
- 第 5 版原文（综合 L185）：“参数由 Tools 在交给工具提供方之前校验，还是由工具提供方自行校验，来源不一致：Claude Code 与 Pi Agent 的执行入口收到校验后的参数（L178；L199），Codex 把原始载荷留给具体 handler 解析（L136），DeepSeek Harness 直接注册的定义不会自动获得校验（L144），OpenCode 的原始 JSON Schema 在通用层直接放行，Core 尝试构造校验、构造失败时按原值传递（L140）。P03 把“由外部工具自行校验”列为会改变决策的答案，需在需求基线和设计中明确。”
- 核对：调用标识 Codex L62、DeepSeek Harness L130、OpenCode L148、Pi Agent L184；取消请求 Codex L62、DeepSeek Harness L170、OpenCode L156、Pi Agent L184、Claude Code L348；校验 Claude Code L178、Pi Agent L199、Codex L136 与 L230、DeepSeek Harness L144、OpenCode L140。逐项属实。
- 判断：“已通过校验”已从问题域承诺里拿掉，移入未决问题并列出五个来源的不一致；每项都有证据链接；取消请求注明了 Claude Code 是未验证假设。与候选表“执行前参数校验”一行的适用条件不再冲突。
- 遗留：未决问题里两处表述可以再准确，见建议 24。

#### B9：已解决

- 第 5 版原文（综合 L117）：“嵌套调用或程序化调用：工具或程序在一次调用内部再发起调用（P02、P04）。嵌套调用是否与模型发起的调用经过同样的校验和准入，只有 Pi Agent 有证据且底层文件未读（L211），见候选机制。”
- 第 5 版原文（候选表，综合 L165）：“嵌套调用经过与模型调用相同的校验和准入 | P02、P04 | 适用：工具或程序可以再发起调用；不适用：不提供嵌套调用入口 | 嵌套调用不绕过校验与准入 | 只有一个来源有证据，且底层文件未读。反例：OpenCode 的嵌套路径不适用顶层 Durable 接管 | Pi Agent `runToolCall`（L211、L292）；OpenCode（L162）”。
- 核对：Pi Agent L211、L292；OpenCode L148、L162；Claude Code L217；Codex L51；DeepSeek Harness L22、L130。
- 判断：场景改成了对交互的描述，“复用同一管线”移到候选表并标了来源与缺口。
- 遗留：限定语和反例的准确性见建议 20。

### 新增阻断项

无。

说明：本轮最接近阻断的是建议 17（需求方向第 1 条的“如实反映”）和建议 19（“DeepSeek Harness 只有调研推断”）。前者是否与来源矛盾取决于“如实反映”的含义，综合没有给出，无法判定；后者是事实性不准确，但方向偏保守，被它支撑的结论“结果有多个视图”反而证据更强。两处都不满足“确定成立”的条件，按建议项处理。

### 建议项

17. **需求方向第 1 条的后半句没有证据链接，“如实反映”没有定义。** 原文（综合 L139）：“装配配置方决定的工具集合需要如实反映到模型可见声明（P02）。”来源里模型可见声明与已配置、已注册的集合并不逐一对应：Codex 有 Deferred、CodeModeOnly、Hidden 等曝光方式，每次 Step 可覆盖模型声明（L130、L214）；Claude Code 的 tool search 先只给摘要，schema 不可转换或名称过长的工具不进入模型上下文（L109、L166、L184）；Pi Agent 的 callable 集合大于 active 集合，`prepareLoadout` 可隐藏声明（L104、L105、L209）；OpenCode 的请求 hook 可以改名、改描述，无法映射的新定义被丢弃（L144、L241、L259）。本综合自己的角色表又把“改写声明”列为扩展干预方的关系，`direction.md` 把它列入负责范围。如果“如实反映”指两个集合一致，这条就与上述来源和 P10 的声明改写相冲突；如果指“不一致时可以被看出来”（OpenCode L259 提到新定义被静默丢弃需要可观察性），则说得通。我缺的信息是作者对“如实反映”的定义，以及它是否允许延迟曝光和扩展改写声明。建议在进入需求基线前写明，并补上证据。
18. **P10 的“改写声明”环节没有结论。** P10 列了四个环节。改写调用参数、环绕执行、改写结果各有候选行，环绕执行还进了未决问题（综合 L186）；改写声明只出现在角色表和场景里，没有对应的失效、需求方向、候选行或未决问题。按 P10“改变决策的答案”，它和环绕执行一样只在两个来源出现（OpenCode L144；Pi Agent L209），却没有得到同样的处理。另外 Pi Agent 笔记没有写明 `prepareLoadout` 由谁提供：L209 只说它“可改声明描述或隐藏声明”，L147 把“声明调整入口”记在扩展的类型文件里，L157 写 `AgentSession` 应用它。它是扩展提供的处理器、工具定义自带的字段还是会话配置，笔记里分不出来；综合把同一行同时引在装配配置方和扩展干预方两处。如果它不属于扩展，改写声明就只剩 OpenCode 一个来源。建议把这一点写成缺口，并在未决问题里给出改写声明的处置。
19. **“DeepSeek Harness 只有调研推断”不准确。** 原文（综合 L95）：“DeepSeek Harness 只有调研推断，L258”。同一份笔记有来源事实：L82（成功结果含规范 `value`、模型内容 `content` 和可选 `meta`，引 `contracts.ts`）、L182（进程内规范 `value` 不进入 Session 持久事件）、L212、L221（进程内结果持有 `value`，Session 的 `tool/result` 持有模型内容、错误和可选 meta）。L258 是对这些事实的设计效果所作的推断。本综合的共用领域模型“结果”一条也把“DeepSeek Harness 结果契约”列为来源事实，两处不一致。建议改引 L82、L221。
20. **嵌套调用的限定语和反例不够准确。** 综合 L117 与 L165 写“只有 Pi Agent 有证据且底层文件未读”。Pi Agent L211 写明未读的 `nested-tool-calls.ts` 影响的是“底层嵌套 ID 分配、记录上限及完整取消传播”；“走与模型调用相同的参数准备、schema 校验、before、execute、after 管线”的依据是已读的 `runToolCall` 和 `AgentSession` 嵌套组合（L122、L156、L211）。现在的写法会让读者以为校验与准入这一点本身缺证。候选行把 OpenCode L162 列为反例，但 L162 说的是嵌套路径不适用顶层 Durable 接管，与校验、准入无关，更像是“嵌套调用与顶层调用在恢复上不同”的线索。“只有 Pi Agent 有证据”这句排他陈述，我在其余四份笔记里没有找到反例；Claude Code L148 的阅读记录提到 Code Mode 的“权限和 hook 交界”，正文 L217 没有展开，可写成“有线索、未展开”。
21. **“结果不确定时只能到外部系统对账”标成了来源事实，措辞偏强。** 原文在综合 L100，列在“边界外的相关方（来源事实）”之下。所引各行支持前半句（取消和结果拒绝不能收回副作用）。后半句的“只能”没有哪一行直接说：DeepSeek Harness L174 写的是“先核查外部状态或询问用户”，Claude Code L339 的“外部对账”本身是调研推断，Claude Code L213 说的是只对只读或幂等调用自动重放一次。建议把后半句标为本质推导，或去掉“只能”。
22. **新增候选行里两处没有来源支持。** （1）综合 L162 的收益“减少一次模型往返”没有出处。Pi Agent L336 给出的用途是“兼容和授权填充”，且是调研推断。建议标为推导或改引。（2）综合 L163 写包装器替换信号或直接回答后“观察方能否看出没有来源事实”。DeepSeek Harness L172 写明只有包装器自己的计时器触发时才把结果替换为 `TOOL_TIMEOUT`，结果上是看得出来的；Claude Code L327 把 mod 直接伪造结果列为增加审查成本的代价。建议按来源分别写。同一行的排他陈述“Codex、OpenCode、Pi Agent 的已读范围只有执行前与执行后两个位置”，我在三份笔记里没有找到反例：Codex 的 `ToolOrchestrator`（L67）是核心编排，不是扩展点；Pi Agent 的扩展工具 wrapper 只适配执行上下文，拦截仍由核心 hooks 完成（L152）；OpenCode 的顺序是 before hook、decode、执行、settle、after hook（L205）。
23. **需求方向第 8 条可以补反例。** 综合 L146 所引三行属实（Codex L266、Claude Code L279、DeepSeek Harness L146），并标了本质推导。“改写前的一份仍可用于诊断”在结果一侧只有 Codex L266 一处正面证据，来源里有相反的做法没有列出：Pi Agent 的 after hook 替换 content 而不同时给 structuredContent 时会丢弃旧的 structuredContent（L221），structuredContent 不进入持久消息（L299）；Claude Code 的 mod 可以在事后隐瞒结果（L327）。参数一侧可以补 Pi Agent L297：transcript 保留模型原始参数，hooks 仍可改动实际执行的参数，正是综合 L134 那条失效的实例。
24. **未决问题和需求方向第 7 条有两处可以更准确。** （1）综合 L185 写“Claude Code 与 Pi Agent 的执行入口收到校验后的参数”，没有带上本综合别处已写的限定：Pi Agent 的扩展改参后不重新校验（L231），Claude Code 的输入可以在校验之后被完整替换（L260、L262、L279）。OpenCode 的 `execute.before` 在 decode 之前运行（L205），也属于同一个问题。（2）综合 L145 的调用标识只列了四个源码来源，没有说明 Claude Code 的情况。Claude Code L112 列出 `tool_use_id` 用于公开消息、hooks、权限事件、后台通知和遥测，没有写 handler 是否收到。建议像取消请求那样注明。
25. **角色的关系列有四处缺项。** （1）谁决定挂上哪些准入与干预处理器、按什么顺序或优先级生效，没有落到任何角色。来源有这项事实：Claude Code 的 mod、hooks、权限规则依次参与，管理配置会改变优先级（L147、L246、L262、L323）；Pi Agent 的 handler 按顺序执行（L231）；DeepSeek Harness 的包装链是核心扩展点（L232）。装配配置方的关系列只写了工具来源、可见集合和开关。（2）工具提供方的关系列写了它提供声明、执行入口和提示，没有写它交回结果和进度（Pi Agent L184 的 update 回调；OpenCode L148 的进度函数）。（3）审批方的关系列没有写改写调用参数，但对应方一列写了 Claude Code 的 allow 可修改输入，场景也写了“审批方改写调用参数”。（4）“工具提供方的接入形态”（综合 L108）没有列由扩展或 mod 注册的工具（Codex L182；Pi Agent L150、L151、L209；Claude Code L180、L257），而综合 L93 已经写了扩展“也可以同时是工具提供方”。
26. **图上的连线标注有三处少于表。** 图的 12 个节点与表的 12 行一一对应。出入在连线：准入裁决方和审批方指向 Tools 的线没有“改写后的调用参数”；工具提供方指向 Tools 的线没有“作者声明的提示”；Tools 指向事实记录方的线没有“声明变化”。
27. **几处引用可以换成更直接的行。** 事实记录方的 Claude Code L119 说的是 deferred call 留在 transcript，L283（消息、工具调用和结果写入会话 JSONL）更直接；综合 L95 的“读取消息流的宿主（Claude Code L216）”，L216 讲的是结果不是同一份事实和遥测，L243、L282 更直接；恢复方的 deferred call，L270 比 L215 直接；“取证缺口”第 1 条的“Claude Code 是宿主 callback”可以补上 PermissionRequest hook 也能替换输入（L279）。
28. **`evidence.md` 登记的扩展干预缺口没有带进综合的“证据缺口”。** `evidence.md` L30 写了三条：Codex 笔记没有写明 hook 由谁提供；OpenCode 只读了插件的公共 hook 形状；Claude Code 的 Hooks guide 未读、Mods reference 已排除。综合 L190 的“证据缺口”只写了 blob 缺失和没有运行验证。第一条在综合 L93 里有，后两条没有。P10 的结论依赖这些资料，建议补上。
29. **第二轮建议 14、16 还有两处没有处理。** 场景清单仍然没有远程执行；需求方向第 6 条（质量目标）仍然没有对应到角色。

### 已核对的引用

核对方式：Codex、DeepSeek Harness、OpenCode、Pi Agent 四份笔记在指定路径下通读全文，写结论前又重新打开了下表所列的行。Claude Code 笔记在指定路径下核对了 L85—L368 的全部非空行和 L370；L1—L84 以及 L369 之后（L370 除外）本轮没有核对，综合没有引用这些行。审查过程中有多次读取落到了指定输入之外的一个同名文件上，那些读取的内容没有作为核对依据；本节所有 Claude Code 行号和原文均以仓库内 `docs/research/implementations/claude-code/agent-tools.md` 的检索输出为准。

| 综合位置 | 实际核对的来源与行号 | 结果 |
| --- | --- | --- |
| 角色表：模型 | Codex L124、L128；DeepSeek Harness L140；OpenCode L132、L134；Pi Agent L186、L221；Claude Code L166、L169 | 成立 |
| 角色表：调用编排方 | Codex L124、L199、L219；DeepSeek Harness L134、L210、L214；OpenCode L132；Pi Agent L186；Claude Code L169、L267 | 成立 |
| 角色表：嵌套调用发起方 | OpenCode L148；Pi Agent L211、L292；Claude Code L217；Codex L51；DeepSeek Harness L22、L130 | 成立 |
| 角色表：取消发起方 | Codex L62、L148；DeepSeek Harness L170；OpenCode L156；Pi Agent L227；Claude Code L204 | 成立 |
| 角色表：工具提供方 | Codex L60、L62、L146；DeepSeek Harness L130、L134、L140、L170；OpenCode L148、L164；Pi Agent L184、L186；Claude Code L165、L178、L198 | 对应方成立；关系列缺项见建议 25 |
| 角色表：装配配置方 | Codex L132、L214；DeepSeek Harness L134、L136；OpenCode L142、L144、L162；Pi Agent L186、L209；Claude Code L110、L165 | 成立；关系列缺项见建议 25 |
| 角色表：准入裁决方 | Codex L150；DeepSeek Harness L146、L231；OpenCode L55、L146、L154；Pi Agent L106、L200、L231；Claude Code L168、L262 | 成立，见 B7 判定 |
| 角色表：审批方 | Codex L155、L235；DeepSeek Harness L181、L231；Claude Code L194、L263；OpenCode L154；Pi Agent L242 | 成立；关系列缺项见建议 25 |
| 角色表：扩展干预方 | Codex L150、L266；DeepSeek Harness L172、L212、L232、L235；OpenCode L144、L146；Pi Agent L106、L147、L157、L209、L231；Claude Code L200、L261 | 所列行为均有来源；Pi Agent `prepareLoadout` 的主体笔记未写明，见建议 18 |
| 角色表：事件观察方 | Codex L181；DeepSeek Harness L161、L214；OpenCode L158、L231；Pi Agent L215、L221；Claude Code L186、L216 | 成立 |
| 角色表：事实记录方 | Codex L158、L199、L219；DeepSeek Harness L134、L206；OpenCode L132、L158；Pi Agent L215、L244；Claude Code L119、L283 | 成立；Claude Code 的行偏弱，见建议 27 |
| 角色表：恢复方 | DeepSeek Harness L174；OpenCode L160、L162；Claude Code L206、L215、L270；Codex L158；Pi Agent L244 | 成立 |
| 图与表 | 图的 12 个节点、23 条连线对照表的 12 行 | 节点与行一一对应；连线标注见建议 26 |
| 背后的主体 | Claude Code L115、L116、L243；Pi Agent L106、L186；OpenCode L55、L105、L146；DeepSeek Harness L83、L172、L232；Codex 全文检索“hook”“扩展” | 成立，见 B5 判定 |
| 结果有多个视图 | Codex L64；OpenCode L134；Pi Agent L221、L292；Claude Code L216、L243、L282；DeepSeek Harness L82、L182、L212、L221、L258 | 结论成立；“DeepSeek Harness 只有调研推断”不准确，见建议 19；Claude Code 的行偏弱，见建议 27 |
| 边界外：模型服务 | Codex L59、L122；OpenCode L136；Claude Code L172；DeepSeek Harness L22、L136；Pi Agent L188 | 成立，与 `direction.md` L16 一致 |
| 边界外：外部系统 | Codex L223、L267；DeepSeek Harness L174、L222；OpenCode L156、L164；Pi Agent L227；Claude Code L204、L213、L339 | 前半句成立；后半句见建议 21 |
| 未归为角色的条目 | Claude Code L198 | 成立 |
| 取证缺口：审批决定由谁作出 | Codex L155、L235；DeepSeek Harness L181；Claude Code L243、L263、L279；OpenCode L154；Pi Agent L242 | 成立；见建议 27 |
| 取证缺口：沙箱 | Codex L38、L67、L154、L183；Claude Code L97；Pi Agent L231；DeepSeek Harness 与 OpenCode 全文检索“沙箱”“sandbox” | 成立，见 B6 判定 |
| 取证缺口：接入形态 | Codex L47、L156、L203、L207；Claude Code L172、L212、L244、L348；DeepSeek Harness L22、L136、L183；Pi Agent L188；OpenCode L77 | 成立；缺扩展注册的工具，见建议 25 |
| 场景：长时间运行的调用 | OpenCode L160、L162；Claude Code L212 | 成立 |
| 场景：嵌套调用 | Pi Agent L122、L156、L211、L292；OpenCode L148、L162；Claude Code L148、L217 | 排他陈述没有找到反例；限定语见建议 20 |
| 失效：参数改写后记录与执行不一致 | Claude Code L279；Pi Agent L297 | 成立 |
| 失效：结果被改写或拒绝 | Codex L150、L266；Claude Code L200 | 成立 |
| 需求方向第 1 条 | Codex L130、L214；OpenCode L144、L241、L259；Pi Agent L104、L105、L209；Claude Code L109、L110、L166、L184 | 后半句没有证据链接，含义未定，见建议 17 |
| 需求方向第 2—6 条 | 对照 `questions.md` P03—P09 与角色表 | 已改用角色名称；第 6 条没有角色，见建议 29 |
| 需求方向第 7 条 | Codex L62；DeepSeek Harness L130、L170；OpenCode L148、L156；Pi Agent L184；Claude Code L112、L348 | 成立，见 B8 判定；Claude Code 的调用标识见建议 24 |
| 需求方向第 8 条 | Codex L266；Claude Code L279；DeepSeek Harness L146；反向核对 Pi Agent L221、L297、L299，Claude Code L281、L327 | 所引三行属实，已标本质推导；反例见建议 23 |
| 候选：执行前的决定可附带改写后的调用参数 | OpenCode L146、L205；Pi Agent L231、L336；Claude Code L262、L263；DeepSeek Harness L146 | 证据与反例属实；收益见建议 22 |
| 候选：环绕执行的包装链 | DeepSeek Harness L172、L232、L234；Claude Code L261、L327；Codex L60、L67、L150、L196；OpenCode L146、L205；Pi Agent L146、L152、L200、L285 | 证据属实；排他陈述没有找到反例；见建议 22 |
| 候选：执行后改写模型可见结果 | Codex L150、L266；DeepSeek Harness L212、L235；OpenCode L146；Pi Agent L231；Claude Code L200 | 成立 |
| 候选：嵌套调用经过相同的校验和准入 | Pi Agent L211、L292；OpenCode L162 | 证据属实；反例与限定语见建议 20 |
| 未决问题：参数由谁校验 | Claude Code L178；Pi Agent L199；Codex L136、L230；DeepSeek Harness L144；OpenCode L140、L205 | 五处属实，见 B8 判定；限定见建议 24 |
| 未决问题：环绕执行 | DeepSeek Harness L172、L232；Claude Code L261；`questions.md` P10 | 成立 |
| 追踪与范围 | `questions.md` P01—P10 与修订记录；`direction.md` L15、L16、L26；`evidence.md` L27—L31 | P01—P10 的陈述与 `questions.md` 一致；“已决定的边界”与 `direction.md` 一致；P10 的改写声明环节见建议 18；缺口见建议 28 |

角色完整性：对照四份通读的笔记和 Claude Code 笔记已核对的范围，没有发现表外完全未提及的一方。找到的是关系列的缺项（建议 25）和一处主体不明的归类（建议 18）。

### 本轮计数

- 新增阻断项：0
- B5—B9 闭环：已解决 5（B5、B6、B7、B8、B9），部分解决 0，未解决 0
- 建议项总数：13（17—29）

---

## 第四轮审查：建议项 17—29 修订后的复核（synthesis 第 6 版）

> 审查对象：`synthesis.md` 第 6 版（冻结），只核对第 6 版相对第 5 版的改动，以及改动是否引入新问题。依据：`docs/WORKFLOW.md` 的六类审查阻断项、综合与证伪审查两行 rubric，对照 `direction.md`、`questions.md`、`evidence.md` 和五份来源笔记。下文“综合 L”指 `synthesis.md` 第 6 版的行号，其余 L 行号指 `docs/research/implementations/<来源>/agent-tools.md`；Claude Code 只使用仓库内 `docs/research/implementations/claude-code/agent-tools.md` 的行号。只列问题，不修改正文。本节是人工逐行核对的结果，不代表任何工具对语义的自动通过。

### 建议项 17—29 处理判定

17. **已处理。** 综合 L141 已把“如实反映”改写成“模型可见声明可以小于装配配置方配置或注册的集合（延迟曝光、隐藏、tool search、扩展改写声明）……未进入模型的工具、被改写或丢弃的声明对装配配置方或调用编排方可观察”，并补了四组来源事实行号（Codex L130、L214；Claude Code L109、L166、L184；Pi L104、L105、L209；OpenCode L144、L241、L259）。新措辞的歧义和一处证据类型误标见本轮建议 30—33。
18. **已处理。** 扩展干预方一行注明“Pi Agent `prepareLoadout` 可改声明描述或隐藏声明（L209），由谁提供笔记未写明，见‘取证缺口’”（综合 L88）；取证缺口补“Pi Agent 的 `prepareLoadout` 由谁提供（扩展、工具定义字段还是会话配置）笔记分不出来（L147、L157、L209）”（综合 L108）；未决问题新增“改写声明：只有 OpenCode 的请求 hook 明确提供（L144）；Pi Agent `prepareLoadout` 的提供主体笔记未写明（L209）。按 P10‘改变决策的答案’，改写声明暂不写成承诺，列为未决”（综合 L189）。与未决问题的条件关系见本轮建议 32。
19. **已处理。** 综合 L95 已改为“DeepSeek Harness 进程内结果持有规范 `value`，Session 持久事件只保存模型内容、错误和可选 meta，L82、L182、L221”，与 DeepSeek Harness 笔记 L82、L182、L221 一致。
20. **已处理。** 综合 L118 改为“`runToolCall` 走与模型调用相同的参数准备、schema 校验、before、execute、after 管线（L122、L156、L211）；未读的底层文件影响的是嵌套 ID 分配、记录上限与完整取消传播（L211）”，并写 Claude Code Code Mode“有线索、未展开”（L148、L217）；综合 L167 把 OpenCode L162 改称“恢复上的差异，不是校验或准入的反例”。
21. **已处理。** 综合 L100 已删去“只能”，改为“DeepSeek Harness 要求先核查外部状态或询问用户（L174），Claude Code 只允许对只读或幂等调用自动重放一次（L213）；对账由调用方或工具提供方承担是本质推导”，与所引两行一致。
22. **已处理。** 综合 L164 的收益改标“本质推导；Pi Agent L336 把可改参的用途写为兼容和授权填充，属调研推断”；综合 L165 的代价改为“DeepSeek Harness 只在自身计时器触发时把结果替换为 `TOOL_TIMEOUT`（L172），Claude Code 的 mod 可直接伪造结果或在事后隐瞒结果（L261、L327）”，并保留三来源排他陈述。
23. **已处理。** 综合 L148 补入 Pi Agent after hook 丢弃旧 `structuredContent`（L221）、`structuredContent` 不进入持久消息（L299）、Claude Code mod 事后隐瞒结果（L327）三个反例，以及参数一侧的 Pi Agent L297。
24. **已处理。** 综合 L187 补上 Pi Agent 改参后不重新校验（L231）、Claude Code 输入可在校验后被完整替换（L260、L262、L279）、OpenCode `execute.before` 在 decode 之前（L205）；综合 L147 注明 Claude Code 的 `tool_use_id` 未写 handler 是否收到（L112）。L260 作为“完整替换”的引文偏弱，见本轮建议 34。
25. **已处理。** 综合 L85 装配配置方关系列加入“挂上哪些准入与干预处理器及其顺序或优先级”，并补 Pi Agent L231、DeepSeek Harness L232、Claude Code L147、L246、L323；综合 L84 工具提供方关系列加入“交回结果和进度”；综合 L87 审批方关系列加入“部分来源允许随审批决定改写调用参数”；综合 L109 接入形态补“由扩展或 mod 注册的工具”（Codex L182；Pi L150、L151、L209；Claude Code L180、L257）。图未同步与引文缺口见本轮建议 35、36、37。
26. **已处理。** 综合 L63、L65 的准入裁决方与审批方连线加入“改写后的参数”；综合 L59 工具提供方连线加入“提示”；综合 L69 Tools 指向事实记录方的连线加入“声明变化”。新增表项与图未同步见本轮建议 35。
27. **已处理。** 事实记录方的 Claude Code 改引 L283（综合 L90）；结果多视图的 Claude Code 改引 L243、L282（综合 L95）；恢复方补 L270（综合 L91）；PermissionRequest 替换输入已写入审批方一行（综合 L87，L279）。取证缺口第 1 条本身仍未写 L279，但不影响该条“审批决定由谁作出”的结论。
28. **已处理。** 综合 L108 新增“扩展干预的资料范围：OpenCode 只读了插件的公共 hook 形状（L55）；Claude Code 的 Hooks guide 未读、Mods reference 已排除；Pi Agent 的 `prepareLoadout` 由谁提供……（L147、L157、L209）”，与 `evidence.md` L30 一致。
29. **已处理。** 综合 L119 新增“远程执行的调用：工具由远程协议服务端执行，本地取消与结果保证不直接适用（Claude Code L172、L212；Codex L207；其余来源未读，见‘取证缺口’）（P06、P07）”；综合 L146 需求方向第 6 条已改用“工具提供方、调用编排方、装配配置方”。

### 新增阻断项

无。

说明：本轮改动中，综合 L141 把 OpenCode L259 的“需要可观察性”列在“来源事实”之下，属于把来源笔记中的调研推断标成来源事实（OpenCode 笔记在“代价、替代路径与边界”一节写明“以下为调研推断”）；该句同时与综合 L189“改写声明暂不写成承诺”、综合 L190“哪些差异需要可观察”存在条件关系未写明的问题。按第三轮对建议 21 的先例（推导标成来源事实、方向不因此变假），这两处按建议项处理，未达到“确定成立”的阻断条件。其余改动逐条核对来源行号，未发现与来源矛盾或范围虚报。

### 建议项

30. **综合 L141 把 OpenCode 的调研推断放在“来源事实”下，且观察对象与来源不同。** 原文：“来源事实：…… OpenCode 请求 hook 可改名，新定义被静默丢弃需要可观察性（L144、L241、L259）”。OpenCode 笔记 L144、L241 是来源事实（重命名仍执行原工具、无法映射的新定义被丢弃、新定义不能凭空获得执行器）；L259 位于“以下为调研推断”之下：“新定义被静默丢弃也要求可观察性，否则扩展作者可能误以为它已经可执行。”一是“需要可观察性”是笔记自己的调研推断，不是来源事实；二是 L259 的观察对象是“扩展作者”，综合写成“装配配置方或调用编排方”。建议把“新定义被丢弃”留在来源事实、把“需要可观察性”移到本质推导，并说明观察对象为何是装配配置方或调用编排方而不是扩展作者。
31. **综合 L141“可见集合与实际可调用集合须出自同一份声明”含义未定，且可能与“可以小于”及所引来源的读法冲突。** 若“同一份声明”指同一个声明对象，前半句“模型可见声明可以小于装配配置方配置或注册的集合”和 Pi Agent“callable 还包括可由 codemode 或 deferred 路径调用的集合”（L104）都表明可见集合可以小于可调用集合；若指同一来源，Codex“每次 Step 可覆盖模型声明，但不写回共享执行器”（L214）说明模型声明与共享执行器来自不同层，OpenCode 的 hook 改写在请求内生成新 definitions 再映射回原工具（L144）。这条是问题域承诺，不是来源事实，但现在的措辞可以被读成“可见声明与执行声明必须逐一相同”，与本综合 L141 自己列出的延迟曝光、隐藏、tool search、改写声明相冲突。建议改成外部可观察表述，例如“模型看到的声明与调用时用于校验和准入的声明一致；不一致时调用被拒绝或差异可观察”，并说明延迟曝光、隐藏、codemode/deferred 调用如何满足这一表述。
32. **综合 L141 的“扩展改写声明”“被改写……的声明可观察”与综合 L189、L190 的条件关系没有写明。** 综合 L189 写“改写声明暂不写成承诺，列为未决”，综合 L190 问“改写后的声明若与装配配置方配置的集合不同，哪些差异需要可观察（隐藏、延迟曝光、改写、丢弃）”；综合 L141 却已把“被改写或丢弃的声明对装配配置方或调用编排方可观察”写成问题域承诺，并把“扩展改写声明”列为可见集合小于配置集合的示例。按 P10“改变决策的答案”，是否把改写声明写成承诺仍开放，这条承诺在改写声明被排除时会变成无前提的要求；在保留时又先于 P10 决定了“可观察”这一部分。建议改成条件句（若首版允许改写声明，则……），并把 L190 的问题收敛为“以何种粒度、向谁可观察”，避免与 L141 重复或矛盾。另“扩展改写声明”不必然使可见集合变小（OpenCode 的改名只改名称和描述，L144），建议不放在“可以小于”的括号里。
33. **综合 L141“Pi Agent callable 集合大于 active 集合”的表述不准确。** Pi Agent 笔记 L104 写“active 是向模型声明的集合，callable 还包括可由 codemode 或 deferred 路径调用的集合，registered 是注册表全集”，是包含关系，callable 等于 active（没有 codemode/deferred 工具时）或大于 active；而且论证“模型可见声明可以小于装配配置方配置或注册的集合”应当引 registered 与 active 的关系，callable 只是中间集合。建议改为“Pi Agent 的 callable 包含 active 及 codemode/deferred 工具，registered 是注册表全集（L104）”。
34. **综合 L187 用 Claude Code L260 支持“输入可在校验之后被完整替换”不准确。** L260 是端到端流程第 4 步“执行前解析”，写的是未知名称、无效 schema 或工具特定校验失败直接形成 `tool_use_error`，不涉及替换输入；支持这句话的是 L262（PreToolUse 用 `updatedInput` 完整替换输入）和 L279（PreToolUse、PermissionRequest 或 `canUseTool` 可完整替换输入，后续权限检查使用修改后的值）。建议删去 L260，或换成 L279。
35. **综合第 6 版新增的两项表内容没有上图。** 表 L84 工具提供方的关系列新增“交回结果和进度”，图上 L59 只有“P -- 声明、执行入口与提示 --> T”，没有从工具提供方回到 Tools 的结果和进度连线；表 L85 装配配置方的关系列新增“挂上哪些准入与干预处理器及其顺序或优先级”，图上 L61 只有“A -- 工具来源、可见集合、开关 --> T”，没有装配配置方到准入裁决方、审批方或扩展干预方的连线。建议补线并标注，或在表里注明这两项只作关系描述、不单独画线。
36. **综合 L84 工具提供方关系列新增的“作者声明的提示（可否并行、可否重复执行、超时预算）”和“交回结果和进度”在所引行里没有覆盖全部来源。** Codex 所引 L60、L62、L146 不含并行或重试声明（并行能力在 L144、L166），Claude Code 所引 L165、L178、L198 不含注解（`readOnlyHint`、`idempotentHint` 等在 L118、L210）；DeepSeek Harness L180 写明“本范围没有独立的进度事件或部分规范输出协议”，关系列写“交回结果和进度”时未注明该来源只有结果。建议补 Codex L144、L166 与 Claude Code L118、L210，并在进度处注明 DeepSeek Harness 的边界。
37. **综合 L109 把 Codex `ExtensionToolAdapter` 列入“由扩展或 mod 注册的工具”，比来源笔记强。** Codex 笔记 L182 只写“各 handler、DynamicToolHandler、McpHandler、ExtensionToolAdapter……把请求交给客户端、MCP、扩展执行器”，L90（R14）写“扩展执行器适配、payload 类型兼容、历史和环境传递”，没有写扩展注册工具或注册主体。建议改为“扩展执行器提供的工具（Codex `ExtensionToolAdapter`，L182；注册方笔记未写明）”，与综合 L93 的“Codex 笔记没有写明 hook 由谁提供”保持一致。
38. **综合 L119 场景“其余来源未读”对 OpenCode 不准确。** OpenCode 笔记 L77 把“完整 MCP、权限产品、UI 和部署资料”登记为“排除”，不是未读；DeepSeek Harness L183 是未读远程分发，Pi Agent L188 是不作 MCP 服务端生命周期结论。综合 L109 的取证缺口已经分别写明这三种状态，建议 L119 与之一致，写“其余来源的覆盖状态见‘取证缺口’”。
39. **综合 L141 的“可预测的声明与可见工具集合”和“可观察”没有判定方式。** 这与第二轮建议 4 对“足够”的处理同类：方向性表述可以保留，但“可预测”“可观察”指哪些信息（例如未进入模型的工具、改写或丢弃的声明、延迟曝光的原因）没有说明，进入需求基线时无法按四项检验写出外部可观察结果。建议在未决问题或需求方向里注明“具体可观察内容在需求基线中明确”，或在 L141 直接写出可观察项。

### 已核对的引用

核对方式：Codex、DeepSeek Harness、OpenCode、Pi Agent 四份笔记在指定路径下通读全文；Claude Code 笔记在指定路径 `docs/research/implementations/claude-code/agent-tools.md` 下通读全文（L1—L454）。写结论前重新打开了下表所列的行。本轮没有读取其他同名副本。

| 综合位置 | 实际核对的来源与行号 | 结果 |
| --- | --- | --- |
| 需求方向第 1 条（L141） | Codex L130、L214；Claude Code L109、L166、L184；Pi Agent L104、L105、L209；OpenCode L144、L241、L259 | 所引事实成立；L259 是调研推断，见建议 30；措辞见建议 31—33、39 |
| 角色表：工具提供方（L84） | Codex L60、L62、L146；DeepSeek Harness L130、L134、L140、L170；OpenCode L148、L164；Pi Agent L184、L186；Claude Code L165、L178、L198 | 对应方成立；提示与进度的证据缺口见建议 36；图未同步见建议 35 |
| 角色表：装配配置方（L85） | Codex L132、L214；DeepSeek Harness L134、L136、L232；OpenCode L142、L144、L162；Pi Agent L186、L209、L231；Claude Code L110、L165、L147、L246、L323 | 成立；图未同步见建议 35 |
| 角色表：准入裁决方（L86） | Codex L150；DeepSeek Harness L146、L231；OpenCode L55、L146、L154；Pi Agent L106、L200、L231；Claude Code L168、L262 | 成立 |
| 角色表：审批方（L87） | Codex L155、L235；DeepSeek Harness L181、L231；Claude Code L194、L263、L279；OpenCode L154；Pi Agent L242 | 成立 |
| 角色表：扩展干预方（L88） | Codex L150、L266；DeepSeek Harness L212、L235、L172、L232；OpenCode L144、L146；Pi Agent L106、L209、L231；Claude Code L200、L261 | 成立；`prepareLoadout` 主体缺口与取证缺口一致 |
| 角色表：事实记录方（L90） | Codex L158、L199、L219；DeepSeek Harness L134、L206；OpenCode L132、L158；Pi Agent L215、L244；Claude Code L283 | 成立 |
| 角色表：恢复方（L91） | DeepSeek Harness L174；OpenCode L160、L162；Claude Code L206、L270；Codex L158；Pi Agent L244 | 成立 |
| 背后的主体（L93） | Claude Code L115、L116、L243；Pi Agent L106、L186；OpenCode L55；DeepSeek Harness L172、L232 | 成立 |
| 结果有多个视图（L95） | Codex L64；OpenCode L134；Pi Agent L221、L292；Claude Code L243、L282、L283；DeepSeek Harness L82、L182、L221 | 成立 |
| 边界外：外部系统（L100） | Codex L223、L267；DeepSeek Harness L174、L222；OpenCode L156、L164；Pi Agent L227；Claude Code L204、L213 | 成立，后半句已标本质推导 |
| 取证缺口（L106—L109） | Codex L155、L235、L67、L154、L182、L47、L156、L203、L207；DeepSeek Harness L181、L22、L136、L183；Claude Code L243、L263、L97、L172、L212、L244、L348、L180、L257；OpenCode L154、L55、L77；Pi Agent L242、L231、L147、L157、L209、L150、L151、L188 | 成立 |
| 场景：嵌套调用（L118） | Pi Agent L122、L156、L211；Claude Code L148、L217 | 成立 |
| 场景：远程执行（L119） | Claude Code L172、L212；Codex L207；DeepSeek Harness L183；Pi Agent L188；OpenCode L77 | 成立；“其余来源未读”见建议 38 |
| 需求方向第 7 条（L147） | Codex L62；DeepSeek Harness L130、L170；OpenCode L148、L156；Pi Agent L184；Claude Code L112、L348 | 成立 |
| 需求方向第 8 条（L148） | Codex L266；Claude Code L279、L327；DeepSeek Harness L146；Pi Agent L221、L297、L299 | 成立 |
| 候选：执行前的决定（L164） | OpenCode L146；Pi Agent L231、L336；Claude Code L262、L263；DeepSeek Harness L146 | 成立 |
| 候选：环绕执行的包装链（L165） | DeepSeek Harness L172、L232；Claude Code L261、L327；Codex L67；Pi Agent L152；OpenCode L205 | 成立 |
| 候选：嵌套调用（L167） | Pi Agent L122、L156、L211、L292；OpenCode L162 | 成立 |
| 未决问题（L187—L190） | Claude Code L178、L260、L262、L279、L112；Pi Agent L199、L231、L209；OpenCode L205、L140、L144；Codex L136；DeepSeek Harness L144、L172、L232；Claude Code L261 | 成立；L260 偏弱见建议 34；L189—L190 与 L141 的关系见建议 32 |
| 图（L28—L74） | 对照角色表 12 行与 12 个节点 | 第 6 版表内新增两项未上图，见建议 35 |

### 本轮计数

- 新增阻断项：0
- 建议项 17—29 处理：已处理 13（17—29），部分处理 0，未处理 0
- 建议项总数：10（30—39）

---

## 第五轮审查：交互方合并为 8 个角色（synthesis 第 7 版）

> 审查对象：`synthesis.md` 第 7 版（冻结）。范围：“交互方与场景”的图、角色表与图下说明，以及全文对合并后角色名称的引用（“失效与后果”“需求方向”“场景”“追踪与未决问题”）。第 6 版原文不在本轮输入内，旧 12 个角色到新 8 个角色的覆盖，按第四轮审查“已核对的引用”记录的旧角色行号清单对照第 7 版核对。依据：`docs/WORKFLOW.md` 的六类审查阻断项、综合与证伪审查两行 rubric，对照五份来源笔记。下文“综合 L”指 `synthesis.md` 第 7 版的行号，其余 L 行号指 `docs/research/implementations/<来源>/agent-tools.md`；Claude Code 只使用仓库内 `docs/research/implementations/claude-code/agent-tools.md` 的行号。只列问题，不修改正文。本节是人工逐行核对的结果，不代表任何工具对语义的自动通过。

### 新增阻断项

无。

说明：第 7 版的合并把旧 12 个角色归并为 8 个（调用发起方 = 调用编排方 + 嵌套调用发起方 + 取消发起方；裁决方 = 准入裁决方 + 审批方；观察与记录方 = 事件观察方 + 事实记录方；模型、工具提供方、装配配置方、扩展干预方、恢复方不变）。逐项核对后，旧角色的全部行号、对应方和限定（嵌套调用的缺口、审批的缺口、Durable 接管、接收方未写明、`prepareLoadout` 主体未写明等）都能在第 7 版定位，没有发现结论无证据、证据与结论矛盾、范围虚报、问题前提不成立、方案冒充需求或需求夹带机制的新问题。图的方向和标签不一致按 rubric“图表”列建议项；第四轮已列为建议项的问题不因本轮未改而升级。

### 建议项

40. **图：裁决方连线方向与标签相反，恢复方标签混了两个方向。** 综合 L29—L33 中裁决方上方是向上箭头（Tools→裁决方），标签“决定、改写后的参数”却是表内裁决方交给 Tools 的内容（综合 L54）；表内裁决方先“得到待执行的调用”，再给出决定。恢复方（综合 L29—L33）的箭头也向上，标签“遗留调用的事实”是 Tools→恢复方，“补写终态、接管”是恢复方→Tools（综合 L57）。建议改为双向箭头，或按方向分别标注。
41. **图：重画后丢了“声明变化”，表内若干关系也仍未上图。** 第 6 版已按第三轮建议 26 在 Tools 指向事实记录方的线加入“声明变化”（第四轮建议 26 判定已处理）；第 7 版综合 L32 只写“事件、进度、调用与结果事实”，表内综合 L56 仍写“部分来源还有声明变化”。第四轮建议 35 的两项（工具提供方“交回结果和进度”、装配配置方“挂上哪些准入与干预处理器及其顺序或优先级”）仍未上图；另外图中工具提供方只有向上箭头，没有 Tools 交给它的参数、调用标识和取消请求（综合 L52）；扩展干预方只有 Tools 指向它的线，没有改写回写；模型只在综合 L45 的文字中出现，未画与调用发起方的箭头。
42. **图标签“进度”对 Codex 与 DeepSeek Harness 没有来源事实。** 综合 L32 写“事件、进度、调用与结果事实”，但 DeepSeek Harness L180 明确“本范围没有独立的进度事件或部分规范输出协议”，Codex L82、L181 只记录 start、finish、abort 终态通知；表内观察与记录方的对应方（综合 L56）也没有给这两个来源列进度。角色关系列（综合 L56）的“进度”是跨来源归并，建议图标签加“部分来源”，或图下注明以表内对应方为准。
43. **场景与图的“改写调用参数”缺少表内的“部分来源”限定。** 综合 L81 写“裁决方改写调用参数”，综合 L32 图标签写“改写后的参数”；表内综合 L54 写“部分来源允许随决定改写调用参数”，并注明 DeepSeek Harness“不能改写参数”（L146、L231）。建议在场景和图标签带上限定，或写明“部分来源”。
44. **调用发起方关系列首句与“取消请求”形态不对应。** 综合 L51 关系列写“提交调用并请求取消，得到声明、结果和终态。有三种形态：……取消请求（得到调用的终态）”。取消请求不提交调用，建议改为“提交调用或请求取消”。同格“模型编排（取得模型可见声明……）”与对应方列“DeepSeek Harness……接收声明的是 Context/SystemPrompt”一致，可在此处同样点明接收声明的不总是 Loop。
45. **“调用方”“提交调用的一方”“读者”仍是泛称。** 综合 L15、L91、L100、L101、L125—L127、L135 使用这些泛称，而综合 L26 写明需求基线的“适用对象”使用角色名称。这些位置不在需求方向，暂不构成不一致；若需求基线会引用“失效与后果”，建议统一为“调用发起方”等角色名，或在节首说明“调用方”是泛称。
46. **裁决方 Codex 审批对应方漏了 hook。** 综合 L54 写“Codex 作出审批决定的一方，审批来源区分用户与自动 review”，而 Codex L235 写“区分用户、hook、自动 review”，L155 写“hook 拒绝优先……同时保留审批来源”。若有意把 hook 放在准入裁决（L150），建议在审批一处注明 hook 也是审批来源之一、只是归入准入裁决范围，避免读者以为 hook 不参与审批。
47. **需求方向第 1 条的可观察对象现在是更宽的角色，第四轮建议 30—39 的段落第 7 版未实质改动。** 综合 L107 把“调用编排方”改为“调用发起方”，该角色含模型编排、嵌套调用和取消请求三种形态；若原意仍是模型编排形态，建议写成“调用发起方（模型编排形态）”。第四轮建议 30—33、34、36—39 对应的段落第 7 版只改了角色名称，建议状态不变：L153 仍含 L260；L85 仍写“其余来源未读”；综合 L52 的工具提供方行仍缺 Codex L144、L166 与 Claude Code L118、L210 的提示证据；L75 仍把 Codex `ExtensionToolAdapter` 列为扩展注册的工具；L107 仍把 OpenCode L259 的调研推断列在“来源事实”下。
48. **取证缺口对 Hooks guide 的用词与笔记登记不同。** 综合 L74 写“Claude Code 的 Hooks guide 未读、Mods reference 已排除”；Claude Code 笔记 L83 把 Hooks guide 登记为“排除”，L89 把 Mods reference 登记为“排除”。两者都没有读正文，但建议统一写成“已排除未读”，与笔记的处置词一致。

### 已核对的引用

核对方式：Codex、DeepSeek Harness、OpenCode、Pi Agent、Claude Code 五份笔记在指定路径下通读全文，写结论前重新打开下表所列的行。第 6 版原文不在本轮输入内，旧角色到新角色的覆盖按第四轮审查“已核对的引用”中记录的 v6 行号清单逐项对照第 7 版；该清单之外没有可用的 v6 原文，因此不能排除第 6 版存在清单未记录的表述在本版被改写。审查过程中没有读取其他同名副本。

| 第 7 版位置 | 实际核对的来源与行号 | 结果 |
| --- | --- | --- |
| 角色表：模型（L50） | Codex L124、L128；DeepSeek Harness L140；OpenCode L132、L134；Pi Agent L186、L221；Claude Code L166、L169 | 与第 6 版行号一致；对应方成立 |
| 角色表：调用发起方·模型编排（L51） | Codex L124、L199、L219；DeepSeek Harness L134、L210、L214；OpenCode L132；Pi Agent L186；Claude Code L169、L267 | 与第 6 版调用编排方行号一致；并行上限与 Context/SystemPrompt 接收声明属实（DeepSeek L134、L210） |
| 角色表：调用发起方·嵌套（L51） | OpenCode L148；Pi Agent L211、L292；Claude Code L217；Codex L51；DeepSeek Harness L22、L130 | 与第 6 版一致；缺口限定（Codex 已排除未读、DeepSeek 有线索未展开、Claude Code 实验性）保留 |
| 角色表：调用发起方·取消（L51） | Codex L62、L148；DeepSeek Harness L170；OpenCode L156；Pi Agent L227；Claude Code L204 | 与第 6 版一致；Pi 调用方未命名保留 |
| 角色表：工具提供方（L52） | Codex L60、L62、L146；DeepSeek Harness L130、L134、L140、L170；OpenCode L148、L164；Pi Agent L184、L186；Claude Code L165、L178、L198 | 未改；对应方成立 |
| 角色表：装配配置方（L53） | Codex L132、L214；DeepSeek Harness L134、L136、L232；OpenCode L142、L144、L162；Pi Agent L186、L209、L231；Claude Code L110、L165、L147、L246、L323 | 未改；处理器顺序两项属实 |
| 角色表：裁决方·准入裁决（L54） | Codex L150；DeepSeek Harness L146、L231；OpenCode L55、L146、L154；Pi Agent L106、L200、L231；Claude Code L168、L262 | 与第 6 版准入裁决方一致；不能改写参数、改后不重校验等限定保留 |
| 角色表：裁决方·审批（L54） | Codex L155、L235；DeepSeek Harness L181、L231；Claude Code L194、L263、L279；OpenCode L154；Pi Agent L242 | 与第 6 版审批方一致；OpenCode 与 Pi 的缺口保留；Codex 审批来源措辞见建议 46 |
| 角色表：扩展干预方（L55） | Codex L150、L266；DeepSeek Harness L172、L212、L232、L235；OpenCode L144、L146；Pi Agent L106、L209、L231；Claude Code L200、L261 | 未改；三类改写与 `prepareLoadout` 主体缺口保留 |
| 角色表：观察与记录方·事件观察（L56） | Codex L181；DeepSeek Harness L161、L214；OpenCode L158、L231；Pi Agent L215、L221；Claude Code L186、L216 | 与第 6 版事件观察方一致；接收方未写明保留 |
| 角色表：观察与记录方·事实记录（L56） | Codex L158、L199、L219；DeepSeek Harness L134、L206；OpenCode L132、L158；Pi Agent L215、L244；Claude Code L283 | 与第 6 版事实记录方一致；声明变化标注保留 |
| 角色表：恢复方（L57） | DeepSeek Harness L174；OpenCode L160、L162；Claude Code L206、L270；Codex L158；Pi Agent L244 | 未改；Durable 接管与两个来源的无证据说明保留 |
| 图（L28—L46） | 对照角色表 8 行 | 8 个角色均出现；方向与标签见建议 40—42 |
| 图下说明：背后的主体（L59） | Claude Code L115、L116、L243；Pi Agent L106、L186；OpenCode L55；DeepSeek Harness L172、L232 | “上表两个角色”与合并后的裁决方、扩展干预方对应，成立 |
| 图下说明：结果多视图（L61） | Codex L64；OpenCode L134；Pi Agent L221、L292；Claude Code L243、L282、L283；DeepSeek Harness L82、L182、L221 | 未改；“工具内嵌套调用”归入调用发起方后不设独立角色，成立 |
| 边界外相关方（L65—L66） | Codex L59、L122、L223、L267；OpenCode L136、L156、L164；Claude Code L172、L204、L213；DeepSeek Harness L22、L174、L222；Pi Agent L188、L227 | L66 的“调用发起方”替换了泛称，成立 |
| 取证缺口（L72—L75） | Codex L155、L235、L67、L154、L182、L47、L156、L203、L207；DeepSeek Harness L181、L22、L136、L183；Claude Code L243、L263、L97、L172、L212、L244、L348、L180、L257；OpenCode L154、L55、L77；Pi Agent L242、L231、L147、L157、L209、L150、L151、L188 | L72 的“裁决方中的审批决定”与合并一致；L74 用词见建议 48 |
| 场景（L79—L87） | 角色表 8 行与 P01—P10 | 已用合并后角色名；L81 限定见建议 43 |
| 失效与后果（L95—L103） | 角色表与 L100、L101 | 无旧角色名；泛称见建议 45 |
| 需求方向（L107—L114） | 角色表；Codex L62、L130、L214、L266；DeepSeek Harness L130、L146、L170；OpenCode L144、L148、L156、L241、L259；Pi Agent L104、L105、L184、L209、L221、L297、L299；Claude Code L109、L112、L166、L184、L279、L327、L348 | 角色名已替换；L107 见建议 47，其余证据与第 6 版一致 |
| 追踪与未决问题（L148—L160） | 角色表；L153 工具提供方、L156 装配配置方、L158 P08/P09 | 无旧角色名，指代清楚 |
| 全文旧角色名检索 | 调用编排方、嵌套调用发起方、取消发起方、准入裁决方、审批方、事件观察方、事实记录方 | 零命中；“准入裁决”“审批”“事件观察”“事实记录”只作为裁决方、观察与记录方的范围标签出现 |

角色完整性：旧 12 个角色的对应方与行号在第 7 版中均能定位；未发现合并时丢行号、丢对应方或丢限定。找到的是图的标签与方向（建议 40—42）、限定词与措辞（建议 43—48）和未处理的第四轮建议（建议 47）。

### 本轮计数

- 新增阻断项：0（B10 起无）
- 建议项总数：9（40—48）
