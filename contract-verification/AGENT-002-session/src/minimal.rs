//! 只为跑通契约验证用例的最简实现。单把锁，同步阻塞，不考虑性能；每条规则标注对应需求。

use crate::contract::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

static NEXT_WRITER: AtomicU64 = AtomicU64::new(1);
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

fn dedup_table() -> &'static Mutex<HashMap<RequestId, DedupEntry>> {
    static TABLE: OnceLock<Mutex<HashMap<RequestId, DedupEntry>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn read_config_or_err(
    lifecycle: &dyn SessionLifecycleStorage,
    id: &SessionId,
) -> Result<SessionConfig, SessionError> {
    match lifecycle
        .read_config(id)
        .map_err(|err| SessionError::Storage(format!("{err:?}")))?
    {
        ConfigRead::Present(config) => Ok(config),
        ConfigRead::Missing => Err(SessionError::Storage("配置缺失".into())),
        ConfigRead::Corrupted => Err(SessionError::Storage("配置损坏".into())),
        ConfigRead::VersionIncompatible => Err(SessionError::Storage("配置版本不兼容".into())),
    }
}

fn map_provenance(provenance: Provenance) -> Option<Vec<(usize, Position)>> {
    match provenance {
        Provenance::Mapped(refs) => Some(
            refs.into_iter()
                .map(|r| (r.item_index, r.fact_position))
                .collect(),
        ),
        Provenance::Unavailable => None,
    }
}

fn new_writer() -> WriterToken {
    WriterToken(NEXT_WRITER.fetch_add(1, Ordering::SeqCst))
}

fn type_tag(kind: FactKind) -> &'static str {
    match kind {
        FactKind::Input => "input",
        FactKind::RequestPrepared => "request_prepared",
        FactKind::RequestSent => "request_sent",
        FactKind::PartialResponse => "partial_response",
        FactKind::ToolResult => "tool_result",
        FactKind::TaskCheckpoint => "task_checkpoint",
        FactKind::ProjectionChanged => "projection_change",
        FactKind::ExternalCall => "external_call",
        FactKind::Response => "response",
    }
}

fn fact_kind(tag: &str) -> Option<FactKind> {
    Some(match tag {
        "input" => FactKind::Input,
        "request_prepared" => FactKind::RequestPrepared,
        "request_sent" => FactKind::RequestSent,
        "partial_response" => FactKind::PartialResponse,
        "tool_result" => FactKind::ToolResult,
        "task_checkpoint" => FactKind::TaskCheckpoint,
        "projection_change" => FactKind::ProjectionChanged,
        "external_call" => FactKind::ExternalCall,
        "response" => FactKind::Response,
        _ => return None,
    })
}

fn stage_of(kind: FactKind) -> Option<Stage> {
    Some(match kind {
        FactKind::Input => Stage::InputAccepted,
        FactKind::RequestPrepared => Stage::RequestPrepared,
        FactKind::RequestSent => Stage::RequestSent,
        FactKind::PartialResponse | FactKind::Response => Stage::PartialResponse,
        FactKind::ToolResult => Stage::ToolResult,
        FactKind::TaskCheckpoint => Stage::TaskCheckpoint,
        FactKind::ProjectionChanged | FactKind::ExternalCall => return None,
    })
}

fn map_anomaly(anomaly: StorageAnomaly) -> ReadIssue {
    match anomaly {
        StorageAnomaly::PartialTail { prefix_end } => ReadIssue::PartialTail { prefix_end },
        StorageAnomaly::SkippableCorruption { position } => {
            ReadIssue::SkippableCorruption { position }
        }
        StorageAnomaly::MissingRecord { position } => ReadIssue::MissingRecord { position },
        StorageAnomaly::Gap { position } => ReadIssue::Gap { position },
        StorageAnomaly::VersionIncompatible { supported, found } => {
            ReadIssue::VersionIncompatible { supported, found }
        }
    }
}

fn map_records(read: &DurableRead) -> (Vec<FactRecord>, Vec<ReadIssue>, Option<Position>) {
    let mut facts = Vec::new();
    let mut issues = Vec::new();
    for record in &read.records {
        match fact_kind(&record.type_tag) {
            Some(kind) => facts.push(FactRecord {
                position: record.position,
                kind,
                content: record.content.clone(),
            }),
            None => issues.push(ReadIssue::UnknownEvent {
                position: record.position,
            }),
        }
    }
    let mut prefix_end = None;
    for anomaly in &read.anomalies {
        if let StorageAnomaly::PartialTail { prefix_end: end } = anomaly {
            prefix_end = Some(*end);
        }
        issues.push(map_anomaly(anomaly.clone()));
    }
    (facts, issues, prefix_end)
}

fn projection_view(data: &ProjectionData) -> ProjectionView {
    let items = data
        .items
        .iter()
        .map(|text| ProjectionItem::new(text))
        .collect();
    let provenance = match &data.mapping {
        Some(pairs) => Provenance::Mapped(
            pairs
                .iter()
                .map(|(item_index, fact_position)| ProjectionRef {
                    item_index: *item_index,
                    fact_position: *fact_position,
                })
                .collect(),
        ),
        None => Provenance::Unavailable,
    };
    ProjectionView { items, provenance }
}

/// 把组合根注入的完整存储端口拆成五个原子能力 trait 对象，由各对象按职责持有所需部分。
struct StoragePorts {
    lifecycle: Arc<dyn SessionLifecycleStorage>,
    record: Arc<dyn SessionRecordStorage>,
    projection: Arc<dyn SessionProjectionStorage>,
    repair: Arc<dyn SessionRepairStorage>,
    ownership: Arc<dyn SessionOwnershipStorage>,
}

impl StoragePorts {
    fn split(storage: Arc<dyn SessionStorage>) -> Self {
        Self {
            lifecycle: storage.clone(),
            record: storage.clone(),
            projection: storage.clone(),
            repair: storage.clone(),
            ownership: storage,
        }
    }
}

struct StoreInner {
    state: Mutex<StoreState>,
}

struct StoreState {
    sessions: HashMap<SessionId, SessionRuntime>,
    next_write_id: WriteId,
    next_work: u64,
}

struct DedupEntry {
    scope: DedupScope,
    write_id: WriteId,
    disposition: Disposition,
}

