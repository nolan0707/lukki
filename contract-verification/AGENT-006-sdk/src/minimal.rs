//! 最简实现：只为跑通用例，不考虑性能。不是任何能力 Crate 的实现。
//! 每条规则旁边写明它对应的需求，变异检查逐条破坏这里的一行或一处分支。

use crate::contract::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

pub(crate) struct ClientCore {
    pub(crate) config: ClientConfig,
    pub(crate) engine: Arc<dyn Engine>,
    pub(crate) state: Mutex<CoreState>,
    pub(crate) cv: Condvar,
}

pub(crate) struct CoreState {
    pub(crate) client_state: ClientState,
    pub(crate) failure: Option<Failure>,
    pub(crate) close_report: Option<CloseOutcome>,
    pub(crate) conversations: BTreeMap<ConversationId, ConversationCore>,
    pub(crate) next_input: u64,
    pub(crate) next_conversation: u64,
    pub(crate) next_sub: u64,
}

pub(crate) struct ConversationCore {
    /// 运行组件为这个会话开通的通道；内部会话实例在通道背后，SDK 不持有也不感知。
    pub(crate) channel: Arc<dyn ConversationChannel>,
    pub(crate) state: ConversationState,
    pub(crate) next_seq: u64,
    pub(crate) outcomes: BTreeMap<InputId, SettledOutcome>,
    pub(crate) in_flight: BTreeSet<InputId>,
    pub(crate) pending: BTreeMap<RequestId, (Option<InputId>, RequestKind)>,
    /// 已送达运行组件序号到公开序号的对应关系，用于 `Duplicate` 信号换算。
    pub(crate) engine_seq_map: BTreeMap<u64, u64>,
    pub(crate) subs: Vec<SubEntry>,
}

pub(crate) struct SubEntry {
    pub(crate) id: u64,
    pub(crate) observer: Box<dyn EventObserver>,
    pub(crate) status: SubscriptionStatus,
}

fn new_conversation_core(channel: Arc<dyn ConversationChannel>) -> ConversationCore {
    ConversationCore {
        channel,
        state: ConversationState::Ready,
        next_seq: 1,
        outcomes: BTreeMap::new(),
        in_flight: BTreeSet::new(),
        pending: BTreeMap::new(),
        engine_seq_map: BTreeMap::new(),
        subs: Vec::new(),
    }
}

pub(crate) fn open(config: ClientConfig, engine: Arc<dyn Engine>) -> Arc<ClientCore> {
    let core = Arc::new(ClientCore {
        config,
        engine: engine.clone(),
        state: Mutex::new(CoreState {
            client_state: ClientState::Ready,
            failure: None,
            close_report: None,
            conversations: BTreeMap::new(),
            next_input: 0,
            next_conversation: 0,
            next_sub: 0,
        }),
        cv: Condvar::new(),
    });
    // F01：启动失败必须体现在入口状态上，而不是看似可用。
    if let Err(fail) = engine.start(&core.config) {
        let mut st = core.state.lock().unwrap();
        st.client_state = ClientState::Failed;
        st.failure = Some(Failure {
            kind: fail.kind,
            message: fail.message,
        });
    }
    core
}

/// 一个会话的事件回传入口：事件属于哪个会话由 sink 决定，运行组件无法把事件标到别的会话上。
fn sink_for(core: &Arc<ClientCore>, id: &ConversationId) -> RawEventSink {
    let weak = Arc::downgrade(core);
    let id = id.clone();
    Arc::new(move |raw| {
        if let Some(core) = weak.upgrade() {
            deliver_raw(&core, &id, raw);
        }
    })
}

/// 签发会话标识。最简实现用递增序号并跳过已占用的标识（恢复得到的会话沿用原标识）。
fn issue_conversation_id(st: &mut CoreState) -> ConversationId {
    loop {
        st.next_conversation += 1;
        let id = format!("s{}", st.next_conversation);
        if !st.conversations.contains_key(&id) {
            return id;
        }
    }
}

fn describe(core: &Arc<ClientCore>) -> EngineDescription {
    core.engine.describe(&core.config)
}

