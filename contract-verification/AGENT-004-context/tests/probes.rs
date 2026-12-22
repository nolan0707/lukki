//! 探针用例：错误输入、边界值与契约不变量。

use agent004_context_contract::contract::*;
use agent004_context_contract::stubs::*;

#[test]
fn probe_unknown_step_and_attempt_errors() {
    let harness = Harness::new();
    assert_eq!(
        harness.caller.retry(StepId(99)).unwrap_err(),
        ContextError::UnknownStep(StepId(99))
    );
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    assert_eq!(
        harness.observer.attempt(result.step, 9).unwrap_err(),
        ContextError::UnknownAttempt {
            step: result.step,
            attempt: 9
        }
    );
    assert_eq!(
        harness.caller.loss_records(StepId(42)).unwrap_err(),
        ContextError::UnknownStep(StepId(42))
    );
}

#[test]
fn probe_unknown_model_rejected_without_creating_step() {
    let harness = Harness::new();
    let error = harness
        .caller
        .assemble(request("does-not-exist", "输入"))
        .unwrap_err();
    assert_eq!(
        error,
        ContextError::ModelUnavailable("does-not-exist".to_owned())
    );
    assert!(harness.caller.budget_report().estimated_tokens.is_none());
}

#[test]
fn probe_unknown_material_projection_error() {
    let harness = Harness::new();
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    assert_eq!(
        harness
            .caller
            .apply_projection(
                result.step,
                ProjectionOperation::Omit {
                    target: MaterialId(777),
                    provenance: None,
                },
            )
            .unwrap_err(),
        ContextError::UnknownMaterial(MaterialId(777))
    );
    assert_eq!(
        harness
            .caller
            .externalize(result.step, MaterialId(777), InlineFallback::RetainInline)
            .unwrap_err(),
        ContextError::UnknownMaterial(MaterialId(777))
    );
}

#[test]
fn probe_unknown_reference_read_fails_without_panicking() {
    let harness = Harness::new();
    assert_eq!(
        harness.caller.read_externalized(ReferenceId(123)),
        ReadResult::ReadFailed
    );
    assert!(harness.observer.reference(ReferenceId(123)).is_none());
}

#[test]
fn probe_empty_context_budget_is_zero_not_unknown_estimate() {
    let harness = Harness::new();
    let report = harness.caller.budget_report();
    assert_eq!(report.messages, 0);
    assert_eq!(report.utf8_bytes, 0);
    assert_eq!(report.provider_tokens, ProviderTokenState::Unknown);
    assert!(report.estimated_tokens.is_none());
}

#[test]
fn probe_tool_result_media_placeholder_on_narrow_model() {
    let harness = Harness::new();
    harness.tools.set_results(vec![ToolResultInput {
        id: MaterialId(10),
        tool: "screenshot".to_owned(),
        content: None,
        media: Some(MediaKind::Image),
        source: SourceName("tools".to_owned()),
        order: 1,
    }]);
    let result = harness.caller.assemble(request("narrow", "输入")).unwrap();
    let entry = result
        .context
        .entries
        .iter()
        .find(|entry| entry.material == MaterialId(10))
        .unwrap();
    assert!(
        entry
            .annotations
            .contains(&Annotation::Generated(GeneratedReason::MediaPlaceholder))
    );
    assert!(
        harness
            .observer
            .loss_records(result.step)
            .unwrap()
            .iter()
            .any(|loss| loss.category == LossCategory::MediaPlaceholder)
    );
}

#[test]
fn probe_switch_to_unknown_model_fails_and_keeps_state() {
    let harness = Harness::new();
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    let outcome = harness
        .caller
        .switch_model(result.step, "missing-model")
        .unwrap();
    match outcome {
        SwitchOutcome::Failed { record } => {
            assert!(record.to.is_none());
            assert_eq!(record.retained_conditions.unwrap().capability.model, "base");
            assert_eq!(record.from.model, "base");
        }
        SwitchOutcome::Switched { .. } => panic!("不应切换成功"),
    }
    assert_eq!(harness.observer.attempts(result.step).unwrap().len(), 1);
}

