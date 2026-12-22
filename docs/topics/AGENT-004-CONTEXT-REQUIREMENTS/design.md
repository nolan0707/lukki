# 方案设计

> 以冻结并确认的需求基线（revision 48，`confirm-requirements-1`）为输入。步骤与细则见 [`../../workflow/design.md`](../../workflow/design.md) 与 [`../../workflow/contract-verification.md`](../../workflow/contract-verification.md)，领域模型要求见 [`../../workflow/domain-model.md`](../../workflow/domain-model.md)，验收标准见 [`../../rubrics/design-process.md`](../../rubrics/design-process.md) 与 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md)。
>
> 本文件只写当前有效的设计。修订历史、过程证据与各轮审查回应写入同目录的 `design-revisions.md`，正文保留结论和指针。

## 目标与非目标

目标：给出 Context 能力的对外契约与领域模型，使需求基线 F01—F07 的 57 个判定场景能在边界上被观察，并遵守设计约束 C01—C04。设计覆盖模型可见上下文的组装、指令与工具声明的修订与顺序、投影损失与来源关联、外部化引用与回读、请求快照与重试、溢出恢复、模型切换和取消、多口径预算与用量、来源与信任标注这些边界行为。

非目标：Loop 控制算法、Session 存储与恢复、Tools 执行框架、Runtime 调度、完整 Provider 协议转换（C03、C02）；具体提示词、压缩或摘要算法、Embedding 与向量数据库、长期记忆；多模态协议、缓存服务；持久化上下文实例记录（本次只在上下文实例内保留记录）。

## 使用方代码

各角色一段，写在 [`contract-verification/AGENT-004-context/tests/caller_roles.rs`](../../../contract-verification/AGENT-004-context/tests/caller_roles.rs)，原样编译运行。每段代码只经公开类型与对外操作编写：

- 应用调用方（`application_caller`）：组装 → 重试 → 记录溢出错误 → 切换模型（目标模型已注册，走成功路径）→ 读取修订与工具快照、冲突视图 → 取消 → 提交运行中输入 → 改变模型选择 → 报告迟到结果 → 投影 → 读取损失 → 外部化与回读 → 读取上下文、尝试、原始事实、活动历史与预算用量报告。覆盖 F01—F07。
- 指令与资料提供方（`instruction_provider`）：实现 `InstructionSource` 与 `MaterialSource`，读取自己的来源、作用域，从组装结果读取资料是否进入，并读取损失记录与自己在模型可见上下文中的条目。覆盖 F01、F03。
- 历史提供方（`history_provider`）：实现 `HistorySource`，提供原始事实与活动历史，并读取模型可见上下文中的历史投影与请求快照中的历史边界。覆盖 F03、F05。
- 工具提供方（`tool_provider`）：实现 `ToolSource`，读取工具快照、损失记录与调用记录，外部化并处理成功、失败与错误分支。覆盖 F02、F03、F04。
- 模型与 Provider（`model_provider`）：实现 `ModelSource`，经 `ProviderView` 读取请求条件与模型可见上下文；错误类别由应用调用方经 `record_model_error` 报告。覆盖 F01、F05。
- 外部内容存储方（`LocalStore`）：实现 `ExternalContentWriter` 与 `ExternalContentReader`，返回保存、读取、失效结果；需求角色表不把存储方列为适用对象，其结果是 F04 的前提。
- 观察与评价方（`observer_view`）：经 `ContextObserver` 读取上下文、尝试、损失、修订、工具快照、调用记录、引用、预算、切换记录、原始事实与活动历史。覆盖 F01—F07。

## 设计要求与设计问题

设计要求来自需求基线、设计约束与使用方代码：

- DR1（F01、F03）：模型可见上下文与原始事实、活动历史分开；生成内容带生成标注；Provider 协议转换不回写模型可见上下文或原始事实。
- DR2（F02）：指令与工具声明的顺序、修订种类与生效边界可观察；此前的请求记录不被后续修订改写；步骤工具快照分别给出可见声明与可执行集合及一致情况。
- DR3（F03）：每项投影改变的类别与来源关联（或关联不可用）可观察；原始内容不被改写；派生、合成与截断标注可区分；无改变时没有损失记录。
- DR4（F04）：外部化成功时模型可见上下文只含引用、预览、定位符与回读说明；保存失败不产生成功引用；失效类别与读取失败可区分；回读成功得到完整内容。
- DR5（F05）：每次尝试带请求快照；重试的条件保持与重新获取可观察；溢出恢复的压缩只在后续尝试；非溢出错误不产生恢复记录；模型切换前后条件、旧模型压缩与转换内容可观察；切换失败保留旧条件与待用输入；取消不移除已有记录；运行中输入、迟到结果、模型选择变化只在后续边界生效。
- DR6（F06）：六种计量口径分开；估算带锚点并在内容编辑后标为失效或重算；窗口、输出预留与自动压缩阈值分别表达；未报告的 Provider 用量为缺失而非零。
- DR7（F07）：来源、作用域、来源提供的优先级与信任标注按来源显示，不出现已裁决、已隔离或已认证的意思表示；冲突双方保留。
- DR8（C01、C02）：能力不依赖 Loop、Runtime 或具体 Provider 实现；核心不读 stdin、不打印 stdout、不退出进程；Provider 转换在核心之外。
- DR9（C03）：范围边界——不引入 Loop 控制算法、Session 存储与恢复、Tools 执行框架、Runtime 调度、Provider 协议转换、提示词或摘要算法、Embedding、长期记忆或多模态协议；外部存储只经端口，不内置存储格式与保留策略。
- DR10（C04）：不产生量化承诺——估算、投影与压缩只定义口径、状态与可观察结果，不给出准确率、保留率、阈值效果或因果结论。
- DR11（不变量）：已发出的尝试不被后续修订、重试、取消或投影改写；当前尝试的上下文可被投影与外部化修改，`outcome` 只随错误报告或取消更新且已失败或已取消后不再变化；原始事实与活动历史不被组装或投影修改；保存失败不产生引用；已裁决、已隔离、已认证没有对应字段或变体；每次投影操作恰好产生一条损失记录；步骤级操作作用于当前尝试。验收见 F02、F03、F04、F05、F07 与“可被推翻的断言与验证场景”。

设计问题与决策（编号 DQ，对应下文“决策记录”）：

| 问题 | 服务的需求 | 合格判据 | 硬约束 | 可自由选择 |
| --- | --- | --- | --- | --- |
| DQ1 同步还是异步 | 全部 | 使用方代码可写；不引入运行时 | C01 能力不依赖 Runtime | 并发原语 |
| DQ2 入口与角色划分 | 全部 | 各角色各有入口，观察与 Provider 只读 | C02 | 类型命名 |
| DQ3 记录存放与持久化边界 | F02、F03、F05 | 记录不被后续事实改写；无需持久化端口 | C03 | 记录结构 |
| DQ4 修订记录与生效边界 | F02 | 修订种类与生效边界可读；旧记录不变 | — | 生效边界表示 |
| DQ5 工具快照与调用对应 | F02 | 可见声明与可执行集合分别可见；不一致有信号 | — | 一致性表示 |
| DQ6 投影损失与内容标注 | F03 | 类别与来源关联；派生/合成/截断可区分 | — | 标注词汇 |
| DQ7 外部化引用与回读 | F04 | 引用不含完整内容；失败不产生引用；失效与读取失败可区分 | — | 引用字段 |
| DQ8 尝试生命周期 | F05 | 尝试分开记录；溢出恢复只进后续尝试；取消保留记录 | — | 错误类别枚举 |
| DQ9 模型切换与失败 | F05 | 旧模型压缩独立可见；转换带生成标注；失败保留旧条件 | — | 切换记录结构 |
| DQ10 预算与用量口径 | F06 | 六种口径分开；估算带锚点与失效；缺失非零 | — | 报告结构 |
| DQ11 来源与信任标注 | F07 | 标注按来源显示；无裁决/认证字段 | — | 标注类型 |
| DQ12 提供方端口划分 | 全部 | 端口可替换；按职责拆分；组合 trait 不新增方法 | C01、C02 | 端口方法命名 |
| DQ13 只读观察面与 Provider 视图 | F01、F05、F07 | 观察与 Provider 只读；Provider 只见中立上下文与条件 | C02 | 读取方法集合 |

