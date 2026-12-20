//! 最简实现：一把全局锁、每个调用一个线程，只为跑通用例，不是 `agent-tools` 的实现。

use std::collections::{HashMap, HashSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Poll, Waker};
use std::time::Duration;

use serde_json::Value;

use crate::contract::*;

// ---------------------------------------------------------------- 内部状态

pub(crate) struct GroupSnapshot {
    pub(crate) declarations: HashMap<String, Declaration>,
}

struct Cell {
    fact: CallFact,
    outcome: Option<Outcome>,
    wakers: Vec<Waker>,
    started: bool,
    partials: Vec<Partial>,
    held_groups: Vec<String>,
    children: Vec<CallId>,
    parent: Option<CallId>,
    settled: bool,
}

struct SinkEntry {
    id: u64,
    sink: Arc<dyn EventSink>,
}

struct Inner {
    cells: HashMap<CallId, Cell>,
    group_owner: HashMap<String, CallId>,
    group_waiters: HashMap<String, VecDeque<CallId>>,
}

pub(crate) struct Shared {
    sources: Mutex<Vec<Arc<dyn ToolSource>>>,
    hidden: Mutex<HashSet<String>>,
    adjudicator: Arc<dyn Adjudicator>,
    rewriter: Option<Arc<dyn ResultRewriter>>,
    sinks: Mutex<Vec<SinkEntry>>,
    next_sink: AtomicU64,
    facts: Arc<dyn FactStore>,
    timer: Arc<dyn Timer>,
    call_timeout: Option<Duration>,
    output_limit: Option<usize>,
    inner: Mutex<Inner>,
    cv: Condvar,
    prefix: String,
    next_id: AtomicU64,
    issued: Mutex<HashSet<CallId>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    fn new_id(&self) -> CallId {
        loop {
            let n = self.next_id.fetch_add(1, Ordering::SeqCst);
            let id = CallId::new(format!("{}-{n}", self.prefix));
            if lock(&self.issued).insert(id.clone()) {
                return id;
            }
        }
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        lock(&self.inner)
    }
}

fn push_phase(fact: &mut CallFact, phase: Phase) {
    fact.phase = phase;
    fact.phase_log.push(PhaseEntry {
        phase,
        at: Timestamp::now(),
    });
}

// ---------------------------------------------------------------- 事件分发

fn emit(shared: &Shared, event: CallEvent) {
    let entries: Vec<(u64, Arc<dyn EventSink>)> = {
        let sinks = lock(&shared.sinks);
        sinks.iter().map(|e| (e.id, e.sink.clone())).collect()
    };
    let mut failed = Vec::new();
    for (id, sink) in entries {
        if catch_unwind(AssertUnwindSafe(|| sink.handle(&event))).is_err() {
            failed.push(id);
        }
    }
    if !failed.is_empty() {
        let mut sinks = lock(&shared.sinks);
        sinks.retain(|e| !failed.contains(&e.id));
    }
}

pub(crate) fn unsubscribe(shared: &Shared, id: u64) {
    let mut sinks = lock(&shared.sinks);
    sinks.retain(|e| e.id != id);
}

struct FnSink<F: Fn(&CallEvent) + Send + Sync>(F);

impl<F: Fn(&CallEvent) + Send + Sync> EventSink for FnSink<F> {
    fn handle(&self, event: &CallEvent) {
        (self.0)(event)
    }
}

// ---------------------------------------------------------------- 装配

impl Tools {
    pub fn builder() -> ToolsBuilder {
        ToolsBuilder {
            sources: Vec::new(),
            adjudicator: None,
            rewriter: None,
            sinks: Vec::new(),
            facts: None,
            timer: None,
            call_timeout: None,
            output_limit: None,
        }
    }

    pub fn offer(&self) -> ToolOffer {
        ToolOffer {
            shared: self.shared.clone(),
            snapshot: Arc::new(collect_group(&self.shared)),
        }
    }

    pub fn add_source(&self, source: impl ToolSource + 'static) {
        let mut sources = lock(&self.shared.sources);
        sources.insert(0, Arc::new(source));
    }

    pub fn set_visible(&self, tool: &str, visible: bool) {
        let mut hidden = lock(&self.shared.hidden);
        if visible {
            hidden.remove(tool);
        } else {
            hidden.insert(tool.to_string());
        }
    }

    pub fn subscribe<F>(&self, handler: F) -> Subscription
    where
        F: Fn(&CallEvent) + Send + Sync + 'static,
    {
        let id = self.shared.next_sink.fetch_add(1, Ordering::SeqCst);
        lock(&self.shared.sinks).push(SinkEntry {
            id,
            sink: Arc::new(FnSink(handler)),
        });
        Subscription {
            shared: Some(self.shared.clone()),
            id,
        }
    }

    pub fn fact(&self, id: &CallId) -> Result<Option<CallFact>, ReadError> {
        self.shared
            .facts
            .get(id)
            .map_err(|e| ReadError::new(e.to_string()))
    }

    pub fn raw_result(&self, id: &CallId) -> Result<Option<RawResult>, ReadError> {
        Ok(self.fact(id)?.and_then(|f| f.original_result().cloned()))
    }

    pub fn recover(&self) -> RecoveryReport {
        let shared = &self.shared;
        let facts = match shared.facts.list() {
            Ok(facts) => facts,
            Err(e) => {
                return RecoveryReport {
                    terminalized: Vec::new(),
                    diagnostics: vec![Diagnostic {
                        message: format!("恢复读取事实失败：{e}"),
                    }],
                };
            }
        };
        {
            let mut issued = lock(&shared.issued);
            for fact in &facts {
                issued.insert(fact.call_id.clone());
            }
        }
        let mut terminalized = Vec::new();
        for mut fact in facts {
            if fact.terminal.is_some() {
                continue;
            }
            let (terminal, state) = if fact.execution.is_some() {
                (
                    Terminal::Unknown,
                    State::Unknown {
                        reason: "恢复补写：可能已开始执行".to_string(),
                    },
                )
            } else {
                (
                    Terminal::Aborted,
                    State::Aborted {
                        reason: "恢复补写：尚未开始执行".to_string(),
                    },
                )
            };
            fact.terminal = Some(terminal);
            fact.state = Some(state.clone());
            push_phase(&mut fact, Phase::Settled(terminal));
            let _ = shared.facts.put(&fact);
            emit(
                shared,
                CallEvent {
                    call_id: fact.call_id.clone(),
                    kind: EventKind::Settled(terminal),
                    at: Timestamp::now(),
                },
            );
            terminalized.push(Terminalized {
                call_id: fact.call_id,
                terminal,
            });
        }
        RecoveryReport {
            terminalized,
            diagnostics: Vec::new(),
        }
    }
}

