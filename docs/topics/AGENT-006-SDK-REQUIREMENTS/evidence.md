# 取证索引

> 来源笔记位于 `docs/research/implementations/`，本文件只登记索引与覆盖情况，不评价方案。来源事实、本质推导、假设与项目约束在综合阶段分别标注。

## 来源与覆盖

| 来源 | 固定版本或读取日期 | 覆盖方式 | 实际阅读范围 | 未读与排除范围 |
| --- | --- | --- | --- | --- |
| Claude Code（`claude-code`） | 官方动态文档，读取日期 2026-12-11；无固定 commit | 官方目录筛查，按研究问题定向选读 | 英文 Agent SDK 目录条目；overview、quickstart、migration-guide、configuration、sessions、streaming-vs-single-mode、user-input、streaming-output、troubleshooting、examples、permissions、hooks、cost-tracking 等页面全文；TypeScript/Python 参考按标题索引与直接相关章节阅读 | 私有实现未读；TypeScript/Python 参考未逐行读完全部类型；非英文页面未核对翻译同步；未运行验证 |
| Codex（`codex`） | commit `bbf8782c142d4b2718eb78bdb55d5ec3ba751d05` | 固定版本路径核对，定向阅读源码与测试 | TypeScript `sdk/typescript` 的 README、`codex.ts`、`thread.ts`；Rust 直接外观（`codex-rs/core`、`core-api`）、`app-server-client`、`app-server-protocol` 局部、`thread-manager-sample`、Core 直接测试 | TypeScript `index.ts`、`exec.ts`、`events.ts`、`items.ts`、各 options 等 Blob 缺口；Python SDK 正文 Blob 不可用，只登记包结构；完整协议转换与导出未读；未运行验证 |
| DeepSeek Harness（`deepseek-harness`） | commit `841f76d3c51966375ebed9b25512ebce4ac02079` | 固定版本路径核对，定向选读 | `packages/sdk/` 的 SDK、client、protocol 文档与直接源码；`packages/bundle/sdk-minimal` 组合与测试；`packages/core/agent/` 公开 Agent/Registry/输入/事件契约；`python/sdk/` 公共类型、错误与文档；`docs/user` SDK 指南；`BENCHMARK.md` | TypeScript client/protocol/server 全部实现、Python `api`/`client` 正文、部分测试、跨语言差异与运行评价；部分正文因 Raw 连接失败与 API 额度耗尽未取得 |
| OpenCode（`opencode`） | 主 commit `ba9db8e75524c7f8fa9306582dc3ca1805aec6fa`（固定树 `0c417810…`）；补充测试 commit `01c3c3ff…` 未取得 | 固定版本路径核对 | `packages/sdk`、`packages/client`、`packages/protocol`、`packages/server` 的 README、公共导出与直接相关源码、`src/internal/` 局部、`src/effect/` 局部、Server handlers 直接交界、Core 交界 | 根提交无 `docs/`；`sdk` 的 instances、Effect/Workerd 实现、多个其他实现正文未取得；补充测试 commit 测试树未物化；未运行验证 |
| Pi Agent（`pi-agent`） | commit `35690c6ded0c2f8bd5d53055694c794efd028dc0` | 固定版本路径核对加定向选读 | `packages/agent` 的公开类型、Agent、Loop 入口；`packages/coding-agent` 的 SDK 工厂、AgentSession、AgentSessionRuntime、组合服务、公开文档、示例及直接测试 | 高层 manifest、部分 Blob（如取消屏障、部分测试）、示例执行、完整审批、跨进程语义与运行验证未覆盖；未展开 `durable`、`evals` 等其他包 |
| Rust 标准库与 API Guidelines（`rust-std`，设计阶段补证，2026-12-20） | 标准库 commit `0ef1bc386059596dada8fb65b50425aab2ea637a`（`rustc 1.100.0` 随附 `rust-src`）；API Guidelines 与 Rust 1.86.0 发布说明为动态文档，读取日期 2026-12-20 | 固定版本路径核对加定向选读 | 标准库 `Read`、`Write`、`Seek`、`BufRead`、`Iterator` 及其细化 trait、`IntoIterator`、`Hash`、`Hasher`、`BuildHasher`、`Wake`、`fmt::Write` 的定义与相关转发实现，`Metadata` 与 Unix 扩展 trait 的声明；API Guidelines `naming`、`flexibility`、`future-proofing`、`predictability` 四页条目标题与 C-OBJECT、C-SEALED、C-WORD-ORDER 正文；Rust 1.86.0 发布说明的 trait upcasting 一节；2026-12-21 补充：`rustc 1.100.0` 本地编译检查 `async fn` 在 trait 中不能作 dyn 对象（E0038），`core::future`/`core::task` 目录与公开导出中无异步执行器 | 标准库其余 trait；API Guidelines 其余页面；第三方异步运行时与库抽象；未找到官方 trait 命名条文；除上述编译检查外未运行验证 |

