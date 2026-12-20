//! 公开契约骨架，对应 `design.md`“领域模型与对外契约”。
//!
//! 这里只有公开类型、trait 与访问器；调用流程和最简实现行为在 `minimal` 模块。

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::minimal::{GroupSnapshot, Shared};

// ---------------------------------------------------------------- 标识与版本

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CallId(String);

impl CallId {
    pub(crate) fn new(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for CallId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PolicyVersion(u64);

impl PolicyVersion {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for PolicyVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Timestamp(u64);

impl Timestamp {
    pub(crate) fn now() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        Self(nanos.min(u64::MAX as u128) as u64)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

// ---------------------------------------------------------------- 声明与工具提供方

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Declaration {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) input_schema: Value,
    pub(crate) may_have_side_effects: bool,
    pub(crate) safe_to_retry: bool,
    pub(crate) exclusive_group: Option<String>,
}

impl Declaration {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn input_schema(&self) -> &Value {
        &self.input_schema
    }

    pub fn may_have_side_effects(&self) -> bool {
        self.may_have_side_effects
    }

    pub fn safe_to_retry(&self) -> bool {
        self.safe_to_retry
    }

    pub fn exclusive_group(&self) -> Option<&str> {
        self.exclusive_group.as_deref()
    }
}

pub type ToolFn = dyn Fn(&Value, &ExecutionContext) -> Result<RawResult, ToolFailure> + Send + Sync;

pub struct Tool {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) input_schema: Value,
    pub(crate) may_have_side_effects: bool,
    pub(crate) safe_to_retry: bool,
    pub(crate) exclusive_group: Option<String>,
    pub(crate) execute: Option<Arc<ToolFn>>,
}

impl Tool {
    pub fn new(name: impl Into<String>, input_schema: Value) -> Self {
        Self {
            name: name.into(),
            description: String::new(),
            input_schema,
            may_have_side_effects: false,
            safe_to_retry: false,
            exclusive_group: None,
            execute: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn may_have_side_effects(mut self, value: bool) -> Self {
        self.may_have_side_effects = value;
        self
    }

    pub fn safe_to_retry(mut self, value: bool) -> Self {
        self.safe_to_retry = value;
        self
    }

    pub fn exclusive_group(mut self, group: impl Into<String>) -> Self {
        self.exclusive_group = Some(group.into());
        self
    }

    pub fn execute<F>(mut self, f: F) -> Self
    where
        F: Fn(&Value, &ExecutionContext) -> Result<RawResult, ToolFailure> + Send + Sync + 'static,
    {
        self.execute = Some(Arc::new(f));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub(crate) reason: String,
    pub(crate) unknown: bool,
}

impl ToolFailure {
    pub fn failed(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            unknown: false,
        }
    }

    pub fn unknown(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            unknown: true,
        }
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }

    pub fn is_unknown(&self) -> bool {
        self.unknown
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArgumentError {
    pub(crate) path: String,
    pub(crate) message: String,
}

impl ArgumentError {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistrationError {
    UnsupportedSchema {
        tool: String,
        keyword: String,
        path: String,
    },
    MissingExecutor {
        tool: String,
    },
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchema {
                tool,
                keyword,
                path,
            } => write!(
                f,
                "工具 {tool} 的声明在 {path} 使用了不支持的 schema 关键字 {keyword}"
            ),
            Self::MissingExecutor { tool } => write!(f, "工具 {tool} 没有执行入口"),
        }
    }
}

impl std::error::Error for RegistrationError {}

pub struct LocalTools {
    pub(crate) inner:
        Arc<std::sync::Mutex<std::collections::BTreeMap<String, crate::minimal::RegisteredTool>>>,
}

impl Clone for LocalTools {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl LocalTools {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(std::sync::Mutex::new(std::collections::BTreeMap::new())),
        }
    }
}

impl Default for LocalTools {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------- 提供方端口

pub trait ToolExecutor: Send + Sync {
    fn execute(&self, args: &Value, ctx: &ExecutionContext) -> Result<RawResult, ToolFailure>;
}

pub trait ToolSource: Send + Sync {
    fn declarations(&self) -> Vec<Declaration>;
    fn lookup(&self, name: &str) -> ToolLookup;
}

pub enum ToolLookup {
    Found {
        declaration: Declaration,
        executor: Arc<dyn ToolExecutor>,
    },
    Unavailable {
        reason: String,
    },
    NotFound,
}

pub trait Adjudicator: Send + Sync {
    fn policy_version(&self) -> PolicyVersion;
    fn decide(&self, call: &CallView) -> Decision;
    fn approve(&self, request: &ApprovalRequest) -> Approval;
}

pub trait ResultRewriter: Send + Sync {
    fn rewrite(&self, call: &CallView, original: &RawResult) -> Rewrite;
}

pub trait EventSink: Send + Sync {
    fn handle(&self, event: &CallEvent);
}

pub trait FactStore: Send + Sync {
    fn put(&self, fact: &CallFact) -> Result<(), StoreError>;
    fn get(&self, id: &CallId) -> Result<Option<CallFact>, StoreError>;
    fn list(&self) -> Result<Vec<CallFact>, StoreError>;
}

pub trait Timer: Send + Sync {
    fn after(&self, delay: Duration, fire: Box<dyn FnOnce() + Send + Sync>);
}

// ---------------------------------------------------------------- 默认实现

pub struct AllowAll;

impl Adjudicator for AllowAll {
    fn policy_version(&self) -> PolicyVersion {
        PolicyVersion(0)
    }

    fn decide(&self, _call: &CallView) -> Decision {
        Decision::allow()
    }

    fn approve(&self, _request: &ApprovalRequest) -> Approval {
        Approval::approve()
    }
}

pub struct KeepOriginal;

impl ResultRewriter for KeepOriginal {
    fn rewrite(&self, _call: &CallView, _original: &RawResult) -> Rewrite {
        Rewrite::keep()
    }
}

pub struct SystemTimer;

impl Timer for SystemTimer {
    fn after(&self, delay: Duration, fire: Box<dyn FnOnce() + Send + Sync>) {
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            fire();
        });
    }
}

// ---------------------------------------------------------------- 装配

pub struct ToolsBuilder {
    pub(crate) sources: Vec<Arc<dyn ToolSource>>,
    pub(crate) adjudicator: Option<Arc<dyn Adjudicator>>,
    pub(crate) rewriter: Option<Arc<dyn ResultRewriter>>,
    pub(crate) sinks: Vec<Arc<dyn EventSink>>,
    pub(crate) facts: Option<Arc<dyn FactStore>>,
    pub(crate) timer: Option<Arc<dyn Timer>>,
    pub(crate) call_timeout: Option<Duration>,
    pub(crate) output_limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    NoSource,
    NoFacts,
    ZeroCallTimeout,
    ZeroOutputLimit,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSource => f.write_str("至少需要一个工具来源"),
            Self::NoFacts => f.write_str("需要调用事实存储"),
            Self::ZeroCallTimeout => f.write_str("调用时限必须为正数"),
            Self::ZeroOutputLimit => f.write_str("输出上限必须为正数"),
        }
    }
}

