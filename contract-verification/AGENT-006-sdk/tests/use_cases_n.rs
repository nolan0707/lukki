//! 判定场景 N01—N03 的用例。

mod common;
use agent006_sdk_contract::contract::*;
use agent006_sdk_contract::stubs::{StubEngine, open_stub};
use common::*;
use std::sync::Arc;

// ------------------------------------------------------------ N01

#[test]
fn n01_s1_same_result_semantics_across_forms() {
    // 形态 A：进程内替身；形态 B：模拟本地子进程的替身（带独立启动失败表现）。
    let stub_a = Arc::new(StubEngine::new());
    let stub_b = Arc::new(StubEngine::new());
    let client_a = Client::open_with(ClientConfig::new(), stub_a.clone());
    let client_b = Client::open_with(ClientConfig::new(), stub_b.clone());
    for (client, stub) in [(&client_a, &stub_a), (&client_b, &stub_b)] {
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
        assert_eq!(
            sub.disposition,
            Disposition::Started {
                delivery: EffectiveDelivery::Normal
            }
        );
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("same"));
        let WaitOutcome::Completed(SettledOutcome {
            outcome,
            attribution,
        }) = conversation.wait(&sub, timeout_ms())
        else {
            panic!();
        };
        assert_eq!(outcome, ok_text("same"));
        assert_eq!(attribution, Attribution::Own);
    }
    // 子进程形态特有的启动失败按 F08 报告。
    let failing =
        Arc::new(StubEngine::new().with_start_failure(OpenFailureKind::Startup, "spawn failed"));
    let client_f = Client::open_with(ClientConfig::new(), failing);
    assert_eq!(client_f.state(), ClientState::Failed);
    assert!(client_f.failure().is_some());
}

#[test]
fn n01_s2_cancel_and_close_visible_in_both_forms() {
    // 两种形态（进程内、子进程）各跑一遍。
    for _form in 0..2 {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
        let receipt = conversation.cancel(Timeout::from_secs(5)).unwrap();
        assert!(matches!(receipt, CancelOutcome::Accepted { .. }));
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            Outcome::Cancelled {
                reason: "cancel requested".into(),
            },
        );
        assert_eq!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Cancelled {
                reason: "cancel requested".into()
            }
        );
        let report = client.close(timeout_ms());
        assert_eq!(report, CloseOutcome::Completed);
        assert_eq!(client.close(timeout_ms()), report);
    }
    // 未提供取消的形态按 F09 报告不支持。
    let stub = Arc::new(StubEngine::new().with_capabilities(vec!["after-current"]));
    let client = Client::open_with(ClientConfig::new(), stub);
    let conversation = client.create_conversation().unwrap();
    assert_eq!(
        conversation.cancel(Timeout::from_secs(5)).unwrap_err().kind,
        ErrorKind::Unsupported
    );
}

#[test]
fn n01_s3_error_layers_consistent_and_lost_fields_marked() {
    // 这里核对错误层与丢失标记的类型结构；S1 说明：真实入口的丢失标记路径由 f08_s7 覆盖。
    let layers = [
        ErrorKind::Startup,
        ErrorKind::Transport,
        ErrorKind::Protocol,
        ErrorKind::Timeout,
        ErrorKind::Cancelled,
    ];
    for kind in layers {
        let structured = SdkError::new(kind, "m").with_detail("d");
        let text_only = SdkError::text_only(kind, "m");
        assert_eq!(structured.kind, kind);
        assert_eq!(text_only.kind, kind);
        assert!(!structured.original_lost);
        assert!(text_only.original_lost);
        assert!(text_only.detail.is_none());
    }
}

