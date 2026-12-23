# 方案设计修订记录

本文件记录设计过程中的回改、独立审查阻断项的作者回应与文档结构调整；当前有效的设计正文见 [`design.md`](design.md)。

## 初稿整理

- 设计初稿写出使用方代码、DR1—DR14、DQ1—DQ11 与契约骨架后，按 `research-workflow check` 的格式要求补齐：决策记录每项的候选逐条列出、候选比较、拒绝理由与推翻条件；领域模型对象表补全存在理由、必要性、身份与生命周期、关系与命名依据；契约走查拆成对外操作、返回值与错误、公开类型、调用方义务四节；需求覆盖补入 C01—C03；来源对照按来源拆成独立句子，避免一条句子同时引用多个来源的证据。
- 依据设计步骤 7，契约评审通过前不画总体图，保留“总体图”小节占位。

## 契约验证暴露并回改的问题

| 用例 | 暴露的问题 | 回改 |
| --- | --- | --- |
| F01-S2 | 重试时首次尝试已消费本次 Step 的输入，第二次尝试构造出的请求与原请求不同 | 最简实现每次尝试都从同一输入集构造请求；正文 I2 与 F06-S1 的断言一致 |
| F05-S5 | 无工具调用时先返回完成，预算检查未执行 | 预算检查先于完成判定，`Limited(Budget)` 与 `Completed` 可区分 |
| F02-S4、F02-S5、F07-S4 | 取消时的输入处置规则写死为保留，`RunRequest` 无法配置 | `RunRequest::on_cancel` 传入处置规则；`InputInbox::push` 补入契约，`Run::submit_input` 经它写入 |
| F07-S5 | 工具忽略取消仍返回完成时清理仍报 `Cleaned` | 取消路径检查已启动调用，未响应取消的调用使清理报告为 `NotReported` |
| 契约走查 | `ToolDeclaration`、`ModelResponse`、`CancelReceipt`、`Events` 在契约骨架中出现但正文未列 | 正文契约补入这些类型并说明各自来源需求 |

## 契约评审第一轮回应

第一轮评审（记录见 [`contract-review-round1.md`](contract-review-round1.md)）结论不通过，阻断项 10 个、建议项 7 个。逐项处理如下：

| 编号 | 处理 |
| --- | --- |
| B1 | 删除无产生路径的公开变体：`CallOutcome::outcome()` 字符串表示、`ToolDeclaration::unavailable`、`Role::System`、`AbandonCause::StreamIncomplete`；缺失执行入口改由 `ToolGateway::check` 返回 `RejectReason::Unavailable` |
| B2 | `ToolGateway` 增加 `check(&self, call) -> Result<(), RejectReason>`，Loop 在 `execute` 前校验参数与可用性；最简实现不再检查参数字符串；`ToolDeclaration` 字段私有化并注明 `exclusive_key` 表示与批次内所有其他调用互斥；设计使用方代码改为单参数构造器 |
| B3 | 新增 `InputInboxFactory::open` 每运行打开独立队列；`LoopConfig` 持工厂而非共享 inbox；`dispose` 使用 `RunRequest::on_cancel` 作为取消处置规则的唯一来源 |
| B4 | `Events` 去掉 `Clone`，`Run::events` 返回 `Option<Events>`，第二次返回 `None`；设计说明单观察者与转发的后果 |
| B5 | 设计正文的契约片段与骨架对齐：`Events` 为结构体、`source() -> &EventSource`、`ToolGateway::check`、`TranscriptRead`/`TranscriptWrite`、`InputInboxFactory`、`Cleanup::TimedOut`、`LoopConfig` 新字段、`RunRequest::on_cancel` |
| B6 | 使用方代码六段按骨架修正（`CallOutcome` 变体匹配、`TurnEnd::Cancelled(CancelReport{..})`、`read_only` 单参数、`events()` 返回 `Option`、`next_timeout`、`Cleanup::TimedOut` 分支、`AbandonCause` 比较）；自检 R23 改为如实说明覆盖范围 |
| B7 | 拆分 `Cleanup::TimedOut`（等待超时、运行未结束、可再次等待）与 `NotReported`（运行已结束而清理未收敛）；`wait_cleanup` 超时返回 `TimedOut`，用例与探针同步调整 |
| B8 | 拆分 `TranscriptRead`（`derive`）与 `TranscriptWrite`（`begin_attempt`）；DQ11 补入对照 Rust 标准库 `Read`/`Write` 分 trait 的记录 |
| B9 | 端口注释与自检 R20 写明线程、阻塞、并发安全与无期限约定；`RetryPolicy::decide` 注明 `attempt` 是 1 起的刚失败尝试序号 |
| B10 | `wait` 注明不设期限、取消不强制 `stream` 返回、不承诺取消时延；未解决限制补入同步端口与异步适配说明 |
| S1 | `RunInput`、`InputTiming`、`Boundary` 的用途在契约注释与契约走查中分别说明 |
| S2 | `RetryPolicy::decide` 与 `FixedRetry` 注明 `attempt` 含义及 `max` 是尝试总数上限 |
| S3 | `InputInbox` 名称语义在自检 R16 中按调用方提交与领取的输入单位确认 |
| S4 | 删除 `Role::System`；设计说明系统提示由 Context 组装并进入派生历史 |
| S5 | `ToolDeclaration` 字段私有，`exclusive_key` 语义写入契约注释 |
| S6 | 删除 `CallOutcome::outcome()` |
| S7 | 契约走查补入 `wait_cleanup` 再次调用语义与 `wait`/`RunFinished` 等价性；变异脚本锚点随骨架调整 |

