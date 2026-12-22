# 取证索引

> 来源笔记写入 `docs/research/`，本文件只登记索引与覆盖情况，不复制来源笔记，不评价方案。覆盖方式与结论边界见 [`../../workflow/evidence.md`](../../workflow/evidence.md)，验收标准见 [`../../rubrics/evidence.md`](../../rubrics/evidence.md)。

## 来源与覆盖

| 来源 | 固定版本或读取日期 | 覆盖方式 | 实际阅读范围 | 未读与排除范围 |
| --- | --- | --- | --- | --- |
| [claude-code](../../../research/implementations/claude-code/agent-session.md) | 官方动态文档，2026-12-06 读取；无固定 commit | 官方目录筛查，加直接相关正文定向选读 | 官方英文目录；Session、SDK 会话、外部存储、运行中消息、headless、CLI、交互模式、checkpoint、hooks、术语等采用页面的相关正文 | 私有实现与未公开协议；Loop、Context、Tools、Runtime 的完整研究；产品层 UI 与部署 |
| [codex](../../../research/implementations/codex/agent-session.md) | `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 固定版本路径核对 | `sdk/typescript` 会话包装；Core 的 `ThreadManager`、`Session`、启动与恢复组合、`history` 投影、`rollout`、`thread-store` 本地创建/分支/回退；直接相关测试 | 物理持久化细节、跨进程锁的未读部分、完整 App Server 协议、模型适配器与终端界面 |
| [deepseek-harness](../../../research/implementations/deepseek-harness/agent-session.md) | `841f76d3c51966375ebed9b25512ebce4ac02079` | 固定版本路径核对 | `core/session`、`core/agent`、`agent-loop` 恢复交界；`session-persistence`、JSONL 后端、检查点策略；相关测试与官方文档 | 执行框架、工具实现、模型提供方与产品界面；未读路径在笔记“失败、差异与限制”中保留 |
| [opencode](../../../research/implementations/opencode/agent-session.md) | 主版本 `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`；补充版本 `01c3c3ffb45d2f3a602dbdfa2caf60caab75fbdd` 只核对元数据 | 固定版本路径核对 | 主版本完整递归树核对；规范、Schema、Core、Protocol、Server、生产装配与直接相关测试；`store.ts`、`history.ts`、`projector.ts`、`sql.ts`、`inbox.ts`、`bus.ts` | 补充版本未用于行为证据；完整 Loop、Context 压缩、Tools、Provider、UI、权限与部署；跨进程运行与性能证据 |
| [pi-agent](../../../research/implementations/pi-agent/agent-session.md) | `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 固定版本路径核对 | `packages/agent`、`packages/coding-agent`、`packages/durable` 三个层次的 Session、恢复、分支、持久化与直接相关测试 | 完整 Agent Loop、coding-agent 产品、模型 Provider、权限、界面、导出分享；部分 Blob 与示例未读，见笔记限制 |

各来源 README 只用于定位和确认来源版本，不提供事实条目。

## 事实条目与证据定位