假设登记：A1 上下文实例内的记录（步骤、尝试、损失、修订、引用、切换）只在实例生命周期内保留，不跨实例持久化；重新创建实例视为新的上下文实例（DQ3，推翻条件为出现跨实例恢复的确认需求）；A2 重试与溢出恢复是同一 `step` 的后续 `attempt`，模型切换产生新的 `step`（DQ8、DQ9，推翻条件为使用方代码要求切换仍属原步骤）；A3 取消只记录尝试终态，不执行额外清理（DQ8）；A4 模型能力或路由变化由调用方显式调用 `switch_model` 或 `change_model_selection` 表达，不由上下文推断（DQ9、DQ10）；A5 指令与工具内容的差异由提供方给出的 `RevisionKind` 表达，不要求上下文比较历史版本推断修订种类（DQ4）。以上假设在验证或实现阶段按各 DQ 推翻条件回溯。

## 决策记录

每个设计问题的“来源对照”按来源列出实际做法与证据编号，并写明采用、调整或拒绝及对照合格判据的评价；来源没有对应做法时写明“来源无对应”。证据编号见 [`evidence.md`](evidence.md)。

### DQ1 同步还是异步

- 候选：
  a. 同步返回 API（最简基线）
  b. 异步 API 并要求执行器
  c. 同步 API 加内部线程池
- 来源对照：来源的上下文投影与组装是模型请求前后的位置处理（E1、E7、E9、E13、E19、E23），没有把 Context 能力规定为异步调用；来源无“Context API 必须是异步”的对应做法，也无“Context 操作在单独线程执行”的证据条目。Provider 协议转换在边界之外异步进行不属于本能力。
- 候选比较：a 让七段使用方代码按顺序直接书写，调用返回即有结果；b 每处调用加 `.await` 并引入执行器依赖，违反 C01；c 引入线程与回调约定，需求未要求并行。
- 采用/调整/拒绝与判据评价：采用同步返回（本质推导：C01 禁止依赖 Runtime，使用方代码要求直接顺序书写）；拒绝 b、c。判据评价：a 满足“使用方代码可写、不引入运行时”；b 违反 C01；c 无需求依据且增加维护成本。
- 选择：a。
- 拒绝理由：b 违反 C01；c 没有需求依据，增加并发约定与维护成本。
- 后果与风险：调用方在调用线程上完成同步的上下文操作；提供方端口方法同步返回，可能因端口阻塞而等待；契约不提供期限、超时或中断在途调用（见 R18 自检）。风险：提供方实现若需异步 I/O，须在实现内部桥接或在调用方线程外准备数据；最简实现用单把锁串行化，不验证真实并发。
- 推翻条件：出现必须异步驱动上下文操作且不能在调用线程阻塞的已确认需求。

### DQ2 入口与角色划分

- 候选：
  a. 一个上下文对象承担全部操作（最简基线）
  b. 按角色拆成 `ContextCaller`（应用调用方）、`ContextObserver`（观察与评价方）、`ProviderView`（模型与 Provider 只读视图），由组合根函数 `context(ports)` 创建
  c. 每个操作一个自由函数
- 来源对照：来源把模型请求的输入准备、对模型可见的上下文与 Provider 请求分开（E1、E7、E9、E13、E19、E23），并区分调用方与观察者角色（E5、E12、E18、E22、E27 记录各来源的观察面与评价者）；来源无“上下文能力按本项目的角色拆成三个只读/可写入口”的对应做法；来源接口组织与扩展点见综合。
- 候选比较：a 让观察方与 Provider 也能调用组装、取消等操作，权限边界不清；c 每次调用都要传实例与全部参数；b 每个角色只拿到自己需要的操作。
- 采用/调整/拒绝与判据评价：采用角色分为调用方、观察方、Provider 视图（本质推导：需求适用对象不同）；拒绝 a（混放写与只读）、c（无持有者）。判据评价：b 满足“各角色各有入口，观察与 Provider 只读”。
- 选择：b。
- 拒绝理由：a 让只读角色持有写操作，违反观察与 Provider 的只读边界；c 无状态入口，调用方每次传标识。
- 后果与风险：同一上下文实例可有三个入口对象共享；观察方与 Provider 无法修改记录。风险：调用方需选择正确入口；角色误用只能经类型边界阻止，不能防止调用方同时持有多个入口。
- 推翻条件：需求合并角色或要求单一入口。

### DQ3 记录存放与持久化边界

- 候选：
  a. 记录保存在上下文实例内，不引入持久化端口（最简基线）
  b. 引入记录存储端口，由外部实现持久化
  c. 记录由调用方保存并回传
- 来源对照：来源的会话/历史记录与上下文投影分开（E1、E9、E13、E19、E23），上下文不负责保存会话存储；来源无“Context 持久化记录存储端口”的对应做法。需求 F05 只要求可观察尝试记录，不要求跨实例保留。
- 候选比较：a 满足 F05 的记录可观察与不被改写；b 增加无需求依据的端口与生命周期问题；c 把记录整理义务推给调用方。
- 采用/调整/拒绝与判据评价：采用实例内记录（本质推导：需求不要求跨实例持久化）；拒绝 b、c。判据评价：a 满足记录不被改写；b 无需求依据且违反最小；c 违反“能由结构保证的不留给调用方”。
- 选择：a。
- 拒绝理由：b 为未确认的未来需求引入端口；c 让调用方承担记录整理义务。
- 后果与风险：上下文实例销毁后记录不可读；跨实例恢复需由调用方重新组装。风险：调用方若期望历史跨实例保留会看不到；作为未解决限制登记。
- 推翻条件：出现跨实例读取或恢复上下文记录的已确认需求。

### DQ4 修订记录与生效边界

- 候选：
  a. 不记录修订，只在模型可见上下文显示当前值（最简基线）
  b. 每次组装比较提供方给出的指令与工具声明，按 `RevisionKind`（新增、更新、替换、退役）追加修订记录，生效边界为当前步骤与尝试，旧记录不修改
  c. 调用方显式提交修订日志
