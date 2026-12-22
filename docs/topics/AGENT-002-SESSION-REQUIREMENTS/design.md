# 方案设计

> 以冻结的需求基线（revision 6，已确认）为输入。步骤与细则见 [`../../workflow/design.md`](../../workflow/design.md) 与 [`../../workflow/contract-verification.md`](../../workflow/contract-verification.md)，领域模型要求见 [`../../workflow/domain-model.md`](../../workflow/domain-model.md)，验收标准见 [`../../rubrics/design-process.md`](../../rubrics/design-process.md) 与 [`../../rubrics/design-contract.md`](../../rubrics/design-contract.md)。
>
> 本文件只写当前有效的设计。修订历史、过程证据与各轮审查回应写入同目录的 `design-revisions.md`，正文保留结论和指针。

## 目标与非目标

目标：给出 Session 能力的对外契约与领域模型，使需求基线 F01—F09 的 79 个判定场景能在边界上被观察，并遵守设计约束 C01—C04。设计只覆盖会话的创建、选择、恢复、分支、回退、关闭、事实与投影、完成点、所有权与去重、修复与读取这些边界行为。

非目标：Loop 控制算法、Context 投影算法、工具执行、Runtime 内部调度、完整存储实现或数据库选型、账户与多租户、具体语言绑定（C03）。不规定文件格式、压缩算法、重试策略、锁或租约实现。

## 使用方代码

四个角色各一段，写在 [`contract-verification/AGENT-002-session/tests/caller_roles.rs`](../../../contract-verification/AGENT-002-session/tests/caller_roles.rs)，原样编译运行。每段代码只经公开类型与对外操作编写，标明它覆盖的判定场景：

- 应用调用方（`app_caller_usage`）：创建会话 → 提交输入并读取生效位置 → 刷写并读取完成点与事实 → 从切点派生分支并读取继承范围 → 关闭 → 按标识恢复并读取续跑阶段。覆盖 F01-S1、F01-S3、F02-S1、F02-S7、F05-S1、F07-S4、F07-S5、F09-S1。
- 观察与记录方（`observer_usage`）：读取事实与问题列表 → 按类别区分问题 → 写副本修复并看到未修改原文件 → 读取当前指向与待处理输入。覆盖 F03-S6、F04-S5、F04-S7、F04-S8、F06-S3、F08-S3。
- 并发访问方（`concurrent_accessor_usage`）：以另一入口选择同一会话 → 尝试写入得到所有权冲突 → 重复提交同一请求得到第一次结果 → 读取去重作用域。覆盖 F04-S10、F06-S1、F06-S4、F06-S7、F06-S8。
- 运行组件（`runtime_component_usage`）：加载运行实例 → 读取模型请求投影 → 写入事实 → 完成响应 → 报告工作终态 → 释放。覆盖 F01-S1、F03-S5、F03-S6、F09-S2。

## 设计要求与设计问题

设计要求来自需求基线、设计约束与使用方代码：

- DR1（F01、F05）：会话标识独立于运行实例与句柄；运行实例与句柄可替换；按标识可再次选择或恢复；未知标识得到“未找到”类别。
- DR2（F02）：输入被接受与完成分开报告；三个完成点（会话内已记录、存储已接受、已刷写）分别报告成败；忙碌时的接受规则与中断后未处理输入的处置可配置且可观察。
- DR3（F03）：事实记录与历史投影分开存储；投影变化只改投影；各视图带范围标注；投影与事实的对应关系可查或明确标为不可用；未完成的响应与未接受的输入不是事实。
- DR4（F04、F06）：写入失败、所有权冲突、句柄已关闭、请求冲突、部分写入、未知事件、版本不兼容、损坏、缺失、缺口可区分；修复与读取是否修改原文件可观察；并发写入的冲突可观察且不静默覆盖。
- DR5（F05）：恢复按范围分别报告历史与配置的结果；续跑报告最后提交阶段；外部副作用标明结果未知。
- DR6（F07、F08）：分支得到新标识、精确前缀、来源与继承范围报告；回退暴露版本冲突并保留历史。
- DR7（F09）：关闭有明确完成点，报告在途工作终态与持久化成败，关闭后旧句柄写入得到“句柄已关闭”。
- DR8（C01、C02）：能力不依赖 Loop、Runtime 或具体存储实现；核心不读 stdin、不打印 stdout、不退出进程；内部领域类型不直接作为外部协议。

设计问题与决策（编号 DQ，对应下文“决策记录”）：

| 问题 | 服务的需求 | 合格判据 | 硬约束 | 可自由选择 |
| --- | --- | --- | --- | --- |
| DQ1 同步还是异步 | 全部 | 使用方代码四段可写；不引入运行时 | C01 能力不依赖 Runtime | 语言层并发原语 |
| DQ2 入口与角色划分 | F01、F02、F03、F04、F05 | 四角色各有入口，职责单一 | C02 | 类型数量与命名 |
| DQ3 标识、句柄与运行实例的生命周期 | F01、F09 | 标识稳定；替换只让旧句柄失效 | — | 标识格式、令牌生成 |
| DQ4 完成点与刷写时机 | F02 | 三完成点分别可读；未刷写对持久读取不可见 | — | 是否显式 flush、批次 |
| DQ5 接受规则与中断处置 | F02 | 忙碌、拒绝、延迟、中断三类处置可观察 | — | 规则枚举与默认值 |
| DQ6 事实与投影的存放、投影变化入口 | F03 | 投影变化不改事实；对应关系可查或不可用 | — | 投影变化词汇 |
| DQ7 写者所有权与版本冲突 | F04、F06、F08 | 冲突可区分；不静默覆盖 | — | 令牌形式 |
| DQ8 重复请求去重作用域 | F06 | 同会话同类型回放；跨会话或跨类型冲突 | — | 去重表存放位置 |
| DQ9 分支的继承与复制 | F07 | 精确前缀；继承报告列三类并标未定义 | — | 复制方式、继承取值 |
| DQ10 回退方式 | F08 | 冲突可观察；历史保留；当前指向可区分 | — | 追加记录或切换指针 |
| DQ11 恢复范围、续跑与副作用 | F05 | 范围分别报告；失败给类别；副作用未知 | — | 失败类别枚举 |
| DQ12 关闭与在途工作 | F09 | 关闭开始拒绝新输入；报告终态与成败 | — | 关闭是否等待、是否消费句柄 |
| DQ13 读取问题与修复模式 | F04 | 问题分类不合并；是否修改原文件可观察 | — | 修复模式枚举 |
| DQ14 存储提供方端口 | F01、F04、F06 | 存储实现可替换；调用方按职责只依赖所需能力；冲突可区分 | C01 | 端口方法划分 |
| DQ15 错误类别与结果形状 | F04、F06、F09 | 类别可区分；结果携带完成点与处置 | — | 错误变体命名 |

假设登记：A1 调用方不会在不能阻塞的线程上依赖会话调用（DQ1，推翻条件为出现必须异步驱动的已确认需求）；A2 去重表由入口维护并能在同一入口的作用域内生效，跨入口与跨进程的可见性由存储或运行环境保证（DQ8）；A3 存储提供方真正执行写者所有权与版本检查，会话只传递令牌与期望版本（DQ7、DQ14）；A4 投影变化由边界外的 Context 能力发起（DQ6）；A5 分支继承的非消息状态取值留待实现阶段确认（DQ9）。以上假设在实现阶段验证，若被推翻按各 DQ 的推翻条件回溯。

## 决策记录

每个设计问题的“来源对照”按来源列出实际做法与证据编号，并写明采用、调整或拒绝及对照合格判据的评价；来源之间或与设计选择不一致时写明取舍。证据编号见 [`evidence.md`](evidence.md)。

### DQ1 同步还是异步

- 候选：
  a. 同步阻塞 API（最简基线）
  b. 异步 API 并要求执行器
  c. 同步 API 加内部线程池
