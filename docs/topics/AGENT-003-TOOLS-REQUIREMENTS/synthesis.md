# 综合

> 结论链接问题（P01—P10）与 `docs/research/implementations/*/agent-tools.md` 中的证据。条目分别标注来源事实与本质推导；候选机制不写成已确认设计。共用领域模型一节括号内是来源笔记的小节标题，其余各节括号内的 L 行号是来源笔记的行号。

## 共用领域模型

模型概念是综合来源事实得到的本质推导，不直接等同于任一来源的实现；下列每条给出支持来源和对应问题编号。

- **工具声明（Tool Declaration）**（本质推导，P02）：工具的名称、描述、输入 schema、可选的输出 schema 或注解，以及来源（本地注册、扩展或外部协议）。声明描述“可以被模型看到和调用什么”，不等于可执行实现。来源事实：Codex 声明与执行器分离（“2. 声明、注册、发现、校验和调用”）；DeepSeek Harness 声明快照（“2. 声明、注册、发现、校验和调用”）；Pi Agent 声明与可执行集合分离（“问题2：声明、注册、发现、校验和调用”）；Claude Code 自定义工具 schema（“2. 工具怎样被声明、注册、发现、校验和调用？”）。
- **可执行工具（Tool Executor）**（本质推导，P02、P04）：与声明关联的执行入口，负责参数接收、执行和返回结果。同一工具可能只有声明没有执行器（如仅暴露给模型的外部工具），也可能有多个执行路径。来源事实：Codex Router 组合声明与 handler（“2. 声明、注册、发现、校验和调用”）；Pi Agent 可执行集合（“问题2：声明、注册、发现、校验和调用”）。
- **工具调用（Tool Call）**（本质推导，P02、P04）：模型或嵌套调用发起的一次调用请求，具有稳定调用标识、工具名、参数和发起来源。调用标识用于把结果、事件和审批关联回请求。来源事实：Codex 调用身份（“3. 生命周期与失效语义”）；OpenCode 调用身份与持久化事件（“问题 3：生命周期与失效语义”）；Pi Agent 批次结果关联（“问题3：执行生命周期与失效语义”）。
- **参数校验（Validation）**（本质推导，P03）：在执行前按声明的 schema 检查参数并产生可定位的失败信息。来源事实：DeepSeek Harness 受支持 JSON Schema 子集与路径化违规（“2. 声明、注册、发现、校验和调用”）；Pi Agent 校验工具（“问题2：声明、注册、发现、校验和调用”）；Codex 只证明声明 schema 与 Serde 参数解析分别存在，未证明统一 JSON Schema 校验（“2. 声明、注册、发现、校验和调用”）。
- **准入（Admission）**（本质推导，P04、P05）：判断一次调用在当前权限、审批、工具可见性和上下文条件下是否允许开始执行，可产生允许、拒绝或需要审批。来源事实：Codex 审批交界（“3. 生命周期与失效语义”）；Claude Code 权限/审批/hooks（“3. 工具执行需要哪些生命周期与失效语义？”）；OpenCode 权限拒绝（“问题 3：生命周期与失效语义”）；Pi Agent 扩展准入（“问题2：声明、注册、发现、校验和调用”）；DeepSeek Harness prepare 内的 pre-execute、审批与 guards（“3. 生命周期与失效语义”）。
- **执行尝试（Tool Attempt）**（本质推导，P04、P06、P07）：围绕一次调用建立的执行过程及其状态，涵盖准备、准入、执行和结算等阶段。不同实现建立执行对象或执行身份的时点不同：Codex 在准入前由 `ToolCallRuntime` 预留调用身份、记录尝试并启动可中止的分发任务，随后才等待 readiness 并获取读写锁；DeepSeek Harness 在 prepare 前建立执行身份；OpenCode 在权限判定前为非 providerExecuted 调用创建独立 Fiber 和 Cancel。因此执行尝试的存在不取决于是否获得执行许可，准入失败或拒绝同样可以归属到一次执行尝试。来源事实：Codex 生命周期与编排（“3. 生命周期与失效语义”）；DeepSeek Harness 执行流水线（“3. 生命周期与失效语义”）；OpenCode 持久化执行与重启（“问题 3：生命周期与失效语义”）；Pi Agent 执行管线（“问题3：执行生命周期与失效语义”）。
- **结果（Tool Result）**（本质推导，P07）：调用结束后交给 Loop/模型的结果，包含内容、是否错误、结构化数据和来源归属；结果不同于对调用方的进度或诊断事件。来源事实：Codex 输出投影（“端到端调用与结果流”）；OpenCode 结果 schema（“问题 3：生命周期与失效语义”）；Pi Agent 三类结果通道与嵌套调用返回的 outcome（“问题3：执行生命周期与失效语义”）；DeepSeek Harness 结果契约（“2. 声明、注册、发现、校验和调用”）。
- **未知结果（Unknown Outcome）**（本质推导，P07）：调用可能已产生副作用但无法确认结果的状态；需要与确定失败、取消区分，供重试或恢复判断。来源事实：Codex `executed_tool_calls`（“状态与事实所有权”）；DeepSeek Harness Session repair（“失败、差异与限制”）；OpenCode 重启恢复与 Durable 接管（“问题 3：生命周期与失效语义”）。边界：Pi Agent 的 `replay` 字段注释提到 durable intent 和未知结果恢复，但已读低层执行路径没有消费它，结果不确定时的对账仍未解决，不能作为该概念的来源依据。
- **取消（Cancellation）**（本质推导，P06）：请求停止正在准备或执行的调用；取消请求、取消生效和最终结果可能不同步，取消及时性与外部副作用处理受来源限制。来源事实：Codex 取消到工具错误转换（“3. 生命周期与失效语义”）；DeepSeek Harness 信号（“3. 生命周期与失效语义”）；OpenCode 取消（“问题 3：生命周期与失效语义”）；Pi Agent signal（“问题3：执行生命周期与失效语义”）；Claude Code 文档（“3. 工具执行需要哪些生命周期与失效语义？”）。
- **工具事件（Tool Event）**（本质推导，P08）：调用生命周期中的可观察记录，例如调用开始、进度、结果、拒绝或失败，用于展示、持久化和恢复。来源事实：OpenCode 持久化工具事件（“问题 3：生命周期与失效语义”）；DeepSeek Harness 事件与 Session 修复（“失败、差异与限制”）；Pi Agent 事件（“问题3：执行生命周期与失效语义”）；Claude Code 进度文档（“3. 工具执行需要哪些生命周期与失效语义？”）。