struct SessionRuntime {
    current_writer: WriterToken,
    config: SessionConfig,
    observed_version: u64,
    closed: bool,
    closing: bool,
    runtime_loaded: bool,
    writes: HashMap<WriteId, WriteState>,
    pending: Vec<PendingInput>,
    in_flight: Vec<InFlight>,
    pointer: Position,
    memory_facts: Vec<FactRecord>,
    memory_projection: ProjectionData,
    memory_version: u64,
    memory_next_position: Position,
}

impl SessionRuntime {
    fn new(writer: WriterToken, config: SessionConfig, pointer: Position) -> Self {
        Self {
            current_writer: writer,
            config,
            observed_version: 0,
            closed: false,
            closing: false,
            runtime_loaded: false,
            writes: HashMap::new(),
            pending: Vec::new(),
            in_flight: Vec::new(),
            pointer,
            memory_facts: Vec::new(),
            memory_projection: ProjectionData {
                items: Vec::new(),
                mapping: Some(Vec::new()),
            },
            memory_version: 0,
            memory_next_position: 1,
        }
    }
}

#[derive(Clone)]
struct WriteState {
    completion: WriteCompletion,
    position: Option<Position>,
    durable: bool,
}

struct InFlight {
    id: u64,
    terminal: Option<WorkTerminal>,
}

pub struct MinimalStore;

impl MinimalStore {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(storage: Arc<dyn SessionStorage>) -> SessionStore {
        let ports = StoragePorts::split(storage);
        let inner = Arc::new(StoreInner {
            state: Mutex::new(StoreState {
                sessions: HashMap::new(),
                next_write_id: 1,
                next_work: 1,
            }),
        });
        SessionStore::new(Arc::new(Store {
            inner,
            lifecycle: ports.lifecycle,
            record: ports.record,
            projection: ports.projection,
            repair: ports.repair,
            ownership: ports.ownership,
        }))
    }
}

fn sync_pending(lifecycle: &dyn SessionLifecycleStorage, id: &SessionId, runtime: &SessionRuntime) {
    if !runtime.config.durable {
        return;
    }
    if let Ok(Some(mut meta)) = lifecycle.read_meta(id) {
        meta.pending_inputs = runtime.pending.clone();
        let _ = lifecycle.write_meta(id, &meta);
    }
}

fn handle_valid(runtime: &SessionRuntime, writer: WriterToken) -> bool {
    !runtime.closed && !runtime.closing && runtime.current_writer == writer
}

fn handle_error(runtime: &SessionRuntime, writer: WriterToken) -> Option<HandleError> {
    if runtime.closed || runtime.closing {
        Some(HandleError::Closed)
    } else if runtime.current_writer != writer {
        Some(HandleError::Invalidated)
    } else {
        None
    }
}

fn submit_locked(
    state: &mut StoreState,
    record: &dyn SessionRecordStorage,
    lifecycle: &dyn SessionLifecycleStorage,
    id: &SessionId,
    writer: WriterToken,
    input: Input,
    options: SubmitOptions,
) -> SubmitResult {
    let Some(runtime) = state.sessions.get_mut(id) else {
        return SubmitResult::failed(WriteError::HandleClosed);
    };
    if runtime.closed {
        return SubmitResult::failed(WriteError::HandleClosed);
    }
    if runtime.current_writer != writer {
        return SubmitResult::failed(WriteError::HandleInvalidated);
    }
    if runtime.closing {
        return SubmitResult::rejected(Disposition::Rejected(RejectReason::Closing));
    }
    if let Some(key) = &options.request
        && let Some(entry) = dedup_table().lock().unwrap().get(&key.id)
    {
        if entry.scope.session == *id && entry.scope.kind == key.kind {
            return SubmitResult::replayed(entry.write_id, entry.disposition.clone());
        }
        return SubmitResult::failed(WriteError::RequestConflict);
    }
    let busy = runtime.in_flight.iter().any(|work| work.terminal.is_none());
    let disposition = if busy {
        match runtime.config.acceptance {
            AcceptanceRule::Accept => Disposition::ExecuteNow,
            AcceptanceRule::WaitAfterCurrent => Disposition::WaitAfterCurrent,
            AcceptanceRule::RejectWhileBusy => Disposition::Rejected(RejectReason::SessionRule),
        }
    } else {
        Disposition::ExecuteNow
    };
    if matches!(disposition, Disposition::Rejected(_)) {
        return SubmitResult::rejected(disposition);
    }
    let write_id = state.next_write_id;
    state.next_write_id += 1;
    let durable = runtime.config.durable;
    if matches!(disposition, Disposition::WaitAfterCurrent) {
        runtime.pending.push(PendingInput {
            write_id,
            text: input.as_str().to_owned(),
        });
        runtime.writes.insert(
            write_id,
            WriteState {
                completion: WriteCompletion {
                    in_session: PointState::Complete,
                    store_accepted: if durable {
                        PointState::Pending
                    } else {
                        PointState::NotApplicable
                    },
                    flushed: if durable {
                        PointState::Pending
                    } else {
                        PointState::NotApplicable
                    },
                },
                position: None,
                durable,
            },
        );
        sync_pending(lifecycle, id, runtime);
        if let Some(key) = &options.request {
            dedup_table().lock().unwrap().insert(
                key.id.clone(),
                DedupEntry {
                    scope: DedupScope {
                        session: id.clone(),
                        kind: key.kind,
                    },
                    write_id,
                    disposition: Disposition::WaitAfterCurrent,
                },
            );
        }
        return SubmitResult::accepted(write_id, Disposition::WaitAfterCurrent);
    }
    if durable {
        let request = AppendRequest {
            writer,
            expected_version: Some(runtime.observed_version),
            records: vec![NewRecord {
                write_id,
                type_tag: "input".into(),
                content: input.as_str().to_owned(),
            }],
        };
        match record.append(id, &request) {
            Ok(receipt) => {
                runtime.observed_version = receipt.version;
                let position = receipt.positions[0];
                runtime.pointer = position;
                runtime.writes.insert(
                    write_id,
                    WriteState {
                        completion: WriteCompletion {
                            in_session: PointState::Complete,
                            store_accepted: PointState::Complete,
                            flushed: PointState::Pending,
                        },
                        position: Some(position),
                        durable: true,
                    },
                );
                if let Some(key) = &options.request {
                    dedup_table().lock().unwrap().insert(
                        key.id.clone(),
                        DedupEntry {
                            scope: DedupScope {
                                session: id.clone(),
                                kind: key.kind,
                            },
                            write_id,
                            disposition: Disposition::ExecuteNow,
                        },
                    );
                }
                SubmitResult::accepted(write_id, Disposition::ExecuteNow)
            }
            Err(StorageError::OwnershipConflict) => {
                SubmitResult::failed(WriteError::OwnershipConflict)
            }
            Err(StorageError::WriteFailed(reason) | StorageError::ReadFailed(reason)) => {
                runtime.writes.insert(
                    write_id,
                    WriteState {
                        completion: WriteCompletion {
                            in_session: PointState::Complete,
                            store_accepted: PointState::Failed,
                            flushed: PointState::Pending,
                        },
                        position: None,
                        durable: true,
                    },
                );
                SubmitResult::Accepted {
                    write_id,
                    disposition: Disposition::ExecuteNow,
                    replayed: false,
                    error: Some(WriteError::WriteFailed(reason)),
                }
            }
        }
    } else {
        let position = runtime.memory_next_position;
        runtime.memory_next_position += 1;
        runtime.memory_facts.push(FactRecord {
            position,
            kind: FactKind::Input,
            content: input.as_str().to_owned(),
        });
        runtime.memory_version += 1;
        runtime.observed_version = runtime.memory_version;
        runtime.pointer = position;
        runtime.writes.insert(
            write_id,
            WriteState {
                completion: WriteCompletion {
                    in_session: PointState::Complete,
                    store_accepted: PointState::NotApplicable,
                    flushed: PointState::NotApplicable,
                },
                position: Some(position),
                durable: false,
            },
        );
        if let Some(key) = &options.request {
            dedup_table().lock().unwrap().insert(
                key.id.clone(),
                DedupEntry {
                    scope: DedupScope {
                        session: id.clone(),
                        kind: key.kind,
                    },
                    write_id,
                    disposition: Disposition::ExecuteNow,
                },
            );
        }
        SubmitResult::accepted(write_id, Disposition::ExecuteNow)
    }
}

