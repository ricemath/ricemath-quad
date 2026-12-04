//! Kills constant replacements of the exported catalog length.
//!
//! Given the shared problem catalog, when `rm_quad_catalog_len` and the
//! boundary indexes are read through the C exports, then the length is the
//! problem count and that count is the first index the integrand rejects.
//! Replacing the length with 0 or with 1 fails this.

#[path = "../../tests/common/mod.rs"]
#[expect(
    clippy::elidable_lifetime_names,
    clippy::expect_used,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "shared fixture support includes helpers unused by this length check"
)]
mod common;

// The package feature `catalog` is off for the default test run and for the
// mutants command. Compiling the source here is what makes those runs call the
// mutated function. With the feature on, the library already exports it.
#[cfg(not(feature = "catalog"))]
#[path = "../src/catalog.rs"]
#[expect(
    unreachable_pub,
    reason = "the C exports stay public for the linker while this module is private"
)]
mod fixture_catalog;

use core::ffi::c_void;

fn catalog_len() -> u32 {
    #[cfg(feature = "catalog")]
    {
        ricemath_quad_capi::catalog::rm_quad_catalog_len()
    }
    #[cfg(not(feature = "catalog"))]
    {
        fixture_catalog::rm_quad_catalog_len()
    }
}

fn catalog_f(x: f64, ctx: *mut c_void) -> f64 {
    #[cfg(feature = "catalog")]
    {
        // SAFETY: the caller passes null or a live, aligned `u32` for this call.
        unsafe { ricemath_quad_capi::catalog::rm_quad_catalog_f(x, ctx) }
    }
    #[cfg(not(feature = "catalog"))]
    {
        // SAFETY: the caller passes null or a live, aligned `u32` for this call.
        unsafe { fixture_catalog::rm_quad_catalog_f(x, ctx) }
    }
}

fn eval_at(x: f64, index: u32) -> f64 {
    let mut slot = index;
    catalog_f(x, core::ptr::from_mut(&mut slot).cast())
}

#[test]
fn exported_catalog_len_is_the_problem_count() {
    // Given the shared catalog, when the exported length and the boundary
    // indexes are evaluated, then the length equals the problem count, indexes
    // 0 and 1 and the last index match the catalog integrand, and the returned
    // length is the first rejected index.
    let problems = &common::catalog::PROBLEMS;
    let n = problems.len();
    assert!(
        n > 1,
        "catalog length {n} does not reject the replacements 0 and 1"
    );
    let got = catalog_len();
    assert_eq!(
        usize::try_from(got).unwrap_or(usize::MAX),
        n,
        "rm_quad_catalog_len returned {got}"
    );
    let x = 0.25_f64;
    for index in [0_u32, 1] {
        let problem = problems.get(usize::try_from(index).unwrap_or(usize::MAX));
        assert!(problem.is_some(), "catalog is missing index {index}");
        if let Some(problem) = problem {
            assert_eq!(
                eval_at(x, index).to_bits(),
                problem.f(x).to_bits(),
                "index {index}"
            );
        }
    }
    let last = u32::try_from(n - 1).unwrap_or(u32::MAX);
    let problem = problems.get(usize::try_from(last).unwrap_or(usize::MAX));
    assert!(problem.is_some(), "catalog is missing the last index");
    if let Some(problem) = problem {
        assert_eq!(
            eval_at(x, last).to_bits(),
            problem.f(x).to_bits(),
            "last index"
        );
    }
    assert!(eval_at(x, got).is_nan(), "index {got} is a valid problem");
    assert!(catalog_f(x, core::ptr::null_mut()).is_nan(), "null context");
}
