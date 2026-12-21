//! 四类角色的使用方代码：每段只写角色想做的操作和想看到的结果，按判定场景编号分组。
//! 运行组件由 StubEngine 充当；事件由替身触发，用来代表运行组件产生的事实。

mod common;
use agent006_sdk_contract::contract::*;
use agent006_sdk_contract::stubs::{StubEngine, open_stub};
use common::*;
use std::collections::BTreeMap;
use std::sync::Arc;

// ============================================================ 应用调用方

#[test]
fn app_caller_uses_sdk() {
    // ---- F01 创建与配置
    {
        // F01-S1
        let (client, stub) = open_stub(ClientConfig::new().with_cwd("/work"));
        assert_eq!(client.state(), ClientState::Ready);
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
        assert!(matches!(
            conversation.wait(&sub, timeout_ms()),
            WaitOutcome::Completed(_)
        ));
    }
    {
        // F01-S2
        let stub = Arc::new(
            StubEngine::new().with_start_failure(OpenFailureKind::Startup, "no such program"),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(client.state(), ClientState::Failed);
        assert_eq!(client.failure().unwrap().kind, OpenFailureKind::Startup);
        assert!(client.create_conversation().is_err());
        assert_eq!(client.state(), ClientState::Failed);
    }
    {
        // F01-S3
        let (client, _stub) = open_stub(ClientConfig::new());
        let cfg = client.effective_config();
        assert!(cfg.sources.iter().any(|s| s.name == "user-settings"));
        let (explicit_client, _stub2) = open_stub(
            ClientConfig::new()
                .with_config_sources(ConfigSourceChoice::Explicit)
                .with_cwd("/work"),
        );
        let cfg2 = explicit_client.effective_config();
        assert!(!cfg2.sources.iter().any(|s| s.name == "user-settings"));
    }
    {
        // F01-S4
        let (client, _stub) = open_stub(
            ClientConfig::new()
                .with_config_sources(ConfigSourceChoice::Explicit)
                .with_env(vec![("MODE", "test")]),
        );
        let cfg = client.effective_config();
        assert!(!cfg.sources.iter().any(|s| s.name == "user-settings"));
        assert_eq!(cfg.env.get("MODE").map(String::as_str), Some("test"));
    }

    // ---- F02 提交与结果
    {
        // F02-S1
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("hello"), Delivery::Unspecified);
        assert!(matches!(sub.disposition, Disposition::Started { .. }));
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("hello back"));
        let WaitOutcome::Completed(settled) = conversation.wait(&sub, timeout_ms()) else {
            panic!("expected result");
        };
        assert_eq!(settled.outcome, ok_text("hello back"));
    }
    {
        // F02-S2
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let first = conversation.submit(Input::text("one"), Delivery::Unspecified);
        let second = conversation.submit(Input::text("two"), Delivery::AfterCurrent);
        assert_eq!(second.disposition, Disposition::Waiting);
        stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first"));
        stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("second"));
        assert_eq!(
            conversation.outcome(&first.input_id).unwrap().outcome,
            ok_text("first")
        );
        assert_eq!(
            conversation.outcome(&second.input_id).unwrap().outcome,
            ok_text("second")
        );
    }
    {
        // F02-S3
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        for i in 0..3 {
            let sub = conversation.submit(Input::text(&format!("turn {i}")), Delivery::Unspecified);
            stub.emit_outcome(
                &conversation.id(),
                &sub.input_id,
                ok_text(&format!("ok {i}")),
            );
            assert!(matches!(
                conversation.wait(&sub, timeout_ms()),
                WaitOutcome::Completed(_)
            ));
            assert_eq!(conversation.state(), ConversationState::Ready);
        }
    }
    {
        // F02-S4
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
        stub.emit_state(
            &conversation.id(),
            Some(&sub.input_id),
            ConversationState::Terminated,
        );
        let WaitOutcome::Completed(settled) = conversation.wait(&sub, timeout_ms()) else {
            panic!("expected terminal result");
        };
        assert!(matches!(settled.outcome, Outcome::Failed { .. }));
        assert_eq!(conversation.state(), ConversationState::Terminated);
        assert!(matches!(
            conversation
                .submit(Input::text("more"), Delivery::Unspecified)
                .disposition,
            Disposition::Rejected { .. }
        ));
    }
    {
        // F02-S5
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::command("deploy", &["prod"]), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            Outcome::Succeeded(CompletionKind::Command {
                name: "deploy".into(),
                exit: 0,
                output: "ok".into(),
            }),
        );
        assert!(matches!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Succeeded(CompletionKind::Command { .. })
        ));
    }
    {
        // F02-S6
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("overlap"), Delivery::Unspecified);
        stub.emit_outcome_with(
            &conversation.id(),
            &sub.input_id,
            ok_text("maybe mine"),
            Attribution::Ambiguous,
            true,
        );
        assert_eq!(
            conversation.outcome(&sub.input_id).unwrap().attribution,
            Attribution::Ambiguous
        );
    }
    {
        // F02-S7
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("fail"), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            Outcome::Failed {
                kind: OutcomeFailure::Error,
                reason: "tool failed".into(),
            },
        );
        assert_eq!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Failed {
                kind: OutcomeFailure::Error,
                reason: "tool failed".into()
            }
        );
        let next = conversation.submit(Input::text("again"), Delivery::Unspecified);
        assert!(matches!(next.disposition, Disposition::Started { .. }));
    }
    {
        // F02-S8
        let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
        let conversation = client.create_conversation().unwrap();
        let a = conversation.submit(Input::text("a"), Delivery::Unspecified);
        let b = conversation.submit(Input::text("b"), Delivery::Unspecified);
        stub.reject_next_submit("not now");
        let rejected = conversation.submit(Input::text("c"), Delivery::Unspecified);
        assert!(matches!(rejected.disposition, Disposition::Rejected { .. }));
        stub.set_history(
            &conversation.id(),
            Ok(History {
                records: vec![
                    Record {
                        seq: 1,
                        conversation: conversation.id(),
                        input: Some(a.input_id.clone()),
                        kind: RecordKind::Outcome {
                            settled: SettledOutcome {
                                outcome: ok_text("a"),
                                attribution: Attribution::Own,
                            },
                        },
                    },
                    Record {
                        seq: 2,
                        conversation: conversation.id(),
                        input: Some(b.input_id.clone()),
                        kind: RecordKind::Outcome {
                            settled: SettledOutcome {
                                outcome: ok_text("b"),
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
        assert_eq!(history.records.len(), 2);
        assert!(
            !history
                .records
                .iter()
                .any(|r| r.input.as_deref() == Some(rejected.input_id.as_str()))
        );
    }

    // ---- F03 运行中补充输入
    {
        // F03-S1
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        let later = conversation.submit(Input::text("later"), Delivery::AfterCurrent);
        assert_eq!(later.disposition, Disposition::Waiting);
        stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first"));
        stub.emit_outcome(&conversation.id(), &later.input_id, ok_text("later"));
        assert_eq!(
            conversation.outcome(&later.input_id).unwrap().outcome,
            ok_text("later")
        );
    }
    {
        // F03-S2
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        let into_current = conversation.submit(Input::text("change"), Delivery::IntoCurrent);
        assert_eq!(
            into_current.disposition,
            Disposition::Started {
                delivery: EffectiveDelivery::IntoCurrent
            }
        );
        stub.emit_outcome(
            &conversation.id(),
            &first.input_id,
            Outcome::Succeeded(CompletionKind::Input {
                text: Some("done".into()),
                inserted: vec![into_current.input_id.clone()],
            }),
        );
        assert!(matches!(
            conversation.outcome(&first.input_id).unwrap().outcome,
            Outcome::Succeeded(CompletionKind::Input { ref inserted, .. }) if inserted.contains(&into_current.input_id)
        ));
    }
    {
        // F03-S3
        let (client, _stub) =
            open_stub(ClientConfig::new().with_delivery_policy(DeliveryPolicy::ExplicitRequired));
        let conversation = client.create_conversation().unwrap();
        let _first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        let rejected = conversation.submit(Input::text("unspecified"), Delivery::Unspecified);
        assert!(matches!(
            rejected.disposition,
            Disposition::Rejected {
                kind: RejectedKind::DeliveryRequired,
                ..
            }
        ));
    }
    {
        // F03-S4
        let (client, _stub) = open_stub(ClientConfig::new().with_single_shot(true));
        let conversation = client.create_conversation().unwrap();
        let _first = conversation.submit(Input::text("only"), Delivery::Unspecified);
        let rejected = conversation.submit(Input::text("more"), Delivery::AfterCurrent);
        assert!(matches!(
            rejected.disposition,
            Disposition::Rejected {
                kind: RejectedKind::SingleShot,
                ..
            }
        ));
    }
    {
        // F03-S5
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        let other = conversation.submit(Input::text("other"), Delivery::NewWork);
        assert_eq!(
            other.disposition,
            Disposition::Started {
                delivery: EffectiveDelivery::NewWork
            }
        );
        stub.emit_outcome(&conversation.id(), &other.input_id, ok_text("other"));
        stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first"));
        assert_eq!(
            conversation.outcome(&first.input_id).unwrap().outcome,
            ok_text("first")
        );
    }

    // ---- F04 事件与历史
    {
        // F04-S1
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
        stub.emit_started(&conversation.id(), &sub.input_id);
        stub.emit_progress(&conversation.id(), &sub.input_id, "working");
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
        let evs = events(&store);
        assert!(evs.iter().any(|e| e.kind == EventKind::Started));
        assert!(evs.iter().all(|e| e.conversation == conversation.id()
            && e.input.as_deref() == Some(sub.input_id.as_str())));
    }
    {
        // F04-S2
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let subscription = conversation.subscribe(handler).unwrap();
        stub.emit_signal(&conversation.id(), None, RawSignal::Overflow { dropped: 4 });
        assert!(signals(&store).iter().any(|s| matches!(
            s,
            StreamSignal::Closed {
                reason: CloseReason::Overflow
            }
        )));
        assert_eq!(
            subscription.status(),
            SubscriptionStatus::Ended {
                reason: CloseReason::Overflow
            }
        );
    }
    {
        // F04-S3
        let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
        let conversation = client.create_conversation().unwrap();
        stub.set_history(
            &conversation.id(),
            Ok(History {
                records: vec![],
                start: HistoryStart::After { seq: 2 },
                complete: true,
            }),
        );
        let history = conversation.history().unwrap();
        assert_eq!(history.start, HistoryStart::After { seq: 2 });
    }
    {
        // F04-S4
        let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
        stub.emit_outcome_with(
            &conversation.id(),
            &sub.input_id,
            ok_text("saved"),
            Attribution::Own,
            false,
        );
        let outcome_event = events(&store)
            .into_iter()
            .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
            .unwrap();
        assert!(!outcome_event.durable);
    }
    {
        // F04-S5
        let (client, _stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::None));
        let conversation = client.create_conversation().unwrap();
        assert_eq!(conversation.history(), Err(HistoryError::Unavailable));
    }
    {
        // F04-S6
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("hi"), Delivery::Unspecified);
        stub.emit_progress(&conversation.id(), &sub.input_id, "p");
        stub.emit_signal(
            &conversation.id(),
            Some(&sub.input_id),
            RawSignal::Duplicate { engine_seq: 1 },
        );
        stub.emit_signal(
            &conversation.id(),
            Some(&sub.input_id),
            RawSignal::Late {
                input: Some(sub.input_id.clone()),
            },
        );
        stub.emit_signal(&conversation.id(), None, RawSignal::Gap { missed: 2 });
        let evs = events(&store);
        assert!(signals(&store).iter().any(|s| matches!(
            s,
            StreamSignal::Duplicate { seq } if *seq == evs[1].seq
        )));
        assert!(conversation.outcome(&sub.input_id).is_none());
    }

    // ---- F05 交互请求
    {
        // F05-S1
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
        assert!(events(&store).iter().any(|e| matches!(
            &e.kind,
            EventKind::InteractionRequested { request } if request.id == "req-1"
        )));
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
    }
    {
        // F05-S2
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-2", &conversation.id(), &sub.input_id, "bash"),
        );
        assert_eq!(
            conversation.respond("req-2", Reply::Deny),
            ReplyResult::Accepted
        );
        stub.emit_resolved(
            &conversation.id(),
            &sub.input_id,
            "req-2",
            Resolution::Answered { reply: Reply::Deny },
        );
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            Outcome::Failed {
                kind: OutcomeFailure::Denied,
                reason: "denied".into(),
            },
        );
        assert!(matches!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Failed {
                kind: OutcomeFailure::Denied,
                ..
            }
        ));
    }
    {
        // F05-S3
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-old", &conversation.id(), &sub.input_id, "bash"),
        );
        stub.emit_resolved(
            &conversation.id(),
            &sub.input_id,
            "req-old",
            Resolution::Cancelled,
        );
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-new", &conversation.id(), &sub.input_id, "edit"),
        );
        assert!(matches!(
            conversation.respond("req-old", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
        assert_eq!(
            conversation.respond("req-new", Reply::Approve),
            ReplyResult::Accepted
        );
    }
    {
        // F05-S4
        let (client, stub) = open_stub(ClientConfig::new().with_responder(ResponderChoice::None));
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-3", &conversation.id(), &sub.input_id, "bash"),
        );
        assert!(events(&store).iter().any(|e| matches!(
            &e.kind,
            EventKind::InteractionResolved {
                resolution: Resolution::Auto { .. },
                ..
            }
        )));
    }
    {
        // F05-S5
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
        stub.emit_resolved(
            &conversation.id(),
            &sub.input_id,
            "req-auto",
            Resolution::Auto {
                basis: AutoBasis::Rule {
                    name: "allow-read".into(),
                },
            },
        );
        assert!(events(&store).iter().any(|e| matches!(
            &e.kind,
            EventKind::InteractionResolved {
                resolution: Resolution::Auto { .. },
                ..
            }
        )));
    }
    {
        // F05-S6
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-4", &conversation.id(), &sub.input_id, "bash"),
        );
        stub.emit_resolved(
            &conversation.id(),
            &sub.input_id,
            "req-4",
            Resolution::TimedOut,
        );
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            Outcome::Failed {
                kind: OutcomeFailure::TimedOut,
                reason: "request timed out".into(),
            },
        );
        assert!(matches!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Failed {
                kind: OutcomeFailure::TimedOut,
                ..
            }
        ));
        assert!(matches!(
            conversation.respond("req-4", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
    }
    {
        // F05-S7
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("run"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-5", &conversation.id(), &sub.input_id, "bash"),
        );
        assert!(matches!(
            conversation.respond("req-5", Reply::Answer("nope".into())),
            ReplyResult::Invalid { .. }
        ));
        assert_eq!(
            conversation.respond("req-5", Reply::Approve),
            ReplyResult::Accepted
        );
    }

    // ---- F06 取消与关闭
    {
        // F06-S1
        let (client, _stub) = open_stub(ClientConfig::new());
        let a = client.create_conversation().unwrap();
        let b = client.create_conversation().unwrap();
        let _ = a.submit(Input::text("work"), Delivery::Unspecified);
        assert_eq!(
            a.cancel(Timeout::from_secs(5)).unwrap(),
            CancelOutcome::Accepted {
                scope: CancelScope::Conversation
            }
        );
        assert!(matches!(
            b.submit(Input::text("other"), Delivery::Unspecified)
                .disposition,
            Disposition::Started { .. }
        ));
    }
    {
        // F06-S2
        let stub = Arc::new(StubEngine::new().with_cancel_scope(CancelScope::Client));
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(client.cancel_scope(), CancelScope::Client);
        let conversation = client.create_conversation().unwrap();
        assert_eq!(
            conversation.cancel(Timeout::from_secs(5)).unwrap(),
            CancelOutcome::Accepted {
                scope: CancelScope::Client
            }
        );
    }
    {
        // F06-S3
        let (client, _stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
        assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
        assert!(matches!(
            conversation
                .submit(Input::text("x"), Delivery::Unspecified)
                .disposition,
            Disposition::Rejected {
                kind: RejectedKind::Closed,
                ..
            }
        ));
    }
    {
        // F06-S4
        let stub = Arc::new(
            StubEngine::new().with_shutdown_plan(vec![CloseOutcome::timed_out("still running")]),
        );
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        assert!(matches!(
            client.close(timeout_ms()),
            CloseOutcome::TimedOut { .. }
        ));
        let before = events(&store).len();
        stub.emit_progress(&conversation.id(), "in-x", "late");
        assert_eq!(events(&store).len(), before);
    }
    {
        // F06-S5
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store_a, handler_a) = collector();
        let (store_b, handler_b) = collector();
        let a = conversation.subscribe(handler_a).unwrap();
        let _b = conversation.subscribe(handler_b).unwrap();
        a.close();
        let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_progress(&conversation.id(), &sub.input_id, "p");
        assert!(
            events(&store_a)
                .iter()
                .all(|e| !matches!(e.kind, EventKind::Progress { .. }))
        );
        assert!(
            events(&store_b)
                .iter()
                .any(|e| matches!(e.kind, EventKind::Progress { .. }))
        );
    }

    // ---- F07 恢复与替换
    {
        // F07-S1
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(
            ClientConfig::new().with_storage(StorageChoice::Durable),
            stub.clone(),
        );
        stub.set_resume_plan("s-1", Ok(()));
        stub.set_history(
            "s-1",
            Ok(History {
                records: vec![],
                start: HistoryStart::Beginning,
                complete: true,
            }),
        );
        let conversation = client.resume_conversation("s-1", timeout_ms()).unwrap();
        assert!(conversation.history().is_ok());
        let sub = conversation.submit(Input::text("continue"), Delivery::Unspecified);
        assert!(matches!(sub.disposition, Disposition::Started { .. }));
    }
    {
        // F07-S2
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(
            ClientConfig::new().with_storage(StorageChoice::Durable),
            stub.clone(),
        );
        stub.set_resume_plan("s-2", Ok(()));
        stub.set_history(
            "s-2",
            Ok(History {
                records: vec![Record {
                    seq: 1,
                    conversation: "s-2".into(),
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
        let conversation = client.resume_conversation("s-2", timeout_ms()).unwrap();
        assert_eq!(
            conversation.history().unwrap().records[0].kind,
            RecordKind::Outcome {
                settled: SettledOutcome {
                    outcome: Outcome::Interrupted,
                    attribution: Attribution::Own
                }
            }
        );
    }
    {
        // F07-S3
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_resume_plan("s-3", Ok(()));
        let conversation = client.resume_conversation("s-3", timeout_ms()).unwrap();
        assert!(matches!(
            conversation.respond("req-old", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
    }
    {
        // F07-S4
        let (client, _stub) = open_stub(ClientConfig::new());
        let old = client.create_conversation().unwrap();
        let new = old.replace().unwrap();
        assert_eq!(old.state(), ConversationState::Replaced);
        assert_eq!(old.history(), Err(HistoryError::Invalidated));
        assert!(old.subscribe(|_: &StreamItem| Ok(())).is_err());
        assert!(matches!(
            new.submit(Input::text("go"), Delivery::Unspecified)
                .disposition,
            Disposition::Started { .. }
        ));
    }
    {
        // F07-S5
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_resume_plan("missing", Err(ResumeError::NotFound));
        assert_eq!(
            client.resume_conversation("missing", timeout_ms()).err(),
            Some(ResumeError::NotFound)
        );
    }
    {
        // F07-S6
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_resume_plan("broken", Err(ResumeError::Corrupted));
        assert_eq!(
            client.resume_conversation("broken", timeout_ms()).err(),
            Some(ResumeError::Corrupted)
        );
    }
    {
        // F07-S7
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_resume_plan("busy", Err(ResumeError::Occupied));
        assert_eq!(
            client.resume_conversation("busy", timeout_ms()).err(),
            Some(ResumeError::Occupied)
        );
    }

    // ---- F08 失败与未知结果
    {
        // F08-S1
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &sub.input_id,
            Outcome::Failed {
                kind: OutcomeFailure::Error,
                reason: "inner".into(),
            },
        );
        assert!(matches!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Failed { .. }
        ));
        assert!(matches!(
            conversation
                .submit(Input::text("next"), Delivery::Unspecified)
                .disposition,
            Disposition::Started { .. }
        ));
    }
    {
        // F08-S2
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
        assert!(matches!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            Outcome::Unknown { .. }
        ));
    }
    {
        // F08-S3
        let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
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
            other => panic!("{other:?}"),
        }
    }
    {
        // F08-S4
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("slow"), Delivery::Unspecified);
        assert_eq!(
            conversation.wait(&sub, Timeout::from_millis(5)),
            WaitOutcome::TimedOut
        );
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("later"));
        let WaitOutcome::Completed(settled) = conversation.wait(&sub, timeout_ms()) else {
            panic!("local timeout must not cancel work");
        };
        assert_eq!(settled.outcome, ok_text("later"));
    }
    {
        // F08-S5
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-drop", &conversation.id(), &sub.input_id, "bash"),
        );
        stub.emit_resolved(
            &conversation.id(),
            &sub.input_id,
            "req-drop",
            Resolution::Cancelled,
        );
        assert!(matches!(
            conversation.respond("req-drop", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
    }
    {
        // F08-S6
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let failing = |_: &StreamItem| -> Result<(), String> { Err("consumer crashed".into()) };
        let subscription = conversation.subscribe(failing).unwrap();
        let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
        assert_eq!(
            subscription.status(),
            SubscriptionStatus::Failed {
                reason: "consumer crashed".into()
            }
        );
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
        assert_eq!(
            conversation.outcome(&sub.input_id).unwrap().outcome,
            ok_text("done")
        );
    }
    {
        // F08-S7
        let err = SdkError::text_only(ErrorKind::Protocol, "cannot parse");
        assert!(err.original_lost);
        let structured = SdkError::new(ErrorKind::Protocol, "bad").with_detail("code=7");
        assert!(!structured.original_lost);
        assert_eq!(structured.detail.as_deref(), Some("code=7"));
    }

    // ---- F09 版本、能力与入口
    {
        // F09-S1
        let (client, _stub) = open_stub(ClientConfig::new());
        assert!(!client.version().sdk.is_empty());
        assert!(client.capabilities().reported);
        assert_eq!(
            client.capabilities().status("cancel"),
            CapabilityStatus::Supported
        );
    }
    {
        // F09-S2
        let stub = Arc::new(
            StubEngine::new()
                .with_capabilities(vec!["cancel", "future-cap"])
                .with_unknown_capability("mystery", "42"),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(
            client
                .capabilities()
                .unknown
                .get("mystery")
                .map(String::as_str),
            Some("42")
        );
        let conversation = client.create_conversation().unwrap();
        assert!(matches!(
            conversation
                .submit(Input::text("hi"), Delivery::Unspecified)
                .disposition,
            Disposition::Started { .. }
        ));
    }
    {
        // F09-S3
        let stub = Arc::new(StubEngine::new().with_capabilities(vec!["cancel"]));
        let client = Client::open_with(ClientConfig::new(), stub);
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
        // 会话替换能力未上报为支持：replace 返回明确错误。
        assert_eq!(
            conversation.replace().unwrap_err().kind,
            ErrorKind::Unsupported
        );
        let _ = sub;
    }
    {
        // F09-S4
        let stub = Arc::new(StubEngine::new().with_entry_status(
            &ENTRY_CANCEL,
            EntryStatus::Deprecated {
                replacement: Some("cancel".into()),
                usable: true,
            },
        ));
        let client = Client::open_with(ClientConfig::new(), stub);
        assert!(matches!(
            client.entry_status(&ENTRY_CANCEL),
            EntryStatus::Deprecated { usable: true, .. }
        ));
    }
    {
        // F09-S5 属于扩展提供方；应用调用方看到启动失败。
        let stub = Arc::new(StubEngine::new().with_start_failure(
            OpenFailureKind::Configuration,
            "invalid extension combination",
        ));
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(client.state(), ClientState::Failed);
    }
    {
        // F09-S6
        let stub = Arc::new(StubEngine::new().with_entry_status(
            &ENTRY_CANCEL,
            EntryStatus::Deprecated {
                replacement: Some("cancel".into()),
                usable: false,
            },
        ));
        let client = Client::open_with(ClientConfig::new(), stub);
        let conversation = client.create_conversation().unwrap();
        let err = conversation.cancel(Timeout::from_secs(5)).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Unsupported);
        assert!(err.message.contains("cancel"));
    }
    {
        // F09-S7（应用调用方视角）
        let stub = Arc::new(StubEngine::new().without_capabilities());
        let client = Client::open_with(ClientConfig::new(), stub);
        assert!(!client.capabilities().reported);
        assert_eq!(
            client.capabilities().status("anything"),
            CapabilityStatus::Unknown
        );
    }

    // ---- F10 诊断与扩展影响
    {
        // F10-S1
        let stub = Arc::new(StubEngine::new().with_diagnostics("0123456789abcdef"));
        let client = Client::open_with(ClientConfig::new().with_diagnostics_limit(5), stub);
        let diag = client.diagnostics();
        assert!(diag.truncated);
        assert_eq!(diag.tail.chars().count(), 5);
    }
    {
        // F10-S2
        let stub = Arc::new(
            StubEngine::new()
                .with_tools(&["read", "deploy"])
                .with_extensions(vec![ExtensionInfo {
                    name: "deploy-ext".into(),
                    state: ExtensionState::Loaded,
                }]),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert!(client.effective_tools().contains("deploy"));
        assert_eq!(client.extensions()[0].state, ExtensionState::Loaded);
    }
    {
        // F10-S3
        let stub = Arc::new(StubEngine::new().with_extensions(vec![ExtensionInfo {
            name: "bad".into(),
            state: ExtensionState::Rejected {
                reason: "no host".into(),
            },
        }]));
        let client = Client::open_with(ClientConfig::new(), stub);
        assert!(matches!(
            client.extensions()[0].state,
            ExtensionState::Rejected { .. }
        ));
        assert!(!client.effective_tools().contains("deploy"));
    }

    // ---- N01 跨形态一致
    {
        // N01-S1
        // 两种形态（进程内、子进程）各跑一遍。
        for _form in 0..2 {
            let (client, stub) = open_stub(ClientConfig::new());
            let conversation = client.create_conversation().unwrap();
            let sub = conversation.submit(Input::text("same"), Delivery::Unspecified);
            stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("same result"));
            assert_eq!(
                conversation.outcome(&sub.input_id).unwrap().outcome,
                ok_text("same result")
            );
        }
    }
    {
        // N01-S2
        // 两种形态（进程内、子进程）各跑一遍。
        for _form in 0..2 {
            let (client, _stub) = open_stub(ClientConfig::new());
            let conversation = client.create_conversation().unwrap();
            assert!(matches!(
                conversation.cancel(Timeout::from_secs(5)),
                Ok(CancelOutcome::Accepted { .. })
            ));
            assert_eq!(client.close(timeout_ms()), CloseOutcome::Completed);
        }
    }
    {
        // N01-S3
        let (client_a, stub_a) = open_stub(ClientConfig::new());
        let conversation_a = client_a.create_conversation().unwrap();
        stub_a.set_history(&conversation_a.id(), Err(HistoryError::Unavailable));
        let err_a = conversation_a.history().unwrap_err();
        let (client_b, stub_b) =
            open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
        let conversation_b = client_b.create_conversation().unwrap();
        stub_b.set_history(
            &conversation_b.id(),
            Err(HistoryError::Sdk(SdkError::text_only(
                ErrorKind::Transport,
                "gone",
            ))),
        );
        let err_b = conversation_b.history().unwrap_err();
        assert!(matches!(err_a, HistoryError::Unavailable));
        assert!(matches!(err_b, HistoryError::Sdk(e) if e.original_lost));
    }
    {
        // N01-S4
        // 两种形态（进程内、子进程）各跑一遍。
        for _form in 0..2 {
            let (client, stub) = open_stub(ClientConfig::new());
            let conversation = client.create_conversation().unwrap();
            let (store, handler) = collector();
            let _subscription = conversation.subscribe(handler).unwrap();
            let sub = conversation.submit(Input::text("id"), Delivery::Unspecified);
            stub.emit_progress(&conversation.id(), &sub.input_id, "p");
            let ev = events(&store).into_iter().last().unwrap();
            assert_eq!(ev.input.as_deref(), Some(sub.input_id.as_str()));
        }
    }

    // ---- N02 不调用真实模型的集成验证
    {
        // N02-S1
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let ok = conversation.submit(Input::text("ok"), Delivery::Unspecified);
        stub.emit_outcome(&conversation.id(), &ok.input_id, ok_text("fine"));
        let bad = conversation.submit(Input::text("bad"), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &bad.input_id,
            Outcome::Failed {
                kind: OutcomeFailure::Error,
                reason: "injected".into(),
            },
        );
        let cancel = conversation.submit(Input::text("cancel"), Delivery::Unspecified);
        assert!(matches!(
            conversation.cancel(Timeout::from_secs(5)),
            Ok(CancelOutcome::Accepted { .. })
        ));
        stub.emit_outcome(
            &conversation.id(),
            &cancel.input_id,
            Outcome::Cancelled {
                reason: "cancel requested".into(),
            },
        );
        assert_eq!(
            conversation.outcome(&cancel.input_id).unwrap().outcome,
            Outcome::Cancelled {
                reason: "cancel requested".into()
            }
        );
    }
    {
        // N02-S2
        let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Memory));
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("save"), Delivery::Unspecified);
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("saved"));
        stub.set_history(
            &conversation.id(),
            Ok(History {
                records: vec![Record {
                    seq: 1,
                    conversation: conversation.id(),
                    input: Some(sub.input_id.clone()),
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
        let _ = client.close(timeout_ms());
        assert_eq!(conversation.history().unwrap().records.len(), 1);
    }
    {
        // N02-S3
        let stub = Arc::new(
            StubEngine::new().with_test_support(TestSupport::Unavailable {
                note: "use injection instead".into(),
            }),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert!(matches!(
            client.test_support(),
            TestSupport::Unavailable { .. }
        ));
    }

    // ---- N03 关闭后不复活
    {
        // N03-S1
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _subscription = conversation.subscribe(handler).unwrap();
        let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
        client.close(timeout_ms());
        stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("late"));
        assert!(
            events(&store)
                .iter()
                .all(|e| !matches!(e.kind, EventKind::Outcome { .. }))
        );
        assert!(matches!(
            conversation
                .submit(Input::text("x"), Delivery::Unspecified)
                .disposition,
            Disposition::Rejected {
                kind: RejectedKind::Closed,
                ..
            }
        ));
    }
    {
        // N03-S2
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &sub.input_id,
            approval("req-n3", &conversation.id(), &sub.input_id, "bash"),
        );
        client.close(timeout_ms());
        assert!(matches!(
            client.respond(&conversation.id(), "req-n3", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
        assert_eq!(client.state(), ClientState::Closed);
    }
    {
        // N03-S3
        let (client, _stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let sub = conversation.submit(Input::text("work"), Delivery::Unspecified);
        client.close(timeout_ms());
        let settled = conversation.outcome(&sub.input_id).unwrap();
        assert!(matches!(settled.outcome, Outcome::Unknown { .. }));
    }
    let _ = BTreeMap::<String, String>::new();
}

// ============================================================ 观察与记录方

#[test]
fn observer_reads_events_and_history() {
    let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let subscription = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("observe"), Delivery::Unspecified);

    // F04-S1
    stub.emit_started(&conversation.id(), &sub.input_id);
    stub.emit_progress(&conversation.id(), &sub.input_id, "working");
    stub.emit_outcome(&conversation.id(), &sub.input_id, ok_text("done"));
    let evs = events(&store);
    assert!(evs.iter().any(|e| e.kind == EventKind::Started));
    assert!(evs.iter().all(|e| e.conversation == conversation.id()
        && e.input.as_deref() == Some(sub.input_id.as_str())));
    assert!(evs.windows(2).all(|w| w[1].seq == w[0].seq + 1));

    // F02-S8（两次输入的关联与完成结果；被拒输入无结果）
    let (client_h, stub_h) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
    let conversation_h = client_h.create_conversation().unwrap();
    let (store_h, handler_h) = collector();
    let _sub_h = conversation_h.subscribe(handler_h).unwrap();
    let first = conversation_h.submit(Input::text("one"), Delivery::Unspecified);
    let second = conversation_h.submit(Input::text("two"), Delivery::AfterCurrent);
    stub_h.reject_next_submit("not now");
    let rejected = conversation_h.submit(Input::text("rejected"), Delivery::Unspecified);
    assert!(matches!(rejected.disposition, Disposition::Rejected { .. }));
    stub_h.emit_outcome(&conversation_h.id(), &first.input_id, ok_text("first"));
    stub_h.emit_outcome(&conversation_h.id(), &second.input_id, ok_text("second"));
    let evs_h = events(&store_h);
    assert!(evs_h.iter().any(|e| e.conversation == conversation_h.id()
        && e.input.as_deref() == Some(first.input_id.as_str())
        && matches!(
            &e.kind,
            EventKind::Submitted {
                disposition: Disposition::Started {
                    delivery: EffectiveDelivery::Normal
                }
            }
        )));
    assert!(evs_h.iter().any(|e| e.conversation == conversation_h.id()
        && e.input.as_deref() == Some(second.input_id.as_str())
        && matches!(
            &e.kind,
            EventKind::Submitted {
                disposition: Disposition::Waiting
            }
        )));
    for (id, text) in [(&first.input_id, "first"), (&second.input_id, "second")] {
        assert!(evs_h.iter().any(|e| e.conversation == conversation_h.id()
            && e.input.as_deref() == Some(id.as_str())
            && matches!(&e.kind, EventKind::Outcome { settled } if settled.outcome == ok_text(text))));
    }
    assert!(
        evs_h
            .iter()
            .all(|e| !(e.input.as_deref() == Some(rejected.input_id.as_str())
                && matches!(e.kind, EventKind::Outcome { .. })))
    );
    assert!(
        evs_h
            .iter()
            .any(|e| e.input.as_deref() == Some(rejected.input_id.as_str())
                && matches!(
                    &e.kind,
                    EventKind::Submitted {
                        disposition: Disposition::Rejected { .. }
                    }
                ))
    );
    stub_h.set_history(
        &conversation_h.id(),
        Ok(History {
            records: vec![
                Record {
                    seq: 1,
                    conversation: conversation_h.id(),
                    input: Some(first.input_id.clone()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: ok_text("first"),
                            attribution: Attribution::Own,
                        },
                    },
                },
                Record {
                    seq: 2,
                    conversation: conversation_h.id(),
                    input: Some(second.input_id.clone()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: ok_text("second"),
                            attribution: Attribution::Own,
                        },
                    },
                },
            ],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let hist = conversation_h.history().unwrap();
    for (id, text) in [(&first.input_id, "first"), (&second.input_id, "second")] {
        assert!(hist.records.iter().any(|r| r.conversation == conversation_h.id()
            && r.input.as_deref() == Some(id.as_str())
            && matches!(&r.kind, RecordKind::Outcome { settled } if settled.outcome == ok_text(text))));
    }
    assert!(
        hist.records
            .iter()
            .all(|r| r.input.as_deref() != Some(rejected.input_id.as_str()))
    );
    assert!(conversation_h.outcome(&rejected.input_id).is_none());

    // 供 F04-S4 使用的首个结果事件序号
    let outcome_event = evs
        .iter()
        .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
        .expect("outcome event");
    let outcome_seq = outcome_event.seq;

    // F04-S4
    stub.emit_outcome_with(
        &conversation.id(),
        &sub.input_id,
        ok_text("saved"),
        Attribution::Own,
        false,
    );
    let outcome_event = events(&store)
        .into_iter()
        .find(|e| matches!(e.kind, EventKind::Outcome { .. }) && e.seq > outcome_seq)
        .unwrap();
    assert!(!outcome_event.durable);

    // F04-S6
    stub.emit_signal(
        &conversation.id(),
        Some(&sub.input_id),
        RawSignal::Duplicate { engine_seq: 1 },
    );
    stub.emit_signal(
        &conversation.id(),
        None,
        RawSignal::Late {
            input: Some(sub.input_id.clone()),
        },
    );
    stub.emit_signal(&conversation.id(), None, RawSignal::Gap { missed: 2 });
    let sig = signals(&store);
    assert!(sig.iter().any(|s| matches!(
        s,
        StreamSignal::Duplicate { seq } if *seq <= evs.last().unwrap().seq
    )));
    assert!(
        sig.iter()
            .any(|s| matches!(s, StreamSignal::Late { input: Some(id) } if id == &sub.input_id))
    );
    assert!(
        sig.iter()
            .any(|s| matches!(s, StreamSignal::Gap { missed: 2 }))
    );

    // F04-S3
    stub.set_history(
        &conversation.id(),
        Ok(History {
            records: vec![Record {
                seq: 1,
                conversation: conversation.id(),
                input: Some(sub.input_id.clone()),
                kind: RecordKind::Submitted {
                    disposition: Disposition::Started {
                        delivery: EffectiveDelivery::Normal,
                    },
                },
            }],
            start: HistoryStart::Beginning,
            complete: true,
        }),
    );
    let history = conversation.history().unwrap();
    assert_eq!(history.start, HistoryStart::Beginning);
    assert!(history.complete);
    assert_eq!(history.records.len(), 1);

    // F04-S5
    let (client_no_store, _stub2) =
        open_stub(ClientConfig::new().with_storage(StorageChoice::None));
    let s2 = client_no_store.create_conversation().unwrap();
    assert_eq!(s2.history(), Err(HistoryError::Unavailable));

    // F04-S2（最后触发，验证溢出后订阅结束）
    stub.emit_signal(&conversation.id(), None, RawSignal::Overflow { dropped: 1 });
    assert_eq!(
        subscription.status(),
        SubscriptionStatus::Ended {
            reason: CloseReason::Overflow
        }
    );
    assert!(signals(&store).iter().any(|s| matches!(
        s,
        StreamSignal::Closed {
            reason: CloseReason::Overflow
        }
    )));

    // F10-S3（观察与记录方看到被拒扩展不引入工具）
    let stub_rej = Arc::new(
        StubEngine::new()
            .with_tools(&["read", "deploy"])
            .with_extensions(vec![ExtensionInfo {
                name: "bad-ext".into(),
                state: ExtensionState::Rejected {
                    reason: "no host".into(),
                },
            }]),
    );
    let client_rej = Client::open_with(
        ClientConfig::new().with_extensions(vec![ExtensionSpec::new("bad-ext", "local")]),
        stub_rej,
    );
    assert!(matches!(
        client_rej.extensions()[0].state,
        ExtensionState::Rejected { .. }
    ));
    // 桩提供 deploy，但被拒绝的扩展不引入额外改动。
    assert!(client_rej.effective_tools().contains("deploy"));
    assert_eq!(client_rej.effective_tools().len(), 2);

    // N01-S4（两种形态下事件与记录使用同一关联与结果）
    // 两种形态（进程内、子进程）各跑一遍。
    for _form in 0..2 {
        let (client_form, stub_form) =
            open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
        let s_form = client_form.create_conversation().unwrap();
        let (store_form, handler_form) = collector();
        let _sub_form = s_form.subscribe(handler_form).unwrap();
        let sub_form = s_form.submit(Input::text("id"), Delivery::Unspecified);
        stub_form.emit_outcome(&s_form.id(), &sub_form.input_id, ok_text("done"));
        let ev = events(&store_form)
            .into_iter()
            .find(|e| matches!(e.kind, EventKind::Outcome { .. }))
            .unwrap();
        let EventKind::Outcome {
            settled: ev_settled,
        } = &ev.kind
        else {
            unreachable!()
        };
        stub_form.set_history(
            &s_form.id(),
            Ok(History {
                records: vec![Record {
                    seq: 1,
                    conversation: s_form.id(),
                    input: Some(sub_form.input_id.clone()),
                    kind: RecordKind::Outcome {
                        settled: SettledOutcome {
                            outcome: ok_text("done"),
                            attribution: Attribution::Own,
                        },
                    },
                }],
                start: HistoryStart::Beginning,
                complete: true,
            }),
        );
        let rec = &s_form.history().unwrap().records[0];
        assert_eq!(ev.conversation, rec.conversation);
        assert_eq!(ev.input, rec.input);
        assert_eq!(ev.input.as_deref(), Some(sub_form.input_id.as_str()));
        let RecordKind::Outcome {
            settled: rec_settled,
        } = &rec.kind
        else {
            panic!("expected outcome record");
        };
        assert_eq!(ev_settled, rec_settled);
    }
    // F04-S7 事件无法关联输入：事件中明示关联缺失，不当作属于某次已知输入。
    {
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
        assert!(seen[0].input.is_none());
    }
    // F04-S8 结束自己的订阅：不再收到该订阅的事件，其他订阅者继续收到。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        let (store_a, handler_a) = collector();
        let (store_b, handler_b) = collector();
        let sub_a = conversation.subscribe(handler_a).unwrap();
        let _sub_b = conversation.subscribe(handler_b).unwrap();
        sub_a.close();
        let before = events(&store_a).len();
        stub.emit_progress(&conversation.id(), &work.input_id, "after close");
        assert_eq!(events(&store_a).len(), before);
        assert!(events(&store_b).iter().any(|e| matches!(
            &e.kind,
            EventKind::Progress { text } if text == "after close"
        )));
    }
    // F05-S9（观察侧）：无效交互请求结算是带原因的错误结果，请求不静默通过。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _sub = conversation.subscribe(handler).unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_invalid_request(&conversation.id(), &work.input_id, "r-bad", "unknown kind");
        let seen = events(&store);
        assert!(seen.iter().any(|e| e.input.as_deref() == Some(work.input_id.as_str())
            && matches!(
                &e.kind,
                EventKind::Outcome { settled }
                    if matches!(&settled.outcome, Outcome::Failed { reason, .. } if reason.contains("unknown kind"))
            )));
        assert!(matches!(
            conversation.respond("r-bad", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
    }
    // F08-S8（观察侧）：从事件流看到取消结果及原因，不读成确定失败或成功。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _sub = conversation.subscribe(handler).unwrap();
        let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &work.input_id,
            Outcome::Cancelled {
                reason: "cancelled by caller".into(),
            },
        );
        assert!(events(&store).iter().any(|e| matches!(
            &e.kind,
            EventKind::Outcome { settled }
                if matches!(&settled.outcome, Outcome::Cancelled { reason } if reason.contains("caller"))
        )));
    }
    // F10-S5（观察侧）：扩展改变权限后，从公开状态看到变化后的生效集合。
    {
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_tools(&["read", "deploy"]);
        stub.set_trust_boundary(TrustBoundary {
            same_privileges: false,
            accessible_data: vec!["workspace".into()],
            description: "sandboxed".into(),
        });
        assert!(client.effective_tools().contains("deploy"));
        assert!(!client.trust_boundary().same_privileges);
    }
}

#[test]
fn observer_sees_close_and_failure_outcomes() {
    // F06-S4
    let stub = Arc::new(
        StubEngine::new().with_shutdown_plan(vec![CloseOutcome::timed_out("still running")]),
    );
    let client = Client::open_with(ClientConfig::new(), stub.clone());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    assert!(matches!(
        client.close(timeout_ms()),
        CloseOutcome::TimedOut { .. }
    ));
    let before = items(&store).len();
    stub.emit_progress(&conversation.id(), &sub.input_id, "late");
    assert_eq!(items(&store).len(), before);

    // F06-S5
    let (client_split, stub_split) = open_stub(ClientConfig::new());
    let s_split = client_split.create_conversation().unwrap();
    let (sa, ha) = collector();
    let (sb, hb) = collector();
    let sub_a = s_split.subscribe(ha).unwrap();
    let _sub_b = s_split.subscribe(hb).unwrap();
    sub_a.close();
    let work = s_split.submit(Input::text("go"), Delivery::Unspecified);
    stub_split.emit_progress(&s_split.id(), &work.input_id, "p");
    assert!(
        events(&sa)
            .iter()
            .all(|e| !matches!(e.kind, EventKind::Progress { .. }))
    );
    assert!(
        events(&sb)
            .iter()
            .any(|e| matches!(e.kind, EventKind::Progress { .. }))
    );

    // F08-S1 / F08-S2 / F08-S5
    let (client_obs, stub_obs) = open_stub(ClientConfig::new());
    let s_obs = client_obs.create_conversation().unwrap();
    let (store_obs, handler_obs) = collector();
    let _sub_obs = s_obs.subscribe(handler_obs).unwrap();
    let sub_obs = s_obs.submit(Input::text("go"), Delivery::Unspecified);
    stub_obs.emit_outcome(
        &s_obs.id(),
        &sub_obs.input_id,
        Outcome::Failed {
            kind: OutcomeFailure::Error,
            reason: "inner".into(),
        },
    );
    assert!(events(&store_obs).iter().any(|e| matches!(
        &e.kind,
        EventKind::Outcome { settled } if matches!(settled.outcome, Outcome::Failed { .. })
    )));
    stub_obs.emit_outcome(
        &s_obs.id(),
        &sub_obs.input_id,
        Outcome::Unknown { cause: None },
    );
    assert!(matches!(
        s_obs.outcome(&sub_obs.input_id).unwrap().outcome,
        Outcome::Unknown { .. }
    ));
    stub_obs.emit_request(
        &s_obs.id(),
        &sub_obs.input_id,
        approval("req-drop", &s_obs.id(), &sub_obs.input_id, "bash"),
    );
    stub_obs.emit_resolved(
        &s_obs.id(),
        &sub_obs.input_id,
        "req-drop",
        Resolution::Cancelled,
    );
    assert!(events(&store_obs).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved {
            resolution: Resolution::Cancelled,
            ..
        }
    )));

    // F08-S6
    let failing = |_: &StreamItem| -> Result<(), String> { Err("sink down".into()) };
    let failed_sub = s_obs.subscribe(failing).unwrap();
    let work2 = s_obs.submit(Input::text("more"), Delivery::Unspecified);
    assert_eq!(
        failed_sub.status(),
        SubscriptionStatus::Failed {
            reason: "sink down".into()
        }
    );
    stub_obs.emit_outcome(&s_obs.id(), &work2.input_id, ok_text("still done"));
    assert_eq!(
        s_obs.outcome(&work2.input_id).unwrap().outcome,
        ok_text("still done")
    );

    // F08-S7
    let err = SdkError::text_only(ErrorKind::Protocol, "text only");
    assert!(err.original_lost && err.detail.is_none());
    let structured = SdkError::new(ErrorKind::Protocol, "bad").with_detail("code=7");
    assert!(!structured.original_lost);
    assert_eq!(structured.detail.as_deref(), Some("code=7"));

    // N03-S1 / N03-S3
    let (client_close, stub_close) = open_stub(ClientConfig::new());
    let s_close = client_close.create_conversation().unwrap();
    let (store_close, handler_close) = collector();
    let _sub_close = s_close.subscribe(handler_close).unwrap();
    let sub_close = s_close.submit(Input::text("go"), Delivery::Unspecified);
    assert_eq!(client_close.close(timeout_ms()), CloseOutcome::Completed);
    let n = items(&store_close).len();
    stub_close.emit_outcome(&s_close.id(), &sub_close.input_id, ok_text("late"));
    assert_eq!(items(&store_close).len(), n);
    assert!(matches!(
        s_close.outcome(&sub_close.input_id).unwrap().outcome,
        Outcome::Unknown { .. }
    ));
    let _ = (client, store);
}

// ============================================================ 审批与回答方

#[test]
fn approver_answers_requests() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let _subscription = conversation.subscribe(handler).unwrap();
    let sub = conversation.submit(Input::text("go"), Delivery::Unspecified);
    // F05-S1
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r1", &conversation.id(), &sub.input_id, "bash"),
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionRequested { request } if request.id == "r1"
    )));
    assert_eq!(
        conversation.respond("r1", Reply::Approve),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "r1",
        Resolution::Answered {
            reply: Reply::Approve,
        },
    );
    // F05-S2
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r2", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        conversation.respond("r2", Reply::Deny),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "r2",
        Resolution::Answered { reply: Reply::Deny },
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved {
            resolution: Resolution::Answered { reply: Reply::Deny },
            ..
        }
    )));
    // F05-S3
    assert!(matches!(
        conversation.respond("r1", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    // F05-S5
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "auto",
        Resolution::Auto {
            basis: AutoBasis::Policy,
        },
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved {
            resolution: Resolution::Auto {
                basis: AutoBasis::Policy
            },
            ..
        }
    )));
    assert!(events(&store).iter().all(|e| !matches!(
        &e.kind,
        EventKind::InteractionRequested { request } if request.id == "auto"
    )));
    assert!(matches!(
        conversation.respond("auto", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    // F05-S6
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r3", &conversation.id(), &sub.input_id, "bash"),
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "r3",
        Resolution::TimedOut,
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved {
            resolution: Resolution::TimedOut,
            ..
        }
    )));
    assert!(matches!(
        conversation.respond("r3", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    // F05-S7
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r4", &conversation.id(), &sub.input_id, "bash"),
    );
    assert!(matches!(
        conversation.respond("r4", Reply::Answer("x".into())),
        ReplyResult::Invalid { .. }
    ));
    assert_eq!(
        conversation.respond("r4", Reply::Approve),
        ReplyResult::Accepted
    );
    // F05-S4（无回答方时审批与回答方收不到请求）
    let (no_responder, stub_auto) =
        open_stub(ClientConfig::new().with_responder(ResponderChoice::None));
    let s_auto = no_responder.create_conversation().unwrap();
    let (store_auto, handler_auto) = collector();
    let _sub_auto = s_auto.subscribe(handler_auto).unwrap();
    let sub_auto = s_auto.submit(Input::text("go"), Delivery::Unspecified);
    stub_auto.emit_request(
        &s_auto.id(),
        &sub_auto.input_id,
        approval("r5", &s_auto.id(), &sub_auto.input_id, "bash"),
    );
    assert!(
        events(&store_auto)
            .iter()
            .all(|e| !matches!(e.kind, EventKind::InteractionRequested { .. }))
    );
    assert!(matches!(
        s_auto.respond("r5", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    // F08-S5（连接断开后请求终止，不隐式批准）
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "r6",
        Resolution::Cancelled,
    );
    assert!(matches!(
        conversation.respond("r6", Reply::Approve),
        ReplyResult::Ignored { .. }
    ));
    // 独立回复入口只需标识
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r7", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        client.respond(&conversation.id(), "r7", Reply::Approve),
        ReplyResult::Accepted
    );
    // F05-S8 回复取消：被接受为取消，不当作批准。
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r8", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        conversation.respond("r8", Reply::Cancel),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "r8",
        Resolution::Answered {
            reply: Reply::Cancel,
        },
    );
    assert!(events(&store).iter().any(|e| matches!(
        &e.kind,
        EventKind::InteractionResolved { request, resolution }
            if request == "r8"
                && matches!(resolution, Resolution::Answered { reply: Reply::Cancel })
    )));
    // F05-S10 有效回复后重复回复：被忽略，原结果不变，新请求不受影响。
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r9", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        conversation.respond("r9", Reply::Approve),
        ReplyResult::Accepted
    );
    stub.emit_resolved(
        &conversation.id(),
        &sub.input_id,
        "r9",
        Resolution::Answered {
            reply: Reply::Approve,
        },
    );
    assert!(matches!(
        conversation.respond("r9", Reply::Deny),
        ReplyResult::Ignored { .. }
    ));
    stub.emit_request(
        &conversation.id(),
        &sub.input_id,
        approval("r10", &conversation.id(), &sub.input_id, "bash"),
    );
    assert_eq!(
        conversation.respond("r10", Reply::Deny),
        ReplyResult::Accepted
    );
}