impl ToolsBuilder {
    pub fn source(mut self, source: impl ToolSource + 'static) -> Self {
        self.sources.push(Arc::new(source));
        self
    }

    pub fn adjudicator(mut self, adjudicator: impl Adjudicator + 'static) -> Self {
        self.adjudicator = Some(Arc::new(adjudicator));
        self
    }

    pub fn result_rewriter(mut self, rewriter: impl ResultRewriter + 'static) -> Self {
        self.rewriter = Some(Arc::new(rewriter));
        self
    }

    pub fn events(mut self, sink: impl EventSink + 'static) -> Self {
        self.sinks.push(Arc::new(sink));
        self
    }

    pub fn facts(mut self, facts: impl FactStore + 'static) -> Self {
        self.facts = Some(Arc::new(facts));
        self
    }

    pub fn timer(mut self, timer: impl Timer + 'static) -> Self {
        self.timer = Some(Arc::new(timer));
        self
    }

    pub fn call_timeout(mut self, timeout: Duration) -> Self {
        self.call_timeout = Some(timeout);
        self
    }

    pub fn output_limit(mut self, limit: usize) -> Self {
        self.output_limit = Some(limit);
        self
    }

    pub fn build(self) -> Result<Tools, BuildError> {
        if self.sources.is_empty() {
            return Err(BuildError::NoSource);
        }
        let facts = self.facts.ok_or(BuildError::NoFacts)?;
        if self.call_timeout == Some(Duration::ZERO) {
            return Err(BuildError::ZeroCallTimeout);
        }
        if self.output_limit == Some(0) {
            return Err(BuildError::ZeroOutputLimit);
        }
        let mut sinks = Vec::new();
        let mut next = 0u64;
        for sink in self.sinks {
            sinks.push(SinkEntry { id: next, sink });
            next += 1;
        }
        let seed = {
            use std::hash::{BuildHasher, Hasher};
            let rs = std::collections::hash_map::RandomState::new();
            let mut h = rs.build_hasher();
            h.write_u64(0x9e37_79b9_7f4a_7c15);
            h.finish()
        };
        let shared = Arc::new(Shared {
            sources: Mutex::new(self.sources),
            hidden: Mutex::new(HashSet::new()),
            adjudicator: self.adjudicator.unwrap_or_else(|| Arc::new(AllowAll)),
            rewriter: Some(self.rewriter.unwrap_or_else(|| Arc::new(KeepOriginal))),
            sinks: Mutex::new(sinks),
            next_sink: AtomicU64::new(next),
            facts,
            timer: self.timer.unwrap_or_else(|| Arc::new(SystemTimer)),
            call_timeout: self.call_timeout,
            output_limit: self.output_limit,
            inner: Mutex::new(Inner {
                cells: HashMap::new(),
                group_owner: HashMap::new(),
                group_waiters: HashMap::new(),
            }),
            cv: Condvar::new(),
            prefix: format!("{seed:016x}"),
            next_id: AtomicU64::new(0),
            issued: Mutex::new(HashSet::new()),
        });
        Ok(Tools { shared })
    }
}

// ---------------------------------------------------------------- 工具来源

pub(crate) struct RegisteredTool {
    declaration: Declaration,
    execute: Arc<ToolFn>,
}

struct LocalExecutor {
    execute: Arc<ToolFn>,
}

impl ToolExecutor for LocalExecutor {
    fn execute(&self, args: &Value, ctx: &ExecutionContext) -> Result<RawResult, ToolFailure> {
        (self.execute)(args, ctx)
    }
}

impl LocalTools {
    pub fn register(&self, tool: Tool) -> Result<(), RegistrationError> {
        check_schema(&tool.name, &tool.input_schema, "")?;
        let execute = tool
            .execute
            .clone()
            .ok_or_else(|| RegistrationError::MissingExecutor {
                tool: tool.name.clone(),
            })?;
        let declaration = Declaration {
            name: tool.name.clone(),
            description: tool.description.clone(),
            input_schema: tool.input_schema.clone(),
            may_have_side_effects: tool.may_have_side_effects,
            safe_to_retry: tool.safe_to_retry,
            exclusive_group: tool.exclusive_group.clone(),
        };
        lock(&self.inner).insert(
            tool.name.clone(),
            RegisteredTool {
                declaration,
                execute,
            },
        );
        Ok(())
    }
}

impl ToolSource for LocalTools {
    fn declarations(&self) -> Vec<Declaration> {
        lock(&self.inner)
            .values()
            .map(|t| t.declaration.clone())
            .collect()
    }

    fn lookup(&self, name: &str) -> ToolLookup {
        match lock(&self.inner).get(name) {
            Some(tool) => ToolLookup::Found {
                declaration: tool.declaration.clone(),
                executor: Arc::new(LocalExecutor {
                    execute: tool.execute.clone(),
                }),
            },
            None => ToolLookup::NotFound,
        }
    }
}

// ---------------------------------------------------------------- schema 子集

const SUPPORTED: &[&str] = &[
    "type",
    "properties",
    "required",
    "items",
    "additionalProperties",
    "enum",
    "description",
];