- 来源对照：Claude Code 的持久化写入是异步的，带重试、幂等去重与最终丢批次的语义（E3）；Codex 把内存记录、append、persist、flush、shutdown 建成不同承诺（E6）；DeepSeek Harness 区分内存追加、后端接受、flush 与 close/drain（E8）；Pi Agent 区分输入准入、Run 结束、组合层 settled、Task 完成、Submission 完成与 Session close（E15）；OpenCode 区分进程内串行与持久 claim（E12）。这些来源描述的是写入完成点与执行边界，没有把会话接口规定为异步调用，也没有给出同步或异步接口的统一做法；来源无“会话 API 必须是异步”的对应做法，也没有“存储操作本身是同步调用”的证据条目。
- 采用/调整/拒绝与判据评价：采用 E6、E8、E15 的完成点分层（落在 DQ4、DQ12）；拒绝 E3 的异步写入方式作为调用方 API 要求，只把它作为来源实现与反例；同步 API 与线程池的取舍是本质推导（C01 禁止依赖 Runtime，四段使用方代码要求直接顺序书写）。判据评价：a 满足“使用方代码四段可写；不引入运行时”；b 违反 C01，c 无来源做法且需求未要求并行，均不合格。
- 候选比较（使用方代码）：a 让四段使用方代码直接按顺序书写，等待由 `flush` 与 `CloseHandle::wait(timeout)` 显式表达；b 每处调用要加 `.await`，且引入执行器依赖（违反 C01）；c 引入线程与回调约定（R20 负担），需求未要求并行工作。
- 选择：a。
- 拒绝理由：b 违反 C01 对能力 Crate 的依赖约束，需求也没有异步要求；c 没有需求依据，增加并发约定与维护成本。
- 后果与风险：后果：调用方在调用线程上同步等待存储返回；等待由 `flush`、`close().wait(timeout)` 与存储实现耗时决定；异步存储客户端需在存储实现内部自建桥接。；风险：调用方若在不能阻塞的线程上调用，会阻塞自身工作；存储长期不返回时调用方只能放弃该线程，会话不提供取消。最简实现用单把锁串行化所有操作，不验证真实并发调度。
- 推翻条件：出现必须并行驱动多个会话且不能在调用线程阻塞的已确认需求。

### DQ2 入口与角色划分

- 候选：
  a. 一个 `Session` 类型承担全部操作（最简基线）
  b. 按角色拆成 `SessionStore`（创建、选择、恢复、加载运行实例、投影变化、读取入口）、`SessionHandle`（应用调用方）、`RuntimeInstance`（运行组件）、`SessionReader`（观察与记录方）
  c. 每个操作一个自由函数
- 来源对照：来源把会话身份、一次加载的运行实例与持久事实分开（E1、E4、E14、E18）；读取侧有独立入口，能读有效前缀并以新事件追加修复、区分损坏类别并公开是否修改原文件（E9、E15）；Claude Code 的 continue、resume、fork 与 attach 现有实例是不同的生命周期操作（E1）。来源没有形成统一的公共会话接口，也没有按本项目四角色划分入口的对应做法（综合“来源接口组织与扩展点”）。
- 采用/调整/拒绝与判据评价：采用“会话身份与运行实例分开”“观察侧有独立读取与修复入口”；调整：把来源中分散的调用方、读取方与运行实例归并为本项目四个角色对象，每个对象只暴露该角色需要的操作（本质推导，判据：四角色各有入口、观察方不能写入）；a 与 c 在来源无对应做法，拒绝（a 混放角色边界，c 无持有者且每次传标识）。判据评价：b 满足“四角色各有入口，职责单一”，四段使用方代码可写。
- 候选比较（使用方代码）：a 让应用调用方持有写事实的能力，权限边界不清；c 无持有者，调用方每次传标识；b 每个角色只拿到自己需要的操作，观察与记录方无法写入。
- 选择：b。
- 拒绝理由：a 把角色边界混在一起，违反 F03、F04 的只读观察语义；c 无状态入口，标识与配置散落。
- 后果与风险：后果：同一会话可以同时有多个角色对象；观察与记录方只能读取与修复，写入必须经应用调用方或运行组件的对象。；风险：对象数量增加，调用方需要为同一会话选对入口（观察用 `SessionReader`，写入用句柄或运行实例）；角色误用只能通过类型边界阻止，不能防止调用方持有多个对象。
- 推翻条件：需求合并角色或要求单一入口。

### DQ3 标识、句柄与运行实例的生命周期

- 候选：
  a. 会话标识就是句柄或运行实例的编号（最简基线）
  b. 标识独立，句柄与运行实例各持写者令牌，运行实例替换或关闭使旧句柄失效，按标识可再次选择
  c. 标识独立，句柄永不失效
- 来源对照：来源中会话标识在运行实例替换后保持不变（E1、E4、E10、E18）；Claude Code 的 attach 现有实例与同 ID 独立写者是不同场景（E1）；Pi Agent 区分选择旧会话、关闭与重开后的句柄失效（E14、E27）。来源没有“句柄永不失效”的做法，也没有把会话标识等同于句柄编号的做法。
- 采用/调整/拒绝与判据评价：采用稳定标识与“替换或关闭使旧句柄失效”（E1、E14、E27、E18）；调整：来源把写者所有权记在存储 claim 或内核锁中（E5、E9、E12），本设计在会话对象内用不透明写者令牌表达，存储只接收令牌；a 与 c 拒绝。判据评价：b 覆盖 F01-S1—S4 与 F09-S6、S7；a 不满足 F01 结果 1、2，c 不满足 F01-S2。
- 候选比较（使用方代码）：a 不满足 F01 结果 1、2；c 不满足 F01-S2“替换前的句柄显示为失效”；b 覆盖 F01-S1—S4 与 F09-S6、S7。
- 选择：b。
- 拒绝理由：a 把标识与运行实例生命周期绑定；c 缺少失效语义。
- 后果与风险：后果：标识格式不透明，只要求非空；`SessionId::parse` 不检查存在性（F01-S4）；替换前的旧句柄与新句柄可同时存在，旧句柄写入得到 `HandleInvalidated`。；风险：调用方若缓存旧句柄并在替换后继续使用，会得到失效错误而不是透明成功；令牌生成与比较的正确性由实现保证，最小实现只验证单进程行为。
- 推翻条件：需求允许句柄跨运行实例替换继续有效。

### DQ4 完成点与刷写时机

- 候选：
  a. 提交返回即表示已持久化（最简基线）
  b. 提交返回完成点状态，`flush(write_id)` 显式推进刷写，完成点状态与持久读取一致
  c. 提交后由后台线程异步刷写
- 来源对照：Claude Code 的持久化写入异步、带重试与幂等去重，最终可能丢批次（E3）；Codex 把内存记录、append、persist、flush、shutdown 建成不同承诺（E6）；DeepSeek Harness 区分内存追加、后端接受、flush 与 close/drain（E8）；Pi Agent 区分输入准入、Run 结束、组合层 settled、Task 完成、Submission 完成与 Session close（E15），并区分首次写入、追加失败回滚、deferred 丢失窗口与重开后的句柄失效（E27）；Claude Code 把 Turn 结果、进程退出、后台工作与 SessionEnd 分别观察（E16）。来源没有“提交即持久化”的做法；c 的来源对应做法是 E3 的异步写入，但它最终可能丢批次。
- 采用/调整/拒绝与判据评价：采用“接受、持久接受、刷写、关闭分层报告”（E6、E8、E15、E27）；调整：来源名称各异，本设计统一为 `in_session`、`store_accepted`、`flushed` 三个完成点，关闭结果单列；拒绝 a（与 E6、E8 的分层相反）与 c（E3 的异步写入有丢批次反例，且需求未要求）。判据评价：b 使未刷写事实不出现在持久读取结果中（F02-S2），失败分别在 `store_accepted` 与 `flushed` 报告（F02-S3、S4）。
- 候选比较（使用方代码）：a 不满足 F02-S2、S3、S4；c 增加并发约定；b 使未刷写事实不出现在持久读取结果中（F02-S2），失败分别在 `store_accepted` 与 `flushed` 报告（F02-S3、S4）。
- 选择：b。
- 拒绝理由：a 无法区分完成点；c 没有需求依据且增加线程约定。
- 后果与风险：后果：内存会话的存储与刷写完成点为 `NotApplicable`（F02-S11）；调用方需要显式调用 `flush` 才能推进已刷写完成点；刷写失败只报告为 `flushed: PointState::Failed`，不进入 `WriteError`。；风险：调用方若只读提交结果而不调用 `flush`，持久化完成点停留在 `Pending`；多次 `flush` 或存储不返回时调用同步阻塞；刷写失败后调用方需要自行决定是否重试或关闭。
- 推翻条件：需求要求自动刷写或完成点数量变化。

