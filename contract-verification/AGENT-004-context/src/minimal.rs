//! 只为跑通契约验证用例的最简实现。单把锁，同步返回，不考虑性能；每条规则标注对应需求。
//! 不是任何能力 Crate 的实现，设计确认后不迁入 `crates/`。

use crate::contract::*;
use std::collections::HashMap;
use std::sync::Mutex;

pub struct Engine {
    ports: ContextPorts,
    inner: Mutex<Inner>,
}

#[derive(Clone)]
struct SeenItem {
    kind: RevisionKind,
    content: String,
    order: u32,
}

struct PendingInput {
    id: MaterialId,
    content: String,
}

struct LateResult {
    id: MaterialId,
    content: String,
}

struct StepState {
    id: StepId,
    model: String,
    attempts: Vec<AttemptRecord>,
    loss_records: Vec<LossRecord>,
}

struct BudgetSnapshot {
    fingerprint: u64,
    utf8_bytes: u64,
    code_points: u64,
    messages: u64,
    images: u64,
    estimated_tokens: u64,
    anchor: EstimateAnchor,
    limits: Vec<LimitEntry>,
    configured_limit: Option<u64>,
    state: EstimateState,
}

struct Inner {
    next_step: u64,
    next_material: u64,
    next_revision: u64,
    next_reference: u64,
    steps: Vec<StepState>,
    revision_records: Vec<RevisionRecord>,
    references: Vec<ExternalizedReference>,
    switch_records: Vec<SwitchRecord>,
    pending_inputs: Vec<PendingInput>,
    pending_model_selection: Option<String>,
    late_results: Vec<LateResult>,
    current_model: Option<String>,
    last_budget: BudgetConfig,
    seen_instructions: HashMap<MaterialId, SeenItem>,
    seen_tools: HashMap<String, SeenItem>,
    budget: Option<BudgetSnapshot>,
}

struct BuildSpec<'a> {
    step: StepId,
    attempt: u32,
    model: &'a str,
    budget: &'a BudgetConfig,
    conditions: ConditionsRecord,
    current_input: Option<&'a str>,
    consume_pending: bool,
    update_budget: bool,
}

struct BuiltAttempt {
    context: ModelVisibleContext,
    snapshot: RequestSnapshot,
    inclusions: Vec<MaterialInclusion>,
    losses: Vec<LossRecord>,
    conditions: ConditionsRecord,
}

fn media_name(kind: &MediaKind) -> String {
    match kind {
        MediaKind::Image => "image".to_owned(),
        MediaKind::Audio => "audio".to_owned(),
        MediaKind::Other(name) => name.clone(),
    }
}

fn supports(capability: &ModelCapability, modality: &str) -> bool {
    capability.modalities.iter().any(|item| item == modality)
}

fn fnv_hash(text: &str, state: &mut u64) {
    for byte in text.as_bytes() {
        *state ^= u64::from(*byte);
        *state = state.wrapping_mul(1099511628211);
    }
}

fn fingerprint(ports: &ContextPorts) -> u64 {
    let mut state: u64 = 1469598103934665603;
    for item in ports.instructions.facts().instructions {
        fnv_hash(&item.content, &mut state);
        fnv_hash(&item.source.0, &mut state);
    }
    for item in ports.materials.materials() {
        fnv_hash(&item.content, &mut state);
    }
    for item in ports.history.facts().activity_history {
        fnv_hash(&item.content, &mut state);
    }
    let tools = ports.tools.facts();
    for item in &tools.results {
        fnv_hash(item.content.as_deref().unwrap_or(""), &mut state);
    }
    for item in &tools.declarations {
        fnv_hash(&item.name, &mut state);
    }
    for item in &tools.executable {
        fnv_hash(&item.name, &mut state);
        fnv_hash(&item.implementation, &mut state);
    }
    state
}

impl Engine {
    pub fn new(ports: ContextPorts) -> Self {
        Self {
            ports,
            inner: Mutex::new(Inner {
                next_step: 1,
                next_material: 100_000,
                next_revision: 1,
                next_reference: 1,
                steps: Vec::new(),
                revision_records: Vec::new(),
                references: Vec::new(),
                switch_records: Vec::new(),
                pending_inputs: Vec::new(),
                pending_model_selection: None,
                late_results: Vec::new(),
                current_model: None,
                last_budget: BudgetConfig {
                    max_estimated_tokens: None,
                },
                seen_instructions: HashMap::new(),
                seen_tools: HashMap::new(),
                budget: None,
            }),
        }
    }

    fn alloc_material(inner: &mut Inner) -> MaterialId {
        let id = MaterialId(inner.next_material);
        inner.next_material += 1;
        id
    }

    fn alloc_revision(inner: &mut Inner) -> RevisionId {
        let id = RevisionId(inner.next_revision);
        inner.next_revision += 1;
        id
    }

