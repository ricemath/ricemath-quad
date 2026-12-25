//! Adaptive Simpson integration.
//!
//! Method: Simpson's rule on an interval and on its two halves; accept when
//! `|S_left + S_right - S| <= 15 * tol` and add `(S_left + S_right - S) / 15`; else recurse into the
//! halves with `tol / 2` each. The start tolerance is `options.tolerance` of the first Simpson
//! value. Use a fixed stack of at most 50 levels (no allocation, no recursion deeper than 50); a
//! level-50 interval is accepted and the status becomes `SubdivisionLimit`. `abserr` is the sum of
//! `|S_left + S_right - S| / 15`. `steps` is the number of accepted intervals. The limits are
//! evaluated: finite limits only.
//!
//! Source: the classical method; no source text was read (`read: none`). Route X of the
//! fixtures: `scipy.integrate.quad` (a different method).

use crate::outcome::{check_finite_limits, eval};
use crate::{Error, Float, Integral, Options, Status};

#[derive(Clone, Copy)]
struct Panel<T> {
    a: T,
    b: T,
    fa: T,
    fm: T,
    fb: T,
    value: T,
    tol: T,
    depth: u32,
}

fn simpson<T: Float>(a: T, b: T, fa: T, fm: T, fb: T) -> T {
    (b - a) / T::from_u32(6) * (fa + T::from_u32(4) * fm + fb)
}

/// Computes the area under a curve on a finite interval and spends more calls of `f` only where the curve bends.
/// Use it when the curve is flat in some places and bumpy in others.
///
/// Integrates a finite interval by adaptive Simpson rules with reused samples.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/adaptive_simpson.yaml` for source/read status.
/// For a finite interval and a closure; prefer [`qag`](fn@crate::qag) for a QUADPACK error
/// estimate and [`tanh_sinh`](fn@crate::tanh_sinh) for endpoint singularities.
/// `a`, `b` are finite, in the units of `x`; the result has the units of `f` times `x`.
/// For `f32` keep the `f32` default tolerances of [`Options`]; `f64` ones are out of reach.
/// `f` is called at both limits, so it must be finite there. Check `status`: `Ok` can
/// carry `EvaluationLimit` or `SubdivisionLimit`. `a == b` gives 0 without calling `f`.
///
/// # Errors
/// - [`Error::InvalidInput`]: invalid `options` (see [`Options::validate`]) or a limit that
///   is NaN or infinite.
/// - [`Error::NonFiniteValue`]: `f` returned NaN or an infinite value.
///
/// # Examples
/// ```
/// use ricemath_quad::{adaptive_simpson, Options};
/// let r = adaptive_simpson(|x: f64| x * x * x, 0.0, 2.0, &Options::default()).unwrap();
/// assert_eq!(r.value, 4.0);
/// assert_eq!(r.evaluations, 5);
/// ```
///
/// # How it fits
/// The method is [Simpson's rule](https://en.wikipedia.org/wiki/Simpson%27s_rule) on each piece, with pieces split until they are accurate enough.
/// Use [`romberg`](fn@crate::romberg) for smooth curves and [`qag`](fn@crate::qag) for a QUADPACK error estimate. [`simpson`](fn@crate::simpson) is the same rule for measured values.
///
/// # See also
/// - [`romberg`](fn@crate::romberg): finite interval by extrapolated trapezoid levels.
/// - [`qag`](fn@crate::qag): adaptive Gauss-Kronrod on a finite interval.
/// - [`simpson`](fn@crate::simpson): Simpson's rule for samples, not a closure.
///
/// # References
///
/// - Method: `docs/methods/adaptive_simpson.md#adaptive_simpson`.
/// - Source gap: `the spec names only the classical adaptive Simpson method; no source was read`.
pub fn adaptive_simpson<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    check_finite_limits(a, b)?;
    let mut result = blank();
    if a == b {
        return Ok(result);
    }
    if options.max_evaluations < 3 {
        result.abserr = T::MAX;
        result.status = Status::EvaluationLimit;
        return Ok(result);
    }
    let fa = eval(&mut f, a)?;
    let fb = eval(&mut f, b)?;
    let fm = eval(&mut f, T::HALF * a + T::HALF * b)?;
    let value = simpson(a, b, fa, fm, fb);
    let mut panel = Panel {
        a,
        b,
        fa,
        fm,
        fb,
        value,
        tol: options.tolerance(value),
        depth: 1,
    };
    let mut root = panel;
    let mut stack = [panel; 50];
    let mut pending = 0;
    let mut previous_pass: Option<Integral<T>> = None;
    result.evaluations = 3;
    loop {
        if options.max_evaluations - result.evaluations < 2 {
            let open = stack.get(..pending).ok_or(Error::InvalidInput {
                reason: "stack depth",
            })?;
            return Ok(evaluation_limit(result, previous_pass, panel, open));
        }
        let p = panel;
        let m = T::HALF * p.a + T::HALF * p.b;
        let fl = eval(&mut f, T::HALF * p.a + T::HALF * m)?;
        let fr = eval(&mut f, T::HALF * m + T::HALF * p.b)?;
        result.evaluations += 2;
        let left = simpson(p.a, m, p.fa, fl, p.fm);
        let right = simpson(m, p.b, p.fm, fr, p.fb);
        let delta = left + right - p.value;
        if delta.abs() <= T::from_u32(15) * p.tol || p.depth == 50 {
            result.value += left + right + delta / T::from_u32(15);
            result.abserr += delta.abs() / T::from_u32(15);
            result.steps += 1;
            if p.depth == 50 {
                result.status = Status::SubdivisionLimit;
            }
            if pending == 0 {
                if result.status != Status::Converged
                    || result.abserr <= options.tolerance(result.value)
                {
                    return Ok(result);
                }
                // Cancellation can make the initial relative tolerance too large.
                // Refine again with a smaller tolerance, retaining the root samples.
                previous_pass = Some(result);
                root.tol *= T::HALF;
                panel = root;
                result.value = T::ZERO;
                result.abserr = T::ZERO;
                result.steps = 0;
                continue;
            }
            pending -= 1;
            panel = *stack.get(pending).ok_or(Error::InvalidInput {
                reason: "stack depth",
            })?;
        } else {
            let (upper, lower) = halves(&p, m, (fl, fr), (left, right));
            *stack.get_mut(pending).ok_or(Error::InvalidInput {
                reason: "stack depth",
            })? = upper;
            pending += 1;
            panel = lower;
        }
    }
}

