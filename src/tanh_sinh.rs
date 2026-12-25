//! Tanh-sinh (double exponential) integration over a finite range.

use crate::outcome::{check_finite_limits, eval};
use crate::{Error, Float, Integral, Options, Status};

/// Computes the area under a curve on a finite interval when the curve may blow up at an end.
/// It never calls `f` at the ends.
///
/// Integrates `f` using `x = c + h tanh(pi/2 sinh(t))`.
///
/// The trapezoid step starts at one and halves at each level, reusing the
/// previous sum. Nodes are computed from their distance to the nearer limit;
/// neither endpoint is evaluated. Below a distance of `sqrt(T::EPSILON)`
/// times the half-width, a growing, integrable endpoint power is continued
/// from three interior samples. This avoids losing singular tails when nodes
/// round to a nonzero limit. Other tails use direct evaluations. The tails
/// stop when the distance vanishes
/// or the weight falls below the smallest normal value of `T`.
///
/// Successive level differences estimate the absolute error. The result has
/// status [`Status::Converged`] when this meets `options.tolerance(value)`, or
/// [`Status::EvaluationLimit`] with the last completed level if the next level
/// would exceed the evaluation budget. `steps` counts completed levels.
/// Reversed limits negate the value.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/tanh_sinh.yaml` for source/read status.
/// The pi constant is converted from `f64` to `T`; node transforms then use `T`.
///
/// Use this on finite intervals, including integrable endpoint singularities;
/// use [`crate::qags()`] for adaptive bisection with extrapolation instead.
/// `a` and `b` must be finite and in the argument units of `f`; endpoints are skipped.
/// The integral and `epsabs` have units of `f(x)` times `x`; `epsrel` is unitless.
/// Use [`Options::validate`] for tolerance ranges and a positive evaluation budget.
/// Reversed limits negate the result; equal limits give zero without evaluating `f`.
/// Do not pass infinite limits here; check the returned convergence status.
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
/// use ricemath_quad::{Options, tanh_sinh};
/// let result = tanh_sinh(|x: f64| x * x, 0.0, 1.0, &Options::default()).unwrap();
/// assert!(result.is_converged());
/// assert!((result.value - 1.0 / 3.0).abs() <= Options::<f64>::default().tolerance(result.value));
/// ```
///
/// # How it fits
/// The method is [tanh-sinh quadrature](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature), also called the double exponential rule: a change of variable that gives the ends almost no weight, then a trapezoid sum.
/// Use [`qags`](fn@crate::qags) for adaptive splitting. Use [`exp_sinh`](fn@crate::exp_sinh) or [`sinh_sinh`](fn@crate::sinh_sinh) when an end is infinite.
///
/// # See also
///
/// [`crate::exp_sinh()`] handles a half-line; [`crate::sinh_sinh()`] handles the whole line.
///
/// # References
///
/// - Method: `docs/methods/tanh_sinh.md#tanh_sinh`.
/// - Takahasi 1973, Double Exponential Formulas for Numerical Integration (algorithm; locator: missing; read: none).
/// - SciPy developers, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (see-also; locator: missing; read: none).
/// - Source gap: only a paper that nobody read; derivation of the level rule is not written.
pub fn tanh_sinh<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    check_finite_limits(a, b)?;
    let mut result = unconverged();
    if a == b {
        result.abserr = T::ZERO;
        result.status = Status::Converged;
        return Ok(result);
    }
    let (lo, hi, sign) = if a < b {
        (a, b, T::ONE)
    } else {
        (b, a, -T::ONE)
    };
    let half = hi * T::HALF - lo * T::HALF;
    let center = lo * T::HALF + hi * T::HALF;
    let pi = T::from_f64(core::f64::consts::PI);
    let radius = half * T::EPSILON.sqrt();
    let mut tails = [Tail::default(); 2];
    let anchors = probe_points(lo, hi, radius);
    let probes: u32 = anchors
        .iter()
        .zip([lo, hi])
        .filter(|&(&anchor, endpoint)| anchor_usable(anchor, endpoint, lo, hi))
        .map(|_| 3_u32)
        .sum();
    let mut grid = Grid {
        lo,
        hi,
        half,
        pi,
        step: T::ONE,
        stride: 1,
    };
    loop {
        let first = result.steps == 0;
        grid.stride = if first { 1 } else { 2 };
        // Count the entire level before calling f, so a budget stop always
        // returns a completed level without spending calls on a partial sum.
        let needed =
            u32::from(first && center > lo && center < hi) + if first { probes } else { 0 };
        let Some(needed) = level_needed(
            &grid,
            tails,
            needed,
            options.max_evaluations - result.evaluations,
        ) else {
            return Ok(result);
        };
        if needed > options.max_evaluations - result.evaluations {
            return Ok(result);
        }
        let mut calls = 0;
        if first {
            fit_tails(&mut f, &mut tails, &anchors, (lo, hi), &mut calls)?;
        }
        let mut sum = T::ZERO;
        if first && center > lo && center < hi {
            sum = eval(&mut f, center)? * half * (pi * T::HALF);
            calls += 1;
        }
        let sum = level_sum(&mut f, &grid, tails, sum, &mut calls)?;
        let value = if first {
            sum
        } else {
            result.value * sign * T::HALF + grid.step * sum
        };
        let abserr = if first {
            T::MAX
        } else {
            (value * sign - result.value).abs()
        };
        result.value = value * sign;
        result.abserr = abserr;
        result.evaluations += calls;
        result.steps += 1;
        if !first && abserr <= options.tolerance(result.value) {
            result.status = Status::Converged;
            return Ok(result);
        }
        grid.step *= T::HALF;
    }
}

