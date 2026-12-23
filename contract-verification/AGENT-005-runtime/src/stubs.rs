//! 提供方端口的可控替身：运行组件、能力提供方、持久存储与遥测导出。

use crate::contract::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type SignalHook = Arc<dyn Fn(RunId, WorkerSignal) + Send + Sync>;

/// 脚本化运行组件：记录交给它的运行指派与收到的信号，由用例驱动 `RunReporter` 报告终态与清理。
pub struct ScriptedWorker {
    jobs: Mutex<Vec<(RunAssignment, Arc<dyn RunReporter>)>>,
    signals: Mutex<Vec<(RunId, WorkerSignal)>>,
    on_signal: Mutex<Option<SignalHook>>,
}

impl ScriptedWorker {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            jobs: Mutex::new(Vec::new()),
            signals: Mutex::new(Vec::new()),
            on_signal: Mutex::new(None),
        })
    }

    pub fn jobs(&self) -> Vec<RunAssignment> {
        self.jobs
            .lock()
            .unwrap()
            .iter()
            .map(|(job, _)| job.clone())
            .collect()
    }

    pub fn reporter(&self, run: RunId) -> Option<Arc<dyn RunReporter>> {
        self.jobs
            .lock()
            .unwrap()
            .iter()
            .find(|(job, _)| job.run == run)
            .map(|(_, reporter)| reporter.clone())
    }

    pub fn signals(&self, run: RunId) -> Vec<WorkerSignal> {
        self.signals
            .lock()
            .unwrap()
            .iter()
            .filter(|(target, _)| *target == run)
            .map(|(_, signal)| *signal)
            .collect()
    }

    pub fn set_signal_hook(&self, hook: impl Fn(RunId, WorkerSignal) + Send + Sync + 'static) {
        *self.on_signal.lock().unwrap() = Some(Arc::new(hook));
    }
}

impl RunWorker for ScriptedWorker {
    fn start(&self, assignment: RunAssignment, reporter: Arc<dyn RunReporter>) {
        self.jobs.lock().unwrap().push((assignment, reporter));
    }

    fn signal(&self, run: RunId, signal: WorkerSignal) {
        self.signals.lock().unwrap().push((run, signal));
        let hook = self.on_signal.lock().unwrap().clone();
        if let Some(hook) = hook {
            hook(run, signal);
        }
    }
}

#[derive(Default)]
pub struct RecordingProvider {
    invoked: Mutex<Vec<(CapabilityEntry, RunId)>>,
    released: Mutex<Vec<(Vec<CapabilityEntry>, ReleaseCause)>>,
}

impl RecordingProvider {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn invoked(&self) -> Vec<(CapabilityEntry, RunId)> {
        self.invoked.lock().unwrap().clone()
    }

    pub fn released(&self) -> Vec<(Vec<CapabilityEntry>, ReleaseCause)> {
        self.released.lock().unwrap().clone()
    }
}

impl CapabilityProvider for RecordingProvider {
    fn invoked(&self, entry: &CapabilityEntry, run: RunId) {
        self.invoked.lock().unwrap().push((entry.clone(), run));
    }

    fn released(&self, entries: &[CapabilityEntry], cause: ReleaseCause) {
        self.released
            .lock()
            .unwrap()
            .push((entries.to_vec(), cause));
    }
}

pub struct MemoryStore {
    sessions: Mutex<HashMap<SessionId, StoredSession>>,
    records: Mutex<Vec<RuntimeEvent>>,
    claims: Mutex<Vec<(SessionId, ExecutionId, ClaimOutcome)>>,
    close_result: Mutex<Result<(), String>>,
    fail_record: Mutex<bool>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            records: Mutex::new(Vec::new()),
            claims: Mutex::new(Vec::new()),
            close_result: Mutex::new(Ok(())),
            fail_record: Mutex::new(false),
        }
    }
}

impl MemoryStore {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn put_session(&self, session: SessionId, stored: StoredSession) {
        self.sessions.lock().unwrap().insert(session, stored);
    }

    pub fn records(&self) -> Vec<RuntimeEvent> {
        self.records.lock().unwrap().clone()
    }

    pub fn claims(&self) -> Vec<(SessionId, ExecutionId, ClaimOutcome)> {
        self.claims.lock().unwrap().clone()
    }

    pub fn fail_close(&self, reason: &str) {
        *self.close_result.lock().unwrap() = Err(reason.to_owned());
    }

    /// 之后的 `record` 返回 `RecordOutcome::Failed`，模拟存储写入失败。
    pub fn fail_record(&self) {
        *self.fail_record.lock().unwrap() = true;
    }
}

impl SessionHistoryStore for MemoryStore {
    fn load_session(&self, session: &SessionId) -> StoredSession {
        self.sessions
            .lock()
            .unwrap()
            .get(session)
            .cloned()
            .unwrap_or(StoredSession {
                history: HistoryAvailability::Missing,
                unfinished: Vec::new(),
            })
    }
}

impl ExecutionClaimer for MemoryStore {
    fn claim_execution(&self, session: &SessionId, execution: ExecutionId) -> ClaimOutcome {
        let outcome = ClaimOutcome::Released;
        self.claims
            .lock()
            .unwrap()
            .push((session.clone(), execution, outcome));
        outcome
    }
}

impl RecordSink for MemoryStore {
    fn record(&self, event: &RuntimeEvent) -> RecordOutcome {
        if *self.fail_record.lock().unwrap() {
            return RecordOutcome::Failed;
        }
        self.records.lock().unwrap().push(event.clone());
        RecordOutcome::Stored
    }
}

impl StoreCloser for MemoryStore {
    fn close(&self) -> Result<(), String> {
        self.close_result.lock().unwrap().clone()
    }
}

type LoseRule = Box<dyn Fn(&TelemetryItem) -> bool + Send + Sync>;

pub struct RecordingTelemetry {
    lose_rule: Mutex<Option<LoseRule>>,
    items: Mutex<Vec<TelemetryItem>>,
}

impl RecordingTelemetry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            lose_rule: Mutex::new(None),
            items: Mutex::new(Vec::new()),
        })
    }

    /// 丢弃 `name` 包含指定片段的遥测项，模拟导出丢失。
    pub fn lose_matching(&self, fragment: &str) {
        let fragment = fragment.to_owned();
        *self.lose_rule.lock().unwrap() = Some(Box::new(move |item: &TelemetryItem| {
            item.name.contains(&fragment)
        }));
    }

    pub fn items(&self) -> Vec<TelemetryItem> {
        self.items.lock().unwrap().clone()
    }
}

impl TelemetrySink for RecordingTelemetry {
    fn export(&self, item: &TelemetryItem) -> ExportOutcome {
        let lost = self
            .lose_rule
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|rule| rule(item));
        if lost {
            return ExportOutcome::Lost;
        }
        self.items.lock().unwrap().push(item.clone());
        ExportOutcome::Exported
    }
}

#[derive(Default)]
pub struct RecordingObserver {
    items: Mutex<Vec<LiveItem>>,
}

impl RecordingObserver {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn items(&self) -> Vec<LiveItem> {
        self.items.lock().unwrap().clone()
    }
}

impl LiveObserver for RecordingObserver {
    fn on_item(&self, item: &LiveItem) {
        self.items.lock().unwrap().push(item.clone());
    }
}
