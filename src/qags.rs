//! QUADPACK QAGS: adaptive integration with epsilon extrapolation.

use crate::extrapolation::EpsilonTable;
use crate::kronrod::{Pair, RuleEstimate};
use crate::workspace::Segment;
use crate::{Error, Float, Integral, Options, Status, Workspace};

/// Computes the area under a curve on a finite interval, even when the curve blows up or has a sharp point at an end.
/// Use it when you do not know much about the curve.
///
/// Integrates a finite interval with the 21-point Gauss-Kronrod pair and Wynn's
/// epsilon extrapolation. Sources: QUADPACK `dqagse.f`, `dqags.f`, `dqpsrt.f`
/// and `dqelg.f` (netlib, public domain). Reversed limits are supported.
/// Equal limits return zero without evaluations. Codes 0--5 are `Converged`,
/// `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent`.
/// `EvaluationLimit` stops before exceeding the budget; no initial rule gives
/// zero and infinite error. The workspace retains the final partition.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/qags.yaml` for source/read status.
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
/// # How it fits
/// It applies a 21-point [Gauss–Kronrod rule](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula) and guesses the limit of the partial sums with [Wynn's epsilon algorithm](https://en.wikipedia.org/wiki/Shanks_transformation).
/// Use [`qag`](fn@crate::qag) to choose the rule size, [`qagp`](fn@crate::qags::qagp) when you know where the curve is rough, and [`tanh_sinh`](fn@crate::tanh_sinh) to avoid calls at the ends.
///
/// # See also
///
/// [`crate::qag()`] offers a choice of pair; [`crate::tanh_sinh()`] uses double exponential nodes.
///
/// # References
///
/// - Method: `docs/methods/qags.md#qags`.
/// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (algorithm; locator: subroutines dqags, dqagse, dqpsrt (prologue and code); read: direct).
/// - Piessens 1983, QUADPACK: A Subroutine Package for Automatic Integration (see-also; locator: missing; read: none).
/// - SciPy developers, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (see-also; locator: missing; read: none).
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

