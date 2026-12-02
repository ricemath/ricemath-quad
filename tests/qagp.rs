//! Independent oracle replay and partition contracts for QAGP.
use ricemath_quad::{Error, Float, Options, Status, Workspace, qags::{qagp, qags}};

#[test]
fn break_point_partition() -> Result<(), Error<f64>> {
    let r = qagp(|x: f64| (x - 0.25).abs(), 0.0, 1.0, &[0.25],
        &Options::default(), &mut Workspace::<_, 50>::new())?;
    assert!(r.is_converged());
    assert!((r.value - 0.3125).abs() < 1e-12);
    assert_eq!(r.evaluations, 42);
    Ok(())
}