fn check_schema(tool: &str, schema: &Value, path: &str) -> Result<(), RegistrationError> {
    let Some(obj) = schema.as_object() else {
        return Err(RegistrationError::UnsupportedSchema {
            tool: tool.to_string(),
            keyword: "schema".to_string(),
            path: path.to_string(),
        });
    };
    for (key, value) in obj {
        if !SUPPORTED.contains(&key.as_str()) {
            return Err(RegistrationError::UnsupportedSchema {
                tool: tool.to_string(),
                keyword: key.clone(),
                path: path.to_string(),
            });
        }
        match key.as_str() {
            "properties" => {
                let Some(props) = value.as_object() else {
                    return Err(RegistrationError::UnsupportedSchema {
                        tool: tool.to_string(),
                        keyword: "properties".to_string(),
                        path: path.to_string(),
                    });
                };
                for (prop, sub) in props {
                    check_schema(tool, sub, &join_path(&join_path(path, "properties"), prop))?;
                }
            }
            "items" => check_schema(tool, value, &format!("{path}items[]"))?,
            _ => {}
        }
    }
    Ok(())
}

fn join_path(base: &str, key: &str) -> String {
    if base.is_empty() {
        key.to_string()
    } else {
        format!("{base}.{key}")
    }
}

fn type_ok(expected: &str, value: &Value) -> bool {
    match expected {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        "number" => value.is_number(),
        "integer" => match value {
            Value::Number(n) => {
                n.is_i64() || n.is_u64() || n.as_f64().map(|f| f.fract() == 0.0).unwrap_or(false)
            }
            _ => false,
        },
        _ => true,
    }
}

fn validate_value(schema: &Value, value: &Value, path: &str, errors: &mut Vec<ArgumentError>) {
    if let Some(Value::Array(allowed)) = schema.get("enum")
        && !allowed.iter().any(|v| v == value)
    {
        errors.push(ArgumentError {
            path: path.to_string(),
            message: "值不在允许的枚举中".to_string(),
        });
        return;
    }
    if let Some(expected) = schema.get("type") {
        let ok = match expected {
            Value::String(s) => type_ok(s, value),
            Value::Array(ts) => ts
                .iter()
                .filter_map(|v| v.as_str())
                .any(|s| type_ok(s, value)),
            _ => true,
        };
        if !ok {
            errors.push(ArgumentError {
                path: path.to_string(),
                message: format!("期望类型 {expected}"),
            });
            return;
        }
    }
    let props = schema.get("properties").and_then(|p| p.as_object());
    if let Some(obj) = value.as_object() {
        if let Some(required) = schema.get("required").and_then(|r| r.as_array()) {
            for key in required.iter().filter_map(|k| k.as_str()) {
                if !obj.contains_key(key) {
                    errors.push(ArgumentError {
                        path: join_path(path, key),
                        message: "缺少必填属性".to_string(),
                    });
                }
            }
        }
        let additional = schema.get("additionalProperties").and_then(|a| a.as_bool());
        for (key, sub_value) in obj {
            let child = join_path(path, key);
            if let Some(sub_schema) = props.and_then(|p| p.get(key)) {
                validate_value(sub_schema, sub_value, &child, errors);
            } else if additional == Some(false) {
                errors.push(ArgumentError {
                    path: child,
                    message: "不允许的属性".to_string(),
                });
            }
        }
    }
    if let (Some(items), Some(array)) = (schema.get("items"), value.as_array()) {
        for (index, item) in array.iter().enumerate() {
            let child = if path.is_empty() {
                format!("[{index}]")
            } else {
                format!("{path}[{index}]")
            };
            validate_value(items, item, &child, errors);
        }
    }
}

// ---------------------------------------------------------------- 工具组

enum Current {
    Found(Declaration, Arc<dyn ToolExecutor>),
    Unavailable(String),
    NotFound,
}

fn resolve_current(shared: &Shared, name: &str) -> Current {
    let hidden = lock(&shared.hidden);
    if hidden.contains(name) {
        return Current::NotFound;
    }
    drop(hidden);
    let sources = lock(&shared.sources).clone();
    for source in sources {
        match source.lookup(name) {
            ToolLookup::Found {
                declaration,
                executor,
            } => return Current::Found(declaration, executor),
            ToolLookup::Unavailable { reason } => return Current::Unavailable(reason),
            ToolLookup::NotFound => {}
        }
    }
    Current::NotFound
}

fn collect_group(shared: &Shared) -> GroupSnapshot {
    let hidden = lock(&shared.hidden).clone();
    let sources = lock(&shared.sources).clone();
    let mut declarations = HashMap::new();
    for source in sources {
        for decl in source.declarations() {
            if hidden.contains(&decl.name) {
                continue;
            }
            declarations.entry(decl.name.clone()).or_insert(decl);
        }
    }
    GroupSnapshot { declarations }
}

impl ToolOffer {
    pub fn declarations(&self) -> Vec<Declaration> {
        let mut all: Vec<Declaration> = self.snapshot.declarations.values().cloned().collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }

    pub fn declaration(&self, name: &str) -> Option<Declaration> {
        self.snapshot.declarations.get(name).cloned()
    }

    pub fn call(&self, name: impl Into<String>, args: Value) -> CallHandle {
        submit(&self.shared, &self.snapshot, None, name.into(), args)
    }

    pub fn call_many(&self, calls: impl IntoIterator<Item = (String, Value)>) -> CallBatch {
        let handles = calls
            .into_iter()
            .map(|(name, args)| submit(&self.shared, &self.snapshot, None, name, args))
            .collect();
        CallBatch { handles }
    }
}

pub(crate) fn start_nested_call(
    shared: &Arc<Shared>,
    parent: &CallId,
    snapshot: &Arc<GroupSnapshot>,
    name: String,
    args: Value,
) -> CallHandle {
    submit(shared, snapshot, Some(parent.clone()), name, args)
}

// ---------------------------------------------------------------- 受理

fn record_initial(
    _shared: &Shared,
    id: &CallId,
    name: &str,
    args: &Value,
    declaration: Option<Declaration>,
) -> CallFact {
    CallFact {
        call_id: id.clone(),
        tool_name: name.to_string(),
        declaration,
        original_args: args.clone(),
        final_args: None,
        phase: Phase::Accepted,
        phase_log: vec![PhaseEntry {
            phase: Phase::Accepted,
            at: Timestamp::now(),
        }],
        terminal: None,
        state: None,
        original_result: None,
        rewrite: None,
        admission: None,
        approval: None,
        diagnostics: Vec::new(),
        execution: None,
    }
}

