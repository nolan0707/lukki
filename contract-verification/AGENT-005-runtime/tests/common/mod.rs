//! 用例公用装配：创建 Runtime 并暴露各替身；只做装配，不替调用方履行契约步骤。
#![allow(dead_code)]

use agent005_runtime_contract::contract::*;
use agent005_runtime_contract::minimal::MinimalRuntime;
use agent005_runtime_contract::stubs::*;
use std::sync::Arc;

pub struct Harness {
    pub runtime: Arc<dyn Runtime>,
    pub worker: Arc<ScriptedWorker>,
    pub provider: Arc<RecordingProvider>,
    pub store: Arc<MemoryStore>,
    pub telemetry: Arc<RecordingTelemetry>,
    pub observer: Arc<RecordingObserver>,
    pub subscription: SubscriptionId,
}

pub fn capabilities() -> Vec<CapabilityEntry> {
    vec![
        CapabilityEntry {
            kind: CapabilityKind::Loop,
            name: "default-loop".into(),
        },
        CapabilityEntry {
            kind: CapabilityKind::Session,
            name: "default-session".into(),
        },
        CapabilityEntry {
            kind: CapabilityKind::Tools,
            name: "default-tools".into(),
        },
        CapabilityEntry {
            kind: CapabilityKind::Model,
            name: "default-model".into(),
        },
    ]
}

pub fn config() -> RuntimeConfig {
    RuntimeConfig {
        allow_parallel_sessions: true,
        capacity: None,
    }
}

pub fn harness_with(config: RuntimeConfig) -> Harness {
    let worker = ScriptedWorker::new();
    let provider = RecordingProvider::new();
    let store = MemoryStore::new();
    let telemetry = RecordingTelemetry::new();
    let runtime = Arc::new(MinimalRuntime::create(
        config,
        capabilities(),
        RuntimePorts {
            provider: provider.clone(),
            store: store.clone(),
            worker: worker.clone(),
            telemetry: telemetry.clone(),
        },
    ));
    let observer = RecordingObserver::new();
    let subscription = runtime.subscribe(observer.clone());
    Harness {
        runtime,
        worker,
        provider,
        store,
        telemetry,
        observer,
        subscription,
    }
}

pub fn harness() -> Harness {
    harness_with(config())
}

pub fn session(id: &str) -> SessionId {
    SessionId(id.into())
}

pub fn writer(id: &str) -> WriterId {
    WriterId(id.into())
}

/// 提交 `Start` 并取出创建运行的标识；调用方在自己的用例里也会直接写这几步。
pub fn start(h: &Harness, session_id: &str, writer_id: &str) -> RunId {
    let receipt = h.runtime.send(Command::Start {
        session: session(session_id),
        writer: writer(writer_id),
        text: "开始".into(),
    });
    match receipt.outcome {
        CommandOutcome::Accepted {
            disposition: Disposition::Started { run },
            ..
        } => run,
        other => panic!("期望创建运行，得到 {other:?}"),
    }
}

pub fn finish(h: &Harness, run: RunId, state: TerminalState) {
    let control = h.worker.reporter(run).expect("运行组件持有控制");
    control.report_terminal(run, state);
    control.report_cleanup_complete(run);
}

pub fn events_of(runtime: &Arc<dyn Runtime>, kind: &str) -> usize {
    runtime
        .replay(None, usize::MAX)
        .events
        .iter()
        .filter(|event| format!("{:?}", event.kind).starts_with(kind))
        .count()
}
