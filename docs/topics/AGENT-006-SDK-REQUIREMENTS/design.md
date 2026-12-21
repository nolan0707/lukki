# 方案设计

> 输入为冻结的需求基线（`requirements.md`，F01—F10、N01—N03、C01—C05）、`synthesis.md`、架构红线与来源事实。本设计只使用公开契约、类型与运行组件描述 SDK 对外边界，不规定目标 Crate 的内部分层。使用方代码与契约验证代码在 `contract-verification/AGENT-006-sdk/`；对外契约评审经过七轮独立审查，第七轮通过，记录见同目录 `contract-review.md`。本文件只保留正式设计与当前状态；设计反馈、契约修订、使用方代码改动与各轮独立审查的作者回应记录在 `design-revisions.md`，逐轮审查原文在 `design-review*.md`。

## 目标与非目标

目标：给出一份包络 F01—F10、N01—N03 的 SDK 对外契约。应用调用方、审批与回答方、观察与记录方、扩展提供方只用 `Client`、`Conversation`、`Subscription` 与公开类型就能完成各自判定场景；运行组件一侧只实现 `Engine` 与 `ConversationChannel`；形态相关的差异（进程内、子进程、远程）由同一组提供方接口和同一组公开类型承接。

非目标：

- 不规定运行组件的进程管理、传输协议、序列化格式、存储格式或重试算法。
- 不规定目标 Crate 的内部分层与模块划分，不创建空 Crate。
- 不承诺量化效果、阈值或遥测（C04，需求基线“未纳入需求的事项”）。
- 不实现具体语言绑定，不规定跨语言对象命名。
- 不对运行组件自身的健康、模型行为或沙箱策略作承诺（F01 前提）。

## 使用方代码

使用方代码有两个文件，均原样编译运行：

- `contract-verification/AGENT-006-sdk/tests/caller_roles.rs`：按四类角色分函数编写，每段注释标注判定场景编号，每段都有可观察结果断言；另有 `app_caller_keeps_conversation_across_internal_session_swap` 展示内部实例更换时调用方写法不变，`app_caller_covers_requirement_scenarios_round_nine` 覆盖需求基线第 9 版新增的 28 个判定场景。`app_caller_uses_sdk` 覆盖原有 69 个判定场景（F01—F10、N01—N03）；`observer_reads_events_and_history` 覆盖观察与记录方场景 F04-S1—S8、F02-S8、F05-S9（观察侧）、F08-S8、F10-S3、F10-S5、N01-S4；`observer_sees_close_and_failure_outcomes` 覆盖观察与记录方场景 F06-S4、F06-S5、F08-S1、F08-S2、F08-S5、F08-S6、F08-S7、N03-S1、N03-S3；`approver_answers_requests` 覆盖审批与回答方场景 F05-S1—S8、F05-S10、F08-S5；`extension_provider_declares_and_reads_effect` 覆盖扩展提供方场景 F09-S5、F09-S7、F09-S9、F09-S10、F10-S2、F10-S3、F10-S6。`app_caller_covers_requirement_scenarios_round_nine` 覆盖新增场景中应用调用方一侧的分支；两个应用调用方函数与三个角色的四个专职函数合起来覆盖全部 97 个判定场景，场景用例另有独立断言。
- `contract-verification/AGENT-006-sdk/tests/caller_e2e.rs`：单一贯通流程的端到端写法，展示四类角色交替操作时的完整调用顺序；观察与记录方以自己实现的 `Recorder` 观察者订阅，原文如下。

```rust
//! 方案设计文档“使用方代码”一节的原文。用例原样编译这段代码，不替它补义务。
//! 角色分工：应用调用方创建入口并提交；观察与记录方订阅事件；审批与回答方回复请求；
//! 扩展提供方在配置中声明扩展并读取生效集合。

use agent006_sdk_contract::contract::*;
use agent006_sdk_contract::stubs::StubEngine;
use std::sync::{Arc, Mutex};

fn main() {
    // ---- 应用调用方：创建入口并看到失败与生效配置
    let stub = Arc::new(StubEngine::new().with_tools(&["read", "write", "deploy"]));
    let client = Client::open_with(
        ClientConfig::new()
            .with_cwd("/workspace/project")
            .with_storage(StorageChoice::Durable)
            .with_extensions(vec![ExtensionSpec::new("deploy-ext", "local")]),
        stub.clone(),
    );
    if client.state() != ClientState::Ready {
        eprintln!("open failed: {:?}", client.failure());
        return;
    }
    println!("effective config: {:?}", client.effective_config());
    println!("tools: {:?}", client.effective_tools());

    let conversation = match client.create_conversation() {
        Ok(s) => s,
        Err(err) => {
            eprintln!("cannot create conversation: {:?}", err);
            return;
        }
    };

    // ---- 观察与记录方：订阅事件并判断完整性信号
    let seen: Arc<Mutex<Vec<StreamItem>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    struct Recorder {
        sink: Arc<Mutex<Vec<StreamItem>>>,
    }
    impl EventObserver for Recorder {
        fn on_item(&mut self, item: &StreamItem) -> Result<(), String> {
            self.sink.lock().unwrap().push(item.clone());
            Ok(())
        }
    }
    let subscription = conversation
        .subscribe(Recorder { sink })
        .expect("subscribe");

    // ---- 应用调用方：提交输入，运行中补一条当前工作结束后执行的输入
    let first = conversation.submit(Input::text("整理这个仓库的构建脚本"), Delivery::Unspecified);
    let later = conversation.submit(Input::text("顺便补上测试"), Delivery::AfterCurrent);
    println!(
        "dispositions: {:?} / {:?}",
        first.disposition, later.disposition
    );

    // ---- 审批与回答方：收到请求后回复
    let request = InteractionRequest {
        id: "req-1".into(),
        conversation: conversation.id(),
        input: Some(first.input_id.clone()),
        kind: RequestKind::Approval {
            action: "edit Cargo.toml".into(),
        },
        remaining: Some(Timeout::from_secs(30)),
    };
    stub.emit_request(&conversation.id(), &first.input_id, request);
    let reply = client.respond(&conversation.id(), "req-1", Reply::Approve);
    println!("reply: {:?}", reply);
    stub.emit_outcome(
        &conversation.id(),
        &first.input_id,
        Outcome::Succeeded(CompletionKind::Input {
            text: Some("构建脚本已整理".into()),
            inserted: Vec::new(),
        }),
    );
    match conversation.wait(&first, Timeout::from_secs(2)) {
        WaitOutcome::Completed(SettledOutcome {
            outcome,
            attribution,
        }) => {
            println!("first: {:?} ({:?})", outcome, attribution);
        }
        other => eprintln!("first did not complete: {:?}", other),
    }
    stub.emit_outcome(
        &conversation.id(),
        &later.input_id,
        Outcome::Cancelled {
            reason: "cancel requested".into(),
        },
    );

    // ---- 观察与记录方：判断缺失信号、读取历史
    for item in seen.lock().unwrap().iter() {
        if let StreamItem::Signal(signal) = item {
            println!("stream signal: {:?}", signal);
        }
    }
    if let Ok(history) = conversation.history() {
        println!(
            "records: {} start: {:?}",
            history.records.len(),
            history.start
        );
    } else {
        println!("history unavailable: {:?}", conversation.history());
    }

    // ---- 恢复：新会话句柄，旧请求标识不再有效
    stub.set_resume_plan("s-resumed", Ok(()));
    if let Ok(resumed) = client.resume_conversation("s-resumed", Timeout::from_secs(5)) {
        println!("old reply: {:?}", resumed.respond("req-1", Reply::Approve));
        let next = resumed.submit(Input::text("继续"), Delivery::Unspecified);
        println!("next: {:?}", next.disposition);
    }

    // ---- 应用调用方：结束订阅、取消、关闭
    subscription.close();
    match conversation.cancel(Timeout::from_secs(5)) {
        Ok(CancelOutcome::Accepted { scope }) => println!("cancel accepted scope={:?}", scope),
        Ok(CancelOutcome::Rejected { reason }) => println!("cancel rejected: {}", reason),
        Err(err) => println!("cancel not sent: {:?}", err),
    }
    let report = client.close(Timeout::from_secs(5));
    println!("close: {:?}", report);
    println!("re-close: {:?}", client.close(Timeout::from_secs(5)));
    println!(
        "after close submit: {:?}",
        conversation
            .submit(Input::text("x"), Delivery::Unspecified)
            .disposition
    );
}

#[test]
fn caller_code_compiles_and_runs_against_stub() {
    main();
}
```

`caller_e2e.rs` 为了编译通过做过一次修订，逐条记录见 `design-revisions.md` 的“使用方代码改动记录”。

## 设计要求与设计问题

| 要求 | 来源 | 设计要求 | 对应设计问题 |
| --- | --- | --- | --- |
| 入口可创建、可区分失败、生效配置可见 | F01、C03、C01 | 配置在创建时给出；启动失败不返回可用入口；生效配置、生效工具、信任边界、扩展状态可查询；默认来源可显式关闭 | DQ1、DQ11 |
| 提交有接受处置与最终结果，归属不混淆 | F02、F03 | 提交返回处置；另可取结果；重叠工作可标明归属歧义；命令结果保留身份；补充语义按调用方可见效果表达且生效语义可见 | DQ3、DQ4 |
| 事件与持久记录区分、可关联、有缺失信号 | F04、C01 | 事件带会话与输入关联；公开序号稳定；重复/迟到/跳号/溢出/截断/断开有信号；实时事件标明是否已持久化；历史读取带起点；订阅由调用方实现的观察者 trait 接收 | DQ5、DQ6、DQ13 |
| 交互请求可转交、可回复、可裁决 | F05、F08 | 请求带标识、类型、关联与剩余期限；回复有接受/无效/忽略三态；自动裁决带依据；无回答方时不静默通过 | DQ6 |
| 取消、替换、关闭各有完成点 | F06、N03 | 取消回报影响范围并接受优雅期限，超期强制停止；关闭返回完成/超时/部分失败并可重复；关闭后拒绝新提交且不复活 | DQ7 |
| 历史恢复与活动工作分开 | F07 | 恢复只给历史与可继续提交的会话；不续跑；调用方自己替换后旧句柄与旧请求标识失效可判；恢复沿用调用方持有的会话标识 | DQ8 |
| 不暴露内部对象；调用方会话持续有效 | C01 | 公开会话的标识由 SDK 签发，运行组件内部会话实例的更换不经公开类型暴露，也不改变调用方句柄、订阅或标识 | DQ1、DQ2 |
| 失败与未知结果分层 | F08、N01、N03 | 错误带类别与可处置信息；原始信息丢失可标；未知结果不等于失败；回调失败与工作分离 | DQ9 |
| 版本、能力与入口状态可见 | F09、C02 | 版本与能力分开查询；未报告能力有明确标记；未知能力不导致失败；入口实验/废弃/替代可查 | DQ10 |
| 诊断有界、扩展影响可观察 | F10 | 诊断摘要按字符数有界并标截断；生效工具集合可查；被拒扩展不引入改动 | DQ11 |
| 可注入替身、跨形态一致 | N02、N01 | 运行组件经 `Engine` 注入；测试支持状态可查；同一契约不依赖具体形态 | DQ12、DQ2 |
| 不承诺量化效果、评价分组记录 | C04 | 契约不引入量化效果、阈值或遥测类型；验证记录按需求分组，只陈述契约正确性 | 约束本身，不对应 DQ（见“目标与非目标”“约束遵守”） |
| 分发以入口为准、不绑定形态 | C05 | 契约只定义抽象提供方接口与公开类型，不绑定分发形态；契约验证无外部依赖 | DQ12、DQ2 |
| 不变量：公开序号连续、`Duplicate` 换算或丢弃 | 不变量 1 | SDK 顺序分配公开序号，运行组件序号经映射换算；信号换算规则在 SDK 一处 | DQ5 |
| 不变量：SDK 拒绝不产生 `Submitted`、无结果无历史 | 不变量 2 | `Disposition::Rejected` 由 SDK 拒绝时不生成事件；被拒输入无 `SettledOutcome` 与记录 | DQ3、DQ13 |
| 不变量：`durable` 仅在持久化确认后置真 | 不变量 3 | `Event.durable` 由运行组件事实决定；`Submitted` 恒为 `false` | DQ5、DQ13 |
| 不变量：关闭后不产生新事件、不接受提交、忽略迟到回复 | 不变量 4 | `ClientState::Closed`、`RejectedKind::Closed` 与分发过滤 | DQ7、DQ9 |
| 不变量：订阅结束只影响该订阅 | 不变量 5 | `Subscription::close` 只注销自己；溢出只结束对应订阅 | DQ6、DQ7 |
| 不变量：无效回复不消耗待答请求 | 不变量 6 | `ReplyResult::Invalid` 不改变待答集合；运行组件返回 `Invalid` 时保留待答 | DQ6 |

设计问题（开放项）：

- DQ1 对外对象如何划分，配置与生命周期归谁，调用方会话怎样与内部会话实例区分。
- DQ2 运行组件一侧的接口如何划分与命名，各承担什么，SDK 承担什么。
- DQ3 提交处置与补充语义如何表达。
- DQ4 结果、归属与等待如何建模。
- DQ5 事件序号与可靠性信号如何建模。
- DQ6 交互请求、回复与结局如何建模。
- DQ7 取消、替换与关闭的状态与终态。
- DQ8 恢复、历史与旧句柄失效如何表达。
- DQ9 错误分层与未知结果如何表达。
- DQ10 版本、能力与入口状态如何查询。
- DQ11 配置、环境、扩展与诊断如何查询。
- DQ12 测试替身如何注入。
- DQ13 持久记录的读取起点与记录种类。
- DQ14 并行工作在同一会话上的记录、等待与取消。

## 决策记录

每个决策的候选比较按硬约束、需求覆盖、调用方易用与不易误用（以 `tests/caller_roles.rs` 与 `tests/caller_e2e.rs` 中的使用方写法为准）、边界与可替换性、成本评价；判据类型标注为需求（F/C/N）、来源事实（S）、本质推导（D）或假设（A）。来源对照逐项给出结论：采用（沿用其机制或形状）、调整（取其机制改形）、拒绝（不采用并写明原因）；来源没有对应时写明。来源对照只用于暴露候选与代价，不作为正确性依据。

### DQ1 对外对象、领域对象划分与命名

- 候选：
  a. 最小基线：只有 `Client` 与若干自由函数，会话用字符串标识。
  b. `Client` 持有连接、配置与生命周期；调用方持有的会话对象 `Conversation` 表示一段持续的对话，`Subscription` 是订阅句柄（选择）。
  c. 增加 `Run` 对象表示每次工作，会话对象只作容器。
  d. 契约对象沿用 `Session` 这个名字，与运行组件内部的会话组件同名，只在文档里说明二者不同。
- 来源对照：
  - Claude Code 入口、配置、消息流与控制句柄组合（S：Claude Code“2.”）：调整——取入口持有配置与生命周期，不取消息流对象，本契约事件经 `StreamItem` 与 `Subscription` 承载（S、需求 F01/F06）。
  - Codex `Codex`/`Thread`/`Turn`（S：Codex“2.”）：拒绝 `Turn` 作为公开对象，保留入口与会话两级（S、需求 F02，见候选比较 c）；不取 `Thread` 之名，它与标准库线程类型撞名，且本项目的对象以身份和生命周期定义，不为了与来源对齐而取名（D）。
  - OpenCode `Session` 聚合、无 `Run` 对象（S：OpenCode“2.”）：采用无 `Run` 的结构（S、需求 F02）；名称不取 `Session`，理由见候选比较 d。
  - Pi Agent 低层 `Agent` 与高层 `AgentSession` 双层（S：Pi Agent“2.”）：拒绝双层公开对象，分层留给目标 Crate 内部（D、成本）；其“替换后旧句柄失效”属于调用方自己发起的替换，与内部实例更换分开（S、需求 F07-S4）。
  - DeepSeek Harness 客户端、会话句柄与 `RunResult`（S：DeepSeek Harness“问题 2”）：调整——取 `RunResult` 对应结果载荷，不把 Run 设为公开对象（S、需求 F02/F04）。
