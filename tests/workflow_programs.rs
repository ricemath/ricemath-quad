//! The release workflows run to their end: each `$LIB_` name is defined, each job that calls
//! `cpanm`, `pytest`, `javac`, `java` or `mvn` installs it first. The crate file has no
//! `.github/`, so a missing folder prints a message and passes.

use std::collections::BTreeSet;
use std::path::Path;

/// Split a workflow into (job name, text) pairs by the two-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn uses_word(text: &str, word: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start();
        !t.starts_with('#')
            && t.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == ':'))
                .any(|w| w == word)
    })
}

/// Names that begin with `LIB_` and are used but not defined as a key.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used = BTreeSet::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i..i + 4] == ['L', 'I', 'B', '_']
            && (i == 0 || !(bytes[i - 1].is_alphanumeric() || bytes[i - 1] == '_'))
        {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            let name: String = bytes[i..j].iter().collect();
            if name.len() > 4 {
                used.insert(name);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    used.into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect()
}

/// Problems of one workflow text, each as a line of words.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for n in undefined_lib_names(text) {
        bad.push(format!("{file}: {n} is used and not defined"));
    }
    for (job, body) in jobs(text) {
        let pos = |pred: &dyn Fn(&str) -> bool| body.lines().position(pred);
        let step_pos = |needle: &str| pos(&|l: &str| l.contains(needle));
        let call = |w: &str| {
            body.lines()
                .position(|l| uses_word(l, w) && !l.contains("name:") && !l.contains("pip install"))
        };
        if let Some(c) = call("cpanm") {
            let ok = step_pos("apt-get install -y cpanminus").is_some_and(|p| p < c)
                && step_pos("PERL5LIB=$HOME/perl5/lib/perl5").is_some_and(|p| p < c)
                && step_pos("perl5/bin\" >> \"$GITHUB_PATH\"").is_some_and(|p| p < c);
            if !ok {
                bad.push(format!(
                    "{file}: job {job} calls cpanm without an earlier install, PERL5LIB and PATH"
                ));
            }
        }
        if let Some(c) = call("pytest") {
            let ok = step_pos("pip install").is_some_and(|p| p < c);
            if !ok {
                bad.push(format!(
                    "{file}: job {job} calls pytest without an earlier pip install"
                ));
            }
        }
        for w in ["javac", "java", "mvn"] {
            if call(w).is_some() && !body.contains("actions/setup-java@") {
                bad.push(format!(
                    "{file}: job {job} calls {w} without the setup-java step"
                ));
            }
        }
        if let (Some(c), Some(s)) = (
            call("javac").or(call("mvn")),
            step_pos("actions/setup-java@"),
        ) {
            if s > c {
                bad.push(format!(
                    "{file}: job {job} sets up Java after its first use"
                ));
            }
        }
        let offline_cargo = pos(&|l: &str| {
            let t = l.trim_start();
            !t.starts_with('#')
                && !l.contains("name:")
                && ((l.contains("cargo") && l.contains("--offline"))
                    || l.contains("csharp/pack.sh"))
        });
        if let Some(c) = offline_cargo {
            let ok = step_pos("cargo fetch").is_some_and(|p| p < c);
            if !ok {
                bad.push(format!(
                    "{file}: job {job} runs offline cargo without an earlier cargo fetch"
                ));
            }
        }
    }
    bad
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  b:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let bad = problems("t.yml", text);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("LIB_MISSING"));
}

#[test]
fn missing_installs_are_found() {
    let text = "jobs:\n  b:\n    steps:\n      - run: cpanm X\n      - run: javac A.java\n";
    let bad = problems("t.yml", text);
    assert!(bad.iter().any(|b| b.contains("cpanm")), "{bad:?}");
    assert!(bad.iter().any(|b| b.contains("javac")), "{bad:?}");
}

#[test]
fn missing_cargo_fetch_is_found() {
    let text = "jobs:\n  b:\n    steps:\n      - run: cargo build --offline --locked\n";
    let bad = problems("t.yml", text);
    assert!(bad.iter().any(|b| b.contains("cargo fetch")), "{bad:?}");
}

#[test]
fn release_workflows_install_what_they_call() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows here (crate file); skipped");
        return;
    }
    let mut bad = Vec::new();
    for f in [
        "cpan.yml",
        "maven.yml",
        "c-release.yml",
        "wheels.yml",
        "release.yml",
        "npm.yml",
        "nuget.yml",
    ] {
        let text = std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        bad.extend(problems(f, &text));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
