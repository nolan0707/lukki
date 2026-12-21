//! 判定场景 F01—F05 的用例。

mod common;
use agent006_sdk_contract::contract::*;
use agent006_sdk_contract::stubs::{StubEngine, open_stub};
use common::*;
use std::collections::BTreeMap;
use std::sync::Arc;

// ------------------------------------------------------------ F01

#[test]
fn f01_s1_valid_config_gives_usable_entry() {
    let (client, stub) = open_stub(ClientConfig::new().with_cwd("/work"));
    assert_eq!(client.state(), ClientState::Ready);
    let conversation = client.create_conversation().expect("conversation");
    let sub = conversation.submit(Input::text("hello"), Delivery::Unspecified);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("hi"));
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!("expected completed");
    };
    assert_eq!(outcome, ok_text("hi"));
}

#[test]
fn f01_s2_invalid_component_reports_failure_and_stays_failed() {
    let stub =
        Arc::new(StubEngine::new().with_start_failure(OpenFailureKind::Startup, "no such program"));
    let client = Client::open_with(ClientConfig::new().with_program("/no/such/program"), stub);
    assert_eq!(client.state(), ClientState::Failed);
    assert_eq!(
        client.failure(),
        Some(Failure {
            kind: OpenFailureKind::Startup,
            message: "no such program".into()
        })
    );
    let err = client.create_conversation().unwrap_err();
    assert_eq!(err.kind, ErrorKind::Startup);
    assert_eq!(client.state(), ClientState::Failed);
    assert_eq!(
        client.create_conversation().unwrap_err().kind,
        ErrorKind::Startup
    );
}

#[test]
fn f01_s3_default_sources_visible_and_explicit_removes_them() {
    let (client, _stub) = open_stub(ClientConfig::new());
    let eff = client.effective_config();
    assert!(eff.sources.iter().any(|s| s.name == "user-settings"));
    assert!(eff.env.contains_key("PATH"));

    let (client2, _stub2) =
        open_stub(ClientConfig::new().with_config_sources(ConfigSourceChoice::Explicit));
    let eff2 = client2.effective_config();
    assert!(!eff2.sources.iter().any(|s| s.name == "user-settings"));
}

#[test]
fn f01_s4_explicit_sources_and_env() {
    let (client, _stub) = open_stub(
        ClientConfig::new()
            .with_config_sources(ConfigSourceChoice::Explicit)
            .with_env(vec![("PATH", "/custom/bin")]),
    );
    let eff = client.effective_config();
    assert!(eff.sources.iter().all(|s| s.name != "user-settings"));
    assert_eq!(eff.env.get("PATH").map(String::as_str), Some("/custom/bin"));
}

// ------------------------------------------------------------ F02

#[test]
fn f02_s1_submit_text_and_get_result() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("hello"), Delivery::Unspecified);
    assert_eq!(
        sub.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("world"));
    let WaitOutcome::Completed(SettledOutcome {
        outcome,
        attribution,
    }) = conversation.wait(&sub, timeout_ms())
    else {
        panic!("expected completed");
    };
    assert_eq!(outcome, ok_text("world"));
    assert_eq!(attribution, Attribution::Own);
}

#[test]
fn f02_s2_second_input_does_not_steal_first_result() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    assert_eq!(
        first.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
    let second = conversation.submit(Input::text("second"), Delivery::AfterCurrent);
    assert_eq!(second.disposition, Disposition::Waiting);
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("one"));
    stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("two"));
    let WaitOutcome::Completed(SettledOutcome { outcome: o1, .. }) =
        conversation.wait(&first, timeout_ms())
    else {
        panic!();
    };
    let WaitOutcome::Completed(SettledOutcome { outcome: o2, .. }) =
        conversation.wait(&second, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(o1, ok_text("one"));
    assert_eq!(o2, ok_text("two"));
}

#[test]
fn f02_s3_continuous_conversation_three_inputs() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    for round in 0..3 {
        let sub = conversation.submit(Input::text(&format!("r{round}")), Delivery::Unspecified);
        assert_eq!(
            sub.disposition,
            Disposition::Started {
                delivery: EffectiveDelivery::Normal
            }
        );
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            ok_text(&format!("done{round}")),
        );
        let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
            conversation.wait(&sub, timeout_ms())
        else {
            panic!("round {round}");
        };
        assert_eq!(outcome, ok_text(&format!("done{round}")));
        assert_eq!(conversation.state(), ConversationState::Ready);
    }
}

#[test]
fn f02_s4_engine_exit_settles_input_and_conversation_state_visible() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
    stub.emit_state(
        &conversation.id(),
        Some(&sub.input_id),
        ConversationState::Terminated,
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!("expected terminal result");
    };
    match outcome {
        Outcome::Failed { reason, .. } => assert!(!reason.is_empty()),
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(conversation.state(), ConversationState::Terminated);
    let again = conversation.submit(Input::text("more"), Delivery::Unspecified);
    assert!(matches!(again.disposition, Disposition::Rejected { .. }));
}

#[test]
fn f02_s5_command_result_keeps_command_identity() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(
        Input::command("compact", &["--force"]),
        Delivery::Unspecified,
    );
    let command_result = Outcome::Succeeded(CompletionKind::Command {
        name: "compact".into(),
        exit: 0,
        output: "ok".into(),
    });
    stub.emit_outcome(&conversation.id(), &sub.input_id, command_result.clone());
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(outcome, command_result);
    assert!(matches!(
        outcome,
        Outcome::Succeeded(CompletionKind::Command { .. })
    ));
    let text = conversation.submit(Input::text("plain"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &text.input_id, ok_text("text"));
    let WaitOutcome::Completed(SettledOutcome {
        outcome: text_out, ..
    }) = conversation.wait(&text, timeout_ms())
    else {
        panic!();
    };
    assert_ne!(text_out, command_result);
}