### DQ5 接受规则与中断处置

- 候选：
  a. 忙碌时一律接受（最简基线）
  b. 配置 `AcceptanceRule`（立即执行、等待前序结束后执行、忙碌时拒绝）与 `InterruptRule`（保留为待处理、丢弃、另行处理），默认接受并保留待处理
  c. 由调用方自行检查忙碌状态
- 来源对照：Pi Agent 区分单活动 Run 与 busy 输入策略（E14），并区分输入准入与其他完成点（E15）；Claude Code 的运行中输入有独立生效时点，interrupt 后未读输入需要独立语义（E16）。来源没有“由调用方自行检查忙碌状态”的做法，也没有“忙碌时一律接受”的统一做法。
- 采用/调整/拒绝与判据评价：采用 busy 输入策略可配置（E14）与中断后未读输入独立处置（E16）；调整：来源策略与命名不同，本设计合并为 `AcceptanceRule` 三值与 `InterruptRule` 三值，默认接受并保留待处理；拒绝 a（缺少规则，不满足 F02-S5、S6）与 c（忙碌状态本身不对外可见，调用方无法可靠判断）。判据评价：b 覆盖 F02-S5—S10，忙碌、拒绝、延迟与中断处置可观察。
- 候选比较（使用方代码）：a 不满足 F02-S5、S6；c 把并发状态判断留给调用方，易错；b 覆盖 F02-S5—S10。
- 选择：b。
- 拒绝理由：a 缺少规则；c 要求调用方记住忙碌状态，且忙碌状态本身不对外可见。
- 后果与风险：后果：`WaitAfterCurrent` 的输入进入待处理列表，前序工作 `finish` 后提升为事实；`interrupt` 对未处理输入报告处置类别，但不取消在途工作。；风险：调用方若把 `interrupt` 理解为中止在途工作会误判；`HandleSeparately` 只报告写入编号与处置类别、不带回输入文本，调用方需自行保留原文才能在会话外处置。
- 推翻条件：需求要求中断本身取消在途工作或需要更多处置类别。

### DQ6 事实与投影的存放、投影变化入口

- 候选：
  a. 投影就是事实列表（最简基线）
  b. 事实与投影分开保存，投影变化由 `SessionStore::apply_projection_change` 应用（压缩、替换、重置、编辑、重建），投影带与事实的对应关系或标为不可用
  c. 投影由运行组件每次自行计算
- 来源对照：Claude Code 区分 transcript 原始事实与 Context Window 压缩投影，文件 checkpoint 与后台进程不属于同一份会话事实（E2）；Codex 的持久事实与模型可见历史分开，恢复时显式重建（E4）；DeepSeek Harness 的 replacement 不删除事实（E7）；OpenCode 区分完整消息读取、pending 输入与模型请求范围（E11）；Pi Agent 分开原始事实、活动历史、模型投影与瞬态，并为投影保留来源关联（E13）；压缩、reset 与 context edit 不应被误写成删除原始事实（E28）。来源对“投影与事实的对应关系是否可追溯”不一致：E2 只说明压缩投影与原始记录需分别读取，E13 为投影保留来源关联。
- 采用/调整/拒绝与判据评价：采用事实与投影分开、投影变化不改事实（E2、E4、E7、E11、E13、E28）；调整：对 E2 与 E13 的分歧，不强制对应关系总可用，而用 `Provenance::{Mapped, Unavailable}` 同时表达“可追溯”（E13）与“不可追溯”（E2 所述压缩投影的情形）；投影变化由边界外的 Context 能力经 `SessionStore::apply_projection_change` 发起（来源在内部产生投影，本项目 Session 不包含 Context 投影算法，属本质推导与项目边界）；拒绝 a（投影即事实，违反 F03-S1—S5）与 c（来源无每次由运行组件计算投影的统一做法，且无法保证事实不变）。判据评价：b 用 `Provenance::{Mapped, Unavailable}` 覆盖 F03-S7—S10。
- 候选比较（使用方代码）：a 不满足 F03-S1—S5；c 无法保证事实不变与对应关系信号；b 用 `Provenance::{Mapped, Unavailable}` 区分（F03-S7—S10）。
- 选择：b。
- 拒绝理由：a、c 都违反 F03 对事实不变与投影来源信号的要求。
- 后果与风险：后果：`Compress`、`Reset`、`Rebuild` 保留对应关系；`Replace`、`Edit` 的对应关系为 `Unavailable`。；风险：`Unavailable` 时调用方无法从投影追溯事实位置；投影写入失败返回存储错误，已写入的事实不受影响；最简实现不验证多写者同时改投影的顺序。
- 推翻条件：Context 能力要求更多投影变化词汇。

### DQ7 写者所有权与版本冲突

- 候选：
  a. 不加检查，后写覆盖（最简基线）
  b. 存储提供方按写者令牌与期望版本检查，冲突返回 `OwnershipConflict`
  c. 会话内部持锁检查
- 来源对照：Codex 在恢复写入前取得 writer ownership 并重验证 revision（E5），并把单任务 Session、进程内 registry、存储写者所有权与外部恢复许可分层（E20）；DeepSeek Harness 以单写者、连续序号与读前缀保证，跨进程用内核锁，所有权冲突可区分（E9）；Pi Agent 的单写者边界不能由“已持久化”推导出多写者（E14）；Claude Code 同 ID 多写者可能丢历史（E17）。OpenCode 的持久 claim 是恢复记录，明确不是跨进程分布式锁，也不提供 fencing token（E12）。
- 采用/调整/拒绝与判据评价：采用写入前按所有权与版本检查、冲突可区分（E5、E9、E20），以及 E14、E17 的失效教训；拒绝把持久 claim 当作跨进程互斥（E12 明确否定）；调整：来源的跨进程互斥由内核锁或托管协议实现（E9、E12），本设计只在存储端口暴露所有权与版本参数，跨进程检测由存储实现承担，不把锁机制写入契约；a 与 c 拒绝（a 静默覆盖，c 只覆盖单进程且来源无对应做法）。判据评价：b 使 F04-S10、F06-S1、S2、F08-S2 的冲突可区分且不静默覆盖。
- 候选比较（使用方代码）：a 不满足 F04-S10、F06-S1、S2、F08-S2；c 只在单进程有效；b 由 `SessionStorage::append` 的 `writer` 与 `expected_version` 承担，跨进程同样有效（前提是存储提供方实现所有权或版本检查）。
- 选择：b。
- 拒绝理由：a 静默覆盖；c 不满足并发访问方前提。
- 后果与风险：后果：冲突方写入不生效，已有事实保留；恢复与替换运行实例时转移写者所有权，关闭后释放。；风险：存储提供方若不真正检查所有权与版本，冲突只在单进程内被检测到；最小实现只在进程内验证，不验证真实跨进程存储与锁；所有权接管时机若实现错误会让旧写者继续写入。
- 推翻条件：需求取消跨进程并发承诺。

### DQ8 重复请求去重作用域

- 候选：
  a. 不去重（最简基线）
  b. 按请求标识全局去重
  c. 按会话标识与请求类型划分作用域，同作用域回放第一次结果，跨作用域返回 `RequestConflict`