模型中的“声明、调用、尝试、结果”是逻辑语义，不规定内部类型、传输格式或并发实现。

## 问题域

### 交互方与场景

交互方是在工具能力（下称 Tools）边界上与它发生交互的一方。角色按“向 Tools 提供什么、从 Tools 得到什么”划分，不按组件名、也不按是否由人承担来划分；同一组件可以扮演多个角色，同一角色在不同来源里由不同组件扮演。角色名称和归并是本质推导；“各来源中的对应方”一列是来源事实，括号内是 `docs/research/implementations/<来源>/agent-tools.md` 的行号。来源笔记没有写明、已排除或未读的地方照实标出，不用推断补齐。需求基线的“适用对象”使用本节的角色名称。后文的“调用方”是泛称，指提交调用的一方，按形态对应调用发起方。

```
  装配配置方 ──工具来源、可见集合、开关、处理器──▶ Tools
  工具提供方 ──声明、执行入口与提示──▶ Tools ；Tools ──参数、调用标识、取消请求──▶ 工具提供方
  裁决方 ◀─待执行的调用── Tools ；Tools ──放行、拒绝、要求审批、审批决定（部分来源含改写后的参数）──▶ 裁决方
  扩展干预方 ◀─声明、调用、结果── Tools ；Tools ◀─改写后的声明或结果、环绕执行── 扩展干预方
  观察与记录方 ◀─事件、进度（部分来源）、调用、结果与声明变化事实── Tools
  恢复方 ◀─遗留调用的事实── Tools ；Tools ◀─补写终态、接管执行── 恢复方
  调用发起方 ──提交调用、取消请求──▶ Tools ；Tools ──声明、结果、终态──▶ 调用发起方
  模型 ──工具调用──▶ 调用发起方 ；调用发起方 ──模型可见声明与结果──▶ 模型
```

