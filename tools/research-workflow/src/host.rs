use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::cli;
use crate::model::{Diagnostic, Phase, SCHEMA_VERSION, SUPPORTED_WORKFLOW_VERSIONS, State};
use crate::rules::{self, RuleContext, RuleId};
use crate::snapshot::{
    capture_for_topic, ensure_supported_spec, global_source_index_path, normalize_path, plan_path,
    read_spec, relative_path, research_path, resolve_topic_relative, sources_path, state_path,
    status_path,
};
use crate::store::read_state;
use crate::workflow::Request;

#[derive(Debug, Deserialize)]
struct HookInput {
    hook_event_name: String,
    tool_name: String,
    tool_input: Value,
    #[serde(default)]
    tool_response: Option<Value>,
}

pub fn handle(root: &Path, input: &str) -> Option<Value> {
    let event = serde_json::from_str::<Value>(input)
        .ok()
        .and_then(|value| value.get("hook_event_name")?.as_str().map(str::to_owned));
    let parsed: Result<HookInput, _> = serde_json::from_str(input);
    let input = match parsed {
        Ok(input) => input,
        Err(error) => {
            return Some(match event.as_deref() {
                Some("PostToolUse") => post_failure(format!("Hook 输入无效：{error}")),
                _ => failure("PreToolUse", format!("Hook 输入无效：{error}")),
            });
        }
    };
    match input.hook_event_name.as_str() {
        "PreToolUse" => pre(root, &input).map(|reason| failure("PreToolUse", reason)),
        "PostToolUse" => post(root, &input),
        other => Some(failure("PreToolUse", format!("不支持的 Hook 事件 {other}"))),
    }
}

pub fn failure(event: &str, message: String) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": event,
            "permissionDecision": "deny",
            "permissionDecisionReason": message,
        }
    })
}

fn post_failure(message: String) -> Value {
    context(format!(
        "POST_CHECK_FAILED：{message}。后续迁移仍会独立执行完整检查。"
    ))
}

fn context(message: String) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": message,
        }
    })
}

fn pre(root: &Path, input: &HookInput) -> Option<String> {
    let result = match input.tool_name.as_str() {
        "Write" | "Edit" | "NotebookEdit" => {
            required_path(input).and_then(|path| check_write(root, &path))
        }
        "Read" => required_path(input).and_then(|path| check_read(root, &path)),
        "Grep" | "Glob" => {
            let path = input
                .tool_input
                .get("path")
                .and_then(Value::as_str)
                .map(PathBuf::from)
                .unwrap_or_else(|| root.to_path_buf());
            check_read(root, &path)
        }
        "Bash" => input
            .tool_input
            .get("command")
            .and_then(Value::as_str)
            .ok_or_else(|| "Bash 缺少 command 字符串".to_owned())
            .and_then(|command| check_bash(root, command)),
        "Agent" => check_agent(root, input),
        _ => Ok(()),
    };
    result.err()
}

fn required_path(input: &HookInput) -> Result<PathBuf, String> {
    let value = input
        .tool_input
        .get("file_path")
        .or_else(|| input.tool_input.get("notebook_path"))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{} 缺少绝对文件路径", input.tool_name))?;
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err("受控文件路径必须是绝对路径".to_owned());
    }
    Ok(path)
}

fn normalized_relative(root: &Path, path: &Path) -> Result<String, String> {
    relative_path(root, path).map_err(|error| error.message)
}

fn normalize_host_path(root: &Path, path: &Path) -> Result<PathBuf, String> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    normalize_path(Path::new("/"), &path).map_err(|error| error.message)
}

fn check_read(root: &Path, path: &Path) -> Result<(), String> {
    let normalized = normalize_host_path(root, path)?;
    if !normalized.starts_with(root) {
        return Ok(());
    }
    let relative = normalized_relative(root, &normalized)?;
    if relative == "external" || relative.starts_with("external/") {
        return Err(
            "直接读取 external/ 无法关联 Topic；改用 RESEARCH_TOPIC=<TOPIC> 的 Bash 只读命令"
                .to_owned(),
        );
    }
    Ok(())
}

fn check_write(root: &Path, path: &Path) -> Result<(), String> {
    let normalized = normalize_host_path(root, path)?;
    if !normalized.starts_with(root) {
        return Ok(());
    }
    let relative = normalized_relative(root, &normalized)?;
    check_relative_write(root, &relative)
}

