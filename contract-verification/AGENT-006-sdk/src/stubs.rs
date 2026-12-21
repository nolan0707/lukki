//! 运行组件的脚本化桩：按测试的指令返回结果、发出事件和信号。
//! 它只扮演提供方，不替调用方履行契约义务。

use crate::contract::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};

struct StubState {
    start: Result<(), Failure>,
    open_conversation: Result<(), Failure>,
    version: Option<String>,
    capabilities: Capabilities,
    default_sources: Vec<ConfigSourceInfo>,
    default_env: BTreeMap<String, String>,
    extensions: Vec<ExtensionInfo>,
    tools: BTreeSet<String>,
    trust: TrustBoundary,
    raw_diagnostics: String,
    test_support: TestSupport,
    cancel_scope: CancelScope,
    shutdown_plan: VecDeque<CloseOutcome>,
    shutdown_calls: usize,
    last_shutdown_grace: Option<Timeout>,
    resume_plan: BTreeMap<String, Result<(), ResumeError>>,
    last_resume_timeout: Option<Timeout>,
    history_store: BTreeMap<String, Result<History, HistoryError>>,
    reject_next: VecDeque<(RejectedKind, String)>,
    /// 桩视角下各会话尚未结算的输入；用于判断会话空闲还是运行中。
    in_flight: BTreeSet<(ConversationId, InputId)>,
    respond_result: Option<ReplyResult>,
    cancel_ack: CancelAck,
    last_cancel_grace: Option<Timeout>,
    entries: Vec<(EntryName, EntryStatus)>,
    submit_calls: usize,
    cancel_calls: usize,
    /// 每个会话的事件序号；内部会话实例更换时不重置。
    engine_seqs: BTreeMap<ConversationId, u64>,
    submitted: Vec<(ConversationId, InputId, Input, Delivery)>,
    /// 每个会话的事件回传入口，开通、恢复或替换时由 SDK 交来。
    sinks: BTreeMap<ConversationId, RawEventSink>,
    /// 桩内部承接每个会话的会话实例编号，只用于演示实例更换；SDK 看不到它。
    internal_sessions: BTreeMap<ConversationId, u64>,
    next_internal_session: u64,
}

