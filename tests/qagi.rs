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
    for (a, b) in [(0.0, 1.0), (1.0, 0.0), (0.0, 0.0),
                   (f64::NAN, f64::INFINITY), (f64::NEG_INFINITY, f64::NAN),
                   (f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY)] {
        assert!(matches!(
            qagi(|_| panic!("invalid limits evaluated"), a, b,
                 &Options::default(), &mut Workspace::<_, 50>::new()),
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
        let r = qagi(|x: T| { calls += 1; (-x * x).exp() },
                     -T::INFINITY, T::INFINITY, &options,
                     &mut Workspace::<_, 50>::new()).unwrap();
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
