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
    *work.segments.first_mut().ok_or_else(partition_error)? = Segment {
        a,
        b,
        result: first.result,
        abserr: first.abserr,
        level: 0,
    };
    work.len = 1;
    let area = first.result;
    let errbnd = options.tolerance(area);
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
    let mut state = Adaptive::new(first, output, options, a, b);
    while work.len < N {
        if points.saturating_mul(2) > options.max_evaluations - state.output.evaluations {
            state.output.status = Status::EvaluationLimit;
            break;
        }
        let (old, mid, erro12) = state.bisect(&mut rule, points, options, work)?;
        match state.prepare(work, old, mid, erro12)? {
            Control::Stop => break,
            Control::Continue => continue,
            Control::Extrapolate => {}
        }
        if state.extrapolate(options, work)? {
            break;
        }
    }
    state.finish(first, work)
}

// Keep the QUADPACK addition followed by multiplication, including its rounding.
fn split_point<T: Float>(a: T, b: T) -> T {
    (a + b) * T::HALF
}

fn partition_error<T>() -> Error<T> {
    Error::InvalidInput {
        reason: "invalid adaptive partition index or count",
    }
}

fn segment<T: Float, const N: usize>(
    work: &Workspace<T, N>,
    index: usize,
) -> Result<Segment<T>, Error<T>> {
    work.segments
        .get(index)
        .copied()
        .ok_or_else(partition_error)
}

enum Control {
    Stop,
    Continue,
    Extrapolate,
}

struct Selection {
    positive: bool,
    direct: bool,
}

struct Adaptive<T: Float, const N: usize> {
    table: EpsilonTable<T>,
    output: Integral<T>,
    area: T,
    errsum: T,
    errbnd: T,
    small: T,
    erlarg: T,
    ertest: T,
    correc: T,
    extrap: bool,
    noext: bool,
    ierro: bool,
    iroff1: u32,
    iroff2: u32,
    iroff3: u32,
    ktmin: u32,
    selection: Selection,
    order: [usize; N],
    rank: usize,
    index: usize,
}

impl<T: Float, const N: usize> Adaptive<T, N> {
    fn new(first: RuleEstimate<T>, output: Integral<T>, options: &Options<T>, a: T, b: T) -> Self {
        let mut table = EpsilonTable::new();
        let area = first.result;
        let errsum = first.abserr;
        let errbnd = options.tolerance(area);
        table.append(area);
        let mut output = output;
        output.abserr = T::MAX;
        Self {
            table,
            output,
            area,
            errsum,
            errbnd,
            order: [0; N],
            rank: 0,
            index: 0,
            small: (b - a).abs() * T::from_f64(0.375),
            erlarg: errsum,
            ertest: errbnd,
            correc: T::ZERO,
            extrap: false,
            noext: false,
            ierro: false,
            iroff1: 0,
            iroff2: 0,
            iroff3: 0,
            ktmin: 0,
            selection: Selection {
                positive: first.result.abs()
                    >= (T::ONE - T::from_u32(50) * T::EPSILON) * first.resabs,
                direct: false,
            },
        }
    }

