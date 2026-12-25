//! Offline checks for the C archive release contract.

use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn check_levels(text: &str) -> Result<(), String> {
    let entries = text.matches("            level: ").count();
    if entries != 10 {
        return Err(format!("expected 10 matrix entries, found {entries}"));
    }
    for level in ["x86-64-v3", "x86-64-v4"] {
        if text
            .matches(&format!("            level: {level}\n"))
            .count()
            != 2
        {
            return Err(format!("level {level} needs a Linux and a Windows entry"));
        }
    }
    if text.contains("target-cpu=native") {
        return Err("never target-cpu=native".into());
    }
    Ok(())
}

fn check_targets(text: &str) -> Result<(), String> {
    for target in TARGETS {
        if !text.contains(&format!("target: {target}\n")) {
            return Err(format!("missing target: {target}"));
        }
    }
    Ok(())
}

fn check_workflow(text: &str) -> Result<(), String> {
    for required in [
        "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:",
        "permissions:\n  contents: read",
        "      fail-fast: false",
        "cargo build --offline --locked --release --target",
        "LIB_HEADER: ricemath_quad.h",
        "LICENSE-MIT LICENSE-APACHE NOTICE",
        "LIB_CAPI_FILE: ricemath_quad_capi",
        "shared: dylib",
        "static: a",
        "${LIB_CAPI_FILE}.dll.lib",
        "static: lib",
        "sha256sum -c SHA256SUMS.txt",
        "RUSTFLAGS=-C target-cpu=${LEVEL} -C target-feature=-fma",
        "test \"${#archives[@]}\" -eq 10",
        "-arch=$arch -host_arch=$arch",
        "VC.Tools.ARM64",
        "built and not run",
    ] {
        if !text.contains(required) {
            return Err(format!("missing workflow contract: {required}"));
        }
    }
    check_targets(text)?;
    check_levels(text)?;
    let mut in_release = false;
    let mut release = Vec::new();
    for line in text.lines() {
        if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses:") {
            let pinned = action.trim().split_once('@').is_some_and(|(_, tail)| {
                tail.split_whitespace().next().is_some_and(|sha| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            });
            if !pinned {
                return Err(format!("unpinned action: {line}"));
            }
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            in_release = line == "  release:";
        }
        if in_release {
            release.push(line);
        } else if line.contains("gh release") || line.contains("contents: write") {
            return Err("release command or write permission outside release job".into());
        }
    }
    let conditions: Vec<_> = release
        .iter()
        .copied()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    if conditions != [RELEASE_IF] {
        return Err("release must run strictly on matching tag pushes".into());
    }
    let release = release.join("\n");
    for required in [
        "    needs: build",
        "      contents: write",
        "actions/download-artifact@",
        "merge-multiple: true",
        "Cargo.toml",
        "${GITHUB_REF_NAME#c-}",
        "${tag_version#v}",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        if !release.contains(required) {
            return Err(format!("missing release contract: {required}"));
        }
    }
    Ok(())
}

fn workflow() -> Result<String, std::io::Error> {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

#[test]
fn archive_workflow_has_pinned_builds_and_tag_only_release()
-> Result<(), Box<dyn core::error::Error>> {
    // Given the workflow, when checked offline, then all release requirements hold.
    check_workflow(&workflow()?)?;
    Ok(())
}

#[test]
fn manual_release_and_removed_pins_are_rejected() -> Result<(), Box<dyn core::error::Error>> {
    let text = workflow()?;
    for unsafe_condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        // Given a weakened job guard, when checked, then the check rejects it.
        assert!(check_workflow(&text.replace(RELEASE_IF, unsafe_condition)).is_err());
    }
    // Given a removed SHA pin, when checked, then the check rejects it.
    for sha in [
        "3d3c42e5aac5ba805825da76410c181273ba90b1",
        "cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        "9000827ccba6bdab643e8b6fd33ac0654aef8333",
    ] {
        let unpinned = text.replace(sha, "v1");
        assert_ne!(text, unpinned);
        assert!(check_workflow(&unpinned).is_err());
    }
    Ok(())
}

#[test]
fn archive_documentation_names_downloads_and_verification() -> Result<(), std::io::Error> {
    let docs =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    // Given the C page, when read, then users can select and verify an archive.
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-quad/releases",
        "ricemath-quad-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
        "-x86-64-v3",
        "-x86-64-v4",
        "/lib64/ld-linux-x86-64.so.2 --help",
    ] {
        assert!(
            docs.contains(required),
            "missing archive documentation: {required}"
        );
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing documented target: {target}");
    }
    Ok(())
}

#[test]
fn level_and_count_changes_are_rejected() -> Result<(), Box<dyn core::error::Error>> {
    let text = workflow()?;
    // Given a weaker count, a lost -fma flag or a lost matrix entry, when checked, then it fails.
    assert!(check_workflow(&text.replace("-eq 10", "-eq 5")).is_err());
    assert!(check_workflow(&text.replace("-fma", "+fma")).is_err());
    assert!(
        check_workflow(&text.replacen(
            "            level: x86-64-v4\n",
            "            level: baseline\n",
            1
        ))
        .is_err()
    );
    // Given the docs, the normal archive is listed before the level archives.
    let docs =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    let normal = docs.find("| `ricemath-quad-capi-<version>-<target>` |");
    let v3 = docs.find("| `ricemath-quad-capi-<version>-<target>-x86-64-v3` |");
    assert!(normal.is_some() && v3.is_some() && normal < v3);
    Ok(())
}