pub(crate) fn client_state(core: &Arc<ClientCore>) -> ClientState {
    core.state.lock().unwrap().client_state
}

pub(crate) fn client_failure(core: &Arc<ClientCore>) -> Option<Failure> {
    core.state.lock().unwrap().failure.clone()
}

pub(crate) fn effective_config(core: &Arc<ClientCore>) -> EffectiveConfig {
    describe(core).effective_config
}

pub(crate) fn version_info(core: &Arc<ClientCore>) -> VersionInfo {
    VersionInfo {
        sdk: env!("CARGO_PKG_VERSION").to_string(),
        engine: describe(core).version,
    }
}

pub(crate) fn capabilities(core: &Arc<ClientCore>) -> Capabilities {
    let caps = describe(core).capabilities;
    if !caps.reported {
        // F09-S7：运行组件不报告能力时给出缺失标记，而不是假装有能力。
        return Capabilities {
            reported: false,
            names: BTreeSet::new(),
            unknown: BTreeMap::new(),
        };
    }
    // F09-S2：未知能力值被保留，不导致失败。
    Capabilities {
        reported: true,
        names: caps.names.into_iter().collect(),
        unknown: caps.unknown,
    }
}

pub(crate) fn cancel_scope(core: &Arc<ClientCore>) -> CancelScope {
    describe(core).cancel_scope
}

pub(crate) fn create_conversation(core: &Arc<ClientCore>) -> Result<Conversation, SdkError> {
    let mut st = core.state.lock().unwrap();
    match st.client_state {
        ClientState::Failed => {
            return Err(SdkError::new(ErrorKind::Startup, "client failed to start"));
        }
        ClientState::Closed => return Err(SdkError::new(ErrorKind::Closed, "client is closed")),
        ClientState::Ready => {}
    }
    let id = issue_conversation_id(&mut st);
    let channel = match core.engine.open(&id, sink_for(core, &id)) {
        Ok(channel) => channel,
        Err(fail) => return Err(SdkError::new(ErrorKind::Startup, &fail.message)),
    };
    st.conversations
        .insert(id.clone(), new_conversation_core(channel));
    Ok(Conversation {
        core: core.clone(),
        id,
    })
}

pub(crate) fn resume_conversation(
    core: &Arc<ClientCore>,
    id: &str,
    timeout: Timeout,
) -> Result<Conversation, ResumeError> {
    let mut st = core.state.lock().unwrap();
    match st.client_state {
        ClientState::Failed => {
            return Err(ResumeError::Sdk(SdkError::new(
                ErrorKind::Startup,
                "client failed to start",
            )));
        }
        ClientState::Closed => {
            return Err(ResumeError::Sdk(SdkError::new(
                ErrorKind::Closed,
                "client is closed",
            )));
        }
        ClientState::Ready => {}
    }
    let id: ConversationId = id.to_string();
    // 同一入口内仍在使用的会话不能再恢复一份，避免两个句柄写同一个会话。
    if st
        .conversations
        .get(&id)
        .is_some_and(|c| c.state == ConversationState::Ready)
    {
        return Err(ResumeError::Occupied);
    }
    // F07：恢复沿用调用方持有的会话标识；待答请求不恢复，失败时不创建替代会话。
    // 恢复期限由调用方给出并原样交给运行组件；超时作为失败返回，不登记会话。
    let channel = core.engine.resume(&id, sink_for(core, &id), timeout)?;
    st.conversations
        .insert(id.clone(), new_conversation_core(channel));
    Ok(Conversation {
        core: core.clone(),
        id,
    })
}

pub(crate) fn extensions(core: &Arc<ClientCore>) -> Vec<ExtensionInfo> {
    describe(core).extensions
}

pub(crate) fn effective_tools(core: &Arc<ClientCore>) -> BTreeSet<String> {
    describe(core).tools
}

pub(crate) fn trust_boundary(core: &Arc<ClientCore>) -> TrustBoundary {
    describe(core).trust_boundary
}