- 来源对照：OpenCode 要求幂等写明作用域与第一次写入规则，创建与输入的重试策略不同，跨 Session 或跨类型冲突不能静默吞并（E25）；Pi Agent 有 requestId 去重作用域（E14）；Claude Code 的异步写入有幂等去重（E3）。来源没有“不去重”或“全局去重”的做法。
- 采用/调整/拒绝与判据评价：采用按会话与请求类型划分作用域、同作用域回放第一次写入结果、跨作用域冲突（E25、E14、E3）；调整：来源把去重表放在各自入口或存储中（E3、E14），本设计把“去重表存放位置”列为可自由选择，契约只规定可观察结果；拒绝 a（不满足 F06-S4）与 b（与 E25 相反，会把不同会话或不同类型的请求静默吞并，不满足 F06-S5、S6）。判据评价：c 覆盖 F06-S4—S10，去重结果与提交方角色无关。
- 候选比较（使用方代码）：a 不满足 F06-S4；b 会把不同会话或不同类型的请求静默吞并，不满足 F06-S5、S6；c 覆盖 F06-S4—S10。
- 选择：c。
- 拒绝理由：a 缺少去重；b 作用域过宽。
- 后果与风险：后果：去重表由入口维护；`dedup_scope` 返回会话与类型；同一请求标识重复提交得到第一次写入的写入编号、处置与 `replayed` 标记。；风险：去重表若只存在进程内，进程重启或跨进程访问时不生效；最简实现用进程内全局表模拟跨入口可见，真实实现需由存储或运行环境保证。
- 推翻条件：需求要求跨会话去重。

### DQ9 分支的继承与复制

- 候选：
  a. 分支共享原会话对象（最简基线）
  b. 分支得到新标识，复制切点前缀到新会话，来源记为 `BranchSource`，继承报告列出配置、投影、待处理输入三类并标注继承、重置或未定义，未列类别按未定义报告
- 来源对照：Claude Code 的 fork 更换标识（E1）；Codex 的分支区分立即复制、延迟复制与引用来源，并保存精确位置与 lineage（E5）；OpenCode 的 fork 更换身份、复制 settled 前缀、清零用量并隔离后续追加（E11）；Pi Agent 区分同文件分支与跨文件 fork（E14），并指出非消息状态的继承规则需要说明（E28）；DeepSeek Harness 的分支保存精确继承前缀与独立子身份，普通 fork、显式父子关系与存储共享前缀是不同概念（E22）。来源对非消息状态的继承规则不统一（E28）。
- 采用/调整/拒绝与判据评价：采用新身份、精确前缀与来源记录（E1、E5、E11、E22）；调整：对 E28 的分歧与 E5 的多种复制方式，本设计只承诺继承报告列出三类并标注取值，不规定取值、不选择复制方式（可自由选择项），未列类别报告未定义；拒绝 a（不满足 F07-S1、S2，且来源无不换身份的分支做法）。判据评价：b 只承诺报告标注，不规定各类别取值（F07-S5、S6）。
- 候选比较（使用方代码）：a 不满足 F07-S1、S2；b 只承诺报告标注，不规定各类别取值（F07-S5、S6）。
- 选择：b。
- 拒绝理由：a 没有独立身份与隔离。
- 后果与风险：后果：分支复制切点前缀到新会话，来源可被读取；继承报告固定列出配置、投影、待处理输入三类。；风险：继承取值在实现阶段才能确定，调用方若依赖某一类别的具体取值可能随实现变化；复制整个前缀有存储与时间成本；延迟复制或引用来源（E5）未纳入本设计。
- 推翻条件：需求确定具体继承规则或要求延迟复制。

### DQ10 回退方式

- 候选：
  a. 回退删除后续事实（最简基线）
  b. 保留事实，只移动当前指向，写入前比较版本，不一致返回冲突且不部分生效
- 来源对照：来源中写明“写新不可变历史并切换当前指针”的只有 Codex，它把内容不变性与当前位置变更分开并暴露冲突（E19）；OpenCode 有 revert 语义但已读范围未展开具体机制（E11），按“来源未展开机制”处理，不作为本机制的支持证据。来源没有“回退删除后续事实”的做法。
- 采用/调整/拒绝与判据评价：采用 E19 的保留事实、移动当前指向、写前比较版本与冲突可观察；调整：本设计把回退作为原会话上的操作，成功返回 `Reverted { pointer }`，冲突返回 `Conflict { current }`，不追加回退事实（可自由选择项“追加记录或切换指针”取切换指针）；拒绝 a（与 E19 相反，且违反 F08-S1 历史保留）。判据评价：b 覆盖 F08-S1—S3。
- 候选比较（使用方代码）：a 违反 F08-S1 历史保留；b 覆盖 F08-S1—S3。
- 选择：b。
- 拒绝理由：a 删除历史。
- 后果与风险：后果：回退目标位置由调用方给出；回退只改当前指向，已追加事实仍可读；版本不一致时返回冲突且不部分生效。；风险：只有 Codex 一个来源写明该机制（E19），来源支撑面窄；回退目标是否合法由调用方负责，本设计不校验目标是否在历史内；切换指针不留下回退事实，观察方只能从当前指向看出变化。
- 推翻条件：需求允许删除历史或要求追加回退记录。

### DQ11 恢复范围、续跑与副作用

- 候选：
  a. 恢复总是同时恢复历史与配置（最简基线）
  b. 按 `RestoreScope`（只历史、历史与配置）分别报告结果；失败时按 `RestoreFailure` 给出类别且不给句柄；续跑报告最后提交阶段；外部副作用标为结果未知
- 来源对照：Codex 区分恢复历史、恢复配置与恢复执行，公共恢复语义不得承诺原任务或连接续存，外部副作用需独立处理未知结果（E18）；Claude Code 的恢复路径（本地 resume、attach、外部 store、cloud）事实范围不同（E3）；DeepSeek Harness 恢复时先读有效连续前缀并以新事件追加修复，未知事件、版本不兼容、损坏与所有权冲突可区分（E9），并在模型与顶层工具副作用前设置可失败关闭的检查点，但不把它夸大为外部副作用与日志的分布式事务（E23）；OpenCode 的恢复是有预算的至少一次过程，不承诺外部副作用 exactly-once（E12）；Pi Agent 区分崩溃恢复与选择旧会话（E14），并区分最后提交发生在输入准入、prepare、request、partial response、tool result 或 Task checkpoint 的哪个阶段（E28）；Codex 区分 warm resume 与 cold resume（E18）。
- 采用/调整/拒绝与判据评价：采用恢复范围区分（E18、E3）、最后提交阶段（E28）、外部副作用未知（E18、E12、E23）；调整：E12 的恢复预算与至少一次语义只作为候选机制，不进入契约（需求边界不规定恢复预算）；E23 的检查点只用于标明最后提交阶段，不承诺外部副作用与日志的事务；拒绝“恢复历史即续跑活动工作”（E18 明确指出是不同能力）。判据评价：b 覆盖 F05-S1—S16；只恢复历史时句柄按默认内存配置运行、不持久化（见契约 `RestoreScope::HistoryOnly` 注释）。
- 候选比较（使用方代码）：a 不满足 F05-S16；b 覆盖 F05-S1—S16。
- 选择：b。
- 拒绝理由：a 范围不可区分。
- 后果与风险：后果：恢复失败不产生会话，`handle` 为 `None`；只恢复历史得到的句柄按默认内存配置运行，不持久化后续写入，也不恢复待处理输入；续跑只报告最后提交阶段，不承诺外部副作用只执行一次。；风险：调用方若把只恢复历史的句柄当作持久会话继续写入，写入不会持久化；外部副作用的未知结果不能被会话日志消除，调用方需自行去重；`restore` 同步阻塞且不设期限，存储长期不返回时只能放弃调用线程。
- 推翻条件：需求要求恢复预算或重试策略。

### DQ12 关闭与在途工作

- 候选：
  a. `close()` 直接释放并让句柄失效（最简基线）
  b. `close()` 返回 `CloseHandle`，`wait(timeout)` 报告关闭结果与在途工作终态，不消费句柄；关闭开始后新输入被拒绝；旧句柄随后写入得到 `HandleClosed`
