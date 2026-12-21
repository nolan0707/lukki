//! 探针用例：调用方容易写出的重复、迟到或失效操作。
//! 每个探针记录契约实际给出的处置；不符合预期的记入设计文档并回改契约。

mod common;
use agent006_sdk_contract::contract::*;
use agent006_sdk_contract::stubs::{StubEngine, open_stub};
use common::*;
use std::sync::Arc;

#[test]
fn probe_double_close_returns_same_report() {
    let stub = Arc::new(StubEngine::new().with_shutdown_plan(vec![
        CloseOutcome::partial_failure(vec!["worker-1"], "worker did not exit"),
        CloseOutcome::completed(),
    ]));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let first = client.close(timeout_ms());
    let second = client.close(timeout_ms());
    assert_eq!(first, second);
    assert_eq!(stub.shutdown_calls(), 1, "shutdown must not run twice");
}

#[test]
fn probe_double_respond_second_is_ignored() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r1", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        conversation.respond("r1", Reply::Approve),
        ReplyResult::Accepted
    );
    assert!(matches!(
        conversation.respond("r1", Reply::Deny),
        ReplyResult::Ignored { .. }
    ));
}

#[test]
fn probe_respond_with_cancel_is_accepted_for_approval() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r1", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        conversation.respond("r1", Reply::Cancel),
        ReplyResult::Accepted
    );
}

#[test]
fn probe_subscribe_after_close_is_rejected() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let _ = client.close(timeout_ms());
    let err = conversation.subscribe(|_: &StreamItem| Ok(())).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Closed);
}

#[test]
fn probe_subscription_double_close_emits_single_signal() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let sub = conversation.subscribe(handler).unwrap();
    sub.close();
    sub.close();
    let closed = signals(&store)
        .iter()
        .filter(|s| matches!(s, StreamSignal::Closed { .. }))
        .count();
    assert_eq!(closed, 1);
    assert_eq!(
        sub.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::SubscriptionEnded
        }
    );
}

#[test]
fn probe_zero_timeout_returns_timed_out_without_hanging() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    assert_eq!(
        conversation.wait(&sub, Timeout::from_millis(0)),
        WaitOutcome::TimedOut
    );
}

#[test]
fn probe_old_handle_submit_after_replace_is_rejected() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let old = client.create_conversation().unwrap();
    let new = old.replace().unwrap();
    assert!(matches!(
        old.submit(Input::text("x"), Delivery::Unspecified)
            .disposition,
        Disposition::Rejected { .. }
    ));
    assert_eq!(
        new.submit(Input::text("y"), Delivery::Unspecified)
            .disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    assert_eq!(
        old.replace().expect_err("replaced").kind,
        ErrorKind::Replaced
    );
}

#[test]
fn probe_event_without_input_association_is_explicit() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    // 事件属于哪个会话由回传入口决定：没有开通过的会话没有入口，运行组件无法把事件送到别的会话上。
    stub.emit_progress("no-such-conversation", "in-1", "ghost");
    stub.emit_raw(
        &conversation.id(),
        RawEvent {
            input: None,
            durable: true,
            kind: RawKind::Event {
                seq: 1,
                kind: RawEventKind::Progress {
                    text: "unassociated".into(),
                },
            },
        },
    );
    let evs = events(&store);
    assert_eq!(evs.len(), 1);
    assert!(
        evs[0].input.is_none(),
        "missing association is explicit as None"
    );
    assert_eq!(evs[0].conversation, conversation.id());
}

#[test]
fn probe_repeat_outcome_event_does_not_break_conversation() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("first"));
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("second"));
    assert_eq!(
        conversation.outcome(&sub.input_id).unwrap().outcome,
        ok_text("second")
    );
    assert_eq!(
        conversation
            .submit(Input::text("next"), Delivery::Unspecified)
            .disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
}

#[test]
fn probe_submit_while_idle_with_after_current_is_normal() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::AfterCurrent);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
    assert_eq!(
        conversation.outcome(&sub.input_id).unwrap().outcome,
        ok_text("done")
    );
}

#[test]
fn probe_wait_after_terminated_conversation_returns_settled_outcome_not_error() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_state(
        &conversation.id(),
        Some(&sub.input_id),
        ConversationState::Terminated,
    );
    assert!(matches!(
        conversation.wait(&sub, timeout_ms()),
        WaitOutcome::Completed(SettledOutcome {
            outcome: Outcome::Failed { .. },
            ..
        })
    ));
    assert!(matches!(
        conversation
            .submit(Input::text("x"), Delivery::Unspecified)
            .disposition,
        Disposition::Rejected { .. }
    ));
}

#[test]
fn probe_close_before_any_conversation_is_completed() {
    let (client, _stub) = open_stub(ClientConfig::new());
    assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
    assert_eq!(client.state(), ClientState::Closed);
}

#[test]
fn probe_resumed_conversation_rejects_old_pending_request_id() {
    let (client, stub) = open_stub(ClientConfig::new());
    let old = client.create_conversation().unwrap();
    let sub = old.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &old.id(),
        &sub.input_id,
        approval("r-old", &old.id(), &sub.input_id, "bash"),
    );
    stub.set_resume_plan("s-restored", Ok(()));
    let resumed = client
        .resume_conversation("s-restored", timeout_ms())
        .unwrap();
    assert!(matches!(
        resumed.respond("r-old", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
}

#[test]
fn probe_rejected_submission_wait_is_not_accepted() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    stub.reject_next_submit("busy");
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    assert!(matches!(sub.disposition, Disposition::Rejected { .. }));
    assert_eq!(
        conversation.wait(&sub, Timeout::from_millis(0)),
        WaitOutcome::NotAccepted
    );
    assert!(conversation.outcome(&sub.input_id).is_none());
}

#[test]
fn probe_cancel_forwards_grace_to_engine() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let grace = Timeout::from_millis(250);
    let out = conversation.cancel(grace).unwrap();
    assert!(matches!(out, CancelOutcome::Accepted { .. }));
    assert_eq!(stub.last_cancel_grace(), Some(grace));
}