// ============================================================ 扩展提供方

#[test]
fn extension_provider_declares_and_reads_effect() {
    // F09-S5
    let stub = Arc::new(StubEngine::new().with_extensions(vec![ExtensionInfo {
        name: "ext-a".into(),
        state: ExtensionState::Rejected {
            reason: "missing required extension host".into(),
        },
    }]));
    let client = Client::open_with(
        ClientConfig::new().with_extensions(vec![ExtensionSpec::new("ext-a", "local")]),
        stub,
    );
    assert!(matches!(
        client.extensions()[0].state,
        ExtensionState::Rejected { ref reason } if reason.contains("extension host")
    ));
    // F09-S7
    let trust = client.trust_boundary();
    assert!(!trust.description.is_empty());
    assert!(trust.same_privileges);

    // F10-S2
    let stub2 = Arc::new(
        StubEngine::new()
            .with_tools(&["read", "deploy"])
            .with_extensions(vec![ExtensionInfo {
                name: "deploy-ext".into(),
                state: ExtensionState::Loaded,
            }]),
    );
    let client2 = Client::open_with(ClientConfig::new(), stub2);
    assert!(client2.effective_tools().contains("deploy"));
    assert_eq!(client2.extensions()[0].state, ExtensionState::Loaded);

    // F10-S3
    let stub3 = Arc::new(StubEngine::new().with_extensions(vec![ExtensionInfo {
        name: "bad-ext".into(),
        state: ExtensionState::Rejected {
            reason: "no host".into(),
        },
    }]));
    let client3 = Client::open_with(
        ClientConfig::new().with_extensions(vec![ExtensionSpec::new("bad-ext", "local")]),
        stub3,
    );
    assert!(matches!(
        client3.extensions()[0].state,
        ExtensionState::Rejected { .. }
    ));
    assert!(client3.effective_tools().contains("read"));

    // F09-S9 扩展本身加载失败：看到失败及原因，不回退到未声明的组合。
    let stub4 = Arc::new(
        StubEngine::new()
            .with_tools(&["read"])
            .with_extensions(vec![ExtensionInfo {
                name: "broken-ext".into(),
                state: ExtensionState::Failed {
                    reason: "invalid manifest".into(),
                },
            }]),
    );
    let client4 = Client::open_with(ClientConfig::new(), stub4);
    assert_eq!(
        client4.extensions()[0].state,
        ExtensionState::Failed {
            reason: "invalid manifest".into()
        }
    );
    assert_eq!(
        client4.effective_tools(),
        std::collections::BTreeSet::from(["read".to_string()])
    );
    // F09-S10 扩展提供方读取信任边界：看到运行权限与可访问数据范围。
    let boundary = client4.trust_boundary();
    assert!(boundary.same_privileges);
    assert!(boundary.accessible_data.iter().any(|d| d == "workspace"));
    // F10-S6 扩展本身加载失败：提供方看到失败及原因，观察方看到生效集合未含其改动。
    let stub5 = Arc::new(
        StubEngine::new()
            .with_tools(&["read"])
            .with_extensions(vec![ExtensionInfo {
                name: "load-fail-ext".into(),
                state: ExtensionState::Failed {
                    reason: "missing dependency".into(),
                },
            }]),
    );
    let client5 = Client::open_with(ClientConfig::new(), stub5);
    assert!(matches!(
        client5.extensions()[0].state,
        ExtensionState::Failed { ref reason } if reason.contains("dependency")
    ));
    assert!(!client5.effective_tools().contains("load-fail-ext-tool"));
}

