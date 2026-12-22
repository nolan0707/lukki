#![allow(dead_code)]
//! 用例共用的构造辅助。只负责建存储桩、建会话与执行一次提交，不替调用方决定预期结果。

use agent002_session_contract::contract::*;
use agent002_session_contract::stubs::StubStorage;
use std::sync::Arc;

pub fn durable_store() -> (Arc<StubStorage>, SessionStore) {
    let storage = Arc::new(StubStorage::new());
    let store = SessionStore::new_with_storage(storage.clone());
    (storage, store)
}

pub fn new_durable(store: &SessionStore) -> CreatedSession {
    store
        .create(SessionConfig::durable())
        .expect("创建持久化会话")
}

pub fn new_durable_with(store: &SessionStore, config: SessionConfig) -> CreatedSession {
    store.create(config).expect("创建持久化会话")
}

pub fn new_memory(store: &SessionStore) -> CreatedSession {
    store
        .create(SessionConfig::in_memory())
        .expect("创建内存会话")
}

/// 提交一次不带请求标识的输入。
pub fn submit(handle: &SessionHandle, text: &str) -> SubmitResult {
    handle.submit(Input::text(text), SubmitOptions::default())
}

/// 提交一次输入并刷写该写入，返回写入编号。
pub fn submit_flushed(handle: &SessionHandle, text: &str) -> WriteId {
    let result = submit(handle, text);
    let write_id = result.write_id().expect("输入应被接受");
    handle.flush(write_id).unwrap();
    write_id
}

pub fn request(id: &str, kind: RequestKind) -> SubmitOptions {
    SubmitOptions {
        request: Some(RequestKey::new(RequestId::new(id), kind)),
    }
}

/// 通过运行实例写入一个事实并刷写，返回其位置。
pub fn append_flushed(
    handle: &SessionHandle,
    runtime: &RuntimeInstance,
    kind: FactKind,
    content: &str,
) -> Position {
    let receipt = runtime
        .append_fact(NewFact::new(kind, content))
        .expect("事实写入应被接受");
    handle.flush(receipt.write_id).unwrap();
    receipt.position
}