## 契约评审第二轮回应

第二轮评审（记录见 [`contract-review-round2.md`](contract-review-round2.md)）结论不通过，阻断项 3 个、建议项 8 个。

| 编号 | 处理 |
| --- | --- |
| B11 | 设计对外能力声明 `Run::events` 改为 `-> Option<Events>`，与骨架、使用方代码和走查一致 |
| B12 | 模型提供方示例改为 `ModelResult::Finished(ModelResponse { length_limited, tokens })`，并注明两个字段的来源 |
| B13 | 新增 DQ12 决定已提交失败尝试进入后续请求：`TranscriptItem::FailedAttempt` 经 `derive` 在下一次请求中作为 `Role::Assistant` 内容出现；自检 R8 与不变量 I3 同步，并说明不提交时由适配器决定 |
| S1 | `RunRequest` 注释补 `on_cancel`；自检 `Cleanup` 改为三个变体；探针说明改为超时返回 `TimedOut` |
| S2 | 使用方代码说明改为“按角色改写进入 `tests/caller_roles.rs`，判定断言留在 `tests/use_cases.rs`” |
| S3 | 使用方代码注明每块是独立场景、`out` 指该场景的结果，示意辅助不在契约中 |
| S4 | 公开类型节补列骨架中的端口辅助类型 |
| S5 | `lib.rs` 的 `minimal` 改为 `pub(crate)`，`CancelState` 改为 `pub(crate)` |
| S6 | 去掉 `LoopEvent`、`StepOutcome`、`TurnOutcome`、`RunOutcome` 的逐项访问方法，调用方统一读公开字段；测试与设计示例同步 |
| S7 | `TranscriptWrite` 注释补“多个运行可能并发调用同一实现”；`ResponseSink` 注释写明不并发、不重入 |
| S8 | `CancelReport.cleanup` 注释与契约走查写明取消路径只取 `Cleaned`/`NotReported`，`TimedOut` 只出现在 `wait_cleanup` 返回值 |

修改后复验：46 个测试通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过（仅剩总体图待绘制）。

## 契约评审第三轮回应

第三轮评审（记录见 [`contract-review-round3.md`](contract-review-round3.md)）结论不通过，阻断项 5 个、建议项 8 个；第二轮 B11—B13 均确认消除。

| 编号 | 处理 |
| --- | --- |
| B14 | 从 `ToolGateway` 删除无调用方的 `declarations`；工具声明由工具执行方自行持有，Loop 只调用 `check` 与 `execute`；桩的 `ProbeTools::declarations` 改为固有方法 |
| B15 | `DraftSink` 公开为 `pub trait DraftSink: Send`，`AttemptDraft::new(Box<dyn DraftSink>)` 公开构造入口，crate 外实现者可实现 `TranscriptWrite`；桩改用构造器 |
| B16 | 新增 DQ13：用户输入随读取它的尝试提交，提交项以 `TranscriptItem::User` 开头；最简实现在文本、工具、取消与失败提交中写入输入；F01-S1 断言下一 Step 请求仍包含初始提示 |
| B17 | 删除无需求对应的 `ModelErrorKind` 与 `ModelError.kind`，只保留 `retryable` 与 `message`；自检 R8 同步 |
| B18 | 驱动方示例改用 `model.requests()[..]` 读取快照；观察者示例改为 `match &ev.kind`，`cause` 为引用可与 `&AbandonCause::WriteFailed` 比较 |
| S1 | 公开类型清单补 `RequestItem`、`Role`、`DraftSink` 等 |
| S2 | 工具执行方示例补 `check`；历史与输入提供方示例标明是端口签名提纲 |
| S3 | `RetryPolicy` 注释写明可跨运行共享、并发调用；`Events` 注明单读取者约定 |
| S4 | 去掉 `RunEnd::from_turn`，聚合逻辑移入最简实现；其余构造器与查询方法注明为公开辅助 |
| S5 | 新增探针断言已提交失败尝试在下一次请求中映射为助手内容 |
| S6 | 观察者示例同步为引用匹配 |
| S7 | 注明 `derive` 失败以 `LoopFailure::Internal` 结束 Run，并新增探针 |
| S8 | 自检 R8、R19、R20、R23 同步更新 |