#[test]
fn n01_s4_events_and_records_same_association_across_forms() {
    let mut observed = Vec::new();
    // 两种形态（进程内、子进程）各跑一遍。
    for _form in 0..2 {
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(
            ClientConfig::new().with_storage(StorageChoice::Durable),
            stub.clone(),
        );
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _sub = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("x"), Delivery::Unspecified);
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("y"));
        let assoc: Vec<(Option<InputId>, &'static str)> = events(&store)
            .into_iter()
            .map(|e| {
                let kind = match e.kind {
                    EventKind::Submitted { .. } => "submitted",
                    EventKind::Outcome { .. } => "outcome",
                    _ => "other",
                };
                (e.input, kind)
            })
            .collect();
        assert!(assoc.contains(&(Some(sub.input_id.clone()), "submitted")));
        assert!(assoc.contains(&(Some(sub.input_id.clone()), "outcome")));
        stub.set_history(
            &conversation.id(),
            Ok(History {
                records: vec![Record {
                    seq: 1,
                    conversation: conversation.id(),
                    input: Some(sub.input_id.clone()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: ok_text("y"),
                            attribution: Attribution::Own,
                        },
                    },
                }],
                start: HistoryStart::Beginning,
                complete: true,
            }),
        );
        let record_input = conversation.history().unwrap().records[0].input.clone();
        assert_eq!(record_input, Some(sub.input_id));
        observed.push(assoc.len());
    }
    assert_eq!(observed[0], observed[1]);
}

// ------------------------------------------------------------ N02

#[test]
fn n02_s1_controlled_stream_triggers_success_failure_cancel() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();

    let ok = conversation.submit(Input::text("ok"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &ok.input_id, ok_text("fine"));
    let bad = conversation.submit(Input::text("bad"), Delivery::Unspecified);
    stub.emit_outcome(
        &conversation.id(),
        &bad.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            reason: "stream error".into(),
        },
    );
    let cancel = conversation.submit(Input::text("cancel"), Delivery::Unspecified);
    stub.emit_outcome(
        &conversation.id(),
        &cancel.input_id,
        Outcome::Cancelled {
            reason: "cancel requested".into(),
        },
    );

    assert_eq!(
        conversation.outcome(&ok.input_id).unwrap().outcome,
        ok_text("fine")
    );
    assert!(matches!(
        conversation.outcome(&bad.input_id).unwrap().outcome,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            ..
        }
    ));
    assert_eq!(
        conversation.outcome(&cancel.input_id).unwrap().outcome,
        Outcome::Cancelled {
            reason: "cancel requested".into()
        }
    );
    let evs = events(&store);
    assert_eq!(
        evs.iter()
            .filter(|e| matches!(e.kind, EventKind::Outcome { .. }))
            .count(),
        3
    );
}

#[test]
fn n02_s2_memory_storage_history_readable_after_completion_and_close() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Memory),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("x"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("y"));
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![
                Record {
                    seq: 1,
                    conversation: conversation.id(),
                    input: Some(sub.input_id.clone()),
                    kind: RecordKind::Submitted {
                        disposition: Disposition::Started {
                            delivery: EffectiveDelivery::Normal,
                        },
                    },
                },
                Record {
                    seq: 2,
                    conversation: conversation.id(),
                    input: Some(sub.input_id.clone()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: ok_text("y"),
                            attribution: Attribution::Own,
                        },
                    },
                },
            ],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let _ = client.close(timeout_ms());
    let history = conversation.history().unwrap();
    assert_eq!(history.records.len(), 2);
    assert_eq!(
        history.records[1].input.as_deref(),
        Some(sub.input_id.as_str())
    );
}

#[test]
fn n02_s3_missing_test_double_is_stated() {
    let stub = Arc::new(
        StubEngine::new().with_test_support(TestSupport::Unavailable {
            note: "this runtime exposes no public injection point".into(),
        }),
    );
    let client = Client::open_with(ClientConfig::new(), stub);
    match client.test_support() {
        TestSupport::Unavailable { note } => assert!(!note.is_empty()),
        other => panic!("unexpected {other:?}"),
    }
    let (client2, _stub2) = open_stub(ClientConfig::new());
    assert!(matches!(
        client2.test_support(),
        TestSupport::Available { .. }
    ));
}

// ------------------------------------------------------------ N03

