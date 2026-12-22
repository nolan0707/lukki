//! 存储提供方桩 `StubStorage`：可脚本化的失败、异常与配置状态，仅契约验证用。

use crate::contract::*;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

pub struct StubStorage {
    state: Mutex<StubState>,
}

#[derive(Default)]
struct StubState {
    sessions: HashMap<SessionId, StubSession>,
    projections: HashMap<SessionId, ProjectionData>,
    fail_next_append: bool,
    fail_next_flush: bool,
    fail_next_read: bool,
    durable_override: Option<DurableRead>,
    config_override: Option<ConfigRead>,
    repair_remaining: Vec<StorageAnomaly>,
}

struct StubSession {
    meta: SessionMeta,
    config: SessionConfig,
    accepted: Vec<StoredRecord>,
    flushed: Vec<StoredRecord>,
    next_position: Position,
}

impl StubStorage {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(StubState::default()),
        }
    }

    pub fn fail_next_append(&self) {
        self.state.lock().unwrap().fail_next_append = true;
    }

    pub fn fail_next_flush(&self) {
        self.state.lock().unwrap().fail_next_flush = true;
    }

    /// 下一次读取（元数据、事实、投影或修复）返回 `StorageError::ReadFailed`。
    pub fn fail_next_read(&self) {
        self.state.lock().unwrap().fail_next_read = true;
    }

    fn take_read_failure(state: &mut StubState) -> Result<(), StorageError> {
        if state.fail_next_read {
            state.fail_next_read = false;
            Err(StorageError::ReadFailed("存储读取失败".into()))
        } else {
            Ok(())
        }
    }

    /// 让后续持久读取返回给定内容与异常（F04、F05 用例构造损坏、缺失、版本不兼容与未知事件）。
    pub fn set_durable_read(&self, read: DurableRead) {
        self.state.lock().unwrap().durable_override = Some(read);
    }

    pub fn clear_durable_override(&self) {
        self.state.lock().unwrap().durable_override = None;
    }

    pub fn set_config_read(&self, read: ConfigRead) {
        self.state.lock().unwrap().config_override = Some(read);
    }

    pub fn set_repair_remaining(&self, anomalies: Vec<StorageAnomaly>) {
        self.state.lock().unwrap().repair_remaining = anomalies;
    }

    pub fn flushed_records(&self, id: &SessionId) -> Vec<StoredRecord> {
        self.state
            .lock()
            .unwrap()
            .sessions
            .get(id)
            .map(|session| session.flushed.clone())
            .unwrap_or_default()
    }
}

impl Default for StubStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionLifecycleStorage for StubStorage {
    fn create(
        &self,
        id: &SessionId,
        meta: &SessionMeta,
        config: &SessionConfig,
    ) -> Result<(), StorageError> {
        let mut state = self.state.lock().unwrap();
        state.sessions.insert(
            id.clone(),
            StubSession {
                meta: meta.clone(),
                config: config.clone(),
                accepted: Vec::new(),
                flushed: Vec::new(),
                next_position: 1,
            },
        );
        Ok(())
    }

    fn read_meta(&self, id: &SessionId) -> Result<Option<SessionMeta>, StorageError> {
        let mut state = self.state.lock().unwrap();
        Self::take_read_failure(&mut state)?;
        Ok(state.sessions.get(id).map(|session| session.meta.clone()))
    }

    fn write_meta(&self, id: &SessionId, meta: &SessionMeta) -> Result<(), StorageError> {
        let mut state = self.state.lock().unwrap();
        if let Some(session) = state.sessions.get_mut(id) {
            session.meta = meta.clone();
            Ok(())
        } else {
            Err(StorageError::WriteFailed("会话不存在".into()))
        }
    }

    fn read_config(&self, id: &SessionId) -> Result<ConfigRead, StorageError> {
        let mut state = self.state.lock().unwrap();
        Self::take_read_failure(&mut state)?;
        if let Some(read) = &state.config_override {
            return Ok(read.clone());
        }
        Ok(match state.sessions.get(id) {
            Some(session) => ConfigRead::Present(session.config.clone()),
            None => ConfigRead::Missing,
        })
    }

    fn write_config(&self, id: &SessionId, config: &SessionConfig) -> Result<(), StorageError> {
        let mut state = self.state.lock().unwrap();
        if let Some(session) = state.sessions.get_mut(id) {
            session.config = config.clone();
            Ok(())
        } else {
            Err(StorageError::WriteFailed("会话不存在".into()))
        }
    }
}

