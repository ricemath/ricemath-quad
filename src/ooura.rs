//! Double exponential rule for Fourier-type integrals over `[0, infinity)`.

use crate::outcome::eval;
use crate::{Error, Float, Integral, Options, Status};

/// Integrates `f(x) * sin(omega * x)` from 0 to infinity with the double exponential rule of
/// Ooura. Use it for a slowly decaying `f` such as `1 / x` or `1 / sqrt(x)`.
///
/// The substitution `x = M p(t)` with `M = pi / (omega h)` puts the nodes near the zeros of
/// the sine, so the terms of the trapezoid sum in `t` fall double exponentially. The step `h`
/// starts at 0.4 and halves; the error estimate is the difference of the last two levels.
///
/// # Usage
///
/// `f` has integrand units and `x` has coordinate units; `omega` is in radians per coordinate
/// unit and must be finite and above 0. The result and `epsabs` have units of `f` times
/// `x`; `epsrel` is unitless. `f` must be finite at every node, which are all above 0.
/// `f` must tend to 0 for large `x` so that the integral exists. Arithmetic is in `T`.
/// Each level calls `f` about 20 to 60 times; the levels do not share nodes. The work
/// memory is a few locals; there is no allocation and no workspace argument.
/// There is no `_u` (uncertainty) variant: the error estimate is the level difference,
/// which is not a first-order propagation rule.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an `omega` that is not finite or not above 0, and for invalid
/// options. [`Error::NonFiniteValue`] if `f` returns NaN or infinity.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{ooura::ooura_sin, Options};
/// // The integral of sin(x) / x from 0 to infinity is pi / 2.
/// let r = ooura_sin(|x: f64| 1.0 / x, 1.0, &Options::default())?;
/// assert!(r.is_converged());
/// assert!((r.value - core::f64::consts::FRAC_PI_2).abs() < 1e-7);
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
///
/// # How it fits
/// Use [`ooura_cos`] for the cosine weight, [`crate::filon::filon_sin()`] on a finite range and
/// [`crate::qagi()`] for non-oscillating integrands.
///
/// # See also
///
/// [`ooura_cos`] is the cosine weight; [`crate::filon::filon_sin()`] is the finite-range rule.
///
/// # References
///
/// - Method: `docs/methods/ooura.md#ooura_sin`.
/// - Ooura 2005, A Double Exponential Formula for the Fourier Transforms (formula; locator: equations 2.2 and 2.5; read: direct).
pub fn ooura_sin<T: Float, F: FnMut(T) -> T>(
    f: F,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    ooura(f, omega, options, false)
}

/// Integrates `f(x) * cos(omega * x)` from 0 to infinity with the double exponential rule of
/// Ooura. The nodes are the points `t = (n + 1/2) h`.
///
/// # Usage
///
/// Same units, valid range and error estimate as [`ooura_sin`].
///
/// # Errors
///
/// As [`ooura_sin`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::{ooura::ooura_cos, Options};
/// // The integral of cos(x) / (1 + x^2) from 0 to infinity is pi / (2 e).
/// let r = ooura_cos(|x: f64| 1.0 / (1.0 + x * x), 1.0, &Options::default())?;
/// let exact = core::f64::consts::FRAC_PI_2 / core::f64::consts::E;
/// assert!((r.value - exact).abs() < 1e-7);
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
///
/// # How it fits
/// See [`ooura_sin`].
///
/// # See also
///
/// [`ooura_sin`] is the sine weight; [`crate::filon::filon_cos()`] is the finite-range rule.
///
/// # References
///
/// - Method: `docs/methods/ooura.md#ooura_cos`.
/// - Ooura 2005, A Double Exponential Formula for the Fourier Transforms (formula; locator: equations 2.2 and 2.5; read: direct).
pub fn ooura_cos<T: Float, F: FnMut(T) -> T>(
    f: F,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    ooura(f, omega, options, true)
}