| 角色 | 与 Tools 的关系 | 各来源中的对应方 |
| --- | --- | --- |
| 模型 | 经调用发起方得到工具声明，产生工具调用，得到模型可见结果 | Codex 声明进入 Prompt、模型发出调用（L124、L128）；DeepSeek Harness 模型，只得到受限 schema（L140）；OpenCode 模型（L132、L134）；Pi Agent 模型（L186、L221）；Claude Code 模型（L166、L169） |
| 调用发起方 | 提交调用或请求取消，得到声明、结果和终态。有三种形态：模型编排（取得模型可见声明，接收声明的可以是 Context/SystemPrompt 而不总是 Loop，按调用顺序收取结果并回填模型）、工具内嵌套或程序化调用（得到返回给程序的结果）、取消请求（得到调用的终态） | 模型编排：Codex Loop/Session（L124、L199、L219）；DeepSeek Harness Loop，还随批次给出并行上限，接收声明的是 Context/SystemPrompt（L134、L210、L214）；OpenCode 通用 AI 层与 Session Runner（L132）；Pi Agent `agent-loop.ts` 与 `Agent`（L186）；Claude Code SDK/CLI 与 Agent loop（L169、L267）。嵌套调用：OpenCode 调用上下文的嵌套调用入口（L148）；Pi Agent `runToolCall` 的调用方（L211、L292）；Claude Code Code Mode，实验性（L217）；Codex Code Mode 已排除未读（L51）；DeepSeek Harness 有程序化工具调用和 `rootCallId` 的线索，未展开（L22、L130）。取消：Codex Turn 取消令牌与 SessionTask 拆除（L62、L148）；DeepSeek Harness 调用方信号（L170）；OpenCode 用户停止（L156）；Pi Agent `Agent.abort()` 的调用方，笔记未命名（L227）；Claude Code Esc 与 `interrupt()`（L204） |
| 工具提供方 | 提供声明、执行入口和作者声明的提示（可否并行、可否重复执行、超时预算、只读与破坏性等注解），交回结果和进度；得到参数、调用标识和取消请求；持有实际副作用 | Codex `ToolExecutor` 与具体 handler（L60、L62、L146）；DeepSeek Harness `ToolDefinition` 与具体工具（L130、L134、L140、L170）；OpenCode 具体工具与工具作者（L148、L164）；Codex 并行能力需要工具级声明与运行时准入共同决定（L166）；Pi Agent `AgentTool.execute` 与工具作者（L184、L186）；Claude Code 工具作者与 handler（L165、L178、L198），作者提示与注解（L118、L210） |
| 装配配置方 | 决定接入哪些工具来源、哪些工具对模型可见或处于激活状态、部署级开关，以及挂上哪些准入与干预处理器及其顺序或优先级 | Codex 注册冲突行为随配置分支，每次 Step 可覆盖模型声明，主体未命名（L132、L214）；DeepSeek Harness 服务组合与根注册表选择（L134、L136）；OpenCode 注册表、请求级定义与 Durable 开关（L142、L144、L162）；Pi Agent `AgentSession` 与 `prepareLoadout`（L186、L209）；Claude Code 宿主、`tools` 配置与权限组合（L110、L165、L147、L246、L323）。处理器顺序：Pi Agent 的 handler 按顺序执行（L231），DeepSeek Harness 的包装链是核心扩展点（L232） |
| 裁决方 | 得到待执行的调用，给出放行、拒绝、要求审批或审批决定；部分来源允许随决定改写调用参数。两种范围：准入裁决看每一个待执行的调用，审批只看被转交审批的调用 | 准入裁决：Codex PreToolUse hook（L150）；DeepSeek Harness `tools/pre-execute` 与 guards，决定为 allow、deny、cancel、ask，不能改写参数（L146、L231）；OpenCode 插件的 `execute.before`，可修改或拒绝调用，另有权限拒绝（L55、L146、L154）；Pi Agent `beforeToolCall` 与扩展的 `tool_call`，可原地修改已校验输入且不重新校验（L106、L200、L231）；Claude Code hooks 与权限规则，PreToolUse 可 allow、deny、ask、defer 或完整替换输入（L168、L262）。审批：Codex 作出审批决定的一方，审批来源区分用户、hook 与自动 review，必须人工的检查点不能由 hook 或自动 review 代替（L155、L235）；其中 hook 的拒绝与放行归入准入裁决（L150）；DeepSeek Harness 审批服务，缺失时拒绝（L181、L231）；Claude Code `canUseTool`，只在需要询问时调用，allow 可修改输入（L194、L263），PermissionRequest hook 也可替换输入（L279）；OpenCode 只记录了拒绝之后的路径（L154）；Pi Agent 只有“有人监督”场景，未命名审批主体（L242） |
| 扩展干预方 | 得到声明、调用或结果，改写声明、环绕执行或改写结果 | 改写结果：Codex PostToolUse（L150、L266）；DeepSeek Harness `tools/post-execute` 与 `projectContent`（L212、L235）；OpenCode `execute.after`（L146）；Pi Agent `afterToolCall` 与扩展 `tool_result`（L106、L231）；Claude Code PostToolUse（L200）。环绕执行：DeepSeek Harness `tools/execute` 包装链与超时策略包（L172、L232）；Claude Code mod `tool.call`（L261）。改写声明：OpenCode 请求 hook（L144）；Pi Agent `prepareLoadout` 可改声明描述或隐藏声明（L209），由谁提供笔记未写明，见“取证缺口” |
| 观察与记录方 | 得到调用的开始、进度和终态，用于展示、日志和遥测；得到调用与结果事实（部分来源还有声明变化）并保存，供历史和恢复使用 | 事件观察：Codex 生命周期终态通知，接收方未写明（L181）；DeepSeek Harness `tools/result` 进程内观察者（L161、L214）；OpenCode Publisher 与事件消费者（L158、L231）；Pi Agent 事件消费者、UI 与日志（L215、L221）；Claude Code 流式观察者与 telemetry（L186、L216）。事实记录：Codex Session 历史，另有 best-effort 的 `ExecutedToolCalls` 观察记录（L158、L199、L219）；DeepSeek Harness Session，并由历史重建声明序列（L134、L206）；OpenCode Session 工具事件（L132、L158）；Pi Agent transcript，可重放工具声明（L215、L244）；Claude Code 会话 JSONL（L283） |
| 恢复方 | 中断后读取已记录的事实，给遗留调用补写终态，或接管未完成的执行 | DeepSeek Harness Session repair 补写结果（L174）；OpenCode 把遗留调用补写为 aborted，Durable 调用由新进程接管（L160、L162）；Claude Code 恢复 deferred call 与重新跟踪服务端任务（L206、L270）。Codex 只有 best-effort 记录，没有遗留调用恢复动作的证据（L158）；Pi Agent 只有声明与激活集合的恢复（L244） |

