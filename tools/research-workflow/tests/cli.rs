use std::ffi::OsString;

use research_workflow::cli::{Invocation, parse_from};
use research_workflow::model::Decision;
use research_workflow::workflow::Request;

fn parse(arguments: &[&str]) -> Result<Invocation, Box<research_workflow::CliOutput>> {
    parse_from(arguments.iter().map(OsString::from))
}

#[test]
fn parses_confirm_decision_and_summary() {
    let invocation = parse(&[
        "research-workflow",
        "confirm",
        "--topic",
        "TEST-001",
        "--event-id",
        "e1",
        "--expected-revision",
        "2",
        "--decision",
        "design",
        "--summary",
        "接受设计与风险",
    ])
    .unwrap();
    let Invocation::Request(Request::Confirm {
        decision, summary, ..
    }) = invocation
    else {
        panic!("wrong command");
    };
    assert_eq!(decision, Decision::Design);
    assert_eq!(summary, "接受设计与风险");
}

#[test]
fn parses_return_with_multiple_impacts() {
    let invocation = parse(&[
        "research-workflow",
        "return",
        "--topic",
        "TEST-001",
        "--event-id",
        "e1",
        "--expected-revision",
        "3",
        "--to",
        "取证中",
        "--reason",
        "缺少证据",
        "--impact",
        "P01",
        "--impact",
        "F01",
    ])
    .unwrap();
    let Invocation::Request(Request::Return { impact, reason, .. }) = invocation else {
        panic!("wrong command");
    };
    assert_eq!(impact, ["P01", "F01"]);
    assert_eq!(reason, "缺少证据");
}

#[test]
fn invalid_arguments_return_json_without_a_guessed_topic() {
    let output = parse(&["research-workflow", "confirm", "--topic", "TEST-001"]).unwrap_err();
    assert_eq!(output.result, "check_failed");
    assert!(output.topic.is_none());
    assert_eq!(output.diagnostics[0].code, "CLI_ARGUMENTS_INVALID");
    assert!(serde_json::to_value(&*output).is_ok());
}

#[test]
fn unknown_phase_is_rejected() {
    let output = parse(&[
        "research-workflow",
        "advance",
        "--topic",
        "TEST-001",
        "--event-id",
        "e1",
        "--expected-revision",
        "1",
        "--to",
        "不存在的阶段",
    ])
    .unwrap_err();
    assert_eq!(output.diagnostics[0].code, "CLI_ARGUMENTS_INVALID");
}
