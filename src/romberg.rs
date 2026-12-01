#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Romberg integration: the trapezoid rule with Richardson extrapolation.
//!
//! Method: the trapezoid rule with `2^k` intervals, `k = 0, 1, ...` (each level adds the new
//! midpoints), and the Richardson table `R(k, j) = R(k, j-1) + (R(k, j-1) - R(k-1, j-1)) / (4^j - 1)`
//! in a fixed array of at most 20 levels (no allocation). The error estimate is
//! `|R(k, k) - R(k-1, k-1)|`; stop with `Converged` when it meets `options.tolerance(value)` at
//! level 5 or later. `steps` is the number of levels. The limits are evaluated: finite limits only.
//!
//! Source: the classical method; no source text was read (`read: none`). Route X of the
//! fixtures: `scipy.integrate.quad` (a different method).

use crate::outcome::{check_finite_limits, eval};
use crate::{Error, Float, Integral, Options, Status};

/// Integrates a finite interval using at most 20 Romberg levels.
///
/// # Usage
///
/// Use this for a smooth function with finite endpoint values; use
/// [`crate::tanh_sinh()`] for integrable endpoint singularities.
/// `a` and `b` must be finite and in the argument units of `f`; endpoints are evaluated.
/// The integral and `epsabs` have units of `f(x)` times `x`; `epsrel` is unitless.
/// Use [`Options::validate`] for tolerance ranges and a positive evaluation budget.
/// Reversed limits negate the result; equal limits give zero without evaluating `f`.
/// Check the status: the evaluation budget or the 20-level cap may stop convergence.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid options (negative or non-finite tolerances,
/// a relative-only tolerance below the [`Options::validate`] floor, or a zero budget);
/// also for NaN or infinite limits.
/// [`Error::NonFiniteValue`] if `f` returns NaN or infinity at an evaluated point.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{romberg, Options};
/// let r = romberg(|x: f64| x * x, 0.0, 1.0, &Options::default()).unwrap();
/// assert!((r.value - 1.0 / 3.0).abs() <= Options::<f64>::default().tolerance(r.value));
/// ```
///
/// # See also
///
/// [`crate::adaptive_simpson()`] refines locally; [`crate::tanh_sinh()`] skips endpoints.
pub fn romberg<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    check_finite_limits(a, b)?;
    let mut result = Integral {
        value: T::ZERO,
        abserr: T::ZERO,
        evaluations: 0,
        steps: 0,
        status: Status::Converged,
    };
    if a == b {
        return Ok(result);
    }
    result.abserr = T::MAX;
    result.status = Status::EvaluationLimit;
    if options.max_evaluations < 2 {
        return Ok(result);
    }
    let mut table = [T::ZERO; 20];
    let width = b - a;
    table[0] = width * T::HALF * (eval(&mut f, a)? + eval(&mut f, b)?);
    result.value = table[0];
    result.evaluations = 2;
    result.steps = 1;
    for k in 1..20 {
        let new_points = 1_u32 << (k - 1);
        if new_points > options.max_evaluations - result.evaluations {
            return Ok(result);
        }
        let h = width / T::from_u32(1_u32 << k);
        let mut sum = T::ZERO;
        for i in 0..new_points {
            sum += eval(&mut f, a + T::from_u32(2 * i + 1) * h)?;
        }
        let mut previous = table[0];
        table[0] = T::HALF * table[0] + h * sum;
        let mut power = T::ONE;
        for j in 1..=k {
            power *= T::from_u32(4);
            let old = table[j];
            table[j] = table[j - 1] + (table[j - 1] - previous) / (power - T::ONE);
            previous = old;
        }
        result.abserr = (table[k] - result.value).abs();
        result.value = table[k];
        result.evaluations += new_points;
        result.steps += 1;
        if k >= 5 && result.abserr <= options.tolerance(result.value) {
            result.status = Status::Converged;
            return Ok(result);
        }
    }
    result.status = Status::NoConvergence;
    Ok(result)
}