fn default_state() -> StubState {
    StubState {
        start: Ok(()),
        open_conversation: Ok(()),
        version: Some("stub-engine 1.0".into()),
        capabilities: Capabilities {
            reported: true,
            names: [
                "cancel",
                "replace",
                "resume",
                "commands",
                "after-current",
                "into-current",
                "new-work",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            unknown: BTreeMap::new(),
        },
        default_sources: vec![ConfigSourceInfo {
            name: "user-settings".into(),
            settings: vec![("theme".into(), "dark".into())],
        }],
        default_env: BTreeMap::from([("PATH".to_string(), "/usr/bin".to_string())]),
        extensions: Vec::new(),
        tools: BTreeSet::from(["read".to_string(), "write".to_string()]),
        trust: TrustBoundary {
            same_privileges: true,
            accessible_data: vec!["workspace".into(), "environment".into()],
            description: "extensions run with the same privileges as the host process".into(),
        },
        raw_diagnostics: String::new(),
        test_support: TestSupport::Available {
            how: "Client::open_with(Engine)".into(),
        },
        cancel_scope: CancelScope::Conversation,
        shutdown_plan: VecDeque::new(),
        shutdown_calls: 0,
        last_shutdown_grace: None,
        resume_plan: BTreeMap::new(),
        last_resume_timeout: None,
        history_store: BTreeMap::new(),
        reject_next: VecDeque::new(),
        in_flight: BTreeSet::new(),
        respond_result: None,
        cancel_ack: CancelAck {
            accepted: true,
            reason: None,
        },
        last_cancel_grace: None,
        entries: Vec::new(),
        submit_calls: 0,
        cancel_calls: 0,
        engine_seqs: BTreeMap::new(),
        submitted: Vec::new(),
        sinks: BTreeMap::new(),
        internal_sessions: BTreeMap::new(),
        next_internal_session: 0,
    }
}

pub struct StubEngine {
    state: Arc<Mutex<StubState>>,
}

/// 桩为一个会话开通的通道。
struct StubChannel {
    state: Arc<Mutex<StubState>>,
    conversation: ConversationId,
}

/// 登记会话的回传入口，并给它分配一个内部会话实例。
fn bind(st: &mut StubState, conversation: &ConversationId, events: RawEventSink) {
    st.sinks.insert(conversation.clone(), events);
    st.next_internal_session += 1;
    let instance = st.next_internal_session;
    st.internal_sessions.insert(conversation.clone(), instance);
}

impl Default for StubEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl StubEngine {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(default_state())),
        }
    }

    fn edit(&self, f: impl FnOnce(&mut StubState)) {
        f(&mut self.state.lock().unwrap());
    }

    // ---- 启动与运行组件信息 ----

    pub fn with_start_failure(self, kind: OpenFailureKind, message: &str) -> Self {
        self.edit(|s| {
            s.start = Err(Failure {
                kind,
                message: message.into(),
            })
        });
        self
    }

    pub fn with_open_failure(self, message: &str) -> Self {
        self.edit(|s| {
            s.open_conversation = Err(Failure {
                kind: OpenFailureKind::Startup,
                message: message.into(),
            })
        });
        self
    }

    pub fn with_version(self, version: Option<&str>) -> Self {
        self.edit(|s| s.version = version.map(String::from));
        self
    }

    pub fn with_capabilities(self, names: Vec<&str>) -> Self {
        self.edit(|s| {
            s.capabilities.reported = true;
            s.capabilities.names = names.into_iter().map(String::from).collect();
        });
        self
    }

    pub fn without_capabilities(self) -> Self {
        self.edit(|s| {
            s.capabilities.reported = false;
            s.capabilities.names.clear();
            s.capabilities.unknown.clear();
        });
        self
    }

    pub fn with_unknown_capability(self, key: &str, value: &str) -> Self {
        self.edit(|s| {
            s.capabilities.unknown.insert(key.into(), value.into());
        });
        self
    }

    pub fn with_cancel_scope(self, scope: CancelScope) -> Self {
        self.edit(|s| s.cancel_scope = scope);
        self
    }

    pub fn with_shutdown_plan(self, reports: Vec<CloseOutcome>) -> Self {
        self.edit(|s| s.shutdown_plan = reports.into());
        self
    }

    pub fn with_diagnostics(self, raw: &str) -> Self {
        self.edit(|s| s.raw_diagnostics = raw.into());
        self
    }

    pub fn with_tools(self, tools: &[&str]) -> Self {
        self.edit(|s| s.tools = tools.iter().map(|t| t.to_string()).collect());
        self
    }

    pub fn with_extensions(self, extensions: Vec<ExtensionInfo>) -> Self {
        self.edit(|s| s.extensions = extensions);
        self
    }

    pub fn with_test_support(self, support: TestSupport) -> Self {
        self.edit(|s| s.test_support = support);
        self
    }

    pub fn with_entry_status(self, entry: &EntryName, status: EntryStatus) -> Self {
        self.edit(|s| {
            s.entries.retain(|(name, _)| name != entry);
            s.entries.push((entry.clone(), status));
        });
        self
    }

    /// 给事件分配运行组件自己的会话内序号。
    fn next_seq(&self, conversation: &str) -> u64 {
        let mut st = self.state.lock().unwrap();
        let counter = st.engine_seqs.entry(conversation.to_string()).or_insert(0);
        *counter += 1;
        *counter
    }

    pub fn with_cancel_rejected(self, reason: &str) -> Self {
        self.edit(|s| {
            s.cancel_ack = CancelAck {
                accepted: false,
                reason: Some(reason.into()),
            }
        });
        self
    }

    // ---- 运行期间的控制 ----

    pub fn reject_next_submit(&self, reason: &str) {
        self.edit(|s| {
            s.reject_next
                .push_back((RejectedKind::Engine, reason.into()))
        });
    }

    /// 以指定拒绝类别拒绝下一次提交（例如形态不支持某补充语义时用 `RejectedKind::Unsupported`）。
    pub fn reject_next_submit_kind(&self, kind: RejectedKind, reason: &str) {
        self.edit(|s| s.reject_next.push_back((kind, reason.into())));
    }

    /// 运行中改变工具集合（例如扩展改变工具之后）。
    pub fn set_tools(&self, tools: &[&str]) {
        self.edit(|s| s.tools = tools.iter().map(|t| t.to_string()).collect());
    }

    /// 运行中改变扩展状态。
    pub fn set_extensions(&self, extensions: Vec<ExtensionInfo>) {
        self.edit(|s| s.extensions = extensions);
    }

    /// 运行中改变信任边界说明（例如扩展改变权限之后）。
    pub fn set_trust_boundary(&self, trust: TrustBoundary) {
        self.edit(|s| s.trust = trust);
    }

    /// 运行中追加诊断输出。
    pub fn set_diagnostics(&self, raw: &str) {
        self.edit(|s| s.raw_diagnostics = raw.into());
    }

    pub fn set_respond_result(&self, result: Option<ReplyResult>) {
        self.edit(|s| s.respond_result = result);
    }

    /// 设定某个会话标识的恢复结果；未设定的标识恢复时得到 `NotFound`。
    pub fn set_resume_plan(&self, conversation: &str, result: Result<(), ResumeError>) {
        self.edit(|s| {
            s.resume_plan.insert(conversation.into(), result);
        });
    }

    /// 更换承接某个会话的内部会话实例（例如压缩或内部重启之后），返回新的实例编号。
    /// 会话标识、回传入口和事件序号都不变。
    pub fn swap_internal_session(&self, conversation: &str) -> u64 {
        let mut st = self.state.lock().unwrap();
        st.next_internal_session += 1;
        let instance = st.next_internal_session;
        st.internal_sessions.insert(conversation.into(), instance);
        instance
    }

    pub fn internal_session(&self, conversation: &str) -> Option<u64> {
        self.state
            .lock()
            .unwrap()
            .internal_sessions
            .get(conversation)
            .copied()
    }

    pub fn set_history(&self, conversation: &str, result: Result<History, HistoryError>) {
        self.edit(|s| {
            s.history_store.insert(conversation.into(), result);
        });
    }

    pub fn shutdown_calls(&self) -> usize {
        self.state.lock().unwrap().shutdown_calls
    }

    pub fn last_shutdown_grace(&self) -> Option<Timeout> {
        self.state.lock().unwrap().last_shutdown_grace
    }

    pub fn last_resume_timeout(&self) -> Option<Timeout> {
        self.state.lock().unwrap().last_resume_timeout
    }

    pub fn submitted_inputs(&self) -> Vec<(Input, Delivery)> {
        self.state
            .lock()
            .unwrap()
            .submitted
            .iter()
            .map(|(_, _, input, delivery)| (input.clone(), *delivery))
            .collect()
    }

    pub fn submit_calls(&self) -> usize {
        self.state.lock().unwrap().submit_calls
    }

    pub fn cancel_calls(&self) -> usize {
        self.state.lock().unwrap().cancel_calls
    }

    pub fn last_cancel_grace(&self) -> Option<Timeout> {
        self.state.lock().unwrap().last_cancel_grace
    }

    // ---- 发出事件与信号 ----

    /// 经会话自己的回传入口送出；没有开通过的会话没有入口，事件无处可送。
    fn fire(&self, conversation: &str, raw: RawEvent) {
        let sink = self.state.lock().unwrap().sinks.get(conversation).cloned();
        if let Some(sink) = sink {
            sink(raw);
        }
    }

    pub fn emit_started(&self, conversation: &str, input: &str) {
        self.fire(
            conversation,
            RawEvent {
                input: Some(input.into()),
                durable: true,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::Started,
                },
            },
        );
    }

    pub fn emit_progress(&self, conversation: &str, input: &str, text: &str) {
        self.fire(
            conversation,
            RawEvent {
                input: Some(input.into()),
                durable: true,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::Progress { text: text.into() },
                },
            },
        );
    }

    pub fn emit_outcome(&self, conversation: &str, input: &str, outcome: Outcome) {
        self.emit_outcome_with(conversation, input, outcome, Attribution::Own, true);
    }

    pub fn emit_outcome_with(
        &self,
        conversation: &str,
        input: &str,
        outcome: Outcome,
        attribution: Attribution,
        durable: bool,
    ) {
        self.state
            .lock()
            .unwrap()
            .in_flight
            .remove(&(conversation.to_string(), input.to_string()));
        self.fire(
            conversation,
            RawEvent {
                input: Some(input.into()),
                durable,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::Outcome {
                        settled: SettledOutcome {
                            outcome,
                            attribution,
                        },
                    },
                },
            },
        );
    }

    pub fn emit_request(&self, conversation: &str, input: &str, request: InteractionRequest) {
        self.fire(
            conversation,
            RawEvent {
                input: Some(input.into()),
                durable: true,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::InteractionRequested { request },
                },
            },
        );
    }

    pub fn emit_resolved(
        &self,
        conversation: &str,
        input: &str,
        request: &str,
        resolution: Resolution,
    ) {
        self.fire(
            conversation,
            RawEvent {
                input: Some(input.into()),
                durable: true,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::InteractionResolved {
                        request: request.into(),
                        resolution,
                    },
                },
            },
        );
    }

    /// 工作发出无效的交互请求；SDK 以错误结果结算关联输入。
    pub fn emit_invalid_request(
        &self,
        conversation: &str,
        input: &str,
        request: &str,
        reason: &str,
    ) {
        self.fire(
            conversation,
            RawEvent {
                input: Some(input.into()),
                durable: true,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::InvalidInteractionRequest {
                        request: request.into(),
                        reason: reason.into(),
                    },
                },
            },
        );
    }

    pub fn emit_state(&self, conversation: &str, input: Option<&str>, state: ConversationState) {
        if state == ConversationState::Terminated {
            self.state
                .lock()
                .unwrap()
                .in_flight
                .retain(|(conv, _)| conv != conversation);
        }
        self.fire(
            conversation,
            RawEvent {
                input: input.map(String::from),
                durable: true,
                kind: RawKind::Event {
                    seq: self.next_seq(conversation),
                    kind: RawEventKind::StateChanged { state },
                },
            },
        );
    }

    pub fn emit_signal(&self, conversation: &str, input: Option<&str>, signal: RawSignal) {
        self.fire(
            conversation,
            RawEvent {
                input: input.map(String::from),
                durable: true,
                kind: RawKind::Signal(signal),
            },
        );
    }

    pub fn emit_raw(&self, conversation: &str, raw: RawEvent) {
        self.fire(conversation, raw);
    }
}