impl SessionRecordStorage for StubStorage {
    fn append(
        &self,
        id: &SessionId,
        request: &AppendRequest,
    ) -> Result<AppendReceipt, StorageError> {
        let mut state = self.state.lock().unwrap();
        if state.fail_next_append {
            state.fail_next_append = false;
            return Err(StorageError::WriteFailed("存储拒绝写入".into()));
        }
        let Some(session) = state.sessions.get_mut(id) else {
            return Err(StorageError::WriteFailed("会话不存在".into()));
        };
        if let Some(owner) = session.meta.owner {
            if owner != request.writer {
                return Err(StorageError::OwnershipConflict);
            }
        } else {
            session.meta.owner = Some(request.writer);
        }
        if let Some(expected) = request.expected_version
            && expected != session.meta.version
        {
            return Err(StorageError::OwnershipConflict);
        }
        let mut positions = Vec::new();
        for record in &request.records {
            let position = session.next_position;
            session.next_position += 1;
            positions.push(position);
            session.accepted.push(StoredRecord {
                position,
                type_tag: record.type_tag.clone(),
                content: record.content.clone(),
            });
        }
        session.meta.version += 1;
        let version = session.meta.version;
        if let Some(last) = positions.last() {
            session.meta.pointer = *last;
        }
        Ok(AppendReceipt { version, positions })
    }

    fn flush(&self, id: &SessionId, receipt: &AppendReceipt) -> Result<(), StorageError> {
        let mut state = self.state.lock().unwrap();
        if state.fail_next_flush {
            state.fail_next_flush = false;
            return Err(StorageError::WriteFailed("刷写失败".into()));
        }
        let Some(session) = state.sessions.get_mut(id) else {
            return Err(StorageError::WriteFailed("会话不存在".into()));
        };
        let positions: HashSet<Position> = receipt.positions.iter().copied().collect();
        let mut kept = Vec::new();
        for record in session.accepted.drain(..) {
            if positions.contains(&record.position) {
                session.flushed.push(record);
            } else {
                kept.push(record);
            }
        }
        session.accepted = kept;
        Ok(())
    }

    fn read_durable(&self, id: &SessionId) -> Result<DurableRead, StorageError> {
        let mut state = self.state.lock().unwrap();
        Self::take_read_failure(&mut state)?;
        if let Some(read) = &state.durable_override {
            return Ok(read.clone());
        }
        Ok(match state.sessions.get(id) {
            Some(session) => DurableRead {
                records: session.flushed.clone(),
                anomalies: Vec::new(),
            },
            None => DurableRead {
                records: Vec::new(),
                anomalies: Vec::new(),
            },
        })
    }
}

impl SessionProjectionStorage for StubStorage {
    fn read_projection(&self, id: &SessionId) -> Result<Option<ProjectionData>, StorageError> {
        let mut state = self.state.lock().unwrap();
        Self::take_read_failure(&mut state)?;
        Ok(state.projections.get(id).cloned())
    }

    fn write_projection(&self, id: &SessionId, data: &ProjectionData) -> Result<(), StorageError> {
        self.state
            .lock()
            .unwrap()
            .projections
            .insert(id.clone(), data.clone());
        Ok(())
    }
}

impl SessionRepairStorage for StubStorage {
    fn repair(&self, _id: &SessionId, mode: RepairMode) -> Result<RepairOutcome, StorageError> {
        let mut state = self.state.lock().unwrap();
        Self::take_read_failure(&mut state)?;
        let modified_file = matches!(mode, RepairMode::InPlace);
        Ok(RepairOutcome {
            modified_file,
            remaining: state.repair_remaining.clone(),
        })
    }
}

impl SessionOwnershipStorage for StubStorage {
    fn takeover(&self, id: &SessionId, new_writer: WriterToken) -> Result<(), StorageError> {
        let mut state = self.state.lock().unwrap();
        if let Some(session) = state.sessions.get_mut(id) {
            session.meta.owner = Some(new_writer);
        }
        Ok(())
    }

    fn release_writer(&self, id: &SessionId, writer: WriterToken) -> Result<(), StorageError> {
        let mut state = self.state.lock().unwrap();
        if let Some(session) = state.sessions.get_mut(id)
            && session.meta.owner == Some(writer)
        {
            session.meta.owner = None;
        }
        Ok(())
    }
}