- 来源对照：来源把指令与工具声明的有序修订、作用域与替换退役提示作为输入（E2、E3、E8、E14、E20、E24），并保留步骤快照（E20）；来源没有本项目“实例内修订记录 + 生效边界”的对应接口；各来源排序与修订机制不同，不作为统一行为依据（限定）。
- 候选比较：a 不满足 F02-S3—S10“从修订记录看到新增/更新/替换/退役标注”；c 把整理义务交给调用方且与提供方重复；b 直接使用提供方给出的修订种类，比较上次所见决定是否记录。
- 采用/调整/拒绝与判据评价：采用修订记录按 `RevisionKind` 追加、生效边界为 {步骤, 尝试}（本质推导 + E2、E3、E14）；调整：不采用来源各自的排序字段，由提供方给出 `order`。判据评价：b 覆盖 F02-S1—S10。
- 选择：b。
- 拒绝理由：a 缺少修订历史，不满足 F02-S3—S10；c 要求调用方重复提供提供方已有信息。
- 后果与风险：提供方更新内容时必须改变 `revision` 或内容，否则不产生新记录；退役的指令与工具声明不进入后续上下文。风险：相同内容多次提供不产生新记录（按去重处理）；模型可见顺序依赖提供方 `order`。
- 推翻条件：需求要求上下文自行推断修订种类或保留修订差异内容。

### DQ5 工具快照与调用对应

- 候选：
  a. 只记录模型可见的工具声明（最简基线）
  b. 步骤工具快照分别记录可见声明与可执行集合（含实现标识），报告一致情况；调用记录按步骤快照的执行集合比较实际执行实现，得出对应或不一致
  c. 只记录可执行集合
- 来源对照：来源把模型可见声明与可执行集合分开（E8、E14、E20、E24），并在响应期间移除或替换工具时保留旧声明与旧调用对应步骤快照；来源无“调用记录显式给出对应/不一致信号”的统一接口。
- 候选比较：a 无法观察延迟、隐藏或路由裁剪（F02-S12）；c 无法观察模型可见声明；b 两者分别可见且调用对应可判定。
- 采用/调整/拒绝与判据评价：采用声明与执行分开（E8、E14、E20、E24）与步骤快照（E20）；调整：添加 `DeclarationConsistency` 与 `CallBinding` 显式信号（本质推导：F02-S11—S13）。判据评价：b 覆盖 F02-S11—S13。
- 选择：b。
- 拒绝理由：a、c 各缺一边，无法表达不一致与旧调用对应。
- 后果与风险：可执行集合每次调用从工具提供方读取，快照以最新一次组装为准；调用报告须带步骤与实现标识才能判定。风险：提供方未报告实现标识时一律标为不一致。
- 推翻条件：需求不要求观察可执行集合或旧调用对应。

### DQ6 投影损失与内容标注

- 候选：
  a. 投影改变内容但不记录损失（最简基线）
  b. 每次投影操作写入损失记录（类别、步骤、尝试、来源关联或 `Unavailable`），并对派生、合成、截断、生成内容加标注
  c. 只记录损失类别，不关联来源
- 来源对照：来源分别记录各类投影操作与原始事实保留、缺失结果处理、媒体转换与来源关联差异（E4、E9、E15、E19、E25）；来源没有统一的损失记录结构。
- 候选比较：a 不满足 F03 可观察；c 不满足 F03-S1、S7 的来源关联与不可用信号；b 覆盖 F03-S1—S8。
- 采用/调整/拒绝与判据评价：采用分别记录投影操作与原始事实保留（E4、E9、E15、E25）；调整：统一为 `LossCategory` 与 `Provenance`（本质推导）。判据评价：b 满足“类别与来源关联、派生/合成/截断可区分”。
- 选择：b。
- 拒绝理由：a 无法观察损失；c 缺少来源关联，不满足 F03-S7 的显式不可用信号。
- 后果与风险：损失记录与尝试绑定；来源关联由调用方或提供方的标识给出，缺失时为 `Unavailable`。风险：摘要质量与投影算法不在承诺内；媒体省略不单列类别，当前只表达不支持模态时的占位，见未解决限制。
- 推翻条件：需求不要求逐项损失记录或来源关联。

### DQ7 外部化引用与回读

- 候选：
  a. 外部化只返回定位符，不保留引用状态（最简基线）
  b. 上下文经 `ExternalStore` 端口保存内容，成功时建立引用并替换条目为引用（预览、定位符、回读说明），失败时按调用方选择的处置保留内联或报告不可用；回读结果为 `ReadResult`，区分完整内容、失效类别与读取失败，引用状态随存储方报告更新
  c. 外部化由工具提供方直接完成，上下文只接收引用
- 来源对照：来源有外化预览与定位符（E4、E15、E18），保存失败保留原结果、定位符可因保留期清理失效（DeepSeek Harness 笔记问题三、失败限制 10），以及 OpenCode 的 ToolOutput 限界与保存失败标记（外部事实见需求 F04）。来源没有统一的本项目引用状态模型。
- 候选比较：a 无法观察失效、读取失败与保存失败；c 把外部化编排交给工具提供方，模型可见上下文的替换语义分散；b 由上下文编排且保留失败分支。
- 采用/调整/拒绝与判据评价：采用外部化预览与定位符、保存失败保留原结果、保留期失效（E4、E15、E18 与外部事实）；调整：统一引用状态与回读结果（本质推导：F04-S4—S7）。判据评价：b 覆盖 F04-S1—S7。
- 选择：b。
- 拒绝理由：a 不满足失效与失败可观察；c 使模型可见上下文替换不由上下文统一处理，且工具提供方需依赖存储端口。
- 后果与风险：保存失败不建立引用；引用失效后预览仍保留但不可当作完整内容；回读不自动恢复。风险：不承诺模型主动回读；保留期与清理由存储方决定。
- 推翻条件：需求要求上下文自动恢复失效引用或模型可见上下文直接内联完整内容。

### DQ8 尝试生命周期

- 候选：
  a. 每个步骤只保留最后一次上下文，不区分尝试（最简基线）
  b. 每次组装、重试与溢出恢复分配独立尝试序号并保留记录；非溢出错误标记失败但不产生恢复记录；取消只标记终态；运行中输入与迟到结果进入后续尝试
  c. 每次请求新建步骤，尝试序号恒为 1
- 来源对照：来源区分重试重新准备、溢出恢复、取消与迟到结果（E3、E10、E11、E16、E17、E20、E21、E26）；来源对精确重试投影与取消快照无公开证据或实现缺失（E6、E22、E26）。需求只承诺可观察边界与变化。
- 候选比较：a 不满足 F05-S2 的记录分别标注与不被改写；c 丢失同一步骤内尝试关系；b 覆盖 F05-S1—S5、S8—S11。
- 采用/调整/拒绝与判据评价：采用重试重新准备、溢出恢复、取消与迟到结果分别处理（E3、E10、E11、E16、E17、E20、E21、E26）；调整：以步骤与尝试两级编号统一记录（本质推导）。判据评价：b 覆盖 F05-S1—S5、S8—S11。
- 选择：b。
- 拒绝理由：a 让后续尝试覆盖此前记录；c 使重试与步骤混淆。
- 后果与风险：重试沿用同一 `step`，新尝试的 `conditions` 记录保持与重新获取的类别；溢出恢复对首个历史条目做摘要并写入损失记录；取消不移除已有损失记录。取消与错误报告都作用于步骤当前（最近一次）尝试且返回即完成；只有当前尝试为 `Prepared` 时错误报告才改变终态并可能触发溢出恢复，已失败或已取消的尝试保持终态，不被取消或错误报告覆盖。风险：不承诺字节级一致或统一重试规则，也不承诺取消的响应时限；最简实现的摘要只替换首个历史条目。
- 推翻条件：需求要求每次请求一个新步骤或要求尝试记录可跨实例恢复。

