//! Double exponential integration over the whole real line.

use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Status};

/// Integrates over the real line using the sinh-sinh substitution.
///
/// Successive trapezoid levels halve the step and evaluate only new nodes.
/// The error estimate is the difference of successive levels.
///
/// # Errors
/// Returns an error for invalid options or limits, or a non-finite integrand value.
/// These are [`Error::InvalidInput`] and [`Error::NonFiniteValue`], respectively.
///
/// # Example
/// ```
/// use ricemath_quad::{sinh_sinh::sinh_sinh, Options};
/// let result = sinh_sinh(|x: f64| libm::exp(-x * x), &Options::default())?;
/// assert!(result.is_converged());
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
pub fn sinh_sinh<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    let half_pi = T::from_f64(core::f64::consts::FRAC_PI_2);
    let node = |t: T| {
        let u = half_pi * t.sinh();
        let x = u.sinh();
        let weight = half_pi * t.cosh() * u.cosh();
        if !x.is_finite() || !weight.is_finite() {
            return None;
        }
        Some((x, weight))
    };
    let mut result = Integral {
        value: T::ZERO,
        abserr: T::MAX,
        evaluations: 0,
        steps: 0,
        status: Status::EvaluationLimit,
    };
    let mut h = T::ONE;
    loop {
        // Count every representable new node before starting a level. Tail stopping
        // can reduce this bound, but cannot make the level exceed the budget.
        let stride = if result.steps == 0 { 1 } else { 2 };
        let mut needed = u32::from(result.steps == 0 && node(T::ZERO).is_some());
        for side in [-T::ONE, T::ONE] {
            let mut i = 1_u32;
            while node(side * T::from_u32(i) * h).is_some() {
                if needed >= options.max_evaluations - result.evaluations {
                    return Ok(result);
                }
                needed += 1;
                i += stride;
            }
        }
        if needed > options.max_evaluations - result.evaluations {
            return Ok(result);
        }
        let mut sum = if result.steps == 0 {
            T::ZERO
        } else {
            result.value * T::HALF
        };
        if result.steps == 0 {
            if let Some((x, weight)) = node(T::ZERO) {
                sum = weight * eval(&mut f, x)?;
                result.evaluations += 1;
            }
        }
        for side in [-T::ONE, T::ONE] {
            let mut i = 1_u32;
            loop {
                let t = side * T::from_u32(i) * h;
                let Some((x, weight)) = node(t) else { break };
                let term = weight * eval(&mut f, x)?;
                result.evaluations += 1;
                sum += h * term;
                if !sum.is_finite() {
                    result.status = Status::BadIntegrand;
                    return Ok(result);
                }
                if term.abs() <= T::EPSILON * (sum / h).abs() {
                    break;
                }
                i += stride;
            }
        }
        let value = sum;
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
