#![expect(
    clippy::indexing_slicing,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! QUADPACK QAGS: adaptive integration with epsilon extrapolation.

use crate::extrapolation::EpsilonTable;
use crate::kronrod::{Pair, RuleEstimate};
use crate::workspace::Segment;
use crate::{Error, Float, Integral, Options, Status, Workspace};

/// Integrates a finite interval with the 21-point Gauss-Kronrod pair and Wynn's
/// epsilon extrapolation. Sources: QUADPACK `dqagse.f`, `dqags.f`, `dqpsrt.f`
/// and `dqelg.f` (netlib, public domain). Reversed limits are supported.
/// Equal limits return zero without evaluations. Codes 0--5 are `Converged`,
/// `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent`.
/// `EvaluationLimit` stops before exceeding the budget; no initial rule gives
/// zero and infinite error. The workspace retains the final partition.
///
/// # Usage
///
/// Use this for finite intervals with integrable singularities where extrapolation
/// helps; use [`crate::qag()`] to select a pair without extrapolation.
/// `a` and `b` must be finite, in the argument units of `f`; reversed limits are allowed.
/// The integral and `epsabs` have units of `f(x)` times `x`; `epsrel` is unitless.
/// Use [`Options::validate`] for tolerance ranges and a positive evaluation budget.
/// The workspace holds at most `N` segments; zero capacity gives `SubdivisionLimit`.
/// Equal limits give zero. An `Ok` result still needs a convergence status check.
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
/// use ricemath_quad::{Options, Workspace, qags};
/// let r = qags(|x: f64| x * x, 0.0, 1.0, &Options::default(),
///              &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// assert!((r.value - 1.0 / 3.0).abs() <= Options::<f64>::default().tolerance(r.value));
/// ```
///
/// # See also
///
/// [`crate::qag()`] offers a choice of pair; [`crate::tanh_sinh()`] uses double exponential nodes.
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
    let (mut extrap, mut noext, mut ierro) = (false, false, false);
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
        if output.status != Status::EvaluationLimit
            && !direct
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

#[cfg(test)]
#[expect(
    clippy::float_cmp,
    clippy::cast_lossless,
    clippy::cast_precision_loss,
    clippy::manual_midpoint,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod tests {
    use super::*;
    use Status::{BadIntegrand, Converged, Divergent, Roundoff, SubdivisionLimit};

    fn options(tolerance: f64) -> Options<f64> {
        Options {
            epsabs: tolerance,
            epsrel: 0.0,
            ..Options::default()
        }
    }

    fn estimate(result: f64, error: f64, asc: f64) -> RuleEstimate<f64> {
        RuleEstimate {
            result,
            abserr: error,
            resabs: result.abs(),
            resasc: asc,
            evaluations: 1,
        }
    }

    fn run<const N: usize>(
        rule: impl FnMut(f64, f64) -> Result<RuleEstimate<f64>, Error<f64>>,
        work: &mut Workspace<f64, N>,
    ) -> Integral<f64> {
        adaptive(rule, 0.0, 1.0, 1, &options(1e-30), work).unwrap()
    }

    #[test]
    fn roundoff_counters_require_both_unsaturated_children() {
        for saturated in [0, 1, 2, 3] {
            let mut calls = 0;
            let mut w = Workspace::<_, 16>::new();
            let r = run(
                |a, b| {
                    calls += 1;
                    let width = b - a;
                    let error = if a == 0.0 { libm::pow(b, 0.001) } else { 0.0 };
                    let asc = if calls > 1 && (calls % 2 == saturated || saturated == 2) {
                        error
                    } else {
                        2.0 * width
                    };
                    Ok(estimate(
                        width * (1.0 + ((calls * 17) % 23) as f64 * 1e-8),
                        error,
                        asc,
                    ))
                },
                &mut w,
            );
            let (status, steps) = if saturated == 3 {
                (Roundoff, 11)
            } else {
                (SubdivisionLimit, 16)
            };
            assert_eq!(
                (r.status, r.steps, r.evaluations),
                (status, steps, 2 * steps - 1)
            );
        }
    }

    #[test]
    fn partition_records_both_child_levels_and_error_order() {
        for (start, end, right_error, status) in [
            (0.0, 1.0, 0.125, SubdivisionLimit),
            (0.0, 1.0, 0.25, SubdivisionLimit),
            (0.0, 1.0, 0.5, SubdivisionLimit),
            (0.0, f64::MIN_POSITIVE, 0.25, BadIntegrand),
            (1.0, 1.0 + 1.0 / (1_u64 << 45) as f64, 0.25, BadIntegrand),
        ] {
            let mut w = Workspace::<_, 2>::new();
            let r = adaptive(
                |a, b| {
                    Ok(estimate(
                        b - a,
                        if b - a == end - start {
                            1.0
                        } else if a == start {
                            0.25
                        } else {
                            right_error
                        },
                        2.0,
                    ))
                },
                start,
                end,
                1,
                &options(0.375),
                &mut w,
            )
            .unwrap();
            assert_eq!(
                (r.value, r.abserr, r.evaluations, r.steps, r.status),
                (end - start, 0.25 + right_error, 3, 2, status)
            );
            assert_eq!(
                w.segments[0].a,
                if right_error > 0.25 {
                    (start + end) * 0.5
                } else {
                    start
                }
            );
            assert_eq!(w.segments[0].abserr, 0.25_f64.max(right_error));
            assert_eq!((w.segments[0].level, w.segments[1].level), (1, 1));
        }
        let mut w = Workspace::<_, 4>::new();
        run(|a, b| Ok(estimate(b - a, 1.0, 1.0)), &mut w);
        assert_eq!((w.segments[2].a, w.segments[3].a), (0.25, 0.75));
    }
    #[test]
    fn extrapolated_zero_distinguishes_cancellation_from_divergence() {
        for resabs in [1.0, 1000.0] {
            let mut w = Workspace::<_, 50>::new();
            let r = run(
                |a, b| {
                    let value = if a == 0.0 { b * b } else { 0.0 };
                    let mut e = estimate(value, if a == 0.0 { b * 0.125 } else { 0.0 }, 2.0);
                    e.resabs = if b == 1.0 { resabs } else { value };
                    Ok(e)
                },
                &mut w,
            );
            assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
            assert_eq!(r.abserr.to_bits(), 0.0_f64.to_bits());
            assert_eq!(r.status, if resabs == 1.0 { Divergent } else { Converged });
            assert_eq!(r.evaluations, 2 * r.steps - 1);
            assert!(r.steps > 3);
        }
    }
    #[test]
    fn increasing_errors_trigger_twenty_late_roundoff_events() {
        for (flat, scale) in [(false, 1.0), (true, 1.0), (true, 1e-8)] {
            let mut calls = 0;
            let mut w = Workspace::<_, 40>::new();
            let r = run(
                |a, b| {
                    calls += 1;
                    Ok(estimate(
                        scale * (1.0 + ((calls * 17) % 23) as f64 / 256.0),
                        if flat { b - a } else { 1.0 },
                        2.0,
                    ))
                },
                &mut w,
            );
            if scale < 1.0 {
                assert_eq!((r.status, r.steps, r.evaluations), (Divergent, 40, 79));
                continue;
            }
            assert_eq!(
                (r.status, r.steps, r.evaluations, r.abserr),
                if flat {
                    (SubdivisionLimit, 40, 79, 1.0)
                } else {
                    (Roundoff, 30, 59, 30.0)
                }
            );
            assert_eq!(r.value, w.sums().0);
        }
    }
}