- 来源对照：Codex 的关闭路径先停止准入、取消任务、保存明确的待处理事实，再清理资源和关闭写句柄，最终持久化失败仍需可观察（E21）；DeepSeek Harness 走 close/drain 并保留后台写失败（E8）；Pi Agent 区分 Session close 与其他完成点（E15）以及重开后的句柄失效（E27）；Claude Code 把进程退出、后台工作与 SessionEnd 分别观察（E16）；Codex 把 shutdown 作为独立承诺（E6）。来源没有“直接释放”的做法。
- 采用/调整/拒绝与判据评价：采用停止准入、保存待处理事实、报告关闭结果与失败、关闭后旧句柄失效（E21、E8、E15、E27）；调整：来源的“取消任务”（E21）不设为会话强制行为，在途工作由运行组件通过 `WorkHandle::finish` 报告终态，会话不取消在途工作（需求 F09 只要求终态可观察）；拒绝 a（与 E21、E8 相反，无法观察完成点与失败）。判据评价：b 覆盖 F09-S1—S7。
- 候选比较（使用方代码）：a 无法观察完成点与在途终态；b 覆盖 F09-S1—S7。
- 选择：b。
- 拒绝理由：a 缺少完成点。
- 后果与风险：后果：在途工作由运行组件 `WorkHandle::finish` 报告终态；未报告时 `wait` 超时返回 `TimedOut`，关闭不回滚；关闭等待刷写失败报告为 `CloseOutcome::Failed`。；风险：运行组件若漏调 `finish`，关闭会一直超时；调用方需在 `wait` 时给出期限并可在超时后再次等待；最简实现中 `wait` 忽略超时长度，只检查在途工作是否完成。
- 推翻条件：需求要求关闭强制取消在途工作或自动超时。

### DQ13 读取问题与修复模式

- 候选：
  a. 读取失败统一返回一个错误（最简基线）
  b. `SessionReader::read_facts` 返回事实、问题列表、前缀结束位置与是否修改原文件；`repair(mode)` 区分原地修复与写副本修复
- 来源对照：DeepSeek Harness 读取有效连续前缀并以新事件追加修复，未知事件、格式版本、物理损坏、所有权冲突与句柄关闭使用可区分失败（E9）；Pi Agent 的损坏处理区分可截断尾部、可跳过记录与已确认缺失，并公开是否修改原文件（E15），区分首次写入、追加失败回滚、原子提交、顺序可见、deferred 丢失窗口与重开后的句柄失效（E27）。来源没有“读取失败统一返回一个错误”的做法。
- 采用/调整/拒绝与判据评价：采用问题分类不合并与是否修改原文件可观察（E9、E15、E27）；调整：来源的修复方式（追加修复、截断、跳过）不同，本设计统一为 `RepairMode::{InPlace, Copy}` 两种，`ReadIssue` 覆盖 E9 与 E15 的类别；拒绝 a（把类别合并，不满足 F04-S2—S9）。判据评价：b 用 `ReadIssue` 与 `RepairMode` 覆盖 F04-S2—S9。
- 候选比较（使用方代码）：a 不满足 F04-S2—S9；b 用 `ReadIssue` 与 `RepairMode` 覆盖。
- 选择：b。
- 拒绝理由：a 把类别合并。
- 后果与风险：后果：未知事件被报告但前后事实可读；缺口给出位置；写副本修复不修改原文件，原地修复会修改。；风险：跳过与截断可能丢失事实，调用方需在修复前确认策略；最简实现不验证真实文件损坏与版本不兼容的解析细节。
- 推翻条件：需求要求自动修复或自动跳过。

### DQ14 存储提供方端口

- 候选：
  a. 会话直接读写文件（最简基线）
  b. 按职责拆成原子能力 trait（`SessionLifecycleStorage`、`SessionRecordStorage`、`SessionProjectionStorage`、`SessionRepairStorage`、`SessionOwnershipStorage`），再以不新增方法的组合 trait `SessionStorage` 经 supertrait 汇总；组合根注入 `Arc<dyn SessionStorage>`，会话内部各路径只持有自己使用的原子能力 trait 对象
  c. 一个包含全部 13 个方法的单一 trait
  d. 每个能力一个互不组合的端口，由调用方分别注入
- 来源对照：来源把存储访问组织为独立存储层或存储中立接口：Codex 的 `thread-store`（E4、E20），DeepSeek Harness 的 SessionStore、持久化句柄与 JSONL 后端（E8），OpenCode 的存储层与持久 claim（E12）；写者所有权与版本检查在存储层（E5、E9、E20）。来源没有形成统一的公共会话接口（综合“来源接口组织与扩展点”），也没有把端口拆成多个原子能力 trait 的对应做法；Rust 标准库以原子能力 trait 与 supertrait 组合组织接口（如 `Read`、`Write`、`BufRead: Read`）是语言惯例与项目约束（R19），不是来源事实。
- 采用/调整/拒绝与判据评价：采用存储层承担所有权与版本检查、存储实现可替换（E4、E5、E8、E9、E20，C01）；调整：来源接口不统一，本设计按调用方职责拆成五个原子能力 trait 并以组合 trait 汇总，由组合根一次注入后在会话内部按路径拆分持有（本质推导，判据：R19 要求调用方只依赖自己使用的能力）；拒绝 a（违反 C01 可替换性）、c（违反 R19 的 SRP、ISP：元数据、记录、投影、修复与所有权堆在同一接口，观察方被迫实现写方法）、d（调用方分别注入过碎，组合根与每个调用方都要接线，`StubStorage` 仍需实现全部能力）。判据评价：b 中观察与记录方的读取路径只持有元数据、记录、投影与修复四个 trait，运行组件持有记录、投影、元数据与所有权，句柄持有元数据、记录、投影与所有权，存储入口持有全部五个用于组装；`StubStorage` 分五个 impl 实现后自动满足 `SessionStorage`。
- 候选比较（使用方代码）：a 违反 C01 可替换性；c 违反 R19；d 使组合根与每个调用方分别接线；b 的读取路径不持有写入与所有权 trait，写入路径不持有修复 trait，组合 trait 只汇总不新增方法。
- 选择：b。
- 拒绝理由：a 不可替换；c 职责混放；d 调用方注入过碎。
- 后果与风险：后果：存储提供方按五个原子能力 trait 实现；组合根用 `SessionStore::new_with_storage` 注入一个组合实现；会话内部各对象只持有各自需要的原子能力 trait 对象。；风险：组合根注入的仍是完整组合 trait，若某个对象在构造时把全部能力传下去，依赖隔离会退化为只在 trait 定义上成立；五个 trait 的边界若按实现方习惯调整，调用方依赖面会随之变化；最小实现的拆分只由字段类型与构造代码验证，没有编译期阻止对象多拿能力。
- 推翻条件：出现需要同一能力再细分读写或批量接口的调用方。

### DQ15 错误类别与结果形状

- 候选：
  a. 所有失败用一个 `String`（最简基线）
  b. `SessionError`（未找到、存储错误、不可用）、`WriteError`（写失败、所有权冲突、句柄已关闭、句柄失效、请求冲突）、`HandleError`（已关闭、已失效、存储错误，用于非写入的句柄操作）、`WaitError`（超时、会话错误）、`RestoreFailure` 与 `ReadIssue` 分别表达
- 来源对照：DeepSeek Harness 区分内存追加、后端接受、flush 与 close/drain，后台写失败显式保留（E8），并以可区分失败报告未知事件、格式版本、物理损坏、所有权冲突与句柄关闭（E9）；Pi Agent 区分损坏分类与关闭后句柄失效（E15、E27）；Claude Code 给出写入失败与丢批次的信号（E3）。来源没有统一的结果对象，也没有“所有失败用一个字符串”的做法。
- 采用/调整/拒绝与判据评价：采用失败类别可区分、完成点与失败分开（E8、E9、E15、E27）；调整：来源命名各异，本设计按调用方通道分为 `SessionError`、`WriteError`、`HandleError`、`WaitError`、`RestoreFailure`、`ReadIssue`，`SubmitResult` 按结局分为 `Accepted`、`Rejected`、`Failed`；拒绝 a（把类别合并，不满足 F04 结果 1、2）。判据评价：b 每个类别有独立产生路径。
- 候选比较（使用方代码）：a 不满足 F04 结果 1、2；b 每个类别有独立产生路径。
- 选择：b。
- 拒绝理由：a 把类别合并。
- 后果与风险：后果：`SubmitResult` 按结局分为 `Accepted`、`Rejected`、`Failed` 三个变体；只有 `Accepted` 携带写入编号与处置，失败时调用方按错误类别处置。；风险：类别数量多，调用方需要分别处理 `WriteError`、`HandleError`、`SessionError` 与 `WaitError`；同一不可用情形在不同通道有不同变体名（`HandleClosed`、`HandleError::Closed`、`SessionError::Unavailable`），调用方跨通道转换时需映射。
- 推翻条件：需求合并错误类别。

