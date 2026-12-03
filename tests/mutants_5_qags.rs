//! Public QAGS tolerance-boundary regression tests.
use ricemath_quad::{Error, Options, Status, Workspace, qags, qags::qagp};

#[test]
fn initial_error_equal_to_tolerance_needs_no_bisection() {
    // Given a constant with exact integral one, equality with its error needs no split.
    let integrate = |options| {
        qags(
            |_: f64| 1.0,
            0.0,
            1.0,
            options,
            &mut Workspace::<_, 8>::new(),
        )
        .unwrap()
    };
    let initial = integrate(&Options::default());
    let mut options = Options::default();
    options.epsabs = initial.abserr;
    options.epsrel = 0.0;
    let result = integrate(&options);
    assert_eq!(result.value.to_bits(), 1.0_f64.to_bits());
    assert_eq!(result.abserr.to_bits(), initial.abserr.to_bits());
    assert_eq!(
        (result.status, result.evaluations, result.steps),
        (Status::Converged, 21, 1)
    );
}

#[test]
fn break_points_reject_endpoints_duplicates_and_wrong_order_before_evaluation() {
    // Given invalid break points in either direction, when QAGP runs, then no rule runs.
    for (a, b) in [(0.0_f64, 1.0), (1.0, 0.0)] {
        let mid = 0.5;
        for points in [
            [a, mid],
            [mid, b],
            [mid, mid],
            [mid, a],
            [b, mid],
            [a - 2.0, b + 2.0],
        ] {
            let mut calls = 0;
            let result = qagp(
                |_| {
                    calls += 1;
                    1.0
                },
                a,
                b,
                &points,
                &Options::default(),
                &mut Workspace::<_, 8>::new(),
            );
            assert!(matches!(
                result,
                Err(Error::InvalidInput { reason: "points" })
            ));
            assert_eq!(calls, 0);
        }
    }
}

#[test]
fn cancelling_endpoint_singularities_are_not_divergent() {
    // Given antisymmetric endpoint singularities, when QAGP extrapolates, then the integral is zero.
    let result = qagp(
        |x: f64| 1.0 / libm::sqrt(x) - 1.0 / libm::sqrt(1.0 - x),
        0.0,
        1.0,
        &[0.5],
        &Options::default(),
        &mut Workspace::<_, 50>::new(),
    )
    .unwrap();
    assert_eq!(result.status, Status::Converged);
    assert!(result.value.abs() <= result.abserr);
    assert_eq!(result.evaluations, 21 * (2 * result.steps - 2));
}

#[test]
fn saturated_pieces_share_priority_and_smooth_pieces_keep_their_error() {
    // Given saturated pieces, when splitting, then ties preserve the first piece's priority.
    for (right_step, budget, steps) in [(false, 126, 4), (true, 84, 3)] {
        let mut options = Options::default();
        options.max_evaluations = budget;
        let mut right_calls = 0;
        let result = qagp(
            |x: f64| {
                let high = if x >= 0.5 {
                    right_calls += 1;
                    !right_step || x >= 0.75
                } else {
                    x >= 0.125
                };
                f64::from(u8::from(high))
            },
            0.0,
            1.0,
            &[0.5],
            &options,
            &mut Workspace::<_, 4>::new(),
        )
        .unwrap();
        assert_eq!(
            (result.evaluations, result.steps, right_calls),
            (budget, steps, 21)
        );
    }
}

#[test]
fn break_point_roundoff_distinguishes_tolerance_equality() {
    // Given a constant, when error equals tolerance, then roundoff must not override convergence.
    let integrate = |options| {
        qagp(
            |_: f64| 1.0,
            0.0,
            1.0,
            &[0.5],
            options,
            &mut Workspace::<_, 8>::new(),
        )
        .unwrap()
    };
    let initial = integrate(&Options::default());
    for (epsabs, status) in [
        (f64::EPSILON, Status::Roundoff),
        (initial.abserr, Status::Converged),
    ] {
        let mut options = Options::default();
        options.epsabs = epsabs;
        options.epsrel = 0.0;
        let result = integrate(&options);
        assert_eq!(
            (result.status, result.evaluations, result.steps),
            (status, 42, 2)
        );
    }
}
