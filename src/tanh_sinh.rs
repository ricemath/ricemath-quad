//! Tanh-sinh (double exponential) integration over a finite range.

use crate::outcome::{check_finite_limits, eval};
use crate::{Error, Float, Integral, Options, Status};

/// Integrates `f` using `x = c + h tanh(pi/2 sinh(t))`.
///
/// The trapezoid step starts at one and halves at each level, reusing the
/// previous sum. Nodes are computed from their distance to the nearer limit;
/// neither endpoint is evaluated. The tails stop when the distance vanishes
/// or the weight falls below the smallest normal value of `T`.
///
/// Successive level differences estimate the absolute error. The result has
/// status [`Status::Converged`] when this meets `options.tolerance(value)`, or
/// [`Status::EvaluationLimit`] with the last completed level if the next level
/// would exceed the evaluation budget. `steps` counts completed levels.
/// Reversed limits negate the value.
///
/// # Errors
///
/// Returns the validation error for invalid options or nonfinite limits, and
/// [`Error::NonFiniteValue`] if an integrand value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{Options, tanh_sinh::tanh_sinh};
/// let result = tanh_sinh(|x: f64| x * x, 0.0, 1.0, &Options::default()).unwrap();
/// assert!(result.is_converged());
/// assert!((result.value - 1.0 / 3.0).abs() < 1e-8);
/// ```
pub fn tanh_sinh<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    check_finite_limits(a, b)?;
    let mut result = Integral {
        value: T::ZERO,
        abserr: T::MAX,
        evaluations: 0,
        steps: 0,
        status: Status::EvaluationLimit,
    };
    if a == b {
        result.abserr = T::ZERO;
        result.status = Status::Converged;
        return Ok(result);
    }
    let (lo, hi, sign) = if a < b {
        (a, b, T::ONE)
    } else {
        (b, a, -T::ONE)
    };
    let half = hi * T::HALF - lo * T::HALF;
    let center = lo * T::HALF + hi * T::HALF;
    let pi = T::from_f64(core::f64::consts::PI);
    let mut step = T::ONE;
    loop {
        let first = result.steps == 0;
        let stride = if first { 1 } else { 2 };
        // Count the entire level before calling f, so a budget stop always
        // returns a completed level without spending calls on a partial sum.
        let mut needed = u32::from(first && center > lo && center < hi);
        let mut j = 1;
        while let Some((left, right, _)) = node(lo, hi, half, pi, T::from_u32(j) * step) {
            needed += u32::from(left > lo && left < hi);
            needed += u32::from(right > lo && right < hi);
            if needed > options.max_evaluations - result.evaluations {
                return Ok(result);
            }
            j += stride;
        }
        if needed > options.max_evaluations - result.evaluations {
            return Ok(result);
        }
        let mut sum = T::ZERO;
        if first && center > lo && center < hi {
            sum = eval(&mut f, center)? * half * (pi * T::HALF);
        }
        let mut j = 1;
        while let Some((left, right, weight)) = node(lo, hi, half, pi, T::from_u32(j) * step) {
            if left > lo && left < hi {
                sum += eval(&mut f, left)? * weight;
            }
            if right > lo && right < hi {
                sum += eval(&mut f, right)? * weight;
            }
            j += stride;
        }
        let value = if first {
            sum
        } else {
            result.value * sign * T::HALF + step * sum
        };
        let abserr = if first {
            T::MAX
        } else {
            (value * sign - result.value).abs()
        };
        result.value = value * sign;
        result.abserr = abserr;
        result.evaluations += needed;
        result.steps += 1;
        if !first && abserr <= options.tolerance(result.value) {
            result.status = Status::Converged;
            return Ok(result);
        }
        step *= T::HALF;
    }
}

// Use exp(-2u) to avoid the overflow in exp(u) * cosh(u).
fn node<T: Float>(lo: T, hi: T, half: T, pi: T, t: T) -> Option<(T, T, T)> {
    let q = (-pi * t.sinh()).exp();
    let denominator = T::ONE + q;
    let distance = half * ((q + q) / denominator);
    let weight = half * ((pi + pi) * t.cosh() * q / (denominator * denominator));
    if distance == T::ZERO || weight < T::MIN_POSITIVE {
        None
    } else {
        Some((lo + distance, hi - distance, weight))
    }
}
