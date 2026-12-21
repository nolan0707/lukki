use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 2;
pub const WORKFLOW_VERSION: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Phase {
    #[serde(rename = "方向中")]
    Direction,
    #[serde(rename = "取证中")]
    Evidence,
    #[serde(rename = "问题校准")]
    Questions,
    #[serde(rename = "综合中")]
    Synthesis,
    #[serde(rename = "证伪审查")]
    Review,
    #[serde(rename = "需求基线")]
    Requirements,
    #[serde(rename = "方案设计中")]
    Designing,
    #[serde(rename = "验证中")]
    Validating,
    #[serde(rename = "实现中")]
    Implementing,
    #[serde(rename = "交付验收")]
    Acceptance,
    #[serde(rename = "已稳定")]
    Stable,
    #[serde(rename = "暂停")]
    Paused,
    #[serde(rename = "不采用")]
    Abandoned,
}

impl Phase {
    pub const FULL: [Phase; 11] = [
        Self::Direction,
        Self::Evidence,
        Self::Questions,
        Self::Synthesis,
        Self::Review,
        Self::Requirements,
        Self::Designing,
        Self::Validating,
        Self::Implementing,
        Self::Acceptance,
        Self::Stable,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Direction => "方向中",
            Self::Evidence => "取证中",
            Self::Questions => "问题校准",
            Self::Synthesis => "综合中",
            Self::Review => "证伪审查",
            Self::Requirements => "需求基线",
            Self::Designing => "方案设计中",
            Self::Validating => "验证中",
            Self::Implementing => "实现中",
            Self::Acceptance => "交付验收",
            Self::Stable => "已稳定",
            Self::Paused => "暂停",
            Self::Abandoned => "不采用",
        }
    }

    pub fn artifact_file(self) -> Option<&'static str> {
        match self {
            Self::Direction => Some("direction.md"),
            Self::Evidence => Some("evidence.md"),
            Self::Questions => Some("questions.md"),
            Self::Synthesis => Some("synthesis.md"),
            Self::Review => Some("review.md"),
            Self::Requirements => Some("requirements.md"),
            Self::Designing => Some("design.md"),
            Self::Validating => Some("validation.md"),
            Self::Implementing => None,
            Self::Acceptance => Some("delivery.md"),
            Self::Stable | Self::Paused | Self::Abandoned => None,
        }
    }

    pub fn next(self) -> Option<Phase> {
        let index = Self::FULL.iter().position(|phase| *phase == self)?;
        Self::FULL.get(index + 1).copied()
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    #[serde(rename = "方向")]
    Direction,
    #[serde(rename = "需求基线")]
    Requirements,
    #[serde(rename = "设计")]
    Design,
    #[serde(rename = "交付")]
    Delivery,
}

impl Decision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Direction => "方向",
            Self::Requirements => "需求基线",
            Self::Design => "设计",
            Self::Delivery => "交付",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Blocking,
    Advisory,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub topic: Option<String>,
    pub path: Option<String>,
    pub line: Option<usize>,
    pub message: String,
    pub remediation: String,
}

impl Diagnostic {
    pub fn blocking(
        code: impl Into<String>,
        topic: Option<&str>,
        path: Option<&str>,
        line: Option<usize>,
        message: impl Into<String>,
        remediation: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            severity: Severity::Blocking,
            topic: topic.map(str::to_owned),
            path: path.map(str::to_owned),
            line,
            message: message.into(),
            remediation: remediation.into(),
        }
    }

    pub fn advisory(
        code: impl Into<String>,
        topic: Option<&str>,
        path: Option<&str>,
        line: Option<usize>,
        message: impl Into<String>,
        remediation: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            severity: Severity::Advisory,
            topic: topic.map(str::to_owned),
            path: path.map(str::to_owned),
            line,
            message: message.into(),
            remediation: remediation.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub stage: Phase,
    pub path: String,
    pub sha256: String,
    pub revision: u32,
    pub stale: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Confirmation {
    pub decision: Decision,
    pub summary: String,
    pub active: bool,
    pub recorded_at: String,
    pub reopened_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub phase: Phase,
    pub summary: String,
    pub next_step: String,
    pub pending: Vec<String>,
    pub recorded_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReviewState {
    pub blocking: u32,
    pub resolved: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub event_id: String,
    pub event_type: String,
    pub actor: String,
    pub from_phase: Option<Phase>,
    pub to_phase: Option<Phase>,
    pub reason: Option<String>,
    pub impact: Vec<String>,
    pub revision: u64,
    pub recorded_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub schema_version: u32,
    pub workflow_version: u32,
    pub topic: String,
    pub phase: Phase,
    pub revision: u64,
    pub resume_phase: Option<Phase>,
    pub artifacts: Vec<Artifact>,
    pub confirmations: Vec<Confirmation>,
    pub checkpoints: Vec<Checkpoint>,
    pub review: ReviewState,
    pub records: Vec<Record>,
}

impl State {
    pub fn active_confirmation(&self, decision: Decision) -> Option<&Confirmation> {
        self.confirmations
            .iter()
            .rev()
            .find(|item| item.decision == decision && item.active)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliOutput {
    pub command: String,
    pub result: String,
    pub topic: Option<String>,
    pub state: Option<State>,
    pub diagnostics: Vec<Diagnostic>,
}

impl CliOutput {
    pub fn accepted(command: &str, state: State) -> Self {
        Self {
            command: command.to_owned(),
            result: "accepted".to_owned(),
            topic: Some(state.topic.clone()),
            state: Some(state),
            diagnostics: Vec::new(),
        }
    }

    pub fn rejected(command: &str, topic: Option<&str>, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            command: command.to_owned(),
            result: "rejected".to_owned(),
            topic: topic.map(str::to_owned),
            state: None,
            diagnostics,
        }
    }

    pub fn check_failed(command: &str, topic: Option<&str>, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            command: command.to_owned(),
            result: "check_failed".to_owned(),
            topic: topic.map(str::to_owned),
            state: None,
            diagnostics,
        }
    }

    pub fn status(command: &str, state: State, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            command: command.to_owned(),
            result: "ok".to_owned(),
            topic: Some(state.topic.clone()),
            state: Some(state),
            diagnostics,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self.result.as_str() {
            "accepted" | "ok" => 0,
            "rejected" => 1,
            _ => 2,
        }
    }
}