### DQ9 模型切换与失败

- 候选：
  a. 切换直接修改当前模型字段（最简基线）
  b. 切换以 `SwitchRecord` 记录；成功时旧模型压缩作为独立步骤可见、新模型产生新步骤并给按能力转换的条目加生成标注，`ProviderView` 可读切换前后的请求条件；失败时记录旧请求条件与待用输入保留，不产生新模型的已发送尝试
  c. 失败时自动回滚并丢弃待用输入
- 来源对照：Codex 的模型切换可能先压缩旧上下文，窗口、模态、指令模板与能力差异都会改变投影（E11）；DeepSeek Harness 在模型切换前压缩失败时保留旧请求头并恢复已领取输入（E17）。E10 的 StepContext 与重试、E20 的组装与工具声明、E23 的投影链、E25 的投影操作都不直接涉及模型切换。来源没有本项目“切换记录 + 旧模型压缩独立步骤 + 失败保留待用输入”的统一接口。
- 候选比较：a 不满足 F05-S6、S7 的可观察要求；c 会丢弃已提交输入，违反 F05-S7“先前提交的输入仍可使用”；b 覆盖切换成功与失败两条路径。
- 采用/调整/拒绝与判据评价：采用切换前压缩旧上下文并处理能力差异（E11）、压缩失败保留旧请求头与待用输入（E17）；调整：以独立步骤与 `SwitchRecord` 表示（本质推导：F05-S6、S7 要求可观察前后条件与转换内容）。判据评价：b 覆盖 F05-S6、S7。
- 选择：b。
- 拒绝理由：a 缺少记录与转换标注；c 丢弃待用输入且不保留旧条件。
- 后果与风险：切换前先调用模型与 Provider 的压缩能力；压缩失败或目标模型不可用时整个切换失败且原步骤不变。风险：目标模型不存在与压缩失败共用失败结果，调用方需看 `to` 与 `old_model_compression` 区分；未能按能力转换的媒体只产生占位与转换标注。
- 推翻条件：需求要求切换在失败时丢弃先前输入，或要求在同一相关过程中自动检测模型选择变化。

### DQ10 多口径预算与用量

- 候选：
  a. 只报告一个估算 token 数（最简基线）
  b. 报告分别列出 UTF-8 字节、code point、消息数、图片数、带锚点与状态的估算 token、Provider 报告 token（缺失为 `Unknown`），预算条目分别列出窗口、输出预留与自动压缩阈值
  c. 由调用方自行计算各口径
- 来源对照：来源分别使用多种计量口径、估算锚点与失效、Provider 用量独立（E18、E27）；来源对计量口径与阈值不同，估算准确度无运行证据（限定）。深度求索 Harness 的压缩默认值含阈值比例、输出预留与模型窗口（外部事实见需求 F06）。
- 候选比较：a 不满足 F06-S1、S2、S5 的分列要求；c 重复实现且口径不一致；b 覆盖 F06-S1—S6。
- 采用/调整/拒绝与判据评价：采用多口径分开与 Provider 用量独立（E18、E27）；调整：以 `BudgetUsageReport` 具名字段表达（本质推导）。判据评价：b 满足“六种口径分开、估算带锚点与失效、缺失非零”。
- 选择：b。
- 拒绝理由：a 合并口径；c 把计量与锚点维护推给调用方，无法保证失效判定一致。
- 后果与风险：估算基于模型可见条目内容与字符数，锚点列出依据材料；内容变化后读取报告得 `Stale`，下次成功组装后为 `Recomputed`；Provider 用量按最近步骤查询，未报告时为 `Unknown`。风险：估算不代表真实 tokenizer；阈值单位由提供方给出。
- 推翻条件：需求只要求单一 token 估算或不要求锚点失效。

### DQ11 来源与信任标注

- 候选：
  a. 不保留来源与作用域，只显示内容（最简基线）
  b. 每项条目原样保留来源、作用域、来源提供的优先级与信任标注；冲突声明只列出参与方各自标注，不产生裁决字段；未提供信任分类时为 `None`
  c. 上下文按内置规则计算优先级与信任分类
- 来源对照：来源中工作区指令不覆盖系统、开发者和直接用户指令（E14），跨会话引用标为不可信只读背景、权限声明与工具请求不自动执行（DeepSeek Harness 笔记问题二），其余来源无完整冲突优先级或不可信输出隔离（问题限定 P06）。需求只承诺来源提供的标注可见。
- 候选比较：a 不满足 F07-S1—S7；c 超出需求边界且来源无共同规则；b 覆盖 F07-S1—S7 且不构成安全保证。
- 采用/调整/拒绝与判据评价：采用原样保留标注（E14、外部事实）；调整：不引入优先级数值或裁决结果（本质推导：P06 限定）。判据评价：b 满足“标注按来源显示、无裁决/认证字段”。
- 选择：b。
- 拒绝理由：a 缺少来源与作用域；c 生成来源未提供的标注，且来源没有共同裁决规则。
- 后果与风险：调用方与模型看到的是标注而非裁决；`TrustLabel` 只有低信任只读背景一个变体，没有已隔离或已认证。风险：不构成提示注入防护或字段过滤；来源若不提供优先级，上下文不显示比较结论。
- 推翻条件：需求要求上下文按通用规则裁决冲突或生成信任分级。

### DQ12 提供方端口划分

- 候选：
  a. 一个 `ContextSources` 端口包含全部提供方方法（最简基线）
  b. 按职责拆成 `InstructionSource`、`MaterialSource`、`HistorySource`、`ToolSource`、`ModelSource`，每个提供方的只读事实收拢为一次值返回（`InstructionFacts`、`HistoryFacts`、`ToolFacts`、`ModelInfo`）；外部存储拆成 `ExternalContentWriter` 与 `ExternalContentReader`，并用只汇总能力不新增方法的组合 trait `ExternalStore`；全部经 `ContextPorts` 注入
  c. 每个方法一个闭包字段
- 来源对照：来源把指令、资料、历史、工具与模型能力作为不同输入方（E1、E7、E8、E9、E14、E19、E23），外部存储有独立外化与读取语义（E4、E15、E18）；来源无本项目按角色拆分的端口接口。Rust 标准库的 `Read`、`Write` 与组合约束是组合 trait 的范式（项目约束：`docs/rubrics/design-contract.md` R19）。
- 候选比较：a 要求每个提供方实现全部方法，变化原因混放；c 用闭包类型别名，调用方不能写有名称的实现；b 每个 trait 只有一个变化原因，调用方只依赖所需能力。
- 采用/调整/拒绝与判据评价：采用按职责拆分端口与组合 trait（项目约束 R19：接口按职责划分）；拒绝 a、c（R19 不合格）。判据评价：b 满足“端口可替换、按职责拆分、组合 trait 不新增方法”。
- 选择：b。
- 拒绝理由：a 把多个变化原因堆在一个必须全部实现的方法集合里；c 没有有名称的实现类型，难以替换与测试。
- 后果与风险：组合根负责为六个端口选择实现；外部存储方只需实现读写两个 trait，组合 trait 自动成立。端口调用约定写入契约骨架头部：在调用方线程同步调用、可能在内部锁持有时调用，实现不得回调上下文对象（会死锁），允许阻塞，不提供异步边界；指令、资料、历史与工具提供方的空集合表示当前没有内容，失败与空来源不可区分，外部存储失败经返回值报告。风险：端口方法以同步返回与克隆值形式出现（DQ1），提供方需能重复调用；最简实现直接每次读取提供方当前值。
- 推翻条件：需求合并提供方角色，或出现不能由同步返回值表达的提供方接口。

