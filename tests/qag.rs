#![expect(
    clippy::float_cmp,
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! QAG replay routes and input, workspace and budget checks.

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

#[test]
fn evaluation_budgets_and_pairs() {
    for pair in Pair::ALL {
        let points = pair.kronrod_points();
        for budget in [points - 1, points, 3 * points - 1, 3 * points] {
            let mut options = Options::<f64>::default();
            options.max_evaluations = budget;
            let mut work = Workspace::<_, 50>::new();
            let mut calls = 0;
            let r = qag(
                |x| {
                    calls += 1;
                    libm::pow(x, -0.9)
                },
                0.0,
                1.0,
                pair,
                &options,
                &mut work,
            )
            .unwrap();
            let expected = if budget < points {
                0
            } else if budget < 3 * points {
                points
            } else {
                3 * points
            };
            assert_eq!(r.evaluations, expected);
            assert_eq!(calls, expected);
            assert_eq!(r.status, Status::EvaluationLimit);
            assert_eq!(r.steps as usize, work.len());
            if !work.is_empty() {
                assert_eq!((r.value, r.abserr), work.sums());
            }
        }
        let r = qag(
            |x: f64| x * x,
            0.0,
            1.0,
            pair,
            &Options::default(),
            &mut Workspace::<_, 50>::new(),
        )
        .unwrap();
        assert_eq!(r.status, Status::Converged);
        assert_eq!(r.evaluations, points);
        assert!((r.value - 1.0 / 3.0).abs() < 1e-14);
    }
}

#[test]
fn initial_roundoff_and_empty_workspace() {
    let mut options = Options::<f64>::default();
    options.epsabs = 1e-30;
    options.epsrel = 0.0;
    let mut work = Workspace::<_, 50>::new();
    let r = qag(|_| 1.0, 0.0, 1.0, Pair::Gk21, &options, &mut work).unwrap();
    assert_eq!(r.status, Status::Roundoff);
    assert_eq!(r.evaluations, 21);
    let r = qag(
        |_| panic!("empty workspace called f"),
        0.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut Workspace::<_, 0>::new(),
    )
    .unwrap();
    assert_eq!(r.status, Status::SubdivisionLimit);
    assert_eq!((r.evaluations, r.steps), (0, 0));
}
