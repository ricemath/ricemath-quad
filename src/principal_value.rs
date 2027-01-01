//! The Cauchy principal value of an integral of `f(x) / (x - c)`.
//!
//! [`cauchy_pv`] works on a finite range that holds the pole `c`. [`cauchy_pv_infinite`] works on
//! the whole line. The caller gives `f` without the factor `1 / (x - c)`, and gives the work
//! memory. Nothing is allocated.
//!
//! # Method
//!
//! With `d = min(c - a, b - c)` the part of `[c - d, c + d]` gives, by symmetry,
//! the ordinary integral from 0 to `d` of `(f(c + t) - f(c - t)) / t` over `t`. The rest of
//! `[a, b]` lies outside `[c - d, c + d]` and holds an ordinary integral of `f(x) / (x - c)`.
//! Both go through [`qags`](crate::qags()) and the work memory. On the whole line the integral
//! from 0 to infinity of the same difference quotient goes through [`qagi`](crate::qagi()).
//!
//! # Rounding noise near the pole
//!
//! Near `t = 0` the difference `f(c + t) - f(c - t)` loses digits: the rounding error of the
//! quotient is about `EPSILON * |f(c)| / t`. The routines raise the absolute tolerance of the
//! symmetric part to `NOISE_FACTOR * EPSILON * F`, where `F` is the largest of `|f(c)|`,
//! `|f(c - d)|` and `|f(c + d)|`. The division of the first interval stops at that level, and the
//! level is added to the error estimate. A request below that level is therefore met only up to
//! that level.
//!
//! # Left out
//!
//! There is no `_u` or `_propagate` version: a first-order rule needs the derivative of `f`,
//! which the caller of a closure does not give. The `f32` case is the same function with
//! `T = f32`.

use crate::{Error, Float, Integral, Options, Status, Workspace, qagi::qagi, qags::qags};

/// The size of the rounding-noise level of the symmetric part, in units of `EPSILON * F`.
const NOISE_FACTOR: f64 = 1000.0;

fn invalid<T>(reason: &'static str) -> Error<T> {
    Error::InvalidInput { reason }
}

fn noise_level<T: Float>(scale: T) -> T {
    T::from_f64(NOISE_FACTOR) * T::EPSILON * scale
}

fn options_with_floor<T: Float>(
    options: &Options<T>,
    level: T,
    used: u32,
    per_call: u32,
) -> Options<T> {
    let mut o = *options;
    o.epsabs = options.epsabs.max(level);
    o.max_evaluations = (options.max_evaluations.saturating_sub(used) / per_call).max(1);
    o
}

fn first_bad(a: Status, b: Status) -> Status {
    if a == Status::Converged { b } else { a }
}