修改后复验：48 个测试（1 + 7 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过（仅剩总体图待绘制）。

## 契约评审第四轮回应

第四轮评审（记录见 [`contract-review-round4.md`](contract-review-round4.md)）结论不通过，阻断项 1 个、建议项 6 个；第三轮 B14—B18 均确认消除。

| 编号 | 处理 |
| --- | --- |
| B19 | 正常结束（含空文本且无工具调用）一律提交：空文本响应写入本 Step 的输入项，不产生废弃事件；只有取消路径在无可提交文本时废弃并报 `Cancelled`。DQ13、状态与终态、探针说明同步，并新增空文本提交探针 |
| S1 | 对外操作表补 `ToolGateway::check`；端口代码块补 `DraftSink` 与 `AttemptDraft::new`；`ToolFailure` 改回骨架中的 `ToolError` |
| S2 | 桩的响应构造改用 `ModelResponse::limited()` 与 `with_tokens()`，构造辅助有调用方 |
| S3 | `DraftSink` 注释写明工作线程同步调用、可阻塞与并发约定 |
| S4 | 契约走查写明正常结束时未读输入不报告、仍留在提供方队列 |
| S5 | 驱动方示例的 F04/F05 块补上独立运行的 `let out = ...` |
| S6 | R23 自检写明 `caller_roles.rs` 的函数名与探针覆盖范围 |

修改后复验：49 个测试（1 + 8 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过（仅剩总体图待绘制）。

## 契约评审第五轮回应

第五轮评审（记录见 [`contract-review-round5.md`](contract-review-round5.md)）结论不通过，阻断项 1 个、建议项 6 个；前四轮 B1—B19 均确认消除。

| 编号 | 处理 |
| --- | --- |
| B20 | 状态与终态写明最大 Turn 数的检查时机与呈现：有下一轮输入且已完成 Turn 数达上限时新增零 Step Turn 以 `Limited(MaxTurns)` 结束，无后续输入则不新建 Turn；驱动方示例拆成 F04-S3 与 F05-S4 两个独立场景，不再把工具调用与 `MaxTurns` 合并 |
| S1 | R17 改为“运行结束后 `submit_input` 返回 `Closed`，取消被接受后至运行结束前提交的输入不保证被读取” |
| S2 | 返回值与错误写明取消后至运行结束前提交的输入返回 `Accepted` 但不保证被读取，`pending_inputs` 只统计 `dispose` 时刻的未读输入 |
| S3 | 新增阻塞式 `Events::next` 探针 |
| S4 | 合并 `ToolFailure` 为 `ToolError`，`LoopFailure::Tool` 使用同一类型 |
| S5 | 对外操作表补 `InputInbox::push` 与 `AttemptDraft::commit`/`abandon` |
| S6 | 概念表补 `Events` 观察句柄一行 |

修改后复验：50 个测试（1 + 9 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过（仅剩总体图待绘制）。

## 契约评审第六轮回应

第六轮评审（记录见 [`contract-review-round6.md`](contract-review-round6.md)）结论不通过，阻断项 2 个、建议项 4 个；前五轮 B1—B20 均确认消除。

| 编号 | 处理 |
| --- | --- |
| B21 | `LoopFailure::Tool` 的载荷改为骨架中的 `ToolError` |
| B22 | F07-S1 块补独立运行的 `start`、取消与 `out`；每个 `// F…` 块均自带运行 |
| S1 | F02-S2/S3 与 F05-S4 块注明模型脚本挂起、输入在首个响应前提交，F02 块注明脚本形态 |
| S2 | R23 自检补“每个 `// F…` 块自带独立运行，不跨块复用 `out`” |
| S3 | 概念表补 `Cleanup`、`CancelReport`、`InputReceipt` 一行 |
| S4 | 公开类型说明区分 `ModelResponse::ok` 与供模型提供方实现使用的 `limited`、`with_tokens` |

修改后复验：50 个测试通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过（仅剩总体图待绘制）。

## 契约评审第七轮回应

第七轮评审（记录见 [`contract-review-round7.md`](contract-review-round7.md)）结论通过，阻断项 0、建议项 5，前六轮 B1—B22 均确认消除。建议项处理如下：

