//! Public QAGS tolerance-boundary regression tests.
use ricemath_quad::{Options, Status, Workspace, qags};

#[test]
fn initial_error_equal_to_tolerance_needs_no_bisection() {
    // Given a constant, its exact integral is one and the first rule gives its error floor.
    let initial = qags(
        |_: f64| 1.0,
        0.0,
        1.0,
        &Options::default(),
        &mut Workspace::<_, 8>::new(),
    )
    .unwrap();
    let mut options = Options::default();
    options.epsabs = initial.abserr;
    options.epsrel = 0.0;
    // When the tolerance is exactly that error, then the initial rule suffices.
    let result = qags(
        |_: f64| 1.0,
        0.0,
        1.0,
        &options,
        &mut Workspace::<_, 8>::new(),
    )
    .unwrap();
    assert_eq!(result.value.to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        (result.value.to_bits(), result.abserr.to_bits()),
        (initial.value.to_bits(), initial.abserr.to_bits())
    );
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
            let result = ricemath_quad::qags::qagp(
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
                Err(ricemath_quad::Error::InvalidInput { reason: "points" })
            ));
            assert_eq!(calls, 0);
        }
    }
}
