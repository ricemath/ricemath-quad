//! Global adaptive integration with a chosen Gauss-Kronrod pair (QUADPACK QAG).

use crate::float::Float;
use crate::kronrod::{Pair, apply};
use crate::options::Options;
use crate::outcome::{Error, Integral, Status, check_finite_limits};
use crate::workspace::{Segment, Workspace};

/// Computes the area under a curve on a finite interval, and tells you how sure it is.
/// Use it when the curve is smooth and you want to choose the size of the rule yourself.
///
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
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/qag.yaml` for source/read status.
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
/// # How it fits
/// The method is adaptive: it splits the piece with the largest error and applies a [Gauss–Kronrod rule](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula) to each half until the error is small enough ([adaptive quadrature](https://en.wikipedia.org/wiki/Adaptive_quadrature)).
/// Use [`qags`](fn@crate::qags) when the curve is rough at an end. Use [`qagi`](fn@crate::qagi) when an end is infinite.
/// [`gauss_kronrod`](fn@crate::gauss_kronrod) is the single rule that this function repeats.
///
/// # See also
///
/// [`crate::qags()`] adds extrapolation; [`crate::qagi()`] accepts infinite limits.
///
/// # References
///
/// - Method: `docs/methods/qag.md#qag`.
/// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (algorithm; locator: subroutines dqag, dqage, dqpsrt (prologue and code); read: direct).
/// - Piessens 1983, QUADPACK: A Subroutine Package for Automatic Integration (see-also; locator: missing; read: none).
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
    let points = pair.kronrod_points();
    if let Some(done) = early_exit::<T, N>(a, b, points, options.max_evaluations) {
        return Ok(done);
    }
    let first = apply(&mut f, a, b, pair)?;
    evaluations += first.evaluations;
    store_segment(
        work,
        0,
        Segment {
            a,
            b,
            result: first.result,
            abserr: first.abserr,
            level: 0,
        },
    )?;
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
        let index = work.largest_error().ok_or(Error::InvalidInput {
            reason: "empty work area",
        })?;
        let old = *work.segments.get(index).ok_or(Error::InvalidInput {
            reason: "segment index",
        })?;
        let mid = (old.a + old.b) * T::HALF;
        let left = apply(&mut f, old.a, mid, pair)?;
        let right = apply(&mut f, mid, old.b, pair)?;
        evaluations += left.evaluations + right.evaluations;
        let area12 = left.result + right.result;
        let erro12 = left.abserr + right.abserr;
        errsum += erro12 - old.abserr;
        area += area12 - old.result;
        let (r1, r2) = roundoff_counts(&old, (&left, &right), work.len + 1);
        iroff1 += r1;
        iroff2 += r2;
        store_halves(work, index, old, mid, &left, &right)?;
        work.len += 1;
        errbnd = options.tolerance(area);
        if errsum > errbnd {
            status = refine_status(status, (old.a, old.b, mid), (iroff1, iroff2), work.len == N);
        }
        done = status != Status::Converged || errsum <= errbnd;
    }
    let (value, abserr) = work.sums();
    Ok(Integral {
        value,
        abserr,
        evaluations,
        steps: u32::try_from(work.len()).unwrap_or(u32::MAX),
        status,
    })
}

/// Writes `segment` at `index`, or reports an index outside the work area.
fn store_segment<T: Float, const N: usize>(
    work: &mut Workspace<T, N>,
    index: usize,
    segment: Segment<T>,
) -> Result<(), Error<T>> {
    let slot = work.segments.get_mut(index).ok_or(Error::InvalidInput {
        reason: "segment index",
    })?;
    *slot = segment;
    Ok(())
}

/// Replaces the bisected segment `index` by its two halves; the half with the
/// larger error goes to the end of the list (QUADPACK order).
fn store_halves<T: Float, const N: usize>(
    work: &mut Workspace<T, N>,
    index: usize,
    old: Segment<T>,
    mid: T,
    left: &crate::kronrod::RuleEstimate<T>,
    right: &crate::kronrod::RuleEstimate<T>,
) -> Result<(), Error<T>> {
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
    let (first, second) = if right.abserr > left.abserr {
        (s2, s1)
    } else {
        (s1, s2)
    };
    let end = work.len;
    store_segment(work, index, first)?;
    store_segment(work, end, second)
}

/// The status after a bisection that has not yet met the tolerance.
fn refine_status<T: Float>(
    mut status: Status,
    (old_a, old_b, mid): (T, T, T),
    (iroff1, iroff2): (u32, u32),
    full: bool,
) -> Status {
    if iroff1 >= 6 || iroff2 >= 20 {
        status = Status::Roundoff;
    }
    if full {
        status = Status::SubdivisionLimit;
    }
    if old_a.abs().max(old_b.abs())
        <= (T::ONE + T::from_u32(100) * T::EPSILON)
            * (mid.abs() + T::from_u32(1000) * T::MIN_POSITIVE)
    {
        status = Status::BadIntegrand;
    }
    status
}

/// The result for equal limits or a work area that cannot start, else `None`.
fn early_exit<T: Float, const N: usize>(
    a: T,
    b: T,
    points: u32,
    max_evaluations: u32,
) -> Option<Integral<T>> {
    if a == b {
        return Some(Integral {
            value: T::ZERO,
            abserr: T::ZERO,
            evaluations: 0,
            steps: 0,
            status: Status::Converged,
        });
    }
    if N == 0 || points > max_evaluations {
        return Some(Integral {
            value: T::ZERO,
            abserr: T::INFINITY,
            evaluations: 0,
            steps: 0,
            status: if N == 0 {
                Status::SubdivisionLimit
            } else {
                Status::EvaluationLimit
            },
        });
    }
    None
}

/// The roundoff counters `(iroff1, iroff2)` that one bisection adds.
fn roundoff_counts<T: Float>(
    old: &Segment<T>,
    (left, right): (
        &crate::kronrod::RuleEstimate<T>,
        &crate::kronrod::RuleEstimate<T>,
    ),
    segments: usize,
) -> (u32, u32) {
    let area12 = left.result + right.result;
    let erro12 = left.abserr + right.abserr;
    let mut counts = (0, 0);
    if left.resasc != left.abserr && right.resasc != right.abserr {
        if (old.result - area12).abs() <= T::from_f64(1e-5) * area12.abs()
            && erro12 >= T::from_f64(0.99) * old.abserr
        {
            counts.0 = 1;
        }
        if segments > 10 && erro12 > old.abserr {
            counts.1 = 1;
        }
    }
    counts
}