| 编号 | 处理 |
| --- | --- |
| S1 | 最简实现按 `CallId` 与调用逐一配对校验结算，缺项、重复或错配都转工具失败；新增重复结算探针 |
| S2 | `Cleanup::TimedOut` 的说明统一为“运行尚未结束或清理尚未收敛，可再次调用” |
| S3 | F02-S2/S3 块注明提交发生在首个请求发出之后、首个响应返回之前，并写明脚本形态 |
| S4 | 最大 Turn 数说明限定为至少 1，`max_turns(0)` 不触发该限制 |
| S5 | F01-S1 示例参数改为 `{}`，与 `check` 示例一致 |

修改后复验：51 个测试（1 + 10 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过（仅剩总体图待绘制）。

## 设计审查第一轮回应

独立设计审查（记录见 [`design-review.md`](design-review.md)）结论不通过，阻断项 3 个、建议项 9 个。

| 编号 | 处理 |
| --- | --- |
| B1 | 设计问题表补 DQ12、DQ13 两行（服务的需求、合格判据、硬约束、可自由选择）；需求追踪表 F02、F03 加入对应 DQ |
| B2 | 对外能力补 `Cancellation::cancel` 与 `is_cancelled` 声明与说明；公开辅助列 `is_cancelled`；两张图补 `is_cancelled() -> bool` |
| B3 | 最大 Turn 数规则改为如实描述：`max_turns(n)`（含 0）在有输入时检查，`max_turns(0)` 首个 Turn 即零 Step `Limited(MaxTurns)`；`resume()` 无输入仍为 `Completed(NoWork)`；新增 `max_turns(0)` 探针 |
| S1 | 来源对照的证据编号按 `evidence.md` 修正（DQ2 E39、DQ4 E16/E21、DQ5 E46 措辞、DQ10 E9 与 pi-agent 笔记、DQ11—DQ13 opencode 笔记未入索引的说明） |
| S2 | 验证记录按实际用例名修正覆盖清单（F01-S4 不单列、F05-S7 与 F07-S3 分支说明、F05-S8、F06 只有 S1—S3、f01_s2 覆盖 F06-S1） |
| S3 | 可推翻断言表去掉不存在的“探针写入失败”，写入失败由 F03-S3 覆盖 |
| S4 | R15 自检限定“提交”在事件与尝试边界上的含义，与 `submit_input` 的“提交”区分 |
| S5 | 零 Step Turn 的表述区分为未领取到输入（`Completed(NoWork)`）与达到最大 Turn 数（`Limited(MaxTurns)`） |
| S6 | 状态与终态写明“没有后续输入时不会出现 `Limited(MaxTurns)`”是对 F05-S4 的限定 |
| S7 | F02-S2/S3 草图注明脚本耗尽后按无工具调用完成下一轮 |
| S8 | 决策记录开头说明候选比较以需求编号与本质推导为主要依据，来源事实引用证据编号，未入索引的来源笔记在句中标明 |
| S9 | R19 自检写明标准库对照的适用范围 |

修改后复验：52 个测试（1 + 11 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过后重新冻结设计为 revision 35。

## 设计审查第二轮回应

独立设计审查（记录见 [`design-review-round2.md`](design-review-round2.md)）结论不通过，阻断项 1 个、建议项 5 个；第一轮 B1—B3 除恢复请求路径外均确认消除。

| 编号 | 处理 |
| --- | --- |
| B1 | 最大 Turn 数规则的检查前提改为“初始提示或 next-turn 输入”；`resume()` 不构成输入，无后续输入时不新建 Turn、不检查该限制，以 `Completed(NoWork)` 结束；新增 `resume().max_turns(0)` 探针 |
| S1 | DQ13 的 opencode 引用改为来源笔记（未入证据索引） |
| S2 | 未解决限制补登记三条假设 |
| S3 | F01 追踪行改为“场景 F01-S1—S3、S5（F01-S4 不单列）” |
| S4 | 状态与终态写明达到最大 Turn 数时已领取的输入不进入请求、不写入历史、不在 `RunOutcome` 报告 |
| S5 | DQ1 的 E8 与 DQ2 的 E17 引用改为与条目内容一致的表述 |

修改后复验：53 个测试（1 + 12 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过后重新冻结设计。

## 设计审查第三轮回应

独立设计审查（记录见 [`design-review-round3.md`](design-review-round3.md)）结论通过，阻断项 0、建议项 2。

| 编号 | 处理 |
| --- | --- |
| S1 | 验证记录补“（两个探针）”，README 探针数改为 12 |
| S2 | 最大 Turn 数规则措辞改为“没有输入时不检查该限制，也不因上限新建 Turn；`resume()` 且无后续输入时仍只有一个以 `Completed(NoWork)` 结束的 Turn” |

修改后复验：53 个测试（1 + 12 + 40）通过，clippy `-D warnings` 通过，9 项变异全部被发现，`research-workflow check` 通过后重新冻结设计。
