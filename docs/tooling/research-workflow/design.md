# 研究流程控制器设计

## 基本信息

- 状态：完整控制方案和第一阶段范围已于 2026-12-06 获得确认；交付与验证状态见 [`CURRENT_STATUS.md`](../../CURRENT_STATUS.md)
- 更新时间：2026-12-08
- 设计范围：完整 Topic 生命周期、统一控制与状态模型、Claude Code 接入和状态投影
- 实施方式：分阶段交付；第一阶段实现计划确认到进入设计的控制链及六项确定性规则，后续迁移沿用同一架构逐条开放
- 第一阶段不包含：CI、LLM 检查、MCP Server、插件包、外部项目执行器、自动提交或推送、自动修改研究正文、现有 Topic 自动接入

本文给出完整的控制方案，不把第一阶段实施范围当作整个工具的设计边界。完整生命周期见 [`state-machines.md`](state-machines.md)，分阶段交付过程见 [`development-workflow.md`](development-workflow.md)。

## 一、目标与系统边界

设计目标是：

> 让 Claude Code 按用户确认的计划稳定推进研究，自动完成重复检查和状态管理，减少范围失控、证据遗漏、旧结果复用和返工，提高研究效率与输出质量。

确定性检查、动作限制和状态记录都是实现这一目标的手段。工具既要及时放行满足条件的工作，也要在条件不满足时阻止错误动作；目标不是增加关卡或拒绝次数。只有真实使用后观察到遗漏和返工减少，才能评价目标是否达成。

系统层只有三个组件：用户、Claude Code 和 `research-workflow` 工具。Hook 适配、状态机、规则检查、存储和投影都是工具的内部实现，不是额外的系统组件。Claude Code 内部的模型推理和任务执行也不另称为一个系统组件。

本文只在 `tool_name = "Agent"`、Hook 的 `matcher` 以及项目 Agent 能力 Crate 的名称或职责说明中使用 `Agent`。其中，官方工具名用于启动子代理；其他位置的行为主体统一写 Claude Code，子代理按任务写“研究子代理”或“设计子代理”。

```text
用户
 │ 自然语言：提出任务、审查材料、明确确认
 ▼
Claude Code
 │ Skill：识别研究任务，读取状态并选择下一步
 │ CLI：提交初始化、确认和迁移请求
 │ PreToolUse：在受控动作执行前请求阶段判断
 │ PostToolUse：在文档修改后取得自动检查结果
 ▼
research-workflow 工具
 │
 ├─ 读取当前阶段和当前工作区
 ├─ 判断当前阶段是否允许该动作
 ├─ 对阶段迁移执行当前所需规则
 ├─ 拒绝：返回原因，不执行受控动作或不迁移
 └─ 接受：允许动作，或原子更新状态并生成投影
```

Skill 是 Claude Code 按需加载的流程说明，CLI 和 Hook 是同一工具的适配入口；它们都不是额外的系统组件。

| 系统组件                   | 负责                                          | 不负责                                   |
| ---------------------- | ------------------------------------------- | ------------------------------------- |
| 用户                     | 用自然语言提出任务、阅读材料，确认当前计划、调研、设计、交付或其他显式决定 | 不输入控制命令，不直接维护工具状态                     |
| Claude Code            | 理解自然语言，执行研究工作流，根据用户意图调用工具命令，并在工具调用边界触发 Hook | 不在用户未确认时自行确认，不绕过工具判定阶段                |
| `research-workflow` 工具 | 统一处理阶段权限、版本化确认、迁移检查和权威状态                    | 不代替 Claude Code 开展研究，不独立鉴定用户身份或自然语言意图 |

### 1.1 规范与运行状态不能混为一件事

[`WORKFLOW.md`](../../WORKFLOW.md) 和经用户确认的本设计是规范权威，回答“研究应当怎样推进”。工具是规范的执行者，不因某项行为已经编码就取得修改流程的权力。每个受控 Topic 的 `state.json` 是运行事实权威，回答“该 Topic 当前处于什么阶段、哪些事件已经被接受”。

工具行为偏离已确认规范时修复工具；需要改变规范时先修订文档并取得用户确认，再修改工具。文档、工具和 Topic 绑定的规范版本不一致时，相关迁移失败关闭，不由 Claude Code 自行选择一套规则继续执行。状态投影和 Skill 都不是规范或运行事实的权威来源。

完整生命周期中的所有阶段共用这套权威关系、版本化对象、迁移记录和失败语义。分阶段实施只改变某阶段已经可执行的命令和规则，不改变这些不变量。

这里的 Claude Code 是宿主，不是本项目规划中的 `agent-runtime`。本工具位于独立顶层 `tools/research-workflow/`，不属于 `agent-tools` 提供的项目 Agent 运行时工具能力。

## 二、工具怎样搭配 Claude Code

### 2.1 四种机制各自负责什么

整体方案采用项目 Skill、CLI、`PreToolUse` 和 `PostToolUse`，不引入 MCP Server。四种机制解决不同问题，不能相互替代。

| 机制 | 负责 | 不负责 |
| --- | --- | --- |
| 项目 Skill | 让 Claude Code 知道何时进入研究流程、怎样读取状态、展示版本、解释用户确认并选择 CLI 命令 | 不保存权威状态，不判断规则是否通过，不保证每次自动触发 |
| CLI | 接收结构化参数，调用同一个 Rust 核心，返回统一 JSON 结果 | 不代替用户作确认，不根据自然语言猜测阶段 |
| `PreToolUse` | 在受控工具调用执行前检查阶段、Topic 和动作 | 不保证 Claude Code 主动发起迁移，不处理执行后的文档内容 |
| `PostToolUse` | 在成功的文档修改后自动运行相关只读检查，把诊断反馈给 Claude Code | 不能撤销已经执行的动作，不保存通过结论，不推进阶段 |

Skill 未触发或未被完整遵循时，`PreToolUse` 仍约束受控动作，迁移命令仍独立执行全部检查。Skill 提供流程引导，不是控制有效性的前提。

### 2.2 项目 Skill 的内容和限制

实施时新增 `.claude/skills/research-workflow/SKILL.md`，由 Claude Code 根据研究任务的相关描述自动加载。Skill 设置为只允许 Claude Code 调用，不要求用户学习斜杠命令；用户仍使用自然语言。

Skill 只保留以下操作约定：

1. 开始或继续 Topic 时先执行 `status`，没有受控记录时再按计划流程执行 `init`。
2. 请求用户确认前，展示 `status` 返回的当前对象哈希和 `revision`，不能把旧输出当成当前版本。
3. 只有用户明确确认当前对象后，才生成新的 `event_id` 并调用对应确认命令。
4. 根据 CLI 的权威结果报告接受、拒绝或检查失败；不得根据正文已经写完就宣称阶段已经变化。
5. 收到 `PostToolUse` 诊断后先修复对应问题；即时检查不能替代后续迁移检查。

Skill 不使用动态 Shell 注入，不声明 `allowed-tools` 预授权，也不在 frontmatter 中注册 Hook。动态注入会引入额外的 `PreSkillShellCommand` 边界；Skill 内 Hook 只有 Skill 加载后才生效，不能保护加载前的动作。因此第一阶段 Hook 始终放在项目设置中，工具调用继续经过 Claude Code 原有权限流程。

### 2.3 `PreToolUse` 控制实际动作

工具通过 `research-workflow host-hook` 接收 Claude Code 的 Hook 事件。该入口只供项目 Hook 配置调用；通过 Bash 直接调用时，`PreToolUse` 会拒绝。