#[test]
fn f02_s6_ambiguous_attribution_is_marked() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let first = conversation.submit(Input::text("a"), Delivery::Unspecified);
    let later = conversation.submit(Input::text("b"), Delivery::AfterCurrent);
    stub.emit_outcome_with(
        &conversation.id(),
        &first.input_id,
        ok_text("mixed"),
        Attribution::Ambiguous,
        true,
    );
    let WaitOutcome::Completed(SettledOutcome { attribution, .. }) =
        conversation.wait(&first, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(attribution, Attribution::Ambiguous);
    assert_eq!(
        conversation.outcome(&first.input_id).unwrap().attribution,
        Attribution::Ambiguous
    );
    stub.emit_outcome(&conversation.id(), &later.input_id, ok_text("own"));
    assert_eq!(
        conversation.outcome(&later.input_id).unwrap().attribution,
        Attribution::Own
    );
    assert!(conversation.outcome("in-missing").is_none());
}

#[test]
fn f02_s7_inner_failure_keeps_conversation_usable() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("fail"), Delivery::Unspecified);
    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            reason: "tool crashed".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(
        outcome,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            reason: "tool crashed".into()
        }
    );
    assert_eq!(conversation.state(), ConversationState::Ready);
    let next = conversation.submit(Input::text("next"), Delivery::Unspecified);
    assert_eq!(
        next.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::Normal
        }
    );
}

#[test]
fn f02_s8_records_and_events_associate_two_inputs_and_drop_rejected() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();

    let a = conversation.submit(Input::text("a"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &a.input_id, ok_text("ra"));
    let b = conversation.submit(Input::text("b"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &b.input_id, ok_text("rb"));
    stub.reject_next_submit("not now");
    let c = conversation.submit(Input::text("c"), Delivery::Unspecified);
    assert!(matches!(c.disposition, Disposition::Rejected { .. }));

    let evs = events(&store);
    for (input, _text) in [(&a.input_id, "ra"), (&b.input_id, "rb")] {
        assert!(
            evs.iter()
                .any(|e| e.input.as_deref() == Some(input.as_str())
                    && matches!(e.kind, EventKind::Submitted { .. }))
        );
        assert!(
            evs.iter()
                .any(|e| e.input.as_deref() == Some(input.as_str())
                    && matches!(e.kind, EventKind::Outcome { .. }))
        );
    }

    let records = vec![
        Record {
            seq: 1,
            conversation: conversation.id(),
            input: Some(a.input_id.clone()),
            kind: RecordKind::Submitted {
                disposition: Disposition::Started {
                    delivery: EffectiveDelivery::Normal,
                },
            },
        },
        Record {
            seq: 2,
            conversation: conversation.id(),
            input: Some(a.input_id.clone()),
            kind: RecordKind::Outcome {
                settled: SettledOutcome {
                    outcome: ok_text("ra"),
                    attribution: Attribution::Own,
                },
            },
        },
        Record {
            seq: 3,
            conversation: conversation.id(),
            input: Some(b.input_id.clone()),
            kind: RecordKind::Submitted {
                disposition: Disposition::Started {
                    delivery: EffectiveDelivery::Normal,
                },
            },
        },
        Record {
            seq: 4,
            conversation: conversation.id(),
            input: Some(b.input_id.clone()),
            kind: RecordKind::Outcome {
                settled: SettledOutcome {
                    outcome: ok_text("rb"),
                    attribution: Attribution::Own,
                },
            },
        },
    ];
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records,
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let history = conversation.history().unwrap();
    assert_eq!(history.records.len(), 4);
    assert!(
        history
            .records
            .iter()
            .all(|r| r.input.as_deref() != Some(c.input_id.as_str()))
    );
    assert!(
        history
            .records
            .iter()
            .any(|r| r.input.as_deref() == Some(a.input_id.as_str()))
    );
    assert!(
        history
            .records
            .iter()
            .any(|r| r.input.as_deref() == Some(b.input_id.as_str()))
    );
}

#[test]
fn f02_c6_engine_receives_submitted_input_content() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let _ = conversation.submit(Input::text("hello"), Delivery::Unspecified);
    let _ = conversation.submit(
        Input::command("deploy", &["--dry-run", "prod"]),
        Delivery::Unspecified,
    );
    let got = stub.submitted_inputs();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].0, Input::text("hello"));
    assert_eq!(got[1].0, Input::command("deploy", &["--dry-run", "prod"]));
    assert_eq!(got[0].1, Delivery::Unspecified);
}

// ------------------------------------------------------------ F03

#[test]
fn f03_s1_after_current_supplement_runs_after_first() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    let second = conversation.submit(Input::text("second"), Delivery::AfterCurrent);
    assert_eq!(second.disposition, Disposition::Waiting);
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("one"));
    stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("two"));
    assert_eq!(
        conversation.outcome(&second.input_id).unwrap().outcome,
        ok_text("two")
    );
    assert_eq!(
        conversation.outcome(&first.input_id).unwrap().outcome,
        ok_text("one")
    );
}

#[test]
fn f03_s2_into_current_marks_relation_in_outcome() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    let first = conversation.submit(Input::text("long task"), Delivery::Unspecified);
    let into_current = conversation.submit(Input::text("add detail"), Delivery::IntoCurrent);
    assert_eq!(
        into_current.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::IntoCurrent
        }
    );
    // F03：提交方与观察方都能看到生效语义，不必凭调用参数推断。
    let submitted = events(&store).into_iter().find_map(|e| {
        if e.input.as_deref() == Some(into_current.input_id.as_str()) {
            match e.kind {
                EventKind::Submitted { disposition } => Some(disposition),
                _ => None,
            }
        } else {
            None
        }
    });
    assert_eq!(
        submitted,
        Some(Disposition::Started {
            delivery: EffectiveDelivery::IntoCurrent
        })
    );
    let outcome = Outcome::Succeeded(CompletionKind::Input {
        text: Some("done".into()),
        inserted: vec![into_current.input_id.clone()],
    });
    stub.emit_outcome(&conversation.id(), &first.input_id, outcome.clone());
    let WaitOutcome::Completed(SettledOutcome { outcome: got, .. }) =
        conversation.wait(&first, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(got, outcome);
}