## 领域模型与对外契约

| 对象 | 存在理由 | 必要性 | 身份与生命周期 | 与其他对象的关系 | 名称依据 |
| --- | --- | --- | --- | --- | --- |
| 会话（`SessionId`） | 跨运行实例替换、关闭与恢复保持稳定身份（F01） | 去掉则无法按标识找回会话 | 值类型，创建签发，不透明非空文本，生命周期跨越句柄与运行实例 | 被句柄、运行实例、分支来源、去重作用域引用 | 名称表达会话本身 |
| 会话入口（`SessionStore`） | 组合根注入存储并提供创建、选择、恢复、加载运行实例、投影变化与读取入口 | 去掉则调用方无法取得句柄与运行实例 | 可克隆共享的入口对象，随组合根创建 | 持有 `SessionStorage` 端口；产生句柄、运行实例、读取入口 | 名称表达会话的入口 |
| 会话句柄（`SessionHandle`） | 应用调用方操作会话的持有对象（F01、F02、F09） | 去掉则调用方每次传标识 | 可克隆，状态 `Active`、`Invalidated`、`Closed`；操作不消费句柄 | 由入口产生；操作同一 `SessionId` | 名称表达应用调用方持有的句柄 |
| 运行实例（`RuntimeInstance`） | 运行组件读写会话的持有对象（F01、F03） | 去掉则运行组件无绑定标识的入口 | 由 `load_runtime` 产生；替换后旧句柄失效，旧运行实例的写入返回 `HandleInvalidated` | 绑定 `SessionId`；产生响应草稿与工作句柄 | 名称表达运行组件实例 |
| 响应草稿（`ResponseDraft`） | 运行组件完成或放弃一次响应的写入入口（F03） | 去掉则未完成响应与事实无法区分 | 由 `begin_response` 产生，不消费；完成才写入事实，放弃不写 | 绑定 `RuntimeInstance` 与 `SessionId` | 名称表达未完成的响应草稿 |
| 工作句柄（`WorkHandle`） | 运行组件报告在途工作终态的入口（F09） | 去掉则关闭无法观察在途工作终态 | 由 `begin_work` 产生，`finish` 报告终态 | 绑定 `RuntimeInstance` 与 `SessionId` | 名称表达一项在途工作 |
| 读取入口（`SessionReader`） | 观察与记录方只读读取、修复（F04） | 去掉则观察方与写入方权限不分 | 由 `reader` 产生，不持有写者令牌 | 读取同一会话的持久存储 | 名称表达只读读取 |
| 存储提供方端口（`SessionStorage` 及五个原子能力 trait） | 隔离存储实现与所有权、版本检查（C01、F04、F06），并按调用方职责拆分能力 | 去掉则能力绑定具体存储或接口职责混放 | 由组合根实现；方法同步返回 | 五个原子能力 trait 被 `SessionStorage` 组合；被入口、运行组件与观察入口使用 | 名称表达存储提供方与各项能力 |
| 事实（`FactRecord`） | 不可变历史记录（F03） | 去掉则投影变化无原始依据 | 值类型，带位置与类型 | 被投影引用；由运行组件追加 | 名称表达已发生的事实 |
| 投影（`ProjectionView`、`ModelProjection`） | 模型请求范围的历史投影（F03） | 去掉则无法与事实分开 | 值类型，带 `ViewScope` 与 `Provenance` | 由事实派生或替换；与事实分开保存 | 名称表达投影 |
| 完成点（`WriteCompletion`） | 三个完成点分别报告（F02） | 去掉则接受与持久化不可区分 | 值类型，随写入查询 | 对应一次 `WriteId` | 名称表达写入完成点 |
| 分支结果（`BranchResult`、`BranchSource`、`InheritanceReport`） | 分支身份、来源与继承范围（F07） | 去掉则分支来源与继承不可观察 | 创建时返回；来源可被读取 | 引用原会话标识与切点 | 名称表达分支结果 |
| 恢复报告（`RestoreReport`、`ScopeOutcome`） | 恢复范围分别报告（F05） | 去掉则历史与配置恢复结果混合 | 恢复时返回；失败时无句柄 | 持有新句柄 | 名称表达恢复报告 |
| 关闭句柄（`CloseHandle`、`CloseResult`） | 关闭开始与完成点（F09） | 去掉则关闭完成不可观察 | 由 `close` 产生，`wait` 给出结果 | 报告在途工作终态 | 名称表达关闭进度 |

关键流程：

1. 创建：`SessionStore::create(SessionConfig)` → `CreatedSession { id, handle }`；持久化会话在存储中建立元数据。
2. 提交：`SessionHandle::submit(Input, SubmitOptions)` → `SubmitResult`。忙碌时按 `AcceptanceRule` 处置；`WaitAfterCurrent` 进入待处理；`RejectWhileBusy` 返回 `Rejected(SessionRule)`；去重按 `(会话, 请求类型)` 判定；持久化会话立即 `append`，`flush` 推进已刷写完成点。
3. 投影变化：`SessionStore::apply_projection_change(id, ProjectionChange)` 只写投影，不改事实。
4. 分支：`SessionHandle::branch(at)` 复制切点前缀到新会话并返回继承报告。
5. 回退：`SessionHandle::revert(target)` 比较版本，成功返回 `Reverted { pointer }`，冲突返回 `Conflict { current }`。
6. 恢复：`SessionStore::restore(id, RestoreRequest)` 按范围报告 `ScopeOutcome`；失败时 `handle` 为 `None`。`HistoryOnly` 恢复出的句柄按默认内存配置运行，读取恢复出的历史快照，后续写入与配置修改不持久化；`HistoryAndConfig` 恢复持久配置，句柄按该配置运行。
7. 关闭：`SessionHandle::close()` → `CloseHandle::wait(timeout)`；关闭开始后新输入被拒绝，关闭完成后旧句柄写入返回 `HandleClosed`。

不变量：

- 投影变化不删除或改写事实。
- 已提交事实只在追加位置增长；回退只改当前指向。
- 句柄失效只由运行实例替换或关闭引起。
- 未刷写事实不出现在持久读取结果中。
- 去重结果与提交方角色无关。

模块边界：契约全部位于 Session 能力；存储实现经 `SessionStorage` 端口注入；不依赖 Loop、Runtime、CLI、HTTP 或 Provider。

## 契约走查

### 对外操作

- `SessionStore::create` / `select` / `restore` / `load_runtime`：应用调用方与运行组件使用，同步返回结果。
- `SessionHandle::submit` / `interrupt` / `update_config` / `revert` / `branch`：应用调用方使用，同步返回结果或类别。`interrupt` 不取消在途工作，在途工作的终态只由 `WorkHandle::finish` 报告，并经 `close().wait` 的在途终态列表观察；`interrupt` 只报告待处理输入的处置。
- `SessionHandle::flush` / `completion` / `visible_position` / `facts` / `projection` / `pending_inputs` / `current_pointer` / `resume_work` / `dedup_scope` / `status`：应用调用方同步读取。
- `SessionHandle::close` → `CloseHandle::wait(timeout)`：应用调用方使用，两段完成点。
- `SessionReader::read_facts` / `read_projection` / `read_pending_inputs` / `current_pointer` / `branch_source` / `repair`：观察与记录方同步读取或修复。
- `RuntimeInstance::projection` / `append_fact` / `begin_response` / `begin_work` / `release`：运行组件同步使用。
- `SessionStorage` 组合 trait 与五个原子能力 trait（`SessionLifecycleStorage`、`SessionRecordStorage`、`SessionProjectionStorage`、`SessionRepairStorage`、`SessionOwnershipStorage`）：存储提供方实现，由组合根以 `Arc<dyn SessionStorage>` 注入；组合 trait 不新增方法。会话内部在注入时把组合 trait 拆成五个原子能力 trait 对象，各路径只持有自己使用的部分：读取路径持有元数据、记录、投影与修复，运行组件与响应草稿持有记录、投影、元数据与所有权，句柄与关闭路径持有元数据、记录、投影与所有权，入口对象持有五个用于组装。

### 返回值、错误与枚举变体

