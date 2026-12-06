use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::model::{State, ToolError};
use crate::snapshot::{hash_bytes, state_path, topic_dir};

pub struct TopicLock {
    file: File,
    pub control_dir: PathBuf,
}

impl TopicLock {
    pub fn acquire(root: &Path, topic: &str) -> Result<Self, ToolError> {
        let control_dir = root.join(topic_dir(topic)).join("control");
        fs::create_dir_all(&control_dir)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(control_dir.join(".lock"))?;
        file.lock()?;
        Ok(Self { file, control_dir })
    }
}

impl Drop for TopicLock {
    fn drop(&mut self) {
        let _ = File::unlock(&self.file);
    }
}

pub fn read_state(root: &Path, topic: &str) -> Result<State, ToolError> {
    let path = root.join(state_path(topic));
    let bytes = fs::read(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ToolError::new(format!("STATE_NOT_FOUND：Topic {topic} 尚未初始化"))
        } else {
            ToolError::new(format!("无法读取 Topic 状态：{error}"))
        }
    })?;
    let state: State = serde_json::from_slice(&bytes)
        .map_err(|error| ToolError::new(format!("Topic 状态不是有效 JSON：{error}")))?;
    crate::snapshot::validate_state_schema(&state)?;
    if state.topic != topic {
        return Err(ToolError::new(format!(
            "状态 Topic {} 与请求 {topic} 不一致",
            state.topic
        )));
    }
    Ok(state)
}

pub fn write_state(root: &Path, state: &State) -> Result<(), ToolError> {
    let mut bytes = serde_json::to_vec_pretty(state)?;
    bytes.push(b'\n');
    atomic_write(root, &state_path(&state.topic), &bytes)
}

pub fn atomic_write(root: &Path, relative_path: &str, bytes: &[u8]) -> Result<(), ToolError> {
    let target = root.join(relative_path);
    let parent = target
        .parent()
        .ok_or_else(|| ToolError::new("写入目标没有父目录"))?;
    fs::create_dir_all(parent)?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| ToolError::new(error.to_string()))?
        .as_nanos();
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| ToolError::new("写入目标文件名不是有效 UTF-8"))?;
    let temporary = parent.join(format!(".{file_name}.{}.{nonce}.tmp", std::process::id()));
    let result = (|| -> Result<(), ToolError> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, &target)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub fn request_hash<T: Serialize>(request: &T) -> Result<String, ToolError> {
    Ok(hash_bytes(&serde_json::to_vec(request)?))
}

pub fn now_rfc3339() -> Result<String, ToolError> {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|error| ToolError::new(format!("无法格式化时间：{error}")))
}

pub fn content_sha256<T: Serialize>(value: &T) -> Result<String, ToolError> {
    let bytes = serde_json::to_vec(value)?;
    Ok(hash_bytes(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_replaces_complete_content() {
        let directory = tempfile::tempdir().unwrap();
        atomic_write(directory.path(), "control/state.json", b"first").unwrap();
        atomic_write(directory.path(), "control/state.json", b"second").unwrap();
        assert_eq!(
            fs::read(directory.path().join("control/state.json")).unwrap(),
            b"second"
        );
        assert!(
            fs::read_dir(directory.path().join("control"))
                .unwrap()
                .all(|entry| {
                    !entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .ends_with(".tmp")
                })
        );
    }
}