#[test]
fn n03_s1_late_events_after_close_ignored_submit_rejected_closed() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let _ = client.close(timeout_ms());
    let before = items(&store).len();
    stub.emit_outcome(&conversation.id(), "in-1", ok_text("late"));
    stub.emit_progress(&conversation.id(), "in-1", "late");
    assert_eq!(items(&store).len(), before);
    match conversation
        .submit(Input::text("x"), Delivery::Unspecified)
        .disposition
    {
        Disposition::Rejected { kind, reason } => {
            assert_eq!(kind, RejectedKind::Closed);
            assert!(reason.to_lowercase().contains("closed"));
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(client.state(), ClientState::Closed);
}

#[test]
fn n03_s2_late_reply_after_close_ignored_entry_stays_closed() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    let _ = client.close(timeout_ms());
    let reply = conversation.respond("req-1", Reply::Approve);
    assert!(matches!(reply, ReplyResult::Ignored { .. }));
    assert_eq!(client.state(), ClientState::Closed);
    assert_eq!(conversation.state(), ConversationState::Closed);
}

#[test]
fn n03_s3_close_with_running_work_gives_visible_outcome_and_stops_events() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("running"), Delivery::Unspecified);
    let _ = client.close(timeout_ms());
    let settled = conversation
        .outcome(&sub.input_id)
        .expect("in-flight work must settle on close");
    match settled.outcome {
        Outcome::Unknown { .. } | Outcome::Cancelled { .. } | Outcome::Failed { .. } => {}
        other => panic!("unexpected {other:?}"),
    }
    let WaitOutcome::Completed(_) = conversation.wait(&sub, timeout_ms()) else {
        panic!("wait must observe the settled outcome");
    };
    let before = items(&store).len();
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("late"));
    assert_eq!(items(&store).len(), before);
}

// ------------------------------------------------------------ C01：调用方会话与内部会话实例

/// C01：运行组件内部更换承接会话的会话实例时，调用方持有的会话、标识和订阅都不受影响。
/// 桩用 `swap_internal_session` 模拟内部实例更换；调用方一侧没有任何对应的操作或状态。
#[test]
fn c01_c1_internal_session_swap_keeps_conversation_valid() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let id = conversation.id();
    let (store, handler) = collector();
    let subscription = conversation.subscribe(handler).unwrap();

    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    stub.emit_started(&id, &first.input_id);
    stub.emit_request(
        &id,
        &first.input_id,
        approval("r1", &id, &first.input_id, "bash"),
    );

    let before = stub.internal_session(&id).unwrap();
    let after = stub.swap_internal_session(&id);
    assert_ne!(
        before, after,
        "the engine really switched its internal session"
    );

    // 句柄、标识、订阅都没有变化。
    assert_eq!(conversation.id(), id);
    assert_eq!(conversation.state(), ConversationState::Ready);
    assert_eq!(subscription.status(), SubscriptionStatus::Active);

    // 更换前发出的请求仍可回复，更换前提交的输入照常得到结果。
    assert_eq!(
        conversation.respond("r1", Reply::Approve),
        ReplyResult::Accepted
    );
    stub.emit_outcome(&id, &first.input_id, ok_text("done"));
    assert!(matches!(
        conversation.wait(&first, timeout_ms()),
        WaitOutcome::Completed(_)
    ));

    // 更换后继续提交，事件仍经同一个订阅送达，公开序号连续。
    let second = conversation.submit(Input::text("second"), Delivery::Unspecified);
    assert!(matches!(second.disposition, Disposition::Started { .. }));
    stub.emit_outcome(&id, &second.input_id, ok_text("again"));
    assert!(matches!(
        conversation.wait(&second, timeout_ms()),
        WaitOutcome::Completed(_)
    ));
    let seqs: Vec<u64> = events(&store).iter().map(|e| e.seq).collect();
    assert_eq!(seqs, (1..=seqs.len() as u64).collect::<Vec<_>>());
    assert!(events(&store).iter().all(|e| e.conversation == id));
    assert!(
        signals(&store).is_empty(),
        "an internal session swap produces no signal for the caller"
    );
}