/// The map `p(t)` and its derivative for `t != 0`; `None` when the map under- or overflows.
fn map<T: Float>(t: T, a: T, b: T) -> Option<(T, T, T)> {
    let two = T::from_u32(2);
    // q(t) = 2t + a (1 - e^-t) + b (e^t - 1); expm1 avoids the loss close to t = 0.
    let q = two * t - a * (-t).exp_m1() + b * t.exp_m1();
    let e = -(-q).exp_m1();
    let cap = T::MAX.sqrt().sqrt();
    if !q.is_finite() || !e.is_finite() || e.abs() > cap || e == T::ZERO {
        return None;
    }
    let dq = two + a * (-t).exp() + b * t.exp();
    let p = t / e;
    let dp = (e - t * (T::ONE - e) * dq) / (e * e);
    (p.is_finite() && dp.is_finite()).then_some((p, dp, q))
}

fn ooura<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    omega: T,
    options: &Options<T>,
    cosine: bool,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    if !omega.is_finite() || omega <= T::ZERO {
        return Err(Error::InvalidInput {
            reason: "omega must be finite and above 0",
        });
    }
    let mut result = Integral {
        value: T::ZERO,
        abserr: T::MAX,
        evaluations: 0,
        steps: 0,
        status: Status::EvaluationLimit,
    };
    let mut h = T::from_f64(0.4);
    loop {
        let (sum, used, hit_limit) = level(&mut f, omega, options, cosine, h, result.evaluations)?;
        result.evaluations += used;
        if hit_limit {
            return Ok(result);
        }
        let value = sum * T::from_f64(core::f64::consts::PI) / omega;
        if !value.is_finite() {
            result.status = Status::BadIntegrand;
            return Ok(result);
        }
        result.abserr = if result.steps == 0 {
            T::MAX
        } else {
            (value - result.value).abs()
        };
        result.value = value;
        result.steps += 1;
        if result.abserr <= options.tolerance(value) {
            result.status = Status::Converged;
            return Ok(result);
        }
        if result.steps >= 8 {
            result.status = Status::NoConvergence;
            return Ok(result);
        }
        h *= T::HALF;
    }
}

/// One level with step `h`: the plain sum of the terms, the calls made, and whether the
/// evaluation budget stopped it. The integral is the sum times `M h = pi / omega`.
fn level<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    omega: T,
    options: &Options<T>,
    cosine: bool,
    h: T,
    before: u32,
) -> Result<(T, u32, bool), Error<T>> {
    let pi = T::from_f64(core::f64::consts::PI);
    let b = T::from_f64(0.25);
    let two = T::from_u32(2);
    let q_max = T::from_f64(0.7) * T::from_u32(T::MANTISSA_DIGITS) + T::from_u32(3);
    let shift = if cosine { T::HALF } else { T::ZERO };
    let wh = omega * h;
    let m = pi / wh;
    let a = b / (T::ONE + (T::ONE + m).ln() / (T::from_u32(4) * wh)).sqrt();
    let c0 = two + a + b;
    let mut sum = T::ZERO;
    let mut used = 0_u32;
    for side in [1_i32, -1] {
        let mut n = if side > 0 { 0_i32 } else { -1 };
        let mut small = 0;
        loop {
            let count = T::from_u32(n.unsigned_abs());
            let t = (if n < 0 { -count } else { count } + shift) * h;
            let node = if t == T::ZERO {
                // limits at t = 0: p = 1 / c0, p' = (c0^2 - (b - a)) / (2 c0^2)
                Some((T::ONE / c0, (c0 * c0 - (b - a)) / (two * c0 * c0), T::ZERO))
            } else {
                map(t, a, b)
            };
            let Some((p, dp, q)) = node else { break };
            if side > 0 && q > q_max {
                break;
            }
            if before + used >= options.max_evaluations {
                return Ok((sum, used, true));
            }
            let x = m * p;
            let arg = omega * x;
            let w = if cosine { arg.cos() } else { arg.sin() };
            let term = eval(f, x)? * w * dp;
            used += 1;
            sum += term;
            if term.abs() <= T::EPSILON * sum.abs() {
                small += 1;
                if small >= 2 {
                    break;
                }
            } else {
                small = 0;
            }
            n += side;
        }
    }
    Ok((sum, used, false))
}
