//! QUADPACK QAGS: adaptive integration with epsilon extrapolation.

use crate::extrapolation::EpsilonTable;
use crate::kronrod::{Pair, RuleEstimate};
use crate::workspace::Segment;
use crate::{Error, Float, Integral, Options, Status, Workspace};

/// Integrates a finite interval using the 21-point Gauss-Kronrod pair and
/// Wynn's epsilon extrapolation on the sequence of small-interval sums.
/// The method follows QUADPACK `dqagse.f`, with `dqags.f` driver checks,
/// `dqpsrt.f` error ordering and `dqelg.f` extrapolation (netlib, public domain).
/// Reversed limits are supported; equal limits require no evaluations.
///
/// Status codes are `Converged` (0), `SubdivisionLimit` (1), `Roundoff` (2),
/// `BadIntegrand` (3), `NoConvergence` (4), and `Divergent` (5).
/// `EvaluationLimit` stops before a rule would exceed the evaluation budget.
/// With no room for the first rule, the value is zero and error is infinite.
/// The workspace retains the final partition.
///
/// # Errors
/// Returns invalid options unchanged, `Error::InvalidInput` for non-finite
/// limits, or `Error::NonFiniteValue` for a non-finite integrand value.
///
/// # Examples
/// ```
/// use ricemath_quad::{Options, Workspace, qags::qags};
/// let r = qags(|x: f64| x * x, 0.0, 1.0, &Options::default(),
///              &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// assert!((r.value - 1.0 / 3.0).abs() < 1e-14);
/// ```
pub fn qags<T: Float, F: FnMut(T) -> T, const N: usize>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    crate::outcome::check_finite_limits(a, b)?;
    if a == b {
        work.clear();
        return Ok(Integral {
            value: T::ZERO,
            abserr: T::ZERO,
            evaluations: 0,
            steps: 0,
            status: Status::Converged,
        });
    }
    adaptive(
        |lo, hi| crate::kronrod::apply(&mut f, lo, hi, Pair::Gk21),
        a,
        b,
        21,
        options,
        work,
    )
}

pub(crate) fn adaptive<
    T: Float,
    R: FnMut(T, T) -> Result<RuleEstimate<T>, Error<T>>,
    const N: usize,