impl std::error::Error for BuildError {}

pub struct Tools {
    pub(crate) shared: Arc<Shared>,
}

// ---------------------------------------------------------------- 调用入口

pub struct ToolOffer {
    pub(crate) shared: Arc<Shared>,
    pub(crate) snapshot: Arc<GroupSnapshot>,
}

pub struct CallHandle {
    pub(crate) shared: Arc<Shared>,
    pub(crate) id: CallId,
}

impl CallHandle {
    pub fn call_id(&self) -> &CallId {
        &self.id
    }

    pub fn outcome(self) -> OutcomeFuture {
        OutcomeFuture {
            shared: self.shared,
            id: self.id,
        }
    }

    pub fn wait(self) -> Outcome {
        crate::minimal::wait_outcome(&self.shared, &self.id)
    }

    pub fn cancel(&self) {
        crate::minimal::cancel_call(&self.shared, &self.id);
    }
}

impl std::future::IntoFuture for CallHandle {
    type Output = Outcome;
    type IntoFuture = OutcomeFuture;

    fn into_future(self) -> Self::IntoFuture {
        self.outcome()
    }
}

pub struct OutcomeFuture {
    pub(crate) shared: Arc<Shared>,
    pub(crate) id: CallId,
}

impl Future for OutcomeFuture {
    type Output = Outcome;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Outcome> {
        crate::minimal::poll_outcome(&self.shared, &self.id, cx.waker())
    }
}

