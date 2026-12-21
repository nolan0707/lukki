//! 判定场景 F06—F10 的用例。

mod common;
use agent006_sdk_contract::contract::*;
use agent006_sdk_contract::stubs::{StubEngine, open_stub};
use common::*;
use std::collections::BTreeSet;
use std::sync::Arc;

// ------------------------------------------------------------ F06

#[test]
fn f06_s1_cancel_affects_only_target_conversation() {
    let (client, stub) = open_stub(ClientConfig::new());
    let a = client.create_conversation().unwrap();
    let b = client.create_conversation().unwrap();
    let sub_a = a.submit(Input::text("work"), Delivery::Unspecified);
    let sub_b = b.submit(Input::text("other"), Delivery::Unspecified);
    let receipt = a.cancel(Timeout::from_secs(5)).unwrap();
    assert_eq!(
        receipt,
        CancelOutcome::Accepted {
            scope: CancelScope::Conversation
        }
    );
    stub.emit_outcome(
        &a.id(),
        &sub_a.input_id,
        Outcome::Cancelled {
            reason: "cancel requested".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) = a.wait(&sub_a, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(
        outcome,
        Outcome::Cancelled {
            reason: "cancel requested".into()
        }
    );
    stub.emit_outcome(&b.id(), &sub_b.input_id, ok_text("b done"));
    let WaitOutcome::Completed(SettledOutcome { outcome: ob, .. }) = b.wait(&sub_b, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(ob, ok_text("b done"));
}

#[test]
fn f06_s1_cancel_rejected_is_reported_as_rejected() {
    let stub = Arc::new(StubEngine::new().with_cancel_rejected("nothing to cancel"));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    assert_eq!(
        conversation.cancel(Timeout::from_secs(5)).unwrap(),
        CancelOutcome::Rejected {
            reason: "nothing to cancel".into()
        }
    );
}

#[test]
fn f06_s2_client_wide_scope_is_visible() {
    let stub = Arc::new(StubEngine::new().with_cancel_scope(CancelScope::Client));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let a = client.create_conversation().unwrap();
    let b = client.create_conversation().unwrap();
    let sub_a = a.submit(Input::text("a"), Delivery::Unspecified);
    let sub_b = b.submit(Input::text("b"), Delivery::Unspecified);
    assert_eq!(client.cancel_scope(), CancelScope::Client);
    let receipt = a.cancel(Timeout::from_secs(5)).unwrap();
    assert_eq!(
        receipt,
        CancelOutcome::Accepted {
            scope: CancelScope::Client
        }
    );
    stub.emit_outcome(
        &a.id(),
        &sub_a.input_id,
        Outcome::Cancelled {
            reason: "cancel requested".into(),
        },
    );
    stub.emit_outcome(
        &b.id(),
        &sub_b.input_id,
        Outcome::Cancelled {
            reason: "cancel requested".into(),
        },
    );
    assert_eq!(
        a.outcome(&sub_a.input_id).unwrap().outcome,
        Outcome::Cancelled {
            reason: "cancel requested".into()
        }
    );
    assert_eq!(
        b.outcome(&sub_b.input_id).unwrap().outcome,
        Outcome::Cancelled {
            reason: "cancel requested".into()
        }
    );
}

#[test]
fn f06_s3_close_idempotent_and_rejects_submit_as_closed() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let first = client.close(timeout_ms());
    assert_eq!(first, CloseOutcome::Completed);
    assert_eq!(client.close(timeout_ms()), first);
    assert_eq!(stub.shutdown_calls(), 1);
    assert_eq!(client.state(), ClientState::Closed);
    let rejected = conversation.submit(Input::text("x"), Delivery::Unspecified);
    match rejected.disposition {
        Disposition::Rejected { kind, reason } => {
            assert_eq!(kind, RejectedKind::Closed);
            assert!(reason.to_lowercase().contains("closed"), "{reason}");
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn f06_s4_close_timeout_reported_and_no_more_events() {
    let stub = Arc::new(
        StubEngine::new().with_shutdown_plan(vec![CloseOutcome::timed_out("runtime did not exit")]),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let sub = conversation.subscribe(handler).unwrap();
    let report = client.close(timeout_ms());
    assert_eq!(
        report,
        CloseOutcome::TimedOut {
            reason: "runtime did not exit".into()
        }
    );
    assert_eq!(
        sub.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::ClientClosed
        }
    );
    let before = items(&store).len();
    stub.emit_progress(&conversation.id(), "in-1", "late");
    assert_eq!(items(&store).len(), before);
    assert!(signals(&store).iter().any(|s| matches!(
        s,
        StreamSignal::Closed {
            reason: CloseReason::ClientClosed
        }
    )));
}

#[test]
fn f06_s5_closing_subscription_leaves_other_subscribers_and_work() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store1, h1) = collector();
    let (store2, h2) = collector();
    let sub1 = conversation.subscribe(h1).unwrap();
    let _sub2 = conversation.subscribe(h2).unwrap();
    sub1.close();
    assert_eq!(
        sub1.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::SubscriptionEnded
        }
    );
    let n1 = items(&store1).len();
    let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
    stub.emit_progress(&conversation.id(), &sub.input_id, "still running");
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
    assert_eq!(items(&store1).len(), n1);
    assert!(
        events(&store2)
            .iter()
            .any(|e| matches!(e.kind, EventKind::Outcome { .. }))
    );
    assert_eq!(conversation.state(), ConversationState::Ready);
}

// ------------------------------------------------------------ F07

#[test]
fn f07_s1_resume_history_readable_and_can_continue() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    stub.set_resume_plan("s-old", Ok(()));
    stub.set_history(
        "s-old",
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: "s-old".into(),
                input: Some("in-old".into()),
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
    let conversation = client.resume_conversation("s-old", timeout_ms()).unwrap();
    assert_eq!(conversation.id(), "s-old");
    let history = conversation.history().unwrap();
    assert_eq!(history.records.len(), 1);
    let sub = conversation.submit(Input::text("next"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("fresh"));
    assert_eq!(
        conversation.outcome(&sub.input_id).unwrap().outcome,
        ok_text("fresh")
    );
}

#[test]
fn f07_s2_interrupted_work_not_rerun() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    stub.set_resume_plan("s-int", Ok(()));
    stub.set_history(
        "s-int",
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: "s-int".into(),
                input: Some("in-old".into()),
                kind: RecordKind::Outcome {
                    settled: SettledOutcome {
                        outcome: Outcome::Interrupted,
                        attribution: Attribution::Own,
                    },
                },
            }],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let conversation = client.resume_conversation("s-int", timeout_ms()).unwrap();
    let history = conversation.history().unwrap();
    assert_eq!(
        history.records[0].kind,
        RecordKind::Outcome {
            settled: SettledOutcome {
                outcome: Outcome::Interrupted,
                attribution: Attribution::Own,
            },
        }
    );
    assert_eq!(
        stub.submit_calls(),
        0,
        "resume must not auto re-execute work"
    );
    assert!(conversation.outcome("in-old").is_none());
    let sub = conversation.submit(Input::text("explicit"), Delivery::Unspecified);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    assert_eq!(stub.submit_calls(), 1);
}

#[test]
fn f07_s3_old_request_ids_not_answered_on_resumed_conversation() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let old = client.create_conversation().unwrap();
    let sub = old.submit(Input::text("work"), Delivery::Unspecified);
    stub.emit_request(
        &conversation_id(&old),
        &sub.input_id,
        approval("old-req", &old.id(), &sub.input_id, "bash"),
    );
    stub.set_resume_plan("s-resumed", Ok(()));
    let resumed = client
        .resume_conversation("s-resumed", timeout_ms())
        .unwrap();
    assert!(matches!(
        resumed.respond("old-req", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    let s2 = resumed.submit(Input::text("new"), Delivery::Unspecified);
    assert_eq!(
        s2.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
}

fn conversation_id(s: &Conversation) -> String {
    s.id()
}

#[test]
fn f07_s4_replace_invalidates_old_handle_and_subscription() {
    let (client, stub) = open_stub(ClientConfig::new());
    let old = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let old_sub = old.subscribe(handler).unwrap();
    let new = old.replace().unwrap();
    assert_ne!(new.id(), old.id());
    assert_eq!(old.state(), ConversationState::Replaced);
    // 接替会话的事件经 SDK 交给接替会话自己的订阅，不会送到旧句柄的订阅上。
    let (new_store, new_handler) = collector();
    let _new_sub = new.subscribe(new_handler).unwrap();
    stub.emit_progress(&new.id(), "in-x", "after replace");
    let received = events(&new_store);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].conversation, new.id());
    assert_eq!(received[0].input.as_deref(), Some("in-x"));
    assert_eq!(
        old_sub.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::Replaced
        }
    );
    assert_eq!(old.history(), Err(HistoryError::Invalidated));
    assert!(old.subscribe(|_: &StreamItem| Ok(())).is_err());
    let before = items(&store).len();
    stub.emit_progress(&old.id(), "in-x", "old");
    assert_eq!(items(&store).len(), before);
    stub.emit_progress(&new.id(), "in-x", "new");
    assert_eq!(
        items(&store).len(),
        before,
        "old subscription ends on replace; new conversation has no subscriber, so store stays unchanged"
    );
    let sub = new.submit(Input::text("go"), Delivery::Unspecified);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
}

#[test]
fn f07_s5_resume_not_found() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    assert_eq!(
        client
            .resume_conversation("missing", timeout_ms())
            .unwrap_err(),
        ResumeError::NotFound
    );
    assert_eq!(
        client.create_conversation().unwrap().state(),
        ConversationState::Ready
    );
}