fn model_visible_for(state: &State) -> ModelVisible {
    match state {
        State::Succeeded { content } => ModelVisible {
            text: content.text.clone(),
            structured: content.structured.clone(),
            partials: content.partials.clone(),
            is_error: false,
            truncated: content.truncated,
        },
        State::Failed { reason } => ModelVisible {
            text: reason.clone(),
            structured: None,
            partials: Vec::new(),
            is_error: true,
            truncated: false,
        },
        State::Rejected(r) => {
            let mut text = format!("未执行：{}", r.reason);
            for e in &r.errors {
                text.push_str(&format!("；{}：{}", e.path, e.message));
            }
            ModelVisible {
                text,
                structured: None,
                partials: Vec::new(),
                is_error: true,
                truncated: false,
            }
        }
        State::Cancelled { reason } => ModelVisible {
            text: format!("调用已取消：{reason}"),
            structured: None,
            partials: Vec::new(),
            is_error: true,
            truncated: false,
        },
        State::Aborted { reason } => ModelVisible {
            text: format!("调用未执行，已中止：{reason}"),
            structured: None,
            partials: Vec::new(),
            is_error: true,
            truncated: false,
        },
        State::Unknown { reason } => ModelVisible {
            text: format!("结果未知：{reason}"),
            structured: None,
            partials: Vec::new(),
            is_error: true,
            truncated: false,
        },
    }
}

fn terminal_for(state: &State) -> Terminal {
    match state {
        State::Succeeded { .. } => Terminal::Succeeded,
        State::Failed { .. } => Terminal::Failed,
        State::Rejected(_) => Terminal::Rejected,
        State::Cancelled { .. } => Terminal::Cancelled,
        State::Aborted { .. } => Terminal::Aborted,
        State::Unknown { .. } => Terminal::Unknown,
    }
}

struct Settlement {
    terminal: Terminal,
    state: State,
    partials: Vec<Partial>,
    original_result: Option<RawResult>,
    rewrite: Option<RewriteRecord>,
    execute_end: Option<Timestamp>,
    diagnostic: Option<String>,
}

fn settle(shared: &Shared, id: &CallId, s: Settlement) {
    let model_visible = model_visible_for(&s.state);
    let outcome = Outcome {
        call_id: id.clone(),
        state: s.state.clone(),
        model_visible,
        partials: s.partials.clone(),
    };
    let fact_to_store;
    let wakers;
    let children;
    {
        let mut inner = shared.inner();
        let Some(cell) = inner.cells.get_mut(id) else {
            return;
        };
        if cell.settled {
            return;
        }
        cell.settled = true;
        cell.outcome = Some(outcome);
        if let Some(d) = s.diagnostic {
            cell.fact.diagnostics.push(Diagnostic { message: d });
        }
        if let Some(mut raw) = s.original_result {
            if !cell.partials.is_empty() && raw.partials.is_empty() {
                raw.partials = cell.partials.clone();
            }
            cell.fact.original_result = Some(raw);
        }
        if let Some(rw) = s.rewrite {
            cell.fact.rewrite = Some(rw);
        }
        if let Some(end) = s.execute_end
            && let Some(window) = cell.fact.execution.as_mut()
        {
            window.ended_at = end;
        }
        cell.fact.terminal = Some(s.terminal);
        cell.fact.state = Some(s.state);
        push_phase(&mut cell.fact, Phase::Settled(s.terminal));
        let held = std::mem::take(&mut cell.held_groups);
        wakers = std::mem::take(&mut cell.wakers);
        children = std::mem::take(&mut cell.children);
        fact_to_store = Some(cell.fact.clone());
        for group in held {
            leave_group(&mut inner, id, &group);
        }
        for waiters in inner.group_waiters.values_mut() {
            waiters.retain(|x| x != id);
        }
    }
    shared.cv.notify_all();
    if let Some(fact) = fact_to_store {
        let _ = shared.facts.put(&fact);
    }
    emit(
        shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::Settled(s.terminal),
            at: Timestamp::now(),
        },
    );
    for waker in wakers {
        waker.wake();
    }
    for child in children {
        cancel_call(shared, &child);
    }
}

fn leave_group(inner: &mut Inner, id: &CallId, group: &str) {
    if let Some(waiters) = inner.group_waiters.get_mut(group) {
        waiters.retain(|x| x != id);
        if waiters.is_empty() {
            inner.group_waiters.remove(group);
        }
    }
    if inner.group_owner.get(group) == Some(id) {
        inner.group_owner.remove(group);
    }
}

fn settle_rejected(
    shared: &Shared,
    id: &CallId,
    kind: RejectionKind,
    reason: impl Into<String>,
    errors: Vec<ArgumentError>,
) {
    let rejection = Rejection {
        kind,
        reason: reason.into(),
        errors,
    };
    let state = State::Rejected(rejection);
    settle(
        shared,
        id,
        Settlement {
            terminal: Terminal::Rejected,
            state,
            partials: Vec::new(),
            original_result: None,
            rewrite: None,
            execute_end: None,
            diagnostic: None,
        },
    );
}

fn settle_failed(shared: &Shared, id: &CallId, reason: impl Into<String>) {
    let reason = reason.into();
    let state = State::Failed {
        reason: reason.clone(),
    };
    settle(
        shared,
        id,
        Settlement {
            terminal: Terminal::Failed,
            state,
            partials: Vec::new(),
            original_result: None,
            rewrite: None,
            execute_end: None,
            diagnostic: Some(reason),
        },
    );
}