#[test]
fn f03_s3_unspecified_rejected_when_explicit_required() {
    let (client, stub) =
        open_stub(ClientConfig::new().with_delivery_policy(DeliveryPolicy::ExplicitRequired));
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    let extra = conversation.submit(Input::text("extra"), Delivery::Unspecified);
    assert!(matches!(extra.disposition, Disposition::Rejected { .. }));
    // SDK 自身拒绝的提交不产生 Submitted 事件，调用方从 Submission.disposition 得知。
    assert!(!events(&store).iter().any(|e| {
        e.input.as_deref() == Some(extra.input_id.as_str())
            && matches!(e.kind, EventKind::Submitted { .. })
    }));
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("done"));
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&first, timeout_ms())
    else {
        panic!("first must be unaffected");
    };
    assert_eq!(outcome, ok_text("done"));
    assert_eq!(
        conversation.wait(&extra, timeout_ms()),
        WaitOutcome::NotAccepted
    );
}

#[test]
fn f03_default_policy_treats_unspecified_as_after_current() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    let extra = conversation.submit(Input::text("extra"), Delivery::Unspecified);
    assert_eq!(extra.disposition, Disposition::Waiting);
    // F03：未指定语义被策略改为排队时，生效语义在提交方与事件中都可见，且提交事件不是持久化确认。
    let recorded = events(&store).into_iter().find(|e| {
        e.input.as_deref() == Some(extra.input_id.as_str())
            && matches!(e.kind, EventKind::Submitted { .. })
    });
    let recorded = recorded.expect("submitted event");
    assert!(!recorded.durable);
    assert_eq!(
        recorded.kind,
        EventKind::Submitted {
            disposition: Disposition::Waiting
        }
    );
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("one"));
    stub.emit_outcome(&conversation.id(), &extra.input_id, ok_text("two"));
    assert_eq!(
        conversation.outcome(&extra.input_id).unwrap().outcome,
        ok_text("two")
    );
}

#[test]
fn f03_s4_single_shot_rejects_supplement_while_busy() {
    let (client, stub) = open_stub(ClientConfig::new().with_single_shot(true));
    let conversation = client.create_conversation().unwrap();
    let first = conversation.submit(Input::text("only"), Delivery::Unspecified);
    let extra = conversation.submit(Input::text("more"), Delivery::AfterCurrent);
    assert!(matches!(extra.disposition, Disposition::Rejected { .. }));
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("ok"));
    assert_eq!(
        conversation.outcome(&first.input_id).unwrap().outcome,
        ok_text("ok")
    );
}

#[test]
fn f03_s5_new_work_is_independent() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    let parallel = conversation.submit(Input::text("parallel"), Delivery::NewWork);
    assert_eq!(
        parallel.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::NewWork
        }
    );
    stub.emit_outcome(
        &conversation.id(),
        &first.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Denied,
            reason: "no".into(),
        },
    );
    stub.emit_outcome(
        &conversation.id(),
        &parallel.input_id,
        ok_text("parallel done"),
    );
    let WaitOutcome::Completed(SettledOutcome { outcome: o1, .. }) =
        conversation.wait(&first, timeout_ms())
    else {
        panic!();
    };
    let WaitOutcome::Completed(SettledOutcome { outcome: o2, .. }) =
        conversation.wait(&parallel, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(
        o1,
        Outcome::Failed {
            kind: OutcomeFailure::Denied,
            reason: "no".into()
        }
    );
    assert_eq!(o2, ok_text("parallel done"));
}

// ------------------------------------------------------------ F04

#[test]
fn f04_s1_events_carry_conversation_and_input_association() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
    stub.emit_started(&conversation.id(), &sub.input_id);
    stub.emit_progress(&conversation.id(), &sub.input_id, "working");
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
    let evs = events(&store);
    assert!(evs.iter().any(|e| matches!(e.kind, EventKind::Started)));
    assert!(
        evs.iter()
            .any(|e| matches!(&e.kind, EventKind::Progress { text } if text == "working"))
    );
    assert!(
        evs.iter()
            .any(|e| matches!(e.kind, EventKind::Outcome { .. }))
    );
    for e in &evs {
        assert_eq!(e.conversation, conversation.id());
        assert_eq!(e.input.as_deref(), Some(sub.input_id.as_str()));
    }
    let seqs: Vec<u64> = evs.iter().map(|e| e.seq).collect();
    assert!(seqs.windows(2).all(|w| w[1] > w[0]));
}

#[test]
fn f04_s2_overflow_signal_then_subscription_ends() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let sub = conversation.subscribe(handler).unwrap();
    stub.emit_signal(&conversation.id(), None, RawSignal::Overflow { dropped: 7 });
    let sigs = signals(&store);
    assert!(
        sigs.iter()
            .any(|s| matches!(s, StreamSignal::Overflow { dropped: 7 }))
    );
    assert!(sigs.iter().any(|s| matches!(
        s,
        StreamSignal::Closed {
            reason: CloseReason::Overflow
        }
    )));
    assert_eq!(
        sub.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::Overflow
        }
    );
    stub.emit_progress(&conversation.id(), "in-x", "after");
    assert!(
        !events(&store)
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Progress { .. }))
    );
}