fn check_relative_write(root: &Path, relative: &str) -> Result<(), String> {
    if is_authority_path(relative) {
        return Err(format!("{relative} 只能由 research-workflow 写入"));
    }
    if let Some(topic) = topic_from_path(relative) {
        return check_topic_write(root, &topic, relative);
    }
    if is_research_shared_document(relative) {
        return Ok(());
    }
    if relative.starts_with("docs/research/") {
        let topics = research_path_topics(root, relative)?;
        let [topic] = topics.as_slice() else {
            return Err(format!(
                "{relative} 无法唯一关联 Topic；先在对应 sources.json 登记 case_path"
            ));
        };
        return check_research_write(root, topic, relative);
    }
    Ok(())
}

fn is_authority_path(relative: &str) -> bool {
    topic_from_path(relative)
        .is_some_and(|topic| relative == state_path(&topic) || relative == status_path(&topic))
}

fn topic_from_path(path: &str) -> Option<String> {
    let mut segments = path.split('/');
    if segments.next()? != "docs" || segments.next()? != "topics" {
        return None;
    }
    let topic = segments.next()?.to_owned();
    if topic == "_template" || topic == "README.md" {
        return None;
    }
    (!topic.is_empty()).then_some(topic)
}

fn is_research_shared_document(path: &str) -> bool {
    path == "docs/research/README.md" || path.starts_with("docs/research/_template/")
}

fn historical_adoption_allows(
    root: &Path,
    state: &crate::model::State,
    topic: &str,
    relative: &str,
) -> bool {
    state.records.iter().any(|record| {
        record.event_type == "initialize"
            && record.decision == "accepted"
            && record
                .input_manifest
                .iter()
                .any(|file| file.path == research_path(topic) && file.sha256.is_some())
            && record
                .input_manifest
                .iter()
                .any(|file| file.path == relative && file.sha256.is_some())
    }) && root.join(relative).is_file()
}

fn check_topic_write(root: &Path, topic: &str, relative: &str) -> Result<(), String> {
    let state = match read_state(root, topic) {
        Ok(state) => state,
        Err(_) if relative == plan_path(topic) => return Ok(()),
        Err(_) => {
            return Err(format!(
                "Topic {topic} 尚未受控；只能先起草 00-research-plan.md 并执行 init"
            ));
        }
    };
    ensure_state_compatible(root, &state)?;
    let phase = state.phase;
    if phase == Phase::Paused {
        return Err(format!("Topic {topic} 已暂停，恢复前不能修改研究材料"));
    }
    if relative == plan_path(topic)
        || relative == format!("docs/topics/{topic}/00-research-plan.tmp.md")
    {
        return match phase {
            Phase::PendingConfirmation | Phase::Researching => Ok(()),
            _ => Err(format!("{topic} 当前为 {phase}，不能修改研究计划")),
        };
    }
    if relative == sources_path(topic) {
        return match phase {
            Phase::PendingConfirmation => Ok(()),
            Phase::Researching => require_valid_plan(root, &state),
            _ => Err(format!("{topic} 当前为 {phase}，不能修改来源覆盖记录")),
        };
    }
    if relative == research_path(topic) {
        return match phase {
            Phase::PendingConfirmation
                if historical_adoption_allows(root, &state, topic, relative) =>
            {
                Ok(())
            }
            Phase::Researching => require_valid_plan(root, &state),
            Phase::ResearchReview if root.join(relative).is_file() => Ok(()),
            Phase::ResearchReview => Err("调研审查只能修订既有调研正文".to_owned()),
            _ => Err(format!("{topic} 当前为 {phase}，不能写入调研正文")),
        };
    }
    if relative == format!("docs/topics/{topic}/02-design.md") {
        return if phase == Phase::Designing {
            Ok(())
        } else {
            Err(format!("{topic} 当前为 {phase}，不能创建或修改设计文档"))
        };
    }
    Err(format!("{relative} 不属于当前阶段允许修改的研究材料"))
}

fn check_research_write(root: &Path, topic: &str, relative: &str) -> Result<(), String> {
    let state = read_state(root, topic).map_err(|error| error.message)?;
    ensure_state_compatible(root, &state)?;
    if state.phase == Phase::PendingConfirmation {
        if relative == global_source_index_path() {
            return Ok(());
        }
        if historical_adoption_allows(root, &state, topic, relative) {
            return Ok(());
        }
    }
    if state.phase != Phase::Researching {
        return Err(format!(
            "{topic} 当前为 {}，不能修改研究案例或索引",
            state.phase
        ));
    }
    require_valid_plan(root, &state)
}

