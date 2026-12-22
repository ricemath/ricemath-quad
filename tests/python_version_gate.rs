//! The gate fails when the Python package version differs from the crate version.
#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const STEP: &str = "step \"pyrmathquad version equals the crate version\"";

/// Runs the version step of `tools/gate.sh` on two manifests with the given versions.
/// Returns `None` in the published package, which has no `tools/` folder.
fn run_step(name: &str, crate_version: &str, python_version: &str) -> Option<Output> {
    if let Err(error) = Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 could not start: {error}");
        return None;
    }
    let gate = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    let gate = fs::read_to_string(gate).ok()?;
    let start = gate.find(STEP).expect("gate has the version step");
    let length = gate[start + 1..].find("\nstep ").expect("a later step") + 1;
    let step = &gate[start..start + length];

    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(root.join("python")).expect("temporary folder");
    fs::write(
        root.join("Cargo.toml"),
        format!("[package]\nversion = \"{crate_version}\"\n"),
    )
    .expect("write Cargo.toml");
    fs::write(
        root.join("python/pyproject.toml"),
        format!("[project]\nversion = \"{python_version}\"\n"),
    )
    .expect("write pyproject.toml");
    let output = Command::new("bash")
        .arg("-c")
        .arg(format!("set -euo pipefail; step() {{ :; }};\n{step}"))
        .current_dir(root)
        .output()
        .expect("run bash");
    Some(output)
}

#[test]
fn different_python_version_fails() {
    // Given a pyproject version that differs from Cargo.toml, when the check runs, then it fails.
    let Some(output) = run_step("version-differs", "9.9.9", "9.9.8") else {
        return;
    };
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("python/pyproject.toml has 9.9.8, Cargo.toml has 9.9.9"),
        "{error}"
    );
}

#[test]
fn equal_python_version_passes() {
    // Given equal versions, when the check runs, then it passes.
    let Some(output) = run_step("version-equal", "9.9.9", "9.9.9") else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
