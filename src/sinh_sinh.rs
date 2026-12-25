//! Double exponential integration over the whole real line.

use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Status};

/// Computes the area under a curve that goes on for ever on both sides.
/// Use it for a bell curve over all numbers.
///
/// Integrates over the real line using the sinh-sinh substitution.
///
/// Successive trapezoid levels halve the step and evaluate only new nodes.
/// The error estimate is the difference of successive levels.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/sinh_sinh.yaml` for source/read status.
/// The pi constant is converted from `f64` to `T`; node transforms then use `T`.
///
/// Use this for convergent whole-line integrals; use [`crate::exp_sinh()`] for
/// one infinite tail or [`crate::qagi()`] for adaptive bisection and extrapolation.
/// `f` must return finite values at sampled real arguments, including zero.
/// The integral and `epsabs` have units of `f(x)` times `x`; `epsrel` is unitless.
/// Use [`Options::validate`] for tolerance ranges and a positive evaluation budget.
/// There are no limit arguments. A nonconverged `Ok` result is a best available value,
/// so check the status before accepting it.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid options (negative or non-finite tolerances,
/// a relative-only tolerance below the [`Options::validate`] floor, or a zero budget).
/// [`Error::NonFiniteValue`] if `f` returns NaN or infinity at an evaluated point.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{sinh_sinh, Options};
/// let result = sinh_sinh(|x: f64| libm::exp(-x * x), &Options::default())?;
/// assert!(result.is_converged());
/// let expected = libm::sqrt(core::f64::consts::PI);
/// assert!((result.value - expected).abs() <= Options::<f64>::default().tolerance(expected));
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
///
/// # How it fits
/// The method is the double exponential rule ([tanh-sinh family](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature)): a change of variable that puts both ends far away, then a trapezoid sum.
/// Use [`exp_sinh`](fn@crate::exp_sinh) when only one end is infinite. Use [`qagi`](fn@crate::qagi) for adaptive splitting.
///
/// # See also
///
/// [`crate::exp_sinh()`] handles a half-line; [`crate::qagi()`] also accepts reversed infinite limits.
///
/// # References
///
/// - Method: `docs/methods/sinh_sinh.md#sinh_sinh`.
/// - Takahasi 1973, Double Exponential Formulas for Numerical Integration (algorithm; locator: missing; read: none).
/// - SciPy developers, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (see-also; locator: missing; read: none).
/// - Source gap: only a paper that nobody read; derivation is not written.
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
