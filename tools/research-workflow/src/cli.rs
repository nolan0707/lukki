use std::ffi::OsString;
use std::path::Path;

use clap::{Args, Parser, Subcommand};
use serde_json::Value;

use crate::host;
use crate::model::{CliOutput, Diagnostic};
use crate::workflow::{self, Request};

#[derive(Debug, Parser)]
#[command(name = "research-workflow", disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init(TopicOnly),
    Status(TopicOnly),
    Check(TopicOnly),
    Project(TopicOnly),
    Verify(TopicOnly),
    ConfirmPlan(ConfirmPlan),
    ConfirmResearch(ConfirmResearch),
    SubmitReview(RevisionEvent),
    ReturnForEvidence(ReturnForEvidence),
    Pause(Pause),
    Resume(RevisionEvent),
    HostHook,
}

#[derive(Debug, Args)]
struct TopicOnly {
    #[arg(long)]
    topic: String,
}

#[derive(Debug, Args)]
struct ConfirmPlan {
    #[arg(long)]
    topic: String,
    #[arg(long)]
    event_id: String,
    #[arg(long)]
    expected_revision: u64,
    #[arg(long)]
    expected_plan_sha256: String,
}

#[derive(Debug, Args)]
struct ConfirmResearch {
    #[arg(long)]
    topic: String,
    #[arg(long)]
    event_id: String,
    #[arg(long)]
    expected_revision: u64,
    #[arg(long)]
    expected_research_sha256: String,
}

#[derive(Debug, Args)]
struct RevisionEvent {
    #[arg(long)]
    topic: String,
    #[arg(long)]
    event_id: String,
    #[arg(long)]
    expected_revision: u64,
}

#[derive(Debug, Args)]
struct ReturnForEvidence {
    #[arg(long)]
    topic: String,
    #[arg(long)]
    event_id: String,
    #[arg(long)]
    expected_revision: u64,
    #[arg(long)]
    reason: String,
    #[arg(long = "source", required = true)]
    source: Vec<String>,
    #[arg(long)]
    scope_impact: String,
}

#[derive(Debug, Args)]
struct Pause {
    #[arg(long)]
    topic: String,
    #[arg(long)]
    event_id: String,
    #[arg(long)]
    expected_revision: u64,
    #[arg(long)]
    reason: String,
}

#[derive(Debug)]
pub enum Invocation {
    Request(Request),
    Status(String),
    Check(String),
    Project(String),
    Verify(String),
    HostHook,
}

impl Invocation {
    pub fn command(&self) -> &str {
        match self {
            Self::Request(request) => request.command(),
            Self::Status(_) => "status",
            Self::Check(_) => "check",
            Self::Project(_) => "project",
            Self::Verify(_) => "verify",
            Self::HostHook => "host-hook",
        }
    }

    pub fn topic(&self) -> Option<&str> {
        match self {
            Self::Request(request) => Some(request.topic()),
            Self::Status(topic)
            | Self::Check(topic)
            | Self::Project(topic)
            | Self::Verify(topic) => Some(topic),
            Self::HostHook => None,
        }
    }
}

#[derive(Debug)]
pub struct ApplicationOutput {
    pub json: Option<Value>,
    pub exit_code: u8,
}

impl ApplicationOutput {
    pub fn cli(output: CliOutput) -> Self {
        let exit_code = output.exit_code();
        let json = match serde_json::to_value(output) {
            Ok(json) => Some(json),
            Err(error) => serde_json::to_value(CliOutput::failure(
                "serialization",
                Diagnostic::new(
                    "OUTPUT_SERIALIZATION_FAILED",
                    None,
                    None,
                    None,
                    error.to_string(),
                    "修复结果序列化后重试",
                ),
            ))
            .ok(),
        };
        Self { json, exit_code }
    }
}

