#![expect(
    clippy::float_cmp,
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Replay and input-contract tests.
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

use ricemath_quad::{Error, Options, Status, romberg::romberg};

#[test]
fn replay_f64() {
    let r = common::replay::replay_routine::<f64, _>("romberg", |c, p, o| {
        romberg(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!((r.rows, r.converged_rows), (48, 22));
}

#[test]
fn replay_f32() {
    let r = common::replay::replay_routine::<f32, _>("romberg", |c, p, o| {
        romberg(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!((r.rows, r.converged_rows), (48, 22));
}

#[test]
fn input_rules() {
    let mut o = Options::<f64>::default();
    for limit in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for (a, b) in [(limit, 1.0), (0.0, limit)] {
            assert!(matches!(
                romberg(|_| panic!(), a, b, &o),
                Err(Error::InvalidInput { .. })
            ));
        }
    }
    let r = romberg(|_| panic!(), 2.0, 2.0, &o).unwrap();
    assert_eq!(
        (r.value, r.evaluations, r.status),
        (0.0, 0, Status::Converged)
    );
    assert!(matches!(
        romberg(|x| if x == 0.5 { f64::NAN } else { x }, 0.0, 1.0, &o),
        Err(Error::NonFiniteValue { x: 0.5, .. })
    ));
    o.epsabs = -1.0;
    assert_eq!(
        romberg(|_| panic!(), 0.0, 1.0, &o),
        o.validate().map(|()| unreachable!())
    );
}

#[test]
fn evaluation_budget_and_levels() {
    let mut o = Options::<f64>::default();
    for budget in [1, 2, 3, 32, 33] {
        o.max_evaluations = budget;
        let mut calls = 0;
        let r = romberg(
            |x| {
                calls += 1;
                x * x
            },
            0.0,
            1.0,
            &o,
        )
        .unwrap();
        assert_eq!(r.evaluations, calls);
        assert!(calls <= budget);
        assert_eq!(
            r.status,
            if budget == 33 {
                Status::Converged
            } else {
                Status::EvaluationLimit
            }
        );
    }
}

#[test]
fn exhausted_levels_do_not_claim_convergence() {
    let mut o = Options::<f64>::default();
    o.epsabs = 1e-30;
    o.epsrel = 0.0;
    o.max_evaluations = (1 << 19) + 1;
    let r = romberg(|x| if x == 0.0 { 1.0 } else { 0.0 }, 0.0, 1.0, &o).unwrap();
    assert_eq!(
        (r.status, r.steps, r.evaluations),
        (Status::NoConvergence, 20, o.max_evaluations)
    );
}
