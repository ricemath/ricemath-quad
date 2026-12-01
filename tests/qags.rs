#![expect(
    clippy::float_cmp,
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#![doc = "Replay and input-contract tests for QAGS."]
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
    for invalid in [
        (-1.0, o.epsrel, 100),
        (0.0, f64::NAN, 100),
        (0.0, 1e-8, 0),
        (0.0, 0.0, 100),
    ] {
        (o.epsabs, o.epsrel, o.max_evaluations) = invalid;
        assert_eq!(
            qags(|_| panic!(), 0.0, 1.0, &o, &mut w),
            o.validate().map(|()| unreachable!())
        );
    }
}
