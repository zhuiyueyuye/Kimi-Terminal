// 本项目由 fileterm 二开而来
//! The intranet edition must reject external automation without opening a GUI.
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn invoke(arguments: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fileterm"))
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start FileTerm argument validation");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("external automation must exit without opening the desktop");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn intranet_rejects_mcp_and_agent_cli_without_starting_the_desktop() {
    for arguments in [
        vec!["mcp"],
        vec!["mcp", "--help"],
        vec!["agent"],
        vec!["agent-contract"],
        vec!["jsonl"],
        vec!["--help"],
    ] {
        let output = invoke(&arguments);
        assert_eq!(output.status.code(), Some(2));
        assert!(
            output.stdout.is_empty(),
            "no protocol or model response may be emitted"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("External automation is unavailable")
        );
    }
}

#[test]
fn rejected_legacy_password_arguments_are_never_echoed() {
    let secret = "fixture-secret-do-not-log";
    let output = invoke(&[
        "exec",
        "--sudo-password",
        secret,
        "--command",
        "echo private-command",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!error.contains(secret));
    assert!(!error.contains("private-command"));
}