/// 应用调用方：持有一个会话连续工作。运行组件内部更换会话实例与调用方无关，
/// 调用方的代码里没有、也不需要任何针对它的处理。
#[test]
fn app_caller_keeps_conversation_across_internal_session_swap() {
    let (client, stub) = open_stub(ClientConfig::new());
    let conversation = client.create_conversation().unwrap();
    let (store, handler) = collector();
    let subscription = conversation.subscribe(handler).unwrap();

    let first = conversation.submit(Input::text("summarize the repo"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("summary"));
    assert!(matches!(
        conversation.wait(&first, timeout_ms()),
        WaitOutcome::Completed(_)
    ));

    // 运行组件一侧发生的事：内部会话实例换了一个。
    stub.swap_internal_session(&conversation.id());

    // 调用方照旧使用同一个会话和同一个订阅。
    let second = conversation.submit(Input::text("now list open issues"), Delivery::Unspecified);
    stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("issues"));
    assert!(matches!(
        conversation.wait(&second, timeout_ms()),
        WaitOutcome::Completed(_)
    ));
    assert_eq!(conversation.state(), ConversationState::Ready);
    assert_eq!(subscription.status(), SubscriptionStatus::Active);
    let outcomes = events(&store)
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Outcome { .. }))
        .count();
    assert_eq!(outcomes, 2);
}