#[test]
fn f07_s6_resume_corrupted() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    stub.set_resume_plan("bad", Err(ResumeError::Corrupted));
    assert_eq!(
        client.resume_conversation("bad", timeout_ms()).unwrap_err(),
        ResumeError::Corrupted
    );
}

#[test]
fn f07_s7_resume_occupied() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    stub.set_resume_plan("busy", Err(ResumeError::Occupied));
    assert_eq!(
        client
            .resume_conversation("busy", timeout_ms())
            .unwrap_err(),
        ResumeError::Occupied
    );
}

// ------------------------------------------------------------ F08

#[test]
fn f08_s1_inner_failure_keeps_connection_usable() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    let failed = Outcome::Failed {
        kind: OutcomeFailure::Error,
        reason: "inner".into(),
    };
    stub.emit_outcome(&conversation.id(), &sub.input_id, failed.clone());
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(outcome, failed);
    let next = conversation.submit(Input::text("again"), Delivery::Unspecified);
    assert_eq!(
        next.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: conversation.id(),
                input: Some(sub.input_id.clone()),
                kind: RecordKind::Outcome {
                    settled: SettledOutcome {
                        outcome: failed.clone(),
                        attribution: Attribution::Own,
                    },
                },
            }],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    assert!(matches!(
        &conversation.history().unwrap().records[0].kind,
        RecordKind::Outcome {
            settled: SettledOutcome {
                outcome: Outcome::Failed {
                    kind: OutcomeFailure::Error,
                    ..
                },
                ..
            }
        }
    ));
}