/// Computes the area under a curve on a finite interval when you know the points inside it where the curve is rough.
/// Use it for a jump or a corner at known places.
///
/// Integrates a finite interval with specified interior break points and epsilon
/// extrapolation; points must be strictly ordered from `a` toward `b`.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/qagp.yaml` for source/read status.
/// Supply known jumps or singularities. Pieces share one error budget; check the returned status.
/// `a`, `b` and `points` must be finite and use coordinate units; `f` returns integrand units.
/// The integral, `abserr` and `epsabs` use integrand units times coordinate units;
/// `epsrel` is dimensionless. Points must lie strictly inside the interval, in integration
/// order, with fewer than `N` points. Empty points delegate to [`qags()`]; equal limits
/// therefore require empty points. Reversed limits negate the value.
/// Options must pass [`Options::validate`]. The workspace needs one slot per initial
/// piece; an exhausted workspace or evaluation budget returns a nonconverged status.
///
/// # Errors
/// Invalid options, limits or points give invalid input; nonfinite function values fail.
///
/// # Examples
/// ```
/// use ricemath_quad::{qags::qagp, Options, Workspace};
/// let r = qagp(|x: f64| (x - 0.25).abs(), 0.0, 1.0, &[0.25],
///              &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
/// assert!(r.is_converged());
/// ```
///
/// # How it fits
/// It starts with one piece for each gap between your points, then splits and extrapolates as [`qags`](fn@crate::qags) does (QUADPACK `dqagp`).
/// Call [`qags`](fn@crate::qags) when you do not know where the curve is rough.
///
/// # See also
/// [`qags()`] integrates without specified break points.
///
/// # References
///
/// - Method: `docs/methods/qags.md#qagp`.
/// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (algorithm; locator: missing; read: none).
/// - Source gap: only the QUADPACK routine dqagpe is named and it was not read; derivation not written.
pub fn qagp<T: Float, F: FnMut(T) -> T, const N: usize>(
    mut f: F,
    a: T,
    b: T,
    points: &[T],
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    crate::outcome::check_finite_limits(a, b)?;
    let ordered = points.iter().try_fold(a, |lo, &hi| {
        ((a < b && lo < hi && hi < b) || (a > b && lo > hi && hi > b)).then_some(hi)
    });
    if points.len() >= N || ordered.is_none() {
        return Err(Error::InvalidInput { reason: "points" });
    }
    if points.is_empty() {
        return qags(f, a, b, options, work);
    }
    let mut rule = |lo, hi| crate::kronrod::apply(&mut f, lo, hi, Pair::Gk21);
    work.clear();
    let count = u32::try_from(points.len() + 1).map_err(|_| partition_error())?;
    let mut output = initial_output(Status::EvaluationLimit);
    if count > options.max_evaluations / 21 {
        return Ok(output);
    }
    let mut first = RuleEstimate {
        result: T::ZERO,
        abserr: T::ZERO,
        resabs: T::ZERO,
        resasc: T::ZERO,
        evaluations: 0,
    };
    let mut lo = a;
    for &hi in points.iter().chain(core::iter::once(&b)) {
        let r = rule(lo, hi)?;
        first.result += r.result;
        first.abserr += r.abserr;
        first.resabs += r.resabs;
        *work
            .segments
            .get_mut(work.len)
            .ok_or_else(partition_error)? = Segment {
            a: lo,
            b: hi,
            result: r.result,
            abserr: r.abserr,
            level: u32::from(r.abserr != T::ZERO && r.abserr == r.resasc),
        };
        work.len += 1;
        lo = hi;
    }
    output.value = first.result;
    output.abserr = first.abserr;
    output.evaluations = 21 * count;
    output.steps = count;
    output.status = Status::Converged;
    let bound = options.tolerance(first.result);
    if first.abserr <= T::from_u32(100) * T::EPSILON * first.resabs && first.abserr > bound {
        output.status = Status::Roundoff;
    }
    if first.abserr <= bound || output.status != Status::Converged {
        return Ok(output);
    }
    for s in work.segments.iter_mut().take(work.len) {
        if s.level != 0 {
            s.abserr = first.abserr;
        }
        s.level = 0;
    }
    first.abserr = work.sums().1;
    if work.len == N {
        output.abserr = first.abserr;
        output.status = Status::SubdivisionLimit;
        return Ok(output);
    }
    let mut state = Adaptive::new(first, output, bound, a, b);
    state.level_max = Some(1);
    for (i, entry) in state.order.iter_mut().enumerate().take(work.len) {
        *entry = i;
    }
    state.sort(work)?;
    state.run(&mut rule, 21, options, first, work)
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
    let mut output = initial_output(Status::Converged);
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
    Adaptive::new(first, output, errbnd, a, b).run(&mut rule, points, options, first, work)
}