pub fn parse_from(args: impl IntoIterator<Item = OsString>) -> Result<Invocation, Box<CliOutput>> {
    let args = args.into_iter().collect::<Vec<_>>();
    if let Some(command) = args.get(1).and_then(|value| value.to_str())
        && FUTURE_COMMANDS.contains(&command)
    {
        return Err(Box::new(CliOutput::failure(
            command,
            Diagnostic::new(
                "COMMAND_NOT_ENABLED",
                None,
                None,
                None,
                format!("命令 {command} 尚未开放"),
                "等待对应阶段完成设计、实现和验证",
            ),
        )));
    }
    let cli = Cli::try_parse_from(args).map_err(|error| {
        Box::new(CliOutput::failure(
            "parse",
            Diagnostic::new(
                "CLI_ARGUMENTS_INVALID",
                None,
                None,
                None,
                error.to_string(),
                "按命令接口补齐参数；不要使用尚未开放的命令",
            ),
        ))
    })?;
    Ok(match cli.command {
        Command::Init(args) => Invocation::Request(Request::Init { topic: args.topic }),
        Command::Status(args) => Invocation::Status(args.topic),
        Command::Check(args) => Invocation::Check(args.topic),
        Command::Project(args) => Invocation::Project(args.topic),
        Command::Verify(args) => Invocation::Verify(args.topic),
        Command::ConfirmPlan(args) => Invocation::Request(Request::ConfirmPlan {
            topic: args.topic,
            event_id: args.event_id,
            expected_revision: args.expected_revision,
            expected_plan_sha256: args.expected_plan_sha256,
        }),
        Command::ConfirmResearch(args) => Invocation::Request(Request::ConfirmResearch {
            topic: args.topic,
            event_id: args.event_id,
            expected_revision: args.expected_revision,
            expected_research_sha256: args.expected_research_sha256,
        }),
        Command::SubmitReview(args) => Invocation::Request(Request::SubmitReview {
            topic: args.topic,
            event_id: args.event_id,
            expected_revision: args.expected_revision,
        }),
        Command::ReturnForEvidence(args) => Invocation::Request(Request::ReturnForEvidence {
            topic: args.topic,
            event_id: args.event_id,
            expected_revision: args.expected_revision,
            reason: args.reason,
            source: args.source,
            scope_impact: args.scope_impact,
        }),
        Command::Pause(args) => Invocation::Request(Request::Pause {
            topic: args.topic,
            event_id: args.event_id,
            expected_revision: args.expected_revision,
            reason: args.reason,
        }),
        Command::Resume(args) => Invocation::Request(Request::Resume {
            topic: args.topic,
            event_id: args.event_id,
            expected_revision: args.expected_revision,
        }),
        Command::HostHook => Invocation::HostHook,
    })
}

pub fn invoke(root: &Path, invocation: Invocation, hook_input: Option<&str>) -> ApplicationOutput {
    match invocation {
        Invocation::Request(request) => ApplicationOutput::cli(workflow::execute(root, &request)),
        Invocation::Status(topic) => ApplicationOutput::cli(workflow::status(root, &topic)),
        Invocation::Check(topic) => ApplicationOutput::cli(workflow::check(root, &topic)),
        Invocation::Project(topic) => ApplicationOutput::cli(workflow::project(root, &topic)),
        Invocation::Verify(topic) => ApplicationOutput::cli(workflow::verify(root, &topic)),
        Invocation::HostHook => {
            let input = hook_input.unwrap_or_default();
            let output = host::handle(root, input);
            ApplicationOutput {
                json: output,
                exit_code: 0,
            }
        }
    }
}

pub fn root_failure(invocation: &Invocation, message: String) -> ApplicationOutput {
    if matches!(invocation, Invocation::HostHook) {
        return ApplicationOutput {
            json: Some(host::failure("PreToolUse", message)),
            exit_code: 0,
        };
    }
    ApplicationOutput::cli(CliOutput::failure(
        invocation.command(),
        Diagnostic::new(
            "REPOSITORY_ROOT_INVALID",
            invocation.topic(),
            None,
            None,
            message,
            "在包含 Cargo.toml 和 docs/WORKFLOW.md 的项目内运行",
        ),
    ))
}

const FUTURE_COMMANDS: [&str; 8] = [
    "confirm-design",
    "start-validation",
    "return-to-design",
    "start-implementation",
    "return-to-validation",
    "accept-delivery",
    "abandon",
    "migrate-workflow",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Invocation, Box<CliOutput>> {
        parse_from(arguments.iter().map(OsString::from))
    }

    #[test]
    fn parses_multiple_sources_and_quoted_text() {
        let invocation = parse(&[
            "research-workflow",
            "return-for-evidence",
            "--topic",
            "TEST-001",
            "--event-id",
            "event 1",
            "--expected-revision",
            "3",
            "--reason",
            "缺少 错误处理 证据",
            "--source",
            "one",
            "--source",
            "two",
            "--scope-impact",
            "不扩大范围",
        ])
        .unwrap();
        let Invocation::Request(Request::ReturnForEvidence { source, reason, .. }) = invocation
        else {
            panic!("wrong command");
        };
        assert_eq!(source, ["one", "two"]);
        assert_eq!(reason, "缺少 错误处理 证据");
    }

    #[test]
    fn invalid_arguments_return_json_without_a_guessed_topic() {
        let output =
            parse(&["research-workflow", "confirm-plan", "--topic", "TEST-001"]).unwrap_err();
        assert_eq!(output.result, "check_failed");
        assert!(output.topic.is_none());
        assert_eq!(output.diagnostics[0].code, "CLI_ARGUMENTS_INVALID");
        assert!(serde_json::to_value(output).is_ok());
    }

    #[test]
    fn later_commands_stay_closed() {
        for command in FUTURE_COMMANDS {
            let output = parse(&["research-workflow", command, "--topic", "TEST-001"]).unwrap_err();
            assert_eq!(output.diagnostics[0].code, "COMMAND_NOT_ENABLED");
        }
    }
}