裁决方和扩展干预方背后的主体，各来源的写法（来源事实）：Claude Code 是宿主应用的 SDK callback、settings 中配置的 hook 和进程内插件 mod 三种（L115、L116、L243）；Pi Agent 是扩展（L106、L186）；OpenCode 是插件（L55）；DeepSeek Harness 的超时策略是独立包里的包装器（L172、L232），其余处理器的提供者笔记未写明；Codex 笔记没有写明 hook 由谁提供。这些主体不另设角色：它们与 Tools 的关系就是上表两个角色的关系，同一个扩展可以同时扮演其中几个，也可以同时是工具提供方。

结果有多个视图（来源事实）：模型可见内容之外，还有程序读取的结构化值和用于展示、日志的细节（Codex L64；OpenCode L134；Pi Agent L221；Claude Code L282、L283；DeepSeek Harness 进程内结果持有规范 `value`，Session 持久事件只保存模型内容、错误和可选 meta，L82、L182、L221）。读取结构化值的不是独立的一方，在各来源里分别是工具内嵌套调用（Pi Agent L292）、hooks 与 Code Mode（Codex L64）和消费消息流的宿主应用（Claude Code L243、L282），所以不设角色。

边界外的相关方（来源事实）：

- **模型服务**：自行执行部分工具并返回结果，不进入本地分发。Codex 只记录（L59、L122）；OpenCode 与本地工具共用调用和终态事实（L136）；Claude Code 的 server tool 由模型服务执行（L172）。DeepSeek Harness 不展开模型服务提供方（L22），Pi Agent 的已读路径不含模型服务已执行工具（L188）。方向已明确这类工具不纳入本专题。
- **外部系统**：工具副作用所在的进程、连接和远端服务。取消和结果拒绝都不能收回已发生的副作用（Codex L223、L267；DeepSeek Harness L222；OpenCode L156、L164；Pi Agent L227；Claude Code L204、L213）。结果不确定时，DeepSeek Harness 要求先核查外部状态或询问用户（L174），Claude Code 只允许对只读或幂等调用自动重放一次（L213）；对账由调用发起方或工具提供方承担是本质推导。

未归为角色的条目：传输与消息缓冲（Claude Code L198）是失败来源，不是交互方。

取证缺口：

