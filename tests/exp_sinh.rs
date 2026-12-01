//! Replay and API checks for the infinite-range rule.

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

use ricemath_quad::{Error, Options, exp_sinh::exp_sinh};

#[test]
fn replay_f64() {
    let r = common::replay::replay_routine::<f64, _>("exp_sinh", |c, p, o| {
        exp_sinh(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!((r.rows, r.converged_rows), (19, 18));
}

#[test]
fn replay_f32() {
    let r = common::replay::replay_routine::<f32, _>("exp_sinh", |c, p, o| {
        exp_sinh(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!((r.rows, r.converged_rows), (19, 13));
}

#[test]
fn invalid_limits() {
    for (a, b) in [
        (0.0, 1.0),
        (f64::NEG_INFINITY, f64::INFINITY),
        (f64::INFINITY, f64::INFINITY),
        (f64::NAN, 0.0),
    ] {
        assert!(matches!(
            exp_sinh(
                |_| panic!("invalid limits called f"),
                a,
                b,
                &Options::default()
            ),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn orientations_and_errors() {
    let o = Options::<f64>::default();
    for (a, b, direction) in [(2.0, f64::INFINITY, 1.0), (f64::NEG_INFINITY, 2.0, -1.0)] {
        let f = |x| libm::exp(-direction * (x - 2.0));
        let r = exp_sinh(f, a, b, &o).unwrap();
        let reverse = exp_sinh(f, b, a, &o).unwrap();
        assert!(r.is_converged());
        assert!((r.value - 1.0).abs() <= o.tolerance(r.value));
        assert_eq!(reverse.value, -r.value);
        assert_eq!(reverse.abserr, r.abserr);
        assert_eq!(reverse.evaluations, r.evaluations);
    }
    assert!(matches!(
        exp_sinh(|_| f64::NAN, 0.0, f64::INFINITY, &o),
        Err(Error::NonFiniteValue { x: 1.0, .. })
    ));
    let mut bad = o;
    bad.max_evaluations = 0;
    assert!(matches!(
        exp_sinh(
            |_| panic!("invalid options called f"),
            0.0,
            f64::INFINITY,
            &bad
        ),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn budget_preserves_complete_levels() {
    let mut o = Options::<f64>::default();
    o.epsabs = 1e-30;
    o.epsrel = 0.0;
    for budget in [1, 13, 30, 60] {
        o.max_evaluations = budget;
        let mut calls = 0;
        let r = exp_sinh(
            |x| {
                calls += 1;
                libm::exp(-x)
            },
            0.0,
            f64::INFINITY,
            &o,
        )
        .unwrap();
        assert_eq!(r.status, ricemath_quad::Status::EvaluationLimit);
        assert_eq!(r.evaluations, calls);
        assert!(calls <= budget);
        assert!(r.value.is_finite() && r.abserr.is_finite());
    }
}