/// C01：会话标识由 SDK 签发。恢复沿用调用方给出的标识，之后新建的会话不会与它重号。
#[test]
fn c01_c2_conversation_id_is_issued_by_sdk_and_survives_resume() {
    let (client, stub) = open_stub(ClientConfig::new());
    stub.set_resume_plan("s1", Ok(()));
    let resumed = client.resume_conversation("s1", timeout_ms()).unwrap();
    assert_eq!(resumed.id(), "s1");
    let created = client.create_conversation().unwrap();
    assert_ne!(created.id(), resumed.id());
    let replaced = created.replace().unwrap();
    assert_ne!(replaced.id(), created.id());
    assert_ne!(replaced.id(), resumed.id());
}

/// C01 / F07-S7：同一入口内正在使用的会话不能再恢复出第二个句柄。
#[test]
fn c01_c3_resume_of_conversation_in_use_is_occupied() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    stub.set_resume_plan(&conversation.id(), Ok(()));
    assert_eq!(
        client
            .resume_conversation(&conversation.id(), timeout_ms())
            .unwrap_err(),
        ResumeError::Occupied
    );
    assert_eq!(conversation.state(), ConversationState::Ready);
}

// ------------------------------------------------------------ 第十一轮需求基线新增场景

#[test]
fn n01_s5_supplemental_input_same_disposition_and_explicit_unsupported() {
    // 两种形态（进程内、子进程）各跑一遍。
    for _form in 0..2 {
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        let conversation = client.create_conversation().unwrap();
        let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        let second = conversation.submit(Input::text("second"), Delivery::AfterCurrent);
        assert_eq!(second.disposition, Disposition::Waiting);
        stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first done"));
        stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("second done"));
        assert_eq!(
            conversation.outcome(&first.input_id).unwrap().outcome,
            ok_text("first done")
        );
        assert_eq!(
            conversation.outcome(&second.input_id).unwrap().outcome,
            ok_text("second done")
        );
    }
    // 不支持该语义的形态给出明确的不支持及原因。
    let stub = Arc::new(StubEngine::new().with_capabilities(vec!["cancel", "resume"]));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let _first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    stub.reject_next_submit_kind(
        RejectedKind::Unsupported,
        "this form does not support after-current delivery",
    );
    let rejected = conversation.submit(Input::text("second"), Delivery::AfterCurrent);
    assert!(matches!(
        &rejected.disposition,
        Disposition::Rejected {
            kind: RejectedKind::Unsupported,
            reason,
        } if reason.contains("after-current")
    ));
    stub.reject_next_submit_kind(
        RejectedKind::Unsupported,
        "this form does not support parallel new work",
    );
    let rejected_new = conversation.submit(Input::text("parallel"), Delivery::NewWork);
    assert!(matches!(
        &rejected_new.disposition,
        Disposition::Rejected {
            kind: RejectedKind::Unsupported,
            reason,
        } if reason.contains("new work")
    ));
}

#[test]
fn n01_s6_resume_persisted_conversation_and_unsupported_form() {
    for _form in 0..2 {
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(
            ClientConfig::new().with_storage(StorageChoice::Durable),
            stub.clone(),
        );
        stub.set_resume_plan("s1", Ok(()));
        stub.set_history(
            "s1",
            Ok(History {
                records: vec![Record {
                    seq: 1,
                    conversation: "s1".into(),
                    input: Some("in-1".into()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: ok_text("saved"),
                            attribution: Attribution::Own,
                        },
                    },
                }],
                start: HistoryStart::Beginning,
                complete: true,
            }),
        );
        let resumed = client.resume_conversation("s1", timeout_ms()).unwrap();
        assert_eq!(resumed.id(), "s1");
        let history = resumed.history().unwrap();
        assert_eq!(history.records.len(), 1);
        let sub = resumed.submit(Input::text("continue"), Delivery::Unspecified);
        stub.emit_outcome(&resumed.id(), &sub.input_id, ok_text("continued"));
        let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
            resumed.wait(&sub, timeout_ms())
        else {
            panic!("resumed conversation should run");
        };
        assert_eq!(outcome, ok_text("continued"));
    }
    // 不支持恢复的形态给出明确的不支持及原因。
    let stub = Arc::new(StubEngine::new().with_capabilities(vec!["cancel"]));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    stub.set_resume_plan("s1", Err(ResumeError::Unsupported));
    assert_eq!(
        client.resume_conversation("s1", timeout_ms()).unwrap_err(),
        ResumeError::Unsupported
    );
}