fn submit(
    shared: &Arc<Shared>,
    snapshot: &Arc<GroupSnapshot>,
    parent: Option<CallId>,
    name: String,
    args: Value,
) -> CallHandle {
    let id = shared.new_id();
    let declaration = snapshot.declarations.get(&name).cloned();

    let reject = |kind: RejectionKind, reason: String, errors: Vec<ArgumentError>| -> CallHandle {
        let fact = record_initial(shared, &id, &name, &args, declaration.clone());
        {
            let mut inner = shared.inner();
            let mut cell_fact = fact.clone();
            let rejection = Rejection {
                kind,
                reason: reason.clone(),
                errors,
            };
            let state = State::Rejected(rejection);
            let outcome = Outcome {
                call_id: id.clone(),
                state: state.clone(),
                model_visible: model_visible_for(&state),
                partials: Vec::new(),
            };
            cell_fact.terminal = Some(Terminal::Rejected);
            cell_fact.state = Some(state);
            push_phase(&mut cell_fact, Phase::Settled(Terminal::Rejected));
            let _ = shared.facts.put(&cell_fact);
            emit(
                shared,
                CallEvent {
                    call_id: id.clone(),
                    kind: EventKind::Settled(Terminal::Rejected),
                    at: Timestamp::now(),
                },
            );
            inner.cells.insert(
                id.clone(),
                Cell {
                    fact: cell_fact,
                    outcome: Some(outcome),
                    wakers: Vec::new(),
                    started: false,
                    partials: Vec::new(),
                    held_groups: Vec::new(),
                    children: Vec::new(),
                    parent: parent.clone(),
                    settled: true,
                },
            );
        }
        CallHandle {
            shared: shared.clone(),
            id: id.clone(),
        }
    };

    if let Some(parent_id) = &parent {
        let inner = shared.inner();
        let parent_settled = inner
            .cells
            .get(parent_id)
            .map(|c| c.settled)
            .unwrap_or(true);
        drop(inner);
        if parent_settled {
            let state = State::Aborted {
                reason: "父调用已结算".to_string(),
            };
            let mut fact = record_initial(shared, &id, &name, &args, declaration.clone());
            fact.terminal = Some(Terminal::Aborted);
            fact.state = Some(state.clone());
            push_phase(&mut fact, Phase::Settled(Terminal::Aborted));
            let _ = shared.facts.put(&fact);
            let outcome = Outcome {
                call_id: id.clone(),
                state,
                model_visible: model_visible_for(&fact.state.clone().unwrap()),
                partials: Vec::new(),
            };
            let mut inner = shared.inner();
            inner.cells.insert(
                id.clone(),
                Cell {
                    fact,
                    outcome: Some(outcome),
                    wakers: Vec::new(),
                    started: false,
                    partials: Vec::new(),
                    held_groups: Vec::new(),
                    children: Vec::new(),
                    parent,
                    settled: true,
                },
            );
            return CallHandle {
                shared: shared.clone(),
                id,
            };
        }
    }

    let Some(decl) = declaration.clone() else {
        return reject(
            RejectionKind::NotInGroup,
            format!("工具 {name} 不在工具组中"),
            Vec::new(),
        );
    };

    match resolve_current(shared, &name) {
        Current::NotFound => {
            return reject(
                RejectionKind::NotInGroup,
                format!("工具 {name} 不在当前工具组中"),
                Vec::new(),
            );
        }
        Current::Unavailable(reason) => {
            return reject(RejectionKind::Unavailable, reason, Vec::new());
        }
        Current::Found(current, _) => {
            if current != decl {
                return reject(
                    RejectionKind::DeclarationChanged,
                    format!("工具 {name} 的声明已变化"),
                    Vec::new(),
                );
            }
        }
    }

    let mut errors = Vec::new();
    validate_value(&decl.input_schema, &args, "", &mut errors);
    if !errors.is_empty() {
        return reject(
            RejectionKind::InvalidArguments,
            "参数不符合工具声明".to_string(),
            errors,
        );
    }

    let fact = record_initial(shared, &id, &name, &args, Some(decl.clone()));
    {
        let mut inner = shared.inner();
        let parent_settled = parent
            .as_ref()
            .map(|pid| inner.cells.get(pid).map(|c| c.settled).unwrap_or(true))
            .unwrap_or(false);
        if parent_settled {
            let state = State::Aborted {
                reason: "父调用已结算".to_string(),
            };
            let mut f = fact.clone();
            f.terminal = Some(Terminal::Aborted);
            f.state = Some(state.clone());
            push_phase(&mut f, Phase::Settled(Terminal::Aborted));
            let _ = shared.facts.put(&f);
            let outcome = Outcome {
                call_id: id.clone(),
                state: state.clone(),
                model_visible: model_visible_for(&state),
                partials: Vec::new(),
            };
            inner.cells.insert(
                id.clone(),
                Cell {
                    fact: f,
                    outcome: Some(outcome),
                    wakers: Vec::new(),
                    started: false,
                    partials: Vec::new(),
                    held_groups: Vec::new(),
                    children: Vec::new(),
                    parent,
                    settled: true,
                },
            );
            return CallHandle {
                shared: shared.clone(),
                id,
            };
        }
        inner.cells.insert(
            id.clone(),
            Cell {
                fact: fact.clone(),
                outcome: None,
                wakers: Vec::new(),
                started: false,
                partials: Vec::new(),
                held_groups: Vec::new(),
                children: Vec::new(),
                parent: parent.clone(),
                settled: false,
            },
        );
        if let Some(pid) = &parent
            && let Some(p) = inner.cells.get_mut(pid)
        {
            p.children.push(id.clone());
        }
    }
    let _ = shared.facts.put(&fact);
    emit(
        shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::Created,
            at: Timestamp::now(),
        },
    );
    set_phase(shared, &id, Phase::AwaitingAdmission);
    if let Some(delay) = shared.call_timeout {
        let timer_shared = shared.clone();
        let timer_id = id.clone();
        shared.timer.after(
            delay,
            Box::new(move || {
                timeout_call(&timer_shared, &timer_id);
            }),
        );
    }
    if let Some(group) = decl.exclusive_group.clone() {
        let mut inner = shared.inner();
        inner
            .group_waiters
            .entry(group)
            .or_default()
            .push_back(id.clone());
    }
    let worker_shared = shared.clone();
    let worker_id = id.clone();
    let worker_snapshot = snapshot.clone();
    std::thread::spawn(move || {
        run_worker(worker_shared, worker_id, worker_snapshot, decl, args);
    });
    CallHandle {
        shared: shared.clone(),
        id,
    }
}

fn set_phase(shared: &Shared, id: &CallId, phase: Phase) -> bool {
    let fact;
    {
        let mut inner = shared.inner();
        let Some(cell) = inner.cells.get_mut(id) else {
            return false;
        };
        if cell.settled {
            return false;
        }
        if cell.fact.phase == phase {
            return true;
        }
        push_phase(&mut cell.fact, phase);
        fact = cell.fact.clone();
    }
    let _ = shared.facts.put(&fact);
    emit(
        shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::PhaseChanged(phase),
            at: Timestamp::now(),
        },
    );
    true
}

