//! Adaptive Filon-type rule for `f(x) sin(omega x)` and `f(x) cos(omega x)` on a finite range.

use crate::outcome::{check_finite_limits, eval};
use crate::{Error, Float, Integral, Options, Status};

const DEPTH: usize = 64;

/// Integrates `f(x) * sin(omega * x)` over `[a, b]` with an adaptive Filon-type rule.
///
/// On each panel `f` is replaced by the degree 4 polynomial through five Chebyshev-Lobatto
/// nodes, and the weight is integrated exactly: the moments of `x^k sin` and `x^k cos` on
/// `[-1, 1]` come from a Taylor series when `|omega| * half-length < 4` and from the upward
/// recurrence of integration by parts otherwise. Both ranges are stable, so the rule works for
/// small and large `omega * (b - a)`. A panel is split in two when the whole-panel and the
/// two-half estimates differ by more than its share of the tolerance.
///
/// # Usage
///
/// `a`, `b` are in coordinate units, `omega` in radians per coordinate unit; the result and
/// `epsabs` have units of `f` times coordinate. Limits and `omega` must be finite; `a > b`
/// gives the negative of the integral over `[b, a]`; `omega = 0` is allowed and a negative
/// `omega` is allowed. Polynomials of degree 4 times the weight are exact within rounding.
/// `f` must be finite at every node. The work memory is a stack of 64 panels on the call
/// stack: no allocation and no workspace argument. There is no `_u` (uncertainty) variant: the error
/// estimate is the split difference, not a first-order propagation rule.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite limit or `omega`, and for invalid options.
/// [`Error::NonFiniteValue`] if `f` returns NaN or infinity.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{filon::filon_sin, Options};
/// // The integral of x sin(10 x) from 0 to 1 is sin(10) / 100 - cos(10) / 10.
/// let r = filon_sin(|x: f64| x, 0.0, 1.0, 10.0, &Options::default())?;
/// let exact = libm::sin(10.0) / 100.0 - libm::cos(10.0) / 10.0;
/// assert!((r.value - exact).abs() < 1e-12);
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
///
/// # How it fits
/// Use [`filon_cos`] for the cosine weight, [`crate::ooura::ooura_sin()`] for a half-line and
/// [`crate::qags()`] when the weight does not oscillate.
///
/// # See also
///
/// [`filon_cos`] is the cosine weight; [`crate::ooura::ooura_sin()`] is the half-line rule.
///
/// # References
///
/// - Method: `docs/methods/filon.md#filon_sin`.
/// - Source gap: `differs from the source: the task text gives the classical Filon rule (a parabola on each pair of strips, factors alpha, beta, gamma of theta = omega h), but the code uses degree 4 interpolation at five Chebyshev-Lobatto nodes per panel with moments of x^k sin and x^k cos; derivation of the panel rule and of the moments is not written in full`.
pub fn filon_sin<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    filon(f, a, b, omega, options, false)
}

/// Integrates `f(x) * cos(omega * x)` over `[a, b]` with an adaptive Filon-type rule.
///
/// # Usage
///
/// Same units, valid range and error estimate as [`filon_sin`]. With `omega = 0` the result
/// is the plain integral of `f`.
///
/// # Errors
///
/// As [`filon_sin`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::{filon::filon_cos, Options};
/// // The integral of cos(100 x) from 0 to 1 is sin(100) / 100.
/// let r = filon_cos(|_| 1.0_f64, 0.0, 1.0, 100.0, &Options::default())?;
/// assert!((r.value - libm::sin(100.0) / 100.0).abs() < 1e-12);
/// # Ok::<(), ricemath_quad::Error<f64>>(())
/// ```
///
/// # How it fits
/// See [`filon_sin`].
///
/// # See also
///
/// [`filon_sin`] is the sine weight; [`crate::ooura::ooura_cos()`] is the half-line rule.
///
/// # References
///
/// - Method: `docs/methods/filon.md#filon_cos`.
/// - Source gap: `differs from the source: the task text gives the classical Filon rule (a parabola on each pair of strips, factors alpha, beta, gamma of theta = omega h), but the code uses degree 4 interpolation at five Chebyshev-Lobatto nodes per panel with moments of x^k sin and x^k cos; derivation of the panel rule and of the moments is not written in full`.
pub fn filon_cos<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    filon(f, a, b, omega, options, true)
}

/// The moments `C_k = int x^k cos(theta x)` and `S_k = int x^k sin(theta x)` on `[-1, 1]`.
fn moments<T: Float>(theta: T) -> ([T; 5], [T; 5]) {
    let mut c = [T::ZERO; 5];
    let mut s = [T::ZERO; 5];
    if theta.abs() < T::from_u32(4) {
        for (k, (ck, sk)) in (0_u32..).zip(c.iter_mut().zip(s.iter_mut())) {
            // term = theta^m / m!; the sign cycle of i^m is (+, +, -, -)
            let mut term = T::ONE;
            for m in 0..60_u32 {
                if (k + m) % 2 == 0 {
                    let integral = T::from_u32(2) / T::from_u32(k + m + 1);
                    let signed = if (m / 2) % 2 == 0 { term } else { -term };
                    if m % 2 == 0 {
                        *ck += signed * integral;
                    } else {
                        *sk += signed * integral;
                    }
                }
                term = term * theta / T::from_u32(m + 1);
            }
        }
    } else {
        // Integration by parts: C_k = (1 + (-1)^k) sin / theta - k/theta S_(k-1) and
        // S_k = -(1 - (-1)^k) cos / theta + k/theta C_(k-1).
        let (sn, cs) = (theta.sin(), theta.cos());
        let two = T::from_u32(2);
        let (mut prev_c, mut prev_s) = (T::ZERO, T::ZERO);
        for (k, (ck, sk)) in (0_u32..).zip(c.iter_mut().zip(s.iter_mut())) {
            if k == 0 {
                *ck = two * sn / theta;
            } else {
                let ratio = T::from_u32(k) / theta;
                let even = k % 2 == 0;
                *sk = (if even { T::ZERO } else { -two * cs / theta }) + ratio * prev_c;
                *ck = (if even { two * sn / theta } else { T::ZERO }) - ratio * prev_s;
            }
            (prev_c, prev_s) = (*ck, *sk);
        }
    }
    (c, s)
}

