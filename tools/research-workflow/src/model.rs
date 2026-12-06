use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;
pub const SUPPORTED_WORKFLOW_VERSIONS: [u32; 1] = [1];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    #[serde(rename = "待确认")]
    PendingConfirmation,
    #[serde(rename = "调研中")]
    Researching,
    #[serde(rename = "调研审查")]
    ResearchReview,
    #[serde(rename = "方案中")]
    Designing,
    #[serde(rename = "方案确认")]
    DesignConfirmed,
    #[serde(rename = "验证中")]
    Validating,
    #[serde(rename = "实现中")]
    Implementing,
    #[serde(rename = "已稳定")]
    Stable,
    #[serde(rename = "暂停")]
    Paused,
    #[serde(rename = "不采用")]
    Abandoned,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingConfirmation => "待确认",
            Self::Researching => "调研中",
            Self::ResearchReview => "调研审查",
            Self::Designing => "方案中",
            Self::DesignConfirmed => "方案确认",
            Self::Validating => "验证中",
            Self::Implementing => "实现中",
            Self::Stable => "已稳定",
            Self::Paused => "暂停",
            Self::Abandoned => "不采用",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Stable | Self::Abandoned)
    }
}

impl Display for Phase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub topic: Option<String>,
    pub path: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub message: String,
    pub remediation: String,
}

impl Diagnostic {
    pub fn new(
        code: impl Into<String>,
        topic: Option<&str>,
        path: Option<&str>,
        line: Option<usize>,
        message: impl Into<String>,
        remediation: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            topic: topic.map(str::to_owned),
            path: path.map(str::to_owned),
            line,
            column: line.map(|_| 1),
            message: message.into(),
            remediation: remediation.into(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObjectVersions {
    #[serde(flatten)]
    pub values: BTreeMap<String, String>,
}

impl ObjectVersions {
    pub fn insert(&mut self, name: &str, hash: Option<String>) {
        if let Some(hash) = hash {
            self.values.insert(name.to_owned(), hash);
        }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliOutput {
    pub schema_version: u32,
    pub workflow_version: Option<u32>,
    pub workflow_sha256: Option<String>,
    pub supported_workflow_versions: Vec<u32>,
    pub topic: Option<String>,
    pub command: String,
    pub result: String,
    pub phase: Option<Phase>,
    pub revision: Option<u64>,
    pub object_versions: ObjectVersions,
    pub diagnostics: Vec<Diagnostic>,
    pub allowed_next: Vec<String>,
    pub projection_stale: bool,
}

impl CliOutput {
    pub fn failure(command: &str, diagnostic: Diagnostic) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            workflow_version: None,
            workflow_sha256: None,
            supported_workflow_versions: SUPPORTED_WORKFLOW_VERSIONS.to_vec(),
            topic: None,
            command: command.to_owned(),
            result: "check_failed".to_owned(),
            phase: None,
            revision: None,
            object_versions: ObjectVersions::default(),
            diagnostics: vec![diagnostic],
            allowed_next: Vec::new(),
            projection_stale: false,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self.result.as_str() {
            "passed" | "accepted" | "projection_stale" => 0,
            "violations" | "rejected" => 1,
            _ => 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub schema_version: u32,
    pub workflow_version: u32,
    pub topic: String,
    pub phase: Phase,
    pub revision: u64,
    pub resume_phase: Option<Phase>,
    pub records: Vec<Record>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub sequence: u64,
    pub event_id: String,
    pub event_type: String,
    pub workflow_version: u32,
    pub workflow_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_workflow_version: Option<u32>,
    pub actor: String,
    pub expected_revision: u64,
    #[serde(default)]
    pub result_revision: u64,
    pub from_phase: Option<Phase>,
    pub requested_phase: Option<Phase>,
    pub object_versions: ObjectVersions,
    pub input_manifest: Vec<FileHash>,
    pub rule_results: Vec<RuleResult>,
    pub confirmation: Option<Confirmation>,
    pub decision: String,
    pub reason_codes: Vec<String>,
    #[serde(default)]
    pub details: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub request_sha256: String,
    #[serde(default)]
    pub projection_stale: bool,
    pub recorded_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileHash {
    pub path: String,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleResult {
    pub rule_id: String,
    pub rule_version: u32,
    pub manifest_sha256: String,
    pub status: String,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Confirmation {
    pub kind: String,
    pub submitted_by: String,
    pub object_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourcesFile {
    pub schema_version: u32,
    pub topic: String,
    #[serde(default)]
    pub sources: Vec<SourceRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRecord {
    pub source_id: String,
    #[serde(default)]
    pub case_path: Option<String>,
    pub coverage: String,
    #[serde(default)]
    pub material_types: Vec<String>,
    #[serde(default)]
    pub commit: Option<String>,
    #[serde(default)]
    pub tree_paths: Vec<String>,
    #[serde(default)]
    pub catalog_url: Option<String>,
    #[serde(default)]
    pub catalog_read_at: Option<String>,
    #[serde(default)]
    pub selection_reason: Option<String>,
    #[serde(default)]
    pub candidates: Vec<Candidate>,
    #[serde(default)]
    pub gaps: Vec<SourceGap>,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub locator: String,
    pub disposition: String,
    #[serde(default)]
    pub reading_ref: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceGap {
    pub evidence: String,
    #[serde(default)]
    pub questions: Vec<String>,
    pub required_condition: String,
}

#[derive(Debug, Clone)]
pub struct Spec {
    pub version: u32,
    pub sha256: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct ToolError {
    pub message: String,
}

impl ToolError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for ToolError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ToolError {}

impl From<std::io::Error> for ToolError {
    fn from(error: std::io::Error) -> Self {
        Self::new(error.to_string())
    }
}

impl From<serde_json::Error> for ToolError {
    fn from(error: serde_json::Error) -> Self {
        Self::new(error.to_string())
    }
}
