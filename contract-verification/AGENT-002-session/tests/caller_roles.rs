//! 使用方代码：按四个角色写出边界上的典型用法，原样编译与运行。
//! 这些代码只经公开类型与对外操作编写，不访问内部实现。

mod common;

use agent002_session_contract::contract::*;
use common::*;
use std::time::Duration;

/// 应用调用方：创建会话、提交输入、查看完成点、关闭并恢复。
#[test]
fn app_caller_usage() {
    let (_storage, store) = durable_store();
    let created = store.create(SessionConfig::durable()).expect("创建会话");
    let id = created.id.clone();

    let submitted = created
        .handle
        .submit(Input::text("帮我看一下这个文件"), SubmitOptions::default());
    let write_id = submitted.write_id().expect("输入被接受");
    let _position = created.handle.visible_position(write_id).expect("生效位置");

    let completion = created.handle.flush(write_id).unwrap();
    assert_eq!(completion.flushed, PointState::Complete);
    let facts = created.handle.facts().expect("读取事实");
    assert_eq!(facts.scope, ViewScope::FullFacts);

    let branch = created.handle.branch(1).expect("从切点派生分支");
    let _inherited = branch.inheritance.get(StateCategory::Config);
    assert_eq!(branch.source.session, id);

    let close = created.handle.close();
    let _result = close.wait(Duration::from_secs(1)).expect("关闭完成");
    assert_eq!(created.handle.status(), HandleStatus::Closed);

    let report = store
        .restore(&id, RestoreRequest::history_and_config())
        .expect("恢复会话");
    let restored = report.handle.expect("恢复成功");
    let _resume = restored.resume_work().expect("读取续跑阶段");
}

/// 观察与记录方：只读读取、区分问题类别、修复并查看当前指向。
#[test]
fn observer_usage() {
    let (storage, store) = durable_store();
    let created = store.create(SessionConfig::durable()).expect("创建会话");
    submit_flushed(&created.handle, "记录一条事实");

    let reader = store.reader(&created.id);
    let read = reader.read_facts().unwrap();
    assert!(!read.modified_file);
    for issue in &read.issues {
        match issue {
            ReadIssue::PartialTail { prefix_end } => {
                let _ = prefix_end;
            }
            ReadIssue::SkippableCorruption { position } => {
                let _ = position;
            }
            ReadIssue::MissingRecord { position } => {
                let _ = position;
            }
            ReadIssue::Gap { position } => {
                let _ = position;
            }
            ReadIssue::UnknownEvent { position } => {
                let _ = position;
            }
            ReadIssue::VersionIncompatible { supported, found } => {
                let _ = (supported, found);
            }
        }
    }
    let repaired = reader.repair(RepairMode::WriteCopy).unwrap();
    assert!(!repaired.modified_file);
    let pointer = reader.current_pointer().expect("当前指向");
    let pending = reader.read_pending_inputs().unwrap();
    assert_eq!(pending.scope, ViewScope::PendingInputs);
    let _ = pointer;
    let _ = storage.flushed_records(&created.id);
}

/// 并发访问方：以另一运行实例访问同一会话，提交重复请求或冲突写入。
#[test]
fn concurrent_accessor_usage() {
    let (storage, store) = durable_store();
    let created = store.create(SessionConfig::durable()).expect("创建会话");
    created.handle.submit(
        Input::text("原请求"),
        request("request-1", RequestKind::Input),
    );

    let other_process = SessionStore::new_with_storage(storage.clone());
    let handle = other_process.select(&created.id).expect("另一访问方选择");
    let conflict = handle.submit(Input::text("冲突写入"), SubmitOptions::default());
    assert_eq!(conflict.error(), Some(&WriteError::OwnershipConflict));

    let duplicate = handle.submit(
        Input::text("原请求"),
        request("request-1", RequestKind::Input),
    );
    assert!(duplicate.is_replayed());
    let _scope = handle.dedup_scope(&RequestId::new("request-1"));
}

/// 运行组件：加载运行实例、读取投影、写入事实与瞬态并报告工作终态。
#[test]
fn runtime_component_usage() {
    let (_storage, store) = durable_store();
    let created = store.create(SessionConfig::durable()).expect("创建会话");
    let runtime = store.load_runtime(&created.id).expect("加载运行实例");
    assert_eq!(runtime.session_id(), created.id);

    let _projection = runtime.projection().expect("读取模型请求投影");
    let receipt = runtime
        .append_fact(NewFact::new(FactKind::RequestPrepared, "准备请求"))
        .expect("写入事实");
    let _ = receipt.position;
    let draft = runtime.begin_response();
    let _ = draft.complete("模型回复");
    let work = runtime.begin_work();
    work.finish(WorkTerminal::Completed).expect("报告工作终态");
    runtime.release().expect("释放运行实例");
}