impl Engine for StubEngine {
    fn start(&self, _config: &ClientConfig) -> Result<(), Failure> {
        self.state.lock().unwrap().start.clone()
    }

    fn describe(&self, config: &ClientConfig) -> EngineDescription {
        let st = self.state.lock().unwrap();
        let mut sources = Vec::new();
        if config.config_sources == ConfigSourceChoice::Default {
            sources.extend(st.default_sources.clone());
        }
        if let Some(cwd) = &config.cwd {
            sources.push(ConfigSourceInfo {
                name: "explicit".into(),
                settings: vec![("cwd".into(), cwd.clone())],
            });
        }
        let env = match &config.env {
            Some(env) => env.clone(),
            None => st.default_env.clone(),
        };
        EngineDescription {
            version: st.version.clone(),
            capabilities: st.capabilities.clone(),
            effective_config: EffectiveConfig {
                cwd: config.cwd.clone(),
                sources,
                env,
            },
            extensions: st.extensions.clone(),
            tools: st.tools.clone(),
            trust_boundary: st.trust.clone(),
            test_support: st.test_support.clone(),
            cancel_scope: st.cancel_scope,
            entries: st.entries.clone(),
            diagnostics: st.raw_diagnostics.clone(),
        }
    }

    fn open(
        &self,
        conversation: &ConversationId,
        events: RawEventSink,
    ) -> Result<Arc<dyn ConversationChannel>, Failure> {
        let mut st = self.state.lock().unwrap();
        st.open_conversation.clone()?;
        bind(&mut st, conversation, events);
        Ok(Arc::new(StubChannel {
            state: self.state.clone(),
            conversation: conversation.clone(),
        }))
    }