pub(crate) fn diagnostics(core: &Arc<ClientCore>) -> Diagnostics {
    let raw = describe(core).diagnostics;
    let limit = core.config.diagnostics_limit;
    let count = raw.chars().count();
    if count > limit {
        // F10-S1：摘要长度有界，截断时标明截断。
        let tail: String = raw.chars().skip(count - limit).collect();
        Diagnostics {
            tail,
            truncated: true,
            limit,
        }
    } else {
        Diagnostics {
            tail: raw,
            truncated: false,
            limit,
        }
    }
}

pub(crate) fn test_support(core: &Arc<ClientCore>) -> TestSupport {
    describe(core).test_support
}

pub(crate) fn entry_status(core: &Arc<ClientCore>, entry: &EntryName) -> EntryStatus {
    describe(core).entry_status(entry)
}

pub(crate) fn close_client(core: &Arc<ClientCore>, grace: Timeout) -> CloseOutcome {
    let mut st = core.state.lock().unwrap();
    // Failed 与 Closed 都是终态：启动失败的入口关闭时不改变状态，也不调用未启动的运行组件。
    if st.client_state == ClientState::Failed {
        return CloseOutcome::completed();
    }
    // F06-S3：关闭可重复调用，得到同一结果。
    if let Some(report) = &st.close_report {
        return report.clone();
    }
    st.client_state = ClientState::Closed;
    let ids: Vec<ConversationId> = st.conversations.keys().cloned().collect();
    for id in ids {
        if let Some(sess) = st.conversations.get_mut(&id) {
            sess.state = ConversationState::Closed;
            // N03-S3：关闭时仍在运行的工作以结果未知结束，不让调用方拿到没有结局的输入。
            for input_id in std::mem::take(&mut sess.in_flight) {
                sess.outcomes.entry(input_id).or_insert(SettledOutcome {
                    outcome: Outcome::Unknown {
                        cause: Some(SdkError::new(
                            ErrorKind::Closed,
                            "client closed while work was in flight",
                        )),
                    },
                    attribution: Attribution::Own,
                });
            }
            end_all_subs(sess, CloseReason::ClientClosed);
        }
    }
    drop(st);
    // 关闭期限由调用方给出并原样交给运行组件；无论返回哪种结局，入口都保持 Closed。
    let report = core.engine.shutdown(grace);
    let mut st = core.state.lock().unwrap();
    st.close_report = Some(report.clone());
    core.cv.notify_all();
    report
}

// ---------------------------------------------------------------- 事件分发

fn deliver_item(sess: &mut ConversationCore, item: &StreamItem) {
    for sub in sess.subs.iter_mut() {
        if sub.status != SubscriptionStatus::Active {
            continue;
        }
        // 最简实现在持有入口状态锁时同步调用观察者，调用发生在触发送达的线程上；
        // 观察者不得重入同一入口的方法，也不得获取触发线程已持有的调用方锁。
        // F08-S6：消费回调失败时该订阅终止并记录原因；工作不受影响。
        if let Err(reason) = (sub.observer).on_item(item) {
            sub.status = SubscriptionStatus::Failed { reason };
        }
    }
}

fn end_all_subs(sess: &mut ConversationCore, reason: CloseReason) {
    for sub in sess.subs.iter_mut() {
        if sub.status == SubscriptionStatus::Active {
            let _ = (sub.observer).on_item(&StreamItem::Signal(StreamSignal::Closed { reason }));
            sub.status = SubscriptionStatus::Ended { reason };
        }
    }
}

// F04-S6：公开序号由 SDK 顺序分配；运行组件信号只换算已送达事件的派生序号。
fn translate_signal(sess: &ConversationCore, signal: RawSignal) -> Option<StreamSignal> {
    match signal {
        RawSignal::Duplicate { engine_seq } => sess
            .engine_seq_map
            .get(&engine_seq)
            .map(|seq| StreamSignal::Duplicate { seq: *seq }),
        RawSignal::Late { input } => Some(StreamSignal::Late { input }),
        RawSignal::Gap { missed } => Some(StreamSignal::Gap { missed }),
        RawSignal::Overflow { dropped } => Some(StreamSignal::Overflow { dropped }),
        RawSignal::Truncated => Some(StreamSignal::Truncated),
        RawSignal::Closed { reason } => Some(StreamSignal::Closed { reason }),
    }
}

