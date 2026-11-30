mod common;

use ricemath_quad::qag::qag;
use ricemath_quad::{Error, Options, Pair, Status, Workspace};

#[test]
fn replay_f64() {
    let report = common::replay::replay_routine::<f64, _>("qag", |c, p, o| {
        qag(
            |x| p.f(x),
            c.a,
            c.b,
            Pair::Gk21,
            o,
            &mut Workspace::<_, 50>::new(),
        )
    });
    assert_eq!(report.rows, 58);
    assert_eq!(report.converged_rows, 33);
}

#[test]
fn replay_f32() {
    let report = common::replay::replay_routine::<f32, _>("qag", |c, p, o| {
        qag(
            |x| p.f(x),
            c.a,
            c.b,
            Pair::Gk21,
            o,
            &mut Workspace::<_, 50>::new(),
        )
    });
    assert_eq!(report.rows, 58);
    assert_eq!(report.converged_rows, 28);
}

#[test]
fn input_rules_and_subdivision_limit() {
    let mut work = Workspace::<f64, 4>::new();
    let options = Options::default();
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for (a, b) in [(bad, 1.0), (0.0, bad)] {
            assert!(matches!(
                qag(
                    |_| panic!("invalid limits called f"),
                    a,
                    b,
                    Pair::Gk21,
                    &options,
                    &mut work
                ),
                Err(Error::InvalidInput { .. })
            ));
        }
    }
    let zero = qag(
        |_| panic!("empty interval called f"),
        1.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut work,
    )
    .unwrap();
    assert_eq!(
        (zero.value, zero.abserr, zero.evaluations, zero.steps),
        (0.0, 0.0, 0, 0)
    );
    assert_eq!(zero.status, Status::Converged);
    assert!(work.is_empty());
    assert!(matches!(
        qag(
            |x| if x == 0.5 { f64::NAN } else { x },
            0.0,
            1.0,
            Pair::Gk21,
            &options,
            &mut work
        ),
        Err(Error::NonFiniteValue { .. })
    ));
    let mut invalid = options;
    invalid.epsabs = -1.0;
    assert_eq!(
        qag(
            |_| panic!("invalid options called f"),
            0.0,
            1.0,
            Pair::Gk21,
            &invalid,
            &mut work
        ),
        invalid.validate().map(|()| unreachable!())
    );
    let r = qag(
        |x| libm::pow(x, -0.9),
        0.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut work,
    )
    .unwrap();
    assert_eq!(r.status, Status::SubdivisionLimit);
    assert_eq!(work.len(), 4);
}