/// The result before any level: no value, largest error, budget status.
fn unconverged<T: Float>() -> Integral<T> {
    Integral {
        value: T::ZERO,
        abserr: T::MAX,
        evaluations: 0,
        steps: 0,
        status: Status::EvaluationLimit,
    }
}

/// The three probe points near each end of the range.
fn probe_points<T: Float>(lo: T, hi: T, radius: T) -> [(T, T, T); 2] {
    [(lo, T::ONE), (hi, -T::ONE)].map(|(endpoint, sign)| {
        let x = endpoint + sign * radius;
        let y = endpoint + sign * radius * T::from_u32(2);
        let z = endpoint + (y - endpoint) * T::from_u32(2);
        (x, y, z)
    })
}

/// Fits the endpoint tails whose probe points are usable; adds three calls for each fit.
fn fit_tails<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    tails: &mut [Tail<T>; 2],
    anchors: &[(T, T, T); 2],
    (lo, hi): (T, T),
    calls: &mut u32,
) -> Result<(), Error<T>> {
    for ((tail, &anchor), endpoint) in tails.iter_mut().zip(anchors).zip([lo, hi]) {
        if anchor_usable(anchor, endpoint, lo, hi) {
            let (x, y, z) = anchor;
            *tail = Tail::fit(&mut *f, x, y, z, endpoint)?;
            *calls += 3;
        }
    }
    Ok(())
}

/// The geometry of one trapezoid level.
struct Grid<T> {
    lo: T,
    hi: T,
    half: T,
    pi: T,
    step: T,
    stride: u32,
}

/// True when the three probe points of an endpoint are inside the range and the fit applies.
fn anchor_usable<T: Float>((x, y, z): (T, T, T), endpoint: T, lo: T, hi: T) -> bool {
    endpoint != T::ZERO && x > lo && x < hi && y > lo && y < hi && z > lo && z < hi && x != y
}

/// Counts the calls of a level before any is made; `None` when `budget` is exceeded.
fn level_needed<T: Float>(
    grid: &Grid<T>,
    tails: [Tail<T>; 2],
    start: u32,
    budget: u32,
) -> Option<u32> {
    let [t0, t1] = tails;
    let mut needed = start;
    let mut j = 1;
    while let Some((left, right, _, distance)) = node(
        grid.lo,
        grid.hi,
        grid.half,
        grid.pi,
        T::from_u32(j) * grid.step,
    ) {
        needed += u32::from(!t0.covers(distance) && left > grid.lo && left < grid.hi);
        needed += u32::from(!t1.covers(distance) && right > grid.lo && right < grid.hi);
        if needed > budget {
            return None;
        }
        j += grid.stride;
    }
    Some(needed)
}

/// The weighted sum of the new nodes of a level; adds the calls made to `calls`.
fn level_sum<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    grid: &Grid<T>,
    tails: [Tail<T>; 2],
    mut sum: T,
    calls: &mut u32,
) -> Result<T, Error<T>> {
    let mut j = 1;
    while let Some((left, right, weight, distance)) = node(
        grid.lo,
        grid.hi,
        grid.half,
        grid.pi,
        T::from_u32(j) * grid.step,
    ) {
        for (tail, x) in tails.into_iter().zip([left, right]) {
            if tail.covers(distance) {
                // Combine the power and weight in logarithms, avoiding an
                // overflowing extrapolated f at extremely small distances.
                sum += tail.value
                    * (tail.power * (distance.ln() - tail.radius.ln()) + weight.ln()).exp();
            } else if x > grid.lo && x < grid.hi {
                sum += eval(&mut *f, x)? * weight;
                *calls += 1;
            }
        }
        j += grid.stride;
    }
    Ok(sum)
}

// Use exp(-2u) to avoid the overflow in exp(u) * cosh(u).
fn node<T: Float>(lo: T, hi: T, half: T, pi: T, t: T) -> Option<(T, T, T, T)> {
    let q = (-pi * t.sinh()).exp();
    let denominator = T::ONE + q;
    let distance = half * ((q + q) / denominator);
    let weight = half * ((pi + pi) * t.cosh() * q / (denominator * denominator));
    if distance == T::ZERO || weight < T::MIN_POSITIVE {
        None
    } else {
        Some((lo + distance, hi - distance, weight, distance))
    }
}

// Fit only integrable growth; bounded or sign-changing tails stay direct.
#[derive(Clone, Copy)]
struct Tail<T> {
    radius: T,
    value: T,
    power: T,
}