fn deliver_raw(core: &Arc<ClientCore>, id: &ConversationId, raw: RawEvent) {
    let mut st = core.state.lock().unwrap();
    // N03：关闭后到达的迟到事件不复活入口。
    if st.client_state != ClientState::Ready {
        return;
    }
    let Some(sess) = st.conversations.get_mut(id) else {
        return;
    };
    // F07-S4：旧句柄的订阅不再收到新会话事件；N03 关闭后的会话不再产生事件。
    // F02-S4：已终止的会话不再接收运行组件事件。
    if matches!(
        sess.state,
        ConversationState::Replaced | ConversationState::Closed | ConversationState::Terminated
    ) {
        return;
    }
    match raw.kind {
        RawKind::Signal(signal) => {
            // F04-S6：运行组件信号里的序号换算为公开事件序号，与观察者看到的 Event.seq 同一命名空间。
            if let Some(signal) = translate_signal(sess, signal) {
                match &signal {
                    StreamSignal::Overflow { .. } => {
                        deliver_item(sess, &StreamItem::Signal(signal));
                        end_all_subs(sess, CloseReason::Overflow);
                    }
                    StreamSignal::Truncated => {
                        deliver_item(sess, &StreamItem::Signal(signal));
                        end_all_subs(sess, CloseReason::Truncated);
                    }
                    StreamSignal::Closed { reason } => {
                        // 运行组件报告的关闭同样终止订阅，避免信号与订阅状态矛盾。
                        end_all_subs(sess, *reason);
                    }
                    _ => deliver_item(sess, &StreamItem::Signal(signal)),
                }
            }
        }
        RawKind::Event {
            seq: engine_seq,
            kind,
        } => {
            // F04/F04-S6：公开序号由 SDK 顺序分配；记录运行组件序号与公开序号的对应关系供 Duplicate 信号换算。
            let seq = sess.next_seq;
            sess.next_seq += 1;
            sess.engine_seq_map.insert(engine_seq, seq);
            let input = raw.input.clone();
            let kind = match kind {
                RawEventKind::InteractionRequested { mut request } => {
                    // 请求的会话与关联输入以事件外层为准，避免同一事实两个来源不一致。
                    request.conversation = id.clone();
                    request.input = raw.input.clone();
                    if core.config.responder == ResponderChoice::None {
                        // F05-S4：没有回答方时不把请求交给审批与回答方，只记录自动裁决类别。
                        EventKind::InteractionResolved {
                            request: request.id.clone(),
                            resolution: Resolution::Auto {
                                basis: AutoBasis::Unattended,
                            },
                        }
                    } else {
                        sess.pending.insert(
                            request.id.clone(),
                            (request.input.clone(), request.kind.clone()),
                        );
                        EventKind::InteractionRequested { request }
                    }
                }
                RawEventKind::InteractionResolved {
                    request,
                    resolution,
                } => {
                    sess.pending.remove(&request);
                    EventKind::InteractionResolved {
                        request,
                        resolution,
                    }
                }
                RawEventKind::InvalidInteractionRequest { request, reason } => {
                    // F05-S9：无效交互请求不被登记为待答，也不静默通过；关联输入以错误结果结束并带原因。
                    sess.pending.remove(&request);
                    let settled = SettledOutcome {
                        outcome: Outcome::Failed {
                            kind: OutcomeFailure::Error,
                            reason: format!("invalid interaction request: {reason}"),
                        },
                        attribution: Attribution::Own,
                    };
                    if let Some(input_id) = &input {
                        sess.in_flight.remove(input_id);
                        sess.pending.retain(|_, (req_input, _)| {
                            req_input.as_deref() != Some(input_id.as_str())
                        });
                        sess.outcomes.insert(input_id.clone(), settled.clone());
                    }
                    core.cv.notify_all();
                    EventKind::Outcome { settled }
                }
                RawEventKind::Outcome { settled } => {
                    if let Some(input_id) = &input {
                        sess.in_flight.remove(input_id);
                        // F05-S3：输入结束后，其未答请求不再接受回复。
                        let stale: Vec<RequestId> = sess
                            .pending
                            .iter()
                            .filter(|(_, (req_input, _))| {
                                req_input.as_deref() == Some(input_id.as_str())
                            })
                            .map(|(id, _)| id.clone())
                            .collect();
                        for id in stale {
                            sess.pending.remove(&id);
                        }
                        sess.outcomes.insert(input_id.clone(), settled.clone());
                    }
                    core.cv.notify_all();
                    EventKind::Outcome { settled }
                }
                RawEventKind::StateChanged { state } => {
                    if state == ConversationState::Terminated {
                        sess.state = ConversationState::Terminated;
                        // F02-S4：运行组件退出时，仍在执行的输入以带原因的终止结果结束。
                        let running: Vec<InputId> = sess.in_flight.iter().cloned().collect();
                        for input_id in running {
                            sess.outcomes.insert(
                                input_id,
                                SettledOutcome {
                                    outcome: Outcome::Failed {
                                        kind: OutcomeFailure::Error,
                                        reason: "engine exited while input was in flight".into(),
                                    },
                                    attribution: Attribution::Own,
                                },
                            );
                        }
                        sess.in_flight.clear();
                        sess.pending.clear();
                        core.cv.notify_all();
                    }
                    EventKind::StateChanged { state }
                }
                RawEventKind::Started => EventKind::Started,
                RawEventKind::Progress { text } => EventKind::Progress { text },
            };
            let event = Event {
                seq,
                conversation: id.clone(),
                input,
                durable: raw.durable,
                kind,
            };
            deliver_item(sess, &StreamItem::Event(event));
        }
    }
}

