//! Tests that kill the mutants of `src/kronrod.rs` and `src/qagi.rs` the older tests missed.
//! The equivalent mutants are listed in `docs/mutants/8-kronrod-qagi.md`.

use ricemath_quad::{Options, Pair, Workspace, gauss_kronrod, qagi};

/// Kills `kronrod.rs` `apply`: `resasc != 0 && abserr != 0` to `||`.
///
/// A constant integrand makes every deviation from the mean zero, so `resasc` is exactly 0,
/// while the Gauss and Kronrod weight sums differ by rounding, so the raw error is not 0.
/// With `||` the rescale runs and gives `0 * min(1, inf) = 0`. The value is subnormal, so the
/// `50 * eps * resabs` floor (only above `MIN_POSITIVE / (50 * eps)`) does not hide the change.
#[test]
fn constant_subnormal_integrand_keeps_a_nonzero_error_with_zero_resasc() {
    let c = 1e-310_f64;
    let r = gauss_kronrod(|_x: f64| c, -1.0, 1.0, Pair::Gk21).unwrap();
    assert_eq!(r.evaluations, 21);
    assert_eq!(r.resasc.to_bits(), 0.0_f64.to_bits());
    assert!(r.resabs > 0.0 && r.resabs < f64::MIN_POSITIVE / (50.0 * f64::EPSILON));
    assert!(r.abserr > 0.0, "abserr {:e}", r.abserr);
    assert!(r.abserr.is_finite());
}

/// Same fact for a large constant: there the floor hides the mutant, so the error equals
/// exactly the floor term in both codes; this pins the floor path next to the case above.
#[test]
fn constant_integrand_error_is_the_roundoff_floor() {
    let r = gauss_kronrod(|_x: f64| 1.0, -1.0, 1.0, Pair::Gk21).unwrap();
    assert_eq!(r.resasc, 0.0);
    assert_eq!(r.resabs, 2.0);
    assert_eq!(r.abserr, 50.0 * f64::EPSILON * 2.0);
}

/// `qagi.rs` `qagi`: `b < a` to `b <= a` is equivalent (equal limits return
/// `InvalidInput` before the line). This test pins both sides of that guard.
#[test]
fn qagi_equal_limits_are_invalid_and_reversed_limits_negate() {
    let opts = Options::<f64>::default();
    let mut w = Workspace::<f64, 50>::new();
    assert!(
        qagi(
            |x: f64| libm::exp(-x),
            f64::INFINITY,
            f64::INFINITY,
            &opts,
            &mut w
        )
        .is_err()
    );
    let fwd = qagi(|x: f64| libm::exp(-x), 0.0, f64::INFINITY, &opts, &mut w).unwrap();
    let rev = qagi(|x: f64| libm::exp(-x), f64::INFINITY, 0.0, &opts, &mut w).unwrap();
    assert_eq!(rev.value.to_bits(), (-fwd.value).to_bits());
}
