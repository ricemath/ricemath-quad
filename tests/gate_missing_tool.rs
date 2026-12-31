//! `gate_check_tools` of `tools/gate_prereq.sh` fails and names each tool that PATH lacks.
#![cfg(unix)]
use std::process::Command;

fn run(path: &str, tools: &str) -> (Option<i32>, String) {
    let script = format!(". tools/gate_prereq.sh\ngate_check_tools {tools}\n");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .output()
        .expect("bash runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_missing_tool_fails_and_is_named() {
    if !std::path::Path::new("/bin/bash").exists() {
        return;
    }
    let (code, text) = run("/nonexistent", "tool-one tool-two");
    assert_eq!(code, Some(1));
    assert!(text.contains("MISSING TOOL: tool-one"), "{text}");
    assert!(text.contains("MISSING TOOL: tool-two"), "{text}");
}

#[test]
fn present_tools_pass() {
    if !std::path::Path::new("/bin/bash").exists() {
        return;
    }
    let (code, text) = run("/nonexistent", "echo");
    assert_eq!(code, Some(0), "{text}");
}
