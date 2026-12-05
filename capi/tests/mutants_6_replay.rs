//! Regression checks and representability proofs for the remaining replay mutations.
// Resolve the shared reader against the workspace without copying fixture data.
macro_rules! env {
    ("CARGO_MANIFEST_DIR") => {
        concat!(core::env!("CARGO_MANIFEST_DIR"), "/..")
    };
}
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
    reason = "shared replay harness retains its established lint context"
)]
mod common;

use common::replay::{
    read_cases, read_problems, read_rules, read_samples, read_sequences, replay_kronrod,
    replay_routine,
};
use ricemath_quad::{Float, Pair, Workspace};

type TestResult = Result<(), &'static str>;

#[test]
fn kronrod_report_preserves_normalized_error() -> TestResult {
    // Given core rule results, when replayed, then the report retains their exact maximum ratio.
    let rows = read_rules::<f64>();
    let mut expected = 0.0_f64;
    let report = replay_kronrod::<f64, _>("gk15", |c, p| {
        let result = ricemath_quad::gauss_kronrod(|x| p.f(x), c.a, c.b, Pair::Gk15)?;
        if c.a.to_bits() == c.row.a.to_bits() && c.b.to_bits() == c.row.b.to_bits() {
            if let Some(row) = rows.iter().find(|r| r.rule == "gk15" && r.id == c.row.id) {
                expected = expected.max((result.result - row.o_rule).abs() / row.tol);
            }
        }
        Ok(result)
    });
    assert!(expected > 0.0 && expected < 1.0);
    assert_eq!(report.max_o_ratio.to_bits(), expected.to_bits());
    assert_eq!(ricemath_quad_capi::rm_quad_pair_points(1), 15);
    Ok(())
}

#[test]
fn routine_accepts_oracle_error_at_tolerance() -> TestResult {
    // Given a reachable oracle boundary, when replayed, then equality adds no O diagnostic.
    let cases = read_cases::<f64>();
    let problems = read_problems::<f64>();
    let (row, problem, edge) = cases
        .iter()
        .filter(|r| r.routine == "qagi" && r.converged)
        .find_map(|r| {
            let p = problems.iter().find(|p| p.id == r.id)?;
            let v = p.o + r.tol;
            ((v - p.o).abs().to_bits() == r.tol.to_bits()).then_some((r, p, v))
        })
        .ok_or("no reachable qagi tolerance boundary")?;
    let report = replay_routine::<f64, _>("qagi", |c, p, options| {
        let mut workspace = Workspace::<_, 50>::new();
        let mut result = ricemath_quad::qagi::qagi(|x| p.f(x), c.a, c.b, options, &mut workspace)?;
        if c.row.id == problem.id {
            result.value = edge;
        }
        Ok(result)
    });
    assert!(row.tol > 0.0);
    assert_eq!(report.max_o_ratio.to_bits(), 1.0_f64.to_bits());
    Ok(())
}

#[test]
fn routine_accepts_twice_its_stopping_tolerance() {
    // Given the permitted estimate bound, when replayed, then its equality is accepted.
    replay_routine::<f64, _>("qags", |c, p, options| {
        let mut workspace = Workspace::<_, 50>::new();
        let mut result = ricemath_quad::qags::qags(|x| p.f(x), c.a, c.b, options, &mut workspace)?;
        result.abserr = 2.0 * options.tolerance(result.value);
        Ok(result)
    });
}

// A monotone rounded subtraction can equal a bound only near center +/- bound.
// Checking the rounded candidate and both neighbors brackets that subtraction.
fn neighbors(value: f64) -> [f64; 3] {
    let bits = value.to_bits();
    [
        f64::from_bits(bits.saturating_sub(1)),
        value,
        f64::from_bits(bits.saturating_add(1)),
    ]
}

fn no_scalar_equality<T: Float>(center: f64, bound: f64) {
    for sign in [-1.0, 1.0] {
        for candidate in neighbors(center + sign * bound) {
            let value = T::from_f64(candidate).to_f64();
            assert_ne!(
                (value - center).abs().to_bits(),
                bound.to_bits(),
                "reachable scalar edge: center={center:e}, bound={bound:e}"
            );
        }
    }
}

fn no_sum_equality<T: Float>(center: f64, bound: f64) {
    for sign in [-1.0, 1.0] {
        for value in neighbors(center + sign * bound) {
            if (value - center).abs().to_bits() == bound.to_bits() {
                // If a sum of two T values is exact here, rounding the sum to T
                // leaves a residual representable in T (the two-term split).
                let high = T::from_f64(value).to_f64();
                let low = T::from_f64(value - high).to_f64();
                assert_ne!((high + low).to_bits(), value.to_bits());
            }
        }
    }
}

fn immutable_boundaries<T: Float>() -> TestResult {
    let problems = read_problems::<T>();
    for row in read_rules::<T>()
        .iter()
        .filter(|r| r.rule.starts_with("gk"))
    {
        no_scalar_equality::<T>(row.o_rule, row.tol);
        no_scalar_equality::<T>(row.resabs, row.tol);
    }
    for row in read_cases::<T>().iter().filter(|r| r.converged) {
        let p = problems
            .iter()
            .find(|p| p.id == row.id)
            .ok_or("case problem")?;
        if p.class == "smooth" && p.a.is_finite() && p.b.is_finite() {
            no_sum_equality::<T>(p.o, 2.0 * row.tol);
        }
    }
    for row in read_samples::<T>() {
        no_scalar_equality::<T>(row.o, row.tol);
        no_scalar_equality::<T>(row.x_scipy, row.tol + (row.x_scipy - row.o).abs());
        if row.exact_poly {
            let p = problems
                .iter()
                .find(|p| p.id == row.id)
                .ok_or("sample problem")?;
            no_scalar_equality::<T>(p.o, row.tol);
        }
    }
    for row in read_sequences::<T>() {
        no_scalar_equality::<T>(row.o, row.tol);
        no_scalar_equality::<T>(row.x, row.tol + (row.x - row.o).abs());
    }
    Ok(())
}

#[test]
fn immutable_f64_boundaries_cannot_equal_their_tolerances() -> TestResult {
    // Given unchanged f64 fixtures, when candidate edges are checked, then equality is unreachable.
    immutable_boundaries::<f64>()
}

#[test]
fn immutable_f32_boundaries_cannot_equal_their_tolerances() -> TestResult {
    // Given unchanged f32 fixtures, when widened edges are checked, then equality is unreachable.
    immutable_boundaries::<f32>()
}