- 候选比较（使用方代码）：
  - a：`conversation.submit`、`conversation.outcome`、`conversation.subscribe` 都要传会话标识，F06/F07 的失效只能靠调用方记住字符串判断（D、需求 F07-S4）。
  - b：`conversation.submit(...).input_id`、`conversation.subscribe(...)` 直接作用在句柄上；`old.replace()` 返回新句柄，误用面最小（D）。命名 `Conversation`：它表示的是调用方可见的一段持续对话，身份由 SDK 签发、在句柄存续期间不变；运行组件内部的会话实例可以更换，那是实现细节。用 `Conversation` 从名字上就把两者分开，需求文档中的中文“会话”保持不变（D、C01）。
  - c：多一个对象与标识，`conversation.outcome(&sub.input_id)` 会写成 `run.wait()`，但 F02-S2 的等待当前工作结束输入与 F02-S6 的归属歧义仍需规则决定归到哪个 `Run`（D、假设 A1）。
  - d：同名会让读者把调用方对象和内部会话实例当成同一身份和生命周期；原有契约里正因为同名，会话标识一度同时被当作运行组件的会话实例标识传给运行组件（D、C01）。
- 选择：b，会话类型名 `Conversation`；`Client::create_conversation`、`resume_conversation`、`Conversation::replace`。
- 拒绝理由：a 让句柄义务散落在调用方，且 F06、F07 的失效与替换没有承载对象（需求、D）；c 增加对象却回答不了新增判定场景，F04 的事件已用 `input` 关联输入，F02-S6 用 `Attribution` 即可表达（D：最小基线原则）；d 违反 C01“不暴露内部对象”的用意，并已在契约里造成标识混用（约束、D）。
- 假设 A1：判定场景中没有“对单次输入之外的活动单独取消或等待”的要求；若出现，重开本决策。
- 后果与风险：没有独立“运行”标识；若未来需要请求级因果核对，需退回 DQ4 或新增对象。调用方会话标识由 SDK 签发，运行组件不决定它；恢复沿用调用方给出的标识。
- 推翻条件：出现必须对单次输入之外的活动做独立取消或等待的判定场景；出现必须把内部会话实例身份暴露给调用方的判定场景。
- 实现记录：`Client`、`Conversation`、`Subscription` 均持共享核心；`Conversation::id()` 返回 `ConversationId`，`Conversation::state()` 返回 `ConversationState`，订阅在会话上创建。

### DQ2 运行组件一侧的接口划分、命名与边界

- 候选：
  a. 一个接口（原 `RuntimePort`，19 个方法）同时承担启动关闭、版本能力资格查询、诊断扩展、入口状态、会话开通恢复、提交、交互、历史。
  b. 按职责拆成小接口（选择）：`Engine` 负责整体启停、自述与会话通道开通；`ConversationChannel` 负责一个会话上的操作；只读事实归入值类型 `EngineDescription`；`RawEvent` 与 `RawEventKind`、`RawSignal` 经会话通道的回传入口 `RawEventSink` 进入 SDK。接口只产生事实，SDK 负责公开序号、关联覆盖、订阅分发、回复校验、关闭与替换后过滤。
  c. 接口暴露运行组件的对象模型，由调用方直接操作。
  d. 每个操作一个单方法接口（如 `Submitter`、`Interrupter`、`HistoryReader`），组合根传入一组接口对象。
- 来源对照：
  - Rust 标准库（S：`rust-std`“源码事实”“推断”）：`Read`、`Write`、`Seek` 各自独立，必要方法 0—2 个，其余是提供的方法；`BufRead: Read` 细化而不往基础 trait 加“可能不支持”的方法；`BuildHasher` 与 `Hasher`、`IntoIterator` 与 `Iterator` 把工厂和带状态的产物分开；`File::metadata()` 用值类型 `Metadata` 返回一组只读事实，而不是在文件接口上加方法；`Hasher`、`Wake` 定义在使用方一侧由外部实现；已读 trait 名称是能力动词或承担者名词（S：`rust-std`“推断”1、2、4、5、6、7；本质推导，与需求 N02 的“由组合根选择实现”一致）。
  - Rust API Guidelines（S：`rust-std`“文档事实”）：C-OBJECT 要求先决定 trait 用作对象还是泛型约束，对象要能异构替换就把方法写成对象安全的形式；C-SEALED 提醒只供本 crate 实现的 trait 可封闭；C-GENERIC 说明参数用泛型减小假设。本接口由组合根在运行期选择实现（N02），取对象用法（`Arc<dyn Engine>` 与 `Arc<dyn ConversationChannel>`）；它是提供给外部实现者实现的扩展点，不封闭（S、需求 N02）。
  - Codex 事件源与聚合共享事件（S：Codex“3.”）：采用单一事件源经 SDK 分发（S、需求 F04）。
  - DeepSeek Harness 状态分属句柄与事实持有者（S：DeepSeek Harness“事实与句柄持有者”）：调整——事实由运行组件产生，公开序号与分发归 SDK（S、需求 F04）。
  - OpenCode 共享订阅（S：OpenCode“3.”）：采用订阅句柄 `Subscription`（S）。
  - Pi Agent 通知不等待慢监听者（S：Pi Agent“3.”）：拒绝静默丢弃，慢消费者以 `Overflow` 信号和 `Ended{Overflow}` 显式表达（S、需求 F04-S2；使用方代码 `f04_c5` 断言）。
  - Claude Code 消息流与结果可任意先后（S：Claude Code“3.”）：采用事件与 `wait`/`outcome` 均可读取（S）。
- 候选比较（使用方代码）：
  - a：实现运行组件的人要在一个接口里找齐 19 个方法；查询类方法让实现者以为调用方会逐个调用，实则 SDK 读一次自述即可；会话操作都带着处于 SDK 内部的会话标识参数，运行组件也就看清了 SDK 的标识命名空间（D、C01、误用面）。
  - b：实现方只实现 `Engine`（5 个方法）与 `ConversationChannel`（5 个方法）；会话操作用 `self` 指明作用对象，不用再传标识；`Engine::describe` 一次返回 `EngineDescription`；使用方一侧的代码完全不变（`caller_roles.rs` 与 `caller_e2e.rs` 不依赖提供方接口）（D）。
  - c：公开类型会包含运行组件对象，违反 C01（约束）。
  - d：每个会话操作都变成单独的接口参数，组合根要实现并装配更多类型，方法间共享的状态（同一会话的通道）需要另找载体；`Read`/`Write` 的组合用 trait 约束而不是拆成单方法对象（D、成本）。
- 选择：b。
- 拒绝理由：a 把多种职责放在一个接口里，违反单一职责与接口隔离，也把 SDK 内部标识泄露给实现者（D、C01）；c 违反 C01（约束）；d 拆得过细，组合成本高于收益（D）。
- 假设 A2：运行组件能在同一会话内按序经该会话的回传入口送达事件与信号，且不在接口方法内同步回调它；真实运行组件在实现阶段验证（A）。
- 后果与风险：不满足 A2 时 SDK 无法保证序号与过滤，接口义务写入契约走查。`ConversationChannel::replace` 的成功路径是返回接替会话的通道；失败不改变当前会话。
- 推翻条件：出现无法在 SDK 侧统一完成、只能由运行组件按形态决定的规则；出现需要按能力分别注入运行组件的判定场景。
- 实现记录：`Engine`：`start`、`describe`、`open`、`resume(conversation, events, timeout)`、`shutdown(grace)`；`ConversationChannel`：`submit`、`cancel(grace)`、`respond`、`history`、`replace`；`cancel` 的优雅期限、恢复期限与关闭期限由调用方给出并原样交给运行组件；`RawEventKind` 不含 `Submitted`，由 SDK 生成；`RawEventSink` 由 SDK 在开通、恢复、替换会话时交给运行组件，事件所属会话由回传入口决定，运行组件无法把事件标到别的会话上。

### DQ3 提交处置与补充语义

- 候选：
  a. 只返回是否接受，补充语义由调用方从提交参数推断。
  b. 返回 `Disposition::{Started{delivery: EffectiveDelivery}, Waiting, Rejected{kind, reason}}`；补充语义用调用方可见的效果命名：`AfterCurrent`（当前工作结束后执行）、`IntoCurrent`（并入当前工作）、`NewWork`（同一会话内另起一项独立工作）；运行中未指定语义按会话策略拒绝或默认按 `AfterCurrent` 处置（选择）。
  c. 未指定语义时始终由 SDK 猜测（`IntoCurrent` 或 `AfterCurrent`）。
  d. 沿用来源与实现侧的交付词：`Queue`/`Steer`/`Queued`/`DefaultQueue`（上一版）。词描述的是内部等待当前工作结束或操控机制，调用方关心的是“何时执行、是否影响当前工作、是否独立”。
- 来源对照：
  - Pi Agent 要求显式 `steer`/`followUp`（S：Pi Agent“3.”）：采用显式补充语义（S、需求 F03）；名称不沿用 `steer`/`followUp`，它们描述操控来源产品的内部机制（D）。
  - OpenCode `delivery: steer|queue`（S：OpenCode“2.”）：调整——取显式选择语义，名称改为调用方可见效果（D）。
  - Codex `Started`/`Steered`（S：Codex“3.”）：调整——不设独立 `Steered` 变体，改由 `Started` 附带 `EffectiveDelivery`（S、需求 F03-S2）；`Steered` 的内部含义（注入活动 Turn）对应 `IntoCurrent`（S）。
  - Claude Code `priority`（S：Claude Code“3.”）：拒绝数值优先级，无法表达“未指定被拒绝”（S、需求 F03-S3）。
  - DeepSeek Harness 等待当前工作结束的其他工作可进入区间（S：DeepSeek Harness“问题 3”）：调整——只表达 `Waiting` 处置，不暴露区间或队列结构（D、成本）。
- 候选比较（使用方代码）：
  - a：F03-S2 要额外读会话状态推断生效语义，推断错会重复提交（D、误用面）。
  - b：`into.disposition == Disposition::Started { delivery: EffectiveDelivery::IntoCurrent }` 直接可断言；`after.disposition == Disposition::Waiting` 读作“已接受，等当前工作结束”，调用方不必知道内部有没有队列（D）；`NewWork` 的命运由同一会话的事件与结果观察（D）。
  - c：F03-S3 的 `ExplicitRequired` 无法拒绝 `Unspecified`（需求）。
  - d：读代码的人会把 `Queue` 当作实现要求（必须有队列），把 `Queued` 当作内部状态；`Steer` 是来源产品的操作词，调用方仍要回到文档查它是否取消当前工作（D、误用面）。
- 选择：b。`NewWork` 的语义是同一会话内另起一项独立工作，不是新建会话：输入仍提交到同一个 `Conversation`，属于同一会话的事件流、历史与取消范围，有各自的 `input_id` 与结果；要新会话应调用 `Client::create_conversation`。并行发生在同一会话上时：事件按运行组件送达顺序交错进入同一订阅，公开序号仍按送达顺序连续分配，每个事件带 `conversation` 与 `input` 关联，调用方按 `input` 区分；`wait`/`outcome` 仍按各自的 `Submission` 取结果。`AfterCurrent`/`Waiting` 中的“当前工作”指提交时该会话中尚未结束的工作，并行工作之间的先后不承诺；提交时没有未结束的工作（会话空闲）时，`AfterCurrent`、`IntoCurrent`、`NewWork` 都没有可作用或可等待的当前工作，运行组件按普通提交处置并报告 `Started{EffectiveDelivery::Normal}`，不返回 `Waiting`。运行组件不支持同一会话并行工作时对 `NewWork` 返回 `Rejected{kind: Unsupported, reason}`（原因说明不支持的语义）。`CancelScope::Conversation` 的取消作用于该会话内全部在途工作（含并行工作）。
- 拒绝理由：a 使 F03“看到按哪种语义被处置”不可判定（需求）；c 与 Pi Agent、OpenCode 的显式做法相反，也让 F03-S3 无法拒绝（需求）；d 以实现侧语言命名分发方式，把调用方不该关心的内部结构写进公开契约（D）。
- 假设 A3：运行中未指定语义时的处置策略由配置给出，调用方不需要按输入自定义（A）。
- 后果与风险：`Delivery::Unspecified` 在 `ExplicitRequired` 下运行中提交被拒绝；`DefaultAfterCurrent` 下按 `Waiting` 处置。空闲时任何补充语义都得到 `Started{Normal}`，调用方不需要先查询会话是否忙碌再选择 `AfterCurrent`；`Waiting` 只表示“已接受、等当前工作结束”，因此 `EffectiveDelivery` 不含等待。并行工作在事件流上交错，需要调用方按 `input` 关联；结果无法唯一区分时按 F02-S6 标 `Attribution::Ambiguous`。
- 推翻条件：F03 新增一种补充语义或要求区分等待前后状态；出现要求并行工作事件按工作分流的判定场景。
- 实现记录：`RejectedKind` 区分 `Closed`、`StartupFailed`、`ConversationInactive`、`SingleShot`、`DeliveryRequired`、`Engine`、`Unsupported`（形态或运行组件不支持请求的补充语义）；SDK 自身拒绝不产生 `Submitted` 事件，运行组件拒绝产生带拒绝处置的 `Submitted`。空闲时 `AfterCurrent` 由运行组件按普通提交返回 `Started{Normal}`，`probe_submit_while_idle_with_after_current_is_normal` 检查。

### DQ4 结果、归属与等待

- 候选：
  a. `wait` 直接返回 `Outcome`，结果各字段平铺。
  b. `SettledOutcome { outcome, attribution }` 供 `wait`、事件与历史共用；`WaitOutcome::{Completed, TimedOut, NotAccepted, Error}`（选择）。
  c. 结果由事件回调异步送达，不提供同步等待。
- 来源对照：
  - Claude Code 多个 result 与后台任务并存（S：Claude Code“3.”）：调整——不设后台任务对象，结果经 `wait`/`outcome`/事件/历史共用 `SettledOutcome`（S、需求 F02）。
  - DeepSeek Harness `RunResult` 与 idle 区间（S：DeepSeek Harness“问题 2”“问题 3”）：采用结果载荷与空闲边界；拒绝以 idle 代替终止结算（S、需求 F02-S4）。
  - OpenCode 无 Run 对象、prompt 返回 inbox 项（S：OpenCode“2.”）：拒绝 inbox 项作为终态（S、需求 F02-S1）。
  - Pi Agent `prompt()` 不返回结果对象（S：Pi Agent“2.”）：拒绝（S、需求 F02）。
  - Codex `Turn { items, finalResponse, usage }`（S：Codex“2.”）：调整——只取终态需要的字段（S、成本）。
- 候选比较（使用方代码）：
  - a：F02-S6 的 `settled.attribution` 无处放（需求、D）。
  - b：`conversation.wait(&sub, timeout_ms())` 返回 `WaitOutcome::Completed(SettledOutcome{..})`，F02-S6 直接断言归属，事件与历史同结构（D、一致性）。
  - c：F02-S1 无法同步等待，需订阅加条件变量；调用方样板更多（D、需求）。
- 选择：b。
- 拒绝理由：a 使归属歧义（F02-S6）无处表达，且等待与事件、历史的表示不一致（需求、一致性）；c 不满足 F02“等待后看到结果”（需求）。
- 假设 A4：调用方需要同步等待有界结果，同时也可通过订阅观察（A）。
- 后果与风险：`Attribution::{Own, Ambiguous}` 由运行组件或 SDK 在重叠工作时标明；`Outcome::{Succeeded, Failed, Cancelled{reason}, Interrupted, Unknown}` 区分确定失败、取消与未知结果（F08）。
- 推翻条件：出现需要结果级关联标识的判定场景。
- 实现记录：`CompletionKind::{Input{text, inserted}, Command{name, exit, output}}` 保留命令身份（F02-S5）；`inserted` 列出并入本次执行的补充输入标识。`OutcomeFailure::{Error, Denied, TimedOut}`。