fn research_path_topics(root: &Path, relative: &str) -> Result<Vec<String>, String> {
    if relative == global_source_index_path() {
        let mut topics = Vec::new();
        for topic in controlled_topics(root)? {
            let state = read_state(root, &topic).map_err(|error| error.message)?;
            if state.phase == Phase::PendingConfirmation
                || (state.phase == Phase::Researching
                    && plan_is_valid(root, &state).unwrap_or(false))
            {
                topics.push(topic);
            }
        }
        return Ok(topics);
    }
    let mut matches = BTreeSet::new();
    for topic in controlled_topics(root)? {
        let bytes = match std::fs::read(root.join(sources_path(&topic))) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.to_string()),
        };
        let sources: crate::model::SourcesFile =
            serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
        for source in sources.sources {
            if source.case_path.as_deref().is_some_and(|path| {
                resolve_topic_relative(&topic, path).is_ok_and(|case| case == relative)
            }) {
                matches.insert(topic.clone());
            }
        }
    }
    Ok(matches.into_iter().collect())
}

fn controlled_topics(root: &Path) -> Result<Vec<String>, String> {
    let directory = root.join("docs/topics");
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut topics = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
        {
            let topic = entry.file_name().to_string_lossy().into_owned();
            if root.join(state_path(&topic)).is_file() {
                topics.push(topic);
            }
        }
    }
    topics.sort();
    Ok(topics)
}

fn ensure_state_compatible(root: &Path, state: &State) -> Result<(), String> {
    let spec = read_spec(root).map_err(|error| error.message)?;
    ensure_supported_spec(&spec).map_err(|error| error.message)?;
    if !SUPPORTED_WORKFLOW_VERSIONS.contains(&state.workflow_version) {
        return Err("WORKFLOW_VERSION_UNSUPPORTED：停止当前受控动作".to_owned());
    }
    if state.workflow_version != spec.version {
        return Err("WORKFLOW_VERSION_MISMATCH：停止当前受控动作".to_owned());
    }
    Ok(())
}

fn require_valid_plan(root: &Path, state: &State) -> Result<(), String> {
    if plan_is_valid(root, state)? {
        Ok(())
    } else {
        Err(format!(
            "{} 的计划确认已失效或不存在；重新确认前只能修订计划或读取状态",
            state.topic
        ))
    }
}

fn plan_is_valid(root: &Path, state: &State) -> Result<bool, String> {
    let snapshot = capture_for_topic(root, &state.topic).map_err(|error| error.message)?;
    let objects = snapshot.object_versions(&state.topic, true);
    Ok(rules::plan_confirmation_valid(
        state,
        objects.get("plan_sha256"),
    ))
}

fn check_agent(root: &Path, input: &HookInput) -> Result<(), String> {
    let prompt = input
        .tool_input
        .get("prompt")
        .and_then(Value::as_str)
        .ok_or_else(|| "Agent 缺少 prompt".to_owned())?;
    let topic = prompt
        .lines()
        .find_map(|line| line.trim().strip_prefix("Research-Topic:"))
        .map(str::trim)
        .filter(|topic| !topic.is_empty())
        .ok_or_else(|| {
            "第一阶段 Agent 调用必须在 prompt 中包含 Research-Topic: <TOPIC>".to_owned()
        })?;
    let state = read_state(root, topic).map_err(|error| error.message)?;
    ensure_state_compatible(root, &state)?;
    match state.phase {
        Phase::Researching => require_valid_plan(root, &state),
        Phase::Designing => Ok(()),
        _ => Err(format!(
            "{topic} 当前为 {}，不能启动研究或设计子代理",
            state.phase
        )),
    }
}

