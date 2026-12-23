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
  if ! perl -e 'alarm 60; exec @ARGV' cargo test -p agent001-loop-contract --locked --no-run --quiet >/dev/null 2>&1; then
    echo "无效变异 ${label}（编译失败）"
    FAILED=1
    return
  fi
  if perl -e 'alarm 60; exec @ARGV' cargo test -p agent001-loop-contract --locked --quiet >/dev/null 2>&1; then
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

run_mutation "长度截断后仍执行工具" \
  'if resp.length_limited {' \
  'if false && resp.length_limited {'

run_mutation "不可恢复工具失败不结束 Turn" \
  'CallOutcome::Failed {
                        recoverable: false,
                        error,
                        ..
                    } => Some(error.message.clone()),' \
  'CallOutcome::Failed {
                        recoverable: false,
                        error,
                        ..
                    } => { let _ = error; None }'

run_mutation "整批终止不结束 Turn" \
  'let all_terminate = !outcomes.is_empty()' \
  'let all_terminate = false && !outcomes.is_empty()'

run_mutation "结算缺项不报失败" \
  'if settlement.outcomes.len() != valid.len() {' \
  'if false && settlement.outcomes.len() != valid.len() {'

run_mutation "预算限制不生效" \
  'if budget_used >= b {' \
  'if false && budget_used >= b {'

run_mutation "参数校验失败的调用进入执行" \
  'match config.tools.check(c) {' \
  'match Ok::<(), RejectReason>(()) {'

run_mutation "失败尝试提交时不写历史" \
  'match draft.commit(with_users(&pending_inputs, vec![TranscriptItem::FailedAttempt(err.message.clone())])) {' \
  'match draft.commit(with_users(&pending_inputs, vec![])) {'

run_mutation "响应取消的调用被报告为未报告" \
  '*cleanup = Cleanup::NotReported;' \
  'let _ = &cleanup;'

run_mutation "重试等待不被取消打断" \
  'if sleep_cancellable(d, cancel) {' \
  'if false && sleep_cancellable(d, cancel) {'

echo
if [ "$FAILED" -eq 0 ]; then
  echo "全部变异已被发现"
else
  echo "存在未被发现的变异"
fi
exit "$FAILED"
