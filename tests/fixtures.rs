#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Checks of the fixture files themselves: both types hold the same rows of every routine and
//! rule of the plan.

#[expect(
    clippy::elidable_lifetime_names,
    clippy::float_cmp,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::replay::{read_cases, read_problems, read_rules, read_samples, read_sequences};

const ROUTINES: [&str; 8] = [
    "qag",
    "qags",
    "qagi",
    "tanh_sinh",
    "exp_sinh",
    "sinh_sinh",
    "romberg",
    "adaptive_simpson",
];

fn names<I: IntoIterator<Item = String>>(it: I) -> Vec<String> {
    let mut v: Vec<String> = it.into_iter().collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_types_hold_the_same_rows() {
    assert_eq!(read_problems::<f64>().len(), 82);
    assert_eq!(read_problems::<f32>().len(), 82);
    let key = |r: &common::replay::CaseRow| (r.routine.clone(), r.id.clone());
    let c64: Vec<_> = read_cases::<f64>().iter().map(key).collect();
    let c32: Vec<_> = read_cases::<f32>().iter().map(key).collect();
    assert_eq!(c64, c32);
    let mut want: Vec<String> = ROUTINES.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(names(c64.into_iter().map(|k| k.0)), want);
    let r64: Vec<_> = read_rules::<f64>()
        .into_iter()
        .map(|r| (r.rule, r.id))
        .collect();
    let r32: Vec<_> = read_rules::<f32>()
        .into_iter()
        .map(|r| (r.rule, r.id))
        .collect();
    assert_eq!(r64, r32);
    assert_eq!(names(r64.into_iter().map(|k| k.0)).len(), 27 + 6);
    let s64 = read_samples::<f64>();
    assert_eq!(s64.len(), read_samples::<f32>().len());
    assert_eq!(
        names(s64.into_iter().map(|r| r.rule)),
        ["simpson", "trapezoid", "trapezoid_x"]
    );
    assert_eq!(read_sequences::<f64>().len(), read_sequences::<f32>().len());
}

#[test]
fn every_routine_has_converged_rows() {
    for file in [read_cases::<f64>(), read_cases::<f32>()] {
        for routine in ROUTINES {
            let n = file
                .iter()
                .filter(|r| r.routine == routine && r.converged)
                .count();
            assert!(n >= 5, "{routine}: {n} converged rows");
        }
        assert!(file.iter().all(|r| r.tol > 0.0 && r.max_evals > 0));
    }
}
