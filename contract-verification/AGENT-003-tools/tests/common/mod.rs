//! 用例共用的装配辅助：只做装配、等待和读取，不替调用方履行义务。
//! `is_cancel_or_abort`、`rejected_kind` 等是断言助手，只读 `Outcome`，不改变调用方义务。

#![allow(dead_code)]

pub use agent003_tools_contract::contract::*;
pub use agent003_tools_contract::stubs::*;
pub use serde_json::{Value, json};

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub fn read_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"path": {"type": "string"}},
        "required": ["path"],
        "additionalProperties": false
    })
}

pub fn write_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "path": {"type": "string"},
            "content": {"type": "string"}
        },
        "required": ["path"]
    })
}

/// 一组常规工具：`read`、`write_file`（互斥组 `file-write`）、`bash`。
/// 每个工具的执行入口被调用时让 `counts` 中对应计数加一。
pub fn standard_tools() -> (LocalTools, Arc<Counts>) {
    let counts = Arc::new(Counts::default());
    let source = LocalTools::new();
    let c = counts.clone();
    source
        .register(
            Tool::new("read", read_schema())
                .description("读取文件")
                .may_have_side_effects(false)
                .safe_to_retry(true)
                .execute(move |args, _ctx| {
                    c.bump("read");
                    Ok(RawResult::text(format!(
                        "content of {}",
                        args["path"].as_str().unwrap_or("")
                    )))
                }),
        )
        .unwrap();
    let c = counts.clone();
    source
        .register(
            Tool::new("write_file", write_schema())
                .description("写入文件")
                .may_have_side_effects(true)
                .safe_to_retry(false)
                .exclusive_group("file-write")
                .execute(move |_args, _ctx| {
                    c.bump("write_file");
                    Ok(RawResult::text("written"))
                }),
        )
        .unwrap();
    let c = counts.clone();
    source
        .register(
            Tool::new("bash", write_schema())
                .description("执行命令")
                .may_have_side_effects(true)
                .safe_to_retry(false)
                .execute(move |_args, _ctx| {
                    c.bump("bash");
                    Ok(RawResult::text("ran"))
                }),
        )
        .unwrap();
    (source, counts)
}

#[derive(Default)]
pub struct Counts {
    map: Mutex<std::collections::HashMap<String, usize>>,
}

impl Counts {
    pub fn bump(&self, name: &str) {
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        *map.entry(name.to_string()).or_insert(0) += 1;
    }

    pub fn get(&self, name: &str) -> usize {
        let map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        *map.get(name).unwrap_or(&0)
    }
}

/// 装配结果：工具入口、事实存储、事件记录和手工计时器。
pub struct Setup {
    pub tools: Tools,
    pub store: Arc<MemoryStore>,
    pub log: Arc<EventLog>,
    pub timer: Arc<ManualTimer>,
}

/// 用默认配置装配：AllowAll 裁决、不改写、事件记录、手工计时器、不设时限与输出上限。
pub fn assemble<F>(source: impl ToolSource + 'static, configure: F) -> Setup
where
    F: FnOnce(ToolsBuilder) -> ToolsBuilder,
{
    let store = Arc::new(MemoryStore::new());
    let log = Arc::new(EventLog::new());
    let timer = Arc::new(ManualTimer::new());
    let builder = Tools::builder()
        .source(source)
        .facts(store.clone())
        .events(log.clone())
        .timer(timer.clone());
    let tools = configure(builder).build().expect("装配应成功");
    Setup {
        tools,
        store,
        log,
        timer,
    }
}

/// 用同一份事实存储另建一组工具入口，模拟新进程恢复。
pub fn reopen(source: impl ToolSource + 'static, store: Arc<MemoryStore>) -> Tools {
    Tools::builder()
        .source(source)
        .facts(store)
        .timer(Arc::new(ManualTimer::new()))
        .build()
        .expect("装配应成功")
}

/// 轮询事实直到条件成立，超时则返回最后一次读到的值。
pub fn wait_fact<F>(tools: &Tools, id: &CallId, cond: F) -> CallFact
where
    F: Fn(&CallFact) -> bool,
{
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let fact = tools.fact(id).expect("读取事实失败").expect("调用应有记录");
        if cond(&fact) || Instant::now() > deadline {
            return fact;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

pub fn wait_phase(tools: &Tools, id: &CallId, phase: Phase) -> CallFact {
    wait_fact(tools, id, |f| f.phase() == phase)
}

pub fn is_cancel_or_abort(outcome: &Outcome) -> bool {
    matches!(
        outcome.state(),
        State::Cancelled { .. } | State::Aborted { .. }
    )
}

pub fn rejected_kind(outcome: &Outcome) -> Option<RejectionKind> {
    match outcome.state() {
        State::Rejected(r) => Some(r.kind()),
        _ => None,
    }
}

/// 一个带调用计数、执行时可被门闩挡住的工具。
pub struct BlockingTool {
    pub gate: Arc<Gate>,
    pub entered: Arc<AtomicUsize>,
    pub seen_args: Arc<Mutex<Vec<Value>>>,
}

pub fn blocking_tool(name: &str, group: Option<&str>) -> (Tool, BlockingTool) {
    let gate = Arc::new(Gate::new());
    let entered = Arc::new(AtomicUsize::new(0));
    let seen_args = Arc::new(Mutex::new(Vec::new()));
    let g = gate.clone();
    let e = entered.clone();
    let s = seen_args.clone();
    let mut tool = Tool::new(name, write_schema())
        .may_have_side_effects(true)
        .safe_to_retry(false)
        .execute(move |args, _ctx| {
            e.fetch_add(1, Ordering::SeqCst);
            s.lock().unwrap().push(args.clone());
            g.wait();
            Ok(RawResult::text("done"))
        });
    if let Some(group) = group {
        tool = tool.exclusive_group(group);
    }
    (
        tool,
        BlockingTool {
            gate,
            entered,
            seen_args,
        },
    )
}

/// 把闭包包装成 `EventSink`，用于装配处的 `events`。
pub struct FnEventSink<F>(pub F);

impl<F: Fn(&CallEvent) + Send + Sync> EventSink for FnEventSink<F> {
    fn handle(&self, event: &CallEvent) {
        (self.0)(event);
    }
}