### DQ13 只读观察面与 Provider 视图

- 候选：
  a. 只提供应用调用方一个入口，所有角色共用（最简基线）
  b. `ContextObserver` 提供各观察面只读方法，`ProviderView` 只提供请求条件与模型可见上下文读取
  c. 观察方直接读取内部记录字段
- 来源对照：来源区分模型可见上下文的消费方与观察方、Provider 只拿到请求条件（E1、E7、E13、E19、E23）；来源没有本项目“独立只读入口 + Provider 视图”的接口。
- 候选比较：a 让观察与 Provider 也能修改；c 暴露内部结构；b 让各角色只依赖自己使用的读取能力，符合 R19。
- 采用/调整/拒绝与判据评价：采用各角色读取范围分开（E1、E7、E13、E19、E23）；拒绝 a、c。判据评价：b 满足“观察与 Provider 只读、Provider 只见中立上下文与条件”。
- 选择：b。
- 拒绝理由：a 混放写操作；c 内部结构外露，更换实现会破坏调用方。
- 后果与风险：观察方读取所有记录类型；Provider 只读请求条件与模型可见上下文，不读损失或修订。风险：调用方若需要观察面须另取 `ContextObserver`；新增观察面需同时更新接口与用例。
- 推翻条件：需求要求 Provider 读取损失或修订记录。

## 领域模型与对外契约

领域对象、存在理由与关系：

| 对象 | 存在理由 | 必要性 | 身份与生命周期 | 关系 | 命名依据 |
| --- | --- | --- | --- | --- | --- |
| 上下文材料 `VisibleEntry` / `MaterialInput` | 承载进入模型可见上下文的指令、资料、历史与工具结果 | 需求 F01、F03、F07 | 以 `MaterialId` 标识；每次组装复制为条目，提供方原内容不变 | 属于一次尝试的 `ModelVisibleContext`；携带来源、作用域、顺序、生效边界与标注 | 按调用方看到的内容单位命名，不称内部存储结构 |
| 指令与工具修订 `RevisionRecord` | 记录指令与工具声明的修订与生效边界 | 需求 F02 | 实例内追加，`RevisionId` 递增；一经写入不修改 | 指向 `RevisionTarget`（指令或工具声明）；携带 `RevisionKind` 与 `Boundary` | 按“修订”命名，不称事件或日志 |
| 模型可见上下文 `ModelVisibleContext` | 交给模型与 Provider 的 Provider 中立内容 | 需求 F01、F02、F03、F07 | 属于一次尝试；被观察方读取，不随后续修订改变 | 包含条目、可见工具声明与冲突视图；与原始事实、活动历史分开 | 按角色看到的内容命名 |
| 请求快照 `RequestSnapshot` | 标注一次尝试的模型能力、路由、工具快照、历史边界与预算口径 | 需求 F05-S1、F06 | 随尝试创建并不可变 | 属于一次尝试；包含 `RequestConditions`、`ToolSnapshot`、`HistoryBoundary`、`BudgetMeasureSummary` | 按“请求时的标注”命名，不称配置 |
| 工具声明与执行快照 `ToolSnapshot` | 分别显示模型可见声明与可执行集合及一致情况 | 需求 F02-S11—S13 | 每步骤取最近尝试的快照；实例内保留 | 与 `ToolDeclarationInput`、`ExecutableTool`、`CallRecord` 关联 | 按工具提供方观察的对象命名 |
| 尝试记录 `AttemptRecord` | 保存一次尝试的快照、上下文、条件记录与结局 | 需求 F05 | 每次组装、重试、溢出恢复、切换产生一个尝试；产生后不被改写 | 属于一个 `StepId`；结局为 `Prepared`、`Failed` 或 `Cancelled` | 按“尝试”命名，区别于步骤 |
| 损失记录 `LossRecord` | 报告投影改变的类别与来源关联 | 需求 F03 | 实例内追加，归属步骤与尝试 | 经 `Provenance` 关联原始 `MaterialId` 或标为 `Unavailable` | 按投影损失命名，不称日志 |
| 外部化引用 `ExternalizedReference` | 指向外部存储的引用与回读条件 | 需求 F04 | 保存成功时创建，`ReferenceId` 递增；状态随存储方报告 | 由 `VisibleContent::Reference` 与 `ContextObserver` 引用 | 按“外部化引用”命名，不称文件 |
| 输入预算与用量 `BudgetUsageReport` | 分列六种计量口径、限额与估算状态 | 需求 F06 | 每次读取生成报告；估算状态随内容变化 | 基于最近成功组装；限额来自 `ModelCapability` | 按报告内容命名，不称 token 计数 |

对外能力（角色对象与调用方看到的效果）：

- `ContextCaller`：`assemble` 组装一次模型可见上下文并返回组装结果；`retry` 对同一步骤产生新尝试；`record_model_error` 记录当前尝试的模型错误并按类别决定是否产生溢出恢复尝试（已失败或已取消的尝试保持不变）；`switch_model` 切换模型并返回切换结果；`cancel` 取消当前尝试，返回即完成；`submit_runtime_input`、`change_model_selection`、`report_late_result` 接受运行中变化并返回生效边界；`apply_projection` 对当前尝试施加投影操作；`externalize` 外部化当前尝试中的一个文本条目；`read_externalized` 回读引用；`budget_report` 读取预算与用量；`current_attempt` 给出步骤当前尝试序号；只读查询方法读取上下文、尝试、损失、修订、工具快照、原始事实与活动历史。
- `ContextObserver`：只读读取 `context`、`attempt`、`attempts`、`loss_records`、`revision_records`、`tool_snapshot`、`call_records`、`references`、`reference`、`budget_report`、`switch_records`、`raw_facts`、`activity_history`。
- `ProviderView`：只读读取 `request_conditions` 与 `context`。
- 组合根 `context(ports)` 注入 `ContextPorts` 并返回三个入口。

公开类型、状态与终态：