- `SessionError`：`NotFound` 来自选择或恢复未知标识（F01-S4）；`Storage` 来自存储提供方报告的读写失败（`StorageError::ReadFailed` 或 `WriteFailed`）；`Unavailable` 来自句柄或运行实例不可用。调用方按类别决定重试或放弃。
- `SessionReader` 的读取与修复方法统一返回 `Result<_, SessionError>`：存储读失败返回 `Err(SessionError::Storage(_))`，不伪装成空结果；存储返回的数据异常仍在 `Ok` 结果内按 `ReadIssue` 报告。
- `WriteError`：`WriteFailed` 来自存储接受失败或追加失败（F04-S1）；刷写失败不走该类别，只报告为完成点 `flushed: PointState::Failed` 或关闭结果失败；`OwnershipConflict` 来自存储层所有权或版本冲突（F04-S10、F06-S1、S2）；`HandleClosed` 来自已关闭句柄（F09-S6、S7）；`HandleInvalidated` 来自运行实例替换后失效的句柄（F01-S2）；`RequestConflict` 来自跨会话或跨类型的请求标识（F06-S5、S6）。
- `HandleError`：`Closed`、`Invalidated`、`Storage`；用于 `interrupt`、`flush`、`revert`、`update_config` 等非写入操作。`flush` 同步阻塞到存储返回，不设期限、不提供取消，存储长期不返回时调用方只能放弃调用线程；存储刷写失败报告为完成点 `flushed: PointState::Failed`，不返回 `HandleError::Storage`；`HandleError::Storage` 用于 `update_config`、`revert` 读写配置或元数据失败；句柄不可用时返回 `Closed` 或 `Invalidated`。`WaitError::Session` 在等待时无法访问会话时返回，关闭不被取消。
- `SubmitResult`：枚举。`Accepted { write_id, disposition, replayed, error }` 表示输入被接受，存储接受失败时 `error` 为 `Some(WriteFailed)` 且写入编号仍可查（F02-S4）；`Rejected { disposition }` 表示按会话规则或关闭状态拒绝；`Failed { error }` 表示未进入会话。调用方通过 `write_id()`、`disposition()`、`is_replayed()`、`error()` 读取。
- `PointState`：`Complete`、`Pending`、`Failed`、`NotApplicable`；内存会话的持久化完成点为 `NotApplicable`（F02-S11）。
- `Disposition`：`ExecuteNow`、`WaitAfterCurrent`、`Rejected(SessionRule)`、`Rejected(Closing)`。
- `ReadIssue`：`PartialTail`、`SkippableCorruption`、`MissingRecord`、`Gap`、`UnknownEvent`、`VersionIncompatible`；每类对应一个判定场景（F04-S2—S9）。
- `RestoreFailure`：历史或配置的缺失、损坏、版本不兼容（F05-S10—S15）。
- `Provenance`：`Mapped` 给出投影项与事实位置的对应；`Unavailable` 是正常结果（F03-S9、S10）。`ProjectionChange::Compress` 与 `Rebuild` 由调用方给出投影项与对应关系；`Replace`、`Edit` 的对应关系不可用；`Reset` 的投影为空且对应关系为空映射。
- `FactKind::ProjectionChanged` 表示投影变化事实，与操作类型 `ProjectionChange` 分开命名。
- `RevertResult`：`Reverted` 或 `Conflict`，冲突时不部分生效（F08-S2）。

### 公开类型

- 由契约骨架定义；调用方读取返回结构。
- 存储提供方构造 `SessionMeta`、`DurableRead`、`ProjectionData`、`AppendReceipt`、`RepairOutcome`。
- 配置经 `SessionStorage::read_config` 读取、`write_config` 写入、`create` 的配置参数给出；`SessionMeta` 不含配置。
- 内部转发 trait（`HandleOps`、`RuntimeOps`、`ReaderOps`、`StoreOps`、`CloseWait`、`ResponseDraftOps`、`WorkOps`）为 crate 内可见，不进入公开类型。
- 需要持久化后重建的类型：`SessionId`、`SessionConfig`、`BranchSource`、`PendingInput`、`FactRecord`、`ProjectionData`。

### 调用方义务

- 提交方提供请求标识时保证其作用域内唯一；违反时看到 `RequestConflict`。
- 运行组件在关闭前对每项在途工作调用 `WorkHandle::finish`；未调用时 `wait` 返回 `TimedOut`。
- 关闭方在 `wait` 时给出期限；超时返回 `TimedOut`，关闭不回滚。
- 存储提供方按约定报告接受与刷写结果；违反时完成点报告失败。
- 存储提供方遵守端口注释的调用约定：同步调用、可并发进入、对同一会话自行串行化、不回调会话对象、可阻塞；读失败返回 `StorageError::ReadFailed`。
- 共享句柄与入口（`SessionHandle`、`SessionStore`、`RuntimeInstance`、`SessionReader`）可跨线程并发调用，同一会话的操作按到达顺序串行处理，方法可阻塞到存储返回，不提供回调。
- 调用方在 `CloseHandle::wait` 超时后可以再次对同一 `CloseHandle` 调用 `wait`，直到得到终态。
- `create`、`select`、`restore`、`load_runtime`、`branch`、`revert`、`SessionReader::repair`、`flush` 与关闭的 `wait` 都同步阻塞到存储返回，不设期限、不提供取消；超时只能由调用方在其线程之外自行处置，会话不承诺在调用返回前产生任何部分结果，也不承诺中止在途存储调用。

### 契约质量自检

按 [`design-contract.md`](../../rubrics/design-contract.md) 逐项自检：

- R8 最小：逐项核对公开类型与变体，均对应需求或约束；`SessionStorage` 每个方法有用例使用。`Stage`、`PointState`、`RestoreFailure`、`ReadIssue` 每个变体都有产生路径（F05、F02、F04）。
- R9 领域对象：`SessionId` 与 `SessionHandle`、`RuntimeInstance` 分开命名；对象身份与生命周期写明；契约、类型与流程一致。
- R15 一词一义：`interrupt` 与 `close` 分开；`WriteError::OwnershipConflict` 与 `RequestConflict` 分开；`HandleClosed` 与 `HandleInvalidated` 分开；`Rejected` 带 `RejectReason`。
- R16 名称说调用方的事：对外名称使用会话、输入、事实、投影、分支、回退、恢复、关闭、完成点；未使用来源产品术语。
- R17 选了就知道后果：`AcceptanceRule`、`InterruptRule`、`ProjectionChange`、`RepairMode`、`RestoreScope` 的后果写在上文、契约注释与需求中，并由用例覆盖；`RestoreScope::HistoryOnly` 的配置来源、持久化属性与配置缺失时的报告写在契约注释与 DQ11。
- R18 完成点与期限：`submit` 返回完成点，`flush` 推进；`close` 两段并有 `wait(timeout)`；超时返回 `TimedOut` 且不回滚；`restore` 等阻塞存储操作写明同步等待、不设期限、不可取消与不承诺部分结果。
- R19 接口按职责划分（SOLID）：存储端口按职责拆为五个原子能力 trait，各只有一个变化原因（元数据与配置、事实记录、投影、修复、写者所有权），`SessionStorage` 只经 supertrait 汇总且不新增方法，符合 Rust 标准库组合 trait 惯例；会话内部各路径在注入时拆出原子能力 trait 对象并按职责持有：读取路径不持有写入与所有权，运行组件与响应草稿不持有修复，句柄与关闭路径不持有修复，入口对象持有全部五个用于组装（`minimal.rs` 的 `Reader`、`Runtime`、`Handle`、`CloseOps`、`Store` 字段类型）；转发 trait 为 crate 内可见，各有单一实现者。
- R20 回调与并发：无回调；同步边界；`SessionStorage` 注释写明线程、顺序、重入、阻塞与同步约定；并发访问由存储端口的所有权与版本检查报告冲突；等待由调用方给出期限。
- R21 身份稳定，内部不外露：`SessionId` 与 `WriterToken` 分开；`WriterToken` 只出现在存储端口，不进入应用调用方返回值。
- R22 前后一致：契约骨架、用例、本文字段名称一致；同类操作返回对应结果结构。
- R23 示例说得通：`tests/caller_roles.rs` 四段按字面编译运行。