#[test]
fn f08_s2_transport_drop_is_unknown_not_success_no_retry() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Unknown {
            cause: Some(SdkError::new(ErrorKind::Transport, "connection lost")),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!();
    };
    assert!(matches!(outcome, Outcome::Unknown { .. }));
    assert_eq!(stub.submit_calls(), 1, "unknown result must not auto retry");
    match conversation.outcome(&sub.input_id).unwrap().outcome {
        Outcome::Unknown { cause } => assert_eq!(cause.unwrap().kind, ErrorKind::Transport),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn f08_s3_protocol_violation_reports_locator() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    stub.set_history(
        &conversation.id(),
        Err(HistoryError::Sdk(
            SdkError::new(ErrorKind::Protocol, "invalid frame").with_detail("frame 3"),
        )),
    );
    match conversation.history().unwrap_err() {
        HistoryError::Sdk(err) => {
            assert_eq!(err.kind, ErrorKind::Protocol);
            assert_eq!(err.detail.as_deref(), Some("frame 3"));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn f08_s4_wait_timeout_does_not_cancel_work() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("slow"), Delivery::Unspecified);
    assert_eq!(
        conversation.wait(&sub, Timeout::from_millis(5)),
        WaitOutcome::TimedOut
    );
    assert_eq!(conversation.state(), ConversationState::Ready);
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("later"));
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!("work must not be cancelled by local timeout");
    };
    assert_eq!(outcome, ok_text("later"));
}

