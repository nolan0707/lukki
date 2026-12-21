#![allow(dead_code)]
//! 用例共用辅助：只记录事件、构造配置，不替调用方履行契约义务。

use agent006_sdk_contract::contract::*;
use std::sync::{Arc, Mutex};

/// 调用方自己实现的观察者：把条目存入共享缓冲，业务逻辑在观察者外消费。
pub struct Recorder {
    store: Arc<Mutex<Vec<StreamItem>>>,
}

impl EventObserver for Recorder {
    fn on_item(&mut self, item: &StreamItem) -> Result<(), String> {
        self.store.lock().unwrap().push(item.clone());
        Ok(())
    }
}

pub fn collector() -> (Arc<Mutex<Vec<StreamItem>>>, Recorder) {
    let store = Arc::new(Mutex::new(Vec::new()));
    let observer = Recorder {
        store: store.clone(),
    };
    (store, observer)
}

pub fn items(store: &Arc<Mutex<Vec<StreamItem>>>) -> Vec<StreamItem> {
    store.lock().unwrap().clone()
}

pub fn events(store: &Arc<Mutex<Vec<StreamItem>>>) -> Vec<Event> {
    items(store)
        .into_iter()
        .filter_map(|i| match i {
            StreamItem::Event(e) => Some(e),
            _ => None,
        })
        .collect()
}

pub fn signals(store: &Arc<Mutex<Vec<StreamItem>>>) -> Vec<StreamSignal> {
    items(store)
        .into_iter()
        .filter_map(|i| match i {
            StreamItem::Signal(s) => Some(s),
            _ => None,
        })
        .collect()
}

pub fn ok_text(text: &str) -> Outcome {
    Outcome::Succeeded(CompletionKind::Input {
        text: Some(text.into()),
        inserted: Vec::new(),
    })
}

pub fn timeout_ms() -> Timeout {
    Timeout::from_millis(50)
}

pub fn approval(id: &str, conversation: &str, input: &str, action: &str) -> InteractionRequest {
    InteractionRequest {
        id: id.into(),
        conversation: conversation.into(),
        input: Some(input.into()),
        kind: RequestKind::Approval {
            action: action.into(),
        },
        remaining: None,
    }
}
