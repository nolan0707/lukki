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
  if perl -e 'alarm 60; exec @ARGV' cargo test -p agent003-tools-contract --locked --quiet >/dev/null 2>&1; then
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

run_mutation "受理时不校验参数" \
  'validate_value(&decl.input_schema, &args, "", &mut errors);' \
  'let _ = (&decl.input_schema, &args, &mut errors);'

run_mutation "执行前不复核声明" \
  'if current_decl != decl {' \
  'if false {'

run_mutation "策略拒绝仍继续执行" \
  'Verdict::Reject { reason } => {
                settle_rejected(&shared, &id, RejectionKind::NotAdmitted, reason, Vec::new());
                return;
            }' \
  'Verdict::Reject { reason } => {
                let _ = reason;
                last_version = version;
            }'

run_mutation "改写参数后不重新校验" \
  'validate_value(&decl.input_schema, &new_args, "", &mut errors);' \
  'let _ = (&decl.input_schema, &new_args, &mut errors);'

run_mutation "改写同值也视为改写" \
  '&& new_args != argument' \
  '&& true'

run_mutation "互斥组不生效" \
  '        // 互斥组
        if let Some(group) = decl.exclusive_group.clone() {' \
  '        if let Some(group) = None::<String> {'

run_mutation "取消不生效" \
  'pub(crate) fn cancel_call(shared: &Shared, id: &CallId) {
    let snapshot = {' \
  'pub(crate) fn cancel_call(shared: &Shared, id: &CallId) {
    let _ = (shared, id);
    return;
    let snapshot = {'

run_mutation "超时不生效" \
  'fn timeout_call(shared: &Shared, id: &CallId) {
    let settlement = {' \
  'fn timeout_call(shared: &Shared, id: &CallId) {
    let _ = (shared, id);
    return;
    let settlement = {'

run_mutation "未知失败按确定失败处理" \
  'if failure.is_unknown() {' \
  'if false {'

run_mutation "恢复不区分是否已开始执行" \
  'let (terminal, state) = if fact.execution.is_some() {' \
  'let (terminal, state) = if false {'

run_mutation "改写方不参与" \
  'if let Some(rewriter) = shared.rewriter.clone() {' \
  'if let Some(rewriter) = None::<Arc<dyn ResultRewriter>> {'

run_mutation "改写方 panic 后丢弃原始内容" \
  '                diagnostic = Some("扩展干预方处理结果时失败".to_string());
                model_content = raw.model_content();' \
  '                diagnostic = Some("扩展干预方处理结果时失败".to_string());
                model_content = ModelContent::new(String::new());'

run_mutation "事实不保留原始结果" \
  '            original_result: Some(raw),' \
  '            original_result: None,'

run_mutation "输出截断不标记" \
  '        truncated,
    }
}' \
  '        truncated: false,
    }
}'

run_mutation "故障事件接收方不被移除" \
  'sinks.retain(|e| !failed.contains(&e.id));' \
  'let _ = failed;'

run_mutation "占有互斥组后不复核策略版本" \
  'if version_now != last_version {' \
  'if false {'

exit "$FAILED"