- 审批决定最终由谁作出，各来源写法不同：Codex 区分人工、自动 review 和 hook；DeepSeek Harness 只有审批服务；Claude Code 是宿主 callback；OpenCode 与 Pi Agent 未记录。本综合不把裁决方中的审批决定等同于用户。
- 沙箱：Codex 的沙箱选择在审批与限定重试的编排一侧，沙箱拒绝可触发新的审批和第二次尝试，沙箱语义未展开（L67、L154）；Claude Code 的沙箱资料已排除未读（L97）；Pi Agent 只写明扩展和工具与宿主同进程、同 OS 权限运行，权限交界不是沙箱（L231）；DeepSeek Harness 与 OpenCode 的笔记没有沙箱的来源事实。沙箱与 Tools 是什么关系，本综合不作归并。
- 扩展干预的资料范围：OpenCode 只读了插件的公共 hook 形状（L55）；Claude Code 的 Hooks guide 与 Mods reference 已排除未读；Pi Agent 的 `prepareLoadout` 由谁提供（扩展、工具定义字段还是会话配置）笔记分不出来（L147、L157、L209）。
- 工具提供方的接入形态：由客户端或宿主应用进程执行的工具，Codex 有动态工具（L156、L203），Claude Code 的 SDK handler 在宿主应用进程、经本地 pipe 与 CLI 通信（L172、L244）。由扩展或 mod 注册的工具：Codex `ExtensionToolAdapter`（L182，笔记未说明是否由扩展注册）；Pi Agent `registerTool`（L150、L151、L209）；Claude Code mod `$.tool.register`（L180、L257）。远程协议服务端在五个来源都有线索，覆盖程度不同：Codex 的 MCP 调用由下层执行，下层入口取件失败，细节不作事实（L47、L207）；Claude Code 文档写到远程 MCP 工具由 server 执行、服务端任务可跨客户端退出运行，server 是否真正停止未验证（L172、L212、L348）；DeepSeek Harness 未读远程分发实现（L22、L183）；Pi Agent 不对 MCP 服务端生命周期作结论（L188）；OpenCode 的完整 MCP 资料已排除（L77）。

场景（P 编号表示相关问题）：

- 模型采样循环中的调用：调用发起方（模型编排形态）把模型产生的调用交给 Tools，并把结果回填为模型可见内容（P01、P02、P03、P07）。
- 有审批或权限控制的调用：裁决方参与，装配配置方决定可见工具（P01、P05）。
- 扩展干预的调用：扩展干预方改写声明、环绕执行或改写结果，部分来源中裁决方改写调用参数（P10）。
- 一批并发调用与取消：调用发起方提交多个调用并可在准备或执行中请求停止（P06）。
- 长时间运行的调用：调用在执行中产生进度，可能被转到后台，结果晚于首次返回到达（P06、P08、P09；OpenCode L160、L162，Claude Code L212）。
- 嵌套调用或程序化调用：工具或程序在一次调用内部再发起调用（P02、P04）。嵌套调用是否与模型发起的调用经过同样的校验和准入，只有 Pi Agent 有证据：`runToolCall` 走与模型调用相同的参数准备、schema 校验、before、execute、after 管线（L122、L156、L211）；未读的底层文件影响的是嵌套 ID 分配、记录上限与完整取消传播（L211）。Claude Code 的阅读记录提到 Code Mode 的权限和 hook 交界，正文未展开（L148、L217）。
- 远程执行的调用：工具由远程协议服务端执行，本地取消与结果保证不直接适用（Claude Code L172、L212；Codex L207；其余来源见“取证缺口”）（P06、P07）。
- 跨进程中断的调用：观察与记录方保存事实，恢复方处理遗留调用（P07、P08）。
- 单次本地同步调用：无审批、无外部副作用、无需恢复的简单场景（用于判断条件性需求）。

### 调用过程与结果

一次调用从声明可见开始，请求后即建立执行尝试，依次经历准备、参数校验、准入与审批、执行和结算，产生结果、失败、拒绝、取消或未知结果，并可能产生事件与持久记录。准入失败或拒绝同样归属到已建立的执行尝试。正常结果是提交调用的一方收到与请求标识关联的结果；失败路径包括校验失败、准入拒绝、审批拒绝、执行失败、取消和未知结果。

### 失效与后果

- 声明与实际执行器不一致或调用身份丢失，导致结果关联错误（P02、P07）。
- 校验过晚或错误信息不可定位，导致执行非法参数（P03）。
- 审批与执行之间条件变化，导致绕过准入或重复执行（P04、P05）。
- 并发调用结果乱序、取消不生效或取消后仍产生副作用（P06）。
- 失败与未知结果混同，导致重复执行副作用或错误重试（P07）。
- 重启后调用状态丢失或重复执行，导致调用方无法判断结果（P07、P08）。
- 缺少进度或诊断信息，调用方无法定位卡住或失败原因（P08、P09）。
- 调用参数被改写后，记录的参数与实际执行的参数不一致（P10；Claude Code L279）。
- 结果被改写或拒绝后，工具已做的事仍然发生，读者却以为工具没有执行或副作用已撤销（P10；Codex L150，Claude Code L200）。