fn append_fact_locked(
    state: &mut StoreState,
    record: &dyn SessionRecordStorage,
    id: &SessionId,
    writer: WriterToken,
    fact: NewFact,
) -> Result<WriteReceipt, WriteError> {
    let Some(runtime) = state.sessions.get_mut(id) else {
        return Err(WriteError::HandleClosed);
    };
    if runtime.closed {
        return Err(WriteError::HandleClosed);
    }
    if runtime.current_writer != writer {
        return Err(WriteError::HandleInvalidated);
    }
    let write_id = state.next_write_id;
    state.next_write_id += 1;
    if runtime.config.durable {
        let request = AppendRequest {
            writer,
            expected_version: Some(runtime.observed_version),
            records: vec![NewRecord {
                write_id,
                type_tag: type_tag(fact.kind).into(),
                content: fact.content,
            }],
        };
        match record.append(id, &request) {
            Ok(receipt) => {
                runtime.observed_version = receipt.version;
                let position = receipt.positions[0];
                runtime.pointer = position;
                runtime.writes.insert(
                    write_id,
                    WriteState {
                        completion: WriteCompletion {
                            in_session: PointState::Complete,
                            store_accepted: PointState::Complete,
                            flushed: PointState::Pending,
                        },
                        position: Some(position),
                        durable: true,
                    },
                );
                Ok(WriteReceipt { write_id, position })
            }
            Err(StorageError::OwnershipConflict) => Err(WriteError::OwnershipConflict),
            Err(StorageError::WriteFailed(reason) | StorageError::ReadFailed(reason)) => {
                Err(WriteError::WriteFailed(reason))
            }
        }
    } else {
        let position = runtime.memory_next_position;
        runtime.memory_next_position += 1;
        runtime.memory_facts.push(FactRecord {
            position,
            kind: fact.kind,
            content: fact.content,
        });
        runtime.memory_version += 1;
        runtime.observed_version = runtime.memory_version;
        runtime.pointer = position;
        runtime.writes.insert(
            write_id,
            WriteState {
                completion: WriteCompletion {
                    in_session: PointState::Complete,
                    store_accepted: PointState::NotApplicable,
                    flushed: PointState::NotApplicable,
                },
                position: Some(position),
                durable: false,
            },
        );
        Ok(WriteReceipt { write_id, position })
    }
}

fn promote_pending_locked(
    state: &mut StoreState,
    record: &dyn SessionRecordStorage,
    lifecycle: &dyn SessionLifecycleStorage,
    id: &SessionId,
    writer: WriterToken,
) {
    let Some(runtime) = state.sessions.get_mut(id) else {
        return;
    };
    let pending = std::mem::take(&mut runtime.pending);
    if pending.is_empty() {
        return;
    }
    for input in pending {
        let write_id = input.write_id;
        if runtime.config.durable {
            let request = AppendRequest {
                writer,
                expected_version: Some(runtime.observed_version),
                records: vec![NewRecord {
                    write_id,
                    type_tag: "input".into(),
                    content: input.text,
                }],
            };
            match record.append(id, &request) {
                Ok(receipt) => {
                    runtime.observed_version = receipt.version;
                    let position = receipt.positions[0];
                    runtime.pointer = position;
                    if let Some(write) = runtime.writes.get_mut(&write_id) {
                        write.position = Some(position);
                        write.completion.store_accepted = PointState::Complete;
                    }
                }
                Err(_) => {
                    if let Some(write) = runtime.writes.get_mut(&write_id) {
                        write.completion.store_accepted = PointState::Failed;
                    }
                }
            }
        } else {
            let position = runtime.memory_next_position;
            runtime.memory_next_position += 1;
            runtime.memory_facts.push(FactRecord {
                position,
                kind: FactKind::Input,
                content: input.text,
            });
            runtime.memory_version += 1;
            runtime.observed_version = runtime.memory_version;
            runtime.pointer = position;
            if let Some(write) = runtime.writes.get_mut(&write_id) {
                write.position = Some(position);
            }
        }
    }
    sync_pending(lifecycle, id, runtime);
}