### DQ5 事件序号与可靠性信号

- 候选：
  a. 直接透传运行组件序号，信号也使用运行组件序号。
  b. 公开序号由 SDK 按送达顺序连续分配（含 `Submitted`，不跳号）；运行组件原始信号经 SDK 换算后以 `StreamSignal` 暴露；`Duplicate` 换算为公开序号，无法换算时丢弃；`Late`/`Gap` 不引用公开序号（选择）。
  c. 公开序号预留空位，按运行组件序号映射，跳号可见。
- 订阅接收方式候选（与序号独立）：
  i. 调用方传入闭包（上一版 `EventHandler`）：简单，但闭包类型不能承载有状态业务逻辑的命名操作，也不便于调用方为观察者写自己的实现与测试。
  ii. 调用方实现对象安全 trait `EventObserver { fn on_item(&mut self, item: &StreamItem) -> Result<(), String>; }`，`Conversation::subscribe(impl EventObserver)` 接收；另提供闭包的 blanket 实现（选择）。
  iii. 异步 trait（`async fn on_item` 或返回 `Future`），SDK 内 await 观察者。
- 来源对照：
  - Claude Code `result_index` 空洞不等于无丢失（S：Claude Code“3.”）：调整——公开序号不预留空位，异常由 `Late{input}` 等信号表达（S、D）。
  - Codex 事件通道 `Lagged`（S：Codex“3.”）：调整——映射为 `Overflow{dropped}` 并结束订阅（S、需求 F04-S2）。
  - OpenCode 每订阅者上限与 durable log 序号（S：OpenCode“3.”）：采用有界订阅与独立持久序号（S、需求 F04-S4）。
  - Pi Agent `message_end` 先于持久化（S：Pi Agent“3.”）：采用 `Event.durable` 标记（S、需求 F04-S4）。
  - DeepSeek Harness 根 Session 事件与 `RunResult.events`/`notifications` 分列、会话树通知按血缘过滤（S：DeepSeek Harness“问题 2”“根事件与会话树通知分开”“事实与句柄持有者”）：调整——本契约只看单会话事件流，不把树通知混入 `Event`，也不把实时通知当可回放日志（S、需求 F04-S3）。
  - Rust 标准库 `trait-design.md`（S：`rust-std`“文档事实”“源码事实”）：`async fn` 的 trait 不是 dyn 兼容（E0038），标准库不提供异步执行器；采用对象安全的同步 trait `EventObserver`，异步处理由调用方在 `on_item` 内交接（S、需求 F04-S2）。
  - 其它来源无对应。
- 候选比较（使用方代码）：
  - a：F04-S6 中 `StreamSignal::Duplicate{seq}` 会直接暴露运行组件内部序号；两个形态（N01）的序号基准不同，公开断言不稳定（S、D）。
  - b：F04-S1 断言 `e.conversation` 与 `e.input`、F04-S4 断言 `outcome_event.durable`，规则在 SDK 统一（D）。
  - c：`Submitted` 与迟到事件交错时预留区间与送达顺序冲突（D、契约评审一至四轮记录）。
- 选择：b；订阅接收方式选择 ii。
- 拒绝理由：a 让调用方看到运行组件内部序号，且 `Submitted` 不占用其序号导致公开序号与自造事件冲突（D）；c 在 `Submitted` 交错与迟到事件时规则冲突，前四轮契约评审已否定（D、审查记录）。订阅方式 i 不够友好：观察者常要按 `input` 聚合、判断完整性信号并接入自己的业务状态，闭包只能堆在调用点，不能命名实现；iii 在 `rustc 1.100.0` 中 `async fn` 的 trait 不是 dyn 兼容（E0038），`Engine`/`ConversationChannel` 需要 `Arc<dyn ...>` 运行期替换，标准库也没有异步执行器；固定引入第三方运行时会替调用方选择运行时，违反 C05“不绑定形态”和契约无外部依赖的要求。异步处理留在调用方：`on_item` 同步调用且快速返回，调用方在内部把条目交给自己的队列或异步通道，由消费者任务处理；SDK 不等待消费者，消费过慢导致缓冲达到上限时以 `Overflow`/`Truncated` 结束订阅（F04-S2）。
- 并行工作的影响：同一会话内 `NewWork` 启动的并行工作与当前工作共用一条事件流，事件按运行组件送达顺序交错，公开序号按送达顺序连续分配，事件靠 `conversation` 与 `input` 关联区分归属；调用方按 `input` 聚合自己的状态，不能假设同一输入的事件在订阅中连续。
- 假设 A5：运行组件提供的原始序号在同一会话内单调递增，足以把重复事件唯一换算为公开序号（A）。
- 后果与风险：公开序号不体现缺失，缺失由 `Gap { missed }` 表达；`Duplicate.seq` 是会话级公开序号，可能不属于本订阅；运行组件必须按序送达。`StreamSignal::Closed` 与订阅终止一致。
- 推翻条件：需求要求事件序号可直接与持久记录序号对应。
- 实现记录：`Engine` 运行组件序号经 `engine_seq_map` 换算；`RawSignal::Closed` 终止全部订阅；`Event.durable` 对 `Submitted` 固定为 `false`。`EventObserver::on_item` 在触发送达的线程上同步调用：运行组件经 `RawEventSink` 送达的条目在调用 sink 的线程上，SDK 生成的 `Submitted`/`Closed` 在调用 `submit`/`Subscription::close` 或关闭入口的线程上；同一订阅按公开序号串行调用，调用期间 SDK 持有入口内部状态锁，不得重入同一入口的方法，也不得获取触发线程已持有的调用方锁。返回 `Err` 时该订阅置 `Failed`；订阅内容经闭包 blanket 实现也可传入。`Client`、`Conversation`、`Subscription` 都是 `Clone + Send + Sync`，可跨线程并发调用，并发调用之间不承诺先后（`probe_shared_handles_are_send_and_sync`、`probe_observer_runs_synchronously_on_triggering_thread`）。

### DQ6 交互请求、回复与结局

- 候选：
  a. 请求由同步回调交给宿主并阻塞等待返回值。
  b. 请求经事件流转交，通过 `Conversation::respond`/`Client::respond` 回复；`ReplyResult::{Accepted, Invalid, Ignored}`；结局用 `Resolution::{Auto{basis}, Answered{reply}, Cancelled, TimedOut}`（选择）。
  c. 请求只有批准/拒绝两态，自动裁决不暴露。
- 来源对照：
  - Claude Code `canUseTool` 同步回调可无限等待、自动裁决可短路（S：Claude Code“3.”“4.”）：拒绝同步回调（S、需求 F05-S3/S6），采用自动裁决短路的语义并表达为 `Resolution::Auto`（调整）。
  - Codex 审批 listener 与反向请求（S：Codex“2.”“3.”）：采用事件转交请求（S）。
  - DeepSeek Harness `approval/request` 与问答（S：DeepSeek Harness“审批、问答与等待中的控制”）：采用审批与问答两类请求（S、需求 F05）。
  - OpenCode permission/form 回复（S：OpenCode“2.”）：采用（S）。
  - Pi Agent 经扩展 `ctx.ui`（S：Pi Agent“6.”）：调整——SDK 不定义界面，调用方收到事件后自行呈现（D、C01）。
- 候选比较（使用方代码）：
  - a：`conversation.respond("req-2", Reply::Deny)` 会变成回调返回值，无法表达 `Invalid` 不消耗请求与迟到 `Ignored`（D、需求 F05-S3/F05-S7）。
  - b：审批与回答方的三态返回值可直接断言（`approver_answers_requests`），误用面最小（D）。
  - c：`Resolution::Auto` 消失，F05-S5 自动裁决不可断言（需求）。
- 选择：b。
- 拒绝理由：a 阻塞宿主，且 F05-S3、F05-S6 的迟到与超时难以表达（需求）；c 无法表达 F05-S5 自动裁决与依据类别（需求）。
- 假设 A6：一次交互请求只需一个结构化回复，不需要多轮对话（A）。
- 后果与风险：`Reply::Cancel` 的结局是 `Answered{Cancel}`，`Resolution::Cancelled` 只表示未经回复终止；`ResponderChoice::None` 时请求不转交，运行组件按无人值守自动裁决或在记录中标明（F05-S4）。回复格式校验在 SDK，通过后转交运行组件；`Invalid` 不消耗请求，运行组件返回 `Invalid` 时最简实现也保留待答。工作发出的交互请求无效（缺少必填内容或类型无法识别）时，运行组件以 `RawEventKind::InvalidInteractionRequest{request, reason}` 报告，SDK 不把它登记为待答请求（回复得到 `Ignored`），而是把关联输入结算为 `Outcome::Failed{kind: Error, reason}` 并经事件与记录让观察方看到同一结果及原因（F05-S9）。
- 推翻条件：出现需要多次批准或授权范围的判定场景。
- 实现记录：`InteractionRequested` 事件的 `request.conversation`/`request.input` 以事件外层为准覆盖，避免两个来源不一致。

### DQ7 取消、替换与关闭

- 候选：
  a. 一个 `stop()` 覆盖取消、替换、关闭。
  b. 分开：`Conversation::cancel(grace: Timeout)` 返回 `CancelOutcome::{Accepted{scope}, Rejected{reason}}` 或 `SdkError::{Unsupported, Replaced, Closed}`；`Conversation::replace` 返回新句柄；`Client::close(grace: Timeout)` 返回 `CloseOutcome::{Completed, TimedOut, PartialFailure}`（选择）。
  c. 关闭无返回值，由调用方轮询状态。
  d. 取消请求分两步由调用方驱动：先 `request_cancel()`，超时后再调用 `force_cancel()`。
- 来源对照：
  - OpenCode `session.interrupt`、订阅结束与 `close` 分开（S：OpenCode“3.”“6.”）：采用分开的完成点（S）；方法按调用方语义命名为 `cancel`，不沿用 `interrupt`（D）。
  - Codex `shutdown_and_wait` 报告部分失败、app-server-client 超时后 abort worker（S：Codex“3.”“6.”）：采用 `CloseOutcome` 与超时升级，超时后的强制停止由运行组件执行（S、需求 F06）。
  - DeepSeek Harness 协议无取消、`close` 走 protocol shutdown→stdin EOF→SIGTERM→SIGKILL 阶梯并带 `shutdownTimeoutMs`（S：DeepSeek Harness“审批、问答与等待中的控制”“恢复与关闭”）：拒绝无取消（S、需求 F06-S1）；采用“期限内优雅收尾、超期强制停止”的阶梯作为取消语义的参照（调整）。
  - Pi Agent `abort` 后另等 `waitForIdle`，dispose 分开（S：Pi Agent“3.”“6.”）：采用取消与释放分开（S）。
  - Claude Code `interrupt` 不清空缓冲、需 drain，`close` 分开（S：Claude Code“3.”“6.”）：采用取消与关闭分开，结果经等待观察（S）。
- 候选比较（使用方代码）：
  - a：F06-S1 的 `a.cancel(...)`、F06-S3 的 `client.close(grace)` 返回类型不同，合并后调用方需按情境分支解释同一个返回值（D、误用面）。
  - b：`CancelOutcome::Accepted{scope}` 与 `CloseOutcome::TimedOut{..}` 各自的类型直接可断言；`conversation.cancel(Timeout::from_secs(5))` 读作“请取消，最多给它 5 秒优雅收尾”，`client.close(Timeout::from_secs(5))` 读作“请关闭，最多等 5 秒完成停止与清理”（D）。
  - c：F06-S4 的超时与部分失败无法观察（需求）。
  - d：调用方要自己计时、自己再次调用，容易漏掉升级；不同调用方对“多久算超时”理解不一（D、误用面）。
- 选择：b。
- 拒绝理由：a 把不同完成点混为一个，F06-S1—S5 的判定无法分开（需求）；c 使 F06-S4 的超时与部分失败无法观察（需求）；d 把两级停止的编排推给调用方，超时升级语义不统一（D）。
- 命名与概念区分：`cancel` 是调用方请求停止工作（需求 F06 的“取消”）；`Outcome::Interrupted` 只表示历史中未完成的工作因非请求原因（如运行组件退出或进程中断）未收尾，恢复时不续跑（F07-S2）。两者不再共用 `interrupt` 一词。入口名与能力名相应为 `EntryName::Cancel`、`ENTRY_CANCEL`、`"cancel"`；运行组件回执类型为 `CancelAck`。
- 优雅停止与超时：`grace` 是调用方给出的优雅停止期限。运行组件接受后，期限内让工作到达安全点后收尾；期限到达仍未收尾时，运行组件必须强制停止，不等待调用方再次请求。`Timeout::ZERO` 表示不等待优雅停止。最终结果经 `wait`/`outcome`/事件/历史观察：确认停止为 `Outcome::Cancelled{reason}`；强制停止后无法确认为 `Outcome::Unknown`。不承诺取消能撤销已发生的外部副作用；时限值与安全点由调用方和运行组件决定，契约不规定固定值（F06 边界）。
- 关闭的期限、完成点与终态：`close(grace)` 的 `grace` 是调用方给出的关闭期限，原样交给 `Engine::shutdown(grace)`；SDK 不另设计时器，也不重试关闭。调用一开始入口即进入 `ClientState::Closed`：拒绝新提交（类别 `Closed`），全部订阅以 `ClientClosed` 结束，关闭前尚未结算的在途工作结算为 `Outcome::Unknown`（原因 `Closed`），此前已送达的结果保留；迟到事件与回复被忽略。`close` 阻塞到运行组件返回关闭报告为止，三种结局都保持入口 `Closed`、会话 `Closed`：
  - `Completed`：运行组件在 `grace` 内停止全部在途工作并释放资源；
  - `TimedOut{reason}`：`grace` 到达仍未完成停止，运行组件已强制停止，清理结果未确认，不承诺运行组件此后不再产生任何外部副作用；
  - `PartialFailure{pending, reason}`：运行组件在 `grace` 内返回，但报告有未清理完成的项；`pending` 是运行组件给出的未完成项标识（会话标识或运行组件自定的资源名，不透明），调用方只用于记录与排查，SDK 不解析、不重试。
  重复调用 `close` 返回第一次的报告，不再调用运行组件。启动失败的入口保持 `Failed`，关闭返回 `Completed` 且不调用运行组件（`f01_c7`）。运行组件实现必须在 `grace` 内返回；SDK 不承诺能中断一个超过期限仍未返回的运行组件调用（写入调用方义务）。
- 假设 A7：取消以会话或整个入口为范围，按输入取消不在当前判定场景内（A）；一个 `grace` 期限适用于本次取消影响范围内的全部工作（A）。
- 后果与风险：`CancelScope::{Conversation, Client}` 由运行组件声明，取消前可查询；`CancelScope::Conversation` 覆盖该会话内全部在途工作（含并行工作）。关闭后入口 `ClientState::Closed`，提交被拒绝且类别为 `Closed`，关闭前的在途工作以完成、取消或 `Unknown` 结算；重复关闭返回同一结果（N03、F06-S3）。启动失败的入口保持 `Failed`，关闭返回 `Completed`（`f01_c7`）。
- 推翻条件：出现需要按输入粒度取消的判定场景；出现要求取消回执报告是否经过强制停止的判定场景。
- 后果与风险（补充）：`ConversationState::Replaced` 只表示调用方自己调用 `replace` 后旧句柄失效（F07-S4）。运行组件内部更换承接会话的会话实例不属于此列：公开句柄、标识、订阅和状态都不变（C01，`c01_c1`）。`replace` 时接替会话的标识同样由 SDK 签发，运行组件只拿到它并为接替会话开通新通道。
- 实现记录：`ConversationState::{Ready, Terminated, Replaced, Closed}`；被替换句柄的订阅返回 `ErrorKind::Closed`，已终止会话仍可订阅但不再收到新事件（`f02_c8`、变异检查）；`Conversation::cancel(grace)` 经入口状态与能力校验后把 `grace` 原样交给会话通道（`probe_cancel_forwards_grace_to_engine`）；`Client::close(grace)` 把 `grace` 原样交给 `Engine::shutdown(grace)`，三种结局都保持 `Closed` 且重复关闭不再调用运行组件（`probe_close_forwards_grace_and_timed_out_stays_closed`、`probe_partial_failure_reports_pending_items`）。