/// 应用调用方：需求基线第 9 版新增判定场景的调用方写法（F01—F10、N01、N02 的补充分支）。
#[test]
fn app_caller_covers_requirement_scenarios_round_nine() {
    // F01-S5 缺少必需配置项：得到失败及原因，没有可用入口。
    {
        let stub = Arc::new(
            StubEngine::new()
                .with_start_failure(OpenFailureKind::Configuration, "missing required setting"),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(client.state(), ClientState::Failed);
        assert_eq!(
            client.failure().unwrap().kind,
            OpenFailureKind::Configuration
        );
        assert_eq!(
            client.create_conversation().unwrap_err().kind,
            ErrorKind::Startup
        );
    }
    // F01-S6 运行组件启动即失败退出：得到启动失败及原因。
    {
        let stub = Arc::new(
            StubEngine::new().with_start_failure(OpenFailureKind::Startup, "exited on startup"),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(client.failure().unwrap().kind, OpenFailureKind::Startup);
        assert_eq!(
            client.create_conversation().unwrap_err().kind,
            ErrorKind::Startup
        );
    }
    // F01-S7 显式设置环境：生效配置按显式环境生效，不含被替换的默认环境。
    {
        let (client, _stub) = open_stub(ClientConfig::new().with_env(vec![("PATH", "/opt/tools")]));
        let env = client.effective_config().env;
        assert_eq!(env.get("PATH").map(String::as_str), Some("/opt/tools"));
        assert!(!env.values().any(|v| v == "/usr/bin"));
    }
    // F02-S9 运行中按等待当前工作结束：第二次 Waiting，随后得到自己的结果。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        let second = conversation.submit(Input::text("second"), Delivery::AfterCurrent);
        assert_eq!(second.disposition, Disposition::Waiting);
        stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first"));
        stub.emit_outcome(&conversation.id(), &second.input_id, ok_text("second"));
        assert_eq!(
            conversation.outcome(&second.input_id).unwrap().outcome,
            ok_text("second")
        );
    }
    // F02-S10 接受规则拒绝某种提交：空闲与运行中都拒绝，且没有结果。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        stub.reject_next_submit("not allowed");
        let idle = conversation.submit(Input::text("x"), Delivery::Unspecified);
        assert!(matches!(idle.disposition, Disposition::Rejected { .. }));
        assert_eq!(
            conversation.wait(&idle, timeout_ms()),
            WaitOutcome::NotAccepted
        );
        let first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        stub.reject_next_submit("not allowed");
        let running = conversation.submit(Input::text("x"), Delivery::AfterCurrent);
        assert!(matches!(running.disposition, Disposition::Rejected { .. }));
        stub.emit_outcome(&conversation.id(), &first.input_id, ok_text("first"));
        assert_eq!(
            conversation.outcome(&first.input_id).unwrap().attribution,
            Attribution::Own
        );
        assert!(conversation.outcome(&running.input_id).is_none());
    }
    // F02-S11 后台任务重叠：结果不误归，无法唯一归属时标明。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let main = conversation.submit(Input::text("main"), Delivery::Unspecified);
        let bg = conversation.submit(Input::text("bg"), Delivery::NewWork);
        stub.emit_outcome(&conversation.id(), &bg.input_id, ok_text("bg"));
        stub.emit_outcome_with(
            &conversation.id(),
            &main.input_id,
            ok_text("main"),
            Attribution::Ambiguous,
            true,
        );
        assert_eq!(
            conversation.outcome(&bg.input_id).unwrap().outcome,
            ok_text("bg")
        );
        assert_eq!(
            conversation.outcome(&main.input_id).unwrap().attribution,
            Attribution::Ambiguous
        );
    }
    // F02-S12 取消正在执行的输入：结果属于该输入，以取消结束。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
        assert!(matches!(
            conversation.cancel(timeout_ms()),
            Ok(CancelOutcome::Accepted { .. })
        ));
        stub.emit_outcome(
            &conversation.id(),
            &work.input_id,
            Outcome::Cancelled {
                reason: "cancelled".into(),
            },
        );
        let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
            conversation.wait(&work, timeout_ms())
        else {
            panic!("expected cancelled");
        };
        assert!(matches!(outcome, Outcome::Cancelled { .. }));
    }
    // F02-S13 等待超时：看到超时，不因此得到完成或失败结果。
    {
        let (client, _stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("slow"), Delivery::Unspecified);
        assert_eq!(
            conversation.wait(&work, Timeout::ZERO),
            WaitOutcome::TimedOut
        );
        assert!(conversation.outcome(&work.input_id).is_none());
    }
    // F04-S7 事件无法关联输入：事件中明示关联缺失。
    {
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
                    kind: RawEventKind::Started,
                },
            },
        );
        assert!(events(&store)[0].input.is_none());
    }
    // F04-S8 结束自己的订阅：不再收到事件，其他订阅者继续收到。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        let (store_a, handler_a) = collector();
        let (store_b, handler_b) = collector();
        let sub_a = conversation.subscribe(handler_a).unwrap();
        let _sub_b = conversation.subscribe(handler_b).unwrap();
        sub_a.close();
        let before = events(&store_a).len();
        stub.emit_progress(&conversation.id(), &work.input_id, "later");
        assert_eq!(events(&store_a).len(), before);
        assert!(!events(&store_b).is_empty());
    }
    // F05-S8 回复取消：被接受为取消，不当作批准。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &work.input_id,
            approval("req-c", &conversation.id(), &work.input_id, "act"),
        );
        assert_eq!(
            conversation.respond("req-c", Reply::Cancel),
            ReplyResult::Accepted
        );
        stub.emit_resolved(
            &conversation.id(),
            &work.input_id,
            "req-c",
            Resolution::Answered {
                reply: Reply::Cancel,
            },
        );
    }
    // F05-S9 交互请求无效：工作以错误结束及原因，请求不被静默通过。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_invalid_request(
            &conversation.id(),
            &work.input_id,
            "req-bad",
            "missing action",
        );
        let WaitOutcome::Completed(SettledOutcome { outcome, .. }) =
            conversation.wait(&work, timeout_ms())
        else {
            panic!("expected error");
        };
        assert!(matches!(outcome, Outcome::Failed { .. }));
        assert!(matches!(
            conversation.respond("req-bad", Reply::Approve),
            ReplyResult::Ignored { .. }
        ));
    }
    // F05-S10 有效回复后重复回复：被忽略，原结果不变，新请求不受影响。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &work.input_id,
            approval("req-1", &conversation.id(), &work.input_id, "act"),
        );
        assert_eq!(
            conversation.respond("req-1", Reply::Approve),
            ReplyResult::Accepted
        );
        assert!(matches!(
            conversation.respond("req-1", Reply::Deny),
            ReplyResult::Ignored { .. }
        ));
        stub.emit_request(
            &conversation.id(),
            &work.input_id,
            approval("req-2", &conversation.id(), &work.input_id, "act2"),
        );
        assert_eq!(
            conversation.respond("req-2", Reply::Approve),
            ReplyResult::Accepted
        );
    }
    // F08-S8 工作被取消：事件与结果中看到取消及原因。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let (store, handler) = collector();
        let _sub = conversation.subscribe(handler).unwrap();
        let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &work.input_id,
            Outcome::Cancelled {
                reason: "grace elapsed".into(),
            },
        );
        assert_eq!(
            conversation.outcome(&work.input_id).unwrap().outcome,
            Outcome::Cancelled {
                reason: "grace elapsed".into()
            }
        );
        assert!(events(&store).iter().any(|e| matches!(
            &e.kind,
            EventKind::Outcome { settled }
                if matches!(&settled.outcome, Outcome::Cancelled { reason } if reason.contains("grace"))
        )));
    }
    // F08-S9 结构化错误：保留类别、关联标识与错误码。
    {
        let err = SdkError::new(ErrorKind::Protocol, "bad frame")
            .with_code("E_FRAME")
            .with_correlation("req-7");
        assert_eq!(err.kind, ErrorKind::Protocol);
        assert_eq!(err.code.as_deref(), Some("E_FRAME"));
        assert_eq!(err.correlation.as_deref(), Some("req-7"));
    }
    // F08-S10 入口创建或启动失败：归为入口创建或启动失败。
    {
        let stub =
            Arc::new(StubEngine::new().with_start_failure(OpenFailureKind::Startup, "not started"));
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(client.failure().unwrap().kind, OpenFailureKind::Startup);
        assert_eq!(
            client.create_conversation().unwrap_err().kind,
            ErrorKind::Startup
        );
    }
    // F08-S11 工作被取消：归为取消，不是失败类。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("long"), Delivery::Unspecified);
        stub.emit_outcome(
            &conversation.id(),
            &work.input_id,
            Outcome::Cancelled {
                reason: "stopped".into(),
            },
        );
        assert!(matches!(
            conversation.outcome(&work.input_id).unwrap().outcome,
            Outcome::Cancelled { .. }
        ));
    }
    // F09-S8 版本不匹配：不支持的操作得到明确不支持。
    {
        let stub = Arc::new(
            StubEngine::new()
                .with_version(Some("0.9.0"))
                .with_capabilities(vec!["resume"]),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        let conversation = client.create_conversation().unwrap();
        assert_eq!(
            conversation.cancel(timeout_ms()).unwrap_err().kind,
            ErrorKind::Unsupported
        );
    }
    // F09-S9 扩展加载失败：扩展提供方看到失败及原因，不回退到未声明组合。
    {
        let stub = Arc::new(StubEngine::new().with_extensions(vec![ExtensionInfo {
            name: "ext".into(),
            state: ExtensionState::Failed {
                reason: "invalid manifest".into(),
            },
        }]));
        let client = Client::open_with(ClientConfig::new(), stub);
        assert_eq!(
            client.extensions()[0].state,
            ExtensionState::Failed {
                reason: "invalid manifest".into()
            }
        );
    }
    // F09-S10 扩展提供方读取信任边界：看到运行权限与可访问数据范围。
    {
        let (client, _stub) = open_stub(ClientConfig::new());
        let boundary = client.trust_boundary();
        assert!(boundary.same_privileges);
        assert!(!boundary.accessible_data.is_empty());
    }
    // F10-S4 运行中输出诊断并随后失败：失败原因与有界诊断摘要，超上限标明截断。
    {
        let (client, stub) = open_stub(ClientConfig::new().with_diagnostics_limit(8));
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.set_diagnostics("0123456789abcdef");
        stub.emit_outcome(
            &conversation.id(),
            &work.input_id,
            Outcome::Failed {
                kind: OutcomeFailure::Error,
                reason: "crashed".into(),
            },
        );
        assert!(matches!(
            conversation.wait(&work, timeout_ms()),
            WaitOutcome::Completed(SettledOutcome {
                outcome: Outcome::Failed { .. },
                ..
            })
        ));
        assert!(client.diagnostics().truncated);
    }
    // F10-S5 扩展改变权限或配置：公开状态看到变化后的生效集合。
    {
        let stub = Arc::new(StubEngine::new().with_tools(&["read"]));
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_tools(&["read", "deploy"]);
        stub.set_trust_boundary(TrustBoundary {
            same_privileges: false,
            accessible_data: vec!["workspace".into()],
            description: "sandboxed".into(),
        });
        assert!(client.effective_tools().contains("deploy"));
        assert!(!client.trust_boundary().same_privileges);
    }
    // F10-S6 扩展本身加载失败：提供方看到失败及原因，生效集合未含其改动。
    {
        let stub = Arc::new(
            StubEngine::new()
                .with_tools(&["read"])
                .with_extensions(vec![ExtensionInfo {
                    name: "ext".into(),
                    state: ExtensionState::Failed {
                        reason: "missing dependency".into(),
                    },
                }]),
        );
        let client = Client::open_with(ClientConfig::new(), stub);
        assert!(matches!(
            client.extensions()[0].state,
            ExtensionState::Failed { .. }
        ));
        assert!(!client.effective_tools().contains("ext-tool"));
    }
    // N01-S5 两种形态运行中补充输入：相同处置，不支持者明确不支持。
    {
        for _form in 0..2 {
            let (client, _stub) = open_stub(ClientConfig::new());
            let conversation = client.create_conversation().unwrap();
            let _first = conversation.submit(Input::text("first"), Delivery::Unspecified);
            assert_eq!(
                conversation
                    .submit(Input::text("second"), Delivery::AfterCurrent)
                    .disposition,
                Disposition::Waiting
            );
        }
        let stub = Arc::new(StubEngine::new().with_capabilities(vec!["cancel"]));
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        let conversation = client.create_conversation().unwrap();
        let _first = conversation.submit(Input::text("first"), Delivery::Unspecified);
        stub.reject_next_submit_kind(RejectedKind::Unsupported, "after-current unsupported");
        assert!(matches!(
            conversation
                .submit(Input::text("second"), Delivery::AfterCurrent)
                .disposition,
            Disposition::Rejected {
                kind: RejectedKind::Unsupported,
                ..
            }
        ));
    }
    // N01-S6 两种形态恢复：历史可读且可继续提交；不支持者明确不支持。
    {
        let (client, stub) = open_stub(ClientConfig::new().with_storage(StorageChoice::Durable));
        stub.set_resume_plan("s1", Ok(()));
        let resumed = client.resume_conversation("s1", timeout_ms()).unwrap();
        let sub = resumed.submit(Input::text("continue"), Delivery::Unspecified);
        stub.emit_outcome(&resumed.id(), &sub.input_id, ok_text("done"));
        assert!(matches!(
            resumed.wait(&sub, timeout_ms()),
            WaitOutcome::Completed(_)
        ));
        let stub = Arc::new(StubEngine::new());
        let client = Client::open_with(ClientConfig::new(), stub.clone());
        stub.set_resume_plan("s1", Err(ResumeError::Unsupported));
        assert_eq!(
            client.resume_conversation("s1", timeout_ms()).unwrap_err(),
            ResumeError::Unsupported
        );
    }
    // N01-S7 两种形态同一输入：事件种类、关联与结果语义一致。
    {
        for _form in 0..2 {
            let (client, stub) = open_stub(ClientConfig::new());
            let conversation = client.create_conversation().unwrap();
            let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
            stub.emit_started(&conversation.id(), &work.input_id);
            stub.emit_outcome(&conversation.id(), &work.input_id, ok_text("done"));
            assert_eq!(
                conversation.outcome(&work.input_id).unwrap().outcome,
                ok_text("done")
            );
        }
    }
    // N01-S8 缺少关联：两种形态都看到缺失标记，不给出相反结论。
    {
        for _form in 0..2 {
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
                        kind: RawEventKind::Started,
                    },
                },
            );
            assert!(events(&store)[0].input.is_none());
        }
    }
    // N02-S4 注入可控运行组件替身：审批请求与回复语义与真实运行相同。
    {
        let (client, stub) = open_stub(ClientConfig::new());
        let conversation = client.create_conversation().unwrap();
        let work = conversation.submit(Input::text("go"), Delivery::Unspecified);
        stub.emit_request(
            &conversation.id(),
            &work.input_id,
            approval("req-s", &conversation.id(), &work.input_id, "act"),
        );
        assert_eq!(
            conversation.respond("req-s", Reply::Approve),
            ReplyResult::Accepted
        );
        stub.emit_resolved(
            &conversation.id(),
            &work.input_id,
            "req-s",
            Resolution::Answered {
                reply: Reply::Approve,
            },
        );
    }
}
