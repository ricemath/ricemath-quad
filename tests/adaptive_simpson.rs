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

use ricemath_quad::{Error, Options, Status, adaptive_simpson::adaptive_simpson};

#[test]
fn replay_f64() {
    let r = common::replay::replay_routine::<f64, _>("adaptive_simpson", |c, p, o| {
        adaptive_simpson(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!((r.rows, r.converged_rows), (48, 22));
}

#[test]
fn replay_f32() {
    let r = common::replay::replay_routine::<f32, _>("adaptive_simpson", |c, p, o| {
        adaptive_simpson(|x| p.f(x), c.a, c.b, o)
    });
    assert_eq!((r.rows, r.converged_rows), (48, 22));
}

#[test]
fn cubic_is_exact_in_five_calls() {
    let r = adaptive_simpson(|x| x * x * x, 0.0, 2.0, &Options::default()).unwrap();
    assert_eq!(
        (r.value, r.evaluations, r.steps, r.status),
        (4.0, 5, 1, Status::Converged)
    );
}

#[test]
fn input_rules_and_budget() {
    let mut o = Options::<f64>::default();
    for limit in [f64::INFINITY, f64::NAN] {
        assert!(matches!(
            adaptive_simpson(|_| panic!(), limit, 1.0, &o),
            Err(Error::InvalidInput { .. })
        ));
    }
    let r = adaptive_simpson(|_| panic!(), 2.0, 2.0, &o).unwrap();
    assert_eq!(
        (r.value, r.evaluations, r.status),
        (0.0, 0, Status::Converged)
    );
    assert!(matches!(
        adaptive_simpson(
            |x| if x.to_bits() == 0.25_f64.to_bits() {
                f64::NAN
            } else {
                x
            },
            0.0,
            1.0,
            &o
        ),
        Err(Error::NonFiniteValue { .. })
    ));
    for budget in [1, 2, 3, 4, 5, 10, 20] {
        o.max_evaluations = budget;
        let mut calls = 0;
        let r = adaptive_simpson(
            |x| {
                calls += 1;
                x * x * x * x
            },
            0.0,
            1.0,
            &o,
        )
        .unwrap();
        assert_eq!(r.evaluations, calls);
        assert!(calls <= budget);
        assert_eq!(r.status, Status::EvaluationLimit);
    }
    o.epsrel = f64::NAN;
    let invalid = o.validate().unwrap_err();
    assert_eq!(adaptive_simpson(|_| panic!(), 0.0, 1.0, &o), Err(invalid));
}

#[test]
fn depth_limit_is_reported() {
    let mut o = Options::<f64>::default();
    o.epsabs = 1e-30;
    o.epsrel = 0.0;
    let r = adaptive_simpson(|x| if x < 0.3 { 0.0 } else { 1.0 }, 0.0, 1.0, &o).unwrap();
    assert_eq!(r.status, Status::SubdivisionLimit);
    assert!(r.evaluations < o.max_evaluations);
}