// ---------- 对外对象实现 ----------

struct Handle {
    store: Arc<StoreInner>,
    id: SessionId,
    writer: WriterToken,
    lifecycle: Arc<dyn SessionLifecycleStorage>,
    record: Arc<dyn SessionRecordStorage>,
    projection: Arc<dyn SessionProjectionStorage>,
    ownership: Arc<dyn SessionOwnershipStorage>,
}

impl HandleOps for Handle {
    fn id(&self) -> SessionId {
        self.id.clone()
    }

    fn status(&self) -> HandleStatus {
        let state = self.store.state.lock().unwrap();
        match state.sessions.get(&self.id) {
            Some(runtime) if runtime.closed => HandleStatus::Closed,
            Some(runtime) if runtime.current_writer != self.writer => HandleStatus::Invalidated,
            _ => HandleStatus::Active,
        }
    }

    fn submit(&self, input: Input, options: SubmitOptions) -> SubmitResult {
        let mut state = self.store.state.lock().unwrap();
        submit_locked(
            &mut state,
            self.record.as_ref(),
            self.lifecycle.as_ref(),
            &self.id,
            self.writer,
            input,
            options,
        )
    }

    fn interrupt(&self) -> Result<InterruptOutcome, HandleError> {
        let mut state = self.store.state.lock().unwrap();
        let Some(runtime) = state.sessions.get_mut(&self.id) else {
            return Err(HandleError::Closed);
        };
        if let Some(err) = handle_error(runtime, self.writer) {
            return Err(err);
        }
        let rule = runtime.config.interrupt;
        let pending = runtime.pending.clone();
        let mut unprocessed = Vec::new();
        for input in &pending {
            let disposition = match rule {
                InterruptRule::RetainPending => UnprocessedDisposition::RetainedPending,
                InterruptRule::Discard => UnprocessedDisposition::Discarded,
                InterruptRule::HandleSeparately => UnprocessedDisposition::HandledSeparately,
            };
            unprocessed.push(UnprocessedInput {
                write_id: input.write_id,
                disposition,
            });
        }
        if !matches!(rule, InterruptRule::RetainPending) {
            runtime.pending.clear();
        }
        sync_pending(self.lifecycle.as_ref(), &self.id, runtime);
        Ok(InterruptOutcome { unprocessed })
    }

    fn flush(&self, write_id: WriteId) -> Result<WriteCompletion, HandleError> {
        let mut state = self.store.state.lock().unwrap();
        let Some(runtime) = state.sessions.get_mut(&self.id) else {
            return Err(HandleError::Closed);
        };
        if let Some(err) = handle_error(runtime, self.writer) {
            return Err(err);
        }
        let pending = WriteCompletion {
            in_session: PointState::Pending,
            store_accepted: PointState::Pending,
            flushed: PointState::Pending,
        };
        let Some(write) = runtime.writes.get(&write_id).cloned() else {
            return Ok(pending);
        };
        if write.durable
            && write.completion.store_accepted == PointState::Complete
            && write.completion.flushed == PointState::Pending
            && let Some(position) = write.position
        {
            let receipt = AppendReceipt {
                version: runtime.observed_version,
                positions: vec![position],
            };
            let result = self.record.flush(&self.id, &receipt);
            if let Some(write) = runtime.writes.get_mut(&write_id) {
                write.completion.flushed = match result {
                    Ok(()) => PointState::Complete,
                    Err(_) => PointState::Failed,
                };
            }
        }
        Ok(runtime
            .writes
            .get(&write_id)
            .map(|write| write.completion.clone())
            .unwrap_or(pending))
    }