#[test]
fn probe_observer_hands_items_to_caller_channel_for_async_work() {
    use std::sync::mpsc;
    struct Forward {
        tx: mpsc::Sender<StreamItem>,
    }
    impl EventObserver for Forward {
        fn on_item(&mut self, item: &StreamItem) -> Result<(), String> {
            self.tx
                .send(item.clone())
                .map_err(|_| "consumer gone".to_string())
        }
    }
    let (client, _stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (tx, rx) = mpsc::channel();
    let _sub = conversation.subscribe(Forward { tx }).unwrap();
    let submitted = conversation.submit(Input::text("go"), Delivery::Unspecified);
    // 观察者的异步消费者在回调之外读取；回调只负责交接，不阻塞 SDK 分发。
    let first = rx.recv().unwrap();
    assert!(matches!(
        first,
        StreamItem::Event(Event {
            kind: EventKind::Submitted { .. },
            ..
        })
    ));
    let _ = submitted;
}

#[test]
fn probe_close_forwards_grace_and_timed_out_stays_closed() {
    let stub = Arc::new(
        StubEngine::new().with_shutdown_plan(vec![CloseOutcome::timed_out("engine did not stop")]),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    let grace = Timeout::from_millis(300);
    let report = client.close(grace);
    assert_eq!(report, CloseOutcome::timed_out("engine did not stop"));
    assert_eq!(stub.last_shutdown_grace(), Some(grace));
    // 超时同样进入 Closed：拒绝新提交，在途工作以 Unknown 结算，重复关闭不再调用运行组件。
    assert_eq!(client.state(), ClientState::Closed);
    assert!(matches!(
        conversation
            .submit(Input::text("x"), Delivery::Unspecified)
            .disposition,
        Disposition::Rejected {
            kind: RejectedKind::Closed,
            ..
        }
    ));
    assert!(matches!(
        conversation.wait(&sub, timeout_ms()),
        WaitOutcome::Completed(SettledOutcome {
            outcome: Outcome::Unknown { .. },
            ..
        })
    ));
    assert_eq!(client.close(Timeout::from_secs(1)), report);
    assert_eq!(stub.shutdown_calls(), 1);
}

#[test]
fn probe_partial_failure_reports_pending_items() {
    let stub = Arc::new(
        StubEngine::new().with_shutdown_plan(vec![CloseOutcome::partial_failure(
            vec!["s1", "worker-2"],
            "cleanup incomplete",
        )]),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    assert_eq!(
        client.close(timeout_ms()),
        CloseOutcome::PartialFailure {
            pending: vec!["s1".into(), "worker-2".into()],
            reason: "cleanup incomplete".into(),
        }
    );
    assert_eq!(client.state(), ClientState::Closed);
}

#[test]
fn probe_resume_forwards_timeout_and_timeout_creates_no_conversation() {
    let (client, stub) = open_stub(ClientConfig::new());
    stub.set_resume_plan(
        "slow",
        Err(ResumeError::Sdk(SdkError::new(
            ErrorKind::Timeout,
            "storage busy",
        ))),
    );
    let timeout = Timeout::from_millis(120);
    let err = client.resume_conversation("slow", timeout).unwrap_err();
    assert_eq!(
        err,
        ResumeError::Sdk(SdkError::new(ErrorKind::Timeout, "storage busy"))
    );
    assert_eq!(stub.last_resume_timeout(), Some(timeout));
    // 超时不产生会话：再次恢复仍按运行组件的失败返回。
    assert!(client.resume_conversation("slow", timeout).is_err());
    stub.set_resume_plan("ok", Ok(()));
    let resumed = client.resume_conversation("ok", timeout).unwrap();
    assert_eq!(resumed.id(), "ok");
    assert_eq!(stub.last_resume_timeout(), Some(timeout));
}

#[test]
fn probe_observer_runs_synchronously_on_triggering_thread() {
    use std::sync::mpsc;
    use std::thread::ThreadId;
    struct Where {
        tx: mpsc::Sender<ThreadId>,
    }
    impl EventObserver for Where {
        fn on_item(&mut self, _item: &StreamItem) -> Result<(), String> {
            self.tx
                .send(std::thread::current().id())
                .map_err(|_| "gone".to_string())
        }
    }
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (tx, rx) = mpsc::channel();
    let _sub = conversation.subscribe(Where { tx }).unwrap();
    let caller = std::thread::current().id();
    // submit 生成的 Submitted 事件在调用线程上同步调用 on_item。
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    assert_eq!(rx.recv().unwrap(), caller);
    // 运行组件经 sink 送达的事件在调用 sink 的线程上同步调用 on_item。
    stub.emit_progress(&conversation.id(), &sub.input_id, "p");
    assert_eq!(rx.recv().unwrap(), caller);
}

#[test]
fn probe_shared_handles_are_send_and_sync() {
    fn assert_send_sync<T: Send + Sync + Clone>() {}
    assert_send_sync::<Client>();
    assert_send_sync::<Conversation>();
    assert_send_sync::<Subscription>();
    let (client, _stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let moved_client = client.clone();
    let moved_conversation = conversation.clone();
    let handle = std::thread::spawn(move || {
        moved_conversation.state();
        moved_client.state()
    });
    assert_eq!(handle.join().unwrap(), ClientState::Ready);
}
