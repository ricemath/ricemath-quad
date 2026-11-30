//! Double exponential integration over a half-infinite range.

use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Status};

/// Integrates over exactly one infinite limit using the exp-sinh substitution.
///
/// Successive trapezoid levels halve the step and evaluate only new nodes.
/// The error estimate is the difference of successive levels.
///
/// # Errors
/// Returns an error for invalid options or limits, or a non-finite integrand value.
///
/// # Example
/// ```
/// use ricemath_quad::{exp_sinh::exp_sinh, Options};
/// let result = exp_sinh(|x: f64| libm::exp(-x), 0.0, f64::INFINITY, &Options::default())?;
/// assert!(result.is_converged());
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
pub fn exp_sinh<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    if a.is_nan() || b.is_nan() || a.is_finite() == b.is_finite() {
        return Err(Error::InvalidInput {
            reason: "exactly one limit must be infinite",
        });
    }
    let sign = if b < a { -T::ONE } else { T::ONE };
    let endpoint = if a.is_finite() { a } else { b };
    let infinite = if a.is_finite() { b } else { a };
    let direction = if infinite > T::ZERO { T::ONE } else { -T::ONE };
    let half_pi = T::from_f64(core::f64::consts::FRAC_PI_2);
    let mut result = Integral {
        value: T::ZERO,
        abserr: T::MAX,
        evaluations: 0,
        steps: 0,
        status: Status::EvaluationLimit,
    };
    let mut h = T::ONE;
    loop {
        let mut sum = if result.steps == 0 {
            T::ZERO
        } else {
            result.value * T::HALF
        };
        sum *= sign;
        if result.steps == 0 {
            sum = half_pi * eval(&mut f, endpoint + direction)?;
            result.evaluations += 1;
        }
        for side in [-T::ONE, T::ONE] {
            let mut i = 1_u32;
            loop {
                let t = side * T::from_u32(i) * h;
                let u = half_pi * t.sinh();
                let distance = u.exp();
                let x = endpoint + direction * distance;
                let weight = half_pi * t.cosh() * distance;
                if x == endpoint || !x.is_finite() || !weight.is_finite() {
                    break;
                }
                if result.evaluations == options.max_evaluations {
                    return Ok(result);
                }
                let term = weight * eval(&mut f, x)?;
                result.evaluations += 1;
                sum += h * term;
                if term.abs() <= T::EPSILON * (sum / h).abs() {
                    break;
                }
                i += if result.steps == 0 { 1 } else { 2 };
            }
        }
        let value = sign * sum;
        let abserr = if result.steps == 0 {
            T::MAX
        } else {
            (value - result.value).abs()
        };
        result.value = value;
        result.abserr = abserr;
        result.steps += 1;
        if abserr <= options.tolerance(value) {
            result.status = Status::Converged;
            return Ok(result);
        }
        h *= T::HALF;
    }
}
