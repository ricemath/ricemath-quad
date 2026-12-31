//! `gate_check_tools` of `tools/gate_prereq.sh` fails and names each tool that PATH lacks.
#![cfg(unix)]
use std::process::Command;

fn prerequisites_available() -> bool {
    // The published crate omits tools/, but the repository gate must run these checks.
    let available = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/gate_prereq.sh")
        .is_file()
        && std::path::Path::new("/bin/bash").is_file();
    assert!(
        available || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs tools/gate_prereq.sh and /bin/bash"
    );
    available
}

fn run(path: &str, tools: &str) -> (Option<i32>, String) {
    let script = format!(". tools/gate_prereq.sh\ngate_check_tools {tools}\n");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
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
    if !prerequisites_available() {
        return;
    }
    let (code, text) = run("/nonexistent", "tool-one tool-two");
    assert_eq!(code, Some(1));
    assert!(text.contains("MISSING TOOL: tool-one"), "{text}");
    assert!(text.contains("MISSING TOOL: tool-two"), "{text}");
}

#[test]
fn present_tools_pass() {
    if !prerequisites_available() {
        return;
    }
    let (code, text) = run("/nonexistent", "echo");
    assert_eq!(code, Some(0), "{text}");
}
