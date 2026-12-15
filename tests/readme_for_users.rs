//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the page, when opened, then language links and plain words precede installation.
    assert!(README.starts_with("# ricemath-quad\n\n**Languages:**"));
    let reference = include_str!("../docs/pages/functions.md");
    let description = reference
        .split("## In plain words\n\n")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap();
    assert!(README[..heading_position("## Install").unwrap()].contains(description));
}

#[test]
fn readme_sections_in_user_order() {
    // Given the page, when scanned, then sections follow the user workflow.
    let headings: Vec<_> = README
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Sources",
            "## Release notes",
            "## Help"
        ]
    );
    assert!(README.contains("cargo add ricemath-quad"));
    assert!(!README.contains("## Other languages"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searched, then no factory, branch, count or publish-state text is in it.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_releases_footer_and_links() {
    // Given the page, when checked, then releases have dates and the exact page footer ends it.
    let checker = include_str!("../tools/check_pages.py");
    assert!(checker.contains("<!-- user-page -->"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    for text in [
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
        "0.1.2 (2026-12-14)",
        "0.1.1 (2026-12-08)",
        "0.1.0 (2026-12-08)",
    ] {
        assert!(README.contains(text), "missing {text}");
    }
    for target in README
        .split("](")
        .skip(1)
        .map(|s| s.split(')').next().unwrap())
    {
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "{target}"
        );
    }
}

#[test]
fn every_function_has_a_complete_section() {
    // Given the API, when each section is read, then calls, units, limits and examples are present.
    for name in [
        "gauss_legendre",
        "gauss_kronrod",
        "qag",
        "qags",
        "qagp",
        "qagi",
        "tanh_sinh",
        "exp_sinh",
        "sinh_sinh",
        "romberg",
        "adaptive_simpson",
        "trapezoid",
        "trapezoid_x",
        "simpson",
        "EpsilonTable::push",
        "Options::validate",
        "Options::tolerance",
        "EpsilonTable::new",
        "EpsilonTable::len",
        "EpsilonTable::is_empty",
        "EpsilonTable::append",
        "Workspace::new",
        "Workspace::capacity",
        "Workspace::len",
        "Workspace::is_empty",
        "Workspace::clear",
        "Workspace::segments",
        "Workspace::largest_error",
        "Workspace::sums",
        "Pair::key",
        "Pair::gauss_points",
        "Pair::kronrod_points",
        "Pair::name",
        "Integral::is_converged",
        "Status::ier",
        "batch::gauss_legendre_batch",
        "batch::trapezoid_batch",
        "batch::simpson_batch",
        "batch::batch_kernel",
    ] {
        let heading = format!("### {name}\n");
        let body = README
            .split_once(&heading)
            .unwrap_or_else(|| panic!("{name}"))
            .1;
        let body = body
            .split("\n### ")
            .next()
            .unwrap()
            .split("\n## ")
            .next()
            .unwrap();
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
            "| Name | Type | Unit | Meaning | Limits |",
        ] {
            assert!(body.contains(label), "{name}: {label}");
        }
    }
}

#[test]
fn shared_function_words_are_exact() {
    // Given the shared descriptions, when compared, then every Rust function uses that wording.
    let reference = include_str!("../docs/pages/functions.md");
    for section in reference.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').unwrap();
        let plain = body
            .split_once("**In plain words:** ")
            .unwrap()
            .1
            .lines()
            .next()
            .unwrap()
            .trim_end();
        let heading = format!("### {name}\n");
        let page_body = README.split_once(&heading).unwrap().1;
        let actual = page_body
            .split_once("**In plain words:** ")
            .unwrap()
            .1
            .lines()
            .next()
            .unwrap()
            .trim_end();
        assert_eq!(actual, plain, "{name}");
    }
}
