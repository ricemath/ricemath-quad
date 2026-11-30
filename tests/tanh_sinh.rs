//! Replay and input-contract tests for finite-range tanh-sinh.

mod common;

use ricemath_quad::{Error, Options, Status, tanh_sinh::tanh_sinh};

#[test]
fn replay_f64() {
    let report = common::replay::replay_routine::<f64, _>("tanh_sinh", |c, p, o| {
        let result = tanh_sinh(|x| p.f(x), c.a, c.b, o);
        if c.row.id.starts_with("chebw") {
            eprintln!("{}: {:?}, oracle {}", c.row.id, result, c.row.o);
        }
        result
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