pub(crate) fn is_cancelled(shared: &Shared, id: &CallId) -> bool {
    shared
        .inner()
        .cells
        .get(id)
        .map(|c| c.settled)
        .unwrap_or(true)
}

pub(crate) fn report_progress(shared: &Shared, id: &CallId, message: String) {
    emit(
        shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::Progress(message),
            at: Timestamp::now(),
        },
    );
}

pub(crate) fn report_partial(shared: &Shared, id: &CallId, partial: Partial) {
    {
        let mut inner = shared.inner();
        if let Some(cell) = inner.cells.get_mut(id) {
            cell.partials.push(partial.clone());
        }
    }
    emit(
        shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::Partial(partial),
            at: Timestamp::now(),
        },
    );
}

pub(crate) fn report_diagnostic(shared: &Shared, id: &CallId, message: String) {
    add_diagnostic(shared, id, message);
}

fn add_diagnostic(shared: &Shared, id: &CallId, message: String) {
    let diagnostic = Diagnostic { message };
    let mut fact = None;
    {
        let mut inner = shared.inner();
        if let Some(cell) = inner.cells.get_mut(id) {
            cell.fact.diagnostics.push(diagnostic.clone());
            fact = Some(cell.fact.clone());
        }
    }
    if let Some(fact) = fact {
        let _ = shared.facts.put(&fact);
    }
    emit(
        shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::Diagnostic(diagnostic),
            at: Timestamp::now(),
        },
    );
}

// ---------------------------------------------------------------- 取消、超时与等待

pub(crate) fn cancel_call(shared: &Shared, id: &CallId) {
    let snapshot = {
        let inner = shared.inner();
        match inner.cells.get(id) {
            Some(cell) if !cell.settled => Some((cell.started, cell.partials.clone())),
            _ => None,
        }
    };
    let Some((started, partials)) = snapshot else {
        return;
    };
    let state = if started {
        State::Cancelled {
            reason: "调用发起方请求取消".to_string(),
        }
    } else {
        State::Aborted {
            reason: "调用发起方请求取消".to_string(),
        }
    };
    settle(
        shared,
        id,
        Settlement {
            terminal: terminal_for(&state),
            state,
            partials,
            original_result: None,
            rewrite: None,
            execute_end: None,
            diagnostic: None,
        },
    );
}

fn timeout_call(shared: &Shared, id: &CallId) {
    let settlement = {
        let inner = shared.inner();
        let Some(cell) = inner.cells.get(id) else {
            return;
        };
        if cell.settled {
            return;
        }
        let partials = cell.partials.clone();
        drop(inner);
        Some(Settlement {
            terminal: Terminal::Failed,
            state: State::Failed {
                reason: "调用超时".to_string(),
            },
            partials,
            original_result: None,
            rewrite: None,
            execute_end: None,
            diagnostic: None,
        })
    };
    if let Some(s) = settlement {
        settle(shared, id, s);
    }
}

pub(crate) fn poll_outcome(shared: &Arc<Shared>, id: &CallId, waker: &Waker) -> Poll<Outcome> {
    let mut inner = shared.inner();
    if let Some(cell) = inner.cells.get_mut(id) {
        if let Some(outcome) = &cell.outcome {
            return Poll::Ready(outcome.clone());
        }
        cell.wakers.push(waker.clone());
    }
    Poll::Pending
}

pub(crate) fn wait_outcome(shared: &Shared, id: &CallId) -> Outcome {
    let mut inner = shared.inner();
    loop {
        if let Some(cell) = inner.cells.get(id) {
            if let Some(outcome) = &cell.outcome {
                return outcome.clone();
            }
        } else {
            return Outcome {
                call_id: id.clone(),
                state: State::Failed {
                    reason: "调用不存在".to_string(),
                },
                model_visible: model_visible_for(&State::Failed {
                    reason: "调用不存在".to_string(),
                }),
                partials: Vec::new(),
            };
        }
        inner = shared.cv.wait(inner).unwrap_or_else(|e| e.into_inner());
    }
}

pub(crate) fn poll_batch(batch: &mut BatchFuture, waker: &Waker) -> Poll<Vec<Outcome>> {
    let mut outcomes = Vec::with_capacity(batch.handles.len());
    for handle in &batch.handles {
        let mut inner = handle.shared.inner();
        if let Some(cell) = inner.cells.get_mut(&handle.id) {
            match &cell.outcome {
                Some(outcome) => outcomes.push(outcome.clone()),
                None => {
                    cell.wakers.push(waker.clone());
                    return Poll::Pending;
                }
            }
        }
    }
    Poll::Ready(outcomes)
}

// ---------------------------------------------------------------- 推进

fn set_decision(
    shared: &Shared,
    id: &CallId,
    record: Option<AdmissionRecord>,
    approval: Option<ApprovalRecord>,
) {
    let mut fact = None;
    {
        let mut inner = shared.inner();
        if let Some(cell) = inner.cells.get_mut(id) {
            if let Some(r) = &record {
                cell.fact.admission = Some(r.clone());
            }
            if let Some(r) = &approval {
                cell.fact.approval = Some(r.clone());
            }
            fact = Some(cell.fact.clone());
        }
    }
    if let Some(fact) = fact {
        let _ = shared.facts.put(&fact);
    }
}

fn set_final_args(shared: &Shared, id: &CallId, args: Value) {
    let mut fact = None;
    {
        let mut inner = shared.inner();
        if let Some(cell) = inner.cells.get_mut(id) {
            cell.fact.final_args = Some(args);
            fact = Some(cell.fact.clone());
        }
    }
    if let Some(fact) = fact {
        let _ = shared.facts.put(&fact);
    }
}

fn current_policy_version(shared: &Shared) -> Option<PolicyVersion> {
    catch_unwind(AssertUnwindSafe(|| shared.adjudicator.policy_version())).ok()
}

