//! 方案设计中的各角色使用方代码，按契约骨架原样可编译、可运行。

use agent004_context_contract::contract::*;
use agent004_context_contract::stubs::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// 应用调用方：组装、重试、溢出恢复、模型切换、取消、运行中输入、投影、外部化与回读、读取报告（F01—F07）。
fn application_caller(caller: &ContextCaller, step: StepId) {
    let assembled = caller
        .assemble(AssembleRequest {
            model: "base".to_owned(),
            current_input: "帮我总结这份文件".to_owned(),
            budget: BudgetConfig {
                max_estimated_tokens: Some(12_000),
            },
        })
        .expect("组装");
    let _visible: &ModelVisibleContext = &assembled.context;
    let _inclusions: &Vec<MaterialInclusion> = &assembled.inclusions;

    let _retried: AttemptResult = caller.retry(assembled.step).expect("重试");
    let _recovered: ErrorOutcome = caller
        .record_model_error(assembled.step, ErrorClass::Overflow)
        .expect("溢出恢复");
    let _switched: SwitchOutcome = caller.switch_model(assembled.step, "narrow").expect("切换");
    let _revisions: Vec<RevisionRecord> = caller.revision_records();
    let _snapshot: ToolSnapshot = caller.tool_snapshot(assembled.step).expect("工具快照");
    let _conflicts: &Vec<ConflictView> = &assembled.context.conflicts;
    caller.cancel(assembled.step).expect("取消");
    let _acceptance: InputAcceptance = caller.submit_runtime_input("补充一句");
    let _model_change: InputAcceptance = caller.change_model_selection("base");
    let _late: InputAcceptance = caller
        .report_late_result(assembled.step, "晚到的工具结果")
        .expect("迟到结果");

    caller
        .apply_projection(
            step,
            ProjectionOperation::Replace {
                target: MaterialId(1),
                content: "压缩后的资料".to_owned(),
                provenance: Some(MaterialId(1)),
            },
        )
        .expect("投影");
    let _losses: Vec<LossRecord> = caller.loss_records(step).expect("损失");
    let stored = caller
        .externalize(step, MaterialId(1), InlineFallback::RetainInline)
        .expect("外部化");
    if let ExternalizeOutcome::Stored { reference } = stored {
        let _read_back: ReadResult = caller.read_externalized(reference);
    }
    let _context: ModelVisibleContext = caller.context(step, 1).expect("上下文");
    let _attempt: AttemptRecord = caller.attempt(step, 1).expect("尝试");
    let _attempts: Vec<AttemptRecord> = caller.attempts(step).expect("尝试列表");
    let _facts: Vec<RawFact> = caller.raw_facts();
    let _history: Vec<HistoryEntry> = caller.activity_history();
    let _report: BudgetUsageReport = caller.budget_report();
}

/// 指令与资料提供方：实现端口，读取自己提供的资料是否进入与未进入资料带来的损失（F01、F03）。
struct InstructionAndMaterialProvider {
    items: Vec<MaterialInput>,
    instructions: Vec<InstructionInput>,
}

impl InstructionSource for InstructionAndMaterialProvider {
    fn facts(&self) -> InstructionFacts {
        InstructionFacts {
            instructions: self.instructions.clone(),
            conflicts: Vec::new(),
        }
    }
}

impl MaterialSource for InstructionAndMaterialProvider {
    fn materials(&self) -> Vec<MaterialInput> {
        self.items.clone()
    }
}

fn instruction_provider(
    provider: &InstructionAndMaterialProvider,
    caller: &ContextCaller,
    assembled: &AssemblyResult,
) {
    for item in provider.facts().instructions {
        let _source = item.source;
        let _scope = item.scope;
    }
    for item in provider.materials() {
        let _include = item.include;
    }
    // 读取自己提供的资料是否进入本次模型可见上下文（F01-S2、S3）。
    for inclusion in &assembled.inclusions {
        let _outcome: &InclusionOutcome = &inclusion.outcome;
    }
    // 读取未进入资料与投影损失（F03）。
    let _losses: Vec<LossRecord> = caller.loss_records(assembled.step).expect("损失");
    let _visible = assembled
        .context
        .entries
        .iter()
        .filter(|entry| entry.material == MaterialId(1))
        .count();
}

