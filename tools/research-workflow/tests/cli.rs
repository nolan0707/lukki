mod common;

use std::io::Write;
use std::process::{Command, Stdio};

use common::{Fixture, TOPIC};
use serde_json::Value;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_research-workflow")
}

fn run(fixture: &Fixture, args: &[&str]) -> (i32, Value) {
    let output = Command::new(binary())
        .args(args)
        .current_dir(fixture.root())
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json = serde_json::from_str(&stdout).unwrap_or_else(|error| {
        panic!(
            "stdout is not one JSON object: {error}; {stdout}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output.status.code().unwrap(), json)
}

#[test]
fn real_cli_emits_json_and_matching_exit_codes() {
    let fixture = Fixture::new();
    let (code, initialized) = run(&fixture, &["init", "--topic", TOPIC]);
    assert_eq!(code, 0);
    assert_eq!(initialized["result"], "accepted");
    assert_eq!(initialized["phase"], "待确认");

    let (code, status) = run(&fixture, &["status", "--topic", TOPIC]);
    assert_eq!(code, 0);
    assert_eq!(status["result"], "passed");
    assert_eq!(status["revision"], 1);
    assert!(status["object_versions"]["plan_sha256"].is_string());

    let (code, rejected) = run(
        &fixture,
        &[
            "confirm-plan",
            "--topic",
            TOPIC,
            "--event-id",
            "wrong-hash",
            "--expected-revision",
            "1",
            "--expected-plan-sha256",
            "0000000000000000000000000000000000000000000000000000000000000000",
        ],
    );
    assert_eq!(code, 1);
    assert_eq!(rejected["result"], "rejected");
    assert!(
        rejected["diagnostics"]
            .to_string()
            .contains("OBJECT_HASH_MISMATCH")
    );

    let (code, invalid) = run(&fixture, &["confirm-plan", "--topic", TOPIC]);
    assert_eq!(code, 2);
    assert_eq!(invalid["result"], "check_failed");
    assert!(invalid["topic"].is_null());
    assert_eq!(invalid["diagnostics"][0]["code"], "CLI_ARGUMENTS_INVALID");

    let (code, closed) = run(
        &fixture,
        &["confirm-design", "--topic", TOPIC, "--event-id", "later"],
    );
    assert_eq!(code, 2);
    assert_eq!(closed["diagnostics"][0]["code"], "COMMAND_NOT_ENABLED");
}

#[test]
fn real_host_hook_reads_stdin_and_writes_only_hook_json() {
    let fixture = Fixture::new();
    let mut child = Command::new(binary())
        .arg("host-hook")
        .current_dir(fixture.root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"not json").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["hookSpecificOutput"]["permissionDecision"], "deny");
}
