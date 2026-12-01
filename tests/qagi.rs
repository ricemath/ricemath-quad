//! Replay and input-contract tests for infinite-range integration.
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

use ricemath_quad::{Error, Float, Options, Status, Workspace, qagi::qagi};

#[test]
fn replay_f64() {
    let r = common::replay::replay_routine::<f64, _>("qagi", |c, p, o| {
        qagi(|x| p.f(x), c.a, c.b, o, &mut Workspace::<_, 50>::new())
    });
    assert_eq!((r.rows, r.converged_rows), (24, 23));
}

#[test]
fn replay_f32() {
    let r = common::replay::replay_routine::<f32, _>("qagi", |c, p, o| {
        qagi(|x| p.f(x), c.a, c.b, o, &mut Workspace::<_, 50>::new())
    });
    assert_eq!((r.rows, r.converged_rows), (24, 18));
}

#[test]
fn invalid_limits() {
    for (a, b) in [
        (0.0, 1.0),
        (1.0, 0.0),
        (0.0, 0.0),
        (f64::NAN, f64::INFINITY),
        (f64::NEG_INFINITY, f64::NAN),
        (f64::INFINITY, f64::INFINITY),
        (f64::NEG_INFINITY, f64::NEG_INFINITY),
    ] {
        assert!(matches!(
            qagi(
                |_| panic!("invalid limits evaluated"),
                a,
                b,
                &Options::default(),
                &mut Workspace::<_, 50>::new()
            ),
            Err(Error::InvalidInput { .. })
        ));
    }
}

fn whole_line_counts<T: Float>() {
    let mut options = Options::<T>::default();
    options.epsabs = T::from_f64(1e-30);
    options.epsrel = T::ZERO;
    for rules in [1, 3, 5] {
        options.max_evaluations = rules * 30;
        let mut calls = 0;
        let r = qagi(
            |x: T| {
                calls += 1;
                (-x * x).exp()
            },
            -T::INFINITY,
            T::INFINITY,
            &options,
            &mut Workspace::<_, 50>::new(),
        )
        .unwrap();
        assert_eq!(r.evaluations, rules * 30);
        assert_eq!(calls, r.evaluations);
        assert_eq!(r.status, Status::EvaluationLimit);
    }
}

#[test]
fn whole_line_uses_thirty_calls_per_rule() {
    whole_line_counts::<f64>();
    whole_line_counts::<f32>();
}

fn tail_contract<T: Float>() {
    let options = Options::<T>::default();
    let mut work = Workspace::<_, 50>::new();
    for (a, b) in [
        (T::from_u32(2), T::INFINITY),
        (-T::INFINITY, -T::from_u32(2)),
        (-T::INFINITY, T::INFINITY),
    ] {
        let f = |x: T| (-x.abs()).exp();
        let forward = qagi(f, a, b, &options, &mut work).unwrap();
        let reverse = qagi(f, b, a, &options, &mut work).unwrap();
        assert!(forward.is_converged());
        assert_eq!(reverse.value, -forward.value);
        assert_eq!(reverse.abserr, forward.abserr);
        assert_eq!(reverse.evaluations, forward.evaluations);
        let exact = if a.is_finite() || b.is_finite() {
            (-T::from_u32(2)).exp()
        } else {
            T::from_u32(2)
        };
        assert!((forward.value - exact).abs() <= options.tolerance(exact));
    }
    for value in [T::INFINITY, T::from_f64(f64::NAN)] {
        assert!(matches!(
            qagi(|_| value, T::ZERO, T::INFINITY, &options, &mut work),
            Err(Error::NonFiniteValue { .. })
        ));
    }
    let mut invalid = options;
    invalid.epsabs = -T::ONE;
    assert!(matches!(
        qagi(
            |_| panic!("invalid options evaluated"),
            T::ZERO,
            T::INFINITY,
            &invalid,
            &mut work
        ),
        Err(Error::InvalidInput { .. })
    ));
    let mut limited = options;
    limited.max_evaluations = 14;
    let r = qagi(
        |_| panic!("budget exceeded"),
        T::ZERO,
        T::INFINITY,
        &limited,
        &mut work,
    )
    .unwrap();
    assert_eq!(r.evaluations, 0);
    assert_eq!(r.status, Status::EvaluationLimit);
}

#[test]
fn reversed_tails_errors_and_budget() {
    tail_contract::<f64>();
    tail_contract::<f32>();
}