### DQ8 恢复、历史与旧句柄

- 候选：
  a. `resume(key)` 返回原句柄并自动续跑未完成工作。
  b. `Client::resume_conversation(id, timeout: Timeout)` 以调用方给出的会话标识恢复会话；历史只读，不续跑；`ResumeError::{NotFound, Corrupted, Occupied, Unsupported, Sdk}`；同一入口内仍在使用的会话再恢复返回 `Occupied`；调用方自己替换后的旧句柄读取历史返回 `HistoryError::Invalidated`（选择）。
  c. 恢复与替换是同一操作。
- 来源对照：
  - Claude Code `resume`/`fork` 只恢复对话（S：Claude Code“6.”）：采用只恢复不续跑（S、需求 F07-S2）。
  - Codex 恢复历史与续跑分开（S：Codex“6.”）：采用（S）。
  - DeepSeek Harness 惰性句柄与持久恢复分开、不恢复外部进程（S：DeepSeek Harness“恢复与关闭”）：调整——恢复用调用方给出的会话标识得到句柄，运行组件内部实例与调用方标识分开（S、需求 F07）。
  - Pi Agent 历史恢复与活动 Run 恢复分开、替换后旧句柄失效（S：Pi Agent“6.”）：采用“历史恢复与活动工作恢复分开”与“调用方自己发起的替换使旧句柄失效”（S、需求 F07-S2、F07-S4）；不采用“运行组件替换内部 Session 实例就让调用方句柄失效”，因为那是内部实现变化，调用方会话应持续有效（D、C01）。
  - OpenCode 持久恢复需显式配置（S：OpenCode“3.”）：采用显式 `StorageChoice`（S、需求 F04-S5）。
- 候选比较（使用方代码）：
  - a：F07-S4 的 `old.replace()` 后新旧句柄无法区分；自动续跑会覆盖 F07-S2 读取的 `Interrupted` 历史（D、需求）。
  - b：`resumed.respond("req-1", Reply::Approve)` 得到 `Ignored`（F07-S3），`resumed.submit` 继续提交（F07-S1），规则可断言（D）；`client.resume_conversation("s-1", Timeout::from_secs(5))` 读作“最多等 5 秒完成恢复”。
  - c：F07-S1 的恢复与 F07-S4 的替换无法分别判定（需求）。
- 选择：b。
- 拒绝理由：a 违反 F07-S2“不自动续跑”，且无法保留被中断工作的 `Interrupted` 结果（需求）；c 使 F07-S4 的旧句柄失效与 F07-S1 的继续提交无法分别判定（需求）。
- 假设 A8：恢复用的标识由调用方持有，就是此前从 `Conversation::id()` 得到的 `ConversationId`，在持久存储里唯一对应一个会话（A）。
- 后果与风险（补充）：调用方会话标识由 SDK 签发；新建会话会跳过已占用的标识，不与恢复得到的会话重号（`c01_c2`）。运行组件恢复时拿到的是这个标识和 SDK 提供的回传入口；它内部用哪个会话实例承接，SDK 不感知（C01）。
- 后果与风险：恢复后的会话不恢复未答请求，旧请求标识回复得到 `Ignored`；历史 `start` 由运行组件给出，调用方不传起点（第六轮契约评审定稿）。
- 恢复的期限与完成点：`resume_conversation(id, timeout)` 是同步操作，没有单独的“已接受”阶段：返回 `Ok(Conversation)` 时通道已开通、会话可提交；返回 `Err` 时没有创建会话，原有会话不受影响。恢复可能因读取存储或取得独占访问而阻塞，`timeout` 是调用方给出的期限，原样交给 `Engine::resume(conversation, events, timeout)`；运行组件必须在期限内返回。期限内无法完成时中止恢复并返回 `ResumeError::Sdk(SdkError{kind: ErrorKind::Timeout, ..})`，不产生可继续的会话，之后可重新调用；`Timeout::ZERO` 表示不等待。SDK 不另设计时器，不承诺中断超期仍未返回的运行组件调用（写入调用方义务）。
- 推翻条件：出现要求从指定记录序号增量读取的判定场景。
- 实现记录：`History` 含 `records`（按 `seq` 升序）、`start`、`complete`；`RecordKind::{Submitted{disposition}, Outcome{settled}, InteractionResolved{request, resolution}}`；`probe_resume_forwards_timeout_and_timeout_creates_no_conversation` 检查期限原样转交与超时不创建会话。

### DQ9 错误分层与未知结果

- 候选：
  a. 所有失败返回字符串。
  b. `SdkError { kind: ErrorKind, message, code, correlation, detail, original_lost }`；结果内失败用 `Outcome::Failed{kind, reason}`；等待失去联系用 `Outcome::Unknown`；`WaitOutcome::Error` 只用于本地调用失败（选择）。
  c. 未知结果一律报告为失败。
- 来源对照：
  - Codex 错误映射 Transport/Server/Deserialize（S：Codex“4.”）：采用分层映射（S、需求 F08）。
  - DeepSeek Harness 失败分类与超时不取消（S：DeepSeek Harness“问题 3”）：采用超时不取消，映射为 `WaitOutcome::TimedOut`（S、需求 F08-S4）。
  - OpenCode `ClientError`（S：OpenCode“4.”）：调整——拆为调用失败的 `SdkError` 与工作失败的 `Outcome::Failed`（S、需求 F08）。
  - Claude Code 未知枚举与结果内 subtype（S：Claude Code“3.”“4.”）：采用未知归类为 `Outcome::Unknown`（S、需求 F08-S2）。
  - Pi Agent 失败 assistant 消息（S：Pi Agent“3.”）：拒绝以消息文本代替结构化失败（S、需求 F08-S1）。
- 候选比较（使用方代码）：
  - a：F08-S3 的 `err.kind == ErrorKind::Protocol`、`err.detail.as_deref() == Some("frame 3")` 无法实现（需求、D）。
  - b：`Outcome::Unknown { cause }` 与 `SdkError` 分层，调用方按类型分支（D，见 `app_caller_uses_sdk` F08 段）。
  - c：F08-S2 要求未知结果不被报告为确定失败（需求）。
- 选择：b。
- 拒绝理由：a 违反 F08“结构化错误保留处置信息与丢失标记”（需求）；c 违反 F08-S2“未知结果不被报告为确定失败”（需求）。
- 假设 A9：调用方按 `ErrorKind` 做有限分支，不需要跨语言统一错误码表；运行组件给出的错误码与关联标识按原样保存在 `SdkError.code` 与 `SdkError.correlation`，不丢失为 `detail` 纯文本（F08-S9）（A）。
- 后果与风险：`ErrorKind::{Startup, Transport, Protocol, Timeout, Cancelled, Unsupported, Closed, Replaced}`；`WaitOutcome::TimedOut` 不等于取消，工作继续；`code` 与 `correlation` 是保留的结构化字段，`detail` 是其余不透明文本，不承诺可解析；`original_lost` 为真时 `code` 与 `correlation` 不保证可用。
- 推翻条件：出现需要跨语言统一错误码表的判定场景。
- 实现记录：`SdkError::text_only` 置 `original_lost = true`；关闭时在途工作结算为 `Unknown`。

### DQ10 版本、能力与入口状态

- 候选：
  a. 只返回一个 semver 版本号，兼容性由调用方比较。
  b. 版本与能力分开查询；`Capabilities { reported, names, unknown }`；未报告时 `status()` 一律 `Unknown`；入口状态用 `EntryName` 与 `EntryStatus::{Stable, Experimental, Deprecated{replacement, usable}}`（选择）。
  c. 能力在启动时按固定清单校验，缺失即失败。
- 来源对照：
  - Claude Code 需同时记录 SDK 与 CLI 版本并 feature-detect `capabilities`（S：Claude Code“4.”）：采用版本与能力分开（S、需求 F09、C02）。
  - OpenCode `ServerInfo` version/capabilities 与实验/废弃标记（S：OpenCode“4.”）：采用入口状态三态（S、需求 F09-S4）。
  - Codex 可选字段与初始化能力（S：Codex“4.”）：调整——可选字段缺失用 `Unknown` 表达，不导致失败（S、需求 F09-S7）。
  - DeepSeek Harness 无版本协商（S：DeepSeek Harness“问题 4”）：拒绝无版本协商（S、需求 C02）。
  - Pi Agent 兼容资料缺口（S：Pi Agent“4.”）：来源无对应机制，仅作缺口记录。
- 候选比较（使用方代码）：
  - a：F09-S2 的 `capabilities().unknown` 与 F09-S7 的 `status("anything") == Unknown` 无法表达（需求、D）。
  - b：`client.capabilities().status("cancel")`、`client.entry_status(&ENTRY_CANCEL)` 直接查询（D）。
  - c：F09-S2 要求未知能力不导致失败（需求）。
- 选择：b。
- 拒绝理由：a 违反 C02（不得只依赖单一版本号）；c 使未知能力值导致失败，违反 F09-S2（需求）。
- 假设 A10：能力查询只作信息，调用时仍以返回的 `SdkError::Unsupported` 或拒绝为准（D）。
- 后果与风险：`EntryName::Other` 保留未知入口名，避免拼写错误静默得到 `Stable`；公开入口常量只有 `ENTRY_CANCEL`、`ENTRY_REPLACE`。
- 推翻条件：出现必须按能力版本范围协商的判定场景。
- 实现记录：`VersionInfo { sdk, engine: Option }`；`Capabilities.status(name)`。

### DQ11 配置、环境、扩展与诊断

- 候选：
  a. `ClientConfig` 用宽松的自由键值表，SDK 自行合并设置。
  b. 显式字段 + `ConfigSourceChoice::{Default, Explicit}`；`env: Option<BTreeMap<String, String>>` 替代默认环境；`EffectiveConfig` 返回来源与设置；扩展经 `ExtensionSpec` 声明，`ExtensionInfo` 报告加载或拒绝；`Diagnostics { tail, truncated, limit }` 按字符数有界（选择）。
  c. 配置只在开启日志时可见。
- 来源对照：
  - Claude Code 缺省加载用户/项目/本地设置，显式传空才关闭（S：Claude Code“4.”）：采用默认来源可见与显式关闭（S、需求 F01-S3/S4）。
  - DeepSeek Harness 显式 home/profile 与组合即信任边界（S：DeepSeek Harness“问题 4”）：采用 `TrustBoundary`（S、需求 C03）。
  - Pi Agent 扩展与进程同权限（S：Pi Agent“4.”）：调整——扩展状态经 `ExtensionInfo` 报告，不承诺沙箱（S、F10 边界）。
  - OpenCode 实例选择器不是授权隔离（S：OpenCode“4.”）：采用为信任边界说明（S）。
  - Codex 三层配置（S：Codex“4.”）：拒绝三层合并规则，本契约只要求来源可见与可关闭（D、需求 F01-S3）。
- 候选比较（使用方代码）：
  - a：F01-S3 的 `effective_config().sources` 与 F01-S4 的 `env.get("MODE")` 无法断言（需求、D）。
  - b：显式字段与构造器使 `ClientConfig::new()` 默认值可读（D）。
  - c：F10-S1 的 `diagnostics().truncated`/`tail` 不可程序化断言（需求）。
- 选择：b。
- 拒绝理由：a 让默认来源不可见，违反 C03 与 F01-S3、F01-S4（需求、约束）；c 违反 F10（需求）。
- 假设 A11：默认配置来源为运行组件报告的用户设置，来源名可出现在 `EffectiveConfig.sources` 中（A）。
- 后果与风险：未显式指定的来源不会不出现在生效配置中却被实际采用；诊断截断只标 `truncated`，不做脱敏承诺（F10 边界）。
- 推翻条件：出现需要按字段覆盖或合并顺序规则的判定场景。
- 实现记录：`with_*` 构造器保持 `ClientConfig::new()` 默认值可读；`ResponderChoice::{Host, None}`、`DeliveryPolicy::{ExplicitRequired, DefaultAfterCurrent}`、`single_shot`。

### DQ12 测试替身注入

- 候选：
  a. SDK 内置内存替身模式，通过配置开关启用。
  b. 运行组件经 `Engine` 注入，组合根选择真实实现或测试替身；`Client::test_support()` 报告是否提供公开替身及方式（选择）。
  c. 不提供注入点，只靠内部测试钩子。
- 来源对照：
  - Pi Agent `streamFn` 与内存 SessionManager（S：Pi Agent“5.”）：采用注入点（S、需求 N02）。
  - Codex app-server-client 内联模拟服务器（S：Codex“5.”）：采用以替身替换运行组件（S）。
  - Claude Code 无公开稳定替身（S：Claude Code“5.”）：拒绝只靠内部钩子（S、需求 N02-S3）。
  - DeepSeek Harness 测试替身未读；OpenCode 测试正文未取得：来源无对应。
- 候选比较（使用方代码）：
  - a：`Client::open_with(ClientConfig::new(), stub)` 在 a 下写成配置开关，但替身行为会进入公开契约，违反 N02 的边界（D、约束）。
  - b：使用方调用 `open_stub(ClientConfig::new())` 或 `Client::open_with(config, stub)` 一行，测试与生产走同一路径（D）。
  - c：N02-S3 的 `client.test_support()` 无法报告（需求）。
- 选择：b。
- 拒绝理由：a 把替身行为写入 SDK 契约，违反 N02“不把不稳定或内部接口当作测试替身承诺”；c 违反 F09-S7 与 N02-S3 的明确说明要求（需求）。
- 假设 A12：公开测试替身不随 SDK 分发，由验证与测试代码提供（A）。
- 后果与风险：替身在 `contract-verification` 中验证，不迁入目标 Crate；`TestSupport::{Available{how}, Unavailable{note}}`。
- 推翻条件：N02 要求 SDK 自带跨形态的模型流替身。
- 实现记录：`Client::open_with(config, engine)`；SDK 在 `Engine::open`、`resume` 时为会话传入回传入口。

### DQ13 持久记录读取

- 候选：
  a. 历史只返回记录数组。
  b. `History { records, start, complete }`；`start` 为运行组件实际采用的起点；记录序号 `Record.seq` 独立于 `Event.seq`；`RecordKind` 只含已结算事实（选择）。
  c. 历史与事件流共用同一序号空间。
- 来源对照：
  - OpenCode volatile 流与 durable log 分开（S：OpenCode“3.”）：采用两者分开（S、需求 F04-S3）。
  - Claude Code 消息流与 transcript 分开（S：Claude Code“3.”“6.”）：采用（S）。
  - DeepSeek Harness 持久 inbox/回执（S：DeepSeek Harness“问题 3”）：调整——只返回 `Submitted`/`Outcome`/`InteractionResolved` 已结算事实（S、需求 F04）。
  - Pi Agent `message_end` 先于持久化（S：Pi Agent“3.”）：采用持久标记与历史读取分开（S）。
  - Codex 持久会话目录 `~/.codex/sessions`、TypeScript 持久历史，以及 Core `Event.id` 是关联字段而非持久游标（S：Codex“TypeScript 持久历史”“Rust 会话”“Core Event.id”）：采用持久历史独立于内存句柄（S、需求 F07）；拒绝以事件 ID 作为历史序号或游标（S、需求 F04-S3）。
  - 其它来源无对应。
- 候选比较（使用方代码）：
  - a：F04-S3 的 `history.start == HistoryStart::After { seq: 2 }` 无处放（需求、D）。
  - b：`History { records, start, complete }`，`conversation.history()` 直接返回（D）。
  - c：实时事件缺失或重连时序号无法一致对应（D、需求 F04-S6）。