/// The result when the evaluation budget ends the run: the previous pass if there is one,
/// else the sum of the open panels with the largest error.
fn evaluation_limit<T: Float>(
    mut result: Integral<T>,
    previous_pass: Option<Integral<T>>,
    panel: Panel<T>,
    open: &[Panel<T>],
) -> Integral<T> {
    if let Some(mut previous) = previous_pass {
        previous.evaluations = result.evaluations;
        previous.status = Status::EvaluationLimit;
        return previous;
    }
    result.value += panel.value;
    for p in open {
        result.value += p.value;
    }
    result.abserr = T::MAX;
    result.status = Status::EvaluationLimit;
    result
}

/// The right and left half panels of `p`, split at `m`, with tolerance halved.
fn halves<T: Float>(
    p: &Panel<T>,
    m: T,
    (fl, fr): (T, T),
    (left, right): (T, T),
) -> (Panel<T>, Panel<T>) {
    let upper = Panel {
        a: m,
        b: p.b,
        fa: p.fm,
        fm: fr,
        fb: p.fb,
        value: right,
        tol: p.tol * T::HALF,
        depth: p.depth + 1,
    };
    let lower = Panel {
        a: p.a,
        b: m,
        fa: p.fa,
        fm: fl,
        fb: p.fm,
        value: left,
        tol: p.tol * T::HALF,
        depth: p.depth + 1,
    };
    (upper, lower)
}

/// The empty result: zero value, zero error, converged.
fn blank<T: Float>() -> Integral<T> {
    Integral {
        value: T::ZERO,
        abserr: T::ZERO,
        evaluations: 0,
        steps: 0,
        status: Status::Converged,
    }
}