// ---------------------------------------------------------------- 会话操作

fn require_active_client(st: &CoreState) -> Result<(), SdkError> {
    match st.client_state {
        ClientState::Ready => Ok(()),
        ClientState::Failed => Err(SdkError::new(ErrorKind::Startup, "client failed to start")),
        ClientState::Closed => Err(SdkError::new(ErrorKind::Closed, "client is closed")),
    }
}

pub(crate) fn conversation_state(core: &Arc<ClientCore>, id: &ConversationId) -> ConversationState {
    let st = core.state.lock().unwrap();
    st.conversations
        .get(id)
        .map(|s| s.state)
        .unwrap_or(ConversationState::Closed)
}

pub(crate) fn conversation_outcome(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    input_id: &str,
) -> Option<SettledOutcome> {
    let st = core.state.lock().unwrap();
    st.conversations
        .get(id)
        .and_then(|s| s.outcomes.get(input_id).cloned())
}

pub(crate) fn submit(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    input: Input,
    delivery: Delivery,
) -> Submission {
    let mut st = core.state.lock().unwrap();
    st.next_input += 1;
    let input_id = format!("in-{}", st.next_input);
    let reject = |kind: RejectedKind, reason: &str| Submission {
        input_id: input_id.clone(),
        disposition: Disposition::Rejected {
            kind,
            reason: reason.into(),
        },
    };
    // F06-S3 / N03：关闭后的入口拒绝新提交并说明已关闭。
    if st.client_state == ClientState::Closed {
        return reject(RejectedKind::Closed, "client is closed");
    }
    if st.client_state == ClientState::Failed {
        return reject(RejectedKind::StartupFailed, "client failed to start");
    }
    let Some(sess) = st.conversations.get_mut(id) else {
        return reject(
            RejectedKind::ConversationInactive,
            "conversation does not exist",
        );
    };
    if sess.state != ConversationState::Ready {
        let reason = match sess.state {
            ConversationState::Replaced => "conversation was replaced",
            ConversationState::Closed => "conversation is closed",
            ConversationState::Terminated => "conversation terminated: engine exited",
            ConversationState::Ready => unreachable!(),
        };
        return reject(RejectedKind::ConversationInactive, reason);
    }
    let busy = !sess.in_flight.is_empty();
    // F03-S4：只支持单次输入的会话在运行中拒绝补充输入。
    if core.config.single_shot && busy {
        return reject(
            RejectedKind::SingleShot,
            "conversation accepts a single input",
        );
    }
    // F03-S3：要求显式选择而后未指定语义时拒绝，前一次工作不受影响。
    if delivery == Delivery::Unspecified
        && busy
        && core.config.delivery_policy == DeliveryPolicy::ExplicitRequired
    {
        return reject(
            RejectedKind::DeliveryRequired,
            "supplemental input needs an explicit delivery: after current, into current or new work",
        );
    }
    // 运行中且未指定语义、策略允许默认处置时，按“当前工作结束后执行”交给运行组件。
    let forwarded = match delivery {
        Delivery::Unspecified if busy => Delivery::AfterCurrent,
        other => other,
    };
    let disposition = sess.channel.submit(&input_id, &input, forwarded);
    let accepted = !matches!(disposition, Disposition::Rejected { .. });
    // F03：处置结果附带生效语义（Started 带 EffectiveDelivery，Waiting 即等待当前工作结束），提交方与观察方看到的是实际语义。
    if accepted {
        sess.in_flight.insert(input_id.clone());
    }
    let seq = sess.next_seq;
    sess.next_seq += 1;
    let event = Event {
        seq,
        conversation: id.clone(),
        input: Some(input_id.clone()),
        // SDK 生成的提交事件不是持久化确认。
        durable: false,
        kind: EventKind::Submitted {
            disposition: disposition.clone(),
        },
    };
    deliver_item(sess, &StreamItem::Event(event));
    Submission {
        input_id,
        disposition,
    }
}

