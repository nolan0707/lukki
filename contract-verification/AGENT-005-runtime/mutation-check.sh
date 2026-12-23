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
  if ! perl -e 'alarm 60; exec @ARGV' cargo test -p agent005-runtime-contract --locked --no-run --quiet >/dev/null 2>&1; then
    echo "无效变异 ${label}（编译失败）"
    FAILED=1
    return
  fi
  if perl -e 'alarm 60; exec @ARGV' cargo test -p agent005-runtime-contract --locked --quiet >/dev/null 2>&1; then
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

run_mutation "已终态运行接受第二次终态" \
  '            if matches!(record.state, RunState::Terminal(_)) {
                return;
            }' \
  '            if false {
                return;
            }'

run_mutation "清理完成不被记录" \
  '            record.cleanup = CleanupState::Complete;' \
  '            record.cleanup = CleanupState::Pending;'

run_mutation "中断不阻止清理期新输入并入" \
  '                    state.cleaning = true;' \
  '                    state.cleaning = false;'

run_mutation "没有可中断点仍接受中断" \
  '                if !record.interruptible {' \
  '                if false {'

run_mutation "已结算请求接受第二次回复" \
  '                return ReplyOutcome::NotEffective(ReplyRejection::AlreadyClosed);' \
  '                let _ = 0;'

run_mutation "已取消请求接受迟到回复" \
  '                return ReplyOutcome::NotEffective(ReplyRejection::Cancelled);' \
  '                let _ = 0;'

run_mutation "超时被报告为已结算" \
  '            record.status = InteractionStatus::TimedOutPending;' \
  '            record.status = InteractionStatus::Closed(InteractionOutcome::Cancelled);
                let _ = 0;'

run_mutation "回复类型不符仍结算" \
  '            _ => return ReplyOutcome::NotEffective(ReplyRejection::KindMismatch),' \
  '            _ => InteractionOutcome::Cancelled,'

run_mutation "第二个写者不被拒绝" \
  '            Some(held) if held != &writer => {' \
  '            Some(held) if false => {'

run_mutation "容量上限不生效" \
  '        if let Some(capacity) = inner.config.capacity' \
  '        if let Some(capacity) = inner.config.capacity.filter(|_| false)'

run_mutation "清理期补充输入并入当前运行" \
  '            if supplemental.is_some() && !cleaning {' \
  '            if supplemental.is_some() {'

run_mutation "排队输入转为运行后不关联" \
  '        inner.run_for_input.insert(next.input, run);' \
  '        let _ = next.input;'

run_mutation "遥测丢失不记测量缺口" \
  '                if outcome == ExportOutcome::Lost {' \
  '                if false {'

run_mutation "运行结束不释放能力" \
  '                ReleaseCause::RunEnded(state),' \
  '                ReleaseCause::RuntimeClosed,'

run_mutation "历史不可读被报告为可读" \
  '            history: stored.history,' \
  '            history: HistoryAvailability::Readable,'

run_mutation "未完成执行记录不被认领" \
  '            self.core.ports.store.claim_execution(session, execution.id);' \
  '            let _ = execution.id;'

run_mutation "会话事件序号不递增" \
  '                *counter += 1;' \
  '                *counter += 0;'

run_mutation "关闭中仍接受新命令" \
  '            inner.state = RuntimeState::Closing;' \
  '            inner.state = RuntimeState::Open;'

run_mutation "关闭超时报告为清理完成" \
  '            CleanupOutcome::TimedOut' \
  '            CleanupOutcome::Complete'

run_mutation "重复状态通知不送达订阅者" \
  '        run_effects(core, vec![Effect::NotifyLive(LiveItem::Repeated { of })]);' \
  '        let _ = (core, of);'

run_mutation "无历史会话的 Continue 不被拒绝" \
  '                if !inner.runs.values().any(|record| record.session == session) {' \
  '                if false {'

run_mutation "关闭时排队输入不被丢弃" \
  '                    let discarded: Vec<QueuedInput> = state.queue.drain(..).collect();' \
  '                    let discarded: Vec<QueuedInput> = Vec::new();'

run_mutation "关闭后的记录不记为不可持久" \
  '                let outcome = if store_closed {
                    RecordOutcome::Failed
                } else {' \
  '                let outcome = if store_closed {
                    RecordOutcome::Stored
                } else {'

run_mutation "中断接受后运行仍为 Running" \
  '                record.cancel_requested = true;
                record.state = RunState::Cancelling;' \
  '                record.cancel_requested = true;'

if [ "$FAILED" -ne 0 ]; then
  echo "变异检查未通过"
  exit 1
fi
echo "变异检查通过"