    fn record_instruction_revisions(
        inner: &mut Inner,
        instructions: &[InstructionInput],
        boundary: Boundary,
    ) {
        for item in instructions {
            let seen = inner.seen_instructions.get(&item.id);
            let changed = match seen {
                None => true,
                Some(previous) => {
                    previous.kind != item.revision
                        || previous.content != item.content
                        || previous.order != item.order
                }
            };
            if changed {
                let revision = Self::alloc_revision(inner);
                inner.revision_records.push(RevisionRecord {
                    revision,
                    kind: item.revision,
                    target: RevisionTarget::Instruction(item.id),
                    source: item.source.clone(),
                    scope: item.scope.clone(),
                    order: item.order,
                    effective: boundary,
                });
                inner.seen_instructions.insert(
                    item.id,
                    SeenItem {
                        kind: item.revision,
                        content: item.content.clone(),
                        order: item.order,
                    },
                );
            }
        }
    }

    fn record_tool_revisions(
        inner: &mut Inner,
        declarations: &[ToolDeclarationInput],
        boundary: Boundary,
    ) {
        for item in declarations {
            let seen = inner.seen_tools.get(&item.name);
            let changed = match seen {
                None => true,
                Some(previous) => {
                    previous.kind != item.revision
                        || previous.content != item.source.0
                        || previous.order != item.order
                }
            };
            if changed {
                let revision = Self::alloc_revision(inner);
                inner.revision_records.push(RevisionRecord {
                    revision,
                    kind: item.revision,
                    target: RevisionTarget::ToolDeclaration(item.name.clone()),
                    source: item.source.clone(),
                    scope: item.scope.clone(),
                    order: item.order,
                    effective: boundary,
                });
                inner.seen_tools.insert(
                    item.name.clone(),
                    SeenItem {
                        kind: item.revision,
                        content: item.source.0.clone(),
                        order: item.order,
                    },
                );
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    fn build(&self, inner: &mut Inner, spec: BuildSpec<'_>) -> Result<BuiltAttempt, ContextError> {
        let info = self.ports.models.info(spec.model);
        let capability = info
            .capability
            .ok_or_else(|| ContextError::ModelUnavailable(spec.model.to_owned()))?;
        let route = info.route;
        let boundary = Boundary {
            step: spec.step,
            attempt: spec.attempt,
        };

        let instruction_facts = self.ports.instructions.facts();
        let instructions = instruction_facts.instructions;
        let materials = self.ports.materials.materials();
        let history = self.ports.history.facts().activity_history;
        let tool_facts = self.ports.tools.facts();
        let tool_results = tool_facts.results;
        let declarations = tool_facts.declarations;
        let executable = tool_facts.executable;

        Self::record_instruction_revisions(inner, &instructions, boundary);
        Self::record_tool_revisions(inner, &declarations, boundary);

        let mut entries: Vec<VisibleEntry> = Vec::new();
        let mut inclusions: Vec<MaterialInclusion> = Vec::new();
        let mut losses: Vec<LossRecord> = Vec::new();
        let mut images: u64 = 0;

        // 指令：按提供方给出的顺序进入；退役指令不进入（F02、F01-S3）。
        let mut ordered: Vec<&InstructionInput> = instructions.iter().collect();
        ordered.sort_by_key(|item| item.order);
        for item in ordered {
            if item.revision == RevisionKind::Retired {
                inclusions.push(MaterialInclusion {
                    material: item.id,
                    outcome: InclusionOutcome::Excluded(ExclusionReason::Retired),
                });
                continue;
            }
            entries.push(VisibleEntry {
                material: item.id,
                source: item.source.clone(),
                scope: item.scope.clone(),
                order: item.order,
                effective: boundary,
                content: VisibleContent::Text(item.content.clone()),
                annotations: Vec::new(),
                priority: item.priority.clone(),
                trust: item.trust.clone(),
            });
            inclusions.push(MaterialInclusion {
                material: item.id,
                outcome: InclusionOutcome::Included,
            });
        }

        // 资料：按顺序进入；不进入时报告过滤（F01-S3、F03-S1）。
        let mut ordered: Vec<&MaterialInput> = materials.iter().collect();
        ordered.sort_by_key(|item| item.order);
        for item in ordered {
            if !item.include {
                inclusions.push(MaterialInclusion {
                    material: item.id,
                    outcome: InclusionOutcome::Excluded(ExclusionReason::Filtered),
                });
                losses.push(LossRecord {
                    step: spec.step,
                    attempt: spec.attempt,
                    category: LossCategory::FilteredOrOmitted,
                    provenance: Provenance::Linked(item.id),
                });
                continue;
            }
            let mut annotations = Vec::new();
            let content = match &item.kind {
                MaterialKind::Text => VisibleContent::Text(item.content.clone()),
                MaterialKind::Media(kind) => {
                    images += 1;
                    let name = media_name(kind);
                    if supports(&capability, &name) {
                        VisibleContent::Text(format!("[媒体：{name}]"))
                    } else {
                        annotations.push(Annotation::Generated(GeneratedReason::MediaPlaceholder));
                        losses.push(LossRecord {
                            step: spec.step,
                            attempt: spec.attempt,
                            category: LossCategory::MediaPlaceholder,
                            provenance: Provenance::Linked(item.id),
                        });
                        VisibleContent::Text(format!("[媒体占位：{name}]"))
                    }
                }
            };
            entries.push(VisibleEntry {
                material: item.id,
                source: item.source.clone(),
                scope: item.scope.clone(),
                order: item.order,
                effective: boundary,
                content,
                annotations,
                priority: item.priority.clone(),
                trust: item.trust.clone(),
            });
            inclusions.push(MaterialInclusion {
                material: item.id,
                outcome: InclusionOutcome::Included,
            });
        }

        // 活动历史：历史提供方的投影，与原始事实分开（F01-S1）。
        let mut ordered: Vec<&HistoryEntry> = history.iter().collect();
        ordered.sort_by_key(|item| item.order);
        for item in &ordered {
            entries.push(VisibleEntry {
                material: item.id,
                source: SourceName("history".to_owned()),
                scope: Scope::History,
                order: item.order,
                effective: boundary,
                content: VisibleContent::Text(item.content.clone()),
                annotations: Vec::new(),
                priority: None,
                trust: None,
            });
        }

        // 工具结果：缺失结果合成与媒体转换（F03-S4、S5）。
        let history_ids: Vec<MaterialId> = ordered.iter().map(|item| item.id).collect();
        let mut ordered: Vec<&ToolResultInput> = tool_results.iter().collect();
        ordered.sort_by_key(|item| item.order);
        for item in ordered {
            let mut annotations = Vec::new();
            let content = if let Some(text) = &item.content {
                VisibleContent::Text(text.clone())
            } else if let Some(kind) = &item.media {
                images += 1;
                let name = media_name(kind);
                if supports(&capability, &name) {
                    VisibleContent::Text(format!("[媒体：{name}]"))
                } else {
                    annotations.push(Annotation::Generated(GeneratedReason::MediaPlaceholder));
                    losses.push(LossRecord {
                        step: spec.step,
                        attempt: spec.attempt,
                        category: LossCategory::MediaPlaceholder,
                        provenance: Provenance::Linked(item.id),
                    });
                    VisibleContent::Text(format!("[媒体占位：{name}]"))
                }
            } else {
                annotations.push(Annotation::Synthesized);
                annotations.push(Annotation::ErrorMarker);
                losses.push(LossRecord {
                    step: spec.step,
                    attempt: spec.attempt,
                    category: LossCategory::SynthesizedMissingResult,
                    provenance: Provenance::Linked(item.id),
                });
                VisibleContent::Text("[工具结果缺失]".to_owned())
            };
            entries.push(VisibleEntry {
                material: item.id,
                source: item.source.clone(),
                scope: Scope::ToolOutput,
                order: item.order,
                effective: boundary,
                content,
                annotations,
                priority: None,
                trust: None,
            });
        }

        // 运行中输入、迟到结果与当前输入进入本次尝试（F05-S9、S10、S11）。
        if spec.consume_pending {
            for input in inner.pending_inputs.drain(..) {
                entries.push(VisibleEntry {
                    material: input.id,
                    source: SourceName("runtime".to_owned()),
                    scope: Scope::RuntimeInput,
                    order: u32::MAX - 3,
                    effective: boundary,
                    content: VisibleContent::Text(input.content),
                    annotations: Vec::new(),
                    priority: None,
                    trust: None,
                });
            }
            for late in inner.late_results.drain(..) {
                entries.push(VisibleEntry {
                    material: late.id,
                    source: SourceName("late-result".to_owned()),
                    scope: Scope::ToolOutput,
                    order: u32::MAX - 2,
                    effective: boundary,
                    content: VisibleContent::Text(late.content),
                    annotations: Vec::new(),
                    priority: None,
                    trust: None,
                });
            }
        }
        if let Some(input) = spec.current_input {
            let id = Self::alloc_material(inner);
            entries.push(VisibleEntry {
                material: id,
                source: SourceName("input".to_owned()),
                scope: Scope::DirectUser,
                order: u32::MAX - 1,
                effective: boundary,
                content: VisibleContent::Text(input.to_owned()),
                annotations: Vec::new(),
                priority: None,
                trust: None,
            });
        }

        // 工具声明与步骤快照（F02）。
        let mut visible_declarations: Vec<VisibleToolDeclaration> = declarations
            .iter()
            .filter(|item| item.revision != RevisionKind::Retired)
            .map(|item| VisibleToolDeclaration {
                name: item.name.clone(),
                order: item.order,
                effective: boundary,
                revision: item.revision,
            })
            .collect();
        visible_declarations.sort_by_key(|item| item.order);
        let visible_names: Vec<String> = visible_declarations
            .iter()
            .map(|item| item.name.clone())
            .collect();
        let executable_names: Vec<String> =
            executable.iter().map(|item| item.name.clone()).collect();
        let visible_only: Vec<String> = visible_names
            .iter()
            .filter(|name| !executable_names.contains(name))
            .cloned()
            .collect();
        let executable_only: Vec<String> = executable_names
            .iter()
            .filter(|name| !visible_names.contains(name))
            .cloned()
            .collect();
        let consistency = if visible_only.is_empty() && executable_only.is_empty() {
            DeclarationConsistency::Consistent
        } else {
            DeclarationConsistency::Different {
                visible_only,
                executable_only,
            }
        };
        let tool_snapshot = ToolSnapshot {
            step: spec.step,
            attempt: spec.attempt,
            visible_declarations: visible_declarations.clone(),
            executable,
            consistency,
        };

        // 冲突声明：保留双方各自的来源、作用域与优先级标注，不产生裁决（F07-S6）。
        let mut conflicts = Vec::new();
        for declaration in instruction_facts.conflicts {
            let parties: Vec<ConflictParty> = declaration
                .parties
                .iter()
                .filter_map(|id| {
                    entries
                        .iter()
                        .find(|entry| entry.material == *id)
                        .map(|entry| ConflictParty {
                            material: entry.material,
                            source: entry.source.clone(),
                            scope: entry.scope.clone(),
                            priority: entry.priority.clone(),
                        })
                })
                .collect();
            conflicts.push(ConflictView { parties });
        }

        // 预算与计量：各口径分别计算（F06）。
        let mut utf8_bytes: u64 = 0;
        let mut code_points: u64 = 0;
        for entry in &entries {
            if let VisibleContent::Text(text) = &entry.content {
                utf8_bytes += text.len() as u64;
                code_points += text.chars().count() as u64;
            }
        }
        let messages = entries.len() as u64;
        let estimated_tokens = (code_points / 4).max(if entries.is_empty() { 0 } else { 1 });
        let anchor = EstimateAnchor {
            materials: entries.iter().map(|entry| entry.material).collect(),
        };
        let estimate = Estimate {
            tokens: estimated_tokens,
            anchor: anchor.clone(),
            state: EstimateState::Valid,
        };
        let limits = vec![
            LimitEntry {
                kind: LimitKind::ContextWindow,
                value: capability.context_window,
            },
            LimitEntry {
                kind: LimitKind::OutputReserve,
                value: capability.output_reserve,
            },
            LimitEntry {
                kind: LimitKind::AutoCompactThreshold,
                value: capability.auto_compact_threshold,
            },
        ];
        let history_boundary = HistoryBoundary {
            included: history_ids,
        };
        let snapshot = RequestSnapshot {
            step: spec.step,
            attempt: spec.attempt,
            conditions: RequestConditions { capability, route },
            tool_snapshot,
            history_boundary,
            budget_measure: BudgetMeasureSummary {
                config: spec.budget.clone(),
                estimated_tokens: Some(estimate.clone()),
            },
        };
        let context = ModelVisibleContext {
            step: spec.step,
            attempt: spec.attempt,
            entries,
            tool_declarations: visible_declarations,
            conflicts,
        };
        let current_fingerprint = fingerprint(&self.ports);
        if spec.update_budget {
            let state = if inner.budget.is_some() {
                EstimateState::Recomputed
            } else {
                EstimateState::Valid
            };
            inner.last_budget = spec.budget.clone();
            inner.budget = Some(BudgetSnapshot {
                fingerprint: current_fingerprint,
                utf8_bytes,
                code_points,
                messages,
                images,
                estimated_tokens,
                anchor,
                limits: limits.clone(),
                configured_limit: spec.budget.max_estimated_tokens,
                state,
            });
        }
        Ok(BuiltAttempt {
            context,
            snapshot,
            inclusions,
            losses,
            conditions: spec.conditions,
        })
    }

    fn step_index(inner: &Inner, step: StepId) -> Result<usize, ContextError> {
        inner
            .steps
            .iter()
            .position(|item| item.id == step)
            .ok_or(ContextError::UnknownStep(step))
    }

    pub fn assemble(&self, request: AssembleRequest) -> Result<AssemblyResult, ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let model = inner
            .pending_model_selection
            .take()
            .unwrap_or_else(|| request.model.clone());
        let step = StepId(inner.next_step);
        inner.next_step += 1;
        let budget = request.budget.clone();
        let built = self.build(
            &mut inner,
            BuildSpec {
                step,
                attempt: 1,
                model: &model,
                budget: &budget,
                conditions: ConditionsRecord {
                    retained: Vec::new(),
                    refetched: Vec::new(),
                },
                current_input: Some(&request.current_input),
                consume_pending: true,
                update_budget: true,
            },
        )?;
        let record = AttemptRecord {
            step,
            attempt: 1,
            snapshot: built.snapshot.clone(),
            context: built.context.clone(),
            conditions: built.conditions.clone(),
            outcome: AttemptOutcome::Prepared,
        };
        inner.steps.push(StepState {
            id: step,
            model: model.clone(),
            attempts: vec![record],
            loss_records: built.losses,
        });
        inner.current_model = Some(model);
        Ok(AssemblyResult {
            step,
            attempt: 1,
            context: built.context,
            snapshot: built.snapshot,
            inclusions: built.inclusions,
        })
    }

    pub fn retry(&self, step: StepId) -> Result<AttemptResult, ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        let next_attempt = inner.steps[position].attempts.len() as u32 + 1;
        let model = inner
            .pending_model_selection
            .take()
            .unwrap_or_else(|| inner.steps[position].model.clone());
        let budget = inner.last_budget.clone();
        let built = self.build(
            &mut inner,
            BuildSpec {
                step,
                attempt: next_attempt,
                model: &model,
                budget: &budget,
                conditions: ConditionsRecord {
                    retained: vec![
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
        inner.steps[position].model = model;
        inner.steps[position].loss_records.extend(built.losses);
        Ok(AttemptResult {
            step,
            attempt: next_attempt,
            context: built.context,
            snapshot: built.snapshot,
            conditions: built.conditions,
        })
    }

    pub fn record_model_error(
        &self,
        step: StepId,
        class: ErrorClass,
    ) -> Result<ErrorOutcome, ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        let attempt_count = inner.steps[position].attempts.len();
        let last = &mut inner.steps[position].attempts[attempt_count - 1];
        // 只有当前尝试尚未失败或取消时才记录错误；已失败或已取消的尝试保持终态。
        if last.outcome != AttemptOutcome::Prepared {
            return Ok(ErrorOutcome::OrdinaryFailure);
        }
        last.outcome = AttemptOutcome::Failed(class);
        if class != ErrorClass::Overflow {
            return Ok(ErrorOutcome::OrdinaryFailure);
        }
        let next_attempt = attempt_count as u32 + 1;
        let model = inner.steps[position].model.clone();
        let budget = inner.last_budget.clone();
        let built = self.build(
            &mut inner,
            BuildSpec {
                step,
                attempt: next_attempt,
                model: &model,
                budget: &budget,
                conditions: ConditionsRecord {
                    retained: vec![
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
        let mut context = built.context;
        let mut losses = built.losses;
        // 溢出恢复：压缩只出现在后续尝试（F05-S4）。
        if let Some(entry) = context
            .entries
            .iter_mut()
            .find(|entry| entry.scope == Scope::History)
        {
            entry.content = VisibleContent::Text("摘要".to_owned());
            entry.annotations.push(Annotation::Derived);
            losses.push(LossRecord {
                step,
                attempt: next_attempt,
                category: LossCategory::Summarized,
                provenance: Provenance::Linked(entry.material),
            });
        }
        let record = AttemptRecord {
            step,
            attempt: next_attempt,
            snapshot: built.snapshot.clone(),
            context: context.clone(),
            conditions: built.conditions.clone(),
            outcome: AttemptOutcome::Prepared,
        };
        let position = Self::step_index(&inner, step)?;
        inner.steps[position].attempts.push(record);
        inner.steps[position].loss_records.extend(losses);
        Ok(ErrorOutcome::Recovered {
            step,
            attempt: next_attempt,
        })
    }

    pub fn switch_model(&self, step: StepId, model: &str) -> Result<SwitchOutcome, ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        let from_model = inner.steps[position].model.clone();
        let from_capability = self
            .ports
            .models
            .info(&from_model)
            .capability
            .ok_or_else(|| ContextError::ModelUnavailable(from_model.clone()))?;
        let to_capability = self.ports.models.info(model).capability;
        let compression_ok = self
            .ports
            .models
            .compression_before_switch_succeeds(&from_model);
        if to_capability.is_none() || !compression_ok {
            // 切换失败：旧请求条件保留，先前提交的输入仍可使用且未被当作已发送（F05-S7）。
            let retained = inner.steps[position]
                .attempts
                .last()
                .map(|attempt| attempt.snapshot.conditions.clone());
            let pending = !inner.pending_inputs.is_empty();
            let record = SwitchRecord {
                from: from_capability,
                to: to_capability,
                old_model_compression: None,
                converted: Vec::new(),
                retained_conditions: retained,
                pending_input_retained: pending,
            };
            inner.switch_records.push(record.clone());
            return Ok(SwitchOutcome::Failed { record });
        }
        let to_capability = to_capability.unwrap_or_else(|| from_capability.clone());
        let budget = inner.last_budget.clone();

        // 切换前旧模型的压缩作为独立步骤可见（F05-S6）。
        let compression_step = StepId(inner.next_step);
        inner.next_step += 1;
        let compression_built = self.build(
            &mut inner,
            BuildSpec {
                step: compression_step,
                attempt: 1,
                model: &from_model,
                budget: &budget,
                conditions: ConditionsRecord {
                    retained: Vec::new(),
                    refetched: Vec::new(),
                },
                current_input: None,
                consume_pending: false,
                update_budget: false,
            },
        )?;
        let mut compression_context = compression_built.context;
        let mut compression_losses = compression_built.losses;
        if let Some(entry) = compression_context
            .entries
            .iter_mut()
            .find(|entry| entry.scope == Scope::History)
        {
            entry.content = VisibleContent::Text("旧模型压缩".to_owned());
            entry.annotations.push(Annotation::Derived);
            compression_losses.push(LossRecord {
                step: compression_step,
                attempt: 1,
                category: LossCategory::Summarized,
                provenance: Provenance::Linked(entry.material),
            });
        }
        let compression_record = AttemptRecord {
            step: compression_step,
            attempt: 1,
            snapshot: compression_built.snapshot.clone(),
            context: compression_context,
            conditions: compression_built.conditions,
            outcome: AttemptOutcome::Prepared,
        };
        inner.steps.push(StepState {
            id: compression_step,
            model: from_model.clone(),
            attempts: vec![compression_record],
            loss_records: compression_losses,
        });

        // 新模型尝试：按目标模型能力转换的内容带生成标注（F05-S6）。
        let new_step = StepId(inner.next_step);
        inner.next_step += 1;
        let built = self.build(
            &mut inner,
            BuildSpec {
                step: new_step,
                attempt: 1,
                model,
                budget: &budget,
                conditions: ConditionsRecord {
                    retained: Vec::new(),
                    refetched: Vec::new(),
                },
                current_input: None,
                consume_pending: true,
                update_budget: true,
            },
        )?;
        let mut context = built.context;
        let mut converted = Vec::new();
        for entry in &mut context.entries {
            if entry.annotations.iter().any(|item| {
                matches!(
                    item,
                    Annotation::Generated(GeneratedReason::MediaPlaceholder)
                )
            }) {
                let annotation = Annotation::Generated(GeneratedReason::CapabilityConversion);
                entry.annotations.push(annotation.clone());
                converted.push(ConversionNote {
                    material: entry.material,
                    annotation,
                });
            }
        }
        let record = AttemptRecord {
            step: new_step,
            attempt: 1,
            snapshot: built.snapshot.clone(),
            context: context.clone(),
            conditions: built.conditions,
            outcome: AttemptOutcome::Prepared,
        };
        inner.steps.push(StepState {
            id: new_step,
            model: model.to_owned(),
            attempts: vec![record],
            loss_records: built.losses,
        });
        inner.current_model = Some(model.to_owned());
        let switch_record = SwitchRecord {
            from: from_capability,
            to: Some(to_capability),
            old_model_compression: Some(Boundary {
                step: compression_step,
                attempt: 1,
            }),
            converted,
            retained_conditions: None,
            pending_input_retained: false,
        };
        inner.switch_records.push(switch_record.clone());
        Ok(SwitchOutcome::Switched {
            step: new_step,
            attempt: 1,
            record: switch_record,
        })
    }

    pub fn cancel(&self, step: StepId) -> Result<(), ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        if let Some(last) = inner.steps[position].attempts.last_mut()
            && last.outcome == AttemptOutcome::Prepared
        {
            last.outcome = AttemptOutcome::Cancelled;
        }
        Ok(())
    }

    fn next_boundary(inner: &Inner) -> Boundary {
        if let Some(step) = inner.steps.last() {
            Boundary {
                step: step.id,
                attempt: step.attempts.len() as u32 + 1,
            }
        } else {
            Boundary {
                step: StepId(inner.next_step),
                attempt: 1,
            }
        }
    }

    pub fn submit_runtime_input(&self, content: &str) -> InputAcceptance {
        let mut inner = self.inner.lock().unwrap();
        let effective_at = Self::next_boundary(&inner);
        let id = Self::alloc_material(&mut inner);
        inner.pending_inputs.push(PendingInput {
            id,
            content: content.to_owned(),
        });
        InputAcceptance { effective_at }
    }

    pub fn change_model_selection(&self, model: &str) -> InputAcceptance {
        let mut inner = self.inner.lock().unwrap();
        let effective_at = Self::next_boundary(&inner);
        inner.pending_model_selection = Some(model.to_owned());
        InputAcceptance { effective_at }
    }

    pub fn report_late_result(
        &self,
        step: StepId,
        content: &str,
    ) -> Result<InputAcceptance, ContextError> {
        let mut inner = self.inner.lock().unwrap();
        Self::step_index(&inner, step)?;
        let effective_at = Self::next_boundary(&inner);
        let id = Self::alloc_material(&mut inner);
        inner.late_results.push(LateResult {
            id,
            content: content.to_owned(),
        });
        Ok(InputAcceptance { effective_at })
    }

    pub fn apply_projection(
        &self,
        step: StepId,
        operation: ProjectionOperation,
    ) -> Result<(), ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        let attempt = inner.steps[position].attempts.len() as u32;
        let context = &mut inner.steps[position]
            .attempts
            .last_mut()
            .ok_or(ContextError::UnknownStep(step))?
            .context;
        let loss: (LossCategory, Provenance) = match operation {
            ProjectionOperation::Omit { target, provenance } => {
                let index = context
                    .entries
                    .iter()
                    .position(|entry| entry.material == target)
                    .ok_or(ContextError::UnknownMaterial(target))?;
                context.entries.remove(index);
                (
                    LossCategory::FilteredOrOmitted,
                    provenance.map_or(Provenance::Unavailable, Provenance::Linked),
                )
            }
            ProjectionOperation::Replace {
                target,
                content,
                provenance,
            } => {
                let entry = context
                    .entries
                    .iter_mut()
                    .find(|entry| entry.material == target)
                    .ok_or(ContextError::UnknownMaterial(target))?;
                entry.content = VisibleContent::Text(content);
                entry.annotations.push(Annotation::Derived);
                (
                    LossCategory::Replaced,
                    provenance.map_or(Provenance::Unavailable, Provenance::Linked),
                )
            }
            ProjectionOperation::Truncate {
                target,
                content,
                note,
                provenance,
            } => {
                let entry = context
                    .entries
                    .iter_mut()
                    .find(|entry| entry.material == target)
                    .ok_or(ContextError::UnknownMaterial(target))?;
                entry.content = VisibleContent::Text(content);
                entry.annotations.push(Annotation::Truncated(note));
                (
                    LossCategory::Truncated,
                    provenance.map_or(Provenance::Unavailable, Provenance::Linked),
                )
            }
            ProjectionOperation::Summarize {
                target,
                summary,
                provenance,
            } => {
                let entry = context
                    .entries
                    .iter_mut()
                    .find(|entry| entry.material == target)
                    .ok_or(ContextError::UnknownMaterial(target))?;
                entry.content = VisibleContent::Text(summary);
                entry.annotations.push(Annotation::Derived);
                (
                    LossCategory::Summarized,
                    provenance.map_or(Provenance::Unavailable, Provenance::Linked),
                )
            }
            ProjectionOperation::ConvertMedia {
                target,
                placeholder,
                provenance,
            } => {
                let entry = context
                    .entries
                    .iter_mut()
                    .find(|entry| entry.material == target)
                    .ok_or(ContextError::UnknownMaterial(target))?;
                entry.content = VisibleContent::Text(placeholder);
                entry
                    .annotations
                    .push(Annotation::Generated(GeneratedReason::MediaPlaceholder));
                (
                    LossCategory::MediaPlaceholder,
                    provenance.map_or(Provenance::Unavailable, Provenance::Linked),
                )
            }
            ProjectionOperation::SynthesizeMissingResult {
                target,
                content,
                provenance,
            } => {
                let entry = context
                    .entries
                    .iter_mut()
                    .find(|entry| entry.material == target)
                    .ok_or(ContextError::UnknownMaterial(target))?;
                entry.content = VisibleContent::Text(content);
                entry.annotations.push(Annotation::Synthesized);
                entry.annotations.push(Annotation::ErrorMarker);
                (
                    LossCategory::SynthesizedMissingResult,
                    provenance.map_or(Provenance::Unavailable, Provenance::Linked),
                )
            }
        };
        let (category, provenance) = loss;
        inner.steps[position].loss_records.push(LossRecord {
            step,
            attempt,
            category,
            provenance,
        });
        Ok(())
    }

    pub fn externalize(
        &self,
        step: StepId,
        target: MaterialId,
        fallback: InlineFallback,
    ) -> Result<ExternalizeOutcome, ContextError> {
        let mut inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        let index = inner.steps[position]
            .attempts
            .last()
            .ok_or(ContextError::UnknownStep(step))?
            .context
            .entries
            .iter()
            .position(|entry| entry.material == target)
            .ok_or(ContextError::UnknownMaterial(target))?;
        let full = match &inner.steps[position]
            .attempts
            .last()
            .unwrap()
            .context
            .entries[index]
            .content
        {
            VisibleContent::Text(text) => text.clone(),
            _ => return Err(ContextError::NotExternalizable(target)),
        };
        match self.ports.external.save(&full) {
            SaveResult::Saved {
                locator,
                preview,
                retention,
            } => {
                let id = ReferenceId(inner.next_reference);
                inner.next_reference += 1;
                let read_back_instructions = format!("按定位符 {locator} 回读完整内容");
                inner.references.push(ExternalizedReference {
                    id,
                    store: SourceName("external".to_owned()),
                    locator: locator.clone(),
                    preview: preview.clone(),
                    retention,
                    read_back_instructions: read_back_instructions.clone(),
                    state: ReferenceState::Readable,
                });
                let entry = &mut inner.steps[position]
                    .attempts
                    .last_mut()
                    .unwrap()
                    .context
                    .entries[index];
                entry.content = VisibleContent::Reference {
                    reference: id,
                    preview,
                    locator,
                    read_back_instructions,
                };
                Ok(ExternalizeOutcome::Stored { reference: id })
            }
            SaveResult::Failed => match fallback {
                InlineFallback::RetainInline => Ok(ExternalizeOutcome::Failed {
                    fallback: ExternalizeFallback::InlineRetained(full),
                }),
                InlineFallback::Unavailable => {
                    let entry = &mut inner.steps[position]
                        .attempts
                        .last_mut()
                        .unwrap()
                        .context
                        .entries[index];
                    entry.content =
                        VisibleContent::Unavailable("外部化失败且无法内联保留".to_owned());
                    Ok(ExternalizeOutcome::Failed {
                        fallback: ExternalizeFallback::Unavailable,
                    })
                }
            },
        }
    }

    pub fn read_externalized(&self, reference: ReferenceId) -> ReadResult {
        let inner = self.inner.lock().unwrap();
        let Some(item) = inner.references.iter().find(|item| item.id == reference) else {
            return ReadResult::ReadFailed;
        };
        match self.ports.external.state(&item.locator) {
            ReferenceState::Invalidated(cause) => ReadResult::Invalidated(cause),
            ReferenceState::Readable => self.ports.external.read(&item.locator),
        }
    }

    pub fn budget_report(&self) -> BudgetUsageReport {
        let inner = self.inner.lock().unwrap();
        let Some(snapshot) = &inner.budget else {
            return BudgetUsageReport {
                utf8_bytes: 0,
                code_points: 0,
                messages: 0,
                images: 0,
                estimated_tokens: None,
                provider_tokens: ProviderTokenState::Unknown,
                limits: Vec::new(),
                configured_limit: None,
            };
        };
        let current = fingerprint(&self.ports);
        let state = if current != snapshot.fingerprint {
            EstimateState::Stale
        } else {
            snapshot.state
        };
        let provider_tokens = inner
            .steps
            .last()
            .and_then(|step| self.ports.models.usage(step.id))
            .map_or(ProviderTokenState::Unknown, |usage| {
                ProviderTokenState::Reported(usage.tokens)
            });
        BudgetUsageReport {
            utf8_bytes: snapshot.utf8_bytes,
            code_points: snapshot.code_points,
            messages: snapshot.messages,
            images: snapshot.images,
            estimated_tokens: Some(Estimate {
                tokens: snapshot.estimated_tokens,
                anchor: snapshot.anchor.clone(),
                state,
            }),
            provider_tokens,
            limits: snapshot.limits.clone(),
            configured_limit: snapshot.configured_limit,
        }
    }

    pub fn context(&self, step: StepId, attempt: u32) -> Result<ModelVisibleContext, ContextError> {
        Ok(self.attempt(step, attempt)?.context)
    }

    pub fn attempt(&self, step: StepId, attempt: u32) -> Result<AttemptRecord, ContextError> {
        let inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        inner.steps[position]
            .attempts
            .iter()
            .find(|item| item.attempt == attempt)
            .cloned()
            .ok_or(ContextError::UnknownAttempt { step, attempt })
    }

    pub fn attempts(&self, step: StepId) -> Result<Vec<AttemptRecord>, ContextError> {
        let inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        Ok(inner.steps[position].attempts.clone())
    }

    pub fn loss_records(&self, step: StepId) -> Result<Vec<LossRecord>, ContextError> {
        let inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        Ok(inner.steps[position].loss_records.clone())
    }

    pub fn revision_records(&self) -> Vec<RevisionRecord> {
        self.inner.lock().unwrap().revision_records.clone()
    }

    pub fn tool_snapshot(&self, step: StepId) -> Result<ToolSnapshot, ContextError> {
        let inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        let attempt = inner.steps[position]
            .attempts
            .last()
            .ok_or(ContextError::UnknownStep(step))?;
        Ok(attempt.snapshot.tool_snapshot.clone())
    }

    pub fn call_records(&self) -> Vec<CallRecord> {
        let inner = self.inner.lock().unwrap();
        self.ports
            .tools
            .facts()
            .calls
            .into_iter()
            .map(|call| {
                let snapshot = inner
                    .steps
                    .iter()
                    .find(|step| step.id == call.step)
                    .and_then(|step| step.attempts.last())
                    .map(|attempt| attempt.snapshot.tool_snapshot.clone());
                let expected = snapshot.as_ref().and_then(|snapshot| {
                    snapshot
                        .executable
                        .iter()
                        .find(|tool| tool.name == call.tool)
                        .map(|tool| tool.implementation.clone())
                });
                let binding = if call.implementation.is_some()
                    && call.implementation == expected
                    && snapshot.is_some()
                {
                    CallBinding::Corresponds
                } else {
                    CallBinding::Inconsistent
                };
                CallRecord {
                    call_id: call.call_id,
                    step: call.step,
                    tool: call.tool,
                    snapshot_step: snapshot.map(|_| call.step),
                    executed_implementation: call.implementation,
                    binding,
                }
            })
            .collect()
    }

    pub fn references(&self) -> Vec<ExternalizedReference> {
        let mut items = self.inner.lock().unwrap().references.clone();
        for item in &mut items {
            item.state = self.ports.external.state(&item.locator);
        }
        items
    }

    pub fn reference(&self, id: ReferenceId) -> Option<ExternalizedReference> {
        let found = self
            .inner
            .lock()
            .unwrap()
            .references
            .iter()
            .find(|item| item.id == id)
            .cloned();
        found.map(|mut item| {
            item.state = self.ports.external.state(&item.locator);
            item
        })
    }

    pub fn switch_records(&self) -> Vec<SwitchRecord> {
        self.inner.lock().unwrap().switch_records.clone()
    }

    pub fn raw_facts(&self) -> Vec<RawFact> {
        self.ports.history.facts().raw_facts
    }

    pub fn activity_history(&self) -> Vec<HistoryEntry> {
        self.ports.history.facts().activity_history
    }

    pub fn current_attempt(&self, step: StepId) -> Result<u32, ContextError> {
        let inner = self.inner.lock().unwrap();
        let position = Self::step_index(&inner, step)?;
        inner.steps[position]
            .attempts
            .last()
            .map(|attempt| attempt.attempt)
            .ok_or(ContextError::UnknownStep(step))
    }

    pub fn request_conditions(
        &self,
        step: StepId,
        attempt: u32,
    ) -> Result<RequestConditions, ContextError> {
        Ok(self.attempt(step, attempt)?.snapshot.conditions)
    }
}