/// 历史提供方：提供原始事实与活动历史，读取模型可见上下文中的历史投影与请求快照中的历史边界（F03、F05）。
struct HistoryProvider {
    facts: Vec<RawFact>,
    activity: Vec<HistoryEntry>,
}

impl HistorySource for HistoryProvider {
    fn facts(&self) -> HistoryFacts {
        HistoryFacts {
            raw_facts: self.facts.clone(),
            activity_history: self.activity.clone(),
        }
    }
}

fn history_provider(caller: &ContextCaller, history: &HistoryProvider, step: StepId) {
    let facts: HistoryFacts = history.facts();
    let _raw: Vec<RawFact> = facts.raw_facts;
    let _activity: Vec<HistoryEntry> = facts.activity_history;
    let _history: Vec<HistoryEntry> = caller.activity_history();
    // 读取模型可见上下文中的历史投影（F05）。
    let context: ModelVisibleContext = caller.context(step, 1).expect("上下文");
    let _projected = context
        .entries
        .iter()
        .filter(|entry| entry.scope == Scope::History)
        .count();
    // 读取请求快照中的历史边界（F03、F05）。
    let attempt: AttemptRecord = caller.attempt(step, 1).expect("尝试");
    let _boundary: HistoryBoundary = attempt.snapshot.history_boundary;
}

/// 工具提供方：声明工具、执行集合、结果与调用报告，读取工具快照、调用记录、损失与外部化结果（F02、F03、F04）。
struct ToolProvider {
    declarations: Vec<ToolDeclarationInput>,
    executable: Vec<ExecutableTool>,
    results: Vec<ToolResultInput>,
    calls: Vec<ToolCallReport>,
}

impl ToolSource for ToolProvider {
    fn facts(&self) -> ToolFacts {
        ToolFacts {
            declarations: self.declarations.clone(),
            executable: self.executable.clone(),
            results: self.results.clone(),
            calls: self.calls.clone(),
        }
    }
}

fn tool_provider(
    caller: &ContextCaller,
    observer: &ContextObserver,
    tools: &ToolProvider,
    step: StepId,
) -> Vec<CallRecord> {
    let facts = tools.facts();
    let _results = facts.results;
    let snapshot: ToolSnapshot = caller.tool_snapshot(step).expect("快照");
    let _attempt: u32 = snapshot.attempt;
    let _losses: Vec<LossRecord> = caller.loss_records(step).expect("损失");
    let outcome = caller.externalize(step, MaterialId(1), InlineFallback::RetainInline);
    match outcome {
        Ok(ExternalizeOutcome::Stored { reference }) => {
            let _read: ReadResult = caller.read_externalized(reference);
        }
        Ok(ExternalizeOutcome::Failed { fallback }) => {
            let _fallback: ExternalizeFallback = fallback;
        }
        Err(error) => {
            let _error: ContextError = error;
        }
    }
    observer.call_records()
}

/// 模型与 Provider：提供能力、路由与用量；错误类别由应用调用方经 `record_model_error` 报告。读取请求条件与模型可见上下文（F01、F05）。
struct ModelProvider {
    capabilities: HashMap<String, ModelCapability>,
}

impl ModelSource for ModelProvider {
    fn info(&self, model: &str) -> ModelInfo {
        ModelInfo {
            capability: self.capabilities.get(model).cloned(),
            route: RouteConditions {
                provider: "local-provider".to_owned(),
                route: model.to_owned(),
            },
        }
    }

    fn usage(&self, _step: StepId) -> Option<ProviderUsage> {
        None
    }
}

fn model_provider(provider: &ProviderView, step: StepId) {
    let conditions: RequestConditions = provider.request_conditions(step, 1).expect("条件");
    let _model: &str = &conditions.capability.model;
    let _context: ModelVisibleContext = provider.context(step, 1).expect("上下文");
}

/// 外部内容存储方：实现外部存储端口。
#[derive(Default)]
struct LocalStore {
    items: Mutex<HashMap<String, String>>,
    cleaned: Mutex<HashMap<String, InvalidationCause>>,
    next: Mutex<u64>,
}

impl ExternalContentWriter for LocalStore {
    fn save(&self, content: &str) -> SaveResult {
        let mut next = self.next.lock().unwrap();
        *next += 1;
        let locator = format!("local://{next}");
        self.items
            .lock()
            .unwrap()
            .insert(locator.clone(), content.to_owned());
        let preview: String = content.chars().take(4).collect();
        SaveResult::Saved {
            locator,
            preview,
            retention: "保留 24 小时".to_owned(),
        }
    }
}

