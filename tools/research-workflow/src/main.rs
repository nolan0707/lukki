use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use research_workflow::cli::{self, ApplicationOutput, Invocation};
use research_workflow::snapshot::discover_root;

fn main() -> ExitCode {
    let args = std::env::args_os().collect::<Vec<OsString>>();
    let invocation = match cli::parse_from(args) {
        Ok(invocation) => invocation,
        Err(output) => return emit(ApplicationOutput::cli(*output)),
    };
    let hook_input = if matches!(invocation, Invocation::HostHook) {
        let mut input = String::new();
        if let Err(error) = io::stdin().read_to_string(&mut input) {
            return emit(cli::root_failure(
                &invocation,
                format!("无法读取 Hook stdin：{error}"),
            ));
        }
        Some(input)
    } else {
        None
    };
    let output = match std::env::current_dir()
        .map_err(|error| error.to_string())
        .and_then(|directory| discover_root(&directory).map_err(|error| error.message))
    {
        Ok(root) => cli::invoke(&root, invocation, hook_input.as_deref()),
        Err(message) => cli::root_failure(&invocation, message),
    };
    emit(output)
}

fn emit(output: ApplicationOutput) -> ExitCode {
    if let Some(json) = output.json {
        let rendered = json.to_string();
        if writeln!(io::stdout().lock(), "{rendered}").is_err() {
            return ExitCode::from(2);
        }
    }
    ExitCode::from(output.exit_code)
}
