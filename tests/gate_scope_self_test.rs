//! The review gate scope program passes its own self-test.
//!
//! Given `tools/gate_scope.py` in the repository and `python3` on the PATH, when the program runs
//! with `--self-test`, then it exits with 0. Without either one the test passes with a message,
//! because the crate package has no `tools/` folder.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.map_or(true, |o| !o.status.success()) {
        eprintln!("skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .args(["-I"])
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
