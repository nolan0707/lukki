//! 探针用例：针对边界上的重复、迟到、失效与超时情形补充检查。

mod common;

use agent002_session_contract::contract::*;
use common::*;
use std::time::Duration;

#[test]
fn probe_close_wait_times_out_while_work_unfinished() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let work = runtime.begin_work();
    let close = created.handle.close();
    let err = close
        .wait(Duration::from_millis(10))
        .expect_err("在途工作未完成");
    assert_eq!(err, WaitError::TimedOut);

    work.finish(WorkTerminal::Completed).expect("完成");
    let result = created
        .handle
        .close()
        .wait(Duration::from_secs(1))
        .expect("再次等待关闭");
    assert_eq!(result.outcome, CloseOutcome::Succeeded);
    assert_eq!(result.in_flight, vec![WorkTerminal::Completed]);
}

#[test]
fn probe_duplicate_close_is_idempotent() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let first = created
        .handle
        .close()
        .wait(Duration::from_secs(1))
        .expect("第一次关闭");
    let second = created
        .handle
        .close()
        .wait(Duration::from_secs(1))
        .expect("第二次关闭");
    assert_eq!(first.outcome, CloseOutcome::Succeeded);
    assert_eq!(second.outcome, CloseOutcome::Succeeded);
    assert_eq!(created.handle.status(), HandleStatus::Closed);
}

#[test]
fn probe_invalidated_handle_write_rejected() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let _first = store.load_runtime(&created.id).unwrap();
    let _replacement = store.load_runtime(&created.id).unwrap();
    assert_eq!(created.handle.status(), HandleStatus::Invalidated);
    let result = submit(&created.handle, "旧句柄写入");
    assert_eq!(result.error(), Some(&WriteError::HandleInvalidated));
}

#[test]
fn probe_invalid_session_id_rejected() {
    assert!(SessionId::parse("").is_err());
    let id = SessionId::parse("任意非空文本").expect("非空标识可还原");
    assert_eq!(id.as_str(), "任意非空文本");
}

#[test]
fn probe_request_without_key_is_not_deduplicated() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let a = submit(&created.handle, "同样文字");
    let b = submit(&created.handle, "同样文字");
    assert_ne!(a.write_id(), b.write_id());
    assert!(!a.is_replayed() && !b.is_replayed());
}

#[test]
fn probe_interrupt_on_closed_handle_rejected() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .close()
        .wait(Duration::from_secs(1))
        .expect("关闭");
    assert_eq!(created.handle.interrupt().err(), Some(HandleError::Closed));
}

#[test]
fn probe_update_config_on_closed_handle_rejected() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    created
        .handle
        .close()
        .wait(Duration::from_secs(1))
        .expect("关闭");
    let result = created.handle.update_config(ConfigUpdate {
        acceptance: Some(AcceptanceRule::Accept),
        interrupt: None,
    });
    assert_eq!(result, Err(HandleError::Closed));
}

#[test]
fn probe_abandoned_response_not_recorded() {
    let (_storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let draft = runtime.begin_response();
    draft.abandon();
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
}

#[test]
fn probe_unflushed_fact_not_visible_to_reader_until_flush() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let runtime = store.load_runtime(&created.id).unwrap();
    let receipt = runtime
        .append_fact(NewFact::new(FactKind::ToolResult, "工具结果"))
        .expect("写入");
    let reader = store.reader(&created.id);
    assert!(reader.read_facts().unwrap().view.facts.is_empty());
    created.handle.flush(receipt.write_id).unwrap();
    assert_eq!(reader.read_facts().unwrap().view.facts.len(), 1);
    assert_eq!(storage.flushed_records(&created.id).len(), 1);
}

#[test]
fn probe_memory_session_facts_visible_to_handle_without_flush() {
    let (_storage, store) = durable_store();
    let created = new_memory(&store);
    submit(&created.handle, "内存事实");
    let facts = created.handle.facts().expect("读取事实");
    assert_eq!(facts.facts.len(), 1);
    assert_eq!(facts.scope, ViewScope::FullFacts);
}

