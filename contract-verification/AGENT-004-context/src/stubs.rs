//! 可脚本化的提供方端口桩，供场景用例与探针用例驱动。

use crate::contract::*;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct StubInstructions {
    pub instructions: Mutex<Vec<InstructionInput>>,
    pub conflicts: Mutex<Vec<ConflictDeclaration>>,
}

impl StubInstructions {
    pub fn set(&self, items: Vec<InstructionInput>) {
        *self.instructions.lock().unwrap() = items;
    }

    pub fn set_conflicts(&self, items: Vec<ConflictDeclaration>) {
        *self.conflicts.lock().unwrap() = items;
    }

    pub fn instructions(&self) -> Vec<InstructionInput> {
        self.instructions.lock().unwrap().clone()
    }

    pub fn conflicts(&self) -> Vec<ConflictDeclaration> {
        self.conflicts.lock().unwrap().clone()
    }
}

impl InstructionSource for StubInstructions {
    fn facts(&self) -> InstructionFacts {
        InstructionFacts {
            instructions: self.instructions(),
            conflicts: self.conflicts(),
        }
    }
}

#[derive(Default)]
pub struct StubMaterials {
    pub materials: Mutex<Vec<MaterialInput>>,
}

impl StubMaterials {
    pub fn set(&self, items: Vec<MaterialInput>) {
        *self.materials.lock().unwrap() = items;
    }
}

impl MaterialSource for StubMaterials {
    fn materials(&self) -> Vec<MaterialInput> {
        self.materials.lock().unwrap().clone()
    }
}

#[derive(Default)]
pub struct StubHistory {
    pub raw_facts: Mutex<Vec<RawFact>>,
    pub activity: Mutex<Vec<HistoryEntry>>,
}

impl StubHistory {
    pub fn set(&self, facts: Vec<RawFact>, activity: Vec<HistoryEntry>) {
        *self.raw_facts.lock().unwrap() = facts;
        *self.activity.lock().unwrap() = activity;
    }

    pub fn set_activity(&self, activity: Vec<HistoryEntry>) {
        *self.activity.lock().unwrap() = activity;
    }

    pub fn raw_facts(&self) -> Vec<RawFact> {
        self.raw_facts.lock().unwrap().clone()
    }

    pub fn activity_history(&self) -> Vec<HistoryEntry> {
        self.activity.lock().unwrap().clone()
    }
}

impl HistorySource for StubHistory {
    fn facts(&self) -> HistoryFacts {
        HistoryFacts {
            raw_facts: self.raw_facts(),
            activity_history: self.activity_history(),
        }
    }
}

#[derive(Default)]
pub struct StubTools {
    pub declarations: Mutex<Vec<ToolDeclarationInput>>,
    pub executable: Mutex<Vec<ExecutableTool>>,
    pub results: Mutex<Vec<ToolResultInput>>,
    pub calls: Mutex<Vec<ToolCallReport>>,
}

impl StubTools {
    pub fn set_declarations(&self, items: Vec<ToolDeclarationInput>) {
        *self.declarations.lock().unwrap() = items;
    }

    pub fn set_executable(&self, items: Vec<ExecutableTool>) {
        *self.executable.lock().unwrap() = items;
    }

    pub fn set_results(&self, items: Vec<ToolResultInput>) {
        *self.results.lock().unwrap() = items;
    }

    pub fn set_calls(&self, items: Vec<ToolCallReport>) {
        *self.calls.lock().unwrap() = items;
    }

    pub fn declarations(&self) -> Vec<ToolDeclarationInput> {
        self.declarations.lock().unwrap().clone()
    }

    pub fn executable(&self) -> Vec<ExecutableTool> {
        self.executable.lock().unwrap().clone()
    }

    pub fn results(&self) -> Vec<ToolResultInput> {
        self.results.lock().unwrap().clone()
    }

    pub fn calls(&self) -> Vec<ToolCallReport> {
        self.calls.lock().unwrap().clone()
    }
}

impl ToolSource for StubTools {
    fn facts(&self) -> ToolFacts {
        ToolFacts {
            declarations: self.declarations(),
            executable: self.executable(),
            results: self.results(),
            calls: self.calls(),
        }
    }
}