#[test]
fn f04_s3_resubscribe_misses_lost_events_history_has_start() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    let (s1, h1) = collector();
    let sub1 = conversation.subscribe(h1).unwrap();
    sub1.close();
    stub.emit_progress(&conversation.id(), "in-1", "lost");
    let (s2, h2) = collector();
    let _sub2 = conversation.subscribe(h2).unwrap();
    assert!(
        !events(&s1)
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Progress { text } if text == "lost"))
    );
    assert!(
        !events(&s2)
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Progress { text } if text == "lost"))
    );

    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: conversation.id(),
                input: Some("in-1".into()),
                kind: RecordKind::Outcome {
                    settled: SettledOutcome {
                        outcome: ok_text("recorded"),
                        attribution: Attribution::Own,
                    },
                },
            }],
            start: HistoryStart::After { seq: 0 },
            complete: true,
        }),
    );
    let history = conversation.history().unwrap();
    assert_eq!(history.start, HistoryStart::After { seq: 0 });
    assert_eq!(history.records.len(), 1);
}

#[test]
fn f04_s4_realtime_not_durable_is_visible_and_history_confirms() {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(
        ClientConfig::new().with_storage(StorageChoice::Durable),
        stub.clone(),
    );
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
    stub.emit_outcome_with(
        &conversation.id(),
        &sub.input_id,
        ok_text("ok"),
        Attribution::Own,
        false,
    );
    let evs = events(&store);
    let outcome_event = evs
        .iter()
        .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
        .expect("outcome event");
    assert!(!outcome_event.durable);
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: conversation.id(),
                input: Some(sub.input_id.clone()),
                kind: RecordKind::Outcome {
                    settled: SettledOutcome {
                        outcome: ok_text("ok"),
                        attribution: Attribution::Own,
                    },
                },
            }],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let history = conversation.history().unwrap();
    assert!(
        history
            .records
            .iter()
            .any(|r| r.input.as_deref() == Some(sub.input_id.as_str()))
    );
}

#[test]
fn f04_s5_no_storage_is_unavailable() {
    let (client, _stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::None));
    let conversation = client.create_conversation().unwrap();
    assert_eq!(conversation.history(), Err(HistoryError::Unavailable));
}

#[test]
fn f04_s6_duplicate_late_gap_signals_do_not_change_outcome() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
    // 公开序号由 SDK 顺序分配：1 是 SDK 生成的 Submitted，运行组件事件依次得到 2、3。
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("final"));
    stub.emit_progress(&conversation.id(), &sub.input_id, "note");
    // F04-S6：Duplicate 的序号换算为已送达事件的公开序号，与 Event.seq 同一命名空间。
    stub.emit_signal(
        &conversation.id(),
        Some(&sub.input_id),
        RawSignal::Duplicate { engine_seq: 2 },
    );
    // 迟到信号只关联输入，跳号信号只报未送达数量，都不引用公开序号。
    stub.emit_signal(
        &conversation.id(),
        Some(&sub.input_id),
        RawSignal::Late {
            input: Some(sub.input_id.clone()),
        },
    );
    stub.emit_signal(&conversation.id(), None, RawSignal::Gap { missed: 3 });
    // 之后送达的事件继续顺序得到公开序号 4，不存在预留区间冲突。
    stub.emit_progress(&conversation.id(), &sub.input_id, "after gap");
    let evs = events(&store);
    let seqs: Vec<u64> = evs.iter().map(|e| e.seq).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4]);
    let sigs = signals(&store);
    // 运行组件序号 2 对应公开序号 3；未换算时是 2，与公开序号 2 重合。
    assert!(
        sigs.iter()
            .any(|s| matches!(s, StreamSignal::Duplicate { seq } if *seq == evs[2].seq))
    );
    assert!(
        sigs.iter()
            .any(|s| matches!(s, StreamSignal::Late { input } if input.as_deref() == Some(sub.input_id.as_str())))
    );
    assert!(
        sigs.iter()
            .any(|s| matches!(s, StreamSignal::Gap { missed: 3 }))
    );
    assert_eq!(
        conversation.outcome(&sub.input_id).unwrap().outcome,
        ok_text("final")
    );
}

#[test]
fn f04_c1_duplicate_maps_to_public_seq_despite_interleaved_submits() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let a = conversation.submit(Input::text("a"), Delivery::Unspecified);
    // 运行组件序号 1 → 公开序号 2。
    stub.emit_progress(&conversation.id(), &a.input_id, "r1");
    let b = conversation.submit(Input::text("b"), Delivery::Unspecified);
    // 运行组件序号 2 → 公开序号 4。
    stub.emit_progress(&conversation.id(), &b.input_id, "r2");
    // 重复报告运行组件序号 1，应换回公开序号 2，而不是当前事件数或别的序号。
    stub.emit_signal(
        &conversation.id(),
        Some(&a.input_id),
        RawSignal::Duplicate { engine_seq: 1 },
    );
    let evs = events(&store);
    let seqs: Vec<u64> = evs.iter().map(|e| e.seq).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4]);
    let sigs = signals(&store);
    assert!(
        sigs.iter()
            .any(|s| matches!(s, StreamSignal::Duplicate { seq } if *seq == 2))
    );
    assert!(
        !sigs
            .iter()
            .any(|s| matches!(s, StreamSignal::Duplicate { seq } if *seq == 3))
    );
}

#[test]
fn f04_c2_duplicate_for_unknown_engine_seq_is_dropped() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let a = conversation.submit(Input::text("a"), Delivery::Unspecified);
    stub.emit_signal(
        &conversation.id(),
        Some(&a.input_id),
        RawSignal::Duplicate { engine_seq: 99 },
    );
    assert!(signals(&store).is_empty());
}

