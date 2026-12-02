//! Format test of `docs/benchmarks.md` and presence of `benches/batch.rs`. No timing.

use std::fs;

const FUNCTIONS: [&str; 3] = ["gauss_legendre_batch", "trapezoid_batch", "simpson_batch"];

fn read(path: &str) -> String {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {full}: {e}"))
}

#[test]
fn document_has_heading_command_and_machine_line() {
    let doc = read("docs/benchmarks.md");
    assert!(doc.starts_with("# Benchmarks of the batch API"));
    assert!(doc.contains(
        "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\""
    ));
    assert!(doc.lines().any(|l| l.starts_with("Machine: ")
        && l.contains(" logical CPUs, features: ")
        && l.contains(", kernel: ")));
    assert!(doc.contains(
        "| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"
    ));
    assert!(doc.contains("bit for bit"));
}

#[test]
fn document_has_one_positive_row_per_case() {
    let doc = read("docs/benchmarks.md");
    let rows: Vec<Vec<&str>> = doc
        .lines()
        .filter(|l| FUNCTIONS.iter().any(|f| l.starts_with(&format!("| {f} |"))))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 12);
    assert!(rows.iter().all(|row| row.len() == 7));
    for function in FUNCTIONS {
        for ty in ["f64", "f32"] {
            for lanes in ["64", "4096"] {
                let found: Vec<_> = rows
                    .iter()
                    .filter(|r| r[..3] == [function, ty, lanes])
                    .collect();
                assert_eq!(found.len(), 1, "{function} {ty} {lanes}");
                for cell in &found[0][3..] {
                    let value: f64 = cell
                        .parse()
                        .unwrap_or_else(|_| panic!("not a number: {cell}"));
                    assert!(
                        value.is_finite() && value > 0.0,
                        "{function} {ty} {lanes}: {cell}"
                    );
                }
            }
        }
    }
}

#[test]
fn harness_names_the_batch_functions_and_kernel_variable() {
    let src = read("benches/batch.rs");
    for name in FUNCTIONS.iter().chain(&["RICEMATH_QUAD_BATCH_KERNEL"]) {
        assert!(src.contains(name), "benches/batch.rs does not name {name}");
    }
}