- 选择：b。
- 拒绝理由：a 无法满足 F04-S3“读取结果带起点”（需求）；c 在实时事件缺失或重连时无法一致对应（D）。
- 假设 A13：运行组件能从持久存储重建按 `seq` 升序的记录并报告实际起点（A）。
- 后果与风险：被拒绝的输入不产生历史记录；`complete` 标明历史是否完整。
- 推翻条件：需求要求按事件序号查询历史记录。
- 实现记录：`HistoryError::{Unavailable, Invalidated, Sdk}`。

### DQ14 并行工作在同一会话上的记录、等待与取消

- 候选：
  a. `NewWork` 另建一个会话：调用方改用 `Client::create_conversation`，本次提交属于另一个会话。
  b. `NewWork` 留在同一会话：共享标识、事件流、历史与取消范围，按 `input` 关联区分；事件流交错但公开序号连续；`wait`/`outcome` 按各自 `Submission` 取结果（选择）。
- 来源对照：
  - Codex 并发输入 `Started`/`Steered` 共享同一 Turn（S：Codex“3.”“4.”）：采用并发输入留在同一对象内的结构（S、需求 F03）；拒绝以 `Steered` 作为公开处置名（见 DQ3）。
  - Pi Agent 低层同一 Agent 只有单个活动 run（S：Pi Agent“3.”）：拒绝把单活动作为契约限制（D、需求 F03-S5）；运行组件若不能并行，按能力不支持拒绝 `NewWork`（D）。
  - OpenCode、DeepSeek Harness 无“同一会话内并行独立工作”的对应做法（S：各来源笔记）：来源无对应，候选 b 由 F03-S5 推出（D）。
- 候选比较（使用方代码）：
  - a：F03-S5 要求向同一会话提交补充输入，提交的输入标识与事件应属于原会话；另建会话后原会话的事件流看不到这次补充工作，与 F03-S1 的“以补充输入提交”判定不一致（需求、D）。
  - b：`conversation.submit(..., Delivery::NewWork)` 返回的 `Submission` 仍在原会话，`conversation.outcome(&sub.input_id)` 与本会话订阅都能看到它；并行事件共用序号但在 `input` 上可区分（D、F04-S1）。
- 选择：b。
- 拒绝理由：a 改变提交目标会话，违反 F03 的前提（需求）。
- 假设 A14：调用方能按 `input` 关联分离同一订阅中交错的事件；重叠工作的结果可能标为 `Attribution::Ambiguous`（A）。
- 后果与风险：并行工作增加同一会话内的在途工作数；`CancelScope::Conversation` 的取消覆盖该会话内全部在途工作；历史记录仍按记录序号排列，每条记录带 `input`。运行组件不支持并行时以 `Rejected{kind: Unsupported, reason}` 拒绝（原因说明不支持的语义）。
- 推翻条件：出现要求并行工作各自独立事件流或独立取消范围的判定场景。
- 实现记录：`Delivery::NewWork` 直接转发给运行组件；最简替身按 `EffectiveDelivery::NewWork` 报告 `Started`，在途输入各自等待结果。

## 领域模型与对外契约

### 领域对象与命名依据

每个对象写明存在理由、去掉或合并后的后果、身份与生命周期、关系与命名依据。来源项目只作参考（领域对象的要求见 `docs/WORKFLOW.md`“领域模型”）。

| 对象 | 存在理由 | 必要性（去掉或合并会怎样） | 身份与生命周期 | 与其他对象的关系 | 名称依据 |
| --- | --- | --- | --- | --- | --- |
| `Client` | 调用方使用 SDK 的入口：持有配置、连接运行组件、管理其生命周期并回答“生效的是什么” | 没有它，配置与运行组件无处安放，关闭没有完成点（F01、F06-S3、N03） | 调用方创建；`Ready` 后进入 `Failed` 或 `Closed` 终态；关闭释放全部会话 | 一个 `Client` 持有 0..多个 `Conversation` 与注入的 `Engine`；创建并关闭它们 | 入口对象，组装 SDK 的调用入口 |
| `Conversation` | 调用方持有的一段持续对话：标识稳定，可连续提交、订阅、读历史、取消、回复、替换 | 合并进 `Client` 则多个会话无法分开（F02-S3、F06-S1）；退化为字符串则句柄义务散落给调用方（DQ1 a） | 标识由 SDK 签发，在句柄存续期间不变；调用方自己 `replace` 时旧句柄进入 `Replaced`，入口关闭进入 `Closed`，运行组件退出进入 `Terminated`。运行组件内部更换承接它的会话实例不改变句柄、标识、状态与订阅 | 由 `Client` 创建，每个会话可创建 0..多个 `Subscription`，每次提交产生一个 `Submission`；在 SDK 内部对应一个 `ConversationChannel`（一对一），不直接引用运行组件的内部会话实例 | 它表示调用方可见的一段对话，不是运行组件内部的会话实例；用 `Conversation` 与内部“会话实例”分开 |
| `Subscription` | 观察与记录方订阅事件的句柄：可以单独结束和查询状态 | 没有它，结束订阅只能关整个会话或入口（F06-S5） | 经 `Conversation::subscribe` 创建；`Active` 后进入 `Ended` 或 `Failed`；替换、关闭、溢出、截断、断开或主动关闭时结束 | 属于创建它的 `Conversation`（一个会话可有多个），不经其他会话共享；每个订阅持有一个调用方实现的 `EventObserver`，条目按序交给它 | 订阅这一动作的产物，名称即它做什么 |
| `Submission` | 一次提交的回执：把提交与它之后的等待、结果对应起来 | 只返回输入标识与处置散在两个位置（F02、F03） | 每次 `submit` 产生一次，包含 `input_id` 与 `Disposition`；本身不持有状态，结果经 `wait`/`outcome` 读取 | `Conversation::submit` 的返回值，引用本次输入的 `input_id`；结果经同一 `Conversation` 的 `wait`/`outcome` 读取 | 一次提交的凭证 |
| `Input` | 调用方提交的内容：文本或命令 | 文本与命令缺少共同类型，命令身份在结果中无法保留（F02-S5） | 调用方构造，随提交传入；值类型 | 由调用方构造后随 `submit` 传入，不被会话持有；其标识出现在 `Submission`、`Event`、`Record` 中 | 输入内容本身 |
| `Engine` | SDK 驱动的 Agent 运行一侧：整体启停、自述、会话通道的开通与恢复 | 没有注入点则无法替换运行组件或测试替身（N02、N01） | 组合根创建，SDK 持有；`start` 成功后可用，`shutdown` 结束；`describe` 在启动失败后仍可调用 | 由组合根创建、SDK 的 `Client` 持有一个；每次 `open`、`resume` 或 `replace` 产生一个 `ConversationChannel` | 承担“运行 Agent 的引擎”这一能力；由使用方（SDK）定义、外部实现。不叫 Port，名称说能力不说架构位置 |
| `ConversationChannel` | 运行组件一侧承接一个调用方会话的通道 | 把会话操作放回 `Engine` 则每个方法都要带会话标识，SDK 的内部标识泄露给实现者，职责也混杂（DQ2 a） | 由 `Engine::open`、`resume` 或上一通道的 `replace` 产生，与调用方会话一一对应；调用方替换会话后旧通道不再使用。运行组件内部用哪个会话实例承接由通道负责，不在类型上出现 | 与一个 `Conversation` 一一对应；由 `Engine` 产生，由 SDK 内部持有，不交给调用方；运行时对应运行组件的一个内部会话实例（具体实例对调用方不可见） | 它是一个会话的通道，名称说它承接的对象 |
| `EngineDescription` | `Engine::describe` 一次返回的一组只读事实：版本、能力、生效配置、扩展、工具、信任边界、取消范围、入口状态、测试支持、诊断 | 逐项查询会把提供方接口变成查询方法的集合，且要求实现者在任何时刻都能分项回答（DQ2 a） | 每次查询由运行组件生成的值类型，不持久化 | `Engine::describe` 的返回值，`Client` 查询时读取其中的字段，不长期持有 | 对运行组件自述的完整描述 |
| `SubscriptionStatus`、`ClientState`、`ConversationState` | 三个不同对象的生命周期状态 | 合并成一个状态会把入口、会话、订阅的终态混在一起（F06、N03、F07-S4） | 各自属于对应对象，只读查询 | 各自描述对应对象（`Subscription`、`Client`、`Conversation`）的状态 | 名称以对象开头，说明是哪个对象的状态 |
| `Disposition`、`Attribution`、`SettledOutcome` | 提交处置、结果归属与结算结果的公共表示 | 事件、等待与历史各用一套表示会不一致（F02-S2、F02-S6、F04） | 值类型，随返回、事件与记录出现 | 值，随 `Submission`、`Event`、`Record`、`History` 出现 | 各自的语义名；`Waiting` 表示等当前工作结束，`AfterCurrent`/`IntoCurrent`/`NewWork` 表示对当前工作的效果 |
| `InteractionRequest`、`Reply`、`ReplyResult`、`Resolution` | 交互请求从发出到回复再到结局的四个阶段 | 缺一则请求无法回复、回复无法区分有效与迟到、自动裁决无法表达（F05） | 请求由运行组件发出，回复由调用方给出，结局进入事件与历史 | `InteractionRequest` 由运行组件产生、出现在 `Event` 与 `Record` 中；`Reply` 由调用方经 `respond` 传入，`ReplyResult` 返回给调用方，`Resolution` 进入结果事件与记录 | 各阶段的名字 |
| `Event`、`StreamItem`、`StreamSignal`、`EventObserver` | 实时事件、订阅收到的条目、事件流的可靠性信号与接收它们的观察者 trait | 事件与信号混为一个类型时调用方要按字段猜（F04）；没有观察者 trait 时调用方只能写闭包，不能为有状态的观察业务命名实现（DQ5 候选 i） | `Event`/`StreamItem`/`StreamSignal` 是值类型，随订阅送达；`EventObserver` 由调用方实现，随 `subscribe` 传入并随订阅存续 | `Event` 由 SDK 构造，经 `EventObserver::on_item` 送达；`StreamItem` 包一个 `Event` 或 `StreamSignal`；观察者由 `Conversation::subscribe` 接收 | 名称说它观察事件，是能力承担者 |
| `History`、`Record`、`HistoryStart` | 持久记录读取结果与其起点 | 历史与实时事件共用序号空间会在缺失或重连时错位（DQ13 c） | 值类型，运行组件按持久存储重建 | `History` 由 `Conversation::history` 返回，属于该 `Conversation`，内含 0..多个 `Record` | 内容是已结算事实的记录 |
| `RawEvent`、`RawEventKind`、`RawSignal`、`RawEventSink` | 运行组件产生的事实经回传入口进入 SDK 的原始形态 | 运行组件直接产生公开事件就要各自实现编号、过滤与校验（DQ2 a） | 运行组件经该会话的 `RawEventSink` 送达 SDK；序号是运行组件自己的会话内序号 | 由具体 `ConversationChannel` 经对应的 `RawEventSink` 交给 SDK；每个通道一个回传入口 | “raw”标明未经 SDK 加工的原始事实 |
| 错误类型（`SdkError`、`ResumeError`、`HistoryError` 等） | 按调用方向与可处置性分层的失败结果 | 全用字符串无法分支（F08） | 值类型 | 作为对应操作的返回值，不存储 | 各自场景 |

边界内外同词不同义的两组对象：

- **会话**：`Conversation` 是调用方会话，身份是 SDK 签发的 `ConversationId`，生命周期由调用方与入口决定。运行组件内部的“会话实例”（会话组件的对象）有自己的身份和生命周期，可以在压缩、内部重启或缓存替换时更换；它的标识不出现在公开类型里，也不传给调用方。对应关系：一个 `Conversation` 在任一时刻由运行组件里的一个会话实例承接，切换实例时调用方无感知。`ConversationChannel` 是两者之间的通道，运行组件把内部实例的变化藏在通道后面。
- **描述与查询**：`EngineDescription` 是运行组件在某次 `describe` 时的自述，`Capabilities`、`EffectiveConfig` 等是它的字段；`VersionInfo` 是 SDK 加上运行组件版本后交给调用方的查询结果。它们是值，不是运行组件的对象。

### 对外操作

`Client`：`open_with`、`state`、`failure`、`effective_config`、`version`、`capabilities`、`cancel_scope`、`create_conversation`、`resume_conversation`、`extensions`、`effective_tools`、`trust_boundary`、`diagnostics`、`test_support`、`entry_status`、`close`、`respond`。

`Conversation`：`id`、`state`、`submit`、`wait`、`outcome`、`subscribe`、`history`、`cancel`、`respond`、`replace`。

`Subscription`：`close`、`status`。

### 公开类型

| 类型 | 用途 | 需求 |
| --- | --- | --- |
| `ClientConfig`、`ConfigSourceChoice`、`StorageChoice`、`ResponderChoice`、`DeliveryPolicy`、`ExtensionSpec` | 创建入口时的配置 | F01、F03、F04、F05、F09、F10 |
| `ClientState`、`OpenFailureKind`、`Failure`、`EffectiveConfig`、`ConfigSourceInfo`、`VersionInfo`、`Capabilities`、`CapabilityStatus`、`CancelScope`、`ExtensionState`、`ExtensionInfo`、`TrustBoundary`、`Diagnostics`、`CloseOutcome` | 入口状态与查询结果 | F01、F06、F09、F10 |
| `ErrorKind`、`SdkError`、`ResumeError`、`HistoryError` | 错误分层与失败结果 | F07、F08、F09 |
| `Input`、`Delivery`、`EffectiveDelivery`、`RejectedKind`、`Disposition`、`Submission` | 提交与处置 | F02、F03 |
| `CompletionKind`、`OutcomeFailure`、`Outcome`、`Attribution`、`SettledOutcome`、`WaitOutcome`、`Timeout` | 结果、归属与等待 | F02、F03、F06、F08 |
| `FormField`、`RequestKind`、`InteractionRequest`、`Reply`、`ReplyResult`、`AutoBasis`、`Resolution` | 交互请求与回复 | F05、F08 |
| `ConversationState`、`EventKind`、`Event`、`CloseReason`、`StreamSignal`、`StreamItem`、`SubscriptionStatus`、`EventObserver` | 事件、订阅与状态 | F02、F04、F05、F06、N03 |
| `HistoryStart`、`RecordKind`、`Record`、`History` | 持久记录 | F04、F07 |
| `CancelOutcome`、`EntryName`、`EntryStatus`、`TestSupport` | 取消与入口查询 | F06、F09、N02 |
| `EngineDescription`、`CancelAck`、`RawEventKind`、`RawSignal`、`RawKind`、`RawEvent`、`RawEventSink`、`Engine`、`ConversationChannel` | 提供方接口 | 全部形态（N01） |

`ConversationId`、`InputId`、`RequestId` 是字符串别名；`ConversationId` 由 SDK 签发，运行组件内部会话实例的标识不在公开类型中出现。`EventObserver` 是调用方实现、SDK 调用的 trait，`impl EventObserver` 也接受闭包。

### 状态与终态

- `ClientState`：`Ready → Failed`（启动失败，不再有会话）、`Ready → Closed`（关闭）。`Failed` 与 `Closed` 都是终态；失败的入口仍可查询。`close(grace)` 无论返回 `Completed`、`TimedOut` 还是 `PartialFailure`，入口都进入并保持 `Closed`。
- `ConversationState`：`Ready → Terminated`（运行组件退出，由 `StateChanged` 事件报告 `ConversationState::Terminated`）、`Ready → Replaced`（调用方自己替换）、`Ready → Closed`（入口关闭）。`Replaced` 与 `Closed` 使该句柄失效，`Terminated` 仍可订阅但不再收到新事件。运行组件内部更换会话实例不改变这个状态，调用方持有的句柄持续有效（C01）。
- `SubscriptionStatus`：`Active → Ended{reason}`（订阅结束、客户端关闭、替换、溢出、截断、连接丢失）、`Active → Failed{reason}`（观察者的 `on_item` 返回错误，工作不受影响）。
- `Outcome` 终态：`Succeeded`、`Failed`、`Cancelled { reason }`、`Interrupted`、`Unknown`。`Cancelled` 是调用方请求取消后的终止（取消被接受后优雅停止或超期强制停止确认时），带原因；`Interrupted` 只出现在恢复后的历史中，表示非请求原因未完成的工作。