#[test]
fn f04_c3_duplicate_arriving_before_its_event_is_dropped() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let a = conversation.submit(Input::text("a"), Delivery::Unspecified);
    // 运行组件序号 1 尚未分配公开序号时先到 Duplicate：丢弃。
    stub.emit_signal(
        &conversation.id(),
        Some(&a.input_id),
        RawSignal::Duplicate { engine_seq: 1 },
    );
    assert!(signals(&store).is_empty());
    // 之后事件正常送达并分配公开序号 2；之前被丢弃的 Duplicate 不会被补发或改写已送信号。
    stub.emit_progress(&conversation.id(), &a.input_id, "r1");
    let evs = events(&store);
    assert_eq!(evs.len(), 2);
    assert_eq!(evs[1].seq, 2);
    assert!(signals(&store).is_empty());
}

#[test]
fn f04_c4_public_seq_is_independent_per_conversation() {
    let (client, stub) = open_stub(ClientConfig::new());
    let s1 = client.create_conversation().unwrap();
    let s2 = client.create_conversation().unwrap();
    let (store1, handler1) = collector();
    let (store2, handler2) = collector();
    let _sub1 = s1.subscribe(handler1).unwrap();
    let _sub2 = s2.subscribe(handler2).unwrap();
    let a = s1.submit(Input::text("a"), Delivery::Unspecified);
    let b = s2.submit(Input::text("b"), Delivery::Unspecified);
    stub.emit_progress(&s1.id(), &a.input_id, "r1");
    stub.emit_progress(&s2.id(), &b.input_id, "r1");
    stub.emit_signal(
        &s1.id(),
        Some(&a.input_id),
        RawSignal::Duplicate { engine_seq: 1 },
    );
    let s1_seqs: Vec<u64> = events(&store1).iter().map(|e| e.seq).collect();
    let s2_seqs: Vec<u64> = events(&store2).iter().map(|e| e.seq).collect();
    assert_eq!(s1_seqs, vec![1, 2]);
    assert_eq!(s2_seqs, vec![1, 2]);
    let dup: Vec<u64> = signals(&store1)
        .into_iter()
        .filter_map(|s| match s {
            StreamSignal::Duplicate { seq } => Some(seq),
            _ => None,
        })
        .collect();
    assert_eq!(dup, vec![2]);
}

#[test]
fn f04_c5_engine_closed_signal_ends_subscription() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let sub = conversation.subscribe(handler).unwrap();
    stub.emit_signal(
        &conversation.id(),
        None,
        RawSignal::Closed {
            reason: CloseReason::ConnectionLost,
        },
    );
    assert_eq!(
        sub.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::ConnectionLost
        }
    );
    stub.emit_progress(&conversation.id(), "in-x", "after");
    assert!(
        events(&store)
            .iter()
            .all(|e| !matches!(e.kind, EventKind::Progress { .. }))
    );
}

// ------------------------------------------------------------ F05

#[test]
fn f05_s1_approval_request_approved_work_continues() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    let requested = events(&store)
        .into_iter()
        .find_map(|e| match e.kind {
            EventKind::InteractionRequested { request } => Some(request),
            _ => None,
        })
        .expect("request delivered");
    assert_eq!(requested.id, "req-1");
    assert_eq!(
        conversation.respond("req-1", Reply::Approve),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "req-1",
        Resolution::Answered {
            reply: Reply::Approve,
        },
    );
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
    assert_eq!(
        conversation.outcome(&sub.input_id).unwrap().outcome,
        ok_text("done")
    );
}

#[test]
fn f05_s2_deny_ends_work_as_denied_with_reason() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    assert_eq!(
        conversation.respond("req-1", Reply::Deny),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "req-1",
        Resolution::Answered { reply: Reply::Deny },
    );
    // F05：拒绝只有一种表示——有效回复 Reply::Deny 记为 Answered{Deny}。
    let resolved = events(&store).into_iter().find_map(|e| match e.kind {
        EventKind::InteractionResolved {
            request,
            resolution,
            ..
        } if request == "req-1" => Some(resolution),
        _ => None,
    });
    assert_eq!(resolved, Some(Resolution::Answered { reply: Reply::Deny }));
    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Denied,
            reason: "user denied bash".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!();
    };
    assert_eq!(
        outcome,
        Outcome::Failed {
            kind: OutcomeFailure::Denied,
            reason: "user denied bash".into()
        }
    );
}

#[test]
fn f05_s3_late_reply_after_cancel_ignored_new_request_unaffected() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Cancelled {
            reason: "cancel requested".into(),
        },
    );
    let late = conversation.respond("req-1", Reply::Approve);
    assert!(matches!(late, ReplyResult::Ignored { .. }));

    let sub2 = conversation.submit(Input::text("again"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub2.input_id,
        approval("req-2", &conversation.id(), &sub2.input_id, "write"),
    );
    assert_eq!(
        conversation.respond("req-2", Reply::Approve),
        ReplyResult::Accepted
    );
}