    fn resume(
        &self,
        conversation: &ConversationId,
        events: RawEventSink,
        timeout: Timeout,
    ) -> Result<Arc<dyn ConversationChannel>, ResumeError> {
        let mut st = self.state.lock().unwrap();
        st.last_resume_timeout = Some(timeout);
        st.resume_plan
            .get(conversation)
            .cloned()
            .unwrap_or(Err(ResumeError::NotFound))?;
        bind(&mut st, conversation, events);
        Ok(Arc::new(StubChannel {
            state: self.state.clone(),
            conversation: conversation.clone(),
        }))
    }

    fn shutdown(&self, grace: Timeout) -> CloseOutcome {
        let mut st = self.state.lock().unwrap();
        st.shutdown_calls += 1;
        st.last_shutdown_grace = Some(grace);
        st.shutdown_plan
            .pop_front()
            .unwrap_or_else(CloseOutcome::completed)
    }
}

impl ConversationChannel for StubChannel {
    fn submit(&self, input_id: &InputId, input: &Input, delivery: Delivery) -> Disposition {
        let mut st = self.state.lock().unwrap();
        st.submit_calls += 1;
        st.submitted.push((
            self.conversation.clone(),
            input_id.clone(),
            input.clone(),
            delivery,
        ));
        if let Some((kind, reason)) = st.reject_next.pop_front() {
            return Disposition::Rejected { kind, reason };
        }
        let busy = st
            .in_flight
            .iter()
            .any(|(conversation, _)| conversation == &self.conversation);
        // 空闲时所有补充语义都按普通提交执行；运行中 AfterCurrent 等当前工作结束，其余按请求的语义开始。
        let disposition = if !busy {
            Disposition::Started {
                delivery: EffectiveDelivery::Normal,
            }
        } else {
            match delivery {
                Delivery::AfterCurrent | Delivery::Unspecified => Disposition::Waiting,
                Delivery::IntoCurrent => Disposition::Started {
                    delivery: EffectiveDelivery::IntoCurrent,
                },
                Delivery::NewWork => Disposition::Started {
                    delivery: EffectiveDelivery::NewWork,
                },
            }
        };
        st.in_flight
            .insert((self.conversation.clone(), input_id.clone()));
        disposition
    }