## 事实条目与证据定位

以下条目只登记来源笔记中的定位入口，具体事实与证据类型以来源笔记为准：

- **Claude Code**：SDK 形态与边界、公共对象与消息模型、输入模式、审批回调与用户输入、权限与 hooks、流式输出与截断、会话恢复与 fork、任务与错误、版本迁移与兼容、集成分发、资源与关闭、评价线索——见 `docs/research/implementations/claude-code/agent-sdk.md` 的“对研究问题的回答”“实际阅读记录”。
- **Codex**：三种交界（Rust 直接外观、app-server 客户端、TypeScript 子进程 SDK）、Codex/Thread/Turn 公共模型、聚合结果与流式调用、准入与终态、协议类型转换、审批交互、背压、取消、关闭、版本兼容、分发与评价——见 `docs/research/implementations/codex/agent-sdk.md` 的“对研究问题的回答”“技术方案系统分析”“实际阅读记录”。
- **DeepSeek Harness**：进程内 Agent 外观、子进程 SDK 两层、共享 JSON-RPC 协议、Run 与 prompt 语义、事件与树通知、审批/问答/等待中的控制、失败分类、恢复与关闭、profile 与版本分发、组合信任边界、评价线索——见 `docs/research/implementations/deepseek-harness/agent-sdk.md` 的“对研究问题的回答”“端到端 SDK 调用与事件/资源流”“事实与句柄持有者”。
- **OpenCode**：远程客户端/进程内宿主/本地服务管理三种入口、公共导出与 DTO、输入准入与事件订阅、持久日志与 volatile 事件、取消与关闭、类型生成与规范解码、实验能力与版本兼容、Server/Core 交界——见 `docs/research/implementations/opencode/agent-sdk.md` 的“对研究问题的回答”“技术方案系统分析”“实际阅读记录”。
- **Pi Agent**：低层 Loop、有状态 Agent、产品 AgentSession 与 Session 替换层、逻辑阶段（handled/queued/started/agent_end/agent_settled/idle/dispose）、运行中输入 steer/followUp、观察与事实（message_end 与 SessionManager）、背压、取消与释放、替换句柄失效、历史恢复与活动 Run 恢复、扩展信任、测试替身——见 `docs/research/implementations/pi-agent/agent-sdk.md` 的“对研究问题的回答”“技术方案系统分析”“实际阅读记录”。
- **Rust 标准库与 API Guidelines**：一个 trait 一种能力、必须实现的方法数量、supertrait 细化、工厂与产物分开、只读事实用值类型返回、对象安全与封闭 trait、trait 对象向上转换、`async fn` trait 的 dyn 兼容性与标准库无执行器——见 `docs/research/implementations/rust-std/trait-design.md` 的“源码事实”“文档事实”。本来源在设计阶段补入，只服务提供方接口的设计问题，不对应 P01—P11，也不改变它们的结论。

## 未读与缺口汇总

- 五个来源均无运行验证结果，只有静态源码/文档事实。
- Codex、DeepSeek Harness、OpenCode、Pi Agent 存在部分固定版本 Blob 缺失或未取得；这些缺口只限制对应文件的结论范围。
- Claude Code 只读动态官方文档，未读私有实现；TypeScript/Python 参考为定向阅读，覆盖边界为文档事实。
- 本专题来源笔记的“关联 Topic”链接指向旧专题计划路径 `00-research-plan.md`，该文件在本专题中不存在；链接不影响事实定位，后续维护来源笔记时修正。
- `rust-std` 来源没有官方的 trait 命名条文，命名方面只有对已读 trait 名称的观察；SOLID 与标准库做法的对应关系是调研推断。
- 2026-12-21 用户在设计确认关卡提出观察者 trait 与异步流式处理的问题，补入 `rustc 1.100.0` 的 dyn 兼容性编译检查与标准库任务模块核对；取消的优雅停止与超时来源事实已在各来源笔记中，本次未新增。