#[test]
fn f05_s4_no_responder_is_auto_unattended_not_silent_approval() {
    let (client, stub) = open_stub(
        ClientConfig::new()
            .with_responder(ResponderChoice::None)
            .with_storage(StorageChoice::Durable),
    );
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    let evs = events(&store);
    assert!(
        !evs.iter()
            .any(|e| matches!(e.kind, EventKind::InteractionRequested { .. }))
    );
    let resolved = evs
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::InteractionResolved {
                request,
                resolution,
            } => Some((request.clone(), resolution.clone())),
            _ => None,
        })
        .expect("auto resolution");
    assert_eq!(resolved.0, "req-1");
    assert_eq!(
        resolved.1,
        Resolution::Auto {
            basis: AutoBasis::Unattended
        }
    );
    assert!(matches!(
        conversation.respond("req-1", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));

    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Denied,
            reason: "no responder configured".into(),
        },
    );
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![
                Record {
                    seq: 1,
                    conversation: conversation.id(),
                    input: Some(sub.input_id.clone()),
                    kind: RecordKind::InteractionResolved {
                        request: "req-1".into(),
                        resolution: Resolution::Auto {
                            basis: AutoBasis::Unattended,
                        },
                    },
                },
                Record {
                    seq: 2,
                    conversation: conversation.id(),
                    input: Some(sub.input_id.clone()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: Outcome::Failed {
                                kind: OutcomeFailure::Denied,
                                reason: "no responder configured".into(),
                            },
                            attribution: Attribution::Own,
                        },
                    },
                },
            ],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let history = conversation.history().unwrap();
    assert!(matches!(
        &history.records[0].kind,
        RecordKind::InteractionResolved {
            resolution: Resolution::Auto {
                basis: AutoBasis::Unattended,
            },
            ..
        }
    ));
    // F05-S4：观察与记录方在记录中看到同一结果及原因。
    assert!(matches!(
        &history.records[1].kind,
        RecordKind::Outcome {
            settled: SettledOutcome {
                outcome: Outcome::Failed {
                    kind: OutcomeFailure::Denied,
                    reason,
                },
                ..
            }
        } if reason == "no responder configured"
    ));
}

#[test]
fn f05_s5_auto_rule_resolution_visible_with_basis() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "req-rule",
        Resolution::Auto {
            basis: AutoBasis::Rule {
                name: "allow-read".into(),
            },
        },
    );
    let resolution = events(&store).into_iter().find_map(|e| match e.kind {
        EventKind::InteractionResolved { resolution, .. } => Some(resolution),
        _ => None,
    });
    assert_eq!(
        resolution,
        Some(Resolution::Auto {
            basis: AutoBasis::Rule {
                name: "allow-read".into()
            }
        })
    );
}

#[test]
fn f05_s6_request_timeout_ends_work_and_late_reply_ignored() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    let mut req = approval("req-1", &conversation.id(), &sub.input_id, "bash");
    req.remaining = Some(Timeout::from_secs(5));
    stub.emit_request(&conversation.id(), &sub.input_id, req);
    let seen = events(&store).into_iter().find_map(|e| match e.kind {
        EventKind::InteractionRequested { request } => Some(request),
        _ => None,
    });
    assert_eq!(seen.and_then(|r| r.remaining), Some(Timeout::from_secs(5)));
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "req-1",
        Resolution::TimedOut,
    );
    stub.emit_outcome(
        &conversation.id(),
        &sub.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::TimedOut,
            reason: "approval timed out".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&sub, timeout_ms())
    else {
        panic!();
    };
    assert!(matches!(
        outcome,
        Outcome::Failed {
            kind: OutcomeFailure::TimedOut,
            ..
        }
    ));
    assert!(matches!(
        conversation.respond("req-1", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
}

#[test]
fn f05_reply_cancel_resolves_as_answered_cancel_not_cancelled() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-1", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        client.respond(&conversation.id(), "req-1", Reply::Cancel),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "req-1",
        Resolution::Answered {
            reply: Reply::Cancel,
        },
    );
    let resolved = events(&store).into_iter().find_map(|e| match e.kind {
        EventKind::InteractionResolved {
            request,
            resolution,
            ..
        } if request == "req-1" => Some(resolution),
        _ => None,
    });
    assert_eq!(
        resolved,
        Some(Resolution::Answered {
            reply: Reply::Cancel
        })
    );
    assert_ne!(resolved, Some(Resolution::Cancelled));
}

#[test]
fn f05_s7_invalid_replies_do_not_approve() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("req-a", &conversation.id(), &sub.input_id, "bash"),
    );
    assert!(matches!(
        conversation.respond("req-a", Reply::Answer("yes".into())),
        ReplyResult::Invalid { .. }
    ));
    assert!(conversation.outcome(&sub.input_id).is_none());
    assert_eq!(
        conversation.respond("req-a", Reply::Approve),
        ReplyResult::Accepted
    );

    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        InteractionRequest {
            id: "req-q".into(),
            conversation: conversation.id(),
            input: Some(sub.input_id.clone()),
            kind: RequestKind::Question {
                prompt: "name?".into(),
                required: true,
            },
            remaining: None,
        },
    );
    assert!(matches!(
        conversation.respond("req-q", Reply::Answer("   ".into())),
        ReplyResult::Invalid { .. }
    ));
    assert_eq!(
        conversation.respond("req-q", Reply::Answer("lukki".into())),
        ReplyResult::Accepted
    );

    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        InteractionRequest {
            id: "req-f".into(),
            conversation: conversation.id(),
            input: Some(sub.input_id.clone()),
            kind: RequestKind::Form {
                fields: vec![
                    FormField {
                        name: "title".into(),
                        required: true,
                    },
                    FormField {
                        name: "note".into(),
                        required: false,
                    },
                ],
            },
            remaining: None,
        },
    );
    let mut values = BTreeMap::new();
    values.insert("note".to_string(), "x".to_string());
    assert!(matches!(
        conversation.respond("req-f", Reply::Form(values.clone())),
        ReplyResult::Invalid { .. }
    ));
    values.insert("title".to_string(), "t".to_string());
    assert_eq!(
        conversation.respond("req-f", Reply::Form(values)),
        ReplyResult::Accepted
    );
}

#[test]
fn f01_c7_close_after_start_failure_keeps_failed_state() {
    let stub =
        Arc::new(StubEngine::new().with_start_failure(OpenFailureKind::Startup, "no such program"));
    let client = Client::open_with(ClientConfig::new().with_program("/no/such/program"), stub);
    assert_eq!(client.state(), ClientState::Failed);
    assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
    assert_eq!(client.state(), ClientState::Failed);
    assert_eq!(
        client.create_conversation().unwrap_err().kind,
        ErrorKind::Startup
    );
}