fn run_worker(
    shared: Arc<Shared>,
    id: CallId,
    snapshot: Arc<GroupSnapshot>,
    decl: Declaration,
    initial_args: Value,
) {
    let name = decl.name.clone();
    let mut argument = initial_args;
    let mut revision_used = false;
    let mut last_version;

    'admission: loop {
        if !set_phase(&shared, &id, Phase::AwaitingAdmission) {
            return;
        }
        let view = CallView::new(id.clone(), name.clone(), argument.clone());
        let Some(version) = current_policy_version(&shared) else {
            settle_failed(&shared, &id, "裁决方失败");
            return;
        };
        let decision = match catch_unwind(AssertUnwindSafe(|| shared.adjudicator.decide(&view))) {
            Ok(d) => d,
            Err(_) => {
                settle_failed(&shared, &id, "裁决方失败");
                return;
            }
        };
        set_decision(
            &shared,
            &id,
            Some(AdmissionRecord {
                decision: decision.verdict().clone(),
                policy_version: version,
            }),
            None,
        );
        let revised: Option<Value>;
        match decision.verdict().clone() {
            Verdict::Reject { reason } => {
                settle_rejected(&shared, &id, RejectionKind::NotAdmitted, reason, Vec::new());
                return;
            }
            Verdict::Allow => {
                last_version = version;
                revised = decision.revised_args().cloned();
            }
            Verdict::RequireApproval => {
                if !set_phase(&shared, &id, Phase::AwaitingApproval) {
                    return;
                }
                let request = ApprovalRequest {
                    call: CallView::new(id.clone(), name.clone(), argument.clone()),
                };
                let approval =
                    match catch_unwind(AssertUnwindSafe(|| shared.adjudicator.approve(&request))) {
                        Ok(a) => a,
                        Err(_) => {
                            settle_failed(&shared, &id, "裁决方失败");
                            return;
                        }
                    };
                let Some(approval_version) = current_policy_version(&shared) else {
                    settle_failed(&shared, &id, "裁决方失败");
                    return;
                };
                set_decision(
                    &shared,
                    &id,
                    None,
                    Some(ApprovalRecord {
                        decision: approval.verdict().clone(),
                        policy_version: approval_version,
                    }),
                );
                match approval.verdict().clone() {
                    ApprovalVerdict::Deny { reason } => {
                        settle_rejected(
                            &shared,
                            &id,
                            RejectionKind::NotAdmitted,
                            reason,
                            Vec::new(),
                        );
                        return;
                    }
                    ApprovalVerdict::Approve => {
                        last_version = approval_version;
                        revised = approval.revised_args().cloned();
                    }
                }
            }
        }
        if let Some(new_args) = revised
            && new_args != argument
        {
            if revision_used {
                settle_rejected(
                    &shared,
                    &id,
                    RejectionKind::RevisionLimit,
                    "裁决方反复改写参数",
                    Vec::new(),
                );
                return;
            }
            let mut errors = Vec::new();
            validate_value(&decl.input_schema, &new_args, "", &mut errors);
            if !errors.is_empty() {
                settle_rejected(
                    &shared,
                    &id,
                    RejectionKind::InvalidArguments,
                    "改写后的参数不符合工具声明",
                    errors,
                );
                return;
            }
            argument = new_args;
            set_final_args(&shared, &id, argument.clone());
            revision_used = true;
            continue 'admission;
        }
        if !set_phase(&shared, &id, Phase::Approved) {
            return;
        }

        // 互斥组
        if let Some(group) = decl.exclusive_group.clone() {
            if !set_phase(&shared, &id, Phase::AwaitingExclusive) {
                return;
            }
            {
                let mut inner = shared.inner();
                let conflict = {
                    let mut current = Some(id.clone());
                    let mut found = false;
                    while let Some(cid) = current {
                        if let Some(cell) = inner.cells.get(&cid) {
                            if cell.held_groups.iter().any(|g| g == &group) {
                                found = true;
                                break;
                            }
                            current = cell.parent.clone();
                        } else {
                            break;
                        }
                    }
                    found
                };
                if conflict {
                    drop(inner);
                    settle_rejected(
                        &shared,
                        &id,
                        RejectionKind::NotAdmitted,
                        "互斥冲突",
                        Vec::new(),
                    );
                    return;
                }
                loop {
                    if let Some(cell) = inner.cells.get(&id) {
                        if cell.settled {
                            leave_group(&mut inner, &id, &group);
                            return;
                        }
                    } else {
                        leave_group(&mut inner, &id, &group);
                        return;
                    }
                    let is_front = inner
                        .group_waiters
                        .get(&group)
                        .and_then(|w| w.front())
                        .map(|x| x == &id)
                        .unwrap_or(false);
                    match inner.group_owner.get(&group) {
                        None if is_front => {
                            if let Some(w) = inner.group_waiters.get_mut(&group) {
                                w.pop_front();
                                if w.is_empty() {
                                    inner.group_waiters.remove(&group);
                                }
                            }
                            inner.group_owner.insert(group.clone(), id.clone());
                            if let Some(cell) = inner.cells.get_mut(&id) {
                                cell.held_groups.push(group.clone());
                            }
                            break;
                        }
                        _ => {
                            inner = shared.cv.wait(inner).unwrap_or_else(|e| e.into_inner());
                        }
                    }
                }
            }
            // 占有互斥组后复核策略版本
            let Some(version_now) = current_policy_version(&shared) else {
                settle_failed(&shared, &id, "裁决方失败");
                return;
            };
            if version_now != last_version {
                {
                    let mut inner = shared.inner();
                    if let Some(cell) = inner.cells.get_mut(&id) {
                        cell.held_groups.retain(|g| g != &group);
                    }
                    if inner.group_owner.get(&group) == Some(&id) {
                        inner.group_owner.remove(&group);
                    }
                    inner
                        .group_waiters
                        .entry(group.clone())
                        .or_default()
                        .push_front(id.clone());
                }
                shared.cv.notify_all();
                continue 'admission;
            }
        }
        break;
    }

    // 执行前复核声明与来源
    let executor = match resolve_current(&shared, &name) {
        Current::NotFound => {
            settle_rejected(
                &shared,
                &id,
                RejectionKind::DeclarationChanged,
                "声明已变化",
                Vec::new(),
            );
            return;
        }
        Current::Unavailable(reason) => {
            settle_rejected(&shared, &id, RejectionKind::Unavailable, reason, Vec::new());
            return;
        }
        Current::Found(current_decl, executor) => {
            if current_decl != decl {
                settle_rejected(
                    &shared,
                    &id,
                    RejectionKind::DeclarationChanged,
                    "声明已变化",
                    Vec::new(),
                );
                return;
            }
            executor
        }
    };

    // 标记执行开始，未结算才调用执行入口
    {
        let mut inner = shared.inner();
        let Some(cell) = inner.cells.get_mut(&id) else {
            return;
        };
        if cell.settled {
            return;
        }
        cell.started = true;
        let now = Timestamp::now();
        cell.fact.execution = Some(ExecutionWindow {
            started_at: now,
            ended_at: now,
        });
        push_phase(&mut cell.fact, Phase::Executing);
    }
    emit(
        &shared,
        CallEvent {
            call_id: id.clone(),
            kind: EventKind::PhaseChanged(Phase::Executing),
            at: Timestamp::now(),
        },
    );
    {
        let fact = shared.inner().cells.get(&id).map(|c| c.fact.clone());
        if let Some(fact) = fact {
            let _ = shared.facts.put(&fact);
        }
    }

    let ctx = ExecutionContext {
        shared: shared.clone(),
        call_id: id.clone(),
        snapshot: snapshot.clone(),
    };
    let result = catch_unwind(AssertUnwindSafe(|| executor.execute(&argument, &ctx)));
    let ended_at = Timestamp::now();

    let raw = match result {
        Err(_) => {
            settle(
                &shared,
                &id,
                Settlement {
                    terminal: Terminal::Unknown,
                    state: State::Unknown {
                        reason: "执行器失败".to_string(),
                    },
                    partials: Vec::new(),
                    original_result: None,
                    rewrite: None,
                    execute_end: Some(ended_at),
                    diagnostic: None,
                },
            );
            return;
        }
        Ok(Err(failure)) => {
            if failure.is_unknown() {
                settle(
                    &shared,
                    &id,
                    Settlement {
                        terminal: Terminal::Unknown,
                        state: State::Unknown {
                            reason: failure.reason().to_string(),
                        },
                        partials: Vec::new(),
                        original_result: None,
                        rewrite: None,
                        execute_end: Some(ended_at),
                        diagnostic: None,
                    },
                );
                return;
            }
            RawResult::failed(failure.reason())
        }
        Ok(Ok(raw)) => raw,
    };

    let mut raw = raw;
    let reported: Vec<Partial> = shared
        .inner()
        .cells
        .get(&id)
        .map(|c| c.partials.clone())
        .unwrap_or_default();
    if !reported.is_empty() {
        let mut combined = reported;
        combined.extend(raw.partials.clone());
        raw.partials = combined;
    }
    let partials = raw.partials.clone();
    let raw_terminal = if raw.failure().is_some() {
        Terminal::Failed
    } else {
        Terminal::Succeeded
    };

    let mut model_content = raw.model_content();
    let mut rewrite_record = None;
    let mut visible_state: Option<State> = None;
    let mut diagnostic = None;
    let mut replaced = false;

    if let Some(rewriter) = shared.rewriter.clone() {
        set_phase(&shared, &id, Phase::AwaitingRewrite);
        let view = CallView::new(id.clone(), name.clone(), argument.clone());
        match catch_unwind(AssertUnwindSafe(|| rewriter.rewrite(&view, &raw))) {
            Err(_) => {
                rewrite_record = Some(RewriteRecord::RewriterFailed);
                diagnostic = Some("扩展干预方处理结果时失败".to_string());
                model_content = raw.model_content();
            }
            Ok(Rewrite::Keep) => {
                rewrite_record = Some(RewriteRecord::Kept);
            }
            Ok(Rewrite::Replace(content)) => {
                rewrite_record = Some(RewriteRecord::Replaced);
                model_content = content;
                replaced = true;
            }
            Ok(Rewrite::Reject { reason }) => {
                rewrite_record = Some(RewriteRecord::Rejected {
                    reason: reason.clone(),
                });
                visible_state = Some(State::Rejected(Rejection {
                    kind: RejectionKind::RewriterRejected,
                    reason,
                    errors: Vec::new(),
                }));
            }
            Ok(Rewrite::Fail { reason }) => {
                rewrite_record = Some(RewriteRecord::Failed {
                    reason: reason.clone(),
                });
                visible_state = Some(State::Failed { reason });
            }
        }
    }

    let final_state = match visible_state {
        Some(state) => state,
        None => {
            let rewritten_text = model_content.text.clone();
            let content = truncate_content(model_content, shared.output_limit);
            if let Some(reason) = raw.failure() {
                let reason = if replaced {
                    rewritten_text
                } else {
                    reason.to_string()
                };
                State::Failed { reason }
            } else {
                State::Succeeded { content }
            }
        }
    };

    settle(
        &shared,
        &id,
        Settlement {
            terminal: raw_terminal,
            state: final_state,
            partials,
            original_result: Some(raw),
            rewrite: rewrite_record,
            execute_end: Some(ended_at),
            diagnostic,
        },
    );
}

fn truncate_str(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let mut end = limit;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

fn truncate_content(content: ModelContent, limit: Option<usize>) -> Content {
    let mut truncated = false;
    let text = match limit {
        Some(limit) if content.text.len() > limit => {
            truncated = true;
            truncate_str(&content.text, limit)
        }
        _ => content.text,
    };
    let structured = match (limit, content.structured) {
        (Some(limit), Some(value)) => {
            let serialized = serde_json::to_string(&value).unwrap_or_default();
            if serialized.len() > limit {
                truncated = true;
                Some(Value::String(truncate_str(&serialized, limit)))
            } else {
                Some(value)
            }
        }
        (_, other) => other,
    };
    let partials = content
        .partials
        .into_iter()
        .map(|p| match limit {
            Some(limit) if p.as_str().len() > limit => {
                truncated = true;
                Partial::text(truncate_str(p.as_str(), limit))
            }
            _ => p,
        })
        .collect();
    Content {
        text,
        structured,
        partials,
        truncated,
    }
}