#[test]
fn probe_shared_handle_concurrent_use() {
    let (_storage, store) = durable_store();
    let created = new_memory(&store);
    let mut threads = Vec::new();
    for t in 0..4 {
        let handle = created.handle.clone();
        threads.push(std::thread::spawn(move || {
            for i in 0..5 {
                let result = submit(&handle, &format!("线程{t}-输入{i}"));
                assert_eq!(result.disposition(), Some(&Disposition::ExecuteNow));
            }
        }));
    }
    for thread in threads {
        thread.join().expect("线程正常结束");
    }
    let facts = created.handle.facts().expect("读取事实");
    assert_eq!(facts.facts.len(), 20);
}

#[test]
fn probe_interrupt_does_not_cancel_in_flight_work() {
    let (_storage, store) = durable_store();
    let created = new_durable_with(
        &store,
        SessionConfig::durable()
            .with_acceptance(AcceptanceRule::WaitAfterCurrent)
            .with_interrupt(InterruptRule::RetainPending),
    );
    let runtime = store.load_runtime(&created.id).unwrap();
    let work = runtime.begin_work();
    let pending = submit(&created.handle, "待处理").write_id().unwrap();
    let outcome = created.handle.interrupt().expect("中断");
    assert_eq!(
        outcome.unprocessed,
        vec![UnprocessedInput {
            write_id: pending,
            disposition: UnprocessedDisposition::RetainedPending,
        }]
    );
    let close = created.handle.close();
    let err = close
        .wait(Duration::from_millis(10))
        .expect_err("在途工作仍在运行");
    assert_eq!(err, WaitError::TimedOut);
    work.finish(WorkTerminal::Completed).expect("工作完成");
    let result = close.wait(Duration::from_secs(1)).expect("关闭完成");
    assert_eq!(result.in_flight, vec![WorkTerminal::Completed]);
}

#[test]
fn probe_reader_storage_read_failure_reported() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    let reader = store.reader(&created.id);

    storage.fail_next_read();
    assert!(matches!(reader.read_facts(), Err(SessionError::Storage(_))));
    storage.fail_next_read();
    assert!(matches!(
        reader.read_projection(),
        Err(SessionError::Storage(_))
    ));
    storage.fail_next_read();
    assert!(matches!(
        reader.read_pending_inputs(),
        Err(SessionError::Storage(_))
    ));
    storage.fail_next_read();
    assert!(matches!(
        reader.current_pointer(),
        Err(SessionError::Storage(_))
    ));
    storage.fail_next_read();
    assert!(matches!(
        reader.branch_source(),
        Err(SessionError::Storage(_))
    ));
    storage.fail_next_read();
    assert!(matches!(
        reader.repair(RepairMode::InPlace),
        Err(SessionError::Storage(_))
    ));

    let read = reader.read_facts().expect("后续读取恢复");
    assert!(read.view.facts.is_empty());
}

#[test]
fn probe_history_only_restore_is_in_memory_and_does_not_persist() {
    let (storage, store) = durable_store();
    let created = new_durable(&store);
    submit_flushed(&created.handle, "历史事实");
    created
        .handle
        .update_config(ConfigUpdate {
            acceptance: Some(AcceptanceRule::RejectWhileBusy),
            interrupt: None,
        })
        .expect("修改配置");

    let report = store
        .restore(&created.id, RestoreRequest::history_only())
        .expect("只恢复历史");
    assert_eq!(report.history, ScopeOutcome::Completed);
    assert_eq!(report.config, ScopeOutcome::NotRequested);
    let handle = report.handle.expect("恢复得到句柄");

    // 历史快照可读，句柄按默认内存配置运行：后续写入不持久化，配置修改不写回存储。
    let facts = handle.facts().expect("读取恢复出的历史");
    assert_eq!(facts.facts.len(), 1);
    assert_eq!(facts.facts[0].content, "历史事实");
    handle
        .submit(Input::text("只留在内存"), SubmitOptions::default())
        .write_id()
        .expect("内存句柄接受输入");
    handle
        .update_config(ConfigUpdate {
            acceptance: Some(AcceptanceRule::WaitAfterCurrent),
            interrupt: None,
        })
        .expect("内存句柄修改配置");
    assert_eq!(storage.flushed_records(&created.id).len(), 1);
    assert_eq!(handle.facts().expect("再次读取").facts.len(), 2);

    // 持久配置未被恢复或改写：按历史与配置恢复时仍看到原先的配置。
    let again = store
        .restore(&created.id, RestoreRequest::history_and_config())
        .expect("历史与配置恢复");
    assert_eq!(again.config, ScopeOutcome::Completed);
    assert_eq!(again.history, ScopeOutcome::Completed);
}