/// `p * (s - root)` for a polynomial of degree at most 3 (coefficients from degree 0).
fn mul_linear<T: Float>(p: &[T; 5], root: T) -> [T; 5] {
    let mut out = [T::ZERO; 5];
    let zero = T::ZERO;
    let shifted = core::iter::once(&zero).chain(p.iter());
    for (o, (cur, prev)) in out.iter_mut().zip(p.iter().zip(shifted)) {
        *o = *prev - root * *cur;
    }
    out
}

/// The monomial coefficients (in `s`) of the interpolant through the five nodes.
fn coefficients<T: Float>(y: &[T; 5], nodes: &[T; 5]) -> [T; 5] {
    let mut poly = [T::ZERO; 5];
    for (j, (yj, xj)) in y.iter().zip(nodes).enumerate() {
        let mut basis = [T::ZERO; 5];
        if let Some(first) = basis.first_mut() {
            *first = *yj;
        }
        for (i, xi) in nodes.iter().enumerate() {
            if i != j {
                basis = mul_linear(&basis, *xi);
                for b in &mut basis {
                    *b = *b / (*xj - *xi);
                }
            }
        }
        for (p, b) in poly.iter_mut().zip(basis) {
            *p += b;
        }
    }
    poly
}

/// The Filon estimate on `[lo, hi]`.
fn panel<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    lo: T,
    hi: T,
    omega: T,
    cosine: bool,
    nodes: &[T; 5],
) -> Result<T, Error<T>> {
    let centre = T::HALF * (lo + hi);
    let half = T::HALF * (hi - lo);
    let mut y = [T::ZERO; 5];
    for (v, s) in y.iter_mut().zip(nodes) {
        *v = eval(f, centre + half * *s)?;
    }
    let poly = coefficients(&y, nodes);
    let (c, s) = moments(omega * half);
    let (sc, cc) = ((omega * centre).sin(), (omega * centre).cos());
    let mut sum = T::ZERO;
    for (p, (ck, sk)) in poly.iter().zip(c.iter().zip(s.iter())) {
        sum += *p
            * if cosine {
                cc * *ck - sc * *sk
            } else {
                sc * *ck + cc * *sk
            };
    }
    Ok(half * sum)
}

fn check<T: Float>(a: T, b: T, omega: T, options: &Options<T>) -> Result<(), Error<T>> {
    options.validate()?;
    check_finite_limits(a, b)?;
    if omega.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            reason: "omega must be finite",
        })
    }
}

fn filon<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    omega: T,
    options: &Options<T>,
    cosine: bool,
) -> Result<Integral<T>, Error<T>> {
    check(a, b, omega, options)?;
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
    let (lo, hi, sign) = if a < b {
        (a, b, T::ONE)
    } else {
        (b, a, -T::ONE)
    };
    let r = T::from_f64(core::f64::consts::FRAC_1_SQRT_2);
    let nodes = [T::ONE, r, T::ZERO, -r, -T::ONE];
    let total = hi - lo;
    let first = panel(&mut f, lo, hi, omega, cosine, &nodes)?;
    result.evaluations = 5;
    // stack of (lo, hi, estimate, error bound)
    let mut stack = [(T::ZERO, T::ZERO, T::ZERO, T::ZERO); DEPTH];
    if let Some(slot) = stack.first_mut() {
        *slot = (lo, hi, first, first.abs());
    }
    let mut top = 1_usize;
    let mut done = T::ZERO;
    let mut done_err = T::ZERO;
    let mut pending = first;
    while top > 0 {
        top -= 1;
        let Some(&(l, h, est, _)) = stack.get(top) else {
            break;
        };
        pending -= est;
        if result.evaluations + 10 > options.max_evaluations {
            top += 1;
            pending += est;
            let mut err = done_err;
            for p in stack.iter().take(top) {
                err += p.3;
            }
            result.value = sign * (done + pending);
            result.abserr = err;
            result.status = Status::EvaluationLimit;
            return Ok(result);
        }
        let mid = T::HALF * (l + h);
        let left = panel(&mut f, l, mid, omega, cosine, &nodes)?;
        let right = panel(&mut f, mid, h, omega, cosine, &nodes)?;
        result.evaluations += 10;
        result.steps += 1;
        let diff = (left + right - est).abs();
        let share = options.tolerance(done + pending + left + right) * ((h - l) / total);
        let tiny = mid <= l || mid >= h;
        let full = top + 2 > DEPTH;
        if diff <= share || tiny || full {
            done += left + right;
            done_err += diff;
            if full && diff > share {
                result.status = Status::SubdivisionLimit;
            }
        } else {
            let e = diff;
            for (slot, panel) in stack
                .iter_mut()
                .skip(top)
                .zip([(l, mid, left), (mid, h, right)])
            {
                *slot = (panel.0, panel.1, panel.2, e);
            }
            top += 2;
            pending += left + right;
        }
    }
    result.value = sign * done;
    result.abserr = done_err;
    Ok(result)
}

#[rustfmt::skip]
#[path = "generated/filon.rs"]
mod forms;
pub use forms::*;
