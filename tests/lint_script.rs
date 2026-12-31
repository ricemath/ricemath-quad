#![cfg(unix)]

//! `tools/lint.sh` picks the languages of a change, fails on a finding and on a missing tool.
//!
//! The test builds a temporary git repository with a copy of the script and two language folders
//! (`capi` and `matlab`), and gives the script a small PATH of its own with a false linter. Without
//! `tools/lint.sh` or `git` the test passes with a message, because the crate package has no
//! `tools/` folder.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

struct Fixture {
    repo: PathBuf,
    bin: PathBuf,
}

fn git(repo: &Path, args: &[&str]) {
    let st = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(repo)
        .status()
        .expect("git runs");
    assert!(st.success(), "git {args:?} failed");
}

fn fixture(script: &Path, tag: &str) -> Option<Fixture> {
    let base = std::env::temp_dir().join(format!("lint_script_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let bin = base.join("bin");
    fs::create_dir_all(repo.join("tools")).ok()?;
    fs::create_dir_all(repo.join("capi/include")).ok()?;
    fs::create_dir_all(repo.join("matlab")).ok()?;
    fs::create_dir_all(&bin).ok()?;
    for tool in [
        "git", "mktemp", "sort", "cut", "grep", "dirname", "rm", "touch", "cat", "sed", "tee",
    ] {
        symlink(find_tool(tool)?, bin.join(tool)).ok()?;
    }
    fs::copy(script, repo.join("tools/lint.sh")).ok()?;
    fs::write(repo.join("capi/include/a.h"), "int a(void);\n").ok()?;
    fs::write(repo.join("matlab/a.m"), "x = 1;\n").ok()?;
    // The linters of the two languages: `cc` and `c++` find something, `mh_lint` finds nothing.
    for (name, code) in [("cc", 1), ("c++", 1), ("mh_lint", 0)] {
        let f = bin.join(name);
        fs::write(
            &f,
            format!("#!/bin/sh\necho 'finding of {name}' >&2\nexit {code}\n"),
        )
        .ok()?;
        Command::new(find_tool("chmod")?)
            .arg("+x")
            .arg(&f)
            .status()
            .ok()?;
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "start"]);
    // A shared branch that holds the start commit.
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(Fixture { repo, bin })
}

fn run(f: &Fixture, args: &[&str]) -> Output {
    Command::new(find_tool("sh").expect("sh"))
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&f.repo)
        .env_clear()
        .env("PATH", &f.bin)
        .env("HOME", &f.repo)
        .output()
        .expect("script runs")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn setup(tag: &str) -> Option<Fixture> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !script.is_file() {
        eprintln!("skipped: tools/lint.sh is not in this package");
        return None;
    }
    let f = fixture(&script, tag);
    if f.is_none() {
        eprintln!("skipped: git or a basic tool is not installed");
    }
    f
}

#[test]
fn clean_branch_names_no_language() {
    let Some(f) = setup("clean") else { return };
    let o = run(&f, &[]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!text(&o).contains("lint:"), "{}", text(&o));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(f) = setup("new") else { return };
    fs::write(f.repo.join("matlab/b.m"), "y = 2;\n").unwrap();
    let o = run(&f, &[]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    assert!(t.contains("lint: matlab is done"), "{t}");
    assert!(!t.contains("capi"), "{t}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(f) = setup("finding") else { return };
    fs::write(f.repo.join("capi/include/b.h"), "int b(void);\n").unwrap();
    git(&f.repo, &["add", "-A"]);
    let o = run(&f, &[]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("lint: capi has findings"), "{t}");
    assert!(!t.contains("matlab"), "{t}");
}

#[test]
fn missing_tool_fails() {
    let Some(f) = setup("missing") else { return };
    fs::remove_file(f.bin.join("mh_lint")).unwrap();
    let o = run(&f, &["matlab"]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("lint: matlab has findings"), "{t}");
}