>(
    mut rule: R,
    a: T,
    b: T,
    points: u32,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    work.clear();
    let mut output = Integral {
        value: T::ZERO,
        abserr: T::INFINITY,
        evaluations: 0,
        steps: 0,
        status: Status::Converged,
    };
    if N == 0 || points > options.max_evaluations {
        output.status = if N == 0 {
            Status::SubdivisionLimit
        } else {
            Status::EvaluationLimit
        };
        return Ok(output);
    }
    let first = rule(a, b)?;
    output.value = first.result;
    output.abserr = first.abserr;
    output.evaluations = points;
    output.steps = 1;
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
    if first.abserr <= T::from_u32(100) * T::EPSILON * first.resabs && first.abserr > errbnd {
        output.status = Status::Roundoff;
    }
    if N == 1 {
        output.status = Status::SubdivisionLimit;
    }
    if output.status != Status::Converged
        || (first.abserr <= errbnd && first.abserr != first.resasc)
        || first.abserr == T::ZERO
    {
        return Ok(output);
    }
    let mut table = EpsilonTable::new();
    table.append(area);
    output.abserr = T::MAX;
    let mut order = [0usize; N];
    let mut rank = 0;
    let mut index = 0;
    let mut small = (b - a).abs() * T::from_f64(0.375);
    let mut erlarg = errsum;
    let mut ertest = errbnd;
    let mut correc = T::ZERO;
    let mut extrap = false;
    let mut noext = false;
    let mut ierro = false;
    let (mut iroff1, mut iroff2, mut iroff3, mut ktmin) = (0, 0, 0, 0);
    let positive = first.result.abs() >= (T::ONE - T::from_u32(50) * T::EPSILON) * first.resabs;
    let mut direct = false;
    while work.len < N {
        if points.saturating_mul(2) > options.max_evaluations - output.evaluations {
            output.status = Status::EvaluationLimit;
            break;
        }
        let old = work.segments[index];
        let mid = (old.a + old.b) * T::HALF;
        let left = rule(old.a, mid)?;
        let right = rule(mid, old.b)?;
        output.evaluations += 2 * points;
        let area12 = left.result + right.result;
        let erro12 = left.abserr + right.abserr;
        errsum = errsum + erro12 - old.abserr;
        area = area + area12 - old.result;
        if left.resasc != left.abserr && right.resasc != right.abserr {
            if (old.result - area12).abs() <= T::from_f64(1e-5) * area12.abs()
                && erro12 >= T::from_f64(0.99) * old.abserr
            {
                if extrap {
                    iroff2 += 1;
                } else {
                    iroff1 += 1;
                }
            }
            if work.len + 1 > 10 && erro12 > old.abserr {
                iroff3 += 1;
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
        order[work.len] = work.len;
        work.len += 1;
        errbnd = options.tolerance(area);
        if iroff1 + iroff2 >= 10 || iroff3 >= 20 {
            output.status = Status::Roundoff;
        }
        if iroff2 >= 5 {
            ierro = true;
        }
        if work.len == N {
            output.status = Status::SubdivisionLimit;
        }
        if old.a.abs().max(old.b.abs())
            <= (T::ONE + T::from_u32(100) * T::EPSILON)
                * (mid.abs() + T::from_u32(1000) * T::MIN_POSITIVE)
        {
            output.status = Status::BadIntegrand;
        }
        // Maintain the error ranking used by dqpsrt without moving workspace entries.
        for i in 1..work.len {
            let mut j = i;
            while j > 0 && work.segments[order[j]].abserr > work.segments[order[j - 1]].abserr {
                order.swap(j, j - 1);
                j -= 1;
            }
        }
        index = order[rank];
        if errsum <= errbnd {
            direct = true;
            break;
        }
        if output.status != Status::Converged {
            break;
        }
        if work.len == 2 {
            erlarg = errsum;
            ertest = errbnd;
            table.append(area);
            continue;
        }
        if noext {
            continue;
        }
        erlarg -= old.abserr;
        if (mid - old.a).abs() > small {
            erlarg += erro12;
        }
        if !extrap {
            if (work.segments[index].b - work.segments[index].a).abs() > small {
                continue;
            }
            extrap = true;
            rank = 1;
        }
        if !ierro && erlarg > ertest {
            let upper = if work.len > 2 + N / 2 {
                N + 3 - work.len
            } else {
                work.len
            };
            let mut found = false;
            while rank < upper {
                index = order[rank];
                let s = work.segments[index];
                if (s.b - s.a).abs() > small {
                    found = true;
                    break;
                }
                rank += 1;
            }
            if found {
                continue;
            }
        }
        let estimate = table.push(area);
        ktmin += 1;
        if ktmin > 5 && output.abserr < T::from_f64(0.001) * errsum {
            output.status = Status::NoConvergence;
        }
        if estimate.abserr < output.abserr {
            ktmin = 0;
            output.abserr = estimate.abserr;
            output.value = estimate.value;
            correc = erlarg;
            ertest = options.tolerance(estimate.value);
            if output.abserr <= ertest {
                break;
            }
        }
        if table.len() == 1 {
            noext = true;
        }
        if output.status == Status::NoConvergence {
            break;
        }
        index = work.largest_error().expect("partition is nonempty");
        rank = 0;
        extrap = false;
        small *= T::HALF;
        erlarg = errsum;
    }
    // dqagse labels 100--115: choose the more reliable relative error.
    if direct || output.abserr == T::MAX {
        output.value = work.sums().0;
        output.abserr = errsum;
    } else {
        if output.status != Status::Converged || ierro {
            if ierro {
                output.abserr += correc;
            }
            if output.status == Status::Converged {
                output.status = Status::Roundoff;
            }
            let use_direct = if output.value != T::ZERO && area != T::ZERO {
                output.abserr / output.value.abs() > errsum / area.abs()
            } else {
                output.abserr > errsum
            };
            if use_direct {
                output.value = work.sums().0;
                output.abserr = errsum;
                direct = true;
            } else if area == T::ZERO {
                direct = true;
            }
        }
        if !direct
            && (positive || output.value.abs().max(area.abs()) > T::from_f64(0.01) * first.resabs)
            && (output.value / area < T::from_f64(0.01)
                || output.value / area > T::from_u32(100)
                || errsum > area.abs())
        {
            output.status = Status::Divergent;
        }
    }
    // Cancellation in the running error sum can lose its positive remainder.
    if output.abserr < T::ZERO {
        output.abserr = work.sums().1;
    }
    output.steps = work.len as u32;
    Ok(output)
}
