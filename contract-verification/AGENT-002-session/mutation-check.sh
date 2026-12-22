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
  if ! perl -e 'alarm 60; exec @ARGV' cargo test -p agent002-session-contract --locked --no-run --quiet >/dev/null 2>&1; then
    echo "无效变异 ${label}（编译失败）"
    FAILED=1
    return
  fi
  if perl -e 'alarm 60; exec @ARGV' cargo test -p agent002-session-contract --locked --quiet >/dev/null 2>&1; then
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

run_mutation "中断保留待处理被报告为丢弃" \
  'InterruptRule::RetainPending => UnprocessedDisposition::RetainedPending,' \
  'InterruptRule::RetainPending => UnprocessedDisposition::Discarded,'

run_mutation "另行处理被报告为保留待处理" \
  'InterruptRule::HandleSeparately => UnprocessedDisposition::HandledSeparately,' \
  'InterruptRule::HandleSeparately => UnprocessedDisposition::RetainedPending,'

run_mutation "忙碌拒绝规则仍执行输入" \
  'AcceptanceRule::RejectWhileBusy => Disposition::Rejected(RejectReason::SessionRule),' \
  'AcceptanceRule::RejectWhileBusy => Disposition::ExecuteNow,'

run_mutation "所有权冲突被合并为写失败" \
  'Err(StorageError::OwnershipConflict) => {
                SubmitResult::failed(WriteError::OwnershipConflict)
            }' \
  'Err(StorageError::OwnershipConflict) => {
                SubmitResult::failed(WriteError::WriteFailed("冲突".into()))
            }'

run_mutation "关闭开始后仍接受新输入" \
  'if runtime.closing {' \
  'if false {'

run_mutation "关闭完成后句柄仍可用" \
  'runtime.closed = true;' \
  'runtime.closed = false;'

run_mutation "回退不检查版本冲突" \
  'if meta.version != runtime.observed_version {' \
  'if false {'

run_mutation "重复请求不回放第一次结果" \
  'return SubmitResult::replayed(entry.write_id, entry.disposition.clone());' \
  'return SubmitResult::accepted(entry.write_id, entry.disposition.clone());'

run_mutation "去重不区分会话与类型" \
  'if entry.scope.session == *id && entry.scope.kind == key.kind {' \
  'if true {'

run_mutation "未知事件被静默忽略" \
  'None => issues.push(ReadIssue::UnknownEvent {
                position: record.position,
            }),' \
  'None => {}'

run_mutation "尾部部分写入被报告为缺口" \
  'StorageAnomaly::PartialTail { prefix_end } => ReadIssue::PartialTail { prefix_end },' \
  'StorageAnomaly::PartialTail { .. } => ReadIssue::Gap { position: 0 },'

run_mutation "配置损坏仍报告恢复完成" \
  'ConfigRead::Corrupted => (
                    ScopeOutcome::Failed(RestoreFailure::ConfigCorrupted),' \
  'ConfigRead::Corrupted => (
                    ScopeOutcome::Completed,'

run_mutation "续跑阶段把工具结果错报为请求已发出" \
  'FactKind::ToolResult => Stage::ToolResult,' \
  'FactKind::ToolResult => Stage::RequestSent,'

run_mutation "分支包含切点之后的事实" \
  'facts.into_iter().filter(|f| f.position <= at).collect()' \
  'facts.into_iter().filter(|f| f.position >= at).collect()'

if [ "$FAILED" -ne 0 ]; then
  echo "变异检查未通过"
  exit 1
fi
echo "变异检查通过"