| Claude Code 工具 | 工具完成的控制 |
| --- | --- |
| `Write`、`Edit`、`NotebookEdit` | 在文档或状态文件写入前，规范化路径并应用阶段动作表；`调研中` 的案例、来源记录和综合写入还要求当前计划确认有效 |
| `Read`、`Grep`、`Glob` | 普通项目读取不受额外限制；访问 `external/` 时因无法携带 Topic 而拒绝，并提示改用带 `RESEARCH_TOPIC` 的 Bash 只读命令 |
| `Bash` | 识别控制器命令、受控路径读写、`external/` 访问和 `RESEARCH_TOPIC` |
| `Agent` | 从 `Research-Topic:` 行取得 Topic；`调研中` 检查计划确认，`方案中` 允许设计子代理 |

普通工具调用获准后，继续经过 Claude Code 原有权限流程；Hook 不代替宿主批准所有权限。用户确认不需要 `UserPromptSubmit`：Claude Code 直接理解用户的自然语言，再调用 `confirm-plan` 或 `confirm-research`。工具核对命令绑定的对象版本和当前状态，不独立鉴定用户身份或自然语言意图。

### 2.4 阶段怎样限制实际动作

| 当前阶段 | 允许的研究与文档动作 | 明确拒绝 |
| --- | --- | --- |
| 未受控 | 起草首个 `00-research-plan.md`，随后用 `init` 建立控制记录 | 不把既有 Topic 自动声明为已受控 |
| `待确认` | 修订计划，准备来源标识和覆盖记录 | 通过受控工具访问 `external/`、启动研究子代理、创建 `01-research.md` 或 `02-design.md` |
| `调研中` | 修订计划；当前计划确认有效时研究计划内来源，编辑案例、`sources.json` 和 `01-research.md`；计划变化后由用户重新确认 | 创建 `02-design.md`、未经用户确认提交确认事件；计划确认失效后继续取证或修改案例、来源记录和综合 |
| `调研审查` | 记录审查意见、修订既有调研正文、申请补证退回；等待用户确认进入设计 | 新批量取证、启动研究子代理、修改计划或覆盖记录、创建 `02-design.md` |
| `方案中` | 创建和修订 `02-design.md`，启动关联本 Topic 的设计子代理；设计暴露证据缺口时退回 `调研中` | 未确认设计就进入验证或实现，借设计子代理补充新取证 |
| `方案确认` | 读取已确认设计，按其中的验证范围请求开始验证；需要修改设计时先返回 `方案中` | 直接修改设计后沿用旧确认，或直接创建验证、实现材料 |
| `验证中` | 按已确认设计执行验证，创建和修订 `03-validation.md`，记录正常与失效路径；需要修改设计时返回 `方案中` | 直接修改设计或调研正文，或未满足验收条件就进入实现 |
| `实现中` | 按已确认范围编写实现和回归测试，创建和修订 `04-delivery.md`；验证不足时返回 `验证中`，设计有缺陷时返回 `方案中` | 未经验证扩大实现范围，或未经用户验收就声明 `已稳定` |
| `已稳定`、`不采用` | 读取交付或终止记录，保留已有材料供后续 Topic 使用 | 继续写入本 Topic 的阶段文档或实现，假装终态仍在推进 |
| `暂停` | 查看状态、处理恢复条件 | 研究和阶段文档写入，直到恢复成功 |

`03-validation.md` 和 `04-delivery.md` 在第一阶段保持关闭。调研审查中若必须修改计划、覆盖记录或补充新证据，先退回 `调研中`，不能借审查修订扩大范围。

Obsidian 为修复计划链接而执行原地重命名时，`待确认` 和 `调研中` 允许唯一的中间路径 `00-research-plan.tmp.md`，使计划可以改回正式文件名。其他临时文件名仍按普通 Topic 文件拒绝；权威计划路径、计划哈希和确认规则不变，临时文件不能替代 `00-research-plan.md` 通过迁移检查。

历史 Topic 在初始化时已经存在 `01-research.md` 的，`待确认` 阶段可以修订初始化前已存在的调研正文，以及已在 `sources.json` 唯一关联且初始化前已存在的案例文件，用于修复接入时暴露的相对链接和文档结构。这个例外只适用于历史接入；新建 Topic 初始化后才创建调研正文、案例或来源关联的，仍必须在计划确认后才能修改这些材料。接入修复不改变证据覆盖结论，也不代替计划或调研确认。

### 2.5 写入后检查与失败关闭

`PostToolUse` 处理成功的 `Write`、`Edit`、`NotebookEdit` 和涉及研究材料的 Bash 修改。工具根据变更路径选择当前可执行的内容规则，通过 `additionalContext` 返回诊断。它不执行依赖具体迁移事件的 `GATE-001`，不写 `state.json`，也不把这次通过保存为后续迁移依据。

即时检查只覆盖变更文件、当前 Topic 的关联输入和直接受影响的链接依赖；`DOC-001` 的全项目清单与链接图仍在 `check` 和迁移时完整执行。通过摘要必须标明本次范围，不能把一次局部检查写成整个项目或整个 Topic 已通过。这样既能及时反馈，也避免无关文档的既有问题反复阻断每次编辑。

两个 Hook 都设置 `onFailure: "block"`。`PreToolUse` 程序缺失、崩溃、输出无效或超时时，受控动作不能执行。`PostToolUse` 失败无法撤销已经发生的修改，但必须反馈检查失败；后续迁移不能沿用该次即时结果，必须重新读取当前输入并独立完成完整检查，检查仍失败时拒绝迁移。

## 三、关键流程

### 3.1 从研究计划到开始取证

```text
用户用自然语言提出研究任务
→ Claude Code 加载项目 Skill，按说明识别 Topic 和当前步骤
→ Claude Code 起草 00-research-plan.md
→ PreToolUse 允许写入计划；PostToolUse 运行相关文档检查并反馈诊断
→ Claude Code 执行 research-workflow init --topic TEST-001
→ 工具建立“待确认”状态
→ Claude Code 通过 status 取得并向用户展示 plan_sha256 和 revision
→ 用户用自然语言确认当前计划
→ Claude Code 理解确认意图，执行 confirm-plan
   并携带 expected_plan_sha256、expected_revision 和 event_id
→ PreToolUse 核对当前阶段允许提交计划确认
→ 工具重新计算计划哈希，核对状态版本并执行 DOC-001、GATE-001
→ 通过：原子记录确认事件，进入“调研中”
→ 失败：记录诊断，保持“待确认”
```

用户只输入自然语言，不执行命令，也不受固定句式限制。Skill 负责把当前流程和命令约定提供给 Claude Code；Claude Code 负责把用户的确认意图转换为结构化命令；工具负责核对命令中的版本、当前状态和迁移条件。`expected_plan_sha256` 与当前计划不一致时拒绝，避免把已经变化的计划当成刚才确认的版本。

工具记录的是“Claude Code 根据用户自然语言提交了一个绑定版本的确认事件”，不是独立验证过的真人身份或意图。Claude Code 不得在用户未确认时自行提交；如果需要防范不可信宿主，应另行提出安全需求，不把本工具描述成那样的安全边界。

### 3.2 研究动作与提交调研审查

进入 `调研中` 后，Claude Code 可以按计划研究。`Read`、`Grep`、`Glob` 没有可携带 Topic 的参数，第一阶段拒绝用它们直接访问 `external/`，并提示改用带 `RESEARCH_TOPIC=<Topic>` 的 Bash 只读命令。Bash 和 Claude Code `Agent` 工具分别通过 `RESEARCH_TOPIC=<Topic>`、`prompt` 中的 `Research-Topic: <Topic>` 关联 Topic。工具据此读取权威状态，再检查当前阶段和计划确认是否仍匹配当前计划哈希。计划修订使旧确认失效后，重新确认前只能继续修订计划或执行只读状态与检查命令，不能继续取证或修改案例、来源记录和综合。这里不发放独立授权令牌，每次调用都以权威状态为准。`调研中` 的 `Agent` 调用按计划内研究处理，未携带 Topic 或计划确认失效时拒绝；`方案中` 允许携带 Topic 的设计子代理，但仍受既有文件和源码访问规则约束，不能借此补充新取证。其他阶段不开放子代理。

