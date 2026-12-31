//! The worksheet exclusions must agree with the XLL's documented interface.

use std::fs;
use std::path::Path;

const CALLBACKS: &[&str] = &[
    "adaptive_simpson",
    "cauchy_pv",
    "cauchy_pv_infinite",
    "cubature",
    "exp_sinh",
    "filon_cos",
    "filon_sin",
    "gauss_kronrod",
    "gauss_legendre",
    "ooura_cos",
    "ooura_sin",
    "qag",
    "qagi",
    "qagp",
    "qags",
    "romberg",
    "sinh_sinh",
    "tanh_sinh",
    "tetrahedron_gauss",
    "tetrahedron_sym2",
    "triangle_gauss",
    "triangle_sym2",
];
const HELPERS: &[&str] = &[
    "code_name",
    "epsilon_limit",
    "gauss_legendre_order",
    "gauss_legendre_order_count",
    "options_default",
    "pair_points",
    "version",
];

fn repository_files_available() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let available = root.join("docs/language-coverage.md").is_file();
    assert!(
        available || !root.join(".git").exists(),
        "repository coverage table"
    );
    available
}

fn text(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("repository file")
}

fn reason<'a>(table: &'a str, name: &str) -> &'a str {
    let rows: Vec<_> = table
        .lines()
        .filter_map(|line| {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            (cells.len() == 5 && cells[1] == "excel-xll" && cells[2] == name).then(|| cells[3])
        })
        .collect();
    assert_eq!(rows.len(), 1, "one coverage row for {name}");
    assert!(!rows[0].is_empty(), "technical reason for {name}");
    rows[0]
}

#[test]
fn callback_exclusions_match_c_declarations_and_worksheet_policy() {
    if !repository_files_available() {
        return;
    }
    // Given the callback-only C functions, when coverage is read, then each has the worksheet reason.
    let table = text("docs/language-coverage.md");
    let header = text("capi/include/ricemath_quad.h");
    let page = text("docs/excel-xll.md");
    for name in CALLBACKS {
        let start = header
            .find(&format!("int32_t rm_quad_{name}("))
            .expect("C declaration");
        let declaration = header[start..].split(';').next().expect("declaration end");
        assert!(
            declaration.contains("rm_quad_fn"),
            "{name} needs a callback"
        );
        assert_eq!(
            reason(&table, name),
            "a cell cannot hold a function callback"
        );
        assert!(
            page.contains(&format!("`{name}`")),
            "worksheet policy names {name}"
        );
    }
}

#[test]
fn helper_exclusions_preserve_the_existing_harness_reasons() {
    if !repository_files_available() {
        return;
    }
    // Given the harness exclusions, when coverage is read, then every helper has the same reason.
    let table = text("docs/language-coverage.md");
    let harness = text("excel-xll/tests/harness.c");
    for name in HELPERS {
        assert!(harness.contains(&format!("{{\"{name}\", \"{}\"}}", reason(&table, name))));
    }
}

#[test]
fn resolved_functions_are_absent_from_the_xll_gap_list() {
    if !repository_files_available() {
        return;
    }
    // Given the generated gap list, when the task's functions are checked, then none remains unresolved.
    let gaps = text("tools/language_gaps/excel-xll.txt");
    for name in CALLBACKS.iter().chain(HELPERS) {
        assert!(
            !gaps.lines().any(|line| line == *name),
            "resolved gap: {name}"
        );
    }
    assert!(gaps.lines().any(|line| line == "adaptive_simpson_f32"));
    assert!(gaps.lines().any(|line| line == "epsilon_limit_f32"));
}