    fn bisect<R: FnMut(T, T) -> Result<RuleEstimate<T>, Error<T>>>(
        &mut self,
        rule: &mut R,
        points: u32,
        options: &Options<T>,
        work: &mut Workspace<T, N>,
    ) -> Result<(Segment<T>, T, T), Error<T>> {
        let old = segment(work, self.index)?;
        let mid = split_point(old.a, old.b);
        let left = rule(old.a, mid)?;
        let right = rule(mid, old.b)?;
        self.output.evaluations += 2 * points;
        let area12 = left.result + right.result;
        let erro12 = left.abserr + right.abserr;
        self.errsum = self.errsum + erro12 - old.abserr;
        self.area = self.area + area12 - old.result;
        self.roundoff(work.len, old, left, right, area12, erro12);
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
            *work
                .segments
                .get_mut(self.index)
                .ok_or_else(partition_error)? = s2;
            *work
                .segments
                .get_mut(work.len)
                .ok_or_else(partition_error)? = s1;
        } else {
            *work
                .segments
                .get_mut(self.index)
                .ok_or_else(partition_error)? = s1;
            *work
                .segments
                .get_mut(work.len)
                .ok_or_else(partition_error)? = s2;
        }
        *self.order.get_mut(work.len).ok_or_else(partition_error)? = work.len;
        work.len += 1;
        self.errbnd = options.tolerance(self.area);
        if self.iroff1 + self.iroff2 >= 10 || self.iroff3 >= 20 {
            self.output.status = Status::Roundoff;
        }
        if self.iroff2 >= 5 {
            self.ierro = true;
        }
        if work.len == N {
            self.output.status = Status::SubdivisionLimit;
        }
        if old.a.abs().max(old.b.abs())
            <= (T::ONE + T::from_u32(100) * T::EPSILON)
                * (mid.abs() + T::from_u32(1000) * T::MIN_POSITIVE)
        {
            self.output.status = Status::BadIntegrand;
        }
        self.sort(work)?;
        Ok((old, mid, erro12))
    }

    fn roundoff(
        &mut self,
        len: usize,
        old: Segment<T>,
        left: RuleEstimate<T>,
        right: RuleEstimate<T>,
        area12: T,
        erro12: T,
    ) {
        if left.resasc != left.abserr && right.resasc != right.abserr {
            if (old.result - area12).abs() <= T::from_f64(1e-5) * area12.abs()
                && erro12 >= T::from_f64(0.99) * old.abserr
            {
                if self.extrap {
                    self.iroff2 += 1;
                } else {
                    self.iroff1 += 1;
                }
            }
            if len + 1 > 10 && erro12 > old.abserr {
                self.iroff3 += 1;
            }
        }
    }

    fn sort(&mut self, work: &Workspace<T, N>) -> Result<(), Error<T>> {
        // Maintain the error ranking used by dqpsrt without moving workspace entries.
        for i in 1..work.len {
            let mut j = i;
            while j > 0
                && segment(work, *self.order.get(j).ok_or_else(partition_error)?)?.abserr
                    > segment(work, *self.order.get(j - 1).ok_or_else(partition_error)?)?.abserr
            {
                self.order.swap(j, j - 1);
                j -= 1;
            }
        }
        self.index = *self.order.get(self.rank).ok_or_else(partition_error)?;
        Ok(())
    }

    fn prepare(
        &mut self,
        work: &Workspace<T, N>,
        old: Segment<T>,
        mid: T,
        erro12: T,
    ) -> Result<Control, Error<T>> {
        if self.errsum <= self.errbnd {
            self.selection.direct = true;
            return Ok(Control::Stop);
        }
        if self.output.status != Status::Converged {
            return Ok(Control::Stop);
        }
        if work.len == 2 {
            self.erlarg = self.errsum;
            self.ertest = self.errbnd;
            self.table.append(self.area);
            return Ok(Control::Continue);
        }
        if self.noext {
            return Ok(Control::Continue);
        }
        self.erlarg -= old.abserr;
        if (mid - old.a).abs() > self.small {
            self.erlarg += erro12;
        }
        if !self.extrap {
            if (segment(work, self.index)?.b - segment(work, self.index)?.a).abs() > self.small {
                return Ok(Control::Continue);
            }
            self.extrap = true;
            self.rank = 1;
        }
        if !self.ierro && self.erlarg > self.ertest {
            let upper = if work.len > 2 + N / 2 {
                N + 3 - work.len
            } else {
                work.len
            };
            let mut found = false;
            while self.rank < upper {
                self.index = *self.order.get(self.rank).ok_or_else(partition_error)?;
                let s = segment(work, self.index)?;
                if (s.b - s.a).abs() > self.small {
                    found = true;
                    break;
                }
                self.rank += 1;
            }
            if found {
                return Ok(Control::Continue);
            }
        }
        Ok(Control::Extrapolate)
    }

    fn extrapolate(
        &mut self,
        options: &Options<T>,
        work: &Workspace<T, N>,
    ) -> Result<bool, Error<T>> {
        let estimate = self.table.push(self.area);
        self.ktmin += 1;
        if self.ktmin > 5 && self.output.abserr < T::from_f64(0.001) * self.errsum {
            self.output.status = Status::NoConvergence;
        }
        if estimate.abserr < self.output.abserr {
            self.ktmin = 0;
            self.output.abserr = estimate.abserr;
            self.output.value = estimate.value;
            self.correc = self.erlarg;
            self.ertest = options.tolerance(estimate.value);
            if self.output.abserr <= self.ertest {
                return Ok(true);
            }
        }
        if self.table.len() == 1 {
            self.noext = true;
        }
        if self.output.status == Status::NoConvergence {
            return Ok(true);
        }
        self.index = work.largest_error().ok_or_else(partition_error)?;
        self.rank = 0;
        self.extrap = false;
        self.small *= T::HALF;
        self.erlarg = self.errsum;
        Ok(false)
    }

    fn finish(
        mut self,
        first: RuleEstimate<T>,
        work: &Workspace<T, N>,
    ) -> Result<Integral<T>, Error<T>> {
        // dqagse labels 100--115: choose the more reliable relative error.
        if self.selection.direct || self.output.abserr == T::MAX {
            self.output.value = work.sums().0;
            self.output.abserr = self.errsum;
        } else {
            if self.output.status != Status::Converged || self.ierro {
                if self.ierro {
                    self.output.abserr += self.correc;
                }
                if self.output.status == Status::Converged {
                    self.output.status = Status::Roundoff;
                }
                let use_direct = if self.output.value != T::ZERO && self.area != T::ZERO {
                    self.output.abserr / self.output.value.abs() > self.errsum / self.area.abs()
                } else {
                    self.output.abserr > self.errsum
                };
                if use_direct {
                    self.output.value = work.sums().0;
                    self.output.abserr = self.errsum;
                    self.selection.direct = true;
                } else if self.area == T::ZERO {
                    self.selection.direct = true;
                }
            }
            if self.output.status != Status::EvaluationLimit
                && !self.selection.direct
                && (self.selection.positive
                    || self.output.value.abs().max(self.area.abs())
                        > T::from_f64(0.01) * first.resabs)
                && (self.output.value / self.area < T::from_f64(0.01)
                    || self.output.value / self.area > T::from_u32(100)
                    || self.errsum > self.area.abs())
            {
                self.output.status = Status::Divergent;
            }
        }
        // Cancellation in the running error sum can lose its self.selection.positive remainder.
        if self.output.abserr < T::ZERO {
            self.output.abserr = work.sums().1;
        }
        self.output.steps = u32::try_from(work.len).map_err(|_| partition_error())?;
        Ok(self.output)
    }
}

#[cfg(test)]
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
                        width * (1.0 + f64::from((calls * 17) % 23) * 1e-8),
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
            (1.0, 1.0 + 1.0 / (35_184_372_088_832.0), 0.25, BadIntegrand),
        ] {
            let mut w = Workspace::<_, 2>::new();
            let r = adaptive(
                |a, b| {
                    Ok(estimate(
                        b - a,
                        if (b - a).to_bits() == (end - start).to_bits() {
                            1.0
                        } else if a.to_bits() == start.to_bits() {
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
                    split_point(start, end)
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
                    e.resabs = if b.to_bits() == 1.0_f64.to_bits() {
                        resabs
                    } else {
                        value
                    };
                    Ok(e)
                },
                &mut w,
            );
            assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
            assert_eq!(r.abserr.to_bits(), 0.0_f64.to_bits());
            assert_eq!(
                r.status,
                if resabs.to_bits() == 1.0_f64.to_bits() {
                    Divergent
                } else {
                    Converged
                }
            );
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
                        scale * (1.0 + f64::from((calls * 17) % 23) / 256.0),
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