pub(crate) fn wait(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    submission: &Submission,
    timeout: Timeout,
) -> WaitOutcome {
    let deadline = Instant::now() + timeout.duration();
    let mut st = core.state.lock().unwrap();
    loop {
        let Some(sess) = st.conversations.get(id) else {
            return WaitOutcome::Error(SdkError::new(
                ErrorKind::Closed,
                "conversation does not exist",
            ));
        };
        if let Some(settled) = sess.outcomes.get(&submission.input_id) {
            return WaitOutcome::Completed(settled.clone());
        }
        // F02：被拒绝的输入不会出现结果。
        if matches!(submission.disposition, Disposition::Rejected { .. }) {
            return WaitOutcome::NotAccepted;
        }
        if st.client_state == ClientState::Closed || sess.state == ConversationState::Closed {
            return WaitOutcome::Error(SdkError::new(ErrorKind::Closed, "client is closed"));
        }
        let now = Instant::now();
        if now >= deadline {
            // F08-S4：本地等待超时；工作未被取消，结果仍可能未知。
            return WaitOutcome::TimedOut;
        }
        let (guard, _) = core.cv.wait_timeout(st, deadline - now).unwrap();
        st = guard;
    }
}

pub(crate) fn subscribe(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    observer: Box<dyn EventObserver>,
) -> Result<Subscription, SdkError> {
    let mut st = core.state.lock().unwrap();
    require_active_client(&st)?;
    let sess = st
        .conversations
        .get_mut(id)
        .ok_or_else(|| SdkError::new(ErrorKind::Closed, "conversation does not exist"))?;
    if matches!(
        sess.state,
        ConversationState::Replaced | ConversationState::Closed
    ) {
        return Err(SdkError::new(
            ErrorKind::Closed,
            "conversation is no longer active",
        ));
    }
    st.next_sub += 1;
    let sub_id = st.next_sub;
    let sess = st.conversations.get_mut(id).unwrap();
    sess.subs.push(SubEntry {
        id: sub_id,
        observer,
        status: SubscriptionStatus::Active,
    });
    Ok(Subscription {
        core: core.clone(),
        conversation: id.clone(),
        id: sub_id,
    })
}

pub(crate) fn close_subscription(core: &Arc<ClientCore>, id: &ConversationId, sub_id: u64) {
    let mut st = core.state.lock().unwrap();
    let Some(sess) = st.conversations.get_mut(id) else {
        return;
    };
    // F06-S5：只结束这一个订阅，不影响其他订阅、客户端或工作。
    if let Some(sub) = sess
        .subs
        .iter_mut()
        .find(|s| s.id == sub_id && s.status == SubscriptionStatus::Active)
    {
        let _ = (sub.observer).on_item(&StreamItem::Signal(StreamSignal::Closed {
            reason: CloseReason::SubscriptionEnded,
        }));
        sub.status = SubscriptionStatus::Ended {
            reason: CloseReason::SubscriptionEnded,
        };
    }
}