#[test]
fn probe_externalize_only_text_entry() {
    let harness = Harness::new();
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    // 当前输入条目是文本，可以外部化；且原内容不残留于可见文本中。
    let input_entry = result.context.entries.last().unwrap().material;
    let outcome = harness
        .caller
        .externalize(result.step, input_entry, InlineFallback::RetainInline)
        .unwrap();
    assert!(matches!(outcome, ExternalizeOutcome::Stored { .. }));
    let context = harness.observer.context(result.step, 1).unwrap();
    let entry = context
        .entries
        .iter()
        .find(|entry| entry.material == input_entry)
        .unwrap();
    assert!(matches!(entry.content, VisibleContent::Reference { .. }));
    // 再次外部化同一引用条目应失败而不是克隆引用。
    assert_eq!(
        harness
            .caller
            .externalize(result.step, input_entry, InlineFallback::RetainInline)
            .unwrap_err(),
        ContextError::NotExternalizable(input_entry)
    );
}

#[test]
fn probe_attempts_are_isolated_and_ordered() {
    let harness = Harness::new();
    let first = harness.caller.assemble(request("base", "第一句")).unwrap();
    harness.caller.retry(first.step).unwrap();
    harness
        .caller
        .record_model_error(first.step, ErrorClass::Overflow)
        .unwrap();
    let attempts = harness.observer.attempts(first.step).unwrap();
    let numbers: Vec<u32> = attempts.iter().map(|a| a.attempt).collect();
    assert_eq!(numbers, vec![1, 2, 3]);
    assert_eq!(attempts[0].outcome, AttemptOutcome::Prepared);
    assert_eq!(
        attempts[1].outcome,
        AttemptOutcome::Failed(ErrorClass::Overflow)
    );
    assert_eq!(attempts[2].outcome, AttemptOutcome::Prepared);
}

#[test]
fn probe_no_context_created_after_errors_on_other_step() {
    let harness = Harness::new();
    let first = harness.caller.assemble(request("base", "输入")).unwrap();
    assert!(matches!(harness.caller.cancel(first.step), Ok(())));
    assert_eq!(
        harness.caller.cancel(StepId(404)).unwrap_err(),
        ContextError::UnknownStep(StepId(404))
    );
    assert_eq!(
        harness
            .caller
            .report_late_result(StepId(404), "迟到")
            .unwrap_err(),
        ContextError::UnknownStep(StepId(404))
    );
}

#[test]
fn probe_cancel_keeps_failed_and_cancel_keeps_terminal_outcome() {
    let harness = Harness::new();
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    assert_eq!(
        harness
            .caller
            .record_model_error(result.step, ErrorClass::Other)
            .unwrap(),
        ErrorOutcome::OrdinaryFailure
    );
    // 已失败的尝试不被取消覆盖。
    harness.caller.cancel(result.step).unwrap();
    assert_eq!(
        harness.observer.attempt(result.step, 1).unwrap().outcome,
        AttemptOutcome::Failed(ErrorClass::Other)
    );
    // 新尝试取消后，溢出错误不再产生恢复尝试。
    harness.caller.retry(result.step).unwrap();
    harness.caller.cancel(result.step).unwrap();
    assert_eq!(
        harness
            .caller
            .record_model_error(result.step, ErrorClass::Overflow)
            .unwrap(),
        ErrorOutcome::OrdinaryFailure
    );
    let attempts = harness.observer.attempts(result.step).unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[1].outcome, AttemptOutcome::Cancelled);
}