## 总体图与设计总图

两张图由专职作图子代理绘制，嵌入在正文中，源文件在同目录；图源、导出图与正文已逐项核对，以正文为准。

### 系统总体图

![系统总体图](design-system.excalidraw.svg)

画出四类调用方角色（应用调用方、并发访问方、运行组件、观察与记录方）、Session 能力七个对外对象（`SessionStore`、`SessionHandle`、`CloseHandle`、`RuntimeInstance`、`WorkHandle`、`ResponseDraft`、`SessionReader`）、存储提供方端口 `SessionStorage`（五个原子能力 trait 经 supertrait 组合，组合根注入具体实现）与边界：Session 能力不依赖 Loop、Runtime、CLI、HTTP 或具体 Provider，不读取 stdin、不打印 stdout，全部调用同步阻塞、无回调、不提供异步边界；`SessionHandle` 与 `RuntimeInstance` 绑定同一 `SessionId`。源文件 `design-system.excalidraw.md`。

### 设计总图

![设计总图](design-overview.excalidraw.svg)

画出核心对象（`SessionStore`、`SessionHandle`、`CloseHandle`、`SessionId`、`RestoreReport`、`FactRecord`、`ProjectionView`/`ModelProjection`、`DedupScope`、`BranchSource`、`RuntimeInstance`、`SessionReader`、`WriteCompletion`）、对象间关系、状态与不变量，以及创建、提交、忙碌与中断、持久化、投影、分支、回退、恢复、关闭、观察与修复十条关键流程及取值。源文件 `design-overview.excalidraw.md`。

## 契约验证

代码在 `contract-verification/AGENT-002-session/`：

- 契约骨架 `src/contract.rs`、端口桩 `src/stubs.rs`、最简实现 `src/minimal.rs`、使用方代码 `tests/caller_roles.rs`。
- 场景用例 79 个（`tests/use_cases.rs`），每条对应一个判定场景编号。
- 探针用例 14 个（`tests/probes.rs`），覆盖超时、重复关闭、失效句柄、空标识、无请求标识、关闭后中断与配置修改、放弃响应、未刷写事实、内存会话事实、共享句柄并发使用、中断不取消在途工作、观察方存储读失败、只恢复历史的句柄按内存配置运行且不持久化。
- 运行：`cargo test -p agent002-session-contract --locked`，结果 4 + 14 + 79 通过；`cargo fmt --all -- --check` 与 `cargo clippy -p agent002-session-contract --all-targets --locked -- -D warnings` 通过。
- 变异检查 `mutation-check.sh` 含 14 项，全部为有效变异且被用例发现（用例失败），结果通过；契约评审第一轮修改后重新运行，14 项仍全部被用例发现。

### 契约评审

独立审查者按 [`design-contract.md`](../../rubrics/design-contract.md) 评审，记录见 [`contract-review.md`](contract-review.md)。第一轮阻断项 11 项（B1—B11）、建议项 8 项；作者修改后第二轮复核为阻断项 4 项（B3、B4、B5 部分解决，新增 B12 读取路径存储失败无类别）、建议项 7 项。作者已补共享对象并发约定、`flush` 与 `interrupt` 语义说明、`StorageError::ReadFailed` 与观察方读取统一返回 `Result`，并新增 3 个探针用例；第三轮复核阻断项 0 项、建议项 5 项。随后按更新后的 R19（SOLID 阻断）把 `SessionStorage` 拆为五个原子能力 trait 加不新增方法的组合 trait，第四轮复核阻断项 0 项、建议项 5 项，契约评审通过；未处理建议记入修订记录，留待实现阶段。逐轮回应见 [`design-revisions.md`](design-revisions.md)。

## 需求覆盖与追踪

| 需求 | 决策 | 契约元素 | 用例 |
| --- | --- | --- | --- |
| F01 | DQ2、DQ3、DQ14 | `SessionId`、`SessionStore`、`HandleStatus`、`SessionError::NotFound` | F01-S1—S4 |
| F02 | DQ4、DQ5 | `SubmitResult`、`WriteCompletion`、`PointState`、`AcceptanceRule`、`InterruptRule` | F02-S1—S11 |
| F03 | DQ6 | `ProjectionChange`、`Provenance`、`ViewScope`、`ResponseDraft` | F03-S1—S11 |
| F04 | DQ7、DQ13、DQ15 | `WriteError`、`ReadIssue`、`RepairMode`、`RepairResult` | F04-S1—S11 |
| F05 | DQ11 | `RestoreRequest`、`RestoreReport`、`ScopeOutcome`、`ResumeReport`、`SideEffectNote` | F05-S1—S16 |
| F06 | DQ7、DQ8 | `RequestKey`、`DedupScope`、`replayed`、`RequestConflict` | F06-S1—S10 |
| F07 | DQ9 | `BranchResult`、`BranchSource`、`InheritanceReport` | F07-S1—S6 |
| F08 | DQ10 | `RevertResult`、`current_pointer` | F08-S1—S3 |
| F09 | DQ12 | `CloseHandle`、`CloseResult`、`WorkHandle`、`HandleStatus::Closed` | F09-S1—S7 |
| C01、C02 | DQ1、DQ2、DQ14 | 无外部运行时依赖，无 stdin/stdout/退出调用 | 契约骨架检查 |
| C03 | 范围 | 不含算法、调度与存储实现 | — |
| C04 | 评价口径 | 本设计不写量化承诺 | — |

## 约束遵守

- C01：契约骨架只依赖标准库；存储实现经 `SessionStorage` 端口注入，组合根用 `SessionStore::new_with_storage` 选择；不依赖 Loop、Runtime、CLI、HTTP 或 Provider。
- C02：核心不读取 stdin、不打印 stdout、不弹出终端审批、不调用 `process::exit()`；类型只作为内部契约。
- 不产生费用、不访问真实模型：全部用例使用 `StubStorage`。

## 外部依赖

无外部 crate；只使用标准库（`std::sync`、`std::collections`、`std::time`）。目标能力 Crate 的直接内部依赖按 `crates/README.md` 白名单确定，本设计不新增依赖。

## 未解决限制

- 最简实现用单把锁串行化，不验证真实并发调度与跨进程存储。
- 去重表在进程内以全局表模拟跨入口可见；真实实现需要由存储或运行环境保证。
- 分支的投影与待处理输入在最小实现中取“重置”，来源规则不统一，具体继承取值待实现阶段确认。
- 契约评审第四轮阻断项 0 项，建议项 5 项未处理（见修订记录）。
- 设计独立审查第一轮阻断 6 项、建议 11 项已按作者回应修改，待复审。
- 设计独立审查建议中未在本轮处理的事项：设计总图与系统总体图中的少量名称与正文不一致（`RestoreScope` 参数、`CloseHandle::wait` 返回形状、`resume_work` 归属）；完成类词与不可用类别的三套命名；`WriteId` 与 `Position` 同为 `u64` 别名；`RepairResult` 与 `RepairOutcome` 同形；`FactKind::ProjectionChanged` 无产生路径（契约中保留变体但当前没有写入路径）；`SessionStore::reader` 对未创建标识的行为与 `SessionHandle::completion` 对未知写入编号返回 `Unavailable` 未写入契约注释。
- 最简实现说明：会话用单把锁串行化；`StubStorage` 在首次写入时占用写者所有权、`takeover` 转移、`release_writer` 释放；首次加载运行实例复用当前写者令牌，第二次加载才替换；去重表为进程内全局表；分支配置继承、投影与待处理输入重置。

## 后续待办

- 重新冻结设计并送独立审查复审，阻断项清零后提交用户确认设计。

## 可被推翻的断言与验证场景

- “同步 API 足够”：若出现必须异步驱动且无法在调用线程等待的已确认需求，DQ1 被推翻。
- “完成点三分足够”：若需求要求自动刷写或更多完成点，DQ4 被推翻。
- “投影变化不删除事实”：由 F03-S1—S5 用例与变异检查验证。
- “所有权与版本冲突可区分”：由 F04-S10、F06-S1、S2、F08-S2 用例与变异检查验证。
- “关闭有明确完成点”：由 F09-S1—S7 与 `probe_close_wait_times_out_while_work_unfinished` 验证。