fn initial_output<T: Float>(status: Status) -> Integral<T> {
    Integral {
        value: T::ZERO,
        abserr: T::INFINITY,
        evaluations: 0,
        steps: 0,
        status,
    }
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
    level_max: Option<u32>,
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
    fn new(first: RuleEstimate<T>, output: Integral<T>, errbnd: T, a: T, b: T) -> Self {
        let mut table = EpsilonTable::new();
        let area = first.result;
        let errsum = first.abserr;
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
            level_max: None,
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

    fn run<R: FnMut(T, T) -> Result<RuleEstimate<T>, Error<T>>>(
        mut self,
        rule: &mut R,
        points: u32,
        options: &Options<T>,
        first: RuleEstimate<T>,
        work: &mut Workspace<T, N>,
    ) -> Result<Integral<T>, Error<T>> {
        while work.len < N {
            if points.saturating_mul(2) > options.max_evaluations - self.output.evaluations {
                self.output.status = Status::EvaluationLimit;
                break;
            }
            let (old, mid, erro12) = self.bisect(rule, points, options, work)?;
            match self.prepare(work, old, mid, erro12)? {
                Control::Stop => break,
                Control::Continue => continue,
                Control::Extrapolate => {}
            }
            if self.extrapolate(options, work)? {
                break;
            }
        }
        self.finish(first, work)
    }

    fn large(&self, s: Segment<T>) -> bool {
        self.level_max
            .map_or_else(|| (s.b - s.a).abs() > self.small, |level| s.level < level)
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
        if work.len == 2 && self.level_max.is_none() {
            self.erlarg = self.errsum;
            self.ertest = self.errbnd;
            self.table.append(self.area);
            return Ok(Control::Continue);
        }
        if self.noext {
            return Ok(Control::Continue);
        }
        self.erlarg -= old.abserr;
        if self.level_max.map_or_else(
            || (mid - old.a).abs() > self.small,
            |level| old.level + 1 < level,
        ) {
            self.erlarg += erro12;
        }
        if !self.extrap {
            if self.large(segment(work, self.index)?) {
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
                if self.large(s) {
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
        if let Some(level) = &mut self.level_max {
            *level += 1;
        }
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
        // Cancellation in the running error sum can lose its positive remainder.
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

    fn mutation_state<const N: usize>() -> (Adaptive<f64, N>, Workspace<f64, N>) {
        let mut work = Workspace::new();
        work.len = N;
        work.segments.fill(Segment {
            a: 0.0,
            b: 0.25,
            result: 2.0,
            abserr: 0.125,
            level: 0,
        });
        let mut state = Adaptive::new(
            estimate(1.0, 1.0, 2.0),
            initial_output(Converged),
            0.01,
            0.0,
            1.0,
        );
        for (i, entry) in state.order.iter_mut().enumerate() {
            *entry = i;
        }
        state.erlarg = 0.5;
        (state, work)
    }

    #[test]
    fn prepare_tracks_only_errors_on_strictly_large_children() {
        // Given child widths below, on, and above small, only the last adds its error.
        for (level, mid, expected) in [
            (None, 0.25, 0.375_f64),
            (None, 0.375, 0.375),
            (None, 0.5, 0.625),
            (Some(0), 0.5, 0.375),
            (Some(1), 0.5, 0.375),
            (Some(2), 0.25, 0.625),
        ] {
            let (mut state, work) = mutation_state::<4>();
            state.level_max = level;
            state.ierro = true;
            state.extrap = true;
            state.rank = 1;
            let old = work.segments[0];
            assert!(matches!(
                state.prepare(&work, old, mid, 0.25).unwrap(),
                Control::Extrapolate
            ));
            assert_eq!(state.erlarg.to_bits(), expected.to_bits());
            assert!(state.extrap);
            assert_eq!(state.rank, 1);
        }
    }

    #[test]
    fn prepare_selected_width_equal_to_small_enters_extrapolation() {
        // Given a selected width exactly small, when preparing, then extrapolation begins.
        for level in [None, Some(2)] {
            let (mut state, mut work) = mutation_state::<4>();
            state.level_max = level;
            work.segments[0].b = state.small;
            work.segments[0].level = 2;
            state.ierro = true;
            let old = work.segments[0];
            assert!(matches!(
                state.prepare(&work, old, 0.125, 0.25).unwrap(),
                Control::Extrapolate
            ));
            assert!(state.extrap);
            assert_eq!(state.rank, 1);
        }
    }

    #[test]
    fn prepare_preserves_selection_until_large_intervals_are_exhausted() {
        let (mut state, mut work) = mutation_state::<8>();
        work.len = 5;
        work.segments[0].b = 0.5;
        let old = work.segments[4];
        // Given a large selected interval, when preparing, then bisection continues there.
        assert!(matches!(
            state.prepare(&work, old, 0.125, 0.25).unwrap(),
            Control::Continue
        ));
        assert!(!state.extrap);
        work.segments[0].b = 0.25;
        work.segments[3].b = 0.5;
        assert!(matches!(
            state.prepare(&work, old, 0.125, 0.25).unwrap(),
            Control::Continue
        ));
        assert_eq!((state.rank, state.index), (3, 3));
        // Given a scan in progress, it must not restart from rank one.
        state.rank = 4;
        assert!(matches!(
            state.prepare(&work, old, 0.125, 0.25).unwrap(),
            Control::Extrapolate
        ));
        assert_eq!(state.rank, 5);
    }

    #[test]
    fn prepare_scan_boundaries_and_equal_large_error() {
        for (len, expected_rank) in [(5, 5), (6, 6), (7, 4), (8, 3)] {
            let (mut state, mut work) = mutation_state::<8>();
            work.len = len;
            let old = work.segments[0];
            assert!(matches!(
                state.prepare(&work, old, 0.125, 0.25).unwrap(),
                Control::Extrapolate
            ));
            assert_eq!(state.rank, expected_rank);
        }
        let (mut state, mut work) = mutation_state::<4>();
        state.ertest = 0.375;
        work.segments[1].b = 0.5;
        let old = work.segments[0];
        assert!(matches!(
            state.prepare(&work, old, 0.125, 0.25).unwrap(),
            Control::Extrapolate
        ));
        assert_eq!(state.index, 0);
    }

    #[test]
    fn extrapolation_stagnation_requires_six_strictly_small_errors() {
        for (count, error, sum, stops) in [
            (4, 0.0005, 1.0, false),
            (5, 0.0005, 1.0, true),
            (6, 0.0005, 1.0, true),
            (5, 0.001, 1.0, false),
            (5, 0.002, 1.0, false),
            (5, 0.001, 2.0, true),
        ] {
            let (mut state, work) = mutation_state::<4>();
            state.ktmin = count;
            state.output.abserr = error;
            state.errsum = sum;
            assert_eq!(state.extrapolate(&options(1e-10), &work).unwrap(), stops);
            assert_eq!(
                state.output.status,
                if stops {
                    Status::NoConvergence
                } else {
                    Converged
                }
            );
            assert_eq!(state.ktmin, count + 1);
        }
    }

    #[test]
    fn equal_epsilon_error_keeps_the_previous_estimate() {
        let (mut state, work) = mutation_state::<4>();
        // The first push has insufficient history and returns MAX error.
        state.output.value = 7.0;
        assert!(!state.extrapolate(&options(0.01), &work).unwrap());
        assert_eq!(state.output.value.to_bits(), 7.0_f64.to_bits());
        assert_eq!(state.ktmin, 1);
    }

    #[test]
    fn finish_adds_correction_and_compares_relative_errors_strictly() {
        for (value, area, error, sum, correction, expected_value, expected_error) in [
            (2.0, 4.0, 0.125, 0.5, 0.125, 2.0_f64, 0.25_f64),
            (2.0, 4.0, 0.25, 0.5, 0.125, 8.0, 0.5),
            (0.0, 4.0, 0.125, 0.5, 0.125, 0.0, 0.25),
            (2.0, 0.0, 0.125, 0.5, 0.125, 2.0, 0.25),
            (0.0, 4.0, 0.5, 0.5, 0.0, 0.0, 0.5),
        ] {
            let (mut state, work) = mutation_state::<4>();
            state.output.value = value;
            state.output.abserr = error;
            state.area = area;
            state.errsum = sum;
            state.correc = correction;
            state.ierro = true;
            state.selection.positive = false;
            let mut first = estimate(1.0, 1.0, 2.0);
            first.resabs = 1024.0;
            let result = state.finish(first, &work).unwrap();
            assert_eq!(
                (result.value.to_bits(), result.abserr.to_bits()),
                (expected_value.to_bits(), expected_error.to_bits())
            );
            assert_eq!((result.status, result.steps), (Roundoff, 4));
        }
    }

    #[test]
    fn finish_divergence_boundaries_are_strict() {
        for (value, area, sum, positive, resabs, divergent) in [
            (1.0, 100.0, 0.5, true, 100.0, false),
            (0.5, 100.0, 0.5, true, 100.0, true),
            (100.0, 1.0, 0.5, true, 100.0, false),
            (128.0, 1.0, 0.5, true, 100.0, true),
            (2.0, 1.0, 1.0, true, 100.0, false),
            (2.0, 1.0, 2.0, true, 100.0, true),
            (1.0, 0.5, 1.0, false, 100.0, false),
            (2.0, 0.5, 1.0, false, 100.0, true),
        ] {
            let (mut state, work) = mutation_state::<4>();
            state.output.value = value;
            state.output.abserr = 0.125;
            state.area = area;
            state.errsum = sum;
            state.selection.positive = positive;
            let mut first = estimate(1.0, 1.0, 2.0);
            first.resabs = resabs;
            let result = state.finish(first, &work).unwrap();
            assert_eq!(result.status, if divergent { Divergent } else { Converged });
            assert_eq!(result.value.to_bits(), value.to_bits());
        }
    }
}