#[test]
fn f08_s5_connection_drop_during_interaction_no_implicit_approval() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "req-1",
        Resolution::Cancelled,
    );
    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Unknown {
            cause: Some(SdkError::new(ErrorKind::Transport, "connection lost")),
        },
    );
    assert!(matches!(
        conversation.respond("req-1", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: conversation.id(),
                input: Some(sub.input_id.clone()),
                kind: RecordKind::InteractionResolved {
                    request: "req-1".into(),
                    resolution: Resolution::Cancelled,
                },
            }],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    assert!(matches!(
        &conversation.history().unwrap().records[0].kind,
        RecordKind::InteractionResolved {
            resolution: Resolution::Cancelled,
            ..
        }
    ));
}

#[test]
fn f08_s6_handler_failure_fails_subscription_work_continues() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let failing = |_: &StreamItem| -> Result<(), String> { Err("consumer crashed".into()) };
    let sub = conversation.subscribe(failing).unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    assert_eq!(
        sub.status(),
        SubscriptionStatus::Failed {
            reason: "consumer crashed".into()
        }
    );
    stub.emit_outcome(&conversation.id(), &work.input_id, ok_text("still done"));
    assert_eq!(
        conversation.outcome(&work.input_id).unwrap().outcome,
        ok_text("still done")
    );
}

#[test]
fn f08_s7_text_only_error_marks_original_lost() {
    let err = SdkError::text_only(ErrorKind::Protocol, "cannot parse");
    assert!(err.original_lost);
    assert!(err.detail.is_none());
    let structured = SdkError::new(ErrorKind::Protocol, "bad").with_detail("code=7");
    assert!(!structured.original_lost);
    assert_eq!(structured.detail.as_deref(), Some("code=7"));
}

// ------------------------------------------------------------ F09

#[test]
fn f09_s1_version_and_capabilities_visible() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let version = client.version();
    assert!(!version.sdk.is_empty());
    assert_eq!(version.engine.as_deref(), Some("stub-engine 1.0"));
    let caps = client.capabilities();
    assert!(caps.reported);
    assert!(caps.status("cancel") == CapabilityStatus::Supported);
}

#[test]
fn f09_s2_unknown_capability_preserved_and_conversation_works() {
    let stub = Arc::new(
        StubEngine::new()
            .with_capabilities(vec!["cancel", "future-cap"])
            .with_unknown_capability("mystery", "42"),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let caps = client.capabilities();
    assert!(caps.status("cancel") == CapabilityStatus::Supported);
    assert!(caps.status("future-cap") == CapabilityStatus::Supported);
    assert_eq!(caps.unknown.get("mystery").map(String::as_str), Some("42"));
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
}

#[test]
fn f09_s3_missing_capability_rejects_without_partial_effect() {
    let stub = Arc::new(StubEngine::new().with_capabilities(vec!["after-current"]));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let err = conversation.cancel(Timeout::from_secs(5)).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Unsupported);
    assert_eq!(stub.cancel_calls(), 0);
    assert_eq!(
        conversation.replace().unwrap_err().kind,
        ErrorKind::Unsupported
    );
    assert_eq!(conversation.state(), ConversationState::Ready);
}