fn check_bash(root: &Path, command: &str) -> Result<(), String> {
    let tokens = shell_tokens(command)?;
    if tokens.is_empty() {
        return Ok(());
    }
    let command_position = tokens
        .iter()
        .position(|token| !is_env_assignment(token))
        .unwrap_or(tokens.len());
    let is_controller = tokens.get(command_position).is_some_and(|token| {
        token.as_str() == "research-workflow" || token.ends_with("/research-workflow")
    });
    if is_controller
        && tokens[command_position + 1..]
            .iter()
            .any(|token| token == "host-hook")
    {
        return Err("host-hook 只能由项目 Hook 配置调用".to_owned());
    }
    if is_controller {
        let position = command_position;
        if tokens[position + 1..]
            .iter()
            .any(|token| is_shell_operator(token))
        {
            return Err("控制器命令必须是单独、可解析的调用".to_owned());
        }
        let mut args = vec!["research-workflow".to_owned()];
        args.extend(tokens[position + 1..].iter().cloned());
        let invocation =
            cli::parse_from(args.into_iter().map(std::ffi::OsString::from)).map_err(|output| {
                output
                    .diagnostics
                    .first()
                    .map(|diagnostic| diagnostic.message.clone())
                    .unwrap_or_else(|| "控制器参数无效".to_owned())
            })?;
        return check_invocation(root, invocation);
    }
    if command.contains("research-workflow")
        && tokens.first().is_some_and(|command| {
            matches!(
                command.as_str(),
                "bash" | "sh" | "zsh" | "env" | "command" | "xargs" | "time"
            )
        })
    {
        return Err("无法识别的控制器包装调用已拒绝".to_owned());
    }
    let topic = tokens
        .iter()
        .find_map(|token| token.strip_prefix("RESEARCH_TOPIC=").map(str::to_owned));
    let accesses_external = command_contains_external(&tokens);
    if accesses_external {
        let topic = topic.clone().ok_or_else(|| {
            "访问 external/ 必须设置 RESEARCH_TOPIC=<TOPIC>，并使用只读命令".to_owned()
        })?;
        if bash_writes(command, &tokens) || !bash_is_readonly(&tokens) {
            return Err("external/ 只允许带 Topic 的明确只读命令".to_owned());
        }
        let state = read_state(root, &topic).map_err(|error| error.message)?;
        ensure_state_compatible(root, &state)?;
        if state.phase != Phase::Researching {
            return Err(format!(
                "{topic} 当前为 {}，不能访问 external/",
                state.phase
            ));
        }
        require_valid_plan(root, &state)?;
    }
    let controlled_paths = bash_controlled_paths(root, &tokens)?;
    let index_only = bash_is_index_only(&tokens);
    for path in controlled_paths {
        if index_only {
            continue;
        }
        if bash_writes(command, &tokens) {
            if let Some(topic) = topic.as_deref()
                && topic_from_path(&path)
                    .as_deref()
                    .is_some_and(|value| value != topic)
            {
                return Err("RESEARCH_TOPIC 与写入路径所属 Topic 不一致".to_owned());
            }
            check_relative_write(root, &path)?;
        } else if !bash_is_readonly(&tokens) {
            return Err(format!("无法可靠分类的研究材料命令已拒绝：{path}"));
        }
    }
    Ok(())
}

fn check_invocation(root: &Path, invocation: cli::Invocation) -> Result<(), String> {
    match invocation {
        cli::Invocation::HostHook => Err("host-hook 只能由项目 Hook 配置调用".to_owned()),
        cli::Invocation::Status(_)
        | cli::Invocation::Check(_)
        | cli::Invocation::Project(_)
        | cli::Invocation::Verify(_) => Ok(()),
        cli::Invocation::Request(Request::Init { topic }) => {
            if root.join(state_path(&topic)).exists() {
                Err("Topic 已初始化；重复 init 由控制器核对".to_owned())
            } else {
                Ok(())
            }
        }
        cli::Invocation::Request(request) => {
            let state = read_state(root, request.topic()).map_err(|error| error.message)?;
            ensure_state_compatible(root, &state)?;
            let allowed = match request {
                Request::ConfirmPlan { .. } => {
                    matches!(state.phase, Phase::PendingConfirmation | Phase::Researching)
                }
                Request::ConfirmResearch { .. } | Request::ReturnForEvidence { .. } => {
                    state.phase == Phase::ResearchReview
                }
                Request::SubmitReview { .. } => state.phase == Phase::Researching,
                Request::Pause { .. } => matches!(
                    state.phase,
                    Phase::PendingConfirmation | Phase::Researching | Phase::ResearchReview
                ),
                Request::Resume { .. } => state.phase == Phase::Paused,
                Request::Init { .. } => false,
            };
            if allowed {
                Ok(())
            } else {
                Err(format!(
                    "{} 当前为 {}，不能提交 {}",
                    state.topic,
                    state.phase,
                    request.command()
                ))
            }
        }
    }
}