### 需求方向（问题域承诺，不是候选机制）

- 调用发起方（模型编排形态）需要可预测的声明与可见工具集合，并能把结果关联回调用。模型可见声明可以小于装配配置方配置或注册的集合（延迟曝光、隐藏、tool search、扩展改写声明），但可见集合与实际可调用集合须出自同一份声明；未进入模型的工具、被改写或丢弃的声明对装配配置方或调用发起方可观察（P02）。来源事实：Codex 曝光方式与每次 Step 覆盖声明（L130、L214）；Claude Code 声明过滤与 tool search（L109、L166、L184）；Pi Agent callable 集合大于 active 集合，`prepareLoadout` 可隐藏声明（L104、L105、L209）；OpenCode 请求 hook 可改名（L144、L241）。调研推断：OpenCode 笔记指出新定义被静默丢弃需要可观察性（L259）。
- 调用发起方需要参数错误可定位；裁决方的决定需要对调用发起方和观察与记录方可观察（P03、P04、P05）。
- 调用发起方需要区分成功、失败、拒绝、取消和未知结果，并能据此决定是否重试（P07）。
- 调用发起方需要并发调用保持可观察的顺序和一致的结果归属；取消请求发出后，被取消的调用需要有确定终态（P06）。
- 观察与记录方和恢复方需要获得足够的调用事实（P08；具体可观察内容在需求基线中明确）。
- 工具提供方的接入、调用发起方的并发调用与装配配置方的配置变化需要可扩展、有资源边界并保持兼容，但具体指标待设计与验证（P09）。
- 工具提供方需要收到可用于关联的调用标识（Codex L62；DeepSeek Harness L130；OpenCode L148；Pi Agent L184；Claude Code 的 `tool_use_id` 用于公开消息、hooks、权限事件、后台通知和遥测，未写 handler 是否收到，L112）和取消请求（Codex L62；DeepSeek Harness L170；OpenCode L156；Pi Agent L184；Claude Code 的取消能否到达 handler 是未验证假设，L348）（P04、P06）。参数在交给工具提供方之前是否已经校验，来源不一致，见未决问题。
- 调用参数或结果被改写时，调用发起方和观察与记录方需要能知道实际执行的参数和模型看到的结果，改写前的一份仍可用于诊断（P10）。本质推导，依据：Codex 改写结果后保留原始输出用于日志（L266）；Claude Code 指出输入被替换后不能只记录模型原始参数（L279）；DeepSeek Harness 不允许前置策略改写参数，使日志、审批、展示和执行看到同一参数（L146）；Pi Agent 的 transcript 保留模型原始参数，hooks 仍可改动实际执行的参数（L297）。反例：Pi Agent 的 after hook 替换 content 而不同时给 structuredContent 时会丢弃旧的 structuredContent（L221），structuredContent 不进入持久消息（L299）；Claude Code 的 mod 可以在事后隐瞒结果（L327）。

## 解决方案域（候选，不是已确认设计）

### 候选机制与取舍