pub(crate) fn subscription_status(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    sub_id: u64,
) -> SubscriptionStatus {
    let st = core.state.lock().unwrap();
    st.conversations
        .get(id)
        .and_then(|s| s.subs.iter().find(|x| x.id == sub_id))
        .map(|s| s.status.clone())
        .unwrap_or(SubscriptionStatus::Ended {
            reason: CloseReason::SubscriptionEnded,
        })
}

pub(crate) fn history(
    core: &Arc<ClientCore>,
    id: &ConversationId,
) -> Result<History, HistoryError> {
    let st = core.state.lock().unwrap();
    let Some(sess) = st.conversations.get(id) else {
        return Err(HistoryError::Invalidated);
    };
    // F07-S4：旧句柄读取历史得到失效结果。
    if sess.state == ConversationState::Replaced {
        return Err(HistoryError::Invalidated);
    }
    // F04-S5：没有配置存储时给出明确不可用，而不是伪装为完整历史。
    if core.config.storage == StorageChoice::None {
        return Err(HistoryError::Unavailable);
    }
    sess.channel.history()
}

pub(crate) fn cancel(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    grace: Timeout,
) -> Result<CancelOutcome, SdkError> {
    let st = core.state.lock().unwrap();
    require_active_client(&st)?;
    // F09-S6：已拒绝的废弃入口给出替代说明，不部分生效。
    if let EntryStatus::Deprecated {
        replacement,
        usable: false,
    } = describe(core).entry_status(&ENTRY_CANCEL)
    {
        let message = match replacement {
            Some(r) => format!("cancel is deprecated; use {r}"),
            None => "cancel is deprecated and no longer available".into(),
        };
        return Err(SdkError::new(ErrorKind::Unsupported, &message));
    }
    let caps = describe(core).capabilities;
    // F09-S3：运行组件明确报告不支持该能力时拒绝，不静默降级；未报告时按能力未知放行由运行组件裁决。
    if caps.status(ENTRY_CANCEL.name()) == CapabilityStatus::Unsupported {
        return Err(SdkError::new(
            ErrorKind::Unsupported,
            "engine does not support cancel",
        ));
    }
    let sess = st
        .conversations
        .get(id)
        .ok_or_else(|| SdkError::new(ErrorKind::Closed, "conversation does not exist"))?;
    match sess.state {
        ConversationState::Replaced => {
            return Err(SdkError::new(
                ErrorKind::Replaced,
                "conversation was replaced",
            ));
        }
        ConversationState::Closed => {
            return Err(SdkError::new(
                ErrorKind::Closed,
                "conversation is no longer active",
            ));
        }
        _ => {}
    }
    let channel = sess.channel.clone();
    drop(st);
    // 优雅停止期限由调用方给出，原样交给运行组件执行“期限内收尾、超期强制停止”。
    let ack = channel.cancel(grace);
    if ack.accepted {
        // F06-S2：非会话级取消时，影响范围随回执可见。
        Ok(CancelOutcome::Accepted {
            scope: describe(core).cancel_scope,
        })
    } else {
        Ok(CancelOutcome::Rejected {
            reason: ack.reason.unwrap_or_else(|| "cancel was rejected".into()),
        })
    }
}

fn validate_reply(kind: &RequestKind, reply: &Reply) -> Result<(), String> {
    if matches!(reply, Reply::Cancel) {
        return Ok(());
    }
    match (kind, reply) {
        (RequestKind::Approval { .. }, Reply::Approve | Reply::Deny) => Ok(()),
        (RequestKind::Approval { .. }, _) => {
            Err("approval request expects Approve, Deny or Cancel".into())
        }
        (RequestKind::Question { required, .. }, Reply::Answer(text)) => {
            // F05-S7：缺少必答项的回复无效。
            if *required && text.trim().is_empty() {
                Err("required answer is empty".into())
            } else {
                Ok(())
            }
        }
        (RequestKind::Question { .. }, _) => {
            Err("question request expects Answer or Cancel".into())
        }
        (RequestKind::Form { fields }, Reply::Form(values)) => {
            for field in fields {
                if field.required && values.get(&field.name).is_none_or(|v| v.trim().is_empty()) {
                    return Err(format!("required field '{}' is missing", field.name));
                }
            }
            Ok(())
        }
        (RequestKind::Form { .. }, _) => Err("form request expects Form or Cancel".into()),
    }
}