pub struct StubModels {
    pub capabilities: Mutex<HashMap<String, ModelCapability>>,
    pub routes: Mutex<HashMap<String, RouteConditions>>,
    pub usage: Mutex<HashMap<StepId, ProviderUsage>>,
    pub compression_ok: Mutex<HashMap<String, bool>>,
}

impl Default for StubModels {
    fn default() -> Self {
        let mut capabilities = HashMap::new();
        capabilities.insert(
            "base".to_owned(),
            ModelCapability {
                model: "base".to_owned(),
                modalities: vec!["text".to_owned(), "image".to_owned()],
                context_window: 100_000,
                output_reserve: 8_000,
                auto_compact_threshold: 80_000,
            },
        );
        capabilities.insert(
            "narrow".to_owned(),
            ModelCapability {
                model: "narrow".to_owned(),
                modalities: vec!["text".to_owned()],
                context_window: 32_000,
                output_reserve: 4_000,
                auto_compact_threshold: 24_000,
            },
        );
        let mut routes = HashMap::new();
        routes.insert(
            "base".to_owned(),
            RouteConditions {
                provider: "stub-provider".to_owned(),
                route: "primary".to_owned(),
            },
        );
        routes.insert(
            "narrow".to_owned(),
            RouteConditions {
                provider: "stub-provider".to_owned(),
                route: "narrow-route".to_owned(),
            },
        );
        Self {
            capabilities: Mutex::new(capabilities),
            routes: Mutex::new(routes),
            usage: Mutex::new(HashMap::new()),
            compression_ok: Mutex::new(HashMap::new()),
        }
    }
}

impl StubModels {
    pub fn add_model(&self, capability: ModelCapability, route: RouteConditions) {
        self.routes
            .lock()
            .unwrap()
            .insert(capability.model.clone(), route);
        self.capabilities
            .lock()
            .unwrap()
            .insert(capability.model.clone(), capability);
    }

    pub fn remove_model(&self, model: &str) {
        self.capabilities.lock().unwrap().remove(model);
    }

    pub fn report_usage(&self, step: StepId, tokens: u64) {
        self.usage
            .lock()
            .unwrap()
            .insert(step, ProviderUsage { tokens });
    }

    pub fn set_compression(&self, model: &str, ok: bool) {
        self.compression_ok
            .lock()
            .unwrap()
            .insert(model.to_owned(), ok);
    }
}

impl ModelSource for StubModels {
    fn info(&self, model: &str) -> ModelInfo {
        ModelInfo {
            capability: self.capabilities.lock().unwrap().get(model).cloned(),
            route: self
                .routes
                .lock()
                .unwrap()
                .get(model)
                .cloned()
                .unwrap_or(RouteConditions {
                    provider: "stub-provider".to_owned(),
                    route: model.to_owned(),
                }),
        }
    }

    fn usage(&self, step: StepId) -> Option<ProviderUsage> {
        self.usage.lock().unwrap().get(&step).copied()
    }

    fn compression_before_switch_succeeds(&self, model: &str) -> bool {
        self.compression_ok
            .lock()
            .unwrap()
            .get(model)
            .copied()
            .unwrap_or(true)
    }
}

enum SaveScript {
    Failed,
}

#[derive(Default)]
pub struct StubExternalStore {
    saves: Mutex<Vec<SaveScript>>,
    stored: Mutex<HashMap<String, String>>,
    read_state: Mutex<HashMap<String, ReadResult>>,
    next: Mutex<u64>,
}

impl StubExternalStore {
    pub fn fail_next_save(&self) {
        self.saves.lock().unwrap().insert(0, SaveScript::Failed);
    }

    pub fn set_read(&self, locator: &str, result: ReadResult) {
        self.read_state
            .lock()
            .unwrap()
            .insert(locator.to_owned(), result);
    }

    pub fn stored(&self) -> HashMap<String, String> {
        self.stored.lock().unwrap().clone()
    }
}