#[test]
fn f09_s4_experimental_and_deprecated_entries_visible() {
    let stub = Arc::new(
        StubEngine::new()
            .with_entry_status(&ENTRY_CANCEL, EntryStatus::Experimental)
            .with_entry_status(
                &EntryName::Other("compact".into()),
                EntryStatus::Deprecated {
                    replacement: Some("trim".into()),
                    usable: true,
                },
            ),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    assert_eq!(
        client.entry_status(&ENTRY_CANCEL),
        EntryStatus::Experimental
    );
    let status = client.entry_status(&EntryName::Other("compact".into()));
    assert_eq!(
        status,
        EntryStatus::Deprecated {
            replacement: Some("trim".into()),
            usable: true
        }
    );
    let conversation = client.create_conversation().unwrap();
    assert!(matches!(
        conversation.cancel(Timeout::from_secs(5)).unwrap(),
        CancelOutcome::Accepted { .. }
    ));
}

#[test]
fn f09_s5_extension_failure_reason_and_no_fallback_combo() {
    let stub = Arc::new(StubEngine::new().with_extensions(vec![ExtensionInfo {
        name: "danger-plugin".into(),
        state: ExtensionState::Rejected {
            reason: "missing required extension host".into(),
        },
    }]));
    let client = Client::open_with(
        ClientConfig::new().with_extensions(vec![ExtensionSpec::new("danger-plugin", "local")]),
        stub.clone(),
    );
    let ext = client.extensions();
    assert_eq!(ext.len(), 1);
    assert_eq!(
        ext[0].state,
        ExtensionState::Rejected {
            reason: "missing required extension host".into()
        }
    );
    assert_eq!(
        client.effective_tools(),
        BTreeSet::from(["read".to_string(), "write".to_string()])
    );

    let stub2 = Arc::new(StubEngine::new().with_start_failure(
        OpenFailureKind::Configuration,
        "invalid extension combination",
    ));
    let client2 = Client::open_with(ClientConfig::new(), stub2);
    assert_eq!(client2.state(), ClientState::Failed);
    assert_eq!(
        client2.failure().unwrap().kind,
        OpenFailureKind::Configuration
    );
}

#[test]
fn f09_s6_deprecated_rejected_has_replacement_no_partial_effect() {
    let stub = Arc::new(StubEngine::new().with_entry_status(
        &ENTRY_CANCEL,
        EntryStatus::Deprecated {
            replacement: Some("cancel_work".into()),
            usable: false,
        },
    ));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let err = conversation.cancel(Timeout::from_secs(5)).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Unsupported);
    assert!(err.message.contains("cancel_work"), "{}", err.message);
    assert_eq!(stub.cancel_calls(), 0);
    assert_eq!(conversation.state(), ConversationState::Ready);
}

#[test]
fn f09_c8_deprecated_rejected_replace_entry_not_usable() {
    let stub = Arc::new(StubEngine::new().with_entry_status(
        &ENTRY_REPLACE,
        EntryStatus::Deprecated {
            replacement: Some("fork_conversation".into()),
            usable: false,
        },
    ));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let err = conversation.replace().unwrap_err();
    assert_eq!(err.kind, ErrorKind::Unsupported);
    assert!(err.message.contains("fork_conversation"), "{}", err.message);
    assert_eq!(conversation.state(), ConversationState::Ready);
}

#[test]
fn f09_s7_unreported_capabilities_and_trust_boundary() {
    let stub = Arc::new(StubEngine::new().without_capabilities());
    let client = Client::open_with(ClientConfig::new(), stub);
    let caps = client.capabilities();
    assert!(!caps.reported);
    assert!(caps.names.is_empty());
    let trust = client.trust_boundary();
    assert!(trust.same_privileges);
    assert!(!trust.accessible_data.is_empty());
    assert!(!trust.description.is_empty());
}

// ------------------------------------------------------------ F10

#[test]
fn f10_s1_diagnostics_bounded_and_marked_truncated() {
    let stub = Arc::new(StubEngine::new().with_diagnostics("0123456789abcdef"));
    let client = Client::open_with(ClientConfig::new().with_diagnostics_limit(5), stub.clone());
    let diag = client.diagnostics();
    assert_eq!(diag.limit, 5);
    assert!(diag.truncated);
    assert_eq!(diag.tail, "bcdef");
    assert_eq!(diag.tail.chars().count(), 5);

    let stub2 = Arc::new(StubEngine::new().with_diagnostics("short"));
    let client2 = Client::open_with(ClientConfig::new().with_diagnostics_limit(64), stub2);
    let diag2 = client2.diagnostics();
    assert!(!diag2.truncated);
    assert_eq!(diag2.tail, "short");
}