    fn completion(&self, write_id: WriteId) -> Result<WriteCompletion, SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        runtime
            .writes
            .get(&write_id)
            .map(|write| write.completion.clone())
            .ok_or(SessionError::Unavailable)
    }

    fn visible_position(&self, write_id: WriteId) -> Result<Option<Position>, SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        Ok(runtime
            .writes
            .get(&write_id)
            .and_then(|write| write.position))
    }

    fn facts(&self) -> Result<FactsView, SessionError> {
        let mut state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get_mut(&self.id)
            .ok_or(SessionError::Unavailable)?;
        if runtime.config.durable {
            let read = self
                .record
                .read_durable(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
            let (facts, _, _) = map_records(&read);
            if let Ok(Some(meta)) = self.lifecycle.read_meta(&self.id) {
                runtime.observed_version = meta.version;
            }
            Ok(FactsView {
                scope: ViewScope::FullFacts,
                facts,
            })
        } else {
            Ok(FactsView {
                scope: ViewScope::FullFacts,
                facts: runtime.memory_facts.clone(),
            })
        }
    }

    fn projection(&self) -> Result<ProjectionView, SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        if runtime.config.durable {
            let data = self
                .projection
                .read_projection(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
                .unwrap_or(ProjectionData {
                    items: Vec::new(),
                    mapping: Some(Vec::new()),
                });
            Ok(projection_view(&data))
        } else {
            Ok(projection_view(&runtime.memory_projection))
        }
    }

    fn pending_inputs(&self) -> Result<PendingInputsView, SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        if runtime.config.durable {
            let pending = self
                .lifecycle
                .read_meta(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
                .map(|meta| meta.pending_inputs)
                .unwrap_or_default();
            Ok(PendingInputsView {
                scope: ViewScope::PendingInputs,
                inputs: pending,
            })
        } else {
            Ok(PendingInputsView {
                scope: ViewScope::PendingInputs,
                inputs: runtime.pending.clone(),
            })
        }
    }

    fn current_pointer(&self) -> Result<Position, SessionError> {
        let mut state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get_mut(&self.id)
            .ok_or(SessionError::Unavailable)?;
        if runtime.config.durable {
            let meta = self
                .lifecycle
                .read_meta(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
                .ok_or(SessionError::NotFound)?;
            runtime.observed_version = meta.version;
            runtime.pointer = meta.pointer;
            Ok(meta.pointer)
        } else {
            Ok(runtime.pointer)
        }
    }

    fn revert(&self, target: Position) -> Result<RevertResult, HandleError> {
        let mut state = self.store.state.lock().unwrap();
        let Some(runtime) = state.sessions.get_mut(&self.id) else {
            return Err(HandleError::Closed);
        };
        if let Some(err) = handle_error(runtime, self.writer) {
            return Err(err);
        }
        if runtime.config.durable {
            let Ok(Some(mut meta)) = self.lifecycle.read_meta(&self.id) else {
                return Ok(RevertResult::Conflict {
                    current: runtime.pointer,
                });
            };
            if meta.version != runtime.observed_version {
                return Ok(RevertResult::Conflict {
                    current: meta.pointer,
                });
            }
            meta.pointer = target;
            if self.lifecycle.write_meta(&self.id, &meta).is_err() {
                return Ok(RevertResult::Conflict {
                    current: runtime.pointer,
                });
            }
            runtime.pointer = target;
            Ok(RevertResult::Reverted { pointer: target })
        } else {
            if runtime.memory_version != runtime.observed_version {
                return Ok(RevertResult::Conflict {
                    current: runtime.pointer,
                });
            }
            runtime.pointer = target;
            Ok(RevertResult::Reverted { pointer: target })
        }
    }

    fn branch(&self, at: Position) -> Result<BranchResult, SessionError> {
        let mut state = self.store.state.lock().unwrap();
        let Some(runtime) = state.sessions.get(&self.id) else {
            return Err(SessionError::Unavailable);
        };
        let config = runtime.config.clone();
        let durable = config.durable;
        let facts: Vec<FactRecord> = if durable {
            let read = self
                .record
                .read_durable(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
            let (facts, _, _) = map_records(&read);
            facts.into_iter().filter(|f| f.position <= at).collect()
        } else {
            runtime
                .memory_facts
                .iter()
                .filter(|f| f.position <= at)
                .cloned()
                .collect()
        };
        let new_id = loop {
            let candidate = SessionId::parse(&format!(
                "{}-branch-{}",
                self.id,
                NEXT_SESSION.fetch_add(1, Ordering::SeqCst)
            ))
            .expect("生成的标识非空");
            if !state.sessions.contains_key(&candidate) {
                break candidate;
            }
        };
        let new_writer = new_writer();
        let source = BranchSource {
            session: self.id.clone(),
            cut: at,
        };
        let mut new_runtime = SessionRuntime::new(new_writer, config.clone(), at);
        if durable {
            let meta = SessionMeta {
                pointer: at,
                branch_source: Some(source.clone()),
                version: 0,
                owner: Some(new_writer),
                pending_inputs: Vec::new(),
                memory_facts: Vec::new(),
            };
            self.lifecycle
                .create(&new_id, &meta, &config)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
            let records: Vec<NewRecord> = facts
                .iter()
                .map(|fact| NewRecord {
                    write_id: 0,
                    type_tag: type_tag(fact.kind).into(),
                    content: fact.content.clone(),
                })
                .collect();
            let receipt = self
                .record
                .append(
                    &new_id,
                    &AppendRequest {
                        writer: new_writer,
                        expected_version: Some(0),
                        records,
                    },
                )
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
            self.record
                .flush(&new_id, &receipt)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
            new_runtime.observed_version = receipt.version;
        } else {
            new_runtime.memory_facts = facts;
            new_runtime.memory_next_position = at + 1;
            new_runtime.memory_version = 1;
            new_runtime.observed_version = 1;
        }
        state.sessions.insert(new_id.clone(), new_runtime);
        let inheritance = InheritanceReport::new(
            vec![
                InheritanceEntry {
                    category: StateCategory::Config,
                    value: InheritanceValue::Inherited,
                },
                InheritanceEntry {
                    category: StateCategory::Projection,
                    value: InheritanceValue::Reset,
                },
                InheritanceEntry {
                    category: StateCategory::PendingInputs,
                    value: InheritanceValue::Reset,
                },
            ],
            InheritanceValue::Undefined,
        );
        Ok(BranchResult {
            id: new_id.clone(),
            handle: SessionHandle::new(Arc::new(Handle {
                store: self.store.clone(),
                id: new_id,
                writer: new_writer,
                lifecycle: self.lifecycle.clone(),
                record: self.record.clone(),
                projection: self.projection.clone(),
                ownership: self.ownership.clone(),
            })),
            source,
            inheritance,
        })
    }

    fn resume_work(&self) -> Result<ResumeReport, SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        let facts: Vec<FactRecord> = if runtime.config.durable {
            let read = self
                .record
                .read_durable(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
            map_records(&read).0
        } else {
            runtime.memory_facts.clone()
        };
        let last_stage = facts.iter().rev().find_map(|fact| stage_of(fact.kind));
        let unknown_side_effects = facts
            .iter()
            .filter(|fact| fact.kind == FactKind::ExternalCall)
            .map(|fact| SideEffectNote {
                description: fact.content.clone(),
                outcome: SideEffectOutcome::Unknown,
            })
            .collect();
        Ok(ResumeReport {
            last_committed_stage: last_stage.unwrap_or(Stage::InputAccepted),
            unknown_side_effects,
        })
    }

    fn update_config(&self, update: ConfigUpdate) -> Result<(), HandleError> {
        let mut state = self.store.state.lock().unwrap();
        let Some(runtime) = state.sessions.get_mut(&self.id) else {
            return Err(HandleError::Closed);
        };
        if let Some(err) = handle_error(runtime, self.writer) {
            return Err(err);
        }
        if let Some(rule) = update.acceptance {
            runtime.config.acceptance = rule;
        }
        if let Some(rule) = update.interrupt {
            runtime.config.interrupt = rule;
        }
        if runtime.config.durable {
            self.lifecycle
                .write_config(&self.id, &runtime.config)
                .map_err(|err| HandleError::Storage(format!("{err:?}")))?;
        }
        Ok(())
    }

    fn dedup_scope(&self, request: &RequestId) -> Option<DedupScope> {
        dedup_table()
            .lock()
            .unwrap()
            .get(request)
            .map(|entry| entry.scope.clone())
    }

    fn close(&self) -> CloseHandle {
        let mut state = self.store.state.lock().unwrap();
        if let Some(runtime) = state.sessions.get_mut(&self.id)
            && handle_valid(runtime, self.writer)
        {
            runtime.closing = true;
        }
        CloseHandle::new(Arc::new(CloseOps {
            store: self.store.clone(),
            id: self.id.clone(),
            writer: self.writer,
            record: self.record.clone(),
            ownership: self.ownership.clone(),
        }))
    }
}

struct CloseOps {
    store: Arc<StoreInner>,
    id: SessionId,
    writer: WriterToken,
    record: Arc<dyn SessionRecordStorage>,
    ownership: Arc<dyn SessionOwnershipStorage>,
}

impl CloseWait for CloseOps {
    fn wait(&self, _timeout: Duration) -> Result<CloseResult, WaitError> {
        let mut state = self.store.state.lock().unwrap();
        let Some(runtime) = state.sessions.get_mut(&self.id) else {
            return Err(WaitError::Session(SessionError::Unavailable));
        };
        if runtime.in_flight.iter().any(|work| work.terminal.is_none()) {
            return Err(WaitError::TimedOut);
        }
        let mut failure: Option<String> = None;
        let pending_ids: Vec<WriteId> = runtime
            .writes
            .iter()
            .filter(|(_, write)| {
                write.durable
                    && write.completion.store_accepted == PointState::Complete
                    && write.completion.flushed == PointState::Pending
            })
            .map(|(id, _)| *id)
            .collect();
        for write_id in pending_ids {
            let Some(position) = runtime.writes.get(&write_id).and_then(|w| w.position) else {
                continue;
            };
            let receipt = AppendReceipt {
                version: runtime.observed_version,
                positions: vec![position],
            };
            let result = self.record.flush(&self.id, &receipt);
            if let Some(write) = runtime.writes.get_mut(&write_id) {
                write.completion.flushed = match &result {
                    Ok(()) => PointState::Complete,
                    Err(_) => PointState::Failed,
                };
            }
            if let Err(StorageError::WriteFailed(reason)) = result {
                failure = Some(reason);
            }
        }
        let in_flight: Vec<WorkTerminal> = runtime
            .in_flight
            .iter()
            .filter_map(|work| work.terminal.clone())
            .collect();
        let outcome = match failure {
            Some(reason) => CloseOutcome::Failed { reason },
            None => CloseOutcome::Succeeded,
        };
        runtime.closed = true;
        runtime.closing = false;
        if runtime.config.durable {
            let _ = self.ownership.release_writer(&self.id, self.writer);
        }
        Ok(CloseResult { outcome, in_flight })
    }
}

struct Runtime {
    store: Arc<StoreInner>,
    id: SessionId,
    writer: WriterToken,
    record: Arc<dyn SessionRecordStorage>,
    projection: Arc<dyn SessionProjectionStorage>,
    lifecycle: Arc<dyn SessionLifecycleStorage>,
    ownership: Arc<dyn SessionOwnershipStorage>,
}

impl RuntimeOps for Runtime {
    fn session_id(&self) -> SessionId {
        self.id.clone()
    }

    fn projection(&self) -> Result<ModelProjection, SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        let items = if runtime.config.durable {
            let data = self
                .projection
                .read_projection(&self.id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
                .unwrap_or(ProjectionData {
                    items: Vec::new(),
                    mapping: Some(Vec::new()),
                });
            data.items
        } else {
            runtime.memory_projection.items.clone()
        };
        Ok(ModelProjection {
            scope: ViewScope::ModelRequest,
            items: items.iter().map(|text| ProjectionItem::new(text)).collect(),
        })
    }

    fn append_fact(&self, fact: NewFact) -> Result<WriteReceipt, WriteError> {
        let mut state = self.store.state.lock().unwrap();
        append_fact_locked(
            &mut state,
            self.record.as_ref(),
            &self.id,
            self.writer,
            fact,
        )
    }

    fn begin_response(&self) -> ResponseDraft {
        ResponseDraft::new(Arc::new(ResponseOps {
            store: self.store.clone(),
            id: self.id.clone(),
            writer: self.writer,
            record: self.record.clone(),
        }))
    }

    fn begin_work(&self) -> WorkHandle {
        let mut state = self.store.state.lock().unwrap();
        let work_id = state.next_work;
        state.next_work += 1;
        if let Some(runtime) = state.sessions.get_mut(&self.id) {
            runtime.in_flight.push(InFlight {
                id: work_id,
                terminal: None,
            });
        }
        WorkHandle::new(Arc::new(WorkOpsImpl {
            store: self.store.clone(),
            id: self.id.clone(),
            writer: self.writer,
            work_id,
            record: self.record.clone(),
            lifecycle: self.lifecycle.clone(),
        }))
    }

    fn release(&self) -> Result<(), SessionError> {
        let state = self.store.state.lock().unwrap();
        let runtime = state
            .sessions
            .get(&self.id)
            .ok_or(SessionError::Unavailable)?;
        if runtime.config.durable {
            self.ownership
                .release_writer(&self.id, self.writer)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
        }
        Ok(())
    }
}

struct ResponseOps {
    store: Arc<StoreInner>,
    id: SessionId,
    writer: WriterToken,
    record: Arc<dyn SessionRecordStorage>,
}

impl ResponseDraftOps for ResponseOps {
    fn complete(&self, content: &str) -> Result<WriteReceipt, WriteError> {
        let mut state = self.store.state.lock().unwrap();
        append_fact_locked(
            &mut state,
            self.record.as_ref(),
            &self.id,
            self.writer,
            NewFact::new(FactKind::Response, content),
        )
    }

    fn abandon(&self) {}
}

struct WorkOpsImpl {
    store: Arc<StoreInner>,
    id: SessionId,
    writer: WriterToken,
    work_id: u64,
    record: Arc<dyn SessionRecordStorage>,
    lifecycle: Arc<dyn SessionLifecycleStorage>,
}

impl WorkOps for WorkOpsImpl {
    fn finish(&self, terminal: WorkTerminal) -> Result<(), SessionError> {
        let mut state = self.store.state.lock().unwrap();
        if let Some(runtime) = state.sessions.get_mut(&self.id)
            && let Some(work) = runtime.in_flight.iter_mut().find(|w| w.id == self.work_id)
        {
            work.terminal = Some(terminal);
        }
        promote_pending_locked(
            &mut state,
            self.record.as_ref(),
            self.lifecycle.as_ref(),
            &self.id,
            self.writer,
        );
        Ok(())
    }
}

/// 观察与记录方的读取路径只持有读取、投影、元数据与修复四个原子能力 trait，不持有写入或所有权能力。
struct Reader {
    id: SessionId,
    lifecycle: Arc<dyn SessionLifecycleStorage>,
    record: Arc<dyn SessionRecordStorage>,
    projection: Arc<dyn SessionProjectionStorage>,
    repair: Arc<dyn SessionRepairStorage>,
}

impl ReaderOps for Reader {
    fn read_facts(&self) -> Result<FactsRead, SessionError> {
        let read = self
            .record
            .read_durable(&self.id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
        let (facts, issues, prefix_end) = map_records(&read);
        Ok(FactsRead {
            view: FactsView {
                scope: ViewScope::FullFacts,
                facts,
            },
            issues,
            prefix_end,
            modified_file: false,
        })
    }

    fn read_projection(&self) -> Result<ProjectionView, SessionError> {
        let data = self
            .projection
            .read_projection(&self.id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?
            .unwrap_or(ProjectionData {
                items: Vec::new(),
                mapping: Some(Vec::new()),
            });
        Ok(projection_view(&data))
    }

    fn read_pending_inputs(&self) -> Result<PendingInputsView, SessionError> {
        let pending = self
            .lifecycle
            .read_meta(&self.id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?
            .map(|meta| meta.pending_inputs)
            .unwrap_or_default();
        Ok(PendingInputsView {
            scope: ViewScope::PendingInputs,
            inputs: pending,
        })
    }

    fn current_pointer(&self) -> Result<Position, SessionError> {
        let meta = self
            .lifecycle
            .read_meta(&self.id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?
            .ok_or(SessionError::NotFound)?;
        Ok(meta.pointer)
    }

    fn branch_source(&self) -> Result<Option<BranchSource>, SessionError> {
        Ok(self
            .lifecycle
            .read_meta(&self.id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?
            .and_then(|meta| meta.branch_source))
    }

    fn repair(&self, mode: RepairMode) -> Result<RepairResult, SessionError> {
        let outcome = self
            .repair
            .repair(&self.id, mode)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
        Ok(RepairResult {
            modified_file: outcome.modified_file,
            remaining: outcome.remaining.into_iter().map(map_anomaly).collect(),
        })
    }
}

struct Store {
    inner: Arc<StoreInner>,
    lifecycle: Arc<dyn SessionLifecycleStorage>,
    record: Arc<dyn SessionRecordStorage>,
    projection: Arc<dyn SessionProjectionStorage>,
    repair: Arc<dyn SessionRepairStorage>,
    ownership: Arc<dyn SessionOwnershipStorage>,
}

impl StoreOps for Store {
    fn create(&self, config: SessionConfig) -> Result<CreatedSession, SessionError> {
        let mut state = self.inner.state.lock().unwrap();
        let id = loop {
            let candidate = SessionId::parse(&format!(
                "session-{}",
                NEXT_SESSION.fetch_add(1, Ordering::SeqCst)
            ))
            .expect("生成的标识非空");
            if !state.sessions.contains_key(&candidate) {
                break candidate;
            }
        };
        let writer = new_writer();
        if config.durable {
            self.lifecycle
                .create(&id, &SessionMeta::new(), &config)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
        }
        state
            .sessions
            .insert(id.clone(), SessionRuntime::new(writer, config, 0));
        Ok(CreatedSession {
            id: id.clone(),
            handle: SessionHandle::new(Arc::new(Handle {
                store: self.inner.clone(),
                id,
                writer,
                lifecycle: self.lifecycle.clone(),
                record: self.record.clone(),
                projection: self.projection.clone(),
                ownership: self.ownership.clone(),
            })),
        })
    }

    fn select(&self, id: &SessionId) -> Result<SessionHandle, SessionError> {
        let mut state = self.inner.state.lock().unwrap();
        let writer = if let Some(runtime) = state.sessions.get_mut(id) {
            if runtime.closed {
                let writer = new_writer();
                runtime.current_writer = writer;
                runtime.closed = false;
                runtime.closing = false;
                runtime.observed_version = if runtime.config.durable {
                    self.lifecycle
                        .read_meta(id)
                        .ok()
                        .flatten()
                        .map(|meta| meta.version)
                        .unwrap_or(0)
                } else {
                    runtime.memory_version
                };
                writer
            } else {
                runtime.current_writer
            }
        } else {
            let meta = self
                .lifecycle
                .read_meta(id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
                .ok_or(SessionError::NotFound)?;
            let config = read_config_or_err(self.lifecycle.as_ref(), id)?;
            let writer = new_writer();
            let mut runtime = SessionRuntime::new(writer, config, meta.pointer);
            runtime.observed_version = meta.version;
            runtime.pending = meta.pending_inputs.clone();
            state.sessions.insert(id.clone(), runtime);
            writer
        };
        Ok(SessionHandle::new(Arc::new(Handle {
            store: self.inner.clone(),
            id: id.clone(),
            writer,
            lifecycle: self.lifecycle.clone(),
            record: self.record.clone(),
            projection: self.projection.clone(),
            ownership: self.ownership.clone(),
        })))
    }

    fn restore(
        &self,
        id: &SessionId,
        request: RestoreRequest,
    ) -> Result<RestoreReport, SessionError> {
        let mut state = self.inner.state.lock().unwrap();
        let meta = self
            .lifecycle
            .read_meta(id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?
            .ok_or(SessionError::NotFound)?;
        let read = self
            .record
            .read_durable(id)
            .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
        let history = if read
            .anomalies
            .iter()
            .any(|a| matches!(a, StorageAnomaly::VersionIncompatible { .. }))
        {
            ScopeOutcome::Failed(RestoreFailure::HistoryVersionIncompatible)
        } else if read
            .anomalies
            .iter()
            .any(|a| matches!(a, StorageAnomaly::MissingRecord { .. }))
        {
            ScopeOutcome::Failed(RestoreFailure::HistoryMissing)
        } else if read.anomalies.iter().any(|a| {
            matches!(
                a,
                StorageAnomaly::SkippableCorruption { .. } | StorageAnomaly::PartialTail { .. }
            )
        }) {
            ScopeOutcome::Failed(RestoreFailure::HistoryCorrupted)
        } else {
            ScopeOutcome::Completed
        };
        let (config_outcome, restored_config, history_only) = match request.scope {
            // 只恢复历史：句柄按默认内存配置运行，不读取、不报告、不持久化配置。
            RestoreScope::HistoryOnly => {
                (ScopeOutcome::NotRequested, SessionConfig::in_memory(), true)
            }
            RestoreScope::HistoryAndConfig => match self
                .lifecycle
                .read_config(id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
            {
                ConfigRead::Present(config) => (ScopeOutcome::Completed, config, false),
                ConfigRead::Missing => (
                    ScopeOutcome::Failed(RestoreFailure::ConfigMissing),
                    SessionConfig::in_memory(),
                    false,
                ),
                ConfigRead::Corrupted => (
                    ScopeOutcome::Failed(RestoreFailure::ConfigCorrupted),
                    SessionConfig::in_memory(),
                    false,
                ),
                ConfigRead::VersionIncompatible => (
                    ScopeOutcome::Failed(RestoreFailure::ConfigVersionIncompatible),
                    SessionConfig::in_memory(),
                    false,
                ),
            },
        };
        let failed = matches!(history, ScopeOutcome::Failed(_))
            || matches!(config_outcome, ScopeOutcome::Failed(_));
        if failed {
            return Ok(RestoreReport {
                session_id: id.clone(),
                handle: None,
                history,
                config: config_outcome,
                unknown_side_effects: Vec::new(),
            });
        }
        let writer = new_writer();
        let (facts, _, _) = map_records(&read);
        let mut runtime = SessionRuntime::new(writer, restored_config, meta.pointer);
        if history_only {
            // 历史快照留在内存中供读取；不接管存储写者所有权，后续写入不持久化。
            runtime.memory_next_position =
                facts.iter().map(|fact| fact.position).max().unwrap_or(0) + 1;
            runtime.memory_facts = facts.clone();
            runtime.observed_version = 0;
            runtime.memory_version = 0;
        } else {
            let _ = self.ownership.takeover(id, writer);
            runtime.observed_version = meta.version;
            runtime.pending = meta.pending_inputs.clone();
        }
        state.sessions.insert(id.clone(), runtime);
        let unknown_side_effects = facts
            .iter()
            .filter(|fact| fact.kind == FactKind::ExternalCall)
            .map(|fact| SideEffectNote {
                description: fact.content.clone(),
                outcome: SideEffectOutcome::Unknown,
            })
            .collect();
        Ok(RestoreReport {
            session_id: id.clone(),
            handle: Some(SessionHandle::new(Arc::new(Handle {
                store: self.inner.clone(),
                id: id.clone(),
                writer,
                lifecycle: self.lifecycle.clone(),
                record: self.record.clone(),
                projection: self.projection.clone(),
                ownership: self.ownership.clone(),
            }))),
            history,
            config: config_outcome,
            unknown_side_effects,
        })
    }

    fn load_runtime(&self, id: &SessionId) -> Result<RuntimeInstance, SessionError> {
        let mut state = self.inner.state.lock().unwrap();
        let mut writer = new_writer();
        if let Some(runtime) = state.sessions.get_mut(id) {
            if runtime.runtime_loaded {
                runtime.current_writer = writer;
                runtime.closed = false;
                runtime.closing = false;
                if runtime.config.durable {
                    let _ = self.ownership.takeover(id, writer);
                    if let Ok(Some(meta)) = self.lifecycle.read_meta(id) {
                        runtime.observed_version = meta.version;
                    }
                } else {
                    runtime.observed_version = runtime.memory_version;
                }
            } else {
                runtime.runtime_loaded = true;
                writer = runtime.current_writer;
            }
        } else {
            let meta = self
                .lifecycle
                .read_meta(id)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?
                .ok_or(SessionError::NotFound)?;
            let config = read_config_or_err(self.lifecycle.as_ref(), id)?;
            let mut runtime = SessionRuntime::new(writer, config, meta.pointer);
            runtime.observed_version = meta.version;
            runtime.pending = meta.pending_inputs.clone();
            runtime.runtime_loaded = true;
            state.sessions.insert(id.clone(), runtime);
            let _ = self.ownership.takeover(id, writer);
        }
        Ok(RuntimeInstance::new(Arc::new(Runtime {
            store: self.inner.clone(),
            id: id.clone(),
            writer,
            record: self.record.clone(),
            projection: self.projection.clone(),
            lifecycle: self.lifecycle.clone(),
            ownership: self.ownership.clone(),
        })))
    }

    fn apply_projection_change(
        &self,
        id: &SessionId,
        change: ProjectionChange,
    ) -> Result<(), SessionError> {
        let mut state = self.inner.state.lock().unwrap();
        let runtime = state.sessions.get_mut(id).ok_or(SessionError::NotFound)?;
        let data = match change {
            ProjectionChange::Compress { items, provenance } => ProjectionData {
                items: items.into_iter().map(|item| item.text).collect(),
                mapping: map_provenance(provenance),
            },
            ProjectionChange::Replace(items) => ProjectionData {
                items: items.into_iter().map(|item| item.text).collect(),
                mapping: None,
            },
            ProjectionChange::Reset => ProjectionData {
                items: Vec::new(),
                mapping: Some(Vec::new()),
            },
            ProjectionChange::Edit(items) => ProjectionData {
                items: items.into_iter().map(|item| item.text).collect(),
                mapping: None,
            },
            ProjectionChange::Rebuild { items, provenance } => ProjectionData {
                items: items.into_iter().map(|item| item.text).collect(),
                mapping: map_provenance(provenance),
            },
        };
        if runtime.config.durable {
            self.projection
                .write_projection(id, &data)
                .map_err(|err| SessionError::Storage(format!("{err:?}")))?;
        } else {
            runtime.memory_projection = data;
        }
        Ok(())
    }

    fn reader(&self, id: &SessionId) -> SessionReader {
        SessionReader::new(Arc::new(Reader {
            id: id.clone(),
            lifecycle: self.lifecycle.clone(),
            record: self.record.clone(),
            projection: self.projection.clone(),
            repair: self.repair.clone(),
        }))
    }
}

pub fn new_store(storage: Arc<dyn SessionStorage>) -> SessionStore {
    MinimalStore::new(storage)
}
