#![expect(
    clippy::cast_possible_truncation,
    clippy::missing_panics_doc,
    clippy::too_many_lines,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Global adaptive integration with a chosen Gauss-Kronrod pair (QUADPACK QAG).

use crate::float::Float;
use crate::kronrod::{Pair, apply};
use crate::options::Options;
use crate::outcome::{Error, Integral, Status, check_finite_limits};
use crate::workspace::{Segment, Workspace};

/// Integrates over a finite interval by bisecting the segment with the largest error.
///
/// The method is QUADPACK `dqage.f`, with the driver checks of `dqag.f` and the
/// largest-error selection of `dqpsrt.f` (netlib, public domain). The chosen pair is
/// applied to both halves until the total error estimate meets `options.tolerance`.
/// Reversed limits are supported; equal limits return zero without calling `f`.
/// The workspace retains the final partition, with the larger-error child replacing
/// its parent, as in `dqage`.
///
/// Status is `Converged`, `SubdivisionLimit` (ier 1), `Roundoff` (ier 2),
/// `BadIntegrand` (ier 3), or `EvaluationLimit` when the next rule calls would exceed
/// the budget. If the initial rule cannot fit, the value is zero and the error
/// estimate is infinite. An empty workspace capacity gives `SubdivisionLimit`.
///
/// # Usage
///
/// Use this for finite intervals when you want to choose the Gauss-Kronrod `pair`;
/// use [`crate::qags()`] for extrapolation near integrable singularities.
/// `a` and `b` must be finite and in the same units as the argument of `f`;
/// the integral and `epsabs` have units of `f(x)` times `x`, while `epsrel` is unitless.
/// Use [`Options::validate`] for tolerance ranges and a positive evaluation budget.
/// The caller-owned workspace holds at most `N` segments; zero capacity cannot refine.
/// Equal limits give zero; reversed limits negate the value. Check the returned status.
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
/// use ricemath_quad::{Options, Pair, Workspace};
/// use ricemath_quad::qag;
/// let r = qag(|x: f64| x * x, 0.0, 1.0, Pair::Gk21,
///             &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// assert!((r.value - 1.0 / 3.0).abs() <= Options::<f64>::default().tolerance(r.value));
/// ```
///
/// # See also
///
/// [`crate::qags()`] adds extrapolation; [`crate::qagi()`] accepts infinite limits.
pub fn qag<T: Float, F: FnMut(T) -> T, const N: usize>(
    mut f: F,
    a: T,
    b: T,
    pair: Pair,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    check_finite_limits(a, b)?;
    work.clear();
    let mut evaluations = 0;
    let mut status = Status::Converged;
    if a == b {
        return Ok(Integral {
            value: T::ZERO,
            abserr: T::ZERO,
            evaluations,
            steps: 0,
            status,
        });
    }
    let points = pair.kronrod_points();
    if N == 0 || points > options.max_evaluations {
        return Ok(Integral {
            value: T::ZERO,
            abserr: T::INFINITY,
            evaluations,
            steps: 0,
            status: if N == 0 {
                Status::SubdivisionLimit
            } else {
                Status::EvaluationLimit
            },
        });
    }
    let first = apply(&mut f, a, b, pair)?;
    evaluations += first.evaluations;
    work.segments[0] = Segment {
        a,
        b,
        result: first.result,
        abserr: first.abserr,
        level: 0,
    };
    work.len = 1;
    let mut area = first.result;
    let mut errsum = first.abserr;
    let mut errbnd = options.tolerance(area);
    if first.abserr <= T::from_u32(50) * T::EPSILON * first.resabs && first.abserr > errbnd {
        status = Status::Roundoff;
    }
    if N == 1 {
        status = Status::SubdivisionLimit;
    }
    let mut iroff1 = 0;
    let mut iroff2 = 0;
    let mut done = status != Status::Converged
        || (first.abserr <= errbnd && first.abserr != first.resasc)
        || first.abserr == T::ZERO;
    while !done {
        if 2 * points > options.max_evaluations - evaluations {
            status = Status::EvaluationLimit;
            break;
        }
        // The first maximum matches the workspace order used by dqage/dqpsrt.
        let index = work.largest_error().expect("initial segment exists");
        let old = work.segments[index];
        let mid = (old.a + old.b) * T::HALF;
        let left = apply(&mut f, old.a, mid, pair)?;
        let right = apply(&mut f, mid, old.b, pair)?;
        evaluations += left.evaluations + right.evaluations;
        let area12 = left.result + right.result;
        let erro12 = left.abserr + right.abserr;
        errsum += erro12 - old.abserr;
        area += area12 - old.result;
        if left.resasc != left.abserr && right.resasc != right.abserr {
            if (old.result - area12).abs() <= T::from_f64(1e-5) * area12.abs()
                && erro12 >= T::from_f64(0.99) * old.abserr
            {
                iroff1 += 1;
            }
            if work.len + 1 > 10 && erro12 > old.abserr {
                iroff2 += 1;
            }
        }
        let s1 = Segment {
            a: old.a,
            b: mid,
            result: left.result,
            abserr: left.abserr,
            level: old.level + 1,
        };
        let s2 = Segment {
            a: mid,
            b: old.b,
            result: right.result,
            abserr: right.abserr,
            level: old.level + 1,
        };
        if right.abserr > left.abserr {
            work.segments[index] = s2;
            work.segments[work.len] = s1;
        } else {
            work.segments[index] = s1;
            work.segments[work.len] = s2;
        }
        work.len += 1;
        errbnd = options.tolerance(area);
        if errsum > errbnd {
            if iroff1 >= 6 || iroff2 >= 20 {
                status = Status::Roundoff;
            }
            if work.len == N {
                status = Status::SubdivisionLimit;
            }
            if old.a.abs().max(old.b.abs())
                <= (T::ONE + T::from_u32(100) * T::EPSILON)
                    * (mid.abs() + T::from_u32(1000) * T::MIN_POSITIVE)
            {
                status = Status::BadIntegrand;
            }
        }
        done = status != Status::Converged || errsum <= errbnd;
    }
    let (value, abserr) = work.sums();
    Ok(Integral {
        value,
        abserr,
        evaluations,
        steps: work.len() as u32,
        status,
    })
}