计划、案例、来源记录或综合文档修改成功后，`PostToolUse` 自动执行相关检查。Claude Code 根据诊断继续修订，但只有后续迁移命令的完整检查可以接受阶段变化。

提交审查的完整路径如下：

```text
Claude Code
  │ Bash: research-workflow submit-review ...
  ▼
Claude Code
  │ PreToolUse JSON
  ▼
research-workflow host-hook
  │ 识别迁移命令，核对阶段和命令形式
  │ 放行只表示“可以执行迁移请求”
  ▼
research-workflow submit-review
  │ 取得 Topic 文件锁
  │ 核对状态、事件标识和 expected_revision
  │ 固定计划、调研、来源和关联案例的内存快照
  │ 执行六项规则，再次读取输入并比较哈希
  ▼
  ├─ 有违规、检查失败或输入变化
  │    → 原子追加拒绝记录，阶段保持“调研中”
  │    → 返回规则、路径、行列和修复方向
  │
  └─ 全部通过
       → 原子追加接受记录，进入“调研审查”
       → revision 加一，生成新的 STATUS.md
       → 返回 accepted、新阶段和新版本
```

如果 Claude Code 直接写入 `state.json`，`PreToolUse` 在 Write 或 Edit 执行前拒绝。Hook 放行 `submit-review` 与控制器接受迁移是两个独立判断。

### 3.3 补证与进入设计

- 需要补证时，Claude Code 执行 `return-for-evidence`，记录待回答问题、涉及来源和范围影响。工具将阶段从 `调研审查` 退回到 `调研中`。
- 补证后必须重新执行 `submit-review`，不能沿用旧检查结果。
- 用户用自然语言确认进入设计后，Claude Code 执行 `confirm-research`，携带此前展示的 `expected_research_sha256`、`expected_revision` 和新的 `event_id`。工具重新计算版本并运行六项规则，通过后进入 `方案中`，此后 Hook 才允许创建 `02-design.md`。
- 第一阶段不开放设计确认、验证、实现和交付迁移。

## 四、工具需要实现什么

### 4.1 单一 Crate 与内部模块

```text
tools/research-workflow/
├── Cargo.toml
└── src/
    ├── lib.rs          # 阶段、事件、确认和迁移控制
    ├── main.rs         # CLI 参数、stdin/stdout 和退出码
    ├── snapshot.rs     # 文件枚举、输入快照和 SHA-256
    ├── rules/          # 六项确定性规则
    ├── store.rs        # 文件锁、原子写入和记录核对
    ├── projection.rs   # STATUS.md 投影
    └── host.rs         # PreToolUse / PostToolUse 的 JSON 解析和结果输出
```

包名和命令名均为 `research-workflow`。只把该 Crate 显式加入 Cargo Workspace，不依赖现有八个 Agent Crate。控制器、检查器和存储先作为同一 Crate 内模块，出现真实复用需求后再讨论拆分。

核心库不读取 stdin、不打印 stdout、不调用 `process::exit()`；CLI 和 Hook 适配层负责进程交互。第一阶段只引入 JSON 序列化、SHA-256 和时间格式化等直接依赖，不引入 MCP 协议、服务框架、数据库、插件系统或动态规则加载。

### 4.2 命令接口

用户不直接执行这些命令。Claude Code 根据项目 Skill 中的流程说明，通过 Bash 调用相应命令。CLI 负责完整参数解析和 JSON 输出；`PreToolUse` 只判断该请求能否进入控制器，不重复实现参数和业务规则。第一阶段不运行 MCP Server，也不需要用户启动或停止常驻进程。

#### 第一阶段交付的命令

| 命令 | 作用 |
| --- | --- |
| `research-workflow init --topic <ID>` | 为已有计划的新 Topic 建立 `待确认` 状态，不导入既有 Topic |
| `research-workflow status --topic <ID>` | 返回权威阶段、版本、当前对象哈希和允许的下一步 |
| `research-workflow check --topic <ID>` | 只读检查当前工作区，不保存通过结论 |
| `research-workflow confirm-plan --topic <ID> --event-id <ID> --expected-revision <N> --expected-plan-sha256 <HASH>` | 记录 Claude Code 根据用户自然语言提交的计划确认；首次进入 `调研中`，修订后重新确认 |
| `research-workflow confirm-research --topic <ID> --event-id <ID> --expected-revision <N> --expected-research-sha256 <HASH>` | 记录调研确认并进入 `方案中` |
| `research-workflow submit-review --topic <ID> --event-id <ID> --expected-revision <N>` | 请求 `调研中 → 调研审查` |
| `research-workflow return-for-evidence --topic <ID> --event-id <ID> --expected-revision <N> --reason <TEXT> --source <ID>... --scope-impact <TEXT>` | 请求 `调研审查 → 调研中` |
| `research-workflow pause --topic <ID> --event-id <ID> --expected-revision <N> --reason <TEXT>` | 保存原阶段和暂停原因 |
| `research-workflow resume --topic <ID> --event-id <ID> --expected-revision <N>` | 重新检查输入并恢复原阶段 |
| `research-workflow project --topic <ID>` | 重新生成投影，不改变权威阶段 |
| `research-workflow verify --topic <ID>` | 核对记录、版本链和投影，报告当前输入是否变化 |
| `research-workflow host-hook` | 仅供项目 Hook 配置调用；通过 Bash 直接调用时由 `PreToolUse` 拒绝 |

#### 完整生命周期保留的后续命令

这些命令属于完整协议，但不随第一阶段获得实现授权。对应阶段开放前，CLI 不得让它们产生接受记录或阶段变化。

| 命令 | 后续实施时的固定语义 |
| --- | --- |
| `research-workflow confirm-design --topic <ID> --event-id <ID> --expected-revision <N> --expected-design-sha256 <HASH>` | 用户确认当前设计后进入 `方案确认`，旧确认不能覆盖修订后的设计 |
| `research-workflow start-validation --topic <ID> --event-id <ID> --expected-revision <N> --expected-design-sha256 <HASH>` | 已确认设计包含验证范围且确认仍有效时进入 `验证中`，不另用未版本化的范围说明 |
| `research-workflow return-to-design --topic <ID> --event-id <ID> --expected-revision <N> --reason <TEXT>` | 从 `方案确认`、`验证中` 或 `实现中` 返回 `方案中`，使相关旧确认和结论失效 |
| `research-workflow start-implementation --topic <ID> --event-id <ID> --expected-revision <N> --expected-validation-sha256 <HASH>` | 当前验证满足验收条件时进入 `实现中` |
| `research-workflow return-to-validation --topic <ID> --event-id <ID> --expected-revision <N> --reason <TEXT>` | 实现中发现验证不足时返回 `验证中`，记录缺失场景 |
| `research-workflow accept-delivery --topic <ID> --event-id <ID> --expected-revision <N> --expected-delivery-sha256 <HASH>` | 用户验收当前交付版本后进入 `已稳定` |
| `research-workflow abandon --topic <ID> --event-id <ID> --expected-revision <N> --reason <TEXT>` | 用户决定不采用时进入终态 `不采用`，保留原因和材料 |
| `research-workflow migrate-workflow --topic <ID> --event-id <ID> --expected-revision <N> --target-workflow-version <N> --target-workflow-sha256 <HASH>` | 用户确认规范升级后执行兼容性检查并改变 Topic 的规范绑定，不直接改变研究阶段 |