- 标识与边界：`StepId`、`MaterialId`、`ReferenceId`、`RevisionId`、`Boundary { step, attempt }`、`SourceName`、`Scope`（`System`、`Developer`、`Workspace`、`DirectUser`、`CrossSessionReference`、`ToolOutput`、`Environment`、`History`、`RuntimeInput`）、`PriorityLabel`、`TrustLabel { LowTrustReadOnlyBackground }`。
- 输入：`InstructionInput`、`InstructionFacts`、`MaterialInput`、`MaterialKind`、`MediaKind`、`ConflictDeclaration`、`ToolDeclarationInput`、`ExecutableTool`、`ToolResultInput`、`ToolCallReport`、`RawFact`、`HistoryEntry`、`HistoryFacts`、`ToolFacts`、`ModelInfo`、`ModelCapability`、`RouteConditions`、`ProviderUsage`、`RequestConditions`、`RevisionKind`。
- 外部存储：`SaveResult`、`ReadResult`、`ReferenceState`、`InvalidationCause`。
- 模型可见：`GeneratedReason`、`Annotation`（`Generated`、`Derived`、`Synthesized`、`ErrorMarker`、`Truncated`）、`VisibleContent`（`Text`、`Reference`、`Unavailable`）、`VisibleEntry`、`ConflictParty`、`ConflictView`、`VisibleToolDeclaration`、`DeclarationConsistency`、`ToolSnapshot`、`ModelVisibleContext`、`InclusionOutcome`、`ExclusionReason`、`MaterialInclusion`。
- 损失与修订：`LossCategory`、`Provenance`、`LossRecord`、`RevisionTarget`、`RevisionRecord`。
- 尝试与快照：`BudgetConfig`、`HistoryBoundary`、`EstimateAnchor`、`EstimateState`、`Estimate`、`ProviderTokenState`、`BudgetMeasureSummary`、`RequestSnapshot`、`ConditionKind`、`ConditionsRecord`、`ErrorClass`、`AttemptOutcome`、`AttemptRecord`。
- 调用结果：`AssembleRequest`、`AssemblyResult`、`AttemptResult`、`ErrorOutcome`、`ConversionNote`、`SwitchRecord`、`SwitchOutcome`、`InputAcceptance`、`ProjectionOperation`、`InlineFallback`、`ExternalizeOutcome`、`ExternalizeFallback`、`ExternalizedReference`、`CallBinding`、`CallRecord`、`LimitKind`、`LimitEntry`、`BudgetUsageReport`、`ContextError`。
- 状态与终态：尝试结局 `Prepared`、`Failed(ErrorClass)`、`Cancelled`；引用状态 `Readable`、`Invalidated(RetentionExpired | StoreUnavailable)`；估算状态 `Valid`、`Stale`、`Recomputed`；Provider 用量 `Reported(u64)` 或 `Unknown`；回读结果 `Complete(String)`、`Invalidated(InvalidationCause)`、`ReadFailed`。
- 错误：`UnknownStep`、`UnknownAttempt`、`UnknownMaterial`、`NotExternalizable`、`ModelUnavailable`。

关键流程：

1. 组装：`assemble` 读提供方当前值，分配新步骤与尝试 1；按 `order` 排列指令与资料，跳过退役与过滤项并报告进出；生成可见条目、工具快照与冲突视图；计算预算与估算锚点；写入尝试记录并返回 `AssemblyResult`。
2. 重试：`retry` 在同一 `step` 追加尝试，保持模型能力、路由、工具快照与指令，重新获取历史边界，并纳入挂起的运行中输入、迟到结果与模型选择变化。
3. 溢出恢复：`record_model_error(Overflow)` 标记当前尝试失败并追加新尝试，对新尝试的首个历史条目做摘要替换与损失记录；非溢出错误只标记失败。
4. 模型切换：`switch_model` 经 `ModelInfo` 校验目标模型并询问旧模型压缩能否成功；成功时追加旧模型压缩步骤与新模型步骤，按目标能力转换媒体并加生成标注，写 `SwitchRecord`（旧模型压缩位置记为 `Boundary`）；失败时不追加步骤，记录保留的旧条件与待用输入。
5. 投影与外部化：`apply_projection` 修改当前尝试的可见条目并追加损失记录，目标不存在返回 `UnknownMaterial`；`externalize` 对当前尝试的文本条目调用存储写入，成功则以引用替换条目并记引用，失败按 `InlineFallback` 保留内联或报告不可用，非文本或已是引用的条目返回 `NotExternalizable`。
6. 运行中变化：`submit_runtime_input`、`change_model_selection`、`report_late_result` 返回下一个请求边界 `Boundary { step: 最近步骤, attempt: 下一尝试序号 }`，内容在后续尝试进入，不修改已发出尝试。

不变量（DR11）：已发出的尝试不被后续修订、重试、取消或投影改写；当前尝试的上下文可被投影与外部化修改，`outcome` 只随错误报告或取消更新且已失败或已取消后不再变化；原始事实与活动历史不被组装或投影修改；保存失败不产生引用；已裁决、已隔离、已认证没有对应字段或变体；每次投影操作恰好产生一条损失记录；`Boundary.attempt` 与 `AttemptRecord.attempt` 同指尝试序号；步骤级操作（投影、外部化、工具快照）都作用于当前尝试，`ToolSnapshot.attempt` 标明来源。

模块边界：核心能力只依赖抽象端口（`ContextPorts`），不依赖 Loop、Runtime 或具体 Provider；Provider 协议转换在边界之外；`contract-verification/AGENT-004-context/` 的最简实现不迁入 `crates/`。

配置：`BudgetConfig { max_estimated_tokens }` 由调用方在组装时给出；其余窗口、预留与阈值来自 `ModelCapability`。

提供方端口：`InstructionSource`（`facts -> InstructionFacts { instructions, conflicts }`）、`MaterialSource`（`materials`）、`HistorySource`（`facts -> HistoryFacts { raw_facts, activity_history }`）、`ToolSource`（`facts -> ToolFacts { declarations, executable, results, calls }`）、`ModelSource`（`info -> ModelInfo { capability, route }`、`usage`、默认成功的 `compression_before_switch_succeeds(old_model)`）、`ExternalContentWriter`（`save`）、`ExternalContentReader`（`read`、`state`）、组合 trait `ExternalStore`。端口调用约定见契约骨架头部：同步调用、不得回调上下文、允许阻塞、无异步边界、来源无失败通道、外部存储经返回值报告失败。

## 契约走查

### 对外操作

| 操作 | 角色想做的小事 | 对应需求 |
| --- | --- | --- |
| `ContextCaller::assemble` | 请求一次模型请求的模型可见上下文与请求快照 | F01-S1、S2、S3、S4、F02、F03、F06、F07 |
| `ContextCaller::retry` | 对同一步骤产生新尝试，重新获取历史 | F05-S2、S3、S9、S10、S11 |
| `ContextCaller::record_model_error` | 记录模型错误并决定是否溢出恢复 | F05-S4、S5 |
| `ContextCaller::switch_model` | 切换模型并观察转换与失败 | F05-S6、S7 |
| `ContextCaller::cancel` | 取消在途尝试且不移除已有记录 | F05-S8 |
| `ContextCaller::submit_runtime_input` / `change_model_selection` / `report_late_result` | 提交运行中变化并得到生效边界 | F05-S9、S10、S11 |
| `ContextCaller::apply_projection` | 对最新尝试施加投影并记录损失 | F03-S2、S3、S6、S7 |
| `ContextCaller::externalize` / `read_externalized` | 外部化文本条目并回读 | F04-S1—S7 |
| `ContextCaller::budget_report` | 读取多口径预算与用量 | F06-S1—S6 |
| `ContextObserver::*` / `ProviderView::*` | 观察与 Provider 只读读取 | F01、F05、F07 |

### 返回值与错误

