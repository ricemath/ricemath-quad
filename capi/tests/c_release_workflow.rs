//! Offline checks for the C archive release contract.

use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn check_workflow(text: &str) -> Result<(), String> {
    for required in [
        "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:",
        "permissions:\n  contents: read",
        "      fail-fast: false",
        "cargo build --locked --release --target",
        "include/ricemath_quad.h",
        "LICENSE-MIT LICENSE-APACHE NOTICE",
        "libricemath_quad_capi.so",
        "libricemath_quad_capi.dylib",
        "libricemath_quad_capi.a",
        "ricemath_quad_capi.dll.lib",
        "ricemath_quad_capi.lib",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        if !text.contains(required) {
            return Err(format!("missing workflow contract: {required}"));
        }
    }
    for target in TARGETS {
        if !text.contains(&format!("target: {target}\n")) {
            return Err(format!("missing target: {target}"));
        }
    }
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
        "${TAG#c-}",
        "${version#v}",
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
        "0b201ec74fa43914dc39ae48a89fd1d8cb592756",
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