`return-for-evidence` 在后续阶段还承担 `方案中 → 调研中`，`pause` 和 `resume` 按完整生命周期扩展到其他活动阶段。每次扩展仍需实现对应检查、动作约束和测试，不能仅因命令已经列出就提前放行。开始验证只使用已确认设计中的验证范围；进入实现前，后续阶段还必须定义机读的验证结论及验收规则，工具不能接受 Claude Code 的口头通过声明。

除 `init` 外，所有阶段迁移、确认、不采用和规范迁移命令必须携带唯一 `event_id` 和调用方读到的 `expected_revision`。确认命令还必须携带此前展示的对象哈希。`init` 失败时不建立 `state.json`，也不产生迁移记录，修正后可以用同一命令重试。其他已拒绝的请求需要使用新 `event_id` 重试，不改写旧记录；正文变化后需要 Claude Code 重新取得状态，并在用户仍确认新版本时提交新事件。

`init` 将 Topic 绑定到当前 [`WORKFLOW.md`](../../WORKFLOW.md) 的规范版本和文档哈希。之后普通迁移同时核对 Topic 绑定版本、当前规范版本和工具支持版本：绑定不受支持时返回 `WORKFLOW_VERSION_UNSUPPORTED`；当前规范与绑定版本不同，即使两个版本都受支持，也返回 `WORKFLOW_VERSION_MISMATCH`，不能混用两套语义。此时只有 `migrate-workflow` 能在用户确认后改变绑定。规范迁移以当前规范文档为目标，命令中的目标版本和目标哈希必须与它一致；旧状态必须可完整读取，目标版本必须受支持并通过该目标版本显式实现的兼容性检查。兼容性由具体版本的迁移逻辑判断，不从文本差异猜测，也不要求仍能执行旧规范的全部规则。规范文档无法读取或版本字段无效时返回 `WORKFLOW_SPEC_INVALID`，不能猜测规范继续迁移。

`status` 返回 Topic 绑定版本、实际读取的规范哈希和工具支持版本；发现绑定与当前规范不一致时给出诊断，不把普通迁移列为可执行的下一步。

`check` 按当前阶段选择已经适用的内容规则：`待确认` 只检查计划及 `DOC-001`；进入调研后再运行 `SRC-001`、`SRC-002`、`EVD-001` 和 `REQ-001`，尚未到阶段的文档缺失不作为违规。它不执行必须结合具体迁移事件判断的 `GATE-001`。`check` 的结果只用于诊断，实际迁移仍需重新执行该事件要求的完整规则集。

### 4.3 第一阶段实现的迁移

完整生命周期及其迁移条件见 [`state-machines.md`](state-machines.md)。下表定义第一阶段实际开放的事件和检查规则；尚未实施的迁移保持关闭，不代表它们不属于整体方案。

| 当前阶段 | 事件 | 目标阶段 | 必需条件 |
| --- | --- | --- | --- |
| 无受控记录 | `initialize` | `待确认` | Topic 目录和计划存在，尚无 `state.json` |
| `待确认` | `confirm-plan` | `调研中` | Claude Code 根据用户自然语言提交确认；预期计划哈希和状态版本与当前一致；`DOC-001`、`GATE-001` 通过 |
| `调研中` | `confirm-plan` | `调研中` | 计划已修订；Claude Code 根据用户自然语言重新提交确认；新的计划哈希和状态版本匹配；`DOC-001`、`GATE-001` 通过，旧确认失效 |
| `调研中` | `submit-review` | `调研审查` | 六项规则全部通过，来源均为完成或明确缺口 |
| `调研审查` | `return-for-evidence` | `调研中` | 待回答问题、涉及来源和范围影响均已记录 |
| `调研审查` | `confirm-research` | `方案中` | Claude Code 根据用户自然语言提交确认；预期调研哈希和状态版本与当前一致；六项规则全部通过 |
| `待确认`、`调研中`、`调研审查` | `pause` | `暂停` | 保存原阶段和恢复条件 |
| `暂停` | `resume` | 保存的原阶段 | 重新执行回到该阶段所需规则，输入或确认失效时拒绝 |

恢复所需规则按原阶段确定：回到 `待确认` 运行 `DOC-001`；回到 `调研中` 运行 `DOC-001`、`GATE-001`、`EVD-001`、`SRC-002`；回到 `调研审查` 运行六项规则。第一阶段不开放 `方案中` 的暂停恢复。

### 4.4 第一阶段实现的六项规则

| 规则 | 第一阶段自动判定 | 不承诺判断 |
| --- | --- | --- |
| `DOC-001` | Markdown 清单、围栏、空白、末尾换行、相对链接、标题锚点和文件存在性 | 文章质量、术语是否易懂 |
| `GATE-001` | 状态迁移、事件身份、确认事件、对象版本和必需规则 | 用户是否充分理解技术内容 |
| `SRC-001` | 来源覆盖方式的必填字段、候选处置、阅读记录、缺口和完成条件 | 排除理由是否在语义上充分 |
| `SRC-002` | 计划、案例、调研资料表和来源索引之间的来源标识关联 | 两段文字是否真正支持同一结论 |
| `EVD-001` | 来源事实、本质推导、项目约束和运行事实各自的定位字段 | 证据是否足以支持结论强度 |
| `REQ-001` | 正式需求表的七个独立表头、七列分隔行和数据行、编号、名称、分类、非空正文、示例、主要依据和限定，以及 P/I/F/N 引用 | 名称是否完整表达核心语义、示例是否足够具象、八类研究问题是否真正回答、两域是否共用一致模型、需求是否由问题域推导、条目是否仅为设计约束 |

`REQ-001` 不用关键词数量或名称长度代替语义判断。第一阶段只拒绝表头或列结构错误、空字段和引用缺失，不因名称缺少某个固定词语就判违规，也不根据“隔离”“解耦”“约束”等词判断条目是否仅为设计约束。需求与设计约束的分类由调研审查负责，未来语义规则的设计范围见规则目录。`主要依据`是 `EVD-001` 的证据分析字段；`限定`只承载证据缺口、未读范围、未决策略、运行验证限制和适用限制，没有额外限定时填写“无补充限定”，不能为了通过证据检查而把案例链接只写在限定中。

设计约束使用独立 C 编号和五列表格，不计入 F/N 需求数量，也不纳入 `REQ-001` 的正式需求表解析。C/P/I 引用用于追踪问题，F/N 引用图不吸收 C 编号；这项结构区分不代表工具已经理解约束内容或确认其权威依据。