fn shell_tokens(command: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;
    let mut chars = command.chars().peekable();
    while let Some(character) = chars.next() {
        if escaped {
            current.push(character);
            escaped = false;
            continue;
        }
        if character == '\\' && quote != Some('\'') {
            escaped = true;
            continue;
        }
        if let Some(current_quote) = quote {
            if character == current_quote {
                quote = None;
            } else {
                current.push(character);
            }
            continue;
        }
        if matches!(character, '\'' | '"') {
            quote = Some(character);
            continue;
        }
        if character.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            continue;
        }
        if matches!(character, ';' | '|' | '&' | '>' | '<') {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            if matches!(character, '>' | '<' | '|' | '&') && chars.peek() == Some(&character) {
                chars.next();
                tokens.push(format!("{character}{character}"));
            } else {
                tokens.push(character.to_string());
            }
            continue;
        }
        current.push(character);
    }
    if quote.is_some() || escaped {
        return Err("Shell 命令包含未闭合引号或转义".to_owned());
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    Ok(tokens)
}

fn is_env_assignment(token: &str) -> bool {
    token.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name.chars().all(|character| {
                character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
            })
    })
}

fn is_shell_operator(token: &str) -> bool {
    matches!(
        token,
        ";" | "|" | "||" | "&" | "&&" | ">" | ">>" | "<" | "<<"
    )
}

fn command_contains_external(tokens: &[String]) -> bool {
    tokens.iter().any(|token| {
        token == "external" || token.starts_with("external/") || token.contains("/external/")
    })
}

fn bash_writes(command: &str, tokens: &[String]) -> bool {
    tokens.iter().any(|token| {
        matches!(
            token.as_str(),
            ">" | ">>"
                | "tee"
                | "cp"
                | "mv"
                | "rm"
                | "touch"
                | "truncate"
                | "install"
                | "rename"
                | "move"
                | "delete"
                | "create"
                | "append"
                | "prepend"
                | "property:set"
        )
    }) || command.contains("obsidian create")
        || command.contains("obsidian append")
        || command.contains("obsidian prepend")
        || command.contains("obsidian rename")
        || command.contains("obsidian move")
        || command.contains("obsidian delete")
        || bash_is_git_worktree_write(tokens)
}

fn bash_git_arguments(tokens: &[String]) -> Option<(&str, Vec<&str>)> {
    if tokens.iter().any(|token| is_shell_operator(token)) {
        return None;
    }
    let mut words = tokens.iter().skip_while(|token| is_env_assignment(token));
    if words.next().map(String::as_str) != Some("git") {
        return None;
    }
    let subcommand = words.next().map(String::as_str)?;
    Some((subcommand, words.map(String::as_str).collect()))
}

fn bash_is_git_worktree_write(tokens: &[String]) -> bool {
    let Some((subcommand, arguments)) = bash_git_arguments(tokens) else {
        return false;
    };
    match subcommand {
        "restore" => {
            !arguments
                .iter()
                .any(|argument| matches!(*argument, "--staged" | "-S"))
                || arguments
                    .iter()
                    .any(|argument| matches!(*argument, "--worktree" | "-W"))
        }
        "reset" => arguments
            .iter()
            .any(|argument| matches!(*argument, "--hard" | "--merge" | "--keep")),
        "rm" => !arguments.contains(&"--cached"),
        _ => false,
    }
}

fn bash_is_index_only(tokens: &[String]) -> bool {
    let Some((subcommand, arguments)) = bash_git_arguments(tokens) else {
        return false;
    };
    match subcommand {
        "add" => true,
        "restore" => {
            arguments
                .iter()
                .any(|argument| matches!(*argument, "--staged" | "-S"))
                && !arguments
                    .iter()
                    .any(|argument| matches!(*argument, "--worktree" | "-W"))
        }
        "reset" => !arguments
            .iter()
            .any(|argument| matches!(*argument, "--hard" | "--merge" | "--keep")),
        "rm" => arguments.contains(&"--cached"),
        _ => false,
    }
}

