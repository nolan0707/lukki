//! 端口桩和测试工具：事实存储、计时器、裁决方、改写方、事件记录、门闩和 future 驱动。

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use serde_json::Value;

use crate::contract::*;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------------------------------------------------------------- 事实存储

pub struct MemoryStore {
    facts: Mutex<HashMap<CallId, CallFact>>,
    fail_reads: AtomicBool,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            facts: Mutex::new(HashMap::new()),
            fail_reads: AtomicBool::new(false),
        }
    }

    pub fn set_fail_reads(&self, fail: bool) {
        self.fail_reads.store(fail, Ordering::SeqCst);
    }

    pub fn snapshot(&self) -> Vec<CallFact> {
        lock(&self.facts).values().cloned().collect()
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl FactStore for MemoryStore {
    fn put(&self, fact: &CallFact) -> Result<(), StoreError> {
        lock(&self.facts).insert(fact.call_id().clone(), fact.clone());
        Ok(())
    }

    fn get(&self, id: &CallId) -> Result<Option<CallFact>, StoreError> {
        if self.fail_reads.load(Ordering::SeqCst) {
            return Err(StoreError::new("存储读取失败"));
        }
        Ok(lock(&self.facts).get(id).cloned())
    }

    fn list(&self) -> Result<Vec<CallFact>, StoreError> {
        if self.fail_reads.load(Ordering::SeqCst) {
            return Err(StoreError::new("存储读取失败"));
        }
        Ok(lock(&self.facts).values().cloned().collect())
    }
}

// ---------------------------------------------------------------- 计时器

pub struct ManualTimer {
    pending: Mutex<Vec<Box<dyn FnOnce() + Send + Sync>>>,
}

impl ManualTimer {
    pub fn new() -> Self {
        Self {
            pending: Mutex::new(Vec::new()),
        }
    }

    /// 触发所有尚未触发的计时回调，模拟时限到达。
    pub fn fire_all(&self) {
        let callbacks: Vec<_> = lock(&self.pending).drain(..).collect();
        for fire in callbacks {
            fire();
        }
    }

    /// 只触发最近登记的一个计时回调。
    pub fn fire_last(&self) {
        let last = lock(&self.pending).pop();
        if let Some(fire) = last {
            fire();
        }
    }

    pub fn pending(&self) -> usize {
        lock(&self.pending).len()
    }
}

impl Default for ManualTimer {
    fn default() -> Self {
        Self::new()
    }
}

impl Timer for ManualTimer {
    fn after(&self, _delay: Duration, fire: Box<dyn FnOnce() + Send + Sync>) {
        lock(&self.pending).push(fire);
    }
}

// ---------------------------------------------------------------- 门闩

pub struct Gate {
    open: Mutex<bool>,
    cv: Condvar,
}

impl Gate {
    pub fn new() -> Self {
        Self {
            open: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    pub fn wait(&self) {
        let mut open = lock(&self.open);
        while !*open {
            open = self.cv.wait(open).unwrap_or_else(|e| e.into_inner());
        }
    }

    pub fn open(&self) {
        *lock(&self.open) = true;
        self.cv.notify_all();
    }
}

impl Default for Gate {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------- 裁决方

type DecideFn = dyn Fn(&CallView, PolicyVersion) -> Decision + Send + Sync;
type ApproveFn = dyn Fn(&ApprovalRequest, PolicyVersion) -> Approval + Send + Sync;

pub struct TestAdjudicator {
    version: AtomicU64,
    decide: Box<DecideFn>,
    approve: Box<ApproveFn>,
    pub seen: Mutex<Vec<(CallId, String, Value)>>,
}

impl TestAdjudicator {
    pub fn new<D, A>(decide: D, approve: A) -> Self
    where
        D: Fn(&CallView, PolicyVersion) -> Decision + Send + Sync + 'static,
        A: Fn(&ApprovalRequest, PolicyVersion) -> Approval + Send + Sync + 'static,
    {
        Self {
            version: AtomicU64::new(1),
            decide: Box::new(decide),
            approve: Box::new(approve),
            seen: Mutex::new(Vec::new()),
        }
    }

    pub fn allow_all() -> Self {
        Self::new(|_, _| Decision::allow(), |_, _| Approval::approve())
    }

    pub fn set_version(&self, version: u64) {
        self.version.store(version, Ordering::SeqCst);
    }

    pub fn seen(&self) -> Vec<(CallId, String, Value)> {
        lock(&self.seen).clone()
    }
}

impl Adjudicator for TestAdjudicator {
    fn policy_version(&self) -> PolicyVersion {
        PolicyVersion::new(self.version.load(Ordering::SeqCst))
    }

    fn decide(&self, call: &CallView) -> Decision {
        let version = self.policy_version();
        lock(&self.seen).push((
            call.call_id().clone(),
            call.tool_name().to_string(),
            call.args().clone(),
        ));
        (self.decide)(call, version)
    }

    fn approve(&self, request: &ApprovalRequest) -> Approval {
        let version = self.policy_version();
        (self.approve)(request, version)
    }
}

// ---------------------------------------------------------------- 改写方

type RewriteFn = dyn Fn(&CallView, &RawResult) -> Rewrite + Send + Sync;

pub struct TestRewriter {
    rewrite_fn: Box<RewriteFn>,
    pub seen: Mutex<Vec<(String, RawResult)>>,
}

impl TestRewriter {
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(&CallView, &RawResult) -> Rewrite + Send + Sync + 'static,
    {
        Self {
            rewrite_fn: Box::new(f),
            seen: Mutex::new(Vec::new()),
        }
    }

    pub fn seen(&self) -> Vec<(String, RawResult)> {
        lock(&self.seen).clone()
    }
}

impl ResultRewriter for TestRewriter {
    fn rewrite(&self, call: &CallView, original: &RawResult) -> Rewrite {
        lock(&self.seen).push((call.tool_name().to_string(), original.clone()));
        (self.rewrite_fn)(call, original)
    }
}

// ---------------------------------------------------------------- 事件记录

pub struct EventLog {
    events: Mutex<Vec<CallEvent>>,
}

impl EventLog {
    pub fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }

    pub fn events(&self) -> Vec<CallEvent> {
        lock(&self.events).clone()
    }

    pub fn handle(&self, event: &CallEvent) {
        lock(&self.events).push(event.clone());
    }

    pub fn kinds_for(&self, id: &CallId) -> Vec<EventKind> {
        lock(&self.events)
            .iter()
            .filter(|e| e.call_id() == id)
            .map(|e| e.kind().clone())
            .collect()
    }
}

impl Default for EventLog {
    fn default() -> Self {
        Self::new()
    }
}

impl EventSink for Arc<EventLog> {
    fn handle(&self, event: &CallEvent) {
        EventLog::handle(self, event);
    }
}

// ---------------------------------------------------------------- 另一个工具提供方

/// 与 `LocalTools` 不同的 `ToolSource` 实现，用来验证 N03-S1 的提供方替换。
pub struct OtherProvider {
    inner: LocalTools,
    unavailable: Mutex<std::collections::HashSet<String>>,
}

impl OtherProvider {
    pub fn new() -> Self {
        Self {
            inner: LocalTools::new(),
            unavailable: Mutex::new(std::collections::HashSet::new()),
        }
    }

    pub fn register(&self, tool: Tool) -> Result<(), RegistrationError> {
        self.inner.register(tool)
    }

    pub fn set_unavailable(&self, name: &str, value: bool) {
        let mut set = lock(&self.unavailable);
        if value {
            set.insert(name.to_string());
        } else {
            set.remove(name);
        }
    }
}

impl Default for OtherProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolSource for OtherProvider {
    fn declarations(&self) -> Vec<Declaration> {
        self.inner.declarations()
    }

    fn lookup(&self, name: &str) -> ToolLookup {
        if lock(&self.unavailable).contains(name) {
            return ToolLookup::Unavailable {
                reason: "来源暂时不可用".to_string(),
            };
        }
        self.inner.lookup(name)
    }
}

impl<T: ToolSource + ?Sized> ToolSource for Arc<T> {
    fn declarations(&self) -> Vec<Declaration> {
        (**self).declarations()
    }

    fn lookup(&self, name: &str) -> ToolLookup {
        (**self).lookup(name)
    }
}

impl<T: Adjudicator + ?Sized> Adjudicator for Arc<T> {
    fn policy_version(&self) -> PolicyVersion {
        (**self).policy_version()
    }

    fn decide(&self, call: &CallView) -> Decision {
        (**self).decide(call)
    }

    fn approve(&self, request: &ApprovalRequest) -> Approval {
        (**self).approve(request)
    }
}

impl<T: ResultRewriter + ?Sized> ResultRewriter for Arc<T> {
    fn rewrite(&self, call: &CallView, original: &RawResult) -> Rewrite {
        (**self).rewrite(call, original)
    }
}

impl<T: FactStore + ?Sized> FactStore for Arc<T> {
    fn put(&self, fact: &CallFact) -> Result<(), StoreError> {
        (**self).put(fact)
    }

    fn get(&self, id: &CallId) -> Result<Option<CallFact>, StoreError> {
        (**self).get(id)
    }

    fn list(&self) -> Result<Vec<CallFact>, StoreError> {
        (**self).list()
    }
}

impl<T: Timer + ?Sized> Timer for Arc<T> {
    fn after(&self, delay: Duration, fire: Box<dyn FnOnce() + Send + Sync>) {
        (**self).after(delay, fire)
    }
}

// ---------------------------------------------------------------- future 驱动

struct ThreadWaker(std::thread::Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

/// 用手工轮询驱动一个 future，不使用异步运行时。
pub fn block_on<F: std::future::IntoFuture>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = Box::pin(future.into_future());
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}
