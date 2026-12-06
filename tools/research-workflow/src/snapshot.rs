use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

use crate::model::{
    FileHash, ObjectVersions, SCHEMA_VERSION, SUPPORTED_WORKFLOW_VERSIONS, SourcesFile, Spec,
    ToolError,
};

#[derive(Debug, Clone)]
pub struct FileData {
    pub bytes: Vec<u8>,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub root: PathBuf,
    pub files: BTreeMap<String, Option<FileData>>,
    pub listed_files: BTreeSet<String>,
}

impl Snapshot {
    pub fn capture(
        root: &Path,
        paths: impl IntoIterator<Item = String>,
    ) -> Result<Self, ToolError> {
        let mut files = BTreeMap::new();
        for path in paths {
            let absolute = root.join(&path);
            let data = match fs::read(&absolute) {
                Ok(bytes) => {
                    let sha256 = hash_bytes(&bytes);
                    Some(FileData { bytes, sha256 })
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => {
                    return Err(ToolError::new(format!(
                        "无法读取 {}：{error}",
                        absolute.display()
                    )));
                }
            };
            files.insert(path, data);
        }
        Ok(Self {
            root: root.to_path_buf(),
            files,
            listed_files: BTreeSet::new(),
        })
    }

    pub fn contains(&self, path: &str) -> bool {
        self.files.get(path).is_some_and(Option::is_some)
    }

    pub fn bytes(&self, path: &str) -> Option<&[u8]> {
        self.files
            .get(path)?
            .as_ref()
            .map(|data| data.bytes.as_slice())
    }

    pub fn text(&self, path: &str) -> Option<Result<&str, std::str::Utf8Error>> {
        self.bytes(path).map(std::str::from_utf8)
    }

    pub fn hash(&self, path: &str) -> Option<String> {
        self.files
            .get(path)?
            .as_ref()
            .map(|data| data.sha256.clone())
    }

    pub fn manifest(&self, paths: impl IntoIterator<Item = String>) -> Vec<FileHash> {
        paths
            .into_iter()
            .map(|path| FileHash {
                sha256: self.hash(&path),
                path,
            })
            .collect()
    }

    pub fn all_manifest(&self) -> Vec<FileHash> {
        self.manifest(self.files.keys().cloned().collect::<Vec<_>>())
    }

    pub fn unchanged(&self) -> Result<bool, ToolError> {
        for (path, previous) in &self.files {
            let current = match fs::read(self.root.join(path)) {
                Ok(bytes) => Some(hash_bytes(&bytes)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => return Err(ToolError::new(error.to_string())),
            };
            let previous_hash = previous.as_ref().map(|data| data.sha256.as_str());
            if current.as_deref() != previous_hash {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn object_versions(&self, topic: &str, include_research: bool) -> ObjectVersions {
        let mut versions = ObjectVersions::default();
        let plan = plan_path(topic);
        versions.insert("plan_sha256", self.hash(&plan));
        if include_research {
            let paths = research_object_paths(topic, self);
            let manifest = self.manifest(paths);
            versions.insert("research_sha256", Some(hash_manifest(&manifest)));
        }
        versions
    }
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    hex_lower(&Sha256::digest(bytes))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

pub fn hash_manifest(manifest: &[FileHash]) -> String {
    let mut sorted = manifest.to_vec();
    sorted.sort_by(|left, right| left.path.cmp(&right.path));
    let mut hasher = Sha256::new();
    for entry in sorted {
        update_len_prefixed(&mut hasher, entry.path.as_bytes());
        match entry.sha256 {
            Some(hash) => {
                hasher.update([1]);
                update_len_prefixed(&mut hasher, hash.as_bytes());
            }
            None => hasher.update([0]),
        }
    }
    hex_lower(&hasher.finalize())
}

fn update_len_prefixed(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
}

pub fn discover_root(start: &Path) -> Result<PathBuf, ToolError> {
    let start = if start.is_absolute() {
        start.to_path_buf()
    } else {
        std::env::current_dir()?.join(start)
    };
    for candidate in start.ancestors() {
        if candidate.join("Cargo.toml").is_file() && candidate.join("docs/WORKFLOW.md").is_file() {
            return Ok(candidate.to_path_buf());
        }
    }
    Err(ToolError::new(format!(
        "无法从 {} 向上找到包含 Cargo.toml 和 docs/WORKFLOW.md 的仓库根目录",
        start.display()
    )))
}

pub fn normalize_path(root: &Path, path: &Path) -> Result<PathBuf, ToolError> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let mut normalized = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(ToolError::new("路径越过文件系统根目录"));
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    if !normalized.starts_with(root) {
        return Err(ToolError::new(format!(
            "路径 {} 不在仓库 {} 内",
            normalized.display(),
            root.display()
        )));
    }
    Ok(normalized)
}

pub fn relative_path(root: &Path, path: &Path) -> Result<String, ToolError> {
    let normalized = normalize_path(root, path)?;
    let relative = normalized
        .strip_prefix(root)
        .map_err(|_| ToolError::new("规范化路径不在仓库根目录内"))?;
    let value = relative
        .to_str()
        .ok_or_else(|| ToolError::new("路径不是有效 UTF-8"))?;
    Ok(value.replace('\\', "/"))
}

pub fn topic_dir(topic: &str) -> String {
    format!("docs/topics/{topic}")
}

pub fn plan_path(topic: &str) -> String {
    format!("{}/00-research-plan.md", topic_dir(topic))
}

pub fn research_path(topic: &str) -> String {
    format!("{}/01-research.md", topic_dir(topic))
}

pub fn sources_path(topic: &str) -> String {
    format!("{}/control/sources.json", topic_dir(topic))
}

pub fn state_path(topic: &str) -> String {
    format!("{}/control/state.json", topic_dir(topic))
}

pub fn status_path(topic: &str) -> String {
    format!("{}/control/STATUS.md", topic_dir(topic))
}

pub fn spec_path() -> String {
    "docs/WORKFLOW.md".to_owned()
}

pub fn global_source_index_path() -> String {
    "docs/research/sources.md".to_owned()
}

pub fn read_spec(root: &Path) -> Result<Spec, ToolError> {
    let path = spec_path();
    let bytes = fs::read(root.join(&path))
        .map_err(|error| ToolError::new(format!("WORKFLOW_SPEC_INVALID：无法读取规范：{error}")))?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| ToolError::new("WORKFLOW_SPEC_INVALID：规范不是有效 UTF-8"))?;
    let version_line = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("规范版本："))
        .ok_or_else(|| ToolError::new("WORKFLOW_SPEC_INVALID：缺少规范版本字段"))?;
    let version = version_line
        .trim()
        .parse::<u32>()
        .map_err(|_| ToolError::new("WORKFLOW_SPEC_INVALID：规范版本不是非负整数"))?;
    Ok(Spec {
        version,
        sha256: hash_bytes(&bytes),
        path,
    })
}

pub fn ensure_supported_spec(spec: &Spec) -> Result<(), ToolError> {
    if SUPPORTED_WORKFLOW_VERSIONS.contains(&spec.version) {
        Ok(())
    } else {
        Err(ToolError::new(format!(
            "WORKFLOW_VERSION_UNSUPPORTED：工具不支持规范版本 {}",
            spec.version
        )))
    }
}

pub fn project_file_paths(root: &Path) -> Result<Vec<String>, ToolError> {
    let output = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(root)
        .output()
        .map_err(|error| ToolError::new(format!("无法执行 Git 文件清单：{error}")))?;
    if !output.status.success() {
        return Err(ToolError::new(format!(
            "Git 文件清单失败：{}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| ToolError::new("Git 文件清单不是有效 UTF-8"))?;
    let mut paths = BTreeSet::new();
    for line in text.lines() {
        let path = line.trim();
        if path.is_empty() || is_excluded(path) {
            continue;
        }
        paths.insert(path.to_owned());
    }
    Ok(paths.into_iter().collect())
}

pub fn project_markdown_paths(root: &Path) -> Result<Vec<String>, ToolError> {
    Ok(project_file_paths(root)?
        .into_iter()
        .filter(|path| path.ends_with(".md"))
        .collect())
}

pub fn is_excluded(path: &str) -> bool {
    ["external/", ".obsidian/", "target/", ".git/"]
        .iter()
        .any(|prefix| path.starts_with(prefix))
}

pub fn parse_sources(snapshot: &Snapshot, topic: &str) -> Result<SourcesFile, serde_json::Error> {
    let path = sources_path(topic);
    let bytes = snapshot.bytes(&path).unwrap_or_default();
    serde_json::from_slice(bytes)
}

pub fn research_object_paths(topic: &str, snapshot: &Snapshot) -> Vec<String> {
    let mut paths = BTreeSet::from([plan_path(topic), research_path(topic), sources_path(topic)]);
    if let Ok(sources) = parse_sources(snapshot, topic) {
        for source in sources.sources {
            if let Some(case_path) = source.case_path
                && let Ok(path) = resolve_topic_relative(topic, &case_path)
            {
                paths.insert(path);
            }
        }
    }
    paths.into_iter().collect()
}

pub fn capture_for_topic(root: &Path, topic: &str) -> Result<Snapshot, ToolError> {
    let mut paths = BTreeSet::from([
        spec_path(),
        plan_path(topic),
        research_path(topic),
        sources_path(topic),
        global_source_index_path(),
    ]);
    let listed_files = project_file_paths(root)?
        .into_iter()
        .collect::<BTreeSet<_>>();
    paths.extend(listed_files.iter().cloned());
    let provisional = Snapshot::capture(root, paths.clone())?;
    paths.extend(research_object_paths(topic, &provisional));
    let mut snapshot = Snapshot::capture(root, paths)?;
    snapshot.listed_files = listed_files;
    Ok(snapshot)
}

pub fn resolve_topic_relative(topic: &str, path: &str) -> Result<String, ToolError> {
    let root = Path::new("/");
    let absolute = root.join(topic_dir(topic)).join(path);
    let normalized = normalize_path(root, &absolute)?;
    relative_path(root, &normalized)
}

pub fn validate_state_schema(state: &crate::model::State) -> Result<(), ToolError> {
    if state.schema_version != SCHEMA_VERSION {
        return Err(ToolError::new(format!(
            "不支持的状态 schema_version {}",
            state.schema_version
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_hash_covers_missing_and_path_boundaries() {
        let present = FileHash {
            path: "a".to_owned(),
            sha256: Some(hash_bytes(b"x")),
        };
        let missing = FileHash {
            path: "b".to_owned(),
            sha256: None,
        };
        assert_eq!(
            hash_manifest(&[missing.clone(), present.clone()]),
            hash_manifest(&[present, missing.clone()])
        );
        assert_ne!(
            hash_manifest(std::slice::from_ref(&missing)),
            hash_manifest(&[FileHash {
                path: "c".to_owned(),
                sha256: None
            }])
        );
    }

    #[test]
    fn topic_relative_paths_cannot_escape_repository() {
        assert_eq!(
            resolve_topic_relative("TEST-001", "../../research/example.md").unwrap(),
            "docs/research/example.md"
        );
        assert_eq!(
            resolve_topic_relative("TEST-001", "../../../outside.md").unwrap(),
            "outside.md"
        );
        assert!(resolve_topic_relative("TEST-001", "../../../../outside.md").is_err());
    }
}