impl<T: Float> Default for Tail<T> {
    fn default() -> Self {
        Self {
            radius: T::ZERO,
            value: T::ZERO,
            power: T::ZERO,
        }
    }
}

impl<T: Float> Tail<T> {
    fn covers(self, distance: T) -> bool {
        distance < self.radius
    }

    fn fit<F: FnMut(T) -> T>(f: &mut F, x: T, y: T, z: T, endpoint: T) -> Result<Self, Error<T>> {
        let value = eval(f, x)?;
        let outer = eval(f, y)?;
        let far = eval(f, z)?;
        let radius = (x - endpoint).abs();
        let ratio = outer / value;
        let power = ratio.ln() / ((y - endpoint).abs() / radius).ln();
        let outer_power = (far / outer).ln() / T::from_u32(2).ln();
        // Logarithmic factors do not have a stable local power. Continue only
        // a power that agrees across two adjacent scales within roundoff.
        if ratio > T::ZERO
            && power < -T::EPSILON.sqrt()
            && power > -T::ONE
            && (power - outer_power).abs() <= T::from_u32(64) * T::EPSILON.sqrt()
        {
            Ok(Self {
                radius,
                value,
                power,
            })
        } else {
            Ok(Self::default())
        }
    }
}

#[cfg(test)]
mod mutation_tests {
    use super::{Tail, anchor_usable, node};

    #[test]
    fn all_three_probes_must_be_strictly_inside() {
        assert!(anchor_usable((2.0_f64, 3.0, 4.0), 1.0, 1.0, 5.0));
        for anchor in [
            (1.0, 3.0, 4.0),
            (5.0, 3.0, 4.0),
            (2.0, 1.0, 4.0),
            (2.0, 5.0, 4.0),
            (2.0, 3.0, 1.0),
            (2.0, 3.0, 5.0),
        ] {
            assert!(!anchor_usable(anchor, 1.0, 1.0, 5.0));
        }
    }

    #[test]
    fn tail_radius_is_strict() {
        let tail = Tail {
            radius: 1.0_f64,
            value: 1.0,
            power: -0.5,
        };
        assert!(tail.covers(0.5));
        assert!(!tail.covers(1.0));
        assert!(!tail.covers(2.0));
        assert!(!Tail::<f64>::default().covers(0.0));
    }

    #[test]
    fn fit_accepts_only_stable_integrable_growth() {
        // Each triple is a prescribed integrand at distances 1, 2, 4.
        for (values, accepted) in [
            ([1.0, libm::sqrt(0.5), 0.5], true),
            ([-1.0, -libm::sqrt(0.5), -0.5], true),
            ([1.0, 0.5, 0.25], false),  // Nonintegrable power -1.
            ([1.0, 1.0, 1.0], false),   // Bounded constant.
            ([1.0, 2.0, 4.0], false),   // Decaying toward the endpoint.
            ([1.0, -0.5, 0.25], false), // Sign changes.
            ([1.0, 0.0, 0.0], false),
            ([1.0, 0.75, 0.25], false), // Inconsistent adjacent powers.
            ([1.0, 0.75, 0.75], false),
        ] {
            let mut calls = 0;
            let tail = Tail::fit(
                &mut |_| {
                    let v = values[calls];
                    calls += 1;
                    v
                },
                1.0,
                2.0,
                4.0,
                0.0,
            )
            .unwrap();
            assert_eq!(calls, 3);
            assert_eq!(tail.radius, if accepted { 1.0 } else { 0.0 }, "{values:?}");
            if accepted {
                assert_eq!(tail.value.to_bits(), values[0].to_bits());
                assert!((tail.power + 0.5).abs() < f64::EPSILON);
            }
        }
    }

    #[test]
    fn boundary_power_is_not_extrapolated() {
        // A growth exponent exactly at sqrt(epsilon) is excluded.
        let ratio = 1.0 - 2.0_f64.powi(-28);
        let y = libm::exp(-libm::log(ratio) * 2.0_f64.powi(26));
        let mut values = [1.0, ratio, ratio * ratio].into_iter();
        let tail = Tail::fit(&mut |_| values.next().unwrap(), 1.0, y, 2.0 * y, 0.0).unwrap();
        assert_eq!(tail.radius, 0.0);
    }

    #[test]
    fn node_stops_for_zero_distance_or_subnormal_weight() {
        assert!(node(0.0_f64, 2.0, 1.0, core::f64::consts::PI, 1000.0).is_none());
        // At t=0, pi=1/2 gives weight=half/4 and distance=half exactly.
        assert!(node(0.0_f64, 2.0, f64::MIN_POSITIVE, 0.5, 0.0).is_none());
        let half = 4.0 * f64::MIN_POSITIVE;
        let (left, right, weight, distance) = node(0.0, 2.0, half, 0.5, 0.0).unwrap();
        assert_eq!(weight, f64::MIN_POSITIVE);
        assert_eq!(distance, half);
        assert_eq!(left, half);
        assert_eq!(right, 2.0);
    }
}
