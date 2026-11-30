#![doc = "Replay and input-contract tests for QAGS."]
mod common;

use ricemath_quad::{Error, Options, Status, Workspace, qags::qags};

#[test]
fn replay_f64() {
    let r = common::replay::replay_routine::<f64, _>("qags", |c, p, o| {
        qags(|x| p.f(x), c.a, c.b, o, &mut Workspace::<_, 50>::new())
    });
    assert_eq!((r.rows, r.converged_rows), (58, 57));
}

#[test]
fn replay_f32() {
    let r = common::replay::replay_routine::<f32, _>("qags", |c, p, o| {
        qags(|x| p.f(x), c.a, c.b, o, &mut Workspace::<_, 50>::new())
    });
    assert_eq!((r.rows, r.converged_rows), (58, 28));
}

#[test]
fn input_rules() {
    let mut o = Options::<f64>::default();
    let mut w = Workspace::<_, 50>::new();
    for limit in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(matches!(
            qags(|_| panic!(), limit, 1.0, &o, &mut w),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            qags(|_| panic!(), 0.0, limit, &o, &mut w),
            Err(Error::InvalidInput { .. })
        ));
    }
    let r = qags(|_| panic!(), 2.0, 2.0, &o, &mut w).unwrap();
    assert_eq!(
        (r.value, r.evaluations, r.status),
        (0.0, 0, Status::Converged)
    );
    assert!(matches!(
        qags(
            |x| if x == 0.5 { f64::NAN } else { x },
            0.0,
            1.0,
            &o,
            &mut w
        ),
        Err(Error::NonFiniteValue { .. })
    ));
    for field in 0..4 {
        o = Options::default();
        match field {
            0 => o.epsabs = -1.0,
            1 => o.epsrel = f64::NAN,
            2 => o.max_evaluations = 0,
            _ => {
                o.epsabs = 0.0;
                o.epsrel = 0.0;
            }
        }
        assert_eq!(
            qags(|_| panic!(), 0.0, 1.0, &o, &mut w),
            o.validate().map(|()| unreachable!())
        );
    }
}

#[test]
fn budgets_and_capacity() {
    let mut o = Options::<f64>::default();
    for budget in [1, 20, 21, 62, 63, 104, 105, 209, 210] {
        o.max_evaluations = budget;
        let mut calls = 0;
        let r = qags(
            |x| {
                calls += 1;
                1.0 / libm::sqrt(x)
            },
            0.0,
            1.0,
            &o,
            &mut Workspace::<_, 50>::new(),
        )
        .unwrap();
        assert_eq!(r.evaluations, calls);
        assert!(calls <= budget);
        assert_eq!(r.status, Status::EvaluationLimit);
        assert_eq!(
            calls,
            if budget < 21 {
                0
            } else {
                21 + 42 * ((budget - 21) / 42)
            }
        );
    }
    let r = qags(|_| panic!(), 0.0, 1.0, &o, &mut Workspace::<_, 0>::new()).unwrap();
    assert_eq!((r.status, r.evaluations), (Status::SubdivisionLimit, 0));
    let r = qags(
        |x| 1.0 / libm::sqrt(x),
        0.0,
        1.0,
        &o,
        &mut Workspace::<_, 2>::new(),
    )
    .unwrap();
    assert_eq!(
        (r.status, r.evaluations, r.steps),
        (Status::SubdivisionLimit, 63, 2)
    );
}