| 编号 | 事实 | 类型 | 来源与证据定位 |
| --- | --- | --- | --- |
| E1 | Claude Code 的 Session 有稳定 ID，continue、resume、fork 与 attach 现有实例是不同的生命周期操作；fork 更换 ID；同 ID 独立写者与 attach 现有实例是不同场景 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-session.md)“汇入专题的结论”1 |
| E2 | Claude Code 区分 transcript 原始事实与 Context Window 压缩投影，文件 checkpoint 与后台进程不属于同一份会话事实 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-session.md)“汇入专题的结论”2 |
| E3 | Claude Code 的持久化写入有异步、重试、幂等去重与最终丢批次的语义，恢复路径（本地 resume、attach、外部 store、cloud）事实范围不同 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-session.md)“汇入专题的结论”5、6 |
| E4 | Codex 区分逻辑 Thread、一次加载的 Core Session、Turn 与持久 rollout；持久事实与模型可见历史分开，恢复时显式重建 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”1、2 |
| E5 | Codex 的恢复写入前取得 writer ownership 并重验证 revision；分支区分立即复制、延迟复制与引用来源，并保存精确位置与 lineage | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”5、6 |
| E6 | Codex 把内存记录、append、persist、flush、shutdown 建成不同承诺，普通写失败不得隐藏为成功持久化 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”4 |
| E7 | DeepSeek Harness 用仅追加事实日志与派生模型历史分离；replacement 不删除事实；创建拆成准备、注册与对外宣告 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-session.md)“汇入专题的结论”1、3 |
| E8 | DeepSeek Harness 区分内存追加、后端接受、flush 持久性与 close/drain；后台写失败保留顺序并显式重试 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-session.md)“汇入专题的结论”4 |
| E9 | DeepSeek Harness 以单写者、连续序号和读前缀保证；跨进程用内核锁，锁随进程死亡释放但不给活锁设置超时；恢复先读有效连续前缀并以新事件追加修复；未知事件、格式版本、物理损坏、所有权冲突与句柄关闭使用可区分失败，可忽略扩展保留原事实 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-session.md)“汇入专题的结论”5、6、9 |
| E10 | OpenCode 的 Session ID 聚合持久事实，Message ID 全局唯一，aggregate seq 决定历史顺序；输入先进入 Inbox，Delivered 后成为可见消息，resume/wake 独立控制执行 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-session.md)“汇入专题的结论”1、2 |
| E11 | OpenCode 区分完整消息读取、pending 输入与模型请求范围；fork 更换身份、复制 settled 前缀、清零用量并隔离后续追加；parentID、revert、remove 各有语义 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-session.md)“汇入专题的结论”3、5 |
| E12 | OpenCode 的执行所有权与持久身份分离；进程内同 Session 串行、wake 合并；持久 claim 是恢复记录，不是跨进程分布式锁，也不提供 fencing token，跨进程安全仍依赖托管协议；恢复是有预算的至少一次过程，不承诺外部副作用 exactly-once | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-session.md)“汇入专题的结论”6、7 |
| E13 | Pi Agent 的 Session 分为内存 Agent 状态、单对话事实与 Durable 持久执行边界；原始事实、活动历史、模型投影与瞬态分开，并为投影保留来源关联 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-session.md)“汇入专题的结论”1、2 |
| E14 | Pi Agent 区分新建、追加、Run 内继续、选择旧会话、崩溃恢复、同文件分支、跨文件 fork 与关闭；单活动 Run、busy 输入策略、requestId 去重作用域、背压与单写者边界不能由“已持久化”推导出多写者 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-session.md)“汇入专题的结论”3、6 |
| E15 | Pi Agent 区分输入准入、Run 结束、组合层 settled、Task 完成、Submission 完成与 Session close；损坏处理区分可截断尾部、可跳过记录与已确认缺失，并公开是否修改原文件 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-session.md)“汇入专题的结论”4、9 |
| E16 | Claude Code 的生命周期分层：Turn 结果、进程退出、后台工作、SessionEnd、可恢复性与记录清理分别观察；运行中输入的生效时点、结果关联、interrupt 后未读输入和普通错误后的续接需要独立语义 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-session.md)“汇入专题的结论”3、4 |
| E17 | Claude Code 的非功能边界：同 ID 多写者可能丢历史，跨机可用性依赖记录和项目定位，保留期影响可恢复性，长会话和每 Session 一进程带来资源成本 | 来源事实 | [claude-code 笔记](../../../research/implementations/claude-code/agent-session.md)“汇入专题的结论”7 |
| E18 | Codex 的 warm resume 可复用同一活跃实例，cold resume 只保持逻辑身份并重建运行时对象，公共恢复语义不得承诺原任务或连接续存；恢复历史、恢复配置、恢复执行是不同能力，工具或模型外部副作用仍需独立处理未知结果 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”3、10 |
| E19 | Codex 的回退可写新不可变历史并 CAS 切换当前指针，把内容不变性与当前位置变更分开，同时暴露冲突 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”7 |
| E20 | Codex 将 Session 单任务、进程内 registry、存储写者所有权和外部恢复许可分层设计，不用单一锁替代全部并发约束 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”8 |
| E21 | Codex 的关闭路径先停止准入、取消任务、保存明确的待处理事实，再清理资源和关闭写句柄；最终持久化失败仍需可观察 | 来源事实 | [codex 笔记](../../../research/implementations/codex/agent-session.md)“汇入专题的结论”9 |
| E22 | DeepSeek Harness 的分支保存精确继承前缀和独立子身份；普通 fork、显式父子关系和存储共享前缀是不同概念 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-session.md)“汇入专题的结论”7 |
| E23 | DeepSeek Harness 在模型与顶层工具副作用前设置可失败关闭的检查点，但不把它夸大为外部副作用与日志的分布式事务 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-session.md)“汇入专题的结论”8 |
| E24 | DeepSeek Harness 把 Header、事件、surface 来源和继承切点作为一组校验不变量，而不是只验证消息内容是否能反序列化 | 来源事实 | [deepseek-harness 笔记](../../../research/implementations/deepseek-harness/agent-session.md)“汇入专题的结论”10 |
| E25 | OpenCode 的幂等必须写明作用域与第一次写入规则：创建和输入的重试策略不同，跨 Session 或跨类型冲突不能静默吞并 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-session.md)“汇入专题的结论”4 |
| E26 | OpenCode 的事件重放是可选部署能力，投影与序号持久化不等于 EventTable 持久化，案例和测试必须记录配置条件；案例没有性能、容量、跨进程故障或真实副作用运行证据 | 来源事实 | [opencode 笔记](../../../research/implementations/opencode/agent-session.md)“汇入专题的结论”8、9 |
| E27 | Pi Agent 区分首次写入、追加失败回滚、原子提交、顺序可见、deferred 丢失窗口和重开后的句柄失效 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-session.md)“汇入专题的结论”5 |
| E28 | Pi Agent 的分支需要说明非消息状态的继承规则，压缩、reset 和 context edit 不应被误写成删除原始事实；恢复设计需要区分最后提交发生在输入准入、prepare、request、partial response、tool result 或 Task checkpoint 的哪个阶段 | 来源事实 | [pi-agent 笔记](../../../research/implementations/pi-agent/agent-session.md)“汇入专题的结论”7、8 |

来源笔记中的推断与假设保留在原笔记的“推断与假设”“失败、差异与限制”两节，不在此重复。