#[test]
fn probe_projection_convert_media_and_synthesize_missing_result() {
    let harness = Harness::new();
    harness
        .materials
        .set(vec![material(1, "一段内容", 1), material(2, "另一段", 2)]);
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    harness
        .caller
        .apply_projection(
            result.step,
            ProjectionOperation::ConvertMedia {
                target: MaterialId(1),
                placeholder: "[图片占位]".to_owned(),
                provenance: Some(MaterialId(1)),
            },
        )
        .unwrap();
    harness
        .caller
        .apply_projection(
            result.step,
            ProjectionOperation::SynthesizeMissingResult {
                target: MaterialId(2),
                content: "[缺失结果]".to_owned(),
                provenance: None,
            },
        )
        .unwrap();
    let context = harness.observer.context(result.step, 1).unwrap();
    let first = context
        .entries
        .iter()
        .find(|entry| entry.material == MaterialId(1))
        .unwrap();
    assert_eq!(first.content, VisibleContent::Text("[图片占位]".to_owned()));
    assert!(
        first
            .annotations
            .contains(&Annotation::Generated(GeneratedReason::MediaPlaceholder))
    );
    let second = context
        .entries
        .iter()
        .find(|entry| entry.material == MaterialId(2))
        .unwrap();
    assert!(second.annotations.contains(&Annotation::Synthesized));
    assert!(second.annotations.contains(&Annotation::ErrorMarker));
    let losses = harness.observer.loss_records(result.step).unwrap();
    assert!(
        losses
            .iter()
            .any(|loss| loss.category == LossCategory::MediaPlaceholder
                && loss.provenance == Provenance::Linked(MaterialId(1)))
    );
    assert!(losses.iter().any(
        |loss| loss.category == LossCategory::SynthesizedMissingResult
            && loss.provenance == Provenance::Unavailable
    ));
}

#[test]
fn probe_step_operations_target_current_attempt_only() {
    let harness = Harness::new();
    harness.materials.set(vec![material(1, "资料", 1)]);
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    harness.caller.retry(result.step).unwrap();
    assert_eq!(harness.caller.current_attempt(result.step).unwrap(), 2);
    harness
        .caller
        .apply_projection(
            result.step,
            ProjectionOperation::Omit {
                target: MaterialId(1),
                provenance: Some(MaterialId(1)),
            },
        )
        .unwrap();
    let first = harness.observer.context(result.step, 1).unwrap();
    let second = harness.observer.context(result.step, 2).unwrap();
    assert!(
        first
            .entries
            .iter()
            .any(|entry| entry.material == MaterialId(1))
    );
    assert!(
        !second
            .entries
            .iter()
            .any(|entry| entry.material == MaterialId(1))
    );
    assert_eq!(
        harness.observer.tool_snapshot(result.step).unwrap().attempt,
        2
    );
}

#[test]
fn probe_overflow_after_failed_or_repeated_error_does_not_recover() {
    let harness = Harness::new();
    let result = harness.caller.assemble(request("base", "输入")).unwrap();
    assert_eq!(
        harness
            .caller
            .record_model_error(result.step, ErrorClass::Other)
            .unwrap(),
        ErrorOutcome::OrdinaryFailure
    );
    // 已失败的尝试再报告溢出错误：保持终态，不追加恢复尝试。
    assert_eq!(
        harness
            .caller
            .record_model_error(result.step, ErrorClass::Overflow)
            .unwrap(),
        ErrorOutcome::OrdinaryFailure
    );
    let attempts = harness.observer.attempts(result.step).unwrap();
    assert_eq!(attempts.len(), 1);
    assert_eq!(
        attempts[0].outcome,
        AttemptOutcome::Failed(ErrorClass::Other)
    );
    // 新尝试报告溢出错误后追加一次恢复尝试；对恢复尝试本身再报普通错误只标记失败。
    harness.caller.retry(result.step).unwrap();
    assert!(matches!(
        harness
            .caller
            .record_model_error(result.step, ErrorClass::Overflow)
            .unwrap(),
        ErrorOutcome::Recovered { attempt: 3, .. }
    ));
    assert_eq!(
        harness
            .caller
            .record_model_error(result.step, ErrorClass::Other)
            .unwrap(),
        ErrorOutcome::OrdinaryFailure
    );
    let attempts = harness.observer.attempts(result.step).unwrap();
    assert_eq!(attempts.len(), 3);
    assert_eq!(
        attempts[2].outcome,
        AttemptOutcome::Failed(ErrorClass::Other)
    );
}