pub struct CallBatch {
    pub(crate) handles: Vec<CallHandle>,
}

impl CallBatch {
    pub fn outcomes(self) -> BatchFuture {
        BatchFuture {
            handles: self.handles,
        }
    }

    pub fn wait(self) -> Vec<Outcome> {
        self.handles.into_iter().map(CallHandle::wait).collect()
    }
}

pub struct BatchFuture {
    pub(crate) handles: Vec<CallHandle>,
}

impl Future for BatchFuture {
    type Output = Vec<Outcome>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<Outcome>> {
        crate::minimal::poll_batch(self.get_mut(), cx.waker())
    }
}

// ---------------------------------------------------------------- 结果

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partial(String);

impl Partial {
    pub fn text(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Content {
    pub(crate) text: String,
    pub(crate) structured: Option<Value>,
    pub(crate) partials: Vec<Partial>,
    pub(crate) truncated: bool,
}

impl Content {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn structured(&self) -> Option<&Value> {
        self.structured.as_ref()
    }

    pub fn partials(&self) -> &[Partial] {
        &self.partials
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RejectionKind {
    NotInGroup,
    DeclarationChanged,
    Unavailable,
    InvalidArguments,
    NotAdmitted,
    RevisionLimit,
    RewriterRejected,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rejection {
    pub(crate) kind: RejectionKind,
    pub(crate) reason: String,
    pub(crate) errors: Vec<ArgumentError>,
}

impl Rejection {
    pub fn kind(&self) -> RejectionKind {
        self.kind
    }

    pub fn reason(&self) -> &str {
        &self.reason
    }

    pub fn errors(&self) -> &[ArgumentError] {
        &self.errors
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum State {
    Succeeded { content: Content },
    Failed { reason: String },
    Rejected(Rejection),
    Cancelled { reason: String },
    Aborted { reason: String },
    Unknown { reason: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelVisible {
    pub(crate) text: String,
    pub(crate) structured: Option<Value>,
    pub(crate) partials: Vec<Partial>,
    pub(crate) is_error: bool,
    pub(crate) truncated: bool,
}

impl ModelVisible {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn structured(&self) -> Option<&Value> {
        self.structured.as_ref()
    }

    pub fn partials(&self) -> &[Partial] {
        &self.partials
    }

    pub fn is_error(&self) -> bool {
        self.is_error
    }

    pub fn truncated(&self) -> bool {
        self.truncated
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub(crate) call_id: CallId,
    pub(crate) state: State,
    pub(crate) model_visible: ModelVisible,
    pub(crate) partials: Vec<Partial>,
}

impl Outcome {
    pub fn call_id(&self) -> &CallId {
        &self.call_id
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn model_visible(&self) -> &ModelVisible {
        &self.model_visible
    }

    pub fn partials(&self) -> &[Partial] {
        &self.partials
    }

    pub fn content(&self) -> Option<&str> {
        match &self.state {
            State::Succeeded { content } => Some(content.text()),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------- 执行上下文与原始结果

#[derive(Clone)]
pub struct ExecutionContext {
    pub(crate) shared: Arc<Shared>,
    pub(crate) call_id: CallId,
    pub(crate) snapshot: Arc<GroupSnapshot>,
}

impl ExecutionContext {
    pub fn call_id(&self) -> &CallId {
        &self.call_id
    }

    pub fn report_progress(&self, message: impl Into<String>) {
        crate::minimal::report_progress(&self.shared, &self.call_id, message.into());
    }

    pub fn report_partial(&self, partial: Partial) {
        crate::minimal::report_partial(&self.shared, &self.call_id, partial);
    }

    pub fn report_diagnostic(&self, message: impl Into<String>) {
        crate::minimal::report_diagnostic(&self.shared, &self.call_id, message.into());
    }

    pub fn cancelled(&self) -> bool {
        crate::minimal::is_cancelled(&self.shared, &self.call_id)
    }

    pub fn start_call(&self, name: impl Into<String>, args: Value) -> CallHandle {
        crate::minimal::start_nested_call(
            &self.shared,
            &self.call_id,
            &self.snapshot,
            name.into(),
            args,
        )
    }

    pub fn call(&self, name: impl Into<String>, args: Value) -> Outcome {
        self.start_call(name, args).wait()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawResult {
    pub(crate) text: String,
    pub(crate) structured: Option<Value>,
    pub(crate) partials: Vec<Partial>,
    pub(crate) failure: Option<String>,
}

impl RawResult {
    pub fn text(value: impl Into<String>) -> Self {
        Self {
            text: value.into(),
            structured: None,
            partials: Vec::new(),
            failure: None,
        }
    }

    pub fn failed(reason: impl Into<String>) -> Self {
        Self {
            text: String::new(),
            structured: None,
            partials: Vec::new(),
            failure: Some(reason.into()),
        }
    }

    pub fn with_structured(mut self, value: Value) -> Self {
        self.structured = Some(value);
        self
    }

    pub fn with_partials(mut self, partials: Vec<Partial>) -> Self {
        self.partials = partials;
        self
    }

    pub fn text_content(&self) -> &str {
        &self.text
    }

    pub fn structured(&self) -> Option<&Value> {
        self.structured.as_ref()
    }

    pub fn partials(&self) -> &[Partial] {
        &self.partials
    }

    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    pub fn model_content(&self) -> ModelContent {
        ModelContent {
            text: self.text.clone(),
            structured: self.structured.clone(),
            partials: self.partials.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModelContent {
    pub(crate) text: String,
    pub(crate) structured: Option<Value>,
    pub(crate) partials: Vec<Partial>,
}

impl ModelContent {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            structured: None,
            partials: Vec::new(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn structured(&self) -> Option<&Value> {
        self.structured.as_ref()
    }

    pub fn partials(&self) -> &[Partial] {
        &self.partials
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }

    pub fn set_structured(&mut self, value: Option<Value>) {
        self.structured = value;
    }

    pub fn set_partials(&mut self, partials: Vec<Partial>) {
        self.partials = partials;
    }

    pub fn with_structured(mut self, value: Value) -> Self {
        self.structured = Some(value);
        self
    }

    pub fn with_partials(mut self, partials: Vec<Partial>) -> Self {
        self.partials = partials;
        self
    }
}

// ---------------------------------------------------------------- 裁决与改写

#[derive(Debug, Clone, PartialEq)]
pub struct CallView {
    pub(crate) call_id: CallId,
    pub(crate) tool_name: String,
    pub(crate) args: Value,
}

impl CallView {
    pub(crate) fn new(call_id: CallId, tool_name: impl Into<String>, args: Value) -> Self {
        Self {
            call_id,
            tool_name: tool_name.into(),
            args,
        }
    }

    pub fn call_id(&self) -> &CallId {
        &self.call_id
    }

    pub fn tool_name(&self) -> &str {
        &self.tool_name
    }

    pub fn args(&self) -> &Value {
        &self.args
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Verdict {
    Allow,
    RequireApproval,
    Reject { reason: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decision {
    pub(crate) verdict: Verdict,
    pub(crate) revised_args: Option<Value>,
}

impl Decision {
    pub fn allow() -> Self {
        Self {
            verdict: Verdict::Allow,
            revised_args: None,
        }
    }

    pub fn require_approval() -> Self {
        Self {
            verdict: Verdict::RequireApproval,
            revised_args: None,
        }
    }

    pub fn reject(reason: impl Into<String>) -> Self {
        Self {
            verdict: Verdict::Reject {
                reason: reason.into(),
            },
            revised_args: None,
        }
    }

    pub fn with_args(mut self, args: Value) -> Self {
        self.revised_args = Some(args);
        self
    }

    pub fn verdict(&self) -> &Verdict {
        &self.verdict
    }

    pub fn revised_args(&self) -> Option<&Value> {
        self.revised_args.as_ref()
    }
}

pub struct ApprovalRequest {
    pub(crate) call: CallView,
}

impl ApprovalRequest {
    pub fn call(&self) -> &CallView {
        &self.call
    }

    pub fn call_id(&self) -> &CallId {
        self.call.call_id()
    }

    pub fn tool_name(&self) -> &str {
        self.call.tool_name()
    }

    pub fn args(&self) -> &Value {
        self.call.args()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ApprovalVerdict {
    Approve,
    Deny { reason: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Approval {
    pub(crate) verdict: ApprovalVerdict,
    pub(crate) revised_args: Option<Value>,
}

impl Approval {
    pub fn approve() -> Self {
        Self {
            verdict: ApprovalVerdict::Approve,
            revised_args: None,
        }
    }

    pub fn deny(reason: impl Into<String>) -> Self {
        Self {
            verdict: ApprovalVerdict::Deny {
                reason: reason.into(),
            },
            revised_args: None,
        }
    }

    pub fn with_args(mut self, args: Value) -> Self {
        self.revised_args = Some(args);
        self
    }

    pub fn verdict(&self) -> &ApprovalVerdict {
        &self.verdict
    }

    pub fn revised_args(&self) -> Option<&Value> {
        self.revised_args.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Rewrite {
    Keep,
    Replace(ModelContent),
    Reject { reason: String },
    Fail { reason: String },
}

impl Rewrite {
    pub fn keep() -> Self {
        Self::Keep
    }

    pub fn replace(content: ModelContent) -> Self {
        Self::Replace(content)
    }

    pub fn reject(reason: impl Into<String>) -> Self {
        Self::Reject {
            reason: reason.into(),
        }
    }

    pub fn fail(reason: impl Into<String>) -> Self {
        Self::Fail {
            reason: reason.into(),
        }
    }
}

// ---------------------------------------------------------------- 事件与事实

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terminal {
    Succeeded,
    Failed,
    Rejected,
    Cancelled,
    Aborted,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Accepted,
    AwaitingAdmission,
    AwaitingApproval,
    Approved,
    AwaitingExclusive,
    Executing,
    AwaitingRewrite,
    Settled(Terminal),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub(crate) message: String,
}

impl Diagnostic {
    pub fn message(&self) -> &str {
        &self.message
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum EventKind {
    Created,
    PhaseChanged(Phase),
    Progress(String),
    Partial(Partial),
    Settled(Terminal),
    Diagnostic(Diagnostic),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallEvent {
    pub(crate) call_id: CallId,
    pub(crate) kind: EventKind,
    pub(crate) at: Timestamp,
}

impl CallEvent {
    pub fn call_id(&self) -> &CallId {
        &self.call_id
    }

    pub fn kind(&self) -> &EventKind {
        &self.kind
    }

    pub fn at(&self) -> Timestamp {
        self.at
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhaseEntry {
    pub(crate) phase: Phase,
    pub(crate) at: Timestamp,
}

impl PhaseEntry {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn at(&self) -> Timestamp {
        self.at
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmissionRecord {
    pub(crate) decision: Verdict,
    pub(crate) policy_version: PolicyVersion,
}

impl AdmissionRecord {
    pub fn decision(&self) -> &Verdict {
        &self.decision
    }

    pub fn policy_version(&self) -> PolicyVersion {
        self.policy_version
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub(crate) decision: ApprovalVerdict,
    pub(crate) policy_version: PolicyVersion,
}

impl ApprovalRecord {
    pub fn decision(&self) -> &ApprovalVerdict {
        &self.decision
    }

    pub fn policy_version(&self) -> PolicyVersion {
        self.policy_version
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionWindow {
    pub(crate) started_at: Timestamp,
    pub(crate) ended_at: Timestamp,
}

impl ExecutionWindow {
    pub fn started_at(&self) -> Timestamp {
        self.started_at
    }

    pub fn ended_at(&self) -> Timestamp {
        self.ended_at
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RewriteRecord {
    Kept,
    Replaced,
    Rejected { reason: String },
    Failed { reason: String },
    RewriterFailed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallFact {
    pub(crate) call_id: CallId,
    pub(crate) tool_name: String,
    pub(crate) declaration: Option<Declaration>,
    pub(crate) original_args: Value,
    pub(crate) final_args: Option<Value>,
    pub(crate) phase: Phase,
    pub(crate) phase_log: Vec<PhaseEntry>,
    pub(crate) terminal: Option<Terminal>,
    pub(crate) state: Option<State>,
    pub(crate) original_result: Option<RawResult>,
    pub(crate) rewrite: Option<RewriteRecord>,
    pub(crate) admission: Option<AdmissionRecord>,
    pub(crate) approval: Option<ApprovalRecord>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) execution: Option<ExecutionWindow>,
}

impl CallFact {
    pub fn call_id(&self) -> &CallId {
        &self.call_id
    }

    pub fn tool_name(&self) -> &str {
        &self.tool_name
    }

    pub fn declaration(&self) -> Option<&Declaration> {
        self.declaration.as_ref()
    }

    pub fn original_args(&self) -> &Value {
        &self.original_args
    }

    pub fn final_args(&self) -> Option<&Value> {
        self.final_args.as_ref()
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn phases(&self) -> &[PhaseEntry] {
        &self.phase_log
    }

    pub fn terminal(&self) -> Option<Terminal> {
        self.terminal
    }

    pub fn state(&self) -> Option<&State> {
        self.state.as_ref()
    }

    pub fn original_result(&self) -> Option<&RawResult> {
        self.original_result.as_ref()
    }

    pub fn rewrite(&self) -> Option<&RewriteRecord> {
        self.rewrite.as_ref()
    }

    pub fn admission(&self) -> Option<&AdmissionRecord> {
        self.admission.as_ref()
    }

    pub fn approval(&self) -> Option<&ApprovalRecord> {
        self.approval.as_ref()
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn execution(&self) -> Option<&ExecutionWindow> {
        self.execution.as_ref()
    }
}

// ---------------------------------------------------------------- 订阅、读取与恢复

pub struct Subscription {
    pub(crate) shared: Option<Arc<Shared>>,
    pub(crate) id: u64,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(shared) = self.shared.take() {
            crate::minimal::unsubscribe(&shared, self.id);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError(String);

impl ReadError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ReadError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(String);

impl StoreError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StoreError {}

#[derive(Debug, Clone, PartialEq)]
pub struct Terminalized {
    pub(crate) call_id: CallId,
    pub(crate) terminal: Terminal,
}

impl Terminalized {
    pub fn call_id(&self) -> &CallId {
        &self.call_id
    }

    pub fn terminal(&self) -> Terminal {
        self.terminal
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecoveryReport {
    pub(crate) terminalized: Vec<Terminalized>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl RecoveryReport {
    pub fn terminalized(&self) -> &[Terminalized] {
        &self.terminalized
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