### 关键流程

1. 打开：`Client::open_with(config, engine)` → SDK 调 `Engine::start` → `state()` 为 `Ready` 或 `Failed { failure }`。查询类操作经 `Engine::describe` 读取。
2. 创建会话：`Client::create_conversation` → SDK 签发 `ConversationId` 与回传入口 → `Engine::open(conversation, events)` → `Conversation { id }`。
3. 提交：`Conversation::submit(input, delivery)` → SDK 归一化 `Unspecified` → 该会话通道的 `submit(input_id, input, delivery)` → 得到 `Disposition` → SDK 自身拒绝时不产生事件，运行组件受理或拒绝时产生带该处置的 `Submitted{disposition}` 事件（`durable: false`） → 返回 `Submission`。
4. 执行与观察：运行组件经该会话的回传入口送 `RawEvent`（`RawKind::Event{seq, kind}` 或 `RawKind::Signal`） → SDK 分配公开序号、覆盖关联、换算信号 → 订阅的观察者 `on_item` 收到 `StreamItem`。结果事件与 `wait`/`outcome` 共用 `SettledOutcome`。同一会话内并行工作的契约事件交错进入同一订阅，按 `input` 区分。运行组件内部更换会话实例时这条链路不变。
5. 交互：`InteractionRequested` 事件 → 审批与回答方调 `respond` → SDK 校验格式 → 会话通道的 `respond` → `ReplyResult`；结局以 `InteractionResolved` 事件或历史记录出现。
6. 取消：`Conversation::cancel(grace)` → 会话通道的 `cancel(grace)` → `CancelOutcome` 或 `SdkError`；被接受的工作在 `grace` 内到达安全点收尾，超期由运行组件强制停止，最终结算为 `Cancelled { reason }`（强制停止无法确认时为 `Unknown`）。
7. 替换：`Conversation::replace` → SDK 签发接替会话的标识与回传入口 → 旧通道的 `replace(successor, events)` 返回接替通道 → 新 `Conversation`；旧句柄与旧订阅失效。
8. 恢复：`Client::resume_conversation(id, timeout)` → 入口内已在使用的同一会话返回 `Occupied` → `Engine::resume(conversation, events, timeout)` → `Conversation { id }`；同步完成，超时返回 `ResumeError::Sdk(ErrorKind::Timeout)` 且不创建会话；历史可读，工作不续跑。
9. 关闭：`Client::close(grace)` → 入口进入 `Closed`、结算在途工作为 `Unknown`、结束全部订阅 → `Engine::shutdown(grace)` → `CloseOutcome`；`Completed`、`TimedOut` 或 `PartialFailure` 下入口都保持 `Closed`，重复调用返回同一结果。

### 不变量

- 公开事件序号在会话内连续递增，含 `Submitted`，不跳号；`Duplicate.seq` 是公开序号，未映射或先于事件到达时丢弃，不产生信号。
- SDK 自身拒绝的提交不产生 `Submitted` 事件；被拒绝的输入没有结果，也没有历史记录。
- 实时事件的 `durable` 仅在对应记录已确认持久化时为 `true`；`Submitted` 恒为 `false`。
- 关闭后的入口不产生新事件、不接受新提交，迟到事件与迟到回复被忽略；`close` 的三种结局下入口都保持 `Closed`，重复关闭返回同一报告。
- 订阅结束只影响该订阅。
- 无效回复不消耗待答请求；通过校验的回复消耗请求。
- 调用方会话的标识由 SDK 签发且在句柄存续期间不变；运行组件内部会话实例的更换不改变调用方句柄、状态、订阅或事件序号（C01）。
- 事件只经所属会话的回传入口进入 SDK，运行组件不能把事件送到别的会话上。
- 同一会话内的并行工作（`NewWork`）共用一条事件流与公开序号；事件靠 `input` 关联区分，序号按送达顺序连续。
- 取消被接受后，受影响工作在 `grace` 内优雅收尾，超期必须被强制停止；取消请求本身不当作工作已完成。
- 空闲时提交 `AfterCurrent`、`IntoCurrent` 或 `NewWork` 都按普通提交处置为 `Started{Normal}`；`Waiting` 只在会话运行中出现。
- 观察者的 `on_item` 在触发送达的线程上同步、串行调用；同一订阅不会并发调用同一个观察者。

### 模块边界

- `contract.rs`：公开类型、公开对象、提供方接口 `Engine` 与 `ConversationChannel`。
- 目标 Crate 内部如何分层、锁与等待如何实现不在本设计内；最简实现只用于验证契约，不迁入目标 Crate。
- 依赖方向：调用方依赖公开契约；SDK 依赖 `Engine` 与 `ConversationChannel`，不依赖具体运行组件、传输或存储实现；符合架构红线“能力 Crate 不依赖 Runtime”“Consumer 依赖能力契约，Composition Root 负责选择具体实现”。

### 配置

`ClientConfig::new()` 给出默认值：无显式程序与工作目录、默认配置来源、缺省环境、`StorageChoice::None`、`ResponderChoice::Host`、`DeliveryPolicy::DefaultAfterCurrent`、非单次会话、诊断上限 64 字符、无扩展。每个字段有对应 `with_*` 构造器。

## 契约走查

### 对外操作

| 操作 | 角色与目的 | 名称性质 |
| --- | --- | --- |
| `Client::open_with` | 应用调用方创建入口；组合根选择运行组件 | 使用方动作 |
| `Client::state`/`failure` | 应用调用方看入口是否可用及失败原因 | 使用方状态 |
| `Client::effective_config`/`effective_tools`/`extensions`/`trust_boundary`/`version`/`capabilities`/`cancel_scope`/`diagnostics`/`test_support`/`entry_status` | 应用调用方、观察与记录方、扩展提供方查询生效集合与状态 | 查询 |
| `Client::create_conversation`/`resume_conversation` | 应用调用方得到会话句柄 | 使用方动作 |
| `Conversation::replace` | 应用调用方替换会话，得到接替会话的句柄 | 使用方动作 |
| `Client::close(grace)` | 应用调用方关闭入口并给出关闭期限 | 使用方动作 |
| `Client::respond`/`Conversation::respond` | 审批与回答方回复请求；两入口便于仅持标识时使用 | 使用方动作 |
| `Conversation::submit` | 应用调用方提交输入 | 使用方动作 |
| `Conversation::wait`/`outcome` | 应用调用方等待或读取结果 | 使用方动作 |
| `Conversation::subscribe`、`Subscription::close`/`status` | 观察与记录方以自己实现的 `EventObserver` 订阅、结束、查看状态 | 使用方动作 |
| `Conversation::history` | 观察与记录方读取持久记录 | 使用方动作 |
| `Conversation::cancel` | 应用调用方取消当前工作并给出优雅期限 | 使用方动作 |
| `Conversation::id` | 应用调用方、审批与回答方（`Client::respond` 需要会话标识）读取会话标识 | 使用方状态 |
| `Conversation::state` | 应用调用方查看会话是否可继续提交（`Ready`）或已失效 | 使用方状态 |

### 返回值、错误与枚举变体

| 类型 | 产生路径 | 调用方处置 |
| --- | --- | --- |
| `Disposition::Started{delivery}` | 运行组件接受并开始；空闲普通提交、并入当前工作、新开工作 | 记录生效语义，继续等待结果 |
| `Disposition::Waiting` | 运行组件接受为“当前工作结束后执行”，或策略默认如此 | 等待当前工作结束后的结果 |
| `Disposition::Rejected{kind, reason}` | SDK 或运行组件拒绝；`kind` 指明类别 | 按类别改正（如换入口、显式语义）或停止等待 |
| `WaitOutcome::Completed` | 收到结果事件或已结算 | 读取 `Outcome` 与归属 |
| `WaitOutcome::TimedOut` | 本地等待超过期限 | 工作未被取消，可稍后再等或取消 |
| `WaitOutcome::NotAccepted` | 输入被拒绝 | 不需要等待结果 |
| `WaitOutcome::Error` | 本地调用失败 | 按 `SdkError` 处置 |
| `Outcome::{Succeeded, Failed, Cancelled{reason}, Interrupted, Unknown}` | 运行组件或 SDK 结算 | 成功读取完成类型；失败读取原因；`Cancelled` 读取取消原因且不当作失败；`Unknown` 不当作失败且不重试 |
| `ReplyResult::{Accepted, Invalid, Ignored}` | SDK 校验与运行组件回执 | `Invalid` 改正后重发；`Ignored` 不再重发；`Accepted` 结束 |
| `Resolution::{Auto, Answered, Cancelled, TimedOut}` | 事件或历史中的结局 | 观察与记录方判定请求去向；`Answered{Deny}` 是拒绝 |
| `StreamSignal::{Duplicate, Late, Gap, Overflow, Truncated, Closed}` | 运行组件信号换算或 SDK 生成 | 判断事件流不完整；溢出/截断/关闭后订阅终止 |
| `EventObserver::on_item` 返回 `Err` | 观察者实现 | 订阅进入 `Failed`；工作不受影响；`on_item` 在触发送达的线程上同步、串行调用，调用期间不得重入同一入口或获取触发线程已持有的调用方锁 |
| `CloseReason` | 订阅终止或信号 | 区分主动、替换、关闭、溢出、截断、断开 |
| `CloseOutcome::{Completed, TimedOut, PartialFailure}` | `close(grace)` | 完成；`TimedOut` 表示期限到达强制停止、清理未确认；`PartialFailure.pending` 是运行组件给出的未完成项标识，只用于记录与排查；三种结局下入口都保持 `Closed` |
| `CancelOutcome::{Accepted{scope}, Rejected{reason}}` | `cancel(grace)` | `Accepted` 按范围预期受影响会话与工作，期限内优雅收尾、超期强制停止；`Rejected` 读取原因 |
| `SdkError{kind, message, code, correlation, detail, original_lost}` | 公开方法失败 | 按 `ErrorKind` 分层；`code` 与 `correlation` 保留结构化错误码与关联标识；`original_lost` 时不当完整结构化错误 |
| `ResumeError` | `resume_conversation(id, timeout)` | 区分不存在、损坏、占用、不支持、其他；超时为 `Sdk(SdkError{kind: Timeout})`，不创建会话 |
| `HistoryError` | `history` | `Unavailable` 标明无存储；`Invalidated` 换新句柄；其余按 `SdkError` |

枚举变体与产生路径：

| 类型与变体 | 产生路径 | 调用方处置 |
| --- | --- | --- |
| `ConfigSourceChoice::{Default, Explicit}` | 调用方构造 `ClientConfig` | `Default` 由运行组件按默认来源加载；`Explicit` 只使用显式给出的来源 |
| `StorageChoice::{Durable, Memory, None}` | 调用方构造 `ClientConfig` | 决定 `history()` 可用性与跨恢复持久性 |
| `ResponderChoice::{Host, None}` | 调用方构造 `ClientConfig` | `None` 时请求不转交，按自动裁决处理 |
| `DeliveryPolicy::{ExplicitRequired, DefaultAfterCurrent}` | 调用方构造 `ClientConfig` | 运行中 `Unspecified` 被拒绝或默认在当前工作结束后执行 |
| `ClientState::{Ready, Failed, Closed}` | `open_with` 后 `Ready` 或 `Failed`；`close(grace)` 后 `Closed`（三种 `CloseOutcome` 都是）；启动失败后 `close` 保持 `Failed` | 使用前检查；`Failed` 读取 `failure()`；`Closed` 不再提交 |
| `OpenFailureKind::{Startup, Configuration}` | 运行组件 `start` 失败时进入 `ClientState::Failed` 的 `Failure.kind` | 区分无法启动与配置冲突，改写配置或停止 |
| `CapabilityStatus::{Supported, Unsupported, Unknown}` | `Capabilities::status(name)`；未报告时一律 `Unknown` | 只作信息；实际调用仍以返回值为准 |
| `CancelScope::{Conversation, Client}` | `client.cancel_scope()` 查询；`CancelOutcome::Accepted{scope}` 回报 | 按范围预期受影响会话 |
| `ExtensionState::{Loaded, Failed, Rejected}` | 运行组件 `extensions()` 报告 | `Loaded` 可用；`Failed`（加载失败）与 `Rejected`（被拒绝）读取原因并修正声明或依赖，不回退到未声明的组合 |
| `CloseOutcome::{Completed, TimedOut, PartialFailure}` | `client.close(grace)` | `Completed` 期限内完成；`TimedOut` 期限到达强制停止、清理未确认；`PartialFailure` 期限内返回但 `pending` 列出未清理项；入口均保持 `Closed`，重复调用返回同一结果 |
| `ErrorKind::{Startup, Transport, Protocol, Timeout, Cancelled, Unsupported, Closed, Replaced}` | 公开方法失败时进入 `SdkError.kind`；`Unsupported` 用于入口废弃不可用或能力不支持；`Replaced`/`Closed` 用于失效句柄 | 按类别分支；`original_lost` 为真时不当完整结构化错误 |
| `ResumeError::{NotFound, Corrupted, Occupied, Unsupported, Sdk}` | `resume_conversation(id, timeout)` 失败；超时为 `Sdk` 且 `kind == Timeout` | 换键、修复存储、等待释放、延长期限重试或按 `SdkError`；失败不创建会话 |
| `HistoryError::{Unavailable, Invalidated, Sdk}` | `history()` 失败 | 无存储、换新句柄或按 `SdkError` |
| `Input::{Text, Command}` | 调用方构造 `Conversation::submit` 参数 | SDK 传给运行组件；结果保留命令身份 |
| `Delivery::{Unspecified, AfterCurrent, IntoCurrent, NewWork}` | 调用方构造 `Conversation::submit` 参数；运行中 `AfterCurrent` 等当前工作结束、`IntoCurrent` 并入当前工作、`NewWork` 同一会话内另起独立工作（不新建会话）；空闲时都按普通提交执行 | 由 `Disposition` 回报实际处置；空闲时为 `Started{Normal}` |
| `EffectiveDelivery::{Normal, IntoCurrent, NewWork}` | `Disposition::Started{delivery}` 与 `RecordKind::Submitted` | 读取生效语义；不含等待（`Waiting` 本身表示等当前工作结束） |
| `RejectedKind::{Closed, StartupFailed, ConversationInactive, SingleShot, DeliveryRequired, Engine, Unsupported}` | `Disposition::Rejected{kind}`：前五类由 SDK 判定，`Engine` 与 `Unsupported`（补充语义不支持）由运行组件拒绝 | 按类别改正或停止等待 |
| `Disposition::{Started, Waiting, Rejected}` | `Conversation::submit` 返回 | 决定等待结果、等当前工作结束后再等、或停止 |
| `CompletionKind::{Input, Command}` | `Outcome::Succeeded` 载荷；`Input.inserted` 列出并入当前执行的输入 | 读取完成类型与命令身份 |
| `OutcomeFailure::{Error, Denied, TimedOut}` | `Outcome::Failed{kind}` 载荷 | 区分内部错误、拒绝、超时 |
| `Outcome::{Succeeded, Failed, Cancelled{reason}, Interrupted, Unknown}` | 运行组件事件结算、关闭时结算为 `Unknown`、历史恢复中保留 `Interrupted`；`Cancelled` 带原因，来自取消请求被接受后的收尾或强制停止，`Interrupted` 是非请求原因未完成 | 读取终态；`Cancelled` 不当作失败；`Unknown` 不当作失败 |
| `Attribution::{Own, Ambiguous}` | `SettledOutcome.attribution`，由运行组件或 SDK 标明 | 重叠工作时按歧义处理 |
| `WaitOutcome::{Completed, TimedOut, NotAccepted, Error}` | `Conversation::wait` | 读取结果、继续等待、停止或按 `SdkError` 处置 |
| `RequestKind::{Approval, Question, Form}` | `InteractionRequest.kind` | 按类型呈现给用户并构造 `Reply`；无效请求不经此类型到达回复方，由 `InvalidInteractionRequest` 结算为错误结果（F05-S9） |
| `Reply::{Approve, Deny, Answer, Form, Cancel}` | 调用方构造 `respond` 参数 | 传回运行组件；`Cancel` 的结局是 `Answered{Cancel}` |
| `ReplyResult::{Accepted, Invalid, Ignored}` | `respond` 返回 | 接受结束；`Invalid` 改正重发；`Ignored` 不再重发 |
| `AutoBasis::{Rule, Policy, Unattended}` | `Resolution::Auto{basis}` | 观察与记录方了解自动裁决依据 |
| `Resolution::{Auto, Answered, Cancelled, TimedOut}` | `InteractionResolved` 事件与历史记录 | 判定请求去向；未经回复终止用 `Cancelled` |
| `ConversationState::{Ready, Terminated, Replaced, Closed}` | `Conversation::state()`：`StateChanged` 事件报告 `ConversationState::Terminated`、调用方 `replace`、入口 `close`；运行组件内部更换会话实例不改变它 | 非 `Ready` 时不再提交；`Replaced`/`Closed` 换新句柄；内部实例更换后继续用原句柄 |
| `EventKind::{Submitted, Started, Progress, InteractionRequested, InteractionResolved, Outcome, StateChanged}` | `Submitted` 由 SDK 生成；其余来自运行组件事件 | 观察与记录方按种类读取关联与载荷 |
| `CloseReason::{SubscriptionEnded, ClientClosed, Replaced, Overflow, Truncated, ConnectionLost}` | `StreamSignal::Closed{reason}` 与 `SubscriptionStatus::Ended{reason}` | 区分主动结束与被动终止 |
| `StreamSignal::{Duplicate, Late, Gap, Overflow, Truncated, Closed}` | 运行组件信号经 SDK 换算或 SDK 生成；`Closed` 终止订阅 | 判断事件流不完整；溢出/截断/关闭后订阅终止 |
| `StreamItem::{Event, Signal}` | `EventObserver::on_item` 参数 | 按变体读取事件或信号 |
| `SubscriptionStatus::{Active, Ended, Failed}` | `Subscription::status()` | 读取订阅是否可用与原因 |
| `HistoryStart::{Beginning, After}` | 运行组件在 `History.start` 中给出 | 调用方只读，不传起点 |
| `RecordKind::{Submitted, Outcome, InteractionResolved}` | 运行组件持久历史 | 观察与记录方重建已结算事实 |
| `CancelOutcome::{Accepted, Rejected}` | `Conversation::cancel(grace)` | 接受按范围预期并等待最终取消结果；拒绝读取原因 |
| `EntryName::{Cancel, Replace, Other}` | 调用方构造查询参数；常量 `ENTRY_CANCEL`、`ENTRY_REPLACE`；未知名用 `Other` | 查询入口状态；拼写错误不静默得到 `Stable` |
| `EntryStatus::{Stable, Experimental, Deprecated}` | `Client::entry_status` 与运行组件入口状态 | `Deprecated{usable:false, replacement}` 时改用替代入口；`usable:true` 仍可用 |
| `TestSupport::{Available, Unavailable}` | `Client::test_support()` | 了解是否提供公开替身及方式 |
| `RawEventKind::{Started, Progress, InteractionRequested, InteractionResolved, InvalidInteractionRequest, Outcome, StateChanged}` | 运行组件经 sink 送原始事件（不含 `Submitted`）；`InvalidInteractionRequest{request, reason}` 报告工作发出的无效交互请求 | SDK 转发为公开事件；无效请求不登记为待答，关联输入结算为 `Outcome::Failed{kind: Error, reason}`（F05-S9） |
| `RawSignal::{Duplicate, Late, Gap, Overflow, Truncated, Closed}` | 运行组件经 sink 送原始信号 | SDK 换算为 `StreamSignal` |
| `RawKind::{Event, Signal}` | `RawEvent.kind` | SDK 分流处理 |

