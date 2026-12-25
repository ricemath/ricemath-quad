//! Double exponential integration over a half-infinite range.

use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Status};

/// Computes the area under a curve that goes on for ever on one side only.
/// Use it for a tail such as the area from 0 to infinity.
///
/// Integrates over exactly one infinite limit using the exp-sinh substitution.
///
/// Successive trapezoid levels halve the step and evaluate only new nodes.
/// The error estimate is the difference of successive levels.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/exp_sinh.yaml` for source/read status.
/// The pi constant is converted from `f64` to `T`; node transforms then use `T`.
/// For `[a, +inf)` or `(-inf, b]`; use [`sinh_sinh`](fn@crate::sinh_sinh) when both limits are
/// infinite and [`tanh_sinh`](fn@crate::tanh_sinh) when both are finite.
/// Exactly one limit is infinite; the other is finite, in the units of `x`. `b < a` negates.
/// The value, `abserr` and `epsabs` have integrand units times coordinate units;
/// `epsrel` is dimensionless.
/// For `f32` keep the `f32` default tolerances of [`Options`]; `f64` ones are out of reach.
/// `f` must stay finite far out (watch for `inf / inf` forms). Check `status`: `Ok` can
/// carry `EvaluationLimit` or `BadIntegrand`.
///
/// # Errors
/// - [`Error::InvalidInput`]: invalid `options` (see [`Options::validate`]), a NaN limit,
///   or not exactly one infinite limit.
/// - [`Error::NonFiniteValue`]: `f` returned NaN or an infinite value.
///
/// # Examples
/// ```
/// use ricemath_quad::{exp_sinh, Options};
/// let result = exp_sinh(|x: f64| (-x).exp(), 0.0, f64::INFINITY, &Options::default())?;
/// assert!(result.is_converged());
/// assert!((result.value - 1.0).abs() < 1e-7);
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
///
/// # How it fits
/// The method is the double exponential rule ([tanh-sinh family](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature)): a change of variable that puts the infinite end far away, then a trapezoid sum.
/// Use [`sinh_sinh`](fn@crate::sinh_sinh) when both ends are infinite, [`tanh_sinh`](fn@crate::tanh_sinh) when both are finite, and [`qagi`](fn@crate::qagi) for adaptive splitting.
///
/// # See also
/// - [`qagi`](fn@crate::qagi): adaptive Gauss-Kronrod on infinite ranges.
/// - [`sinh_sinh`](fn@crate::sinh_sinh): the whole real line.
/// - [`tanh_sinh`](fn@crate::tanh_sinh): the finite-interval double exponential rule.
///
/// # References
///
/// - Method: `docs/methods/exp_sinh.md#exp_sinh`.
/// - Takahasi 1973, Double Exponential Formulas for Numerical Integration (algorithm; locator: missing; read: none).
/// - SciPy developers, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (see-also; locator: missing; read: none).
/// - Source gap: only a paper that nobody read; derivation is not written.
pub fn exp_sinh<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    check_one_infinite(a, b)?;
    let sign = if b < a { -T::ONE } else { T::ONE };
    let endpoint = if a.is_finite() { a } else { b };
    let infinite = if a.is_finite() { b } else { a };
    let direction = if infinite > T::ZERO { T::ONE } else { -T::ONE };
    let half_pi = T::from_f64(core::f64::consts::FRAC_PI_2);
    let node = |t: T| {
        let u = half_pi * t.sinh();
        let distance = u.exp();
        let x = endpoint + direction * distance;
        let weight = half_pi * t.cosh() * distance;
        if x == endpoint || !x.is_finite() || !weight.is_finite() {
            return None;
        }
        Some((x, weight))
    };
    let mut result = Integral {
        abserr: T::MAX,
        status: Status::EvaluationLimit,
        ..blank()
    };
    let mut h = T::ONE;
    loop {
        // Count every representable new node before starting a level. Tail stopping
        // can reduce this bound, but cannot make the level exceed the budget.
        let stride = if result.steps == 0 { 1 } else { 2 };
        let Some(_) = count_nodes(
            &node,
            h,
            (stride, result.steps == 0),
            options.max_evaluations - result.evaluations,
        ) else {
            return Ok(result);
        };
        let mut sum = sign
            * if result.steps == 0 {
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

/// The result with no value and no work done.
fn blank<T: Float>() -> Integral<T> {
    Integral {
        value: T::ZERO,
        abserr: T::ZERO,
        evaluations: 0,
        steps: 0,
        status: Status::Converged,
    }
}

/// Counts the new nodes of a level; `None` when the count reaches `budget` while counting.
fn count_nodes<T: Float>(
    node: &impl Fn(T) -> Option<(T, T)>,
    h: T,
    (stride, first): (u32, bool),
    budget: u32,
) -> Option<u32> {
    let mut needed = u32::from(first && node(T::ZERO).is_some());
    for side in [-T::ONE, T::ONE] {
        let mut i = 1_u32;
        while node(side * T::from_u32(i) * h).is_some() {
            if needed >= budget {
                return None;
            }
            needed += 1;
            i += stride;
        }
    }
    (needed <= budget).then_some(needed)
}

/// Rejects limits unless exactly one of them is infinite.
fn check_one_infinite<T: Float>(a: T, b: T) -> Result<(), Error<T>> {
    if a.is_nan() || b.is_nan() || a.is_finite() == b.is_finite() {
        return Err(Error::InvalidInput {
            reason: "exactly one limit must be infinite",
        });
    }
    Ok(())
}