pub(crate) fn respond(
    core: &Arc<ClientCore>,
    id: &ConversationId,
    request_id: &str,
    reply: Reply,
) -> ReplyResult {
    let mut st = core.state.lock().unwrap();
    let Some(sess) = st.conversations.get_mut(id) else {
        return ReplyResult::Ignored {
            reason: "conversation does not exist".into(),
        };
    };
    // F07-S3 / N03-S2：旧会话或已关闭会话的回复被忽略。
    if sess.state != ConversationState::Ready {
        return ReplyResult::Ignored {
            reason: "request belongs to a conversation that is no longer active".into(),
        };
    }
    // F05-S3：迟到、重复或不属于待答请求的回复被忽略。
    let Some((_, kind)) = sess.pending.get(request_id) else {
        return ReplyResult::Ignored {
            reason: "request is not pending".into(),
        };
    };
    if let Err(reason) = validate_reply(kind, &reply) {
        return ReplyResult::Invalid { reason };
    }
    let pending = sess.pending.remove(request_id);
    let channel = sess.channel.clone();
    drop(st);
    let result = channel.respond(&request_id.to_string(), &reply);
    // 运行组件返回 Invalid 时按“无效回复不消耗请求”保留待答请求。
    if matches!(result, ReplyResult::Invalid { .. })
        && let Some(entry) = pending
    {
        let mut st = core.state.lock().unwrap();
        if let Some(sess) = st.conversations.get_mut(id) {
            sess.pending.insert(request_id.to_string(), entry);
        }
    }
    result
}

pub(crate) fn replace_conversation(
    core: &Arc<ClientCore>,
    id: &ConversationId,
) -> Result<Conversation, SdkError> {
    let mut st = core.state.lock().unwrap();
    require_active_client(&st)?;
    // 废弃且不可用的入口与 cancel 一致：给出替代说明，不部分生效。
    if let EntryStatus::Deprecated {
        replacement,
        usable: false,
    } = describe(core).entry_status(&ENTRY_REPLACE)
    {
        let message = match replacement {
            Some(r) => format!("replace is deprecated; use {r}"),
            None => "replace is deprecated and no longer available".into(),
        };
        return Err(SdkError::new(ErrorKind::Unsupported, &message));
    }
    let caps = describe(core).capabilities;
    if caps.status(ENTRY_REPLACE.name()) == CapabilityStatus::Unsupported {
        return Err(SdkError::new(
            ErrorKind::Unsupported,
            "engine does not support replace",
        ));
    }
    match st.conversations.get(id).map(|s| s.state) {
        Some(ConversationState::Ready) => {}
        Some(ConversationState::Replaced) => {
            return Err(SdkError::new(
                ErrorKind::Replaced,
                "conversation was replaced",
            ));
        }
        _ => {
            return Err(SdkError::new(
                ErrorKind::Closed,
                "conversation is no longer active",
            ));
        }
    }
    // 接替会话的标识同样由 SDK 签发，运行组件不决定调用方看到的标识。
    let new_id = issue_conversation_id(&mut st);
    let old_channel = st.conversations.get(id).unwrap().channel.clone();
    let channel = old_channel.replace(&new_id, sink_for(core, &new_id))?;
    let old = st.conversations.get_mut(id).unwrap();
    old.state = ConversationState::Replaced;
    // F07-S4：旧订阅不再收到新会话事件。
    end_all_subs(old, CloseReason::Replaced);
    st.conversations
        .insert(new_id.clone(), new_conversation_core(channel));
    Ok(Conversation {
        core: core.clone(),
        id: new_id,
    })
}