### 公开类型

| 类型 | 构造方 | 读取方 | 是否需要持久化重建 |
| --- | --- | --- | --- |
| `ClientConfig` | 应用调用方 | SDK | 否（调用方重新构造） |
| `ConfigSourceChoice`、`StorageChoice`、`ResponderChoice`、`DeliveryPolicy`、`ExtensionSpec` | 应用调用方 | SDK | 否 |
| `Conversation`、`Client`、`Subscription` | SDK | 应用调用方、观察与记录方、审批与回答方 | 否 |
| `Submission` | SDK | 应用调用方 | 否 |
| `SettledOutcome`、`Event`、`StreamItem`、`History`、`Record` | SDK 或运行组件经 SDK | 应用调用方、观察与记录方 | 否（历史由运行组件重建） |
| `InteractionRequest` | 运行组件经事件 | 审批与回答方、应用调用方 | 否 |
| `Input`、`Delivery`、`Reply`、`EntryName`、`Timeout` | 应用调用方、审批与回答方 | SDK、运行组件 | 否 |
| `ClientState`、`OpenFailureKind`、`Failure` | SDK | 应用调用方 | 否 |
| `ConfigSourceInfo`、`EffectiveConfig`、`VersionInfo`、`Capabilities`、`CapabilityStatus` | 运行组件经 SDK | 应用调用方、扩展提供方 | 否 |
| `ExtensionInfo`、`ExtensionState`、`TrustBoundary`、`Diagnostics` | 运行组件经 SDK | 应用调用方、扩展提供方 | 否 |
| `CancelScope`、`CancelOutcome`、`CloseOutcome` | 运行组件经 SDK 或 SDK | 应用调用方 | 否 |
| `EntryStatus`、`TestSupport` | 运行组件经 SDK | 应用调用方、扩展提供方 | 否 |
| `SdkError`、`ErrorKind`、`ResumeError`、`HistoryError` | SDK | 应用调用方 | 否 |
| `Disposition`、`EffectiveDelivery`、`RejectedKind` | SDK | 应用调用方 | 否 |
| `CompletionKind`、`OutcomeFailure`、`Outcome`、`Attribution`、`WaitOutcome` | 运行组件经 SDK 或 SDK | 应用调用方、观察与记录方 | 否 |
| `FormField`、`RequestKind`、`AutoBasis`、`Resolution`、`ReplyResult` | 运行组件经 SDK 或 SDK | 审批与回答方、观察与记录方 | 否 |
| `ConversationState`、`EventKind`、`CloseReason`、`StreamSignal`、`SubscriptionStatus`、`HistoryStart`、`RecordKind` | SDK 或运行组件经 SDK | 应用调用方、观察与记录方 | 否（`HistoryStart` 由运行组件在历史中给出） |
| `EngineDescription`、`CancelAck`、`RawEvent`、`RawSignal`、`RawKind` | 运行组件 | SDK | 否 |
| `ConversationChannel` | 运行组件（经 `Engine::open`/`resume` 或上一通道的 `replace` 交给 SDK） | SDK | 否 |
| `RawEventSink` | SDK | 运行组件 | 否 |
| `Engine` | 运行组件或测试替身 | SDK | 否 |
| `EventObserver` | 观察与记录方 | SDK | 否 |

类型别名 `ConversationId`、`InputId`、`RequestId` 为字符串别名。`ConversationId` 由 SDK 签发（恢复时沿用调用方给出的值）；`InputId` 由 SDK 生成；`RequestId` 由运行组件生成。运行组件内部会话实例的标识不出现在公开类型里。

### 调用方义务

- 在 `Client::open_with` 后、使用前检查 `Client::state()`：启动失败不返回 `Err`，失败体现在状态与 `failure()` 上。无法由结构保证，因为 Rust 构造器不能返回无状态对象。
- `EventObserver::on_item` 同步执行在触发送达的线程上：运行组件经 `RawEventSink` 送达的条目在调用 sink 的线程上，SDK 生成的 `Submitted`/`Closed` 在调用 `submit`、`Subscription::close` 或关闭入口的线程上。实现必须快速返回、不得阻塞，不得在回调内重入同一 `Client`、`Conversation` 或 `Subscription` 的方法，也不得获取触发线程在调用 SDK 方法前已持有的调用方自己的锁；需要回复、提交或耗时处理时在回调外进行（可在 `on_item` 内把条目交给调用方自己的通道）。违反时最简实现会死锁或行为未定义。
- `Client`、`Conversation`、`Subscription` 可跨线程共享与并发调用（`Clone + Send + Sync`）；同一订阅的 `on_item` 串行调用，SDK 不并发调用同一个观察者。并发调用之间不承诺先后，调用方需按各自返回值关联结果。
- 运行组件实现须在同一会话内按序经该会话的回传入口送达事件与信号，且 `Engine` 与 `ConversationChannel` 的方法内不得同步回调它。违反时序号与过滤规则无法保证。
- 运行组件实现 `ConversationChannel::cancel(grace)` 时须在期限内让工作到达安全点收尾，期限到达仍未收尾时强制停止；强制停止后无法确认工作已停止时结算为 `Outcome::Unknown`。违反时取消的完成点无法保证。
- 运行组件实现 `Engine::resume(conversation, events, timeout)` 时须在 `timeout` 内返回，超时中止恢复并返回 `ResumeError::Sdk(SdkError{kind: ErrorKind::Timeout, ..})`；实现 `Engine::shutdown(grace)` 时须在 `grace` 内返回，期限内清理不完的项以 `PartialFailure` 报告，期限到达仍未完成停止时强制停止并返回 `TimedOut`。SDK 不另设计时器，也不中断超期未返回的运行组件调用。违反时恢复与关闭的完成点无法保证。
- `Engine::open` 与 `resume` 只在 `start` 成功后调用，`shutdown` 之后不再调用；`describe` 任何时候都可调用。违反时最简实现行为未定义。
- 调用方给 `wait`、`cancel`、`close`、`resume_conversation` 的期限是各自的等待上限：`wait` 超时后工作继续；`cancel` 超期由运行组件强制停止；`close` 的 `grace` 与 `resume_conversation` 的 `timeout` 由调用方按运行组件与存储特性决定，契约不规定固定值。
- `Conversation::wait` 超时后不表示工作已停止；调用方需自行决定继续等待、取消或读取 `outcome`。取消请求被接受也不表示工作已完成，需经 `wait`/`outcome`/事件观察最终结果。
- 恢复后旧请求标识不能使用，需从新会话重新获取请求。

### 契约质量自检

按 `docs/WORKFLOW.md` 方案设计 rubric 的契约质量各项逐项自检（R8、R9、R15—R23）：

| 项 | 检查的元素与方法 | 结论 |
| --- | --- | --- |
| R8 最小 | 逐个公开类型、变体、配置项和扩展点追问“删掉会违反哪条”；`Engine`/`ConversationChannel` 各由运行组件实现并独立使用，`EventObserver` 由观察与记录方实现；`Client::respond` 供仅持标识的审批与回答方使用 | 无未确认的未来预留；`CancelAck`、`EntryName::Cancel`、`ENTRY_CANCEL` 均被取消路径使用；`Outcome::Interrupted` 由 F07-S2 使用 |
| R9 领域对象站得住 | 逐个对象追问“去掉或合并会怎样”“只看名称会不会认错”；`Conversation` 与内部会话实例分别命名；`EventObserver` 名称说能力 | 对象表五行俱全；`ConversationChannel` 承接会话实例变化；`EngineDescription` 是值不是对象 |
| R15 一词一义 | 列出动词与名词：`cancel`（调用方请求停止）、`Interrupted`（非请求原因未完成）、`Waiting`（等当前工作结束）、`AfterCurrent`/`IntoCurrent`/`NewWork`；`Subscription` 与 `Submission` 分开 | 各词只指一件事；`interrupt` 已从公开契约移除，`EntryName` 与能力名用 `cancel` |
| R16 名称说调用方的事 | 只看签名：`Delivery::{AfterCurrent, IntoCurrent, NewWork}`、`Disposition::Waiting`、`Conversation::cancel(grace)`；`Engine`/`ConversationChannel` 名称说能力 | 公开契约的名称未使用队列、steer、Port 等内部或来源词；正文只在说明拒绝理由或来源机制时提及（DQ3、DQ5、DQ1），旧名只在“上一版”候选与审查记录中 |
| R17 选了就知道后果 | 追问 `Delivery` 各变体、`DeliveryPolicy`、`CancelScope` 的后果：是否新建会话、与在途工作关系、空闲与运行中的差异、事件流交错与 `input` 关联、取消范围、结果归属 | DQ3、DQ14、DQ7 写明；`f03_s1`—`f03_s5`、`f03_default_policy`、`c01_c1`、`probe_submit_while_idle_with_after_current_is_normal` 覆盖 |
| R18 完成点与期限 | 逐个操作追问接受与完成是否同一时刻：`submit` 返回处置不等于完成；`wait` 带期限；`cancel(grace)` 期限内优雅收尾、超期强制停止，结果经 `wait`/事件观察为 `Cancelled{reason}` 或 `Unknown`；`close(grace)` 期限内完成或超期强制停止或报告 `PartialFailure`，三种结局都保持 `Closed`；`resume_conversation(id, timeout)` 同步完成、超时为 `Sdk(Timeout)` 且不创建会话 | DQ4、DQ7、DQ8、DQ9 写明；`f06_s1`—`f06_s4`、`f08_s4`、`probe_cancel_forwards_grace_to_engine`、`probe_close_forwards_grace_and_timed_out_stays_closed`、`probe_partial_failure_reports_pending_items`、`probe_resume_forwards_timeout_and_timeout_creates_no_conversation` 覆盖 |
| R19 接口按职责划分 | 数每个接口的必须方法与实现者：`Engine` 5 个方法、`ConversationChannel` 5 个方法、`EventObserver` 1 个方法；`RawEventSink` 是回传入口；对照 `rust-std` 的来源对照（DQ2、DQ5） | 工厂与产物分开（`Engine`/`ConversationChannel`、`subscribe` 返回 `Subscription`）；`EventObserver` 是对象安全 trait 而非闭包别名 |
| R20 回调与并发有约定 | 以实现回调的人追问：`on_item` 在触发送达的线程上同步、按订阅内序号串行调用；调用期间持有 SDK 内部状态锁，不得阻塞、重入同一入口或获取触发线程已持有的调用方锁；慢消费者以 `Overflow`/`Truncated` 结束订阅；`Err` 置 `Failed`；异步处理由调用方在 `on_item` 内交接，SDK 不引入运行时；`Client`/`Conversation`/`Subscription` 可跨线程并发调用（DQ5） | 契约注释、调用方义务与 `probe_observer_hands_items_to_caller_channel_for_async_work`、`probe_observer_runs_synchronously_on_triggering_thread`、`probe_shared_handles_are_send_and_sync` 覆盖 |
| R21 身份稳定，内部不外露 | 列出句柄失效原因：`Conversation` 只在 `replace`、入口关闭、运行组件退出时失效，均可见；`ConversationId` 由 SDK 签发，不出现在提供方参数里的内部实例标识；`ConversationChannel` 方法不再传会话标识 | `c01_c1`—`c01_c3`、`app_caller_keeps_conversation_across_internal_session_swap` 覆盖 |
| R22 前后一致 | 并排比对同类操作：`wait(timeout)`、`cancel(grace)`、`close(grace)`、`resume_conversation(id, timeout)` 都带 `Timeout`，期限原样交给运行组件；结果在 `wait`、事件、历史中同为 `SettledOutcome`；全文检索旧名 | 用例、契约、图与正文使用同一套名称；`probe_cancel_forwards_grace_to_engine`、`probe_close_forwards_grace_and_timed_out_stays_closed`、`probe_resume_forwards_timeout_and_timeout_creates_no_conversation` 检查期限原样转交 |
| R23 示例说得通 | 逐段读 `caller_e2e.rs` 与关键流程：`Recorder` 实现 `EventObserver`、`Delivery::AfterCurrent`、`cancel(Timeout::from_secs(5))` 均与契约对应；变量名与注释按语义命名（`later`、`into_current`） | 原样编译通过；改动见 `design-revisions.md` 的“使用方代码改动记录” |

