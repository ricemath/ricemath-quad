//! Kills constant replacements of the exported catalog length.
//!
//! Given the generated problem fixture, when `rm_quad_catalog_len` and the
//! boundary indexes are read through the C exports, then the length is the
//! fixture row count and that count is the first index the integrand rejects.
//! Replacing the length with 0 or with 1 fails this.

// Feature `catalog` is off for `cargo test` and for the mutants command, so
// those runs compile this source and call the mutated function. The module is
// public so the exports are reachable. Clippy with `--features catalog` already
// lints this file; the copy is omitted under `cfg(clippy)` so this test adds
// no expect.
#[cfg(all(not(feature = "catalog"), not(clippy)))]
#[path = "../src/catalog.rs"]
pub mod fixture_catalog;

use core::ffi::c_void;

fn catalog_len() -> u32 {
    #[cfg(feature = "catalog")]
    {
        ricemath_quad_capi::catalog::rm_quad_catalog_len()
    }
    #[cfg(all(not(feature = "catalog"), not(clippy)))]
    {
        fixture_catalog::rm_quad_catalog_len()
    }
    #[cfg(all(not(feature = "catalog"), clippy))]
    {
        // Clippy does not build the included source. This arm is not tested.
        0
    }
}

fn catalog_f(x: f64, ctx: *mut c_void) -> f64 {
    #[cfg(feature = "catalog")]
    {
        // SAFETY: the caller passes null or a live, aligned `u32` for this call.
        unsafe { ricemath_quad_capi::catalog::rm_quad_catalog_f(x, ctx) }
    }
    #[cfg(all(not(feature = "catalog"), not(clippy)))]
    {
        // SAFETY: the caller passes null or a live, aligned `u32` for this call.
        unsafe { fixture_catalog::rm_quad_catalog_f(x, ctx) }
    }
    #[cfg(all(not(feature = "catalog"), clippy))]
    {
        if ctx.is_null() { f64::NAN } else { x }
    }
}

fn eval_at(x: f64, index: u32) -> f64 {
    let mut slot = index;
    catalog_f(x, core::ptr::from_mut(&mut slot).cast())
}

fn problem_rows() -> Vec<&'static str> {
    let mut lines = include_str!("../../tests/fixtures/problems.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    assert!(lines.next().is_some(), "problem fixture header");
    lines.collect()
}

fn first_probe(row: &str) -> (f64, f64, f64) {
    let probes = row.split('\t').next_back().unwrap_or("");
    let probe = probes.split(',').next().unwrap_or("");
    let mut parts = probe.split(':');
    let x = parts
        .next()
        .unwrap_or("")
        .parse::<f64>()
        .unwrap_or(f64::NAN);
    let y = parts
        .next()
        .unwrap_or("")
        .parse::<f64>()
        .unwrap_or(f64::NAN);
    let t = parts
        .next()
        .unwrap_or("")
        .parse::<f64>()
        .unwrap_or(f64::NAN);
    assert!(parts.next().is_none(), "probe {probe}");
    assert!(x.is_finite() && y.is_finite() && t >= 0.0, "probe {probe}");
    (x, y, t)
}

fn matches_probe(index: u32, row: &str) {
    let (x, y, tolerance) = first_probe(row);
    let value = eval_at(x, index);
    assert!(
        (value - y).abs() <= tolerance,
        "index {index}: f({x}) = {value}, fixture {y} ± {tolerance}"
    );
}

#[test]
fn exported_catalog_len_is_the_problem_count() {
    // Given the generated problem fixture, when the exported length and the
    // boundary indexes are evaluated, then the length equals the row count,
    // indexes 0 and 1 match their fixture probes, and the returned length is
    // the first rejected index.
    let rows = problem_rows();
    let n = rows.len();
    assert!(
        n > 1,
        "fixture row count {n} does not reject the replacements 0 and 1"
    );
    let got = catalog_len();
    assert_eq!(
        usize::try_from(got).unwrap_or(usize::MAX),
        n,
        "rm_quad_catalog_len returned {got}"
    );
    let first = rows.first().copied().unwrap_or("");
    let second = rows.get(1).copied().unwrap_or("");
    assert!(
        !first.is_empty() && !second.is_empty(),
        "fixture is missing the problems at indexes 0 and 1"
    );
    matches_probe(0, first);
    matches_probe(1, second);
    assert!(
        eval_at(0.25, got).is_nan(),
        "index {got} is a valid problem"
    );
    assert!(
        catalog_f(0.25, core::ptr::null_mut()).is_nan(),
        "null context"
    );
}
