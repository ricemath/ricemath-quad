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