## 总体图与设计总图

两张图都嵌入在正文中，源文件在同目录；与上文逐项核对以正文为准。

### 系统总体图

![系统总体图](design-system.excalidraw.svg)

画出调用方角色、SDK 对外对象、提供方接口（`Engine` 与 `ConversationChannel`）、运行组件内部（含会话组件与内部会话实例）、进程内、子进程、远程三种形态的位置，以及调用方 `Conversation` 与内部会话实例之间的对应：一个调用方会话经 `ConversationChannel` 对应一个内部会话实例，实例更换时通道与调用方句柄不变；图中箭头标出调用方只用公开类型、经提供方接口调用与 `RawEventSink` 回传。源文件 `design-system.excalidraw.md`。

### 设计总图

![设计总图](design-overview.svg)

画出消费者、对外能力（`Client`、`Conversation`、`Subscription`）、提供方接口（`Engine` 与 `ConversationChannel`）、`EngineDescription` 字段、`RawEventSink` 回传、关键流程、状态与终态；源文件 `design-overview.excalidraw.md`。

## 契约验证

代码在 `contract-verification/AGENT-006-sdk/`，包含 `contract.rs`、`minimal.rs`、`stubs.rs`、`tests/`（场景用例、探针用例、使用方代码）、`mutation-check.sh`。全部用例通过，变异检查 46 项均为可编译的行为变异且全部被用例发现，编译失败判为无效变异。

### 场景用例

场景用例 112 个：97 个判定场景各至少一个，另 15 个补充约束用例（`f01_c7` 启动失败后关闭保持 `Failed`；`f09_c8` 废弃且不可用的 replace 入口被拒绝；`f02_c6` 运行组件收到输入内容；`f02_c8` 已终止会话不分发新事件；`f03_default_policy` 默认等待当前工作结束；`f04_c1`—`f04_c5` 重复信号换算、未知序号丢弃、先于事件丢弃、会话独立、运行组件关闭信号结束订阅；`f05_reply_cancel` 回答方取消归类；`f06_s1_cancel_rejected_is_reported_as_rejected` 取消被拒；`c01_c1` 内部会话实例更换后调用方会话仍有效；`c01_c2` 会话标识由 SDK 签发且恢复沿用；`c01_c3` 使用中的会话再恢复返回 `Occupied`）。编号对应需求判定场景与设计约束，用例在 `tests/use_cases_f01_f05.rs`、`tests/use_cases_f06_f10.rs`、`tests/use_cases_n.rs`。使用方代码在 `tests/caller_e2e.rs`（1 个测试函数）与 `tests/caller_roles.rs`（7 个测试函数）。

### 探针用例

`tests/probes.rs` 21 个，覆盖契约边界：重复关闭返回同一报告、重复回复第二次被忽略、批准请求收到 `Reply::Cancel`、关闭后订阅被拒、订阅重复关闭只发一次信号、零超时立即返回、替换后旧句柄提交被拒、没有关联输入的事件如实标为 `None`、重复结果事件不破坏会话、空闲时以 `AfterCurrent` 语义提交按普通提交处置为 `Started{Normal}`（`probe_submit_while_idle_with_after_current_is_normal`）、终止会话等待返回已结算结果、无会话时关闭完成、恢复会话拒绝旧待答请求标识、被拒绝提交等待返回 `NotAccepted`、取消把优雅期限原样交给运行组件（`probe_cancel_forwards_grace_to_engine`）、关闭把期限原样交给运行组件且超时仍保持 `Closed`（`probe_close_forwards_grace_and_timed_out_stays_closed`）、部分失败报告 `pending`（`probe_partial_failure_reports_pending_items`）、恢复把期限原样交给运行组件且超时不创建会话（`probe_resume_forwards_timeout_and_timeout_creates_no_conversation`）、观察者在触发线程上同步调用（`probe_observer_runs_synchronously_on_triggering_thread`）、句柄可跨线程共享（`probe_shared_handles_are_send_and_sync`）、观察者把条目交给调用方通道供异步消费（`probe_observer_hands_items_to_caller_channel_for_async_work`）。

### 变异检查

`mutation-check.sh` 破坏 `minimal.rs` 中 46 条规则；每条先以 `cargo test --no-run` 确认变异可编译（不可编译记为“无效变异”并判失败），再确认至少一个用例失败或挂住（60 秒看门狗）。46 项全部为有效变异且被用例发现（失败方式均为用例失败，无超时）。规则含启动失败状态、显式语义、默认当前工作结束后执行、新开工作不降为等待、单次会话、事件序号递增、信号换算与丢弃、运行组件关闭信号结束订阅、订阅失败标记、回复校验、关闭幂等与结算、关闭把期限交给运行组件、关闭把入口标记为 `Closed`、启动失败后关闭不改写状态、已终止会话不接收新事件、替换入口废弃拒绝、替换失效、接替会话事件不送到旧会话、新建会话不与恢复的会话重号、使用中的会话不可再恢复、恢复沿用调用方标识、恢复把期限交给运行组件、历史不可用、能力未知、诊断截断、取消把优雅期限交给运行组件、取消回执范围、无效交互请求不结算为错误结果等。

### 契约评审

独立上下文子代理只看契约验证目录，按 `docs/rubrics/design-contract.md` 评审七轮，结论依次为不通过、不通过、不通过、不通过、有条件通过、有条件通过、通过；第七轮通过，无阻断项。逐轮记录见 `contract-review.md`，各轮修改与七轮后的契约变更见 `design-revisions.md` 的“用例暴露并回改的问题”与“契约修订记录”。

## 需求覆盖与追踪

| 需求 | 对外契约与用例 |
| --- | --- |
| F01 创建与配置 | `ClientConfig`、`Client::open_with`/`state`/`failure`/`effective_config`；`f01_s1`—`f01_s7` |
| F02 提交与结果 | `Input`、`Submission`、`Disposition`、`Outcome`、`WaitOutcome`、`RecordKind`；`f02_s1`—`f02_s13`、`f02_c6` |
| F03 补充输入 | `Delivery`、`EffectiveDelivery`、`DeliveryPolicy`、`RejectedKind::{DeliveryRequired, SingleShot, Unsupported}`、`Disposition::Waiting`；`f03_s1`—`f03_s5`、`f03_default_policy` |
| F04 事件与记录 | `Event`、`StreamSignal`、`History`、`HistoryStart`、`Record`、`EventObserver`；`f04_s1`—`f04_s8`、`f04_c1`—`f04_c5` |
| F05 交互请求 | `InteractionRequest`、`Reply`、`ReplyResult`、`Resolution`、`AutoBasis`、`RawEventKind::InvalidInteractionRequest`；`f05_s1`—`f05_s10`、`f05_reply_cancel` |
| F06 取消与关闭 | `Conversation::cancel(grace)`、`CancelOutcome`、`CancelScope`、`CloseOutcome`、`Subscription::close`；`f06_s1`—`f06_s5`、`probe_cancel_forwards_grace_to_engine` |
| F07 恢复与替换 | `resume_conversation`、`Conversation::replace`、`ResumeError`、`HistoryError::Invalidated`；`f07_s1`—`f07_s7`、`c01_c2`、`c01_c3` |
| F08 失败分层 | `SdkError`（`kind`、`code`、`correlation`、`original_lost`）、`ErrorKind`、`OpenFailureKind`、`Outcome::{Unknown, Cancelled{reason}}`、`WaitOutcome::Error`；`f08_s1`—`f08_s11` |
| F09 版本能力入口 | `VersionInfo`、`Capabilities`、`CapabilityStatus`、`EntryName`、`EntryStatus`、`ExtensionState::Failed`、`TrustBoundary`；`f09_s1`—`f09_s10` |
| F10 诊断与扩展 | `Diagnostics`、`ExtensionInfo`、`ExtensionState`、`TrustBoundary`、`effective_tools`；`f10_s1`—`f10_s6` |
| N01 跨形态一致 | 同一 `Engine`、`ConversationChannel` 与公开类型，测试用两形态替身；`ResumeError::Unsupported`、`RejectedKind::Unsupported`；`n01_s1`—`n01_s8` |
| N02 测试替身 | `Client::open_with`、`TestSupport`；`n02_s1`—`n02_s4` |
| N03 关闭后不复活 | `ClientState::Closed`、关闭后过滤；`n03_s1`—`n03_s3` |
| C01 不暴露内部类型 | 公开类型与提供方接口分离；调用方会话标识由 SDK 签发，内部会话实例标识不出现在公开类型里；内部实例更换不影响调用方句柄；`c01_c1`—`c01_c3`、`app_caller_keeps_conversation_across_internal_session_swap` |
| C02 版本与能力并重 | `VersionInfo` 与 `Capabilities` 分开查询 |
| C03 不扩大权限与来源 | `ConfigSourceChoice`、`EffectiveConfig`、`TrustBoundary` |
| C04 评价分组 | 不在设计类型内；验证记录按分组（本阶段只要求契约正确性） |
| C05 分发以入口为准 | `test_support()`、`Cargo.toml` 无外部依赖 |

## 约束遵守

- 架构红线：契约不读取 stdin、不打印 stdout、不调用 `process::exit()`；`contract-verification` 不属于目标 Crate。
- 内部领域类型不作为外部协议：公开类型均为设计定义的公共类型（C01）。
- 默认验证不访问模型、不产生费用。

## 外部依赖

契约骨架与验证代码不依赖外部 crate（`Cargo.toml` 无 `[dependencies]`）；运行组件通过 `Engine` 与 `ConversationChannel` 注入。目标实现可能依赖运行组件、传输与存储的具体库，属于实现阶段选择，不在本设计登记范围；如引入，在实现前按 `crates/README.md` 白名单登记。

## 未解决限制

- 契约验证只说明契约自洽、规则在最简实现中可同时成立，不说明真实实现满足需求。
- 形态集合（进程内、本地子进程、远程）未在真实组件上实测；`n01` 用例使用替身模拟两形态。
- 来源缺口（Codex Python SDK、DeepSeek Harness 客户端实现、OpenCode 测试、Pi Agent 高层 manifest）仍影响来源对照的完整性，不影响本次契约定稿。
- 跨语言入口未定义类型生成方式；`ConversationId`/`InputId`/`RequestId` 当前为字符串别名，参数互换在类型上不可发现（第七轮评审建议项，未阻断）。跨语言入口的字段缺失以 `None`/`original_lost` 标明，各语言绑定是否如实传递仍需在实现阶段验证。
- 契约只提供同步调用与同步观察者；没有 async-first 的包装层。需要异步的调用方自行在自己的执行器里调度同步调用，或在 `EventObserver::on_item` 内交接条目。
- `cancel(grace)` 的优雅停止效果与超期强制停止依赖运行组件的实现；契约验证只检查 `grace` 被原样转交与结果语义，不测量真实组件的停止时限。
- `close(grace)` 与 `resume_conversation(id, timeout)` 的期限由调用方给出并原样交给运行组件，SDK 不另设计时器，也不能中断超期仍未返回的运行组件调用；真实运行组件是否在期限内返回、`shutdown` 的强制停止与 `resume` 的超时中止效果需在实现阶段验证。
- `ConversationChannel` 是对象安全的单会话接口；若未来出现按能力分别注入的运行组件，需要重新评估 DQ2 的划分。
- F08-S9 与 N01-S8 的用例直接构造带 `code` 与 `correlation` 的 `SdkError` 验证字段保留与缺失标记；运行组件返回结构化错误并经公开调用路径保留到调用方的行为需在实现阶段测试（S49）。

## 后续待办

- 实现阶段按 `crates/README.md` 依赖白名单登记外部依赖（C05）。
- 若未来需要跨语言统一错误码表或类型化标识，重新评估 DQ9 与 DQ1；`SdkError.code` 与 `correlation` 当前按运行组件原值保留。
- 若出现按记录序号增量读取历史、按输入粒度取消、并行工作各自独立事件流/取消范围或请求级因果核对的判定场景，分别重开 DQ13、DQ7、DQ14、DQ4。
- 若调用方要求 SDK 内置异步运行时或 async-first 公开 API，需重新评估契约依赖与 C05；当前决定是由调用方提供执行器并经 `EventObserver` 交接。
- 真实运行组件的运行组件实现与形态适配在实现阶段验证；运行组件“按序送达、不重入 sink”的义务需在实现测试中覆盖。

## 可被推翻的断言与验证场景

| 断言 | 用例 / 场景 |
| --- | --- |
| 同一会话内每个被接受的输入都有唯一结果且归属正确 | `f02_s1`—`f02_s3`、`f02_s6`、`f03_s2` |
| 重叠工作不把结果误归到未产生它的输入 | `f02_s2`、`f02_s6` |
| 公开事件序号连续且 `Duplicate` 换算为公开序号 | `f04_s6`、`f04_c1`—`f04_c4` |
| 事件流不完整时信号可见且不伪装完整 | `f04_s2`、`f04_s6`、`f04_c2`、`f04_c3`、`f04_c5` |
| 运行中未指定语义按策略拒绝或等待当前工作结束 | `f03_s3`、`f03_default_policy` |
| 无效回复不批准、不消耗请求 | `f05_s7`、`probe_double_respond_second_is_ignored` |
| 无回答方时不静默通过 | `f05_s4` |
| 关闭可重复、完成后不复活、在途工作可见结算 | `f06_s3`、`f06_s4`、`n03_s1`—`n03_s3` |
| 恢复不续跑、调用方替换后旧句柄与旧请求失效 | `f07_s2`、`f07_s3`、`f07_s4`、`f07_s5`—`f07_s7` |
| 运行组件内部更换会话实例不影响调用方会话、标识、订阅与序号 | `c01_c1`、`app_caller_keeps_conversation_across_internal_session_swap` |
| 会话标识由 SDK 签发、恢复沿用、不重号、使用中不可重复恢复 | `c01_c2`、`c01_c3` |
| 未知结果不等于确定失败、不自动重试 | `f08_s2`、`f08_s4`、`probe_wait_after_terminated_conversation_returns_settled_outcome_not_error` |
| 运行组件收到与提交一致的输入内容 | `f02_c6` |
| 观察者 trait 把条目交给调用方通道可供异步消费 | `probe_observer_hands_items_to_caller_channel_for_async_work` |
| 无效交互请求不静默通过、以带原因的失败结果结算 | `f05_s9`、`app_caller_covers_requirement_scenarios_round_nine` |
| 取消结果带原因且不读成确定失败或成功 | `f08_s8`、`f08_s11`、`f02_s12` |
| 结构化错误保留错误类别、错误码与关联标识 | `f08_s9`、`n01_s8` |
| 入口创建或启动失败不归为传输、协议、超时、结果内失败或取消 | `f08_s10`、`f01_s5`、`f01_s6` |
| 扩展加载失败与被拒绝可见且不回退到未声明的组合 | `f09_s9`、`f10_s6`、`f10_s3` |
| 运行中的诊断与扩展变化可从公开状态读到 | `f10_s4`、`f10_s5`、`f09_s10` |
| 不支持某形态语义时得到明确的不支持及原因 | `n01_s5`、`n01_s6`、`f09_s8` |
| 事件或错误缺少关联时明示缺失，不给出相反结论 | `f04_s7`、`n01_s7`、`n01_s8` |
| 观察者在触发线程上同步、串行调用，句柄可跨线程共享 | `probe_observer_runs_synchronously_on_triggering_thread`、`probe_shared_handles_are_send_and_sync` |
| 取消把优雅期限交给运行组件 | `probe_cancel_forwards_grace_to_engine` |
| 关闭把期限交给运行组件，超时仍保持 `Closed`，部分失败列出未完成项 | `probe_close_forwards_grace_and_timed_out_stays_closed`、`probe_partial_failure_reports_pending_items` |
| 恢复把期限交给运行组件，超时不创建会话 | `probe_resume_forwards_timeout_and_timeout_creates_no_conversation` |
| 空闲时 `AfterCurrent` 按普通提交处置 | `probe_submit_while_idle_with_after_current_is_normal` |

