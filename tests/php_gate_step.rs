//! The PHP step of `tools/gate.sh` stops with an error that names the tool when `php` is missing.
//!
//! Given a PATH without `php`, when the PHP gate step runs, then it stops with an error that names
//! the tool.

#[path = "tool_present/mod.rs"]
mod tool_present;

use std::process::Command;

#[cfg(unix)]
/// The lines of the PHP step: from its `step` line to the line before the next `step` line.
#[cfg(unix)]
fn php_step() -> String {
    let gate = include_str!("../tools/gate.sh");
    let mut lines = gate.lines().skip_while(|l| !l.starts_with("step \"PHP:"));
    let first = lines.next().expect("the gate has a PHP step");
    let mut body = vec![first];
    body.extend(lines.take_while(|l| !l.starts_with("step \"")));
    body.join("\n")
}

#[cfg(unix)]
#[test]
fn php_step_names_the_missing_tool() {
    if !tool_present::tool_present("/bin/bash", "--version") {
        return;
    }
    let step = php_step();
    assert!(
        step.contains("command -v php"),
        "the PHP step checks the tool php"
    );
    let script = format!(
        "set -euo pipefail\nstep() {{ :; }}\nfail() {{ echo \"gate: ERROR: $*\" >&2; exit 1; }}\n{step}\n"
    );
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", "/nonexistent")
        .output()
        .expect("bash runs");
    assert_eq!(
        out.status.code(),
        Some(1),
        "the step must stop with exit code 1"
    );
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("ERROR: required tool php is not installed"),
        "message: {text}"
    );
    assert!(!text.contains("SKIPPED"), "no SKIPPED line: {text}");
}

#[test]
fn gate_step_checks_version_ffi_declarations_and_each_test() {
    let step = php_step();
    for needle in [
        "80200",
        "extension_loaded(\"ffi\")",
        "gen_php.py --check",
        "php -l",
        "ffi.enable=1",
    ] {
        assert!(step.contains(needle), "the PHP step lacks {needle}");
    }
    for test in ["coverage", "replay", "errors", "loader", "page"] {
        assert!(step.contains(test), "the PHP step does not run {test}");
    }
}
