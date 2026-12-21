#!/usr/bin/env bash
# 变异检查：逐个破坏 minimal.rs 里的一条规则，确认至少有一个用例失败或挂住。
# 每次变异前备份原文件，结束或中断时恢复；单次运行有 60 秒看门狗。
set -u

DIR="$(cd "$(dirname "$0")" && pwd)"
TARGET="$DIR/src/minimal.rs"
BACKUP="$(mktemp)"
cp "$TARGET" "$BACKUP"

restore() {
  cp "$BACKUP" "$TARGET"
  rm -f "$BACKUP"
}
trap restore EXIT INT TERM

run_mutation() {
  local label="$1"
  local old="$2"
  local new="$3"
  cp "$BACKUP" "$TARGET"
  if ! python3 - "$TARGET" "$old" "$new" <<'PY'
import sys
path, old, new = sys.argv[1], sys.argv[2], sys.argv[3]
text = open(path).read()
if text.count(old) != 1:
    sys.stderr.write(f"变异锚点不唯一或不存在：{old!r}\n")
    sys.exit(2)
open(path, "w").write(text.replace(old, new))
PY
  then
    echo "跳过  ${label}（锚点失效）"
    return
  fi
  if ! perl -e 'alarm 60; exec @ARGV' cargo test -p agent006-sdk-contract --locked --no-run --quiet >/dev/null 2>&1; then
    echo "无效变异 ${label}（编译失败）"
    FAILED=1
    return
  fi
  if perl -e 'alarm 60; exec @ARGV' cargo test -p agent006-sdk-contract --locked --quiet >/dev/null 2>&1; then
    echo "未发现 ${label}（用例全部通过）"
    FAILED=1
  else
    status=$?
    if [ "$status" -eq 142 ] || [ "$status" -eq 137 ]; then
      echo "已发现 ${label}（挂住，看门狗终止）"
    else
      echo "已发现 ${label}（用例失败）"
    fi
  fi
}

FAILED=0

run_mutation "启动失败不反映在入口状态" \
  'st.client_state = ClientState::Failed;' \
  'let _ = ClientState::Failed;'

run_mutation "失败的入口仍可创建会话" \
  'ClientState::Failed => {
            return Err(SdkError::new(ErrorKind::Startup, "client failed to start"));
        }' \
  'ClientState::Failed => {}'

run_mutation "未报告能力时假装有效" \
  '        return Capabilities {
            reported: false,' \
  '        return Capabilities {
            reported: true,'

run_mutation "未指定语义不按显式要求拒绝" \
  '&& core.config.delivery_policy == DeliveryPolicy::ExplicitRequired' \
  '&& false'

run_mutation "未指定语义不按默认当前工作结束后执行处置" \
  'Delivery::Unspecified if busy => Delivery::AfterCurrent,' \
  'Delivery::Unspecified if busy => Delivery::IntoCurrent,'

run_mutation "单次会话不拒绝补充输入" \
  'if core.config.single_shot && busy {' \
  'if false {'

run_mutation "新开工作被当成等待当前工作结束" \
  '    let forwarded = match delivery {
        Delivery::Unspecified if busy => Delivery::AfterCurrent,
        other => other,
    };' \
  '    let forwarded = match delivery {
        Delivery::Unspecified if busy => Delivery::AfterCurrent,
        Delivery::NewWork => Delivery::AfterCurrent,
        other => other,
    };'

run_mutation "关闭后拒绝类别错误" \
  'return reject(RejectedKind::Closed, "client is closed");' \
  'return reject(RejectedKind::StartupFailed, "client is closed");'

run_mutation "等待超时被当作错误" \
  'return WaitOutcome::TimedOut;' \
  'return WaitOutcome::Error(SdkError::new(ErrorKind::Timeout, "timeout"));'

run_mutation "被拒绝输入仍等待结果" \
  'return WaitOutcome::NotAccepted;' \
  'return WaitOutcome::TimedOut;'

run_mutation "事件序号不递增" \
  'let seq = sess.next_seq;
            sess.next_seq += 1;
            sess.engine_seq_map.insert(engine_seq, seq);' \
  'let seq = sess.next_seq;
            sess.engine_seq_map.insert(engine_seq, seq);'

run_mutation "实时事件总标为已持久化" \
  'durable: raw.durable,' \
  'durable: true,'

run_mutation "溢出不结束订阅" \
  '                        end_all_subs(sess, CloseReason::Overflow);' \
  ''

run_mutation "回调失败不标记订阅失败" \
  'if let Err(reason) = (sub.observer).on_item(item) {
            sub.status = SubscriptionStatus::Failed { reason };
        }' \
  'if let Err(_reason) = (sub.observer).on_item(item) {}'

run_mutation "无效回复被接受" \
  'if let Err(reason) = validate_reply(kind, &reply) {
        return ReplyResult::Invalid { reason };
    }' \
  'let _ = validate_reply(&kind, &reply);'

run_mutation "工作结束后仍接受旧请求回复" \
  'for id in stale {
                            sess.pending.remove(&id);
                        }' \
  'let _ = stale;'

run_mutation "无回答方仍转交请求" \
  'if core.config.responder == ResponderChoice::None {' \
  'if false {'

run_mutation "终止状态不落地" \
  'sess.state = ConversationState::Terminated;' \
  'sess.state = ConversationState::Ready;'

run_mutation "归属歧义被抹成自己的结果" \
  'sess.outcomes.insert(input_id.clone(), settled.clone());' \
  'sess.outcomes.insert(input_id.clone(), SettledOutcome { outcome: settled.outcome.clone(), attribution: Attribution::Own });'

