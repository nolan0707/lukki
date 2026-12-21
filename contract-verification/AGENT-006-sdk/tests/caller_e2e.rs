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