impl ExternalContentReader for LocalStore {
    fn read(&self, locator: &str) -> ReadResult {
        if let Some(cause) = self.cleaned.lock().unwrap().get(locator) {
            return ReadResult::Invalidated(*cause);
        }
        match self.items.lock().unwrap().get(locator) {
            Some(content) => ReadResult::Complete(content.clone()),
            None => ReadResult::ReadFailed,
        }
    }

    fn state(&self, locator: &str) -> ReferenceState {
        match self.cleaned.lock().unwrap().get(locator) {
            Some(cause) => ReferenceState::Invalidated(*cause),
            None => ReferenceState::Readable,
        }
    }
}

/// 观察与评价方：读取各观察面（F01—F07）。
fn observer_view(observer: &ContextObserver, step: StepId) {
    let _context = observer.context(step, 1).expect("上下文");
    let _attempt: AttemptRecord = observer.attempt(step, 1).expect("尝试");
    let _attempts: Vec<AttemptRecord> = observer.attempts(step).expect("尝试列表");
    let _losses: Vec<LossRecord> = observer.loss_records(step).expect("损失");
    let _revisions: Vec<RevisionRecord> = observer.revision_records();
    let _tool_snapshot: ToolSnapshot = observer.tool_snapshot(step).expect("工具快照");
    let _calls: Vec<CallRecord> = observer.call_records();
    let _references: Vec<ExternalizedReference> = observer.references();
    let _report: BudgetUsageReport = observer.budget_report();
    let _switches: Vec<SwitchRecord> = observer.switch_records();
    let _facts: Vec<RawFact> = observer.raw_facts();
    let _history: Vec<HistoryEntry> = observer.activity_history();
}

#[test]
fn all_role_use_cases_run_against_contract() {
    let store = Arc::new(LocalStore::default());
    let instruction_and_material = Arc::new(InstructionAndMaterialProvider {
        items: vec![material(1, "一段资料", 1)],
        instructions: vec![instruction(10, "系统指令", 1)],
    });
    let history = Arc::new(HistoryProvider {
        facts: vec![RawFact {
            id: "f1".to_owned(),
            content: "原始事实".to_owned(),
        }],
        activity: vec![HistoryEntry {
            id: MaterialId(20),
            content: "活动历史".to_owned(),
            order: 1,
        }],
    });
    let tools = Arc::new(ToolProvider {
        declarations: vec![declaration("search", 1)],
        executable: vec![ExecutableTool {
            name: "search".to_owned(),
            implementation: "search-v1".to_owned(),
        }],
        results: vec![],
        calls: vec![],
    });
    let models = Arc::new(ModelProvider {
        capabilities: HashMap::from([
            (
                "base".to_owned(),
                ModelCapability {
                    model: "base".to_owned(),
                    modalities: vec!["text".to_owned()],
                    context_window: 64_000,
                    output_reserve: 4_000,
                    auto_compact_threshold: 50_000,
                },
            ),
            (
                "narrow".to_owned(),
                ModelCapability {
                    model: "narrow".to_owned(),
                    modalities: vec!["text".to_owned()],
                    context_window: 32_000,
                    output_reserve: 2_000,
                    auto_compact_threshold: 24_000,
                },
            ),
        ]),
    });
    let ports = ContextPorts {
        instructions: instruction_and_material.clone() as Arc<dyn InstructionSource>,
        materials: instruction_and_material.clone() as Arc<dyn MaterialSource>,
        history: history.clone() as Arc<dyn HistorySource>,
        tools: tools.clone() as Arc<dyn ToolSource>,
        models: models.clone() as Arc<dyn ModelSource>,
        external: store.clone() as Arc<dyn ExternalStore>,
    };
    let (caller, observer, provider) = context(ports);
    let assembled = caller.assemble(request("base", "输入")).unwrap();

    instruction_provider(&instruction_and_material, &caller, &assembled);
    history_provider(&caller, &history, assembled.step);
    application_caller(&caller, assembled.step);
    let _calls: Vec<CallRecord> = tool_provider(&caller, &observer, &tools, assembled.step);
    model_provider(&provider, assembled.step);
    observer_view(&observer, assembled.step);
}