本次需求名称规则和七列表格只细化研究材料的内容结构，不改变阶段、确认关卡、允许动作或控制器机读迁移条件，规范版本保持 1。通用叙述性表格是否拆列需要字段语义判断，不在 `DOC-001` 中全局禁止含“与”的表头；后续评估范围见[规则目录](rule-catalog.md#八待工作项叙述性表格的单列单义)。

表格校验只硬编码跨 Topic 的固定契约。`REQ-001` 的七列表头属于这种契约；设计问题、领域模型、实现比较和候选方案等叙述性表格不属于工具识别范围。`control/sources.json` 是计划来源的机器可读清单，`SRC-002` 按完整标识核对这些来源是否出现在计划正文，不解析计划表格，也不把计划展示表头当成协议。综合资料表使用 `<!-- research-workflow: research-sources -->` 标识角色，标记与表头之间允许空白行，但中间出现其他非空正文时不得识别后续表格。工具只读取首列 `source_id`，不限制其余展示表头。现有受控正文和新模板都写入该标识；未标识表格不参与这项关联检查，不保留按历史表头识别的兼容分支。

八类研究问题是否得到直接回答、问题域与解决方案域是否归属正确、两域是否使用同一套概念和操作语义、需求是否能回到调用方与场景，以及评价是否区分两域，均属于调研综合和调研审查的语义要求。第一阶段不为此增加标题、关键词或固定表头阻断规则，也不调用模型；语义审查未完成的材料不能仅凭六项确定性规则通过就视为可以进入设计。

## 五、接口与数据交换 Schema

以下 JSON 是第一阶段协议形状，字段名固定为 snake_case。实现时用 Rust 类型序列化和反序列化，不拼接 JSON 字符串。Hook 输入允许 Claude Code 增加本设计未使用的字段，但必需字段缺失或类型错误时不得执行受控动作。

### 5.1 Hook 输入

`PreToolUse` 和 `PostToolUse` 都包含 `hook_event_name`、`tool_name`、`tool_input`、`tool_use_id`、`cwd` 和会话字段。`PostToolUse` 还包含 `tool_response`；工具只用它识别实际结果，不依赖可能不完整的 Bash 变更清单执行规则。

`PreToolUse` 的公共输入示例：

```json
{
  "session_id": "abc123",
  "prompt_id": "550e8400-e29b-41d4-a716-446655440000",
  "cwd": "/absolute/repository",
  "hook_event_name": "PreToolUse",
  "tool_name": "Write",
  "tool_input": {
    "file_path": "/absolute/repository/docs/topics/TEST-001/00-research-plan.md",
    "content": "..."
  },
  "tool_use_id": "toolu_01ABC123"
}
```

| `tool_name` | 必需的工具输入 | 工具判定 |
| --- | --- | --- |
| `Write`、`Edit` | 绝对 `file_path` | 规范化路径，映射 Topic，应用阶段动作表；`PostToolUse` 在成功写入后选择相关规则 |
| `NotebookEdit` | 绝对 `notebook_path` | 使用与文件写入相同的阶段约束；第一阶段不处理笔记本单元格内容规则 |
| `Read` | 绝对 `file_path` | 普通项目路径放行；`external/` 路径拒绝并返回带 Topic 的替代方式 |
| `Grep`、`Glob` | `path` 或默认 `cwd` | 普通项目路径放行；`external/` 路径拒绝并返回带 Topic 的替代方式 |
| `Bash` | `command` 字符串 | 识别控制器命令、受控路径写入、`external/` 访问和 `RESEARCH_TOPIC`；成功后对研究材料修改执行即时检查 |
| `Agent` | `prompt`、`description`、`subagent_type` | 从 `Research-Topic:` 行取得 Topic，检查当前阶段和计划确认 |

缺少必要字段、路径无法规范化、受控命令无法解析或状态不可读时默认拒绝。任何工具调用都不能直接写 `state.json` 或 `STATUS.md`。Bash 涉及受控路径时，必须识别重定向、常见写入命令以及 `obsidian create`、`append`、`prepend` 等变更操作，并应用同一阶段表；纯读取可以执行，访问 `external/` 仍需有效 Topic。工具不声称理解任意 Shell 混淆，无法可靠分类的受控命令按拒绝处理。

Git 命令还要区分作用对象，不能把所有非只读命令都当成研究材料写入。`git add`、`git restore --staged`、不带工作区改写模式的 `git reset` 和 `git rm --cached` 只修改 Git 索引或相关仓库元数据，不改变研究正文，因此即使参数包含受控路径也不应用阶段写入限制；它们也不触发 `PostToolUse` 的研究材料检查。默认 `git restore`、同时指定 `--worktree` 的形式、`git reset --hard`、`--merge` 或 `--keep`，以及普通 `git rm` 仍会改写工作区，必须按受控路径检查。只放行单独、可解析的索引命令；包含 Shell 操作符的复合命令、无法确认的选项形式和其他 Git 写操作仍按无法可靠分类拒绝，不能借索引操作夹带工作区修改。提交和推送本身不是 Topic 阶段迁移，仍须由用户另行明确要求，工具不自动生成或授权这些操作。

`PostToolUse` 与 `check` 使用同一个只读规则执行器，但只返回本次诊断，不保存检查记录。它不能因为一次写入成功就修改 `revision` 或阶段。

### 5.2 Hook 输出

普通允许动作不输出控制决策，继续 Claude Code 原有流程。

`PreToolUse` 拒绝：

```json
{
  "hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "deny",
    "permissionDecisionReason": "TEST-001 当前为待确认，不能创建 01-research.md"
  }
}
```

`PostToolUse` 发现违规时返回诊断，不使用 `permissionDecision`，也不声称撤销了已经完成的写入：

```json
{
  "hookSpecificOutput": {
    "hookEventName": "PostToolUse",
    "additionalContext": "REQ-001：docs/topics/TEST-001/01-research.md:42:3：F03 的示例为空。修复后仍需重新执行迁移检查。"
  }
}
```

即时检查没有问题时可以不输出控制决策；需要向 Claude Code 明确反馈时，使用同一形状的 `additionalContext` 返回通过摘要。`additionalContext` 只保留少量可执行诊断，长度必须低于官方 10,000 字符上限；诊断过多时返回总数、首批位置和执行 `check` 获取完整结果的提示。确认命令的迁移结果使用下一节的 CLI JSON，不使用 Hook 输出传递阶段结论。

### 5.3 CLI 结果

CLI 在 stdout 返回一个 JSON 对象，诊断同时可由 Claude Code 展示给用户：

```json
{
  "schema_version": 1,
  "workflow_version": 1,
  "workflow_sha256": "<HASH>",
  "supported_workflow_versions": [1],
  "topic": "TEST-001",
  "command": "submit-review",
  "result": "accepted",
  "phase": "调研审查",
  "revision": 2,
  "object_versions": {
    "plan_sha256": "<HASH>",
    "research_sha256": "<HASH>"
  },
  "diagnostics": []
}
```

| 字段 | 含义 |
| --- | --- |
| `workflow_version` | 本次请求使用的 Topic 规范绑定版本 |
| `workflow_sha256` | 本次实际读取的规范文档哈希；规范迁移时用于核对目标文本 |
| `supported_workflow_versions` | 当前工具支持的规范版本数组，`status` 用它与 Topic 绑定版本对照 |
| `result` | `passed`、`violations`、`accepted`、`rejected`、`check_failed` 或 `projection_stale` |
| `phase` | 处理后的权威阶段；拒绝时保持原阶段 |
| `revision` | 处理后的权威版本；只有接受的迁移增加 |
| `object_versions` | 本次实际核对的对象哈希，只读命令可返回当前值 |
| `diagnostics` | 结构化诊断数组，成功时为空 |

`status`、`check`、`project` 和 `verify` 正常完成时使用 `passed`；`check` 或 `verify` 发现违规、记录不一致、当前输入变化或投影差异时使用 `violations`，`status` 发现当前规范与 Topic 绑定不一致时也使用 `violations`。无法完成检查时使用 `check_failed`。变更命令接受或拒绝时分别使用 `accepted`、`rejected`；权威状态已经更新但投影生成失败时使用 `projection_stale`。

参数解析失败或规范读取失败可能发生在识别 Topic、阶段或状态版本之前。这时相应字段使用 `null`，不得填入猜测值；`result` 为 `check_failed`，诊断给出实际错误。CLI 对 `passed`、`accepted` 和 `projection_stale` 使用退出码 0，对 `violations` 和 `rejected` 使用 1，对 `check_failed` 使用 2。调用方仍以 stdout 的 JSON 为权威结果，不能只凭退出码判断迁移是否接受。Hook 使用 5.2 的协议，不套用这些 CLI 退出码。

单条诊断：

```json
{
  "code": "REQ-001",
  "topic": "TEST-001",
  "path": "docs/topics/TEST-001/01-research.md",
  "line": 42,
  "column": 3,
  "message": "F03 的示例为空",
  "remediation": "补充包含输入、操作和可观察结果的示例"
}
```

未运行、已过期和取消都不能作为通过依据。第一阶段没有 LLM 调用，因此没有模型超时或费用分支。

### 5.4 权威状态 `state.json`

每个受控 Topic 只有一个权威状态文件：

```text
docs/topics/<topic>/
├── 00-research-plan.md
├── 01-research.md
├── 02-design.md
├── 03-validation.md
├── 04-delivery.md
└── control/
    ├── state.json       # 只能由工具写入
    ├── sources.json     # Claude Code 可以编辑的来源覆盖输入
    └── STATUS.md        # 工具生成的展示投影
```

```json
{
  "schema_version": 1,
  "workflow_version": 1,
  "topic": "TEST-001",
  "phase": "调研中",
  "revision": 1,
  "resume_phase": null,
  "records": [
    {
      "sequence": 1,
      "event_id": "init:TEST-001",
      "event_type": "initialize",
      "workflow_version": 1,
      "workflow_sha256": "<HASH>",
      "actor": "claude-code",
      "expected_revision": 0,
      "result_revision": 0,
      "from_phase": null,
      "requested_phase": "待确认",
      "object_versions": {},
      "input_manifest": [],
      "rule_results": [],
      "confirmation": null,
      "decision": "accepted",
      "reason_codes": [],
      "recorded_at": "RFC3339 时间"
    }
  ]
}
```

每条记录保存 Topic、事件、触发者、规范版本和规范文档哈希、原阶段、请求阶段、预期版本、结果版本、对象版本、输入清单、实际执行的规则及诊断、确认信息、处理结果、原因和时间。`expected_revision` 是请求基于的状态版本，`result_revision` 是本次处理完成后实际适用的状态版本；过期请求被拒绝时两者可以不同，重复该请求仍返回第一次记录的真实结果版本。普通迁移的规范字段保存当前绑定及实际读取的文本哈希；规范迁移的规范字段保存目标版本及目标文本哈希，另存迁移前的 `previous_workflow_version`，用于连接版本链。规范迁移不直接改变研究阶段。拒绝也保留记录。

`input_manifest` 和 `rule_results` 的数组元素分别为：

```json
{
  "path": "docs/topics/TEST-001/01-research.md",
  "sha256": "<HASH>"
}
```

```json
{
  "rule_id": "REQ-001",
  "rule_version": 1,
  "manifest_sha256": "<HASH>",
  "status": "passed",
  "diagnostics": []
}
```

`manifest_sha256` 对该规则实际使用的排序输入清单计算，诊断复用 5.3 的结构。`object_versions` 按事件包含 `plan_sha256`、`research_sha256`、`design_sha256`、`validation_sha256`、`delivery_sha256` 中的相关项；第一阶段只产生计划和调研版本，没有涉及或尚未生成的对象不填写。

用户确认记录的 `confirmation` 形状。完整协议中的 `kind` 为 `plan`、`research`、`design`、`delivery`、`workflow` 或 `abandon`，分别对应计划、调研、设计、交付验收、规范迁移和不采用决定；第一阶段只接受前两种，其余事件保持关闭。`workflow` 的 `object_sha256` 是目标规范文档哈希，`abandon` 的 `object_sha256` 为 `null`，其余确认必须绑定对应对象哈希：

```json
{
  "kind": "plan",
  "submitted_by": "claude-code",
  "object_sha256": "<HASH>"
}
```

`submitted_by` 只表示确认命令由 Claude Code 根据用户自然语言提交，不表示工具独立验证了用户身份。`init` 使用固定的 `init:<Topic>` 事件标识，其他变更事件的 `event_id` 由调用方提供；相同事件标识和相同请求返回第一次结果，不重复迁移。`sequence` 对接受和拒绝记录连续递增，`revision` 只在接受的迁移上增加。

### 5.5 来源覆盖输入 `sources.json`

```json
{
  "schema_version": 1,
  "topic": "TEST-001",
  "sources": [
    {
      "source_id": "example-project",
      "case_path": "../../research/implementations/example/README.md",
      "coverage": "fixed_version_tree",
      "material_types": ["source", "test"],
      "commit": "40 位提交哈希",
      "tree_paths": ["packages/core/loop/"],
      "catalog_url": null,
      "catalog_read_at": null,
      "selection_reason": null,
      "candidates": [
        {
          "locator": "packages/core/loop/src/lib.rs",
          "disposition": "adopted",
          "reading_ref": "../../research/implementations/example/README.md#实际阅读记录",
          "reason": null
        }
      ],
      "gaps": [],
      "outcome": "complete"
    }
  ]
}
```

- `source_id` 在计划来源表、案例基本信息、调研资料表和来源索引中使用同一值。

`sources.json` 是受控 Topic 的结构化覆盖判定输入；案例 Markdown 保存实际阅读范围、证据和技术分析；`docs/research/sources.md` 保存跨专题来源索引。三者通过 `source_id` 和路径关联，任何一份都不能代替另外两者的内容。`SRC-001` 判断结构化覆盖条件，`SRC-002` 检查跨文档关联；工具不把索引中存在一行当作来源已经完成。
- `case_path` 和 `reading_ref` 的路径部分相对于 Topic 目录解析；写入 `input_manifest` 前统一转换成仓库根目录相对路径。
- `coverage` 只有 `fixed_version_tree`、`official_catalog`、`targeted_selection`，分别对应固定版本路径核对、官方目录筛查和定向选读。
- `outcome` 只有 `complete`、`explicit_gap`、`incomplete`；前两者允许提交审查，`incomplete` 阻止迁移。
- `disposition` 只有 `adopted`、`excluded`、`pending`。采用候选必须有 `reading_ref`，排除候选必须有 `reason`；`pending` 存在时不能声明完成。
- `gaps` 的每项包含字符串 `evidence`、非空字符串数组 `questions` 和字符串 `required_condition`，分别记录缺少的证据、受影响的问题和继续所需条件；`explicit_gap` 时至少有一项。
- 定向选读记录 `selection_reason`；官方目录筛查记录 `catalog_url`、`catalog_read_at` 和候选处置；固定版本路径核对记录 `commit`、`tree_paths` 和候选处置。

### 5.6 状态投影 `STATUS.md`

`STATUS.md` 至少包含 Topic、规范绑定版本、当前阶段、`revision`、当前对象哈希、最近一次接受或拒绝结果、诊断摘要和允许的下一步。它由 `state.json` 生成，不是第二份权威数据。固定形状为：

```text
# <Topic> 研究状态

- 规范版本：<WORKFLOW_VERSION>
- 阶段：<PHASE>
- 状态版本：<REVISION>
- 计划哈希：<PLAN_SHA256>
- 调研哈希：<RESEARCH_SHA256 或未生成>
- 最近结果：<RESULT>
- 诊断摘要：<无或逐条摘要>
- 允许的下一步：<动作列表>
```

工具第一阶段不自动改写 `docs/topics/README.md` 或 `docs/CURRENT_STATUS.md`。真实 Topic 接入时，由 Claude Code 按开发工作流同步索引、模板和进度文档；工具仍只写受控 Topic 的权威状态与投影。锁文件和临时文件只放在同一 `control/` 目录并加入 Git 忽略规则，不作为研究事实。

## 六、版本、原子性与异常语义

### 6.1 对象版本

所有哈希使用 SHA-256，路径使用相对于仓库根目录的 UTF-8 路径并统一为 `/` 分隔。

- `plan_sha256`：`00-research-plan.md` 当前字节的哈希。
- `research_sha256`：按计划、调研正文、`sources.json` 和覆盖记录引用的案例文件生成排序清单，再对“路径、文件哈希”逐项计算总哈希。
- `design_sha256`：`02-design.md` 当前字节的哈希；设计修订后旧设计确认失效。
- `validation_sha256`：由 `03-validation.md` 及其中以相对链接明确列出的运行结果文件生成排序清单，再计算总哈希；未列出的文件不能作为进入实现的验收依据。
- `delivery_sha256`：由 `04-delivery.md` 及其中以相对链接明确列出的交付记录生成排序清单，再计算总哈希；用户验收绑定该版本。
- `input_manifest`：一次迁移实际读取的完整文件清单及各自哈希。每条规则结果记录自己使用的清单哈希和规则版本。

第一阶段只计算计划与调研版本。其余对象版本属于完整协议，在对应阶段开放时实现，不提前生成空文档或伪造版本。

全局来源索引参与 `SRC-002` 和迁移检查，但不计入 `research_sha256`，避免无关来源的索引变化使已有调研确认失效。

`DOC-001` 包含 Git 跟踪和未跟踪的项目 Markdown，排除 `.git/`、`.obsidian/`、`target/`、`external/` 及明确配置的生成目录。其他规则只读取当前 Topic 关联的输入。

### 6.2 工作流规范版本

- `schema_version` 标识存储和接口结构，`workflow_version` 标识阶段、确认与动作约束的语义，`rule_version` 标识单项检查算法；三者不能相互替代。
- `init` 从 `WORKFLOW.md` 读取规范版本，并将 `workflow_version` 固定写入 Topic 状态。普通事件还读取当前规范文本并记录 `workflow_sha256`，用于审计实际读取的内容。
- 只澄清文字，或细化研究材料的内容结构、人工语义审查要求，且不改变阶段、确认关卡、允许动作、控制器事件或机读迁移规则时，保持规范版本不变，新事件记录新哈希即可；这类修订不改变工具接受条件，工具接受也不代表语义审查通过。上述流程语义或控制器行为约束发生变化时，必须按工作流确认并递增版本。工具不能从文本差异自动判断语义是否变化，这项分类属于规范修订和用户确认；如果应当递增而没有递增，工具只能发现哈希变化，不能替代人的语义判断。
- 普通迁移要求 Topic 绑定版本受工具支持、当前规范可解析，并且当前规范版本与绑定相同。绑定不受支持时返回 `WORKFLOW_VERSION_UNSUPPORTED`，当前规范与绑定不同则返回 `WORKFLOW_VERSION_MISMATCH`；规范缺失、版本字段无效或哈希计算失败时返回 `WORKFLOW_SPEC_INVALID`。
- `migrate-workflow` 以当前 `WORKFLOW.md` 为目标，目标参数必须匹配其实际版本和哈希。它执行目标版本明确实现的兼容性检查并原子更新绑定，不直接改变研究阶段。已有 Topic 不自动升级；旧规范可以停止普通迁移，但旧状态仍须可读，工具不能因为只认识新版本就丢弃旧记录。
- `verify` 核对每条记录的规范字段、规范迁移前后版本和投影链，并报告当前工具是否支持 Topic 绑定版本；没有历史规范正文时，不得声称重新验证了旧规范文本或语义。

### 6.3 当前快照

每次普通迁移按以下顺序执行：

```text
取得 Topic 文件锁
→ 读取权威状态并核对规范绑定、事件标识、预期版本和迁移表
→ 枚举并读取输入，固定内存快照和哈希
→ 核对用户确认及对象版本
→ 在同一内存快照上执行必需规则
→ 重新枚举并读取输入，比较快照
→ 输入不变且全部通过：原子写入接受记录和新状态
→ 任一条件失败：原子写入拒绝记录，阶段不变
→ 从最新权威状态重新生成 STATUS.md
```

输入在检查期间变化时返回 `INPUT_CHANGED`，规范文档也是输入的一部分。工具不读取调用方提交的检查报告，也没有“跳过检查”参数。规范迁移使用相同的文件锁、快照复核和原子记录，但执行目标版本的兼容性检查，不伪装成普通研究迁移。

### 6.4 原子写入与并发

- 文件锁覆盖状态核对、检查和记录写入。
- 新 `state.json` 先写入同目录临时文件，完整写入并同步后，再以原子重命名替换旧文件。
- 崩溃发生在替换前，旧状态保持有效；发生在替换后，新状态必须完整。启动时只读取 `state.json`，不从临时文件恢复阶段。
- 两个迁移事件携带同一 `expected_revision` 时只能一个接受，另一个返回 `STALE_REVISION`。
- 相同事件标识和相同请求返回第一次结果；相同事件标识携带不同请求返回 `EVENT_ID_REUSE`。
- 研究正文不加锁；写入前第二次读取发现变化就拒绝迁移。

### 6.5 投影失败与历史限制

`STATUS.md` 在权威状态提交后生成。投影写入失败时，权威迁移不回滚；调用返回 `projection_stale`，后续 `status` 明确显示投影过期，`project` 可以重试，`verify` 能发现缺失或差异。

历史记录保存版本和诊断，但不保存历史正文。因此 `verify` 只核对记录结构、规范版本链和投影，不声称能够重跑旧正文检查或重新验证旧规范文本；需要重新判断内容时，必须对当前工作区运行 `check` 或发起迁移。

## 七、宿主配置与信任边界

### 7.1 项目集成文件

项目集成使用共享配置 `.claude/settings.json` 和 `.claude/skills/research-workflow/SKILL.md`。第一阶段采用以下配置：

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Write|Edit|NotebookEdit|Read|Grep|Glob|Bash|Agent",
        "hooks": [
          {
            "type": "command",
            "command": "${CLAUDE_PROJECT_DIR}/target/debug/research-workflow",
            "args": ["host-hook"],
            "onFailure": "block"
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "Write|Edit|NotebookEdit|Bash",
        "hooks": [
          {
            "type": "command",
            "command": "${CLAUDE_PROJECT_DIR}/target/debug/research-workflow",
            "args": ["host-hook"],
            "onFailure": "block"
          }
        ]
      }
    ]
  }
}
```

第一阶段直接使用已构建的 debug 二进制，避免每次 Hook 都运行 Cargo；启用前必须完成构建和测试。CLI 每次调用独立启动并读取持久状态，不需要常驻进程。项目 Skill 只提供指令，不拥有进程或状态生命周期。

### 7.2 控制边界

本设计信任 Claude Code 按用户自然语言提交确认，不独立验证用户身份，也不防止用户主动关闭 Hook、使用系统编辑器或绕过整个系统。用户通过 `@文件` 显式提供的内容不经过 `PreToolUse`，属于用户直接向会话提供材料，不被描述成工具已经控制的研究动作。外部编辑器和其他进程可以修改工作区，迁移时的重新读取与哈希比较会发现输入变化。

工具防止的是正常研究过程中的遗漏、误操作、版本过期和异常恢复不一致。如果未来需要验证不可信宿主或自动化来源，应单独设计安全边界，当前方案不增加消息拦截。

第一阶段不使用 `UserPromptSubmit`、`Stop`、`SessionStart` 或 `PreSkillShellCommand`，不引入 MCP Server，也不建设插件包。MCP 只能替换结构化调用入口，不能替代 Skill、Hook 或 Rust 核心；只有实际出现 CLI 参数错误、独立工具权限维护困难或跨 MCP 宿主复用需求时，才另行评估适配。无需为此提前抽象通用传输层。

本机 Claude Code 为 `2.1.337`，支持官方要求的 `onFailure: "block"` 和命令 `args` 数组。共享项目配置与项目 Skill 均放在仓库 `.claude/` 下；本设计不修改用户级配置。

## 八、验证设计

实现阶段使用临时目录中的独立 `TEST-001`，不向真实 Topic 写入测试确认。测试夹具可以构造标为测试数据的用户事件，但不能接入真实项目状态。

### 规则与迁移

- 六项规则分别具有通过、违规和必要边界样例，并断言路径、行列和原因。
- 三种来源覆盖方式分别检查必填字段；采用缺阅读位置、排除缺理由、候选未处置均不能完成。
- 未确认计划时，进入 `调研中`、通过 Bash 访问 `external/`、启动研究子代理、创建调研或设计文档均被拒绝。
- `Read`、`Grep`、`Glob` 直接访问 `external/` 时返回明确拒绝和带 Topic 的替代方式；普通项目读取不被误拦截。
- `调研中` 不能创建 `02-design.md`；`调研审查` 不能继续取证；进入 `方案中` 后才能创建设计文档。
- 旧状态版本、非法跳跃、覆盖不足、需求结构错误、证据缺失和检查失败均被拒绝。
- 计划修订后必须重新确认；重新确认前不能继续取证或修改案例、来源记录和综合；调研正文变化后旧调研确认不能进入 `方案中`。
- Topic 绑定版本不受支持或规范文档无效时，普通迁移分别返回 `WORKFLOW_VERSION_UNSUPPORTED`、`WORKFLOW_SPEC_INVALID`；当前规范版本与绑定不同但两者都受支持时返回 `WORKFLOW_VERSION_MISMATCH`。规范迁移只改变规范绑定，不改变研究阶段。
- 规范版本不变但文本哈希变化时，新事件记录新哈希，不自动判为不兼容；是否只是文字澄清由规范修订和用户确认负责，不设置工具自动识别语义变化的测试。目标规范不受支持、目标参数与当前规范不一致或目标版本的兼容性检查失败时，规范迁移不能接受。
- 第一阶段之外的确认、验证、实现、验收和规范迁移命令保持关闭；对应阶段开放后，分别验证设计修订退回、实现中退回验证或设计，以及交付确认绑定当前版本。开始验证只使用已确认设计中的验证范围；进入实现必须依据机读验证结论和验收规则，口头通过声明不能接受。
- `SRC-002` 从 `control/sources.json` 读取来源，使用完整标识边界核对计划正文，避免子字符串误匹配；计划展示表头变化不影响关联结果。
- 带 `research-sources` 角色标识的综合资料表可以使用适合 Topic 的展示表头；标识与表头之间允许空白行，非空正文会阻断关联。缺少标识、资料表存在无结构化记录的来源或案例缺少匹配 `source_id` 时拒绝。未标识表格不参与这项检查，不按历史五列、六列或九列表头回退识别。
- `check` 按阶段选择规则，`待确认` 不因后续文档尚未创建而误报；迁移仍执行该事件要求的完整规则集。
- 补证退回保留问题、来源和范围影响；暂停恢复重新检查当前输入。

### Skill、CLI 与宿主协议

- Skill 的触发和不同自然语言表达转换属于启用后的真实宿主验收，需要单独说明模型调用；默认自动化测试只检查 Skill 配置和固定 CLI 请求夹具，不宣称验证了模型行为。用户始终不需要输入命令或固定句式。
- Skill 不触发时，`PreToolUse` 仍拒绝未授权动作；Skill 不得包含动态 Shell 注入、工具预授权或局部 Hook。
- CLI 对合法参数执行请求并返回一个 JSON 对象；缺参数、参数类型错误、文本引号和多值来源都有正反例，错误不能形成迁移。
- 确认命令携带错误的对象哈希、旧状态版本或在不允许的阶段提交时被拒绝；测试只验证事件和版本，不声称验证了用户身份。
- Claude Code 直接写入权威状态，或通过 Bash 直接调用 `host-hook`，均被拒绝。
- `PreToolUse` 允许执行 `submit-review` 不等于迁移通过；分别验证放行后接受和拒绝两条路径。
- `PostToolUse` 在 Write、Edit、NotebookEdit 和 Bash 文档修改后运行相关规则；通过摘要标明局部检查范围，违规时返回可定位诊断，检查失败时明确标记未完成。
- `PostToolUse` 不写权威状态、不保存通过结论，也不阻止后续迁移重新检查；Hook 失败不能撤销写入，后续迁移独立执行完整检查，检查仍失败时拒绝迁移。
- `additionalContext` 超长诊断按总数和首批位置截断，并提示执行 `check`，不能静默丢失检查失败状态。
- Bash 重定向、常见写入命令和 Obsidian 变更命令遵循同一阶段表；涉及受控路径但无法解析时拒绝。
- `PreToolUse` 缺失、崩溃、无效输出和超时时，受控动作失败关闭。

### 幂等与恢复

- 相同事件和相同请求重复提交，只保留第一次结果；相同事件标识携带不同请求返回 `EVENT_ID_REUSE`。
- 两个基于同一版本的不同迁移事件并发提交，只有一个接受。
- 在临时文件写入、原子替换和投影生成前后分别模拟崩溃；重启后只承认完整的 `state.json`。
- 删除或改写投影不会改变权威阶段，`verify` 能发现，`project` 能修复。
- 默认测试不访问网络、不调用真实模型、不产生 API 费用，也不自动提交或推送 Git。

## 九、设计依据与实施关卡

- Topic 阶段、计划与调研确认、设计确认、交付验收、来源覆盖方式和需求结构来自本仓库现行的 [`WORKFLOW.md`](../../WORKFLOW.md) 与 Topic、案例模板。
- 2026-12-06 读取 [Claude Code Hooks 官方参考](https://code.claude.com/docs/en/hooks)，核对 `PreToolUse`、`PostToolUse` 的触发时机、工具输入、决策输出、失败关闭、输出长度，以及 `@文件` 和 Skill 动态命令不经过 `PreToolUse` 的边界。本设计不使用 `UserPromptSubmit` 推断用户确认。
- 2026-12-06 读取 [Claude Code Skills 官方说明](https://code.claude.com/docs/en/skills)，核对项目 Skill 的发现、自动调用、支持文件和上下文生命周期；Skill 只承担流程引导，不作为确定性控制依据。
- 2026-12-06 读取 [Claude Code MCP 官方说明](https://code.claude.com/docs/en/mcp) 和 [插件说明](https://code.claude.com/docs/en/plugins)，确认 MCP 可以提供结构化工具，插件可以统一打包 Skill、Hook 和 MCP；二者都不是当前控制目标的必要能力，第一阶段不引入。
- 2026-12-06 读取 [Claude Code Settings 官方说明](https://code.claude.com/docs/en/settings)，确认共享项目配置位于 `.claude/settings.json`。本设计不修改用户级配置。

开始实施前需要用户确认：

1. 系统层只有用户、Claude Code 和 `research-workflow` 工具；Skill、CLI 和 Hook 都不是独立系统组件。
2. 文档是规范权威、工具控制执行、`state.json` 保存运行事实的边界，以及 `workflow_version`、规范迁移和版本不兼容时的失败关闭。
3. Skill 流程引导、CLI 调用、`PreToolUse` 执行前约束和 `PostToolUse` 写入后检查的分工，以及 Skill 未触发时控制仍然有效。
4. 自然语言确认的版本展示和命令转换、完整生命周期、阶段动作表、受控退回路径和两类 Hook 的失败语义。
5. 工具信任 Claude Code 对用户意图的解释，不承担用户身份验证；`external/` 的 Topic 识别和直接读取限制。
6. 单一 Crate 的命令、规则、状态和内部模块范围，第一阶段只开放指定控制链，不引入 MCP Server 或插件包。
7. Hook 输入输出、CLI 结果、五类对象版本、确认事件、`state.json`、`sources.json` 和投影的 Schema。
8. 当前工作区版本绑定、原子迁移、幂等、并发、恢复和历史限制。
9. 第一阶段不包含 CI，不修改现有 Topic，不自动提交或推送；真实 Skill 验收涉及模型调用时需要另行说明。

上述方案与第一阶段范围已于 2026-12-06 获得确认。第一阶段之后的命令和迁移继续关闭，开放前仍需完成对应设计、确认和验证。