- `assemble` 返回 `AssemblyResult { step, attempt, context, snapshot, inclusions }`；未知模型返回 `ContextError::ModelUnavailable`。
- `retry`、`record_model_error` 返回 `AttemptResult` / `ErrorOutcome`；未知步骤返回 `UnknownStep`。`ErrorOutcome::OrdinaryFailure` 表示非溢出错误未产生恢复尝试。
- `switch_model` 返回 `SwitchOutcome::Switched { step, attempt, record }` 或 `Failed { record }`；`record.to == None` 表示目标模型不可用，`record.to == Some` 且 `old_model_compression == None` 表示旧模型压缩失败。
- `apply_projection` 和 `externalize` 的未知材料返回 `UnknownMaterial`；`externalize` 对非文本或已是引用的条目返回 `NotExternalizable`，返回 `Stored { reference }` 或 `Failed { fallback }`；`read_externalized` 返回 `ReadResult::Complete`、`Invalidated(cause)` 或 `ReadFailed`，未知引用与读取失败都返回 `ReadFailed`。步骤级操作作用于该步骤当前尝试，`current_attempt` 返回其序号。
- 只读查询：未知步骤或尝试返回 `UnknownStep` / `UnknownAttempt`；`reference` 返回 `Option`；`call_records` 对无法对应的调用返回 `CallBinding::Inconsistent`。

### 公开类型

每个公开类型的构造方与读取方见“领域模型与对外契约”；输入类型由提供方或调用方构造，输出与记录类型由核心构造，`ContextObserver`、`ProviderView`、`ContextCaller` 读取。全部类型为值类型克隆，不要求持久化后重建（DQ3）。`ModelVisibleContext`、`AttemptRecord` 等记录类型不含内部引擎引用；角色对象持有实例内部共享状态，但调用方只见 `Arc` 封装后的公开类型。

### 调用方义务

- 应用调用方须在 `assemble` 时给出模型名与预算；`retry`、`record_model_error`、`cancel`、`switch_model` 等只操作已由 `assemble` 创建的步骤（否则得到 `UnknownStep`）。
- 提供方须为其材料提供稳定的 `MaterialId`、`order` 与 `revision`；调用方提交的当前输入、运行中输入与迟到结果的 `MaterialId` 由核心分配。工具调用报告须带步骤与实现标识才能被判定为对应。
- 调用方须理解 `submit_runtime_input` 等返回的边界是下一尝试，不是当前已发出尝试；`switch_model` 失败后须继续使用旧模型或重新发起切换。
- 投影或外部化目标须是当前尝试的可见条目；已外部化的引用条目不能再次外部化（得到 `NotExternalizable`；`UnknownMaterial` 只表示目标条目不在当前尝试中）。
- `change_model_selection` 挂起的模型选择在下一次 `assemble` 或 `retry` 时优先于请求里的模型名，使用后清除。

### 契约质量自检

按 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md) 逐项自检，结论与依据如下（证伪方法：只看签名、换实现、追问后果、追问时间）：

- R8 最小：`Annotation::Generated` 的两个原因分别对应 F01-S4/F03-S5 与 F05-S6；`TrustLabel` 单变体对应 F07-S5；`ProjectionOperation` 只有 `Omit` 一个移除变体；`LossCategory` 每个类别都有生产者与用例；`ContextError` 每个变体都有生产者；提供方只读事实收拢为一次值返回；全部 trait 均有独立角色实现（应用/提供方/外部存储）。没有为未确认未来需求预留的类型或变体。
- R9 领域对象站得住：对象名称取自角色在边界看到的事物（模型可见上下文、尝试、损失、外部化引用、预算报告），未沿用来源内部名称；内部 `Engine` 不对外。领域模型、契约、走查与用例名称一致。
- R15 一词一义：`Attempt` 只指一次请求的尝试，`Step` 指一次步骤边界；`Switch` 只指模型切换；`Invalidated` 只指引用失效，读取失败另有 `ReadFailed`；`Excluded` 只指未进入上下文。
- R16 名称说调用方的事：操作名用 `assemble`、`retry`、`externalize`、`read_externalized` 等调用方意图词；提供方 trait 以能力命名（`InstructionSource` 等）；组合根类型 `ContextPorts` 是注入的提供方集合的集合名，与组合根函数 `context` 一起使用。
- R17 选了就知道后果：每个枚举变体写明后果：`RevisionKind` 四种分别对应一条修订记录和生效边界；`InlineFallback` 两种对应保留内联或不可用；`ErrorClass` 两种对应恢复或普通失败；`EstimateState` 三态对应有效、失效与重算；`ProjectionOperation` 每个变体写明内容、注解与损失类别。未定义“并行”或“取代”选项。
- R18 完成点与期限：全部操作同步返回（DQ1），完成的含义是结果已返回且记录已写入实例内。调用可能因提供方或存储方端口阻塞而等待，期限由调用方或端口实现决定：契约不提供期限参数、超时、中断或取消在途调用；`cancel` 只把当前 `Prepared` 尝试标为 `Cancelled`，不中断在途调用；`read_externalized` 直接返回存储方报告，不重试也不等待。不承诺超时、中断或取消在途调用，不承诺端口返回时限。`Prepared` 表示上下文已完成准备且未报告失败或取消；失败与取消的终态只经 `record_model_error` 与 `cancel` 改变。
- R19 接口按职责划分：提供方每个 trait 只有一类实现者和一个变化原因；`ExternalStore` 只通过 supertrait 汇总 `ExternalContentWriter` 与 `ExternalContentReader`，不新增方法；调用方只依赖所需能力；组合根注入抽象。对照 Rust 标准库 `Read`/`Write` 组合约束（DQ12）。
- R20 回调与并发：契约不调用回调；全部操作同步，无并发调度约定；调用方可以在多线程使用入口对象，但最简实现用单锁串行，设计声明不作并发保证。
- R21 身份稳定，内部不外露：`StepId`、`MaterialId`、`ReferenceId`、`RevisionId` 在实例生命周期内稳定；公开类型不出现内部 `Engine` 或内部集合；`switch_model` 只产生新步骤而不使旧标识失效。
- R22 前后一致：同一概念在方法、记录、用例与图中同名；`Boundary` 在生效边界、接受结果与旧模型压缩位置中使用同一类型，字段名为 `attempt`，与 `AttemptRecord.attempt` 同名；`ContextError` 在全部需要步骤或材料的方法中一致。
- R23 示例说得通：使用方代码七段逐段在契约中找到对应方法；`contract-verification/AGENT-004-context/tests/caller_roles.rs` 原样编译运行通过。

## 总体图与设计总图

由专职作图子代理绘制与修订，嵌入下方两张图。系统总体图画出边界外角色、对外对象、提供方端口与边界内组件；设计总图画出消费者、对外能力、关键流程、状态与终态、提供方端口。图源与导出文件位于本目录：`design-system.excalidraw.md`、`design-overview.excalidraw.md`。

![AGENT-004 Context 系统总体图](design-system.excalidraw.svg)

![AGENT-004 Context 设计总图](design-overview.excalidraw.svg)

## 契约验证

契约验证代码位于 [`contract-verification/AGENT-004-context/`](../../../contract-verification/AGENT-004-context/)，包含契约骨架 `src/contract.rs`、最简实现 `src/minimal.rs`、端口桩 `src/stubs.rs`、使用方代码 `tests/caller_roles.rs`、场景用例 `tests/use_cases.rs`、探针用例 `tests/probes.rs` 与 `mutation-check.sh`。