    fn cancel(&self, grace: Timeout) -> CancelAck {
        let mut st = self.state.lock().unwrap();
        st.cancel_calls += 1;
        st.last_cancel_grace = Some(grace);
        st.cancel_ack.clone()
    }

    fn respond(&self, _request: &RequestId, _reply: &Reply) -> ReplyResult {
        self.state
            .lock()
            .unwrap()
            .respond_result
            .clone()
            .unwrap_or(ReplyResult::Accepted)
    }

    fn history(&self) -> Result<History, HistoryError> {
        self.state
            .lock()
            .unwrap()
            .history_store
            .get(&self.conversation)
            .cloned()
            .unwrap_or(Ok(History {
                records: Vec::new(),
                start: HistoryStart::Beginning,
                complete: true,
            }))
    }

    fn replace(
        &self,
        successor: &ConversationId,
        events: RawEventSink,
    ) -> Result<Arc<dyn ConversationChannel>, SdkError> {
        let mut st = self.state.lock().unwrap();
        bind(&mut st, successor, events);
        Ok(Arc::new(StubChannel {
            state: self.state.clone(),
            conversation: successor.clone(),
        }))
    }
}

/// 构造一个带默认桩的客户端，返回客户端和可继续驱动的桩。
pub fn open_stub(config: ClientConfig) -> (Client, Arc<StubEngine>) {
    let stub = Arc::new(StubEngine::new());
    let client = Client::open_with(config, stub.clone());
    (client, stub)
}