impl ExternalContentWriter for StubExternalStore {
    fn save(&self, content: &str) -> SaveResult {
        let script = {
            let mut saves = self.saves.lock().unwrap();
            if saves.is_empty() {
                None
            } else {
                Some(saves.remove(0))
            }
        };
        match script {
            Some(SaveScript::Failed) => SaveResult::Failed,
            _ => {
                let mut next = self.next.lock().unwrap();
                *next += 1;
                let locator = format!("ext://{next}");
                self.stored
                    .lock()
                    .unwrap()
                    .insert(locator.clone(), content.to_owned());
                let mut preview: String = content.chars().take(4).collect();
                preview.push('…');
                SaveResult::Saved {
                    locator,
                    preview,
                    retention: "保留 1 天".to_owned(),
                }
            }
        }
    }
}

impl ExternalContentReader for StubExternalStore {
    fn read(&self, locator: &str) -> ReadResult {
        if let Some(result) = self.read_state.lock().unwrap().get(locator) {
            return result.clone();
        }
        match self.stored.lock().unwrap().get(locator) {
            Some(content) => ReadResult::Complete(content.clone()),
            None => ReadResult::ReadFailed,
        }
    }

    fn state(&self, locator: &str) -> ReferenceState {
        match self.read_state.lock().unwrap().get(locator) {
            Some(ReadResult::Invalidated(cause)) => ReferenceState::Invalidated(*cause),
            _ => ReferenceState::Readable,
        }
    }
}

/// 一套默认端口与可操作桩，测试按需修改。
pub struct Harness {
    pub instructions: std::sync::Arc<StubInstructions>,
    pub materials: std::sync::Arc<StubMaterials>,
    pub history: std::sync::Arc<StubHistory>,
    pub tools: std::sync::Arc<StubTools>,
    pub models: std::sync::Arc<StubModels>,
    pub external: std::sync::Arc<StubExternalStore>,
    pub caller: ContextCaller,
    pub observer: ContextObserver,
    pub provider: ProviderView,
}

impl Harness {
    pub fn new() -> Self {
        let instructions = std::sync::Arc::new(StubInstructions::default());
        let materials = std::sync::Arc::new(StubMaterials::default());
        let history = std::sync::Arc::new(StubHistory::default());
        let tools = std::sync::Arc::new(StubTools::default());
        let models = std::sync::Arc::new(StubModels::default());
        let external = std::sync::Arc::new(StubExternalStore::default());
        let ports = ContextPorts {
            instructions: std::sync::Arc::clone(&instructions)
                as std::sync::Arc<dyn InstructionSource>,
            materials: std::sync::Arc::clone(&materials) as std::sync::Arc<dyn MaterialSource>,
            history: std::sync::Arc::clone(&history) as std::sync::Arc<dyn HistorySource>,
            tools: std::sync::Arc::clone(&tools) as std::sync::Arc<dyn ToolSource>,
            models: std::sync::Arc::clone(&models) as std::sync::Arc<dyn ModelSource>,
            external: std::sync::Arc::clone(&external) as std::sync::Arc<dyn ExternalStore>,
        };
        let (caller, observer, provider) = context(ports);
        Self {
            instructions,
            materials,
            history,
            tools,
            models,
            external,
            caller,
            observer,
            provider,
        }
    }
}

impl Default for Harness {
    fn default() -> Self {
        Self::new()
    }
}

// 简化构造辅助。
pub fn instruction(id: u64, content: &str, order: u32) -> InstructionInput {
    InstructionInput {
        id: MaterialId(id),
        source: SourceName("system".to_owned()),
        scope: Scope::System,
        content: content.to_owned(),
        order,
        revision: RevisionKind::Added,
        priority: None,
        trust: None,
    }
}

pub fn material(id: u64, content: &str, order: u32) -> MaterialInput {
    MaterialInput {
        id: MaterialId(id),
        source: SourceName("workspace".to_owned()),
        scope: Scope::Workspace,
        content: content.to_owned(),
        order,
        kind: MaterialKind::Text,
        include: true,
        priority: None,
        trust: None,
    }
}

pub fn declaration(name: &str, order: u32) -> ToolDeclarationInput {
    ToolDeclarationInput {
        name: name.to_owned(),
        order,
        revision: RevisionKind::Added,
        source: SourceName("tools".to_owned()),
        scope: Scope::Environment,
    }
}

pub fn request(model: &str, input: &str) -> AssembleRequest {
    AssembleRequest {
        model: model.to_owned(),
        current_input: input.to_owned(),
        budget: BudgetConfig {
            max_estimated_tokens: None,
        },
    }
}