- 场景用例：57 个，覆盖 F01-S1—F01-S5、F02-S1—F02-S13、F03-S1—F03-S8、F04-S1—F04-S7、F05-S1—F05-S11、F06-S1—F06-S6、F07-S1—F07-S7，用例名与注释带场景编号。运行 `cargo test -p agent004-context-contract --locked` 全部通过。
- 探针用例：14 个，覆盖未知步骤、尝试、材料、引用、模型的错误；空上下文报告；工具结果媒体占位；切换未知模型失败；外部化引用边界与重复外部化；尝试序号与状态；错误输入不创建步骤；取消与错误报告的终态保持（含失败后溢出报告与重复溢出报告）；`ConvertMedia` 与 `SynthesizeMissingResult` 投影；步骤级操作只作用于当前尝试。全部通过。
- 变异检查：`./contract-verification/AGENT-004-context/mutation-check.sh` 共 17 项变异，全部被用例发现（失败）。最简实现不是目标 Crate 的实现，不迁入 `crates/`。
- 契约评审：由独立上下文的审查者仅依据契约骨架、使用方代码、用例与 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md) 进行，共三轮。第一轮阻断项 10 项（无生产者的变体、步骤与尝试命名、`UnknownMaterial` 一义两用、投影变体后果、步骤级操作作用对象、`AttemptRecord` 注释、提供方端口逐项方法、并发与重入约定、取消语义、使用方代码与注释不一致），第二轮新增阻断项 1 项（已失败尝试的溢出报告），第三轮通过、阻断项 0。审查者、结论与逐轮修改见同目录 `contract-review.md` 与 `design-revisions.md`。第二轮剩余建议项作为非阻断项留待实现阶段处理。

## 需求覆盖与追踪

| 需求 | 满足的决策与契约元素 | 用例 |
| --- | --- | --- |
| F01 | DQ2、DQ3、DQ13；`ModelVisibleContext` 与 `RawFact`/`HistoryEntry` 分开；`Annotation::Generated`；`ContextPorts` 中 Provider 转换不进入核心 | F01-S1—S5 |
| F02 | DQ4、DQ5；`RevisionRecord`、`RevisionKind`、`Boundary`、`ToolSnapshot`、`DeclarationConsistency`、`CallRecord`、`CallBinding` | F02-S1—S13 |
| F03 | DQ6；`LossRecord`、`LossCategory`、`Provenance`、`Annotation`、`VisibleContent`、`ProjectionOperation` | F03-S1—S8 |
| F04 | DQ7；`ExternalizedReference`、`ExternalStore`、`SaveResult`、`ReadResult`、`ReferenceState`、`InvalidationCause`、`InlineFallback`、`ExternalizeOutcome` | F04-S1—S7 |
| F05 | DQ8、DQ9；`RequestSnapshot`、`AttemptRecord`、`ConditionsRecord`、`ErrorClass`、`SwitchRecord`、`SwitchOutcome`、`InputAcceptance`、`Boundary` | F05-S1—S11 |
| F06 | DQ10；`BudgetUsageReport`、`Estimate`、`EstimateAnchor`、`EstimateState`、`ProviderTokenState`、`LimitEntry`、`LimitKind` | F06-S1—S6 |
| F07 | DQ11；`SourceName`、`Scope`、`PriorityLabel`、`TrustLabel`、`ConflictDeclaration`、`ConflictView`、`ConflictParty` | F07-S1—S7 |
| C01 | DQ1、DQ12；核心只依赖抽象端口，不依赖 Loop、Runtime 或具体 Provider | 使用方代码与依赖边界 |
| C02 | DQ2、DQ13；不读取 stdin、不打印、不退出；Provider 转换在核心之外 | 使用方代码与 `ProviderView` 只读 |
| C03 | DR9；目标与非目标、模块边界；不引入 Loop、Session、Tools 执行框架、Runtime、Provider 协议与提示词或摘要算法 | 未纳入范围，`design.md` 目标与非目标 |
| C04 | DR10；不写量化承诺，估算与投影质量只保留口径 | 未纳入范围，DQ10 后果 |

## 约束遵守

- 架构红线：核心能力只依赖 `ContextPorts` 抽象端口，不依赖 Loop、Runtime 或具体 Provider（C01）；`agent-context` 可依赖 `agent-core`、`agent-model`、`agent-tools`、`agent-session`，本设计不新增依赖方向。
- 无 stdin、stdout、终端审批或 `process::exit()`（C02）；内部领域类型（`Engine`、`Inner`）不出现在公开类型与错误中。
- Provider 协议转换在边界外完成；模型可见上下文与请求快照是 Provider 中立类型（F01、C02）。
- 外部内容存储经 `ExternalStore` 端口，不内置存储格式、路径或保留期策略。
- 不访问真实模型、不产生费用；全部用例使用端口桩。

## 外部依赖

本能力设计不新增内部 Crate 依赖或外部 crate；契约验证仅使用 Rust 标准库（`Arc`、`Mutex`、`HashMap`）。目标实现预计使用 `agent-core`、`agent-model`、`agent-tools`、`agent-session` 的能力契约，待实现阶段按 [`crates/README.md`](../../../crates/README.md) 登记。

## 未解决限制

- 上下文记录只在实例生命周期内保留，不跨实例持久化（A1、DQ3）；跨实例恢复需要调用方重新组装。
- 媒体省略没有独立损失类别：当前契约只在模型不支持该模态时产生占位与 `MediaPlaceholder` 记录；省略语义待实现阶段与 Provider 能力结合确认。
- 摘要与压缩算法未选定；溢出恢复与模型切换前压缩使用最简实现的单条目摘要，仅验证契约可观察性。
- 工具调用与步骤快照的对应依赖工具提供方报告实现标识与步骤编号；未提供时一律标为不一致。
- 并发、性能与真实 Provider 的转换效果没有运行证据（C04、未纳入需求）。
- 设计尚未经用户确认；`contract-verification/AGENT-004-context/` 的最简实现不迁入目标 Crate。

## 后续待办

- 在实现阶段确定 `agent-context` 的模块拆分与具体类型，并按 `crates/README.md` 登记依赖。
- 若确认需要独立的媒体省略语义，补 `LossCategory` 类别、最简实现路径与探针用例，结合 Provider 媒体能力确认省略与占位的触发条件。
- 投影与摘要算法选型在实现阶段对照来源；效果评价按综合 M01—M08 在取得运行授权后设计与执行。
- 跨实例记录恢复若成为确认需求，按 DQ3 推翻条件重新设计持久化端口。

## 可被推翻的断言与验证场景

- 断言：每次尝试的模型可见上下文与请求快照在后续修订、重试、取消后不被改写。验证：F02-S3—S10、F05-S2、F05-S4、F05-S8 用例；变异“取消后损失记录被清空”被发现。
- 断言：保存失败不产生成功引用，回读结果区分失效与读取失败。验证：F04-S2—S7 用例；变异“保存失败忽略不可用处置”“失效读取被报告为读取失败”被发现。
- 断言：溢出恢复只出现在后续尝试，非溢出错误不产生恢复记录或压缩替换。验证：F05-S4、F05-S5 用例；变异“非溢出错误仍触发恢复”“溢出恢复压缩出现在第一次尝试”被发现。
- 断言：预算报告六种口径分开，估算带锚点并在内容编辑后失效，未报告用量不为零。验证：F06-S1—S6 用例；变异“UTF-8 字节当作 code point 计数”“内容编辑后估算仍标为有效”“未报告的 Provider 用量显示为零”被发现。
- 断言：来源、作用域、优先级与信任标注原样显示，冲突双方保留。验证：F07-S1—S7 用例；变异“冲突不保留参与方”被发现。
- 断言：运行中输入、迟到结果与模型选择变化只在后续请求边界生效。验证：F05-S9—S11 用例；变异“模型选择变化立即生效”被发现。
