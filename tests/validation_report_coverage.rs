//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both gives an error.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Documented functions that the report does not hold, each with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "sampled::weights_trapezoid_x",
        "sampled-data helper: checked by tests/sampled_data.rs on tests/data/sampled_cases.tsv, not in the report",
    ),
    (
        "sampled::cumulative_trapezoid_x",
        "sampled-data helper: same reason",
    ),
    (
        "sampled::cumulative_trapezoid",
        "sampled-data helper: same reason",
    ),
    (
        "sampled::weights_simpson_x",
        "sampled-data helper: same reason",
    ),
    ("sampled::simpson_x", "sampled-data helper: same reason"),
    (
        "sampled::cumulative_simpson_x",
        "sampled-data helper: same reason",
    ),
    (
        "sampled::weights_between",
        "sampled-data helper: same reason",
    ),
    ("sampled::trapezoid_x_u", "sampled-data helper: same reason"),
    ("sampled::simpson_x_u", "sampled-data helper: same reason"),
    (
        "sampled::integral_u_cov",
        "sampled-data helper: same reason",
    ),
    (
        "sampled::integral_u_with_common",
        "sampled-data helper: same reason",
    ),
    (
        "sampled::trapezoid_xy_u",
        "sampled-data helper: same reason",
    ),
    (
        "sampled::peak_area_with_baseline",
        "sampled-data helper: same reason",
    ),
    (
        "EpsilonTable::push",
        "reported under the entry `sequences` (the table is replayed on sequence rows)",
    ),
    (
        "Options::validate",
        "checked by properties only: no reference rows",
    ),
    (
        "Options::tolerance",
        "checked by properties only: no reference rows",
    ),
];

fn read(path: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        // A heading that is not a function name has spaces (for example a sentence).
        .filter(|h| !h.contains(' '))
        .map(str::to_owned)
        .collect()
}

fn reported() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .split("\"name\":\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap_or_default().to_owned())
        .collect()
}

/// The report names a fixed rule per order (`gl3`, `gk21`) and the sequence replay `sequences`.
fn in_report(name: &str, report: &BTreeSet<String>) -> bool {
    match name {
        "gauss_legendre" => report.iter().any(|r| r.starts_with("gl")),
        "gauss_kronrod" => report.iter().any(|r| r.starts_with("gk")),
        _ => report.contains(name),
    }
}

#[test]
fn every_documented_function_is_in_the_report_or_listed_with_a_reason() {
    // Given the documented functions, when each is looked up, then it is in the report or listed.
    let report = reported();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    for name in documented() {
        assert!(
            in_report(&name, &report) || listed.contains(name.as_str()),
            "{name} is neither in docs/validation-report.json nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_listed_name_is_not_in_the_report_and_has_a_reason() {
    // Given NOT_IN_REPORT, when a name is in the report too or has no reason, then it fails.
    let report = reported();
    let docs = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !in_report(name, &report),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(!reason.trim().is_empty(), "{name}: empty reason");
        assert!(
            docs.contains(*name),
            "{name} has no section in docs/pages/functions.md"
        );
    }
}

#[test]
fn trapezoid_and_simpson_helpers_named_in_the_report_are_documented() {
    // Given the report entries of the fixed-order modules, when the sections are read, then they exist.
    let docs = documented();
    for name in [
        "cubature",
        "ooura_sin",
        "filon_cos",
        "cauchy_pv_infinite",
        "nested3",
    ] {
        assert!(docs.contains(name), "{name} has no section");
        assert!(reported().contains(name), "{name} not in the report");
    }
}