/// Computes the principal value of the integral of `f(x) / (x - c)` from `a` to `b`.
///
/// Use it when the pole `c` lies inside the range and `f` is smooth near `c`.
/// The caller gives `f` without the factor `1 / (x - c)`.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). The limits `a < b` and `c` are
/// finite and have the argument units of `f`. The value and `abserr` have units of `f(x)`.
/// `epsrel` is unitless. If `c` is outside `[a, b]` the integral is an ordinary one. The
/// value does not exist for `c = a` or `c = b`; that is an error. The result holds the value, the sum of the error
/// estimates (with the rounding-noise level of the module doc), the number of calls of `f` (each difference
/// quotient counts as two) and the status of the first part that did not converge.
/// The work memory is used twice, one part after the other.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid options, non-finite or reversed limits, a NaN or infinite
/// `c`, `c = a` or `c = b`. [`Error::NonFiniteValue`] if the integrand is not finite.
///
/// # Examples
/// ```
/// use ricemath_quad::{Options, Workspace, principal_value::cauchy_pv};
/// // PV of 1 / (x - 0.25) on [0, 1] is ln(0.75 / 0.25).
/// let r = cauchy_pv(|_x: f64| 1.0, 0.0, 1.0, 0.25,
///                   &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// assert!((r.value - 3.0_f64.ln()).abs() <= 1e-7);
/// ```
///
/// # See also
/// [`cauchy_pv_infinite`] for the whole line; [`crate::qags()`] for an ordinary integral.
///
/// # References
///
/// - Method: `docs/methods/principal_value.md#cauchy_pv`.
/// - `quadpack1983`: see-also; locator `missing`; read: none.
pub fn cauchy_pv<T: Float, F: FnMut(T) -> T, const N: usize>(
    mut f: F,
    a: T,
    b: T,
    c: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    if !(a.is_finite() && b.is_finite() && c.is_finite()) {
        return Err(invalid("cauchy_pv requires finite a, b and c"));
    }
    if a >= b {
        return Err(invalid("cauchy_pv requires a < b"));
    }
    if c == a || c == b {
        return Err(invalid(
            "the principal value does not exist when c equals a limit",
        ));
    }
    if c < a || c > b {
        return qags(|x| f(x) / (x - c), a, b, options, work);
    }
    let d = (c - a).min(b - c);
    let fc = f(c);
    let fl = f(c - d);
    let fr = f(c + d);
    for (x, v) in [(c, fc), (c - d, fl), (c + d, fr)] {
        if !v.is_finite() {
            return Err(Error::NonFiniteValue { x, value: v });
        }
    }
    let scale = fc.abs().max(fl.abs()).max(fr.abs());
    let level = noise_level(scale);
    let mut calls = 3_u32;
    let sym = qags(
        |t| {
            calls += 2;
            (f(c + t) - f(c - t)) / t
        },
        T::ZERO,
        d,
        &options_with_floor(options, level, 3, 2),
        work,
    )?;
    let mut total = Integral {
        value: sym.value,
        // The end c + d (or c - d) is rounded: its error of EPSILON * max(|a|, |b|, |c|) moves
        // the symmetric interval, and the integrand there is about F / d.
        abserr: sym.abserr + level + T::EPSILON * a.abs().max(b.abs()).max(c.abs()) * scale / d,
        evaluations: calls,
        steps: sym.steps,
        status: sym.status,
    };
    // The rest of [a, b] is on one side of the pole, at a distance of at least d.
    let (lo, hi) = if c - d > a {
        (a, c - d)
    } else if c + d < b {
        (c + d, b)
    } else {
        return Ok(total);
    };
    let rest = qags(
        |x| f(x) / (x - c),
        lo,
        hi,
        &options_with_floor(options, T::ZERO, total.evaluations, 1),
        work,
    )?;
    total.value += rest.value;
    total.abserr += rest.abserr;
    total.evaluations += rest.evaluations;
    total.steps += rest.steps;
    total.status = first_bad(total.status, rest.status);
    Ok(total)
}

/// Computes the principal value of the integral of `f(x) / (x - c)` over the whole line.
///
/// Use it when `f` is smooth and `f(x) / x` decays so that the integral converges. The value is
/// the integral from 0 to infinity of `(f(c + t) - f(c - t)) / t` over `t`, taken through
/// [`qagi`](crate::qagi()).
///
/// # Usage
/// Arithmetic uses the caller type `T`. `c` is finite and has the argument units of `f`; the
/// value and `abserr` have units of `f(x)`. The rounding-noise level of the module doc is added
/// to `abserr`.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid options or a non-finite `c`.
/// [`Error::NonFiniteValue`] if the integrand is not finite.
///
/// # Examples
/// ```
/// use ricemath_quad::{Options, Workspace, principal_value::cauchy_pv_infinite};
/// // Hilbert transform of 1 / (1 + x^2): PV = -pi c / (1 + c^2).
/// let c = 0.5_f64;
/// let r = cauchy_pv_infinite(|x: f64| 1.0 / (1.0 + x * x), c,
///                            &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
/// assert!((r.value + core::f64::consts::PI * c / (1.0 + c * c)).abs() <= 1e-6);
/// ```
///
/// # See also
/// [`cauchy_pv`] for a finite range.
///
/// # References
///
/// - Method: `docs/methods/principal_value.md#cauchy_pv_infinite`.
pub fn cauchy_pv_infinite<T: Float, F: FnMut(T) -> T, const N: usize>(
    mut f: F,
    c: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    if !c.is_finite() {
        return Err(invalid("cauchy_pv_infinite requires a finite c"));
    }
    let fc = f(c);
    if !fc.is_finite() {
        return Err(Error::NonFiniteValue { x: c, value: fc });
    }
    let level = noise_level(fc.abs());
    let mut r = qagi(
        |t| (f(c + t) - f(c - t)) / t,
        T::ZERO,
        T::INFINITY,
        &options_with_floor(options, level, 1, 2),
        work,
    )?;
    r.abserr += level;
    r.evaluations = 2 * r.evaluations + 1;
    Ok(r)
}

#[rustfmt::skip]
#[path = "generated/principal_value.rs"]
mod forms;
pub use forms::*;