run_mutation "重复关闭不返回同一结果" \
  '    if let Some(report) = &st.close_report {
        return report.clone();
    }' \
  '    // 跳过缓存'

run_mutation "关闭不标记会话关闭" \
  'sess.state = ConversationState::Closed;' \
  'sess.state = ConversationState::Ready;'

run_mutation "关闭不结算进行中的工作" \
  'for input_id in std::mem::take(&mut sess.in_flight) {' \
  'for input_id in Vec::<InputId>::new() {'

run_mutation "取消不把优雅期限交给运行组件" \
  'let ack = channel.cancel(grace);' \
  'let ack = channel.cancel(Timeout::ZERO);'

run_mutation "取消回执不带影响范围" \
  'scope: describe(core).cancel_scope,' \
  'scope: CancelScope::Conversation,'

run_mutation "关闭不把期限交给运行组件" \
  'let report = core.engine.shutdown(grace);' \
  'let report = core.engine.shutdown(Timeout::ZERO);'

run_mutation "关闭不把入口标记为 Closed" \
  '    st.client_state = ClientState::Closed;' \
  '    let _ = ClientState::Closed;'

run_mutation "恢复不把期限交给运行组件" \
  'let channel = core.engine.resume(&id, sink_for(core, &id), timeout)?;' \
  'let channel = core.engine.resume(&id, sink_for(core, &id), Timeout::ZERO)?;'

run_mutation "替换不使旧句柄失效" \
  'old.state = ConversationState::Replaced;' \
  'old.state = ConversationState::Ready;'

run_mutation "旧句柄仍可读历史" \
  'if sess.state == ConversationState::Replaced {
        return Err(HistoryError::Invalidated);
    }' \
  'if false {
        return Err(HistoryError::Invalidated);
    }'

run_mutation "无存储时伪装历史可用" \
  'if core.config.storage == StorageChoice::None {
        return Err(HistoryError::Unavailable);
    }' \
  'if false {
        return Err(HistoryError::Unavailable);
    }'

run_mutation "订阅关闭不标记结束" \
  'sub.status = SubscriptionStatus::Ended {
            reason: CloseReason::SubscriptionEnded,
        };' \
  'sub.status = SubscriptionStatus::Active;'

run_mutation "不支持的操作不拒绝" \
  'if caps.status(ENTRY_CANCEL.name()) == CapabilityStatus::Unsupported {' \
  'if false {'

run_mutation "废弃的 replace 入口仍可用" \
  '    if let EntryStatus::Deprecated {
        replacement,
        usable: false,
    } = describe(core).entry_status(&ENTRY_REPLACE)
    {' \
  '    if let EntryStatus::Deprecated {
        replacement,
        usable: true,
    } = describe(core).entry_status(&ENTRY_REPLACE)
    {'

run_mutation "已拒绝的废弃入口仍可用" \
  '    if let EntryStatus::Deprecated {
        replacement,
        usable: false,
    } = describe(core).entry_status(&ENTRY_CANCEL)
    {' \
  '    if let EntryStatus::Deprecated {
        replacement,
        usable: true,
    } = describe(core).entry_status(&ENTRY_CANCEL)
    {'

run_mutation "信号序号不换算为公开序号" \
  'StreamSignal::Duplicate { seq: *seq }' \
  'StreamSignal::Duplicate { seq: engine_seq }'

run_mutation "未知运行组件序号的重复信号不丢弃" \
  '        RawSignal::Duplicate { engine_seq } => sess
            .engine_seq_map
            .get(&engine_seq)
            .map(|seq| StreamSignal::Duplicate { seq: *seq }),' \
  '        RawSignal::Duplicate { engine_seq } => Some(StreamSignal::Duplicate { seq: engine_seq }),'

run_mutation "运行组件关闭信号不结束订阅" \
  '                        end_all_subs(sess, *reason);' \
  '                        let _ = reason;'

run_mutation "启动失败后关闭改写状态" \
  '    if st.client_state == ClientState::Failed {
        return CloseOutcome::completed();
    }' \
  '    // 不保留失败状态'

run_mutation "已终止会话仍分发事件" \
  '        ConversationState::Replaced | ConversationState::Closed | ConversationState::Terminated' \
  '        ConversationState::Replaced | ConversationState::Closed'

run_mutation "诊断截断不标记" \
  'truncated: true,' \
  'truncated: false,'

run_mutation "未知能力导致能力查询丢失" \
  'unknown: caps.unknown,' \
  'unknown: BTreeMap::new(),'

run_mutation "接替会话的事件回传到旧会话" \
  'let channel = old_channel.replace(&new_id, sink_for(core, &new_id))?;' \
  'let channel = old_channel.replace(&new_id, sink_for(core, id))?;'

run_mutation "新建会话与已恢复的会话重号" \
  '        if !st.conversations.contains_key(&id) {
            return id;
        }' \
  '        return id;'

run_mutation "使用中的会话可再恢复出第二个句柄" \
  '        .is_some_and(|c| c.state == ConversationState::Ready)' \
  '        .is_some_and(|c| c.state == ConversationState::Closed)'

run_mutation "恢复得到的会话不沿用调用方给出的标识" \
  '    let id: ConversationId = id.to_string();' \
  '    let id: ConversationId = format!("{id}-copy");'

run_mutation "无效交互请求不结算为错误结果" \
  '                        outcome: Outcome::Failed {
                            kind: OutcomeFailure::Error,
                            reason: format!("invalid interaction request: {reason}"),
                        },' \
  '                        outcome: Outcome::Failed {
                            kind: OutcomeFailure::Denied,
                            reason: format!("invalid interaction request: {reason}"),
                        },'

exit "$FAILED"