#[test]
fn f10_s2_extension_tool_changes_visible() {
    let stub = Arc::new(
        StubEngine::new()
            .with_tools(&["read", "write", "deploy"])
            .with_extensions(vec![ExtensionInfo {
                name: "deploy-ext".into(),
                state: ExtensionState::Loaded,
            }]),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    assert!(client.effective_tools().contains("deploy"));
    assert_eq!(client.extensions()[0].state, ExtensionState::Loaded);

    let stub2 = Arc::new(
        StubEngine::new()
            .with_tools(&["read", "deploy"])
            .with_extensions(vec![ExtensionInfo {
                name: "hide-write".into(),
                state: ExtensionState::Loaded,
            }]),
    );
    let client2 = Client::open_with(ClientConfig::new(), stub2);
    assert!(!client2.effective_tools().contains("write"));
}

#[test]
fn f10_s3_rejected_extension_has_no_effect_on_tools() {
    let stub = Arc::new(
        StubEngine::new()
            .with_tools(&["read"])
            .with_extensions(vec![ExtensionInfo {
                name: "bad-ext".into(),
                state: ExtensionState::Rejected {
                    reason: "not trusted".into(),
                },
            }]),
    );
    let client = Client::open_with(ClientConfig::new(), stub);
    assert_eq!(
        client.extensions()[0].state,
        ExtensionState::Rejected {
            reason: "not trusted".into()
        }
    );
    assert!(client.effective_tools().contains("read"));
    // 被拒绝的扩展不引入任何工具：生效集合与桩报告的一致。
    assert_eq!(
        client.effective_tools(),
        std::collections::BTreeSet::from(["read".to_string()])
    );
}

// ------------------------------------------------------------ 第十一轮需求基线新增场景

#[test]
fn f08_s8_cancelled_outcome_carries_reason_and_is_not_failure() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
    stub.emit_outcome(
        &conversation.id(),
        &work.input_id,
        Outcome::Cancelled {
            reason: "cancel accepted; grace elapsed".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&work, timeout_ms())
    else {
        panic!("cancelled work should settle");
    };
    assert_eq!(
        outcome,
        Outcome::Cancelled {
            reason: "cancel accepted; grace elapsed".into()
        }
    );
    assert!(!matches!(
        outcome,
        Outcome::Failed { .. } | Outcome::Succeeded(_)
    ));
    let seen = events(&store);
    assert!(seen.iter().any(|e| matches!(
        &e.kind,
        EventKind::Outcome { settled }
            if matches!(&settled.outcome, Outcome::Cancelled { reason } if reason.contains("grace"))
    )));
}

#[test]
fn f08_s9_structured_error_keeps_kind_correlation_and_code() {
    let err = SdkError::new(ErrorKind::Protocol, "invalid frame")
        .with_code("E_FRAME")
        .with_correlation("req-7")
        .with_detail("frame 3");
    assert_eq!(err.kind, ErrorKind::Protocol);
    assert_eq!(err.code.as_deref(), Some("E_FRAME"));
    assert_eq!(err.correlation.as_deref(), Some("req-7"));
    assert_eq!(err.detail.as_deref(), Some("frame 3"));
    assert!(!err.original_lost);
    // 文本回退时标明原始结构化信息已丢失，不能当作完整结构化错误。
    let lost = SdkError::text_only(ErrorKind::Protocol, "E_FRAME req-7 invalid frame");
    assert!(lost.original_lost);
    assert!(lost.code.is_none());
    assert!(lost.correlation.is_none());
}

#[test]
fn f08_s10_entry_creation_or_start_failure_has_own_category() {
    for kind in [OpenFailureKind::Startup, OpenFailureKind::Configuration] {
        let stub = Arc::new(StubEngine::new().with_start_failure(kind, "entry failed"));
        let client = Client::open_with(ClientConfig::new(), stub);
        let failure = client.failure().expect("failure");
        assert_eq!(failure.kind, kind);
        let err = client.create_conversation().unwrap_err();
        assert_eq!(err.kind, ErrorKind::Startup);
        for other in [
            ErrorKind::Transport,
            ErrorKind::Protocol,
            ErrorKind::Timeout,
            ErrorKind::Cancelled,
            ErrorKind::Unsupported,
        ] {
            assert_ne!(err.kind, other);
        }
    }
}

#[test]
fn f08_s11_cancelled_work_is_classified_as_cancelled() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
    assert!(matches!(
        conversation.cancel(Timeout::from_secs(2)),
        Ok(CancelOutcome::Accepted { .. })
    ));
    stub.emit_outcome(
        &conversation.id(),
        &work.input_id,
        Outcome::Cancelled {
            reason: "stopped at safe point".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&work, timeout_ms())
    else {
        panic!("cancelled work should settle");
    };
    assert!(matches!(outcome, Outcome::Cancelled { .. }));
    for other in [
        OutcomeFailure::Error,
        OutcomeFailure::Denied,
        OutcomeFailure::TimedOut,
    ] {
        assert!(!matches!(&outcome, Outcome::Failed { kind, .. } if *kind == other));
    }
}

#[test]
fn f09_s8_version_mismatch_is_explicit_not_silent() {
    let stub = Arc::new(
        StubEngine::new()
            .with_version(Some("0.9.0"))
            .with_capabilities(vec!["resume"]),
    );
    let client = Client::open_with(ClientConfig::new(), stub);
    assert_eq!(client.version().engine.as_deref(), Some("0.9.0"));
    assert_eq!(
        client.capabilities().status("cancel"),
        CapabilityStatus::Unsupported
    );
    let conversation = client.create_conversation().unwrap();
    assert_eq!(
        conversation.cancel(timeout_ms()).unwrap_err().kind,
        ErrorKind::Unsupported
    );
    assert_eq!(
        conversation.replace().unwrap_err().kind,
        ErrorKind::Unsupported
    );
    // 入口仍可按普通提交工作，没有静默降级为其他语义。
    let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
}

#[test]
fn f09_s9_extension_load_failure_visible_without_fallback() {
    let stub = Arc::new(
        StubEngine::new()
            .with_tools(&["read"])
            .with_extensions(vec![ExtensionInfo {
                name: "broken-ext".into(),
                state: ExtensionState::Failed {
                    reason: "invalid manifest".into(),
                },
            }]),
    );
    let client = Client::open_with(ClientConfig::new(), stub);
    assert_eq!(
        client.extensions()[0].state,
        ExtensionState::Failed {
            reason: "invalid manifest".into()
        }
    );
    // 不回退到未声明的组合：工具集合保持声明前的内容。
    assert_eq!(
        client.effective_tools(),
        BTreeSet::from(["read".to_string()])
    );
}

#[test]
fn f09_s10_extension_provider_reads_trust_boundary() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let boundary = client.trust_boundary();
    assert!(boundary.same_privileges);
    assert!(boundary.accessible_data.iter().any(|d| d == "workspace"));
    assert!(boundary.accessible_data.iter().any(|d| d == "environment"));
    assert!(!boundary.description.is_empty());
}