fn bash_is_readonly(tokens: &[String]) -> bool {
    if tokens.iter().any(|token| is_shell_operator(token)) {
        return false;
    }
    let mut words = tokens.iter().skip_while(|token| is_env_assignment(token));
    let Some(command) = words.next().map(String::as_str) else {
        return true;
    };
    let subcommand = words.next().map(String::as_str);
    match command {
        "cat" | "sed" | "grep" | "rg" | "ls" | "find" | "head" | "tail" | "wc" | "stat"
        | "realpath" | "pwd" => true,
        "git" => subcommand.is_some_and(|subcommand| {
            matches!(
                subcommand,
                "show" | "grep" | "log" | "diff" | "status" | "ls-files" | "rev-parse" | "cat-file"
            )
        }),
        "obsidian" => subcommand.is_some_and(|subcommand| {
            matches!(
                subcommand,
                "read" | "search" | "backlinks" | "tasks" | "tags" | "vault"
            )
        }),
        _ => false,
    }
}

fn bash_controlled_paths(root: &Path, tokens: &[String]) -> Result<Vec<String>, String> {
    let mut paths = BTreeSet::new();
    for token in tokens {
        let candidate = token
            .strip_prefix("path=")
            .or_else(|| token.strip_prefix("file="))
            .or_else(|| token.strip_prefix("to="))
            .unwrap_or(token);
        if !(candidate.contains("docs/topics/") || candidate.contains("docs/research/")) {
            continue;
        }
        if candidate.contains('*') || candidate.contains('$') || candidate.contains('`') {
            return Err("受控路径包含无法确定的动态展开".to_owned());
        }
        let normalized =
            normalize_path(root, Path::new(candidate)).map_err(|error| error.message)?;
        if normalized.starts_with(root) {
            paths.insert(normalized_relative(root, &normalized)?);
        }
    }
    Ok(paths.into_iter().collect())
}

fn post(root: &Path, input: &HookInput) -> Option<Value> {
    if input.tool_response.as_ref().is_some_and(|response| {
        response.get("success").and_then(Value::as_bool) == Some(false)
            || response.get("error").is_some_and(|error| !error.is_null())
    }) {
        return None;
    }
    let paths = match changed_paths(root, input) {
        Ok(paths) => paths,
        Err(error) => return Some(post_failure(error)),
    };
    if paths.is_empty() {
        return None;
    }
    let mut messages = Vec::new();
    for path in paths {
        if is_authority_path(&path) {
            messages.push(format!("POST_CHECK_FAILED：{path} 不应由宿主工具直接写入"));
            continue;
        }
        match post_check_path(root, &path) {
            Ok(mut message) => messages.append(&mut message),
            Err(error) => messages.push(format!("POST_CHECK_FAILED：{error}")),
        }
    }
    if messages.is_empty() {
        return None;
    }
    Some(context(truncate_context(messages.join("\n"))))
}

fn changed_paths(root: &Path, input: &HookInput) -> Result<Vec<String>, String> {
    match input.tool_name.as_str() {
        "Write" | "Edit" | "NotebookEdit" => {
            let path = required_path(input)?;
            let normalized = normalize_host_path(root, &path)?;
            if normalized.starts_with(root) {
                Ok(vec![normalized_relative(root, &normalized)?])
            } else {
                Ok(Vec::new())
            }
        }
        "Bash" => {
            let command = input
                .tool_input
                .get("command")
                .and_then(Value::as_str)
                .ok_or_else(|| "Bash 缺少 command".to_owned())?;
            let tokens = shell_tokens(command)?;
            if !bash_writes(command, &tokens) {
                return Ok(Vec::new());
            }
            bash_controlled_paths(root, &tokens)
        }
        _ => Ok(Vec::new()),
    }
}

