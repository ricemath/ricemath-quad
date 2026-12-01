#![expect(
    clippy::float_cmp,
    reason = "lint standard v1 baseline: refactory clears it"
)]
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

use ricemath_quad::{Options, sinh_sinh::sinh_sinh};

#[test]
fn replay_f64() {
    let r =
        common::replay::replay_routine::<f64, _>("sinh_sinh", |_, p, o| sinh_sinh(|x| p.f(x), o));
    assert_eq!((r.rows, r.converged_rows), (5, 5));
}

#[test]
fn replay_f32() {
    let r =
        common::replay::replay_routine::<f32, _>("sinh_sinh", |_, p, o| sinh_sinh(|x| p.f(x), o));
    assert_eq!((r.rows, r.converged_rows), (5, 5));
}

#[test]
fn gaussian() {
    let o = Options::<f64>::default();
    let r = sinh_sinh(|x| libm::exp(-x * x), &o).unwrap();
    assert!((r.value - libm::sqrt(core::f64::consts::PI)).abs() <= o.tolerance(r.value));
}

#[test]
fn errors_and_budget() {
    use ricemath_quad::{Error, Status};
    let mut o = Options::<f64>::default();
    o.max_evaluations = 0;
    assert!(matches!(
        sinh_sinh(|_| panic!("invalid options called f"), &o),
        Err(Error::InvalidInput { .. })
    ));
    o.max_evaluations = 100;
    assert!(matches!(
        sinh_sinh(|_| f64::INFINITY, &o),
        Err(Error::NonFiniteValue { x: 0.0, .. })
    ));
    o.epsabs = 1e-30;
    o.epsrel = 0.0;
    for budget in [1, 13, 30, 60] {
        o.max_evaluations = budget;
        let mut nodes = Vec::new();
        let r = sinh_sinh(
            |x| {
                nodes.push(x);
                libm::exp(-x * x)
            },
            &o,
        )
        .unwrap();
        assert_eq!(r.status, Status::EvaluationLimit);
        assert_eq!(r.evaluations as usize, nodes.len());
        assert!(r.evaluations <= budget);
        assert!(r.value.is_finite() && r.abserr.is_finite());
        nodes.sort_by(f64::total_cmp);
        assert!(nodes.windows(2).all(|w| w[0] != w[1]));
    }
}
