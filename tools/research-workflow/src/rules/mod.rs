mod doc;
mod markdown;
mod research;

pub use research::plan_confirmation_valid;

use crate::model::{Confirmation, Diagnostic, ObjectVersions, RuleResult, Spec, State};

pub type Evaluation<T> = Result<T, Box<Diagnostic>>;
use crate::snapshot::{
    Snapshot, global_source_index_path, hash_manifest, plan_path, research_path, sources_path,
    spec_path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleId {
    Doc,
    Gate,
    SourceCoverage,
    SourceLinks,
    Evidence,
    Requirements,
}

impl RuleId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Doc => "DOC-001",
            Self::Gate => "GATE-001",
            Self::SourceCoverage => "SRC-001",
            Self::SourceLinks => "SRC-002",
            Self::Evidence => "EVD-001",
            Self::Requirements => "REQ-001",
        }
    }
}

pub const ALL_RULES: [RuleId; 6] = [
    RuleId::Doc,
    RuleId::Gate,
    RuleId::SourceCoverage,
    RuleId::SourceLinks,
    RuleId::Evidence,
    RuleId::Requirements,
];

#[derive(Debug, Clone)]
pub struct GateEvent {
    pub event_type: String,
    pub expected_revision: u64,
    pub expected_plan_sha256: Option<String>,
    pub expected_research_sha256: Option<String>,
    pub confirmation: Option<Confirmation>,
}

pub struct RuleContext<'a> {
    pub topic: &'a str,
    pub state: &'a State,
    pub spec: &'a Spec,
    pub snapshot: &'a Snapshot,
    pub objects: &'a ObjectVersions,
    pub event: Option<&'a GateEvent>,
}

pub fn run(context: &RuleContext<'_>, ids: &[RuleId]) -> Vec<RuleResult> {
    ids.iter().map(|id| run_one(context, *id)).collect()
}

fn run_one(context: &RuleContext<'_>, id: RuleId) -> RuleResult {
    let evaluation = match id {
        RuleId::Doc => doc::check(context),
        RuleId::Gate => research::check_gate(context),
        RuleId::SourceCoverage => research::check_source_coverage(context),
        RuleId::SourceLinks => research::check_source_links(context),
        RuleId::Evidence => research::check_evidence(context),
        RuleId::Requirements => research::check_requirements(context),
    };
    let (status, diagnostics) = match evaluation {
        Ok(diagnostics) => (
            if diagnostics.is_empty() {
                "passed"
            } else {
                "violations"
            }
            .to_owned(),
            diagnostics,
        ),
        Err(diagnostic) => ("check_failed".to_owned(), vec![*diagnostic]),
    };
    RuleResult {
        rule_id: id.as_str().to_owned(),
        rule_version: 1,
        manifest_sha256: hash_manifest(&context.snapshot.manifest(input_paths(context, id))),
        status,
        diagnostics,
    }
}

fn input_paths(context: &RuleContext<'_>, id: RuleId) -> Vec<String> {
    let topic = context.topic;
    match id {
        RuleId::Doc => context
            .snapshot
            .files
            .keys()
            .filter(|path| path.ends_with(".md"))
            .cloned()
            .collect(),
        RuleId::Gate => vec![spec_path(), plan_path(topic), research_path(topic)],
        RuleId::SourceCoverage => {
            let mut paths = vec![plan_path(topic), sources_path(topic)];
            paths.extend(case_paths(context));
            paths
        }
        RuleId::SourceLinks => {
            let mut paths = vec![
                plan_path(topic),
                research_path(topic),
                sources_path(topic),
                global_source_index_path(),
            ];
            paths.extend(case_paths(context));
            paths
        }
        RuleId::Evidence => {
            let mut paths = vec![research_path(topic), sources_path(topic)];
            paths.extend(case_paths(context));
            paths
        }
        RuleId::Requirements => vec![research_path(topic)],
    }
}

fn case_paths(context: &RuleContext<'_>) -> Vec<String> {
    crate::snapshot::parse_sources(context.snapshot, context.topic)
        .ok()
        .into_iter()
        .flat_map(|sources| sources.sources)
        .filter_map(|source| source.case_path)
        .filter_map(|path| crate::snapshot::resolve_topic_relative(context.topic, &path).ok())
        .collect()
}

pub fn all_passed(results: &[RuleResult]) -> bool {
    results.iter().all(|result| result.status == "passed")
}

pub fn diagnostics(results: &[RuleResult]) -> Vec<Diagnostic> {
    results
        .iter()
        .flat_map(|result| result.diagnostics.iter().cloned())
        .collect()
}