| 候选方向 | 解决哪些问题 | 适用条件与不适用场景 | 收益 | 代价与反例 | 证据 |
| --- | --- | --- | --- | --- | --- |
| 声明与执行器分离，调用前形成声明快照或视图 | P02、P04 | 适用：工具集合可动态变化、存在延迟加载或外部工具；不适用：工具集合固定且启动时全部已知 | 支持动态可见性、延迟加载和外部工具；调用使用固定声明视图 | 需要保持声明快照与执行器一致，快照变化需定义边界。反例：DeepSeek Harness 仍需 dispatch 前按对象身份重解析，说明单次快照本身不足以防注册替换；Pi Agent 只是请求前比较 transcript 声明与可执行集合，并非固定快照 | DeepSeek Harness 声明快照与重解析；Codex 声明与执行器分离；OpenCode 请求快照；Pi Agent 声明与可执行集合 |
| 执行前参数校验（受支持 schema 子集，返回带路径的违规） | P03 | 适用：本地执行、schema 可由核心解释的工具；不适用：schema 超出受支持子集或由外部服务自行校验 | 错误可定位，执行前拒绝非法参数 | 只支持受支持 schema 子集时需明确拒绝不支持关键字。反例：Codex 只有声明 schema 与 Serde 解析，未证明统一 JSON Schema 校验，不能套用此机制 | DeepSeek Harness 受支持子集与路径化违规；Pi Agent 校验工具 |
| 参数解析错误作为可回送模型的错误结果 | P03 | 适用：调用参数由类型化解析器反序列化；不适用：需要按 schema 报告全部违规位置的场景 | 参数解析失败不进入执行，错误可回送模型 | 只能报告解析器遇到的首个错误，定位能力弱于 schema 校验。反例：动态工具与 MCP 只把 JSON 解析为 Value，无法在核心层校验语义 | Codex `parse_arguments` 与动态工具/MCP 解析 |
| 生命周期分段：准备、准入、审批后重新准入、开始执行、结算 | P04、P05 | 适用：存在审批、权限或并发准入，且执行有外部副作用；不适用：无审批的本地同步调用 | 审批与执行解耦，拒绝和取消语义清晰 | 分段增加状态与调用方复杂度；简单场景可能过重。反例：Pi Agent 已读核心只在执行前有 before 准入，没有审批与重新准入阶段；DeepSeek Harness 的审批位于 prepare 内 | Codex 审批交界与重新准入；DeepSeek Harness prepare 内 pre-execute/审批/guards |
| 每次调用独立执行尝试与执行身份 | P04、P06、P07 | 适用：需要取消、并发归属、恢复或未知结果判定；不适用：完全同步、不可取消的单次调用 | 取消、恢复和未知结果有明确归属 | 需要调用方和持久层配合。反例：执行身份可在准入前建立，若实现把“获得许可”当作身份建立条件，会丢失被拒绝调用的归属（Codex、DeepSeek Harness、OpenCode 都在准入前建立执行对象） | Codex `ToolCallRuntime` 预留身份与分发任务；DeepSeek Harness 执行身份；OpenCode 独立 Fiber |
| 结果与事件/诊断分离 | P07、P08 | 适用：结果同时供模型消费和调用方诊断、恢复；不适用：单一调用方且无持久化需求 | 模型可见结果稳定，进度和诊断不污染结果 | 需要两套可观察接口并保持关联。反例：Pi Agent 的 structuredContent 和 terminate 留在程序通道，若只持久化消息则无法还原完整 outcome | Codex 输出投影；OpenCode 结果与事件；Pi Agent 结果与事件通道；Claude Code 进度文档 |
| 持久化工具事件与恢复修复 | P07、P08 | 适用：调用跨进程重启或需要恢复未完成调用；不适用：单进程同步调用且无副作用 | 重启后可判断未完成调用与未知结果 | 与 Session 契约耦合，成本高。反例：Pi Agent 有 transcript 与 loadout 恢复，但工具副作用恢复未证明，replay 未消费，说明持久化声明不等于持久化执行 | OpenCode 持久化事件、`settleStaleToolCalls` 与 Durable 接管；DeepSeek Harness Session repair |
| 取消信号向下传播，结果以取消错误或 outcome 结算 | P06、P07 | 适用：调用可能长时间运行或阻塞；不适用：不可取消的快速本地调用 | 统一取消语义 | 无法保证外部副作用停止或取消及时性。反例：OpenCode 协作取消最多等待 5 秒后强制中断，且静态机制不证明外部进程或远程资源已停止 | Codex 取消到工具错误；DeepSeek Harness 信号；OpenCode 协作取消与强制中断；Pi Agent signal |
| 执行前的决定可附带改写后的调用参数 | P05、P10 | 适用：需要由策略或审批修正调用而不让模型重发；不适用：要求日志、审批和执行看到同一份参数 | 减少一次模型往返（本质推导；Pi Agent L336 把可改参的用途写为兼容和授权填充，属调研推断） | 记录的参数可能与执行的参数不同。反例：DeepSeek Harness 明确不提供改写参数的决定；Pi Agent 改写后不重新校验 | OpenCode `execute.before`（L146）；Pi Agent 扩展 `tool_call`（L231）；Claude Code PreToolUse 与 `canUseTool`（L262、L263）；反例 DeepSeek Harness（L146） |
| 环绕执行的包装链 | P10、P09 | 适用：超时、限流等需要包住工具执行的策略由扩展提供；不适用：核心自行实现这些策略 | 策略可独立成包，核心不内置计时 | 包装器可以替换取消信号；DeepSeek Harness 只在自身计时器触发时把结果替换为 `TOOL_TIMEOUT`（L172），Claude Code 的 mod 可直接伪造结果或在事后隐瞒结果（L261、L327），增加事实来源的审查成本。反例：Codex、OpenCode、Pi Agent 的已读范围只有执行前与执行后两个位置：Codex 的编排器是核心编排而非扩展点（L67），Pi Agent 的扩展工具 wrapper 只适配执行上下文（L152），OpenCode 的顺序是 before hook、decode、执行、settle、after hook（L205） | DeepSeek Harness 包装链与超时策略包（L172、L232）；Claude Code mod `tool.call`（L261） |
| 执行后改写模型可见结果 | P07、P10 | 适用：需要对模型隐藏、裁剪或补充结果；不适用：要求模型看到的结果与工具返回一致 | 结果策略与工具实现分开 | 不撤销已发生的副作用。反例：DeepSeek Harness 替换成功值必须重新校验和投影，失败不能换成成功 | Codex（L150、L266）；DeepSeek Harness（L212、L235）；OpenCode（L146）；Pi Agent（L231）；Claude Code（L200） |
| 嵌套调用经过与模型调用相同的校验和准入 | P02、P04 | 适用：工具或程序可以再发起调用；不适用：不提供嵌套调用入口 | 嵌套调用不绕过校验与准入 | 只有一个来源有证据；未读的底层文件影响嵌套 ID 分配、记录上限与取消传播，不影响“复用管线”这一点。差异线索：OpenCode 的嵌套路径不适用顶层 Durable 接管（L162），是恢复上的差异，不是校验或准入的反例 | Pi Agent `runToolCall` 与 `AgentSession` 嵌套组合（L122、L156、L211、L292）；OpenCode（L162）；Claude Code Code Mode 未展开（L148、L217） |

