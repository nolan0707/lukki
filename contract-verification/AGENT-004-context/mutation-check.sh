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
  if ! perl -e 'alarm 60; exec @ARGV' cargo test -p agent004-context-contract --locked --no-run --quiet >/dev/null 2>&1; then
    echo "无效变异 ${label}（编译失败）"
    FAILED=1
    return
  fi
  if perl -e 'alarm 60; exec @ARGV' cargo test -p agent004-context-contract --locked --quiet >/dev/null 2>&1; then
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

run_mutation "未进入的资料不报告过滤" \
  'if !item.include {
                inclusions.push(MaterialInclusion {
                    material: item.id,
                    outcome: InclusionOutcome::Excluded(ExclusionReason::Filtered),
                });' \
  'if false {
                inclusions.push(MaterialInclusion {
                    material: item.id,
                    outcome: InclusionOutcome::Excluded(ExclusionReason::Filtered),
                });'

run_mutation "退役指令仍进入上下文" \
  '            if item.revision == RevisionKind::Retired {
                inclusions.push(MaterialInclusion {
                    material: item.id,
                    outcome: InclusionOutcome::Excluded(ExclusionReason::Retired),
                });
                continue;
            }' \
  '            if false {
                inclusions.push(MaterialInclusion {
                    material: item.id,
                    outcome: InclusionOutcome::Excluded(ExclusionReason::Retired),
                });
                continue;
            }'

run_mutation "声明与执行集合始终报告一致" \
  'let consistency = if visible_only.is_empty() && executable_only.is_empty() {' \
  'let consistency = if true {'

run_mutation "不一致的旧调用被标为对应" \
  '                let binding = if call.implementation.is_some()
                    && call.implementation == expected
                    && snapshot.is_some()
                {' \
  '                let binding = if true {'

run_mutation "非溢出错误仍触发恢复" \
  '        if class != ErrorClass::Overflow {
            return Ok(ErrorOutcome::OrdinaryFailure);
        }' \
  '        if false {
            return Ok(ErrorOutcome::OrdinaryFailure);
        }'

run_mutation "重试不重新获取历史边界" \
  '                    retained: vec![
                        ConditionKind::ModelCapability,
                        ConditionKind::RouteConditions,
                        ConditionKind::ToolSnapshot,
                        ConditionKind::Instructions,
                    ],
                    refetched: vec![ConditionKind::HistoryBoundary],
                },
                current_input: None,
                consume_pending: true,
                update_budget: true,
            },
        )?;
        let record = AttemptRecord {
            step,
            attempt: next_attempt,
            snapshot: built.snapshot.clone(),
            context: built.context.clone(),
            conditions: built.conditions.clone(),
            outcome: AttemptOutcome::Prepared,
        };
        let position = Self::step_index(&inner, step)?;
        inner.steps[position].attempts.push(record);
        inner.steps[position].model = model;' \
  '                    retained: vec![
                        ConditionKind::ModelCapability,
                        ConditionKind::RouteConditions,
                        ConditionKind::ToolSnapshot,
                        ConditionKind::Instructions,
                    ],
                    refetched: vec![],
                },
                current_input: None,
                consume_pending: true,
                update_budget: true,
            },
        )?;
        let record = AttemptRecord {
            step,
            attempt: next_attempt,
            snapshot: built.snapshot.clone(),
            context: built.context.clone(),
            conditions: built.conditions.clone(),
            outcome: AttemptOutcome::Prepared,
        };
        let position = Self::step_index(&inner, step)?;
        inner.steps[position].attempts.push(record);
        inner.steps[position].model = model;'

run_mutation "溢出恢复压缩出现在第一次尝试" \
  '        let next_attempt = attempt_count as u32 + 1;' \
  '        let next_attempt = attempt_count as u32;'

run_mutation "取消后损失记录被清空" \
  '        if let Some(last) = inner.steps[position].attempts.last_mut()
            && last.outcome == AttemptOutcome::Prepared
        {
            last.outcome = AttemptOutcome::Cancelled;
        }
        Ok(())' \
  '        if let Some(last) = inner.steps[position].attempts.last_mut()
            && last.outcome == AttemptOutcome::Prepared
        {
            last.outcome = AttemptOutcome::Cancelled;
        }
        inner.steps[position].loss_records.clear();
        Ok(())'

run_mutation "模型选择变化立即生效" \
  '        inner.pending_model_selection = Some(model.to_owned());
        InputAcceptance { effective_at }' \
  '        inner.current_model = Some(model.to_owned());
        InputAcceptance { effective_at }'

run_mutation "未报告的 Provider 用量显示为零" \
  '.map_or(ProviderTokenState::Unknown, |usage| {' \
  '.map_or(ProviderTokenState::Reported(0), |usage| {'

run_mutation "内容编辑后估算仍标为有效" \
  '        let state = if current != snapshot.fingerprint {
            EstimateState::Stale
        } else {
            snapshot.state
        };' \
  '        let state = snapshot.state;'

run_mutation "UTF-8 字节当作 code point 计数" \
  'code_points += text.chars().count() as u64;' \
  'code_points += text.len() as u64;'

run_mutation "冲突不保留参与方" \
  'conflicts.push(ConflictView { parties });' \
  'conflicts.push(ConflictView { parties: Vec::new() });'

run_mutation "保存失败忽略不可用处置" \
  '            SaveResult::Failed => match fallback {' \
  '            SaveResult::Failed => match InlineFallback::RetainInline {'

run_mutation "失效读取被报告为读取失败" \
  '            ReferenceState::Invalidated(cause) => ReadResult::Invalidated(cause),' \
  '            ReferenceState::Invalidated(_cause) => ReadResult::ReadFailed,'

run_mutation "取消覆盖已失败的尝试" \
  '            && last.outcome == AttemptOutcome::Prepared' \
  '            && true'

run_mutation "已失败或已取消的尝试被错误报告覆盖" \
  '        if last.outcome != AttemptOutcome::Prepared {
            return Ok(ErrorOutcome::OrdinaryFailure);
        }' \
  '        if last.outcome == AttemptOutcome::Cancelled {
            return Ok(ErrorOutcome::OrdinaryFailure);
        }'

if [ "$FAILED" -ne 0 ]; then
  echo "变异检查未通过"
  exit 1
fi
echo "变异检查通过"