#[test]
fn f02_c8_terminated_conversation_receives_no_new_events() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let sub = conversation.subscribe(handler).unwrap();
    stub.emit_state(&conversation.id(), None, ConversationState::Terminated);
    assert_eq!(conversation.state(), ConversationState::Terminated);
    stub.emit_progress(&conversation.id(), "in-x", "after terminate");
    assert!(
        events(&store)
            .iter()
            .all(|e| !matches!(e.kind, EventKind::Progress { .. }))
    );
    assert_eq!(sub.status(), SubscriptionStatus::Active);
}

// ------------------------------------------------------------ 第十一轮需求基线新增场景

#[test]
fn f01_s5_missing_required_config_reports_failure_and_stays_failed() {
    let stub = Arc::new(StubEngine::new().with_start_failure(
        OpenFailureKind::Configuration,
        "missing required setting: api_key",
    ));
    let client = Client::open_with(ClientConfig::new(), stub);
    assert_eq!(client.state(), ClientState::Failed);
    let failure = client.failure().expect("failure reason");
    assert_eq!(failure.kind, OpenFailureKind::Configuration);
    assert!(failure.message.contains("api_key"));
    // 没有产生可用入口：重复使用得到已失败或已关闭。
    assert_eq!(
        client.create_conversation().unwrap_err().kind,
        ErrorKind::Startup
    );
    assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
    assert_eq!(client.state(), ClientState::Failed);
    assert_eq!(
        client.create_conversation().unwrap_err().kind,
        ErrorKind::Startup
    );
}

#[test]
fn f01_s6_engine_exits_during_startup_is_start_failure() {
    let stub = Arc::new(
        StubEngine::new().with_start_failure(OpenFailureKind::Startup, "engine exited with code 1"),
    );
    let client = Client::open_with(ClientConfig::new(), stub);
    assert_eq!(client.state(), ClientState::Failed);
    let failure = client.failure().expect("failure reason");
    assert_eq!(failure.kind, OpenFailureKind::Startup);
    assert!(failure.message.contains("exited"));
    assert_eq!(
        client.create_conversation().unwrap_err().kind,
        ErrorKind::Startup
    );
    assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
    assert_eq!(client.state(), ClientState::Failed);
}

#[test]
fn f01_s7_explicit_env_replaces_default_env() {
    let (client, _stub) =
        open_stub(ClientConfig::new().with_env(vec![("PATH", "/opt/bin"), ("HOME", "/home/app")]));
    let env = client.effective_config().env;
    assert_eq!(env.get("PATH").map(String::as_str), Some("/opt/bin"));
    assert_eq!(env.get("HOME").map(String::as_str), Some("/home/app"));
    assert!(!env.values().any(|v| v == "/usr/bin"));
}

#[test]
fn f02_s9_after_current_waits_then_runs_and_gets_own_result() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    let second = conversation.submit(Input::text("second"), Delivery::AfterCurrent);
    assert_eq!(second.disposition, Disposition::Waiting);
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first done"));
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&first, timeout_ms())
    else {
        panic!("first should complete");
    };
    assert_eq!(outcome, ok_text("first done"));
    // 第二次输入随后被执行并得到自己的结果，不替代第一次输入的结果。
    stub.emit_started(&conversation.id(), &second.input_id);
    stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("second done"));
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&second, timeout_ms())
    else {
        panic!("second should complete");
    };
    assert_eq!(outcome, ok_text("second done"));
    assert_eq!(
        conversation.outcome(&first.input_id).unwrap().outcome,
        ok_text("first done")
    );
}

#[test]
fn f02_s10_rejection_idle_and_running_has_no_result_and_keeps_prior() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    // 空闲时拒绝。
    stub.reject_next_submit("policy rejects this input");
    let idle = conversation.submit(Input::text("disallowed"), Delivery::Unspecified);
    assert!(matches!(
        &idle.disposition,
        Disposition::Rejected {
            kind: RejectedKind::Engine,
            reason,
        } if reason.contains("policy")
    ));
    assert_eq!(
        conversation.wait(&idle, timeout_ms()),
        WaitOutcome::NotAccepted
    );
    assert!(conversation.outcome(&idle.input_id).is_none());
    // 运行中拒绝：前一次输入的归属与结果不变。
    let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
    stub.reject_next_submit("policy rejects this input");
    let running = conversation.submit(Input::text("disallowed"), Delivery::AfterCurrent);
    assert!(matches!(
        &running.disposition,
        Disposition::Rejected {
            kind: RejectedKind::Engine,
            reason,
        } if reason.contains("policy")
    ));
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first done"));
    let settled = conversation.outcome(&first.input_id).unwrap();
    assert_eq!(settled.outcome, ok_text("first done"));
    assert_eq!(settled.attribution, Attribution::Own);
    assert!(conversation.outcome(&running.input_id).is_none());
    assert_eq!(
        conversation.wait(&running, timeout_ms()),
        WaitOutcome::NotAccepted
    );
}

#[test]
fn f02_s11_overlapping_background_work_attribution() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let main = conversation.submit(Input::text("main"), Delivery::Unspecified);
    let background = conversation.submit(Input::text("bg"), Delivery::NewWork);
    assert_eq!(
        background.disposition,
        Disposition::Started {
            delivery: EffectiveDelivery::NewWork
        }
    );
    stub.emit_outcome(&conversation.id(), &background.input_id, ok_text("bg done"));
    stub.emit_outcome_with(
        &conversation.id(),
        &main.input_id,
        ok_text("main done"),
        Attribution::Ambiguous,
        true,
    );
    let bg = conversation.outcome(&background.input_id).unwrap();
    assert_eq!(bg.outcome, ok_text("bg done"));
    assert_eq!(bg.attribution, Attribution::Own);
    let own = conversation.outcome(&main.input_id).unwrap();
    assert_eq!(own.outcome, ok_text("main done"));
    assert_eq!(own.attribution, Attribution::Ambiguous);
}

