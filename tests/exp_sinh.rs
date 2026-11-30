//! Replay and API checks for the infinite-range rule.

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