fn post_check_path(root: &Path, path: &str) -> Result<Vec<String>, String> {
    if is_research_shared_document(path) {
        return Ok(Vec::new());
    }
    let topic = if let Some(topic) = topic_from_path(path) {
        topic
    } else if path.starts_with("docs/research/") {
        let topics = research_path_topics(root, path)?;
        let [topic] = topics.as_slice() else {
            return Ok(vec![format!(
                "局部检查未完成：{path} 无法唯一关联 Topic；请执行对应 Topic 的 check"
            )]);
        };
        topic.clone()
    } else {
        return Ok(Vec::new());
    };
    let state = match read_state(root, &topic) {
        Ok(state) => state,
        Err(_) if path == plan_path(&topic) => State {
            schema_version: SCHEMA_VERSION,
            workflow_version: read_spec(root).map_err(|error| error.message)?.version,
            topic: topic.clone(),
            phase: Phase::PendingConfirmation,
            revision: 0,
            resume_phase: None,
            records: Vec::new(),
        },
        Err(error) => return Err(error.message),
    };
    let snapshot = capture_for_topic(root, &topic).map_err(|error| error.message)?;
    let objects = snapshot.object_versions(&topic, state.phase != Phase::PendingConfirmation);
    let spec = read_spec(root).map_err(|error| error.message)?;
    let ids = post_rules(&state, path);
    let results = rules::run(
        &RuleContext {
            topic: &topic,
            state: &state,
            spec: &spec,
            snapshot: &snapshot,
            objects: &objects,
            event: None,
        },
        &ids,
    );
    let diagnostics = rules::diagnostics(&results)
        .into_iter()
        .filter(|diagnostic| {
            diagnostic.code != "DOC-001" || diagnostic.path.as_deref() == Some(path)
        })
        .collect::<Vec<_>>();
    let scope = ids
        .iter()
        .map(|id| id.as_str())
        .collect::<Vec<_>>()
        .join("、");
    if diagnostics.is_empty() {
        Ok(vec![format!(
            "局部即时检查通过：{path}；范围：{scope}。未写状态，后续迁移仍会重新完整检查。"
        )])
    } else {
        Ok(vec![format_diagnostics(&topic, &diagnostics)])
    }
}

fn post_rules(state: &State, path: &str) -> Vec<RuleId> {
    let phase = if state.phase == Phase::Paused {
        state.resume_phase.unwrap_or(Phase::PendingConfirmation)
    } else {
        state.phase
    };
    let mut ids = vec![RuleId::Doc];
    if phase == Phase::PendingConfirmation {
        if path.ends_with("sources.json") {
            ids.push(RuleId::SourceCoverage);
        }
        return ids;
    }
    if path.ends_with("00-research-plan.md") || path.ends_with("sources.json") {
        ids.extend([RuleId::SourceCoverage, RuleId::SourceLinks]);
    } else if path.ends_with("01-research.md") {
        ids.extend([RuleId::SourceLinks, RuleId::Evidence, RuleId::Requirements]);
    } else if path.starts_with("docs/research/") {
        ids.extend([RuleId::SourceLinks, RuleId::Evidence]);
    }
    ids
}

fn format_diagnostics(topic: &str, diagnostics: &[Diagnostic]) -> String {
    let mut text = format!(
        "局部即时检查发现 {} 项问题（Topic {topic}）；未写状态，后续迁移仍会重新完整检查：",
        diagnostics.len()
    );
    for diagnostic in diagnostics.iter().take(20) {
        text.push_str(&format!(
            "\n{} {}:{}：{}",
            diagnostic.code,
            diagnostic.path.as_deref().unwrap_or("<unknown>"),
            diagnostic.line.unwrap_or(0),
            diagnostic.message
        ));
    }
    if diagnostics.len() > 20 {
        text.push_str(&format!(
            "\n其余 {} 项请执行 check 查看。",
            diagnostics.len() - 20
        ));
    }
    text
}

fn truncate_context(text: String) -> String {
    const MAX_CHARS: usize = 9_000;
    if text.chars().count() <= MAX_CHARS {
        return text;
    }
    let prefix = text.chars().take(MAX_CHARS - 80).collect::<String>();
    format!("{prefix}\n反馈已截断；执行 research-workflow check 获取完整诊断。")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_parser_preserves_quoted_paths() {
        assert_eq!(
            shell_tokens("RESEARCH_TOPIC=TEST-001 sed -n '1,2p' 'external/a b/file.md'").unwrap(),
            [
                "RESEARCH_TOPIC=TEST-001",
                "sed",
                "-n",
                "1,2p",
                "external/a b/file.md"
            ]
        );
        assert!(shell_tokens("cat 'unclosed").is_err());
    }

    #[test]
    fn context_is_bounded_and_keeps_failure_status() {
        let text = truncate_context("错误".repeat(10_000));
        assert!(text.chars().count() < 10_000);
        assert!(text.contains("反馈已截断"));
    }

    #[test]
    fn post_output_never_contains_permission_decision() {
        let output = post_failure("failed".to_owned());
        assert!(output.to_string().contains("POST_CHECK_FAILED"));
        assert!(!output.to_string().contains("permissionDecision"));
    }
}
