#![expect(
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Replay and input-contract tests for finite-range tanh-sinh.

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

use ricemath_quad::{Error, Options, Status, tanh_sinh::tanh_sinh};

#[test]
fn replay_f64() {
    let report = common::replay::replay_routine::<f64, _>("tanh_sinh", |c, p, o| {
        tanh_sinh(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!(report.rows, 58);
    assert_eq!(report.converged_rows, 34);
}

#[test]
fn replay_f32() {
    let report = common::replay::replay_routine::<f32, _>("tanh_sinh", |c, p, o| {
        tanh_sinh(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!(report.rows, 58);
    assert_eq!(report.converged_rows, 22);
}

#[test]
fn input_rules() {
    let options = Options::<f64>::default();
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for (a, b) in [(bad, 1.0), (0.0, bad)] {
            assert!(matches!(
                tanh_sinh(|_| panic!("invalid limits must not call f"), a, b, &options),
                Err(Error::InvalidInput { .. })
            ));
        }
    }
    let zero = tanh_sinh(|_| panic!("zero range must not call f"), 1.0, 1.0, &options).unwrap();
    assert_eq!(zero.value, 0.0);
    assert_eq!(zero.abserr, 0.0);
    assert_eq!(zero.evaluations, 0);
    assert_eq!(zero.steps, 0);
    assert_eq!(zero.status, Status::Converged);
    assert!(matches!(
        tanh_sinh(|_| f64::NAN, 0.0, 1.0, &options),
        Err(Error::NonFiniteValue { .. })
    ));
    let mut invalid = options;
    invalid.max_evaluations = 0;
    assert_eq!(
        tanh_sinh(
            |_| panic!("invalid options must not call f"),
            0.0,
            0.0,
            &invalid
        ),
        invalid.validate().map(|()| unreachable!())
    );
    let result = tanh_sinh(
        |x| {
            assert!(x > 0.0 && x < 1.0);
            1.0 / libm::sqrt(x)
        },
        0.0,
        1.0,
        &options,
    )
    .unwrap();
    assert_eq!(result.status, Status::Converged);
    assert!((result.value - 2.0).abs() < 1e-7);
}

#[test]
fn evaluation_budget_preserves_completed_levels() {
    let mut options = Options::<f64>::default();
    options.max_evaluations = 1;
    let empty = tanh_sinh(|_| panic!("first level exceeds budget"), 0.0, 1.0, &options).unwrap();
    assert_eq!(empty.status, Status::EvaluationLimit);
    assert_eq!(empty.evaluations, 0);
    assert_eq!(empty.steps, 0);
    assert_eq!(empty.value, 0.0);

    options = Options::default();
    let full = tanh_sinh(|x| x * x, 0.0, 1.0, &options).unwrap();
    assert_eq!(full.status, Status::Converged);
    options.max_evaluations = full.evaluations - 1;
    let mut calls = 0;
    let limited = tanh_sinh(
        |x| {
            calls += 1;
            x * x
        },
        0.0,
        1.0,
        &options,
    )
    .unwrap();
    assert_eq!(limited.status, Status::EvaluationLimit);
    assert_eq!(limited.evaluations, calls);
    assert!(limited.evaluations <= options.max_evaluations);
    assert!(limited.steps > 0 && limited.steps < full.steps);
    options.max_evaluations = limited.evaluations;
    let exact_budget = tanh_sinh(|x| x * x, 0.0, 1.0, &options).unwrap();
    assert_eq!(exact_budget, limited);
}

#[test]
fn shifted_endpoint_singularities() {
    let mut options = Options::<f64>::default();
    options.epsabs = 1e-12;
    options.epsrel = 1e-10;
    options.max_evaluations = 4096;
    for (a, b) in [(1.0, 2.0), (-2.0, -1.0)] {
        for power in [-0.25, -0.5] {
            for right in [false, true] {
                let mut calls = 0;
                let result = tanh_sinh(
                    |x| {
                        assert!(x > a && x < b);
                        calls += 1;
                        libm::pow(if right { b - x } else { x - a }, power)
                    },
                    a,
                    b,
                    &options,
                )
                .unwrap();
                assert_eq!(result.status, Status::Converged);
                assert_eq!(result.evaluations, calls);
                let exact = 1.0 / (power + 1.0);
                assert!((result.value - exact).abs() < 4.0 * options.tolerance(exact));
            }
        }
    }
}
