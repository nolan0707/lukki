use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::model::{SCHEMA_VERSION, State, WORKFLOW_VERSION};

pub fn now_iso() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    format!("{seconds}")
}

pub fn topic_dir(root: &Path, topic: &str) -> PathBuf {
    root.join("docs/topics").join(topic)
}

pub fn state_dir(root: &Path, topic: &str) -> PathBuf {
    topic_dir(root, topic).join("state")
}

pub fn state_path(root: &Path, topic: &str) -> PathBuf {
    state_dir(root, topic).join("state.json")
}

pub fn status_path(root: &Path, topic: &str) -> PathBuf {
    state_dir(root, topic).join("STATUS.md")
}

pub fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| format!("无法读取 {}：{error}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    let mut text = String::with_capacity(digest.len() * 2);
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    Ok(text)
}

pub fn read_state(root: &Path, topic: &str) -> Result<State, String> {
    let state = read_state_any_workflow_version(root, topic)?;
    if state.workflow_version != WORKFLOW_VERSION {
        return Err(format!(
            "状态文件 workflow_version 为 {}，当前规范版本为 {WORKFLOW_VERSION}；用 migrate 迁移后再操作",
            state.workflow_version
        ));
    }
    Ok(state)
}

/// 读取状态但不要求规范版本一致，只供 `migrate` 使用。
pub fn read_state_any_workflow_version(root: &Path, topic: &str) -> Result<State, String> {
    let path = state_path(root, topic);
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("无法读取状态文件 {}：{error}", path.display()))?;
    let state: State =
        serde_json::from_str(&text).map_err(|error| format!("状态文件无法解析：{error}"))?;
    if state.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "状态文件 schema_version 为 {}，当前支持 {SCHEMA_VERSION}",
            state.schema_version
        ));
    }
    if state.topic != topic {
        return Err(format!(
            "状态文件专题为 {}，与请求 {topic} 不一致",
            state.topic
        ));
    }
    Ok(state)
}

pub fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("路径没有父目录：{}", path.display()))?;
    fs::create_dir_all(parent).map_err(|error| format!("无法创建目录：{error}"))?;
    let temp = parent.join(format!(
        ".{}.tmp",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("state")
    ));
    {
        let mut file =
            fs::File::create(&temp).map_err(|error| format!("无法写入临时文件：{error}"))?;
        file.write_all(content.as_bytes())
            .map_err(|error| format!("无法写入临时文件：{error}"))?;
        file.sync_all()
            .map_err(|error| format!("无法同步临时文件：{error}"))?;
    }
    fs::rename(&temp, path).map_err(|error| format!("无法原子替换 {}：{error}", path.display()))
}

pub fn save_state(root: &Path, state: &State) -> Result<(), String> {
    let path = state_path(root, &state.topic);
    let text = serde_json::to_string_pretty(state).map_err(|error| error.to_string())?;
    write_atomic(&path, &format!("{text}\n"))
}

pub fn discover_root(start: &Path) -> Result<PathBuf, String> {
    let mut current = start.to_path_buf();
    loop {
        if current.join("Cargo.toml").is_file() && current.join("docs/WORKFLOW.md").is_file() {
            return Ok(current);
        }
        if !current.pop() {
            return Err("未找到包含 Cargo.toml 和 docs/WORKFLOW.md 的仓库根目录".to_owned());
        }
    }
}

pub fn validate_topic_id(topic: &str) -> bool {
    !topic.is_empty()
        && topic.chars().all(|character| {
            character.is_ascii_uppercase() || character.is_ascii_digit() || character == '-'
        })
}