注：“outcome”在 Pi Agent 中指嵌套调用 `runToolCall` 返回给程序化调用方的执行结局，不等同于持久化的未知结果状态。

### 设计约束（项目约束，供后续设计参考，不进入需求）

- 项目架构约束：Tools 不依赖 Loop、Runtime 或具体 Provider；内部领域类型不直接作为外部协议。
- 核心能力不读取 stdin、不打印 stdout、不弹出终端审批、不调用 `process::exit()`。

## 两域评价（条件性）

本专题目前不涉及候选方案间的量化比较，暂不建立指标。若后续设计需要比较并发、取消或恢复方案，再按 `WORKFLOW.md` 补充评价维度与口径。

## 追踪与未决问题

- 问题：P01—P10 覆盖方向中的全部主题；P10（扩展干预）是范围调整后新增的问题，没有问题被否定。
- 未决问题：
  - 首版是否承诺动态工具与延迟加载（依赖设计决策与验证成本）。
  - 并发上限、取消及时性与外部副作用处理没有来源运行证据，暂不写成承诺。
  - 持久化与恢复归 Tools 还是 Session 拥有，需在设计阶段明确边界。
  - 参数由 Tools 在交给工具提供方之前校验，还是由工具提供方自行校验，来源不一致：Claude Code 与 Pi Agent 的执行入口收到校验后的参数（L178；L199），但 Pi Agent 的扩展改参后不重新校验（L231），Claude Code 的输入可在校验之后被完整替换（L262、L279），OpenCode 的 `execute.before` 在 decode 之前运行（L205）；Codex 把原始载荷留给具体 handler 解析（L136），DeepSeek Harness 直接注册的定义不会自动获得校验（L144），OpenCode 的原始 JSON Schema 在通用层直接放行，Core 尝试构造校验、构造失败时按原值传递（L140）。P03 把“由外部工具自行校验”列为会改变决策的答案，需在需求基线和设计中明确。
  - 环绕执行只在两个来源出现，是否写成承诺按 P10“改变决策的答案”处理。
  - 改写声明：只有 OpenCode 的请求 hook 明确提供（L144）；Pi Agent `prepareLoadout` 的提供主体笔记未写明（L209）。按 P10“改变决策的答案”，改写声明暂不写成承诺，列为未决。
  - 改写后的声明若与装配配置方配置的集合不同，哪些差异需要可观察（隐藏、延迟曝光、改写、丢弃），见需求方向第 1 条。
  - 沙箱和远程协议服务端与 Tools 的关系缺少来源事实，见“取证缺口”。
  - P08、P09 需求方向中的“足够的调用事实”和质量目标尚无外部可观察判定方式，进入需求基线时按四项检验具体化。
- 已决定的边界：由模型服务自行执行的工具不纳入本专题（用户决定，见 `direction.md`）。模型可见的工具集合里可能包含这类工具，需求基线中涉及模型可见声明的需求要注明不含它们。
- 证据缺口：Codex、DeepSeek Harness、OpenCode、Pi Agent 的部分固定版本 blob 缺失；所有来源均无运行验证，五个来源均未运行测试或外部工具，所有运行保证均需本项目验证。