#[test]
fn f10_s4_runtime_diagnostics_with_failure_bounded_and_marked() {
    let (client, stub) = open_stub(ClientConfig::new().with_diagnostics_limit(10));
    let conversation = client.create_conversation().unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.set_diagnostics("0123456789abcdefghij");
    stub.emit_outcome(
        &conversation.id(),
        &work.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            reason: "runtime crashed".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&work, timeout_ms())
    else {
        panic!("failed work should settle");
    };
    assert_eq!(
        outcome,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            reason: "runtime crashed".into()
        }
    );
    let diag = client.diagnostics();
    assert!(diag.truncated);
    assert_eq!(diag.limit, 10);
    assert_eq!(diag.tail, "abcdefghij");
}

#[test]
fn f10_s5_runtime_extension_change_visible_in_effective_state() {
    let stub = Arc::new(StubEngine::new().with_tools(&["read", "write"]));
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    assert!(client.effective_tools().contains("write"));
    stub.set_tools(&["read", "deploy"]);
    stub.set_trust_boundary(TrustBoundary {
        same_privileges: false,
        accessible_data: vec!["workspace".into()],
        description: "deploy extension runs sandboxed".into(),
    });
    stub.set_extensions(vec![ExtensionInfo {
        name: "deploy-ext".into(),
        state: ExtensionState::Loaded,
    }]);
    let tools = client.effective_tools();
    assert!(tools.contains("deploy"));
    assert!(!tools.contains("write"));
    let boundary = client.trust_boundary();
    assert!(!boundary.same_privileges);
    assert_eq!(boundary.accessible_data, vec!["workspace".to_string()]);
    assert_eq!(client.extensions()[0].state, ExtensionState::Loaded);
}

#[test]
fn f10_s6_extension_failed_visible_to_provider_and_observer() {
    let stub = Arc::new(
        StubEngine::new()
            .with_tools(&["read"])
            .with_extensions(vec![ExtensionInfo {
                name: "load-fail-ext".into(),
                state: ExtensionState::Failed {
                    reason: "missing dependency".into(),
                },
            }]),
    );
    let client = Client::open_with(ClientConfig::new(), stub);
    assert_eq!(
        client.extensions()[0].state,
        ExtensionState::Failed {
            reason: "missing dependency".into()
        }
    );
    assert!(!client.effective_tools().contains("load-fail-ext-tool"));
    assert_eq!(
        client.effective_tools(),
        BTreeSet::from(["read".to_string()])
    );
}