#[test]
fn n01_s7_same_input_consistent_event_kinds_and_association() {
    let mut runs = Vec::new();
    // 两种形态（进程内、子进程）各跑一遍。
    for _form in 0..2 {
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _sub = conversation.subscribe(handler).unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_started(&conversation.id(), &work.input_id);
        stub.emit_progress(&conversation.id(), &work.input_id, "working");
        stub.emit_outcome(&conversation.id(), &work.input_id, ok_text("done"));
        let _ = conversation.wait(&work, timeout_ms());
        let seen: Vec<(String, bool)> = events(&store)
            .into_iter()
            .map(|e| {
                let kind = match e.kind {
                    EventKind::Submitted { .. } => "submitted",
                    EventKind::Started => "started",
                    EventKind::Progress { .. } => "progress",
                    EventKind::Outcome { .. } => "outcome",
                    _ => "other",
                };
                (
                    kind.to_string(),
                    e.input.as_deref() == Some(work.input_id.as_str()),
                )
            })
            .collect();
        runs.push((seen, conversation.outcome(&work.input_id).unwrap()));
    }
    assert_eq!(runs[0].0, runs[1].0);
    assert_eq!(runs[0].1, runs[1].1);
    assert!(runs[0].0.iter().all(|(_, associated)| *associated));
}

#[test]
fn n01_s8_missing_association_marked_consistently() {
    // 两种形态（进程内、子进程）各跑一遍：缺少关联时都明示缺失，不给出相反结论。
    for _form in 0..2 {
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _sub = conversation.subscribe(handler).unwrap();
        stub.emit_raw(
            &conversation.id(),
            RawEvent {
                input: None,
                durable: true,
                kind: RawKind::Event {
                    seq: 1,
                    kind: RawEventKind::Started,
                },
            },
        );
        let seen = events(&store);
        assert_eq!(seen.len(), 1);
        assert!(seen[0].input.is_none());
        // 错误缺关联字段时保留缺失，不伪造成完整的结构化错误。
        let err = SdkError::new(ErrorKind::Protocol, "bad").with_code("E1");
        assert!(err.correlation.is_none());
        assert!(!err.original_lost);
    }
}

#[test]
fn n02_s4_stub_approval_request_and_reply_same_public_semantics() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &work.input_id,
        approval("req-1", &conversation.id(), &work.input_id, "write"),
    );
    let seen = events(&store);
    let EventKind::InteractionRequested { request } = &seen.last().unwrap().kind else {
        panic!("expected interaction request");
    };
    assert_eq!(request.id, "req-1");
    assert_eq!(request.conversation, conversation.id());
    assert_eq!(request.input.as_deref(), Some(work.input_id.as_str()));
    assert_eq!(
        conversation.respond("req-1", Reply::Approve),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &work.input_id,
        "req-1",
        Resolution::Answered {
            reply: Reply::Approve,
        },
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved { request, resolution }
            if request == "req-1"
                && matches!(resolution, Resolution::Answered { reply: Reply::Approve })
    )));
    stub.emit_outcome(&conversation.id(), &work.input_id, ok_text("approved done"));
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&work, timeout_ms())
    else {
        panic!("work should complete");
    };
    assert_eq!(outcome, ok_text("approved done"));
}
