use std::ffi::OsString;
use std::path::Path;

use clap::{Args, Parser, Subcommand};
use serde_json::Value;

use crate::host;
use crate::model::{CliOutput, Decision, Diagnostic, Phase};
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
    Verify(TopicOnly),
    Project(TopicOnly),
    Freeze(Freeze),
    Advance(Advance),
    Return(Return),
    Confirm(Confirm),
    RecordReview(RecordReview),
    Checkpoint(Checkpoint),
    Pause(Pause),
    Resume(Resume),
    Abandon(Abandon),
    Migrate(Migrate),
    HostHook,
}

#[derive(Debug, Args)]
struct TopicOnly {
    #[arg(long)]
    topic: String,
}

#[derive(Debug, Args)]
struct EventArgs {
    #[arg(long)]
    topic: String,
    #[arg(long)]
    event_id: String,
    #[arg(long)]
    expected_revision: u64,
}

#[derive(Debug, Args)]
struct Freeze {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    path: String,
}

#[derive(Debug, Args)]
struct Advance {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    to: String,
}

#[derive(Debug, Args)]
struct Return {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    to: String,
    #[arg(long)]
    reason: String,
    #[arg(long = "impact")]
    impact: Vec<String>,
}

#[derive(Debug, Args)]
struct Confirm {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    decision: String,
    #[arg(long)]
    summary: String,
}

#[derive(Debug, Args)]
struct RecordReview {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    blocking: u32,
    #[arg(long)]
    resolved: u32,
}

#[derive(Debug, Args)]
struct Checkpoint {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    summary: String,
    #[arg(long)]
    next_step: String,
    #[arg(long = "pending")]
    pending: Vec<String>,
}

#[derive(Debug, Args)]
struct Pause {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    reason: String,
}

#[derive(Debug, Args)]
struct Resume {
    #[command(flatten)]
    event: EventArgs,
}

#[derive(Debug, Args)]
struct Abandon {
    #[command(flatten)]
    event: EventArgs,
    #[arg(long)]
    reason: String,
}

#[derive(Debug, Args)]
struct Migrate {
    #[command(flatten)]
    event: EventArgs,
}

#[derive(Debug)]
pub enum Invocation {
    Request(Request),
    Status(String),
    Check(String),
    Verify(String),
    Project(String),
    HostHook,
}

impl Invocation {
    pub fn command(&self) -> &str {
        match self {
            Self::Request(request) => request.command(),
            Self::Status(_) => "status",
            Self::Check(_) => "check",
            Self::Verify(_) => "verify",
            Self::Project(_) => "project",
            Self::HostHook => "host-hook",
        }
    }

    pub fn topic(&self) -> Option<&str> {
        match self {
            Self::Request(request) => Some(request.topic()),
            Self::Status(topic)
            | Self::Check(topic)
            | Self::Verify(topic)
            | Self::Project(topic) => Some(topic),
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
            Err(error) => serde_json::to_value(CliOutput::check_failed(
                "serialization",
                None,
                vec![Diagnostic::blocking(
                    "OUTPUT_SERIALIZATION_FAILED",
                    None,
                    None,
                    None,
                    error.to_string(),
                    "修复结果序列化后重试",
                )],
            ))
            .ok(),
        };
        Self { json, exit_code }
    }
}

fn parse_phase(command: &str, value: &str) -> Result<Phase, Box<CliOutput>> {
    match value {
        "方向中" => Ok(Phase::Direction),
        "取证中" => Ok(Phase::Evidence),
        "问题校准" => Ok(Phase::Questions),
        "综合中" => Ok(Phase::Synthesis),
        "证伪审查" => Ok(Phase::Review),
        "需求基线" => Ok(Phase::Requirements),
        "方案设计中" => Ok(Phase::Designing),
        "验证中" => Ok(Phase::Validating),
        "实现中" => Ok(Phase::Implementing),
        "交付验收" => Ok(Phase::Acceptance),
        other => Err(Box::new(CliOutput::rejected(
            command,
            None,
            vec![Diagnostic::blocking(
                "CLI_ARGUMENTS_INVALID",
                None,
                None,
                None,
                format!("未知阶段 {other}"),
                "使用 WORKFLOW.md 中定义的阶段名称",
            )],
        ))),
    }
}

fn parse_decision(value: &str) -> Result<Decision, Box<CliOutput>> {
    match value {
        "direction" | "方向" => Ok(Decision::Direction),
        "requirements" | "需求基线" => Ok(Decision::Requirements),
        "design" | "设计" => Ok(Decision::Design),
        "delivery" | "交付" => Ok(Decision::Delivery),
        other => Err(Box::new(CliOutput::rejected(
            "confirm",
            None,
            vec![Diagnostic::blocking(
                "CLI_ARGUMENTS_INVALID",
                None,
                None,
                None,
                format!("未知确认对象 {other}"),
                "使用 direction、requirements、design 或 delivery",
            )],
        ))),
    }
}

pub fn parse_from(args: impl IntoIterator<Item = OsString>) -> Result<Invocation, Box<CliOutput>> {
    let args = args.into_iter().collect::<Vec<_>>();
    let cli = Cli::try_parse_from(args).map_err(|error| {
        Box::new(CliOutput::check_failed(
            "parse",
            None,
            vec![Diagnostic::blocking(
                "CLI_ARGUMENTS_INVALID",
                None,
                None,
                None,
                error.to_string(),
                "按命令接口补齐参数",
            )],
        ))
    })?;
    Ok(match cli.command {
        Command::Init(args) => Invocation::Request(Request::Init { topic: args.topic }),
        Command::Status(args) => Invocation::Status(args.topic),
        Command::Check(args) => Invocation::Check(args.topic),
        Command::Verify(args) => Invocation::Verify(args.topic),
        Command::Project(args) => Invocation::Project(args.topic),
        Command::Freeze(args) => Invocation::Request(Request::Freeze {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            path: args.path,
        }),
        Command::Advance(args) => Invocation::Request(Request::Advance {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            to: parse_phase("advance", &args.to)?,
        }),
        Command::Return(args) => Invocation::Request(Request::Return {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            to: parse_phase("return", &args.to)?,
            reason: args.reason,
            impact: args.impact,
        }),
        Command::Confirm(args) => Invocation::Request(Request::Confirm {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            decision: parse_decision(&args.decision)?,
            summary: args.summary,
        }),
        Command::RecordReview(args) => Invocation::Request(Request::RecordReview {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            blocking: args.blocking,
            resolved: args.resolved,
        }),
        Command::Checkpoint(args) => Invocation::Request(Request::Checkpoint {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            summary: args.summary,
            next_step: args.next_step,
            pending: args.pending,
        }),
        Command::Pause(args) => Invocation::Request(Request::Pause {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            reason: args.reason,
        }),
        Command::Resume(args) => Invocation::Request(Request::Resume {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
        }),
        Command::Abandon(args) => Invocation::Request(Request::Abandon {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
            reason: args.reason,
        }),
        Command::Migrate(args) => Invocation::Request(Request::Migrate {
            topic: args.event.topic,
            event_id: args.event.event_id,
            expected_revision: args.event.expected_revision,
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
    ApplicationOutput::cli(CliOutput::check_failed(
        invocation.command(),
        invocation.topic(),
        vec![Diagnostic::blocking(
            "REPOSITORY_ROOT_INVALID",
            invocation.topic(),
            None,
            None,
            message,
            "在包含 Cargo.toml 和 docs/WORKFLOW.md 的项目内运行",
        )],
    ))
}