#[test]
fn f02_s12_cancel_running_input_ends_as_cancelled_for_that_input() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
    let other = conversation.submit(Input::text("other"), Delivery::NewWork);
    assert!(matches!(
        conversation.cancel(timeout_ms()),
        Ok(CancelOutcome::Accepted { .. })
    ));
    stub.emit_outcome(
        &conversation.id(),
        &work.input_id,
        Outcome::Cancelled {
            reason: "cancelled by caller".into(),
        },
    );
    let WaitOutcome::Completed(SettledOutcome {
        outcome,
        attribution,
    }) = conversation.wait(&work, timeout_ms())
    else {
        panic!("cancelled input should settle");
    };
    assert_eq!(
        outcome,
        Outcome::Cancelled {
            reason: "cancelled by caller".into()
        }
    );
    assert_eq!(attribution, Attribution::Own);
    assert!(!matches!(outcome, Outcome::Failed { .. }));
    assert!(conversation.outcome(&other.input_id).is_none());
}

#[test]
fn f02_s13_wait_timeout_does_not_settle_input() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let work = conversation.submit(Input::text("slow"), Delivery::Unspecified);
    assert_eq!(
        conversation.wait(&work, Timeout::ZERO),
        WaitOutcome::TimedOut
    );
    assert!(conversation.outcome(&work.input_id).is_none());
    stub.emit_outcome(&conversation.id(), &work.input_id, ok_text("eventually"));
    assert_eq!(
        conversation.outcome(&work.input_id).unwrap().outcome,
        ok_text("eventually")
    );
}

#[test]
fn f04_s7_event_without_input_association_is_marked_missing() {
    let (client, stub) = open_stub(ClientConfig::new());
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
                kind: RawEventKind::Progress {
                    text: "unattributed".into(),
                },
            },
        },
    );
    let seen = events(&store);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].conversation, conversation.id());
    assert!(seen[0].input.is_none(), "关联缺失必须明示");
}

#[test]
fn f04_s8_ended_subscription_receives_nothing_others_continue() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    let (store_a, handler_a) = collector();
    let (store_b, handler_b) = collector();
    let sub_a = conversation.subscribe(handler_a).unwrap();
    let sub_b = conversation.subscribe(handler_b).unwrap();
    sub_a.close();
    let count_a = events(&store_a).len();
    stub.emit_progress(&conversation.id(), &work.input_id, "after close");
    assert_eq!(events(&store_a).len(), count_a);
    let seen_b = events(&store_b);
    assert!(seen_b.iter().any(|e| matches!(
        &e.kind,
        EventKind::Progress { text } if text == "after close"
    )));
    assert!(signals(&store_a).iter().any(|s| matches!(
        s,
        StreamSignal::Closed {
            reason: CloseReason::SubscriptionEnded
        }
    )));
    assert_eq!(sub_b.status(), SubscriptionStatus::Active);
}

#[test]
fn f05_s8_reply_cancel_is_accepted_or_rejected_not_approval() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &work.input_id,
        approval("req-1", &conversation.id(), &work.input_id, "rm -rf"),
    );
    assert_eq!(
        conversation.respond("req-1", Reply::Cancel),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &work.input_id,
        "req-1",
        Resolution::Answered {
            reply: Reply::Cancel,
        },
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved { request, resolution }
            if request == "req-1"
                && matches!(resolution, Resolution::Answered { reply: Reply::Cancel })
    )));
    // 运行组件拒绝取消回复时，回复方得到明确原因。
    stub.set_respond_result(Some(ReplyResult::Ignored {
        reason: "cancel not allowed for this request".into(),
    }));
    stub.emit_request(
        &conversation.id(),
        &work.input_id,
        approval("req-2", &conversation.id(), &work.input_id, "deploy"),
    );
    assert!(matches!(
        conversation.respond("req-2", Reply::Cancel),
        ReplyResult::Ignored { .. }
    ));
}

#[test]
fn f05_s9_invalid_interaction_request_ends_work_with_error_reason() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _sub = conversation.subscribe(handler).unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_invalid_request(
        &conversation.id(),
        &work.input_id,
        "req-bad",
        "missing required action",
    );
    let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
        conversation.wait(&work, timeout_ms())
    else {
        panic!("work should end with error");
    };
    let Outcome::Failed {
        kind: OutcomeFailure::Error,
        reason,
    } = outcome.clone()
    else {
        panic!("expected error, got {outcome:?}");
    };
    assert!(reason.contains("missing required action"));
    // 观察方从事件看到同一结果及原因。
    assert!(
        events(&store)
            .iter()
            .any(|e| e.input.as_deref() == Some(work.input_id.as_str())
                && matches!(&e.kind, EventKind::Outcome { settled } if settled.outcome == outcome))
    );
    // 请求没有被静默通过：不能对着它给出批准。
    assert!(matches!(
        conversation.respond("req-bad", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
}

#[test]
fn f05_s10_duplicate_reply_ignored_original_result_and_new_request_unaffected() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
    stub.emit_request(
        &conversation.id(),
        &work.input_id,
        approval("req-1", &conversation.id(), &work.input_id, "write"),
    );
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
    let duplicate = conversation.respond("req-1", Reply::Deny);
    assert!(matches!(duplicate, ReplyResult::Ignored { .. }));
    // 同一会话的新请求不受重复回复影响。
    stub.emit_request(
        &conversation.id(),
        &work.input_id,
        approval("req-2", &conversation.id(), &work.input_id, "delete"),
    );
    assert_eq!(
        conversation.respond("req-2", Reply::Deny),
        ReplyResult::Accepted
    );
}
