//! Integrals in 2 and more dimensions.
//!
//! Row QUAD-CUBATURE-RS. Signatures: [`cubature`], [`genz_malik_rule`], [`genz_malik_box`],
//! [`nested2`], [`nested3`], [`triangle_sym2`], [`tetrahedron_sym2`], [`triangle_gauss`],
//! [`tetrahedron_gauss`]. Specs: `spec/cubature.yaml` and the other `spec/*.yaml` of the row.
//!
//! # Method
//!
//! The adaptive routine uses a fully symmetric rule of degree 7 with an embedded rule of
//! degree 5 on boxes of 2 to 8 dimensions (the pair of Genz and Malik, cited by name only:
//! no source text was read). On the reference box `[-1, 1]^n` the points are the centre,
//! `+-sqrt(a) e_i`, `+-sqrt(b) e_i`, `+-sqrt(b) (e_i +- e_j)` and the `2^n` vertices
//! `+-sqrt(c) (1, ..., 1)`. The weights follow from the moment equations of the monomials
//! `1, x^2, x^4, x^2 y^2, x^6, x^4 y^2, x^2 y^2 z^2` (degree 7) and `1, x^2, x^4, x^2 y^2`
//! (degree 5, without the vertices). These equations leave one free number; the crate fixes
//! `c = 9/19`, which gives `b = 9/10` and `a = 9/70`. The generator
//! `tools/oracle/gen_cubature.py` solves the equations in exact rational arithmetic, and
//! `tests/cubature.rs` compares the weights of this module with it.
//! The error estimate of a box is `|I7 - I5|`. The box that has the largest error estimate is
//! split along the axis with the largest fourth difference
//! `|f(+r3) + f(-r3) - 2 f(0) - (b/a) (f(+r2) + f(-r2) - 2 f(0))|`.
//!
//! # Infinite ranges
//!
//! An axis with an infinite limit is mapped to a finite parameter range `t`:
//! `[a, inf)`: `x = a + t / (1 - t)`, `t` in `[0, 1)`; `(-inf, b]`: `x = b - t / (1 - t)`;
//! `(-inf, inf)`: `x = t / (1 - t^2)`, `t` in `(-1, 1)`. The integrand is multiplied by the
//! derivative `dx/dt` (`1 / (1 - t)^2`, and `(1 + t^2) / (1 - t^2)^2`). No node is on the end
//! of the range. The integrand must decay at least like `|x|^(-1 - s)`, `s > 0`, for the
//! rule to converge.
//!
//! # Which method for which dimension
//!
//! A rule application costs `2^n + 2 n^2 + 2 n + 1` calls (401 at n = 8) and the number of
//! boxes needed grows quickly with `n`. Up to `n = 5` or 6 for smooth integrands use
//! [`cubature`]. Above 6 dimensions, or when the integrand is rough, the quasi-Monte Carlo
//! library `qmc` is the better choice; this crate does not call it.
//!
//! # Uncertainty variants
//!
//! There is no `_u` function. A first-order uncertainty rule needs the derivatives of the
//! integrand with respect to its inputs; the closures here give values only, and the crate
//! has no `_u` family to follow (the one-dimensional routines have none either).
//!
//! # Units
//!
//! Coordinates use the units of the limits and the integrand uses its own units; the value
//! and `epsabs` use their product times the product of the coordinate units. `epsrel` is
//! dimensionless.

use core::cell::Cell;

use crate::qag::qag;
use crate::{Error, Float, Integral, Options, Pair, Status, Workspace, gauss_legendre};

/// The largest dimension of [`cubature`].
pub const MAX_DIMENSION: usize = 8;

/// Memory of one box of the adaptive list. The caller gives a slice of these.
///
/// A box holds its centre and half widths in the parameter space of the rule, and the value,
/// the error estimate and the split axis of its last rule application.
#[derive(Clone, Copy, Debug)]
pub struct CubBox<T> {
    center: [T; MAX_DIMENSION],
    half: [T; MAX_DIMENSION],
    value: T,
    error: T,
    axis: usize,
}

impl<T: Float> CubBox<T> {
    /// An empty box, to fill a slice for [`cubature`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::cubature::CubBox;
    /// let boxes = [CubBox::<f64>::new(); 64];
    /// assert_eq!(boxes.len(), 64);
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            center: [T::ZERO; MAX_DIMENSION],
            half: [T::ZERO; MAX_DIMENSION],
            value: T::ZERO,
            error: T::ZERO,
            axis: 0,
        }
    }
}

impl<T: Float> Default for CubBox<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// The squared radii and the weights of the pair of degree 7 and 5 for one dimension.
///
/// Weights are for the mean over the box (they sum to 1 over all points). The degree 7 rule
/// has the weights `w7` of the centre, the `a` points, the `b` axis points, the `b` pair
/// points and the vertices. The degree 5 rule has `w5` of the centre, the `a` points, the
/// `b` axis points and the `b` pair points. A weight is for one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GenzMalikRule<T> {
    /// The dimension, 2 to 8.
    pub dimension: usize,
    /// Squared radius `a` of the first axis points.
    pub a: T,
    /// Squared radius `b` of the second axis points and of the pair points.
    pub b: T,
    /// Squared radius `c` of the vertices.
    pub c: T,
    /// Degree 7 weights: centre, `a`, `b`, pairs, vertices.
    pub w7: [T; 5],
    /// Degree 5 weights: centre, `a`, `b`, pairs.
    pub w5: [T; 4],
}

fn frac<T: Float>(p: u32, q: u32) -> T {
    T::from_u32(p) / T::from_u32(q)
}

/// The weights of the pair of degree 7 and 5 in `n` dimensions, from the moment equations.
///
/// # Usage
///
/// `n` is the dimension and must be 2 to 8. The weights are computed in `T` from the radii
/// `a = 9/70`, `b = 9/10`, `c = 9/19` (see the module text). They are dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `n` is below 2 or above 8.
///
/// # Examples
///
/// ```
/// use ricemath_quad::cubature::genz_malik_rule;
/// let r = genz_malik_rule::<f64>(3).unwrap();
/// let points = 1.0 + 6.0 * 2.0 + 2.0 * 3.0 * 2.0 + 8.0;
/// assert!(points > 0.0 && (r.w7[0] - r.w5[0]).abs() > 0.0);
/// assert!(genz_malik_rule::<f64>(1).is_err());
/// ```
pub fn genz_malik_rule<T: Float>(n: usize) -> Result<GenzMalikRule<T>, Error<T>> {
    if !(2..=MAX_DIMENSION).contains(&n) {
        return Err(Error::InvalidInput {
            reason: "the dimension must be 2 to 8",
        });
    }
    let nn = T::from_u32(u32::try_from(n).unwrap_or(2));
    let vertices = T::from_u32(1_u32 << n);
    let one = T::ONE;
    let (a, b, c): (T, T, T) = (frac(9, 70), frac(9, 10), frac(9, 19));
    let four = T::from_u32(4);
    let np = four * (nn - one); // points with a nonzero first coordinate: pairs
    // degree 7: x^2 y^2 z^2, then x^2 y^2 give the vertex and pair weights.
    let v5 = one / (T::from_u32(27) * c * c * c);
    let w4 = (frac::<T>(1, 9) - one / (T::from_u32(27) * c)) / (four * b * b);
    let r2 = frac::<T>(1, 3) - np * b * w4 - c * v5;
    let r4 = frac::<T>(1, 5) - np * b * b * w4 - c * c * v5;
    let det = a * b * (b - a);
    let two = T::from_u32(2);
    let w2 = (r2 * b * b - b * r4) / det / two;
    let w3 = (a * r4 - a * a * r2) / det / two;
    let w5v = v5 / vertices;
    let w1 = one - two * nn * (w2 + w3) - two * nn * (nn - one) * w4 - vertices * w5v;
    // degree 5 without the vertices.
    let p4 = one / (T::from_u32(36) * b * b);
    let s2 = frac::<T>(1, 3) - np * b * p4;
    let s4 = frac::<T>(1, 5) - np * b * b * p4;
    let q2 = (s2 * b * b - b * s4) / det / two;
    let q3 = (a * s4 - a * a * s2) / det / two;
    let q1 = one - two * nn * (q2 + q3) - two * nn * (nn - one) * p4;
    Ok(GenzMalikRule {
        dimension: n,
        a,
        b,
        c,
        w7: [w1, w2, w3, w4, w5v],
        w5: [q1, q2, q3, p4],
    })
}

/// How an axis is mapped from the parameter `t` to the coordinate.
#[derive(Clone, Copy)]
enum Axis {
    Finite,
    Upper,
    Lower,
    Whole,
}

struct Mapping<T> {
    n: usize,
    kind: [Axis; MAX_DIMENSION],
    base: [T; MAX_DIMENSION],
}

fn checked<T: Float>(x: T, v: T) -> Result<T, Error<T>> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NonFiniteValue { x, value: v })
    }
}

impl<T: Float> Mapping<T> {
    /// The integrand at the parameter point `t`, times the derivative of the mapping.
    fn eval<F: FnMut(&[T]) -> T>(&self, f: &mut F, t: &[T]) -> Result<T, Error<T>> {
        let mut x = [T::ZERO; MAX_DIMENSION];
        let mut jac = T::ONE;
        for i in 0..self.n {
            let ti = t[i];
            let one_m = T::ONE - ti;
            match self.kind[i] {
                Axis::Finite => x[i] = ti,
                Axis::Upper => {
                    x[i] = self.base[i] + ti / one_m;
                    jac *= T::ONE / (one_m * one_m);
                }
                Axis::Lower => {
                    x[i] = self.base[i] - ti / one_m;
                    jac *= T::ONE / (one_m * one_m);
                }
                Axis::Whole => {
                    let d = one_m * (T::ONE + ti);
                    x[i] = ti / d;
                    jac *= (T::ONE + ti * ti) / (d * d);
                }
            }
        }
        let v = f(&x[..self.n]);
        checked(x[0], v * jac).map_err(|e| match e {
            Error::NonFiniteValue { x, .. } => Error::NonFiniteValue { x, value: v * jac },
            other => other,
        })
    }
}

/// One application of the pair on a box: (degree 7 value, error estimate, split axis).
fn apply<T: Float, F: FnMut(&[T]) -> T>(
    map: &Mapping<T>,
    f: &mut F,
    rule: &GenzMalikRule<T>,
    center: &[T; MAX_DIMENSION],
    half: &[T; MAX_DIMENSION],
) -> Result<(T, T, usize), Error<T>> {
    let n = rule.dimension;
    let (r2, r3, r5) = (rule.a.sqrt(), rule.b.sqrt(), rule.c.sqrt());
    let ratio = rule.b / rule.a;
    let mut p = *center;
    let fc = map.eval(f, &p[..n])?;
    let (mut s2, mut s3, mut s4, mut s5) = (T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    let (mut best, mut axis) = (-T::ONE, 0);
    for i in 0..n {
        let mut pair = |r: T, p: &mut [T; MAX_DIMENSION]| -> Result<T, Error<T>> {
            p[i] = center[i] + r * half[i];
            let up = map.eval(f, &p[..n])?;
            p[i] = center[i] - r * half[i];
            let dn = map.eval(f, &p[..n])?;
            p[i] = center[i];
            Ok(up + dn)
        };
        let f2 = pair(r2, &mut p)?;
        let f3 = pair(r3, &mut p)?;
        s2 += f2;
        s3 += f3;
        let two = T::from_u32(2);
        let diff = ((f3 - two * fc) - ratio * (f2 - two * fc)).abs();
        if diff > best {
            best = diff;
            axis = i;
        }
    }
    for i in 0..n {
        for j in (i + 1)..n {
            for si in [T::ONE, -T::ONE] {
                for sj in [T::ONE, -T::ONE] {
                    p[i] = center[i] + si * r3 * half[i];
                    p[j] = center[j] + sj * r3 * half[j];
                    s4 += map.eval(f, &p[..n])?;
                }
            }
            p[i] = center[i];
            p[j] = center[j];
        }
    }
    for mask in 0_u32..(1_u32 << n) {
        for (i, pi) in p.iter_mut().enumerate().take(n) {
            let s = if (mask >> i) & 1 == 1 {
                T::ONE
            } else {
                -T::ONE
            };
            *pi = center[i] + s * r5 * half[i];
        }
        s5 += map.eval(f, &p[..n])?;
    }
    let w7 = rule.w7;
    let w5 = rule.w5;
    let mut vol = T::ONE;
    for h in half.iter().take(n) {
        vol *= T::from_u32(2) * *h;
    }
    let i7 = w7[0] * fc + w7[1] * s2 + w7[2] * s3 + w7[3] * s4 + w7[4] * s5;
    let i5 = w5[0] * fc + w5[1] * s2 + w5[2] * s3 + w5[3] * s4;
    Ok((vol * i7, (vol * (i7 - i5)).abs(), axis))
}

fn points<T: Float>(n: usize) -> u32 {
    let n = u32::try_from(n).unwrap_or(2);
    (1_u32 << n) + 2 * n * n + 2 * n + 1
}

fn build_mapping<T: Float>(
    lower: &[T],
    upper: &[T],
) -> Result<(Mapping<T>, [T; MAX_DIMENSION], [T; MAX_DIMENSION], T), Error<T>> {
    let n = lower.len();
    if n != upper.len() || !(2..=MAX_DIMENSION).contains(&n) {
        return Err(Error::InvalidInput {
            reason: "lower and upper need the same length, 2 to 8",
        });
    }
    let mut map = Mapping {
        n,
        kind: [Axis::Finite; MAX_DIMENSION],
        base: [T::ZERO; MAX_DIMENSION],
    };
    let (mut c, mut h) = ([T::ZERO; MAX_DIMENSION], [T::ZERO; MAX_DIMENSION]);
    let mut sign = T::ONE;
    for i in 0..n {
        let (lo, hi) = (lower[i], upper[i]);
        if lo.is_nan() || hi.is_nan() || lo == T::INFINITY || hi == -T::INFINITY {
            return Err(Error::InvalidInput {
                reason: "a limit is NaN, or a lower limit is +infinity, or an upper limit is -infinity",
            });
        }
        match (lo.is_finite(), hi.is_finite()) {
            (true, true) => {
                let (l, u) = if lo <= hi { (lo, hi) } else { (hi, lo) };
                if lo > hi {
                    sign = -sign;
                }
                c[i] = (l + u) * T::HALF;
                h[i] = (u - l) * T::HALF;
            }
            (true, false) => {
                map.kind[i] = Axis::Upper;
                map.base[i] = lo;
                c[i] = T::HALF;
                h[i] = T::HALF;
            }
            (false, true) => {
                map.kind[i] = Axis::Lower;
                map.base[i] = hi;
                c[i] = T::HALF;
                h[i] = T::HALF;
            }
            (false, false) => {
                map.kind[i] = Axis::Whole;
                c[i] = T::ZERO;
                h[i] = T::ONE;
            }
        }
    }
    Ok((map, c, h, sign))
}

/// The result of one application of the pair of degree 7 and 5 on one box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxEstimate<T> {
    /// The degree 7 value.
    pub value: T,
    /// The error estimate `|I7 - I5|`.
    pub error: T,
    /// The axis (0 based) with the largest fourth difference.
    pub axis: usize,
    /// The number of calls of the integrand.
    pub evaluations: u32,
}

/// One application of the degree 7 rule (with the degree 5 rule for the error) on a finite box.
///
/// # Usage
///
/// `lower` and `upper` are the box corners, 2 to 8 finite entries each, in coordinate units;
/// `lower[i] > upper[i]` reverses the sign. The integrand takes the point as a slice.
/// The rule is exact for every polynomial of total degree 7 or less.
///
/// # Errors
///
/// [`Error::InvalidInput`] for lengths that differ or are outside 2 to 8, or an infinite or
/// NaN limit; [`Error::NonFiniteValue`] when the integrand is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_quad::cubature::genz_malik_box;
/// let r = genz_malik_box(|x: &[f64]| x[0] * x[1], &[0.0, 0.0], &[1.0, 2.0]).unwrap();
/// assert!((r.value - 1.0).abs() < 1e-14);
/// assert_eq!(r.evaluations, 17);
/// ```
pub fn genz_malik_box<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    lower: &[T],
    upper: &[T],
) -> Result<BoxEstimate<T>, Error<T>> {
    if lower.iter().chain(upper).any(|v| !v.is_finite()) {
        return Err(Error::InvalidInput {
            reason: "the limits must be finite",
        });
    }
    let (map, c, h, sign) = build_mapping(lower, upper)?;
    let rule = genz_malik_rule::<T>(lower.len())?;
    let (v, e, axis) = apply(&map, &mut f, &rule, &c, &h)?;
    Ok(BoxEstimate {
        value: sign * v,
        error: e,
        axis,
        evaluations: points::<T>(lower.len()),
    })
}

/// Adaptive integration over a box of 2 to 8 dimensions.
///
/// # Usage
///
/// Plain call: `cubature(f, &lower, &upper, &Options::default(), &mut boxes)`, where `boxes`
/// is a slice of [`CubBox`] that you own (its length is the largest number of boxes; no
/// allocation inside). Each step splits the box with the largest error estimate along the axis
/// with the largest fourth difference. Limits may be infinite (see the module text). The result
/// is the sum of the box values; `abserr` is the sum of the box error estimates `|I7 - I5|`.
/// `evaluations` counts calls; `steps` is the number of boxes. Reversed limits give the
/// negative. Stops with the best value and [`Status::SubdivisionLimit`] when the slice is full
/// or [`Status::EvaluationLimit`] when the next two rule applications would exceed
/// `options.max_evaluations`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: invalid options; `lower` and `upper` of different length or outside
/// 2 to 8; a NaN limit; an empty `boxes`; `max_evaluations` below one rule application.
/// [`Error::NonFiniteValue`]: the integrand (times the mapping derivative) is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{Options, cubature::{cubature, CubBox}};
/// let mut boxes = [CubBox::<f64>::new(); 200];
/// let r = cubature(|x: &[f64]| (x[0] + x[1]).exp(), &[0.0, 0.0], &[1.0, 1.0],
///                  &Options::default(), &mut boxes).unwrap();
/// let exact = (1.0_f64.exp() - 1.0).powi(2);
/// assert!((r.value - exact).abs() < 1e-8);
/// ```
pub fn cubature<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    lower: &[T],
    upper: &[T],
    options: &Options<T>,
    boxes: &mut [CubBox<T>],
) -> Result<Integral<T>, Error<T>> {
    options.validate()?;
    let (map, c, h, sign) = build_mapping(lower, upper)?;
    let n = lower.len();
    let rule = genz_malik_rule::<T>(n)?;
    if boxes.is_empty() {
        return Err(Error::InvalidInput {
            reason: "boxes needs room for at least one box",
        });
    }
    let per = points::<T>(n);
    if per > options.max_evaluations {
        return Err(Error::InvalidInput {
            reason: "max_evaluations is below one rule application",
        });
    }
    let (v, e, axis) = apply(&map, &mut f, &rule, &c, &h)?;
    boxes[0] = CubBox {
        center: c,
        half: h,
        value: v,
        error: e,
        axis,
    };
    let mut len = 1;
    let mut evaluations = per;
    let status = loop {
        let (mut total, mut err, mut worst) = (T::ZERO, T::ZERO, 0);
        for (k, b) in boxes.iter().enumerate().take(len) {
            total += b.value;
            err += b.error;
            if b.error > boxes[worst].error {
                worst = k;
            }
        }
        if err <= options.tolerance(total) {
            break Status::Converged;
        }
        if len == boxes.len() {
            break Status::SubdivisionLimit;
        }
        if evaluations + 2 * per > options.max_evaluations {
            break Status::EvaluationLimit;
        }
        let parent = boxes[worst];
        let k = parent.axis;
        let nh = parent.half[k] * T::HALF;
        let (mut lo, mut hi) = (parent, parent);
        lo.half[k] = nh;
        hi.half[k] = nh;
        lo.center[k] = parent.center[k] - nh;
        hi.center[k] = parent.center[k] + nh;
        for child in [&mut lo, &mut hi] {
            let (v, e, ax) = apply(&map, &mut f, &rule, &child.center, &child.half)?;
            child.value = v;
            child.error = e;
            child.axis = ax;
        }
        evaluations += 2 * per;
        boxes[worst] = lo;
        boxes[len] = hi;
        len += 1;
    };
    let (mut total, mut err) = (T::ZERO, T::ZERO);
    for b in boxes.iter().take(len) {
        total += b.value;
        err += b.error;
    }
    Ok(Integral {
        value: sign * total,
        abserr: err,
        evaluations,
        steps: u32::try_from(len).unwrap_or(u32::MAX),
        status,
    })
}

/// Shared state of the nested one-dimensional integrations.
struct Nest<T> {
    err: Cell<Option<Error<T>>>,
    evals: Cell<u32>,
    abserr: Cell<T>,
    status: Cell<Status>,
}

impl<T: Float> Nest<T> {
    fn new() -> Self {
        Self {
            err: Cell::new(None),
            evals: Cell::new(0),
            abserr: Cell::new(T::ZERO),
            status: Cell::new(Status::Converged),
        }
    }

    /// One inner line integral from `lo` to `hi`; on a fault it records the error and gives 0.
    fn line<F: FnMut(T) -> T, const M: usize>(
        &self,
        f: F,
        lo: T,
        hi: T,
        options: &Options<T>,
        work: &mut Workspace<T, M>,
    ) -> T {
        if self.err.get().is_some() {
            return T::ZERO;
        }
        if !(lo.is_finite() && hi.is_finite()) {
            self.err.set(Some(Error::InvalidInput {
                reason: "a limit that is a function of the outer variables is not finite",
            }));
            return T::ZERO;
        }
        match qag(f, lo, hi, Pair::Gk21, options, work) {
            Ok(r) => {
                self.evals
                    .set(self.evals.get().saturating_add(r.evaluations));
                let width = (hi - lo).abs();
                self.abserr.set(self.abserr.get().max(r.abserr * width));
                if r.status != Status::Converged && self.status.get() == Status::Converged {
                    self.status.set(r.status);
                }
                r.value
            }
            Err(e) => {
                self.err.set(Some(e));
                T::ZERO
            }
        }
    }
}

fn nested_options<T: Float>(o: &Options<T>, span: T, levels: u32) -> Options<T> {
    let mut inner = *o;
    let share = T::from_u32(10 * levels);
    inner.epsabs = o.epsabs / share / span.max(T::MIN_POSITIVE.sqrt());
    inner.epsrel = (o.epsrel / share).max(T::from_u32(100) * T::EPSILON);
    inner
}

fn finish<T: Float>(
    nest: &Nest<T>,
    outer: Result<Integral<T>, Error<T>>,
    extra: u32,
) -> Result<Integral<T>, Error<T>> {
    let r = outer?;
    if let Some(e) = nest.err.get() {
        return Err(e);
    }
    let status = if r.status == Status::Converged {
        nest.status.get()
    } else {
        r.status
    };
    Ok(Integral {
        value: r.value,
        abserr: r.abserr + nest.abserr.get(),
        evaluations: nest.evals.get(),
        steps: r.steps + extra,
        status,
    })
}

/// Nested integration in 2 dimensions, with limits of `y` that are functions of `x`.
///
/// # Usage
///
/// Computes the integral over `x` from `a` to `b` of the integral over `y` from `lower(x)` to
/// `upper(x)` of `f(x, y)`. Both integrations use the Gauss-Kronrod pair of 21 points through
/// [`qag`]; `outer` and `inner` are the caller's work memory for the two levels. The
/// tolerances are shared: the inner level uses a tenth of `epsabs` (per unit of range) and
/// `epsrel`. `max_evaluations` limits each one-dimensional integration, not the total.
/// `evaluations` is the number of calls of `f`; `abserr` is the outer estimate plus the
/// largest inner estimate times its range. Reversed limits give the negative.
///
/// # Errors
///
/// [`Error::InvalidInput`]: invalid options, a non-finite `a`, `b`, `lower(x)` or `upper(x)`;
/// [`Error::NonFiniteValue`]: `f` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_quad::{Options, Workspace, cubature::nested2};
/// // The area of the triangle under y = x on [0, 1] is 1/2.
/// let r = nested2(|_x: f64, _y: f64| 1.0, 0.0, 1.0, |_| 0.0, |x| x,
///                 &Options::default(), &mut Workspace::<f64, 50>::new(),
///                 &mut Workspace::<f64, 50>::new()).unwrap();
/// assert!((r.value - 0.5).abs() < 1e-12);
/// ```
#[allow(clippy::too_many_arguments)]
pub fn nested2<T, F, G, H, const N: usize, const M: usize>(
    mut f: F,
    a: T,
    b: T,
    mut lower: G,
    mut upper: H,
    options: &Options<T>,
    outer: &mut Workspace<T, N>,
    inner: &mut Workspace<T, M>,
) -> Result<Integral<T>, Error<T>>
where
    T: Float,
    F: FnMut(T, T) -> T,
    G: FnMut(T) -> T,
    H: FnMut(T) -> T,
{
    options.validate()?;
    if !(a.is_finite() && b.is_finite()) {
        return Err(Error::InvalidInput {
            reason: "the limits must be finite",
        });
    }
    let nest = Nest::new();
    let io = nested_options(options, (b - a).abs(), 2);
    let mut oo = *options;
    oo.epsabs = options.epsabs * T::from_f64(0.9);
    oo.epsrel = (options.epsrel * T::from_f64(0.9)).max(T::from_u32(100) * T::EPSILON);
    let r = qag(
        |x| nest.line(|y| f(x, y), lower(x), upper(x), &io, inner),
        a,
        b,
        Pair::Gk21,
        &oo,
        outer,
    );
    finish(&nest, r, 0)
}

/// Nested integration in 3 dimensions: `y` between `ylo(x)` and `yhi(x)`, `z` between
/// `zlo(x, y)` and `zhi(x, y)`.
///
/// # Usage
///
/// As [`nested2`] with one more level and three work areas. `max_evaluations` limits each
/// one-dimensional integration. Cost grows as the cube of the one-dimensional cost.
///
/// # Errors
///
/// As [`nested2`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::{Options, Workspace, cubature::nested3};
/// // The volume of the corner of the cube with 0 <= z <= y <= x <= 1 is 1/6.
/// let mut w = (Workspace::<f64, 20>::new(), Workspace::<f64, 20>::new(),
///              Workspace::<f64, 20>::new());
/// let r = nested3(|_, _, _| 1.0, 0.0, 1.0, |_| 0.0, |x| x, |_, _| 0.0, |_, y| y,
///                 &Options::default(), &mut w.0, &mut w.1, &mut w.2).unwrap();
/// assert!((r.value - 1.0 / 6.0).abs() < 1e-12);
/// ```
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn nested3<T, F, G1, H1, G2, H2, const N: usize, const M: usize, const K: usize>(
    mut f: F,
    a: T,
    b: T,
    mut ylo: G1,
    mut yhi: H1,
    mut zlo: G2,
    mut zhi: H2,
    options: &Options<T>,
    outer: &mut Workspace<T, N>,
    middle: &mut Workspace<T, M>,
    inner: &mut Workspace<T, K>,
) -> Result<Integral<T>, Error<T>>
where
    T: Float,
    F: FnMut(T, T, T) -> T,
    G1: FnMut(T) -> T,
    H1: FnMut(T) -> T,
    G2: FnMut(T, T) -> T,
    H2: FnMut(T, T) -> T,
{
    options.validate()?;
    if !(a.is_finite() && b.is_finite()) {
        return Err(Error::InvalidInput {
            reason: "the limits must be finite",
        });
    }
    let nest = Nest::new();
    let io = nested_options(options, (b - a).abs(), 3);
    let mut oo = *options;
    oo.epsabs = options.epsabs * T::from_f64(0.9);
    oo.epsrel = (options.epsrel * T::from_f64(0.9)).max(T::from_u32(100) * T::EPSILON);
    let r = qag(
        |x| {
            let (lo, hi) = (ylo(x), yhi(x));
            nest.line(
                |y| nest.line(|z| f(x, y, z), zlo(x, y), zhi(x, y), &io, inner),
                lo,
                hi,
                &io,
                middle,
            )
        },
        a,
        b,
        Pair::Gk21,
        &oo,
        outer,
    );
    finish(&nest, r, 0)
}

fn check_finite_points<T: Float>(v: &[T]) -> Result<(), Error<T>> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            reason: "a vertex coordinate is not finite",
        })
    }
}

fn call<T: Float>(x: T, v: T) -> Result<T, Error<T>> {
    checked(x, v)
}

/// Degree 2 symmetric rule on a triangle: the three edge midpoints with equal weights.
///
/// # Usage
///
/// `v` holds the three vertices `[x, y]` in coordinate units. The result has the units of `f`
/// times the area. Exact for polynomials of total degree 2 or less (the weights follow from the
/// moments `E[l_i^2] = 1/6` and `E[l_i l_j] = 1/12` of the barycentric coordinates). Three
/// calls. A degenerate triangle gives 0. Use [`triangle_gauss`] for higher degree.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite vertex; [`Error::NonFiniteValue`] when `f` is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_quad::cubature::triangle_sym2;
/// let v = triangle_sym2(|x: f64, y: f64| x * y, [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]).unwrap();
/// assert!((v - 1.0 / 24.0).abs() < 1e-15);
/// ```
pub fn triangle_sym2<T: Float, F: FnMut(T, T) -> T>(
    mut f: F,
    v: [[T; 2]; 3],
) -> Result<T, Error<T>> {
    check_finite_points(&[v[0][0], v[0][1], v[1][0], v[1][1], v[2][0], v[2][1]])?;
    let area = triangle_area(&v);
    let mut s = T::ZERO;
    for (p, q) in [(0, 1), (1, 2), (0, 2)] {
        let (x, y) = ((v[p][0] + v[q][0]) * T::HALF, (v[p][1] + v[q][1]) * T::HALF);
        s += call(x, f(x, y))?;
    }
    Ok(area * s / T::from_u32(3))
}

fn triangle_area<T: Float>(v: &[[T; 2]; 3]) -> T {
    let d = (v[1][0] - v[0][0]) * (v[2][1] - v[0][1]) - (v[2][0] - v[0][0]) * (v[1][1] - v[0][1]);
    d.abs() * T::HALF
}

/// Degree 2 symmetric rule on a tetrahedron: four points `(1 - 3 s, s, s, s)` in barycentric
/// coordinates with `s = (5 - sqrt 5) / 20` and equal weights.
///
/// # Usage
///
/// `v` holds the four vertices `[x, y, z]`. The result has the units of `f` times the volume.
/// Exact for polynomials of total degree 2 or less; `s` solves `12 s^2 - 6 s + 3/5 = 0`
/// (`E[l_i^2] = 1/10`). Four calls.
///
/// # Errors
///
/// As [`triangle_sym2`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::cubature::tetrahedron_sym2;
/// let v = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// let r = tetrahedron_sym2(|x: f64, y: f64, z: f64| x + y + z, v).unwrap();
/// assert!((r - 0.125).abs() < 1e-15);
/// ```
pub fn tetrahedron_sym2<T: Float, F: FnMut(T, T, T) -> T>(
    mut f: F,
    v: [[T; 3]; 4],
) -> Result<T, Error<T>> {
    for p in &v {
        check_finite_points(p)?;
    }
    let vol = tetra_volume(&v);
    let s = (T::from_u32(5) - T::from_u32(5).sqrt()) / T::from_u32(20);
    let big = T::ONE - T::from_u32(3) * s;
    let mut sum = T::ZERO;
    for hot in 0..4 {
        let mut p = [T::ZERO; 3];
        for (k, vk) in v.iter().enumerate() {
            let w = if k == hot { big } else { s };
            for d in 0..3 {
                p[d] += w * vk[d];
            }
        }
        sum += call(p[0], f(p[0], p[1], p[2]))?;
    }
    Ok(vol * sum / T::from_u32(4))
}

fn tetra_volume<T: Float>(v: &[[T; 3]; 4]) -> T {
    let a = [v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]];
    let b = [v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]];
    let c = [v[3][0] - v[0][0], v[3][1] - v[0][1], v[3][2] - v[0][2]];
    let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    det.abs() / T::from_u32(6)
}

/// Gauss-Legendre rule on a triangle (collapsed square), `order` points per direction.
///
/// # Usage
///
/// `order` is any order of [`crate::GAUSS_LEGENDRE_ORDERS`]. The unit square is mapped to the
/// triangle with `x = u`, `y = s (1 - u)` and the factor `(1 - u)`. Exact for polynomials of total
/// degree `2 * order - 2` or less. `order^2` calls. The result has the units of `f` times area.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a non-finite vertex or an order without a table;
/// [`Error::NonFiniteValue`] when `f` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_quad::cubature::triangle_gauss;
/// let v = triangle_gauss(|x: f64, y: f64| x * x * y, [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], 3).unwrap();
/// assert!((v - 1.0 / 60.0).abs() < 1e-15);
/// ```
pub fn triangle_gauss<T: Float, F: FnMut(T, T) -> T>(
    mut f: F,
    v: [[T; 2]; 3],
    order: u32,
) -> Result<T, Error<T>> {
    check_finite_points(&[v[0][0], v[0][1], v[1][0], v[1][1], v[2][0], v[2][1]])?;
    let det = triangle_area(&v) * T::from_u32(2);
    let fault: Cell<Option<Error<T>>> = Cell::new(None);
    let keep = |r: Result<T, Error<T>>| match r {
        Ok(x) => x,
        Err(e) => {
            if fault.get().is_none() {
                fault.set(Some(e));
            }
            T::ZERO
        }
    };
    let total = gauss_legendre(
        |u| {
            let w = T::ONE - u;
            keep(gauss_legendre(
                |t| {
                    let s = t * w;
                    let x = v[0][0] + u * (v[1][0] - v[0][0]) + s * (v[2][0] - v[0][0]);
                    let y = v[0][1] + u * (v[1][1] - v[0][1]) + s * (v[2][1] - v[0][1]);
                    keep(call(x, f(x, y))) * w
                },
                T::ZERO,
                T::ONE,
                order,
            ))
        },
        T::ZERO,
        T::ONE,
        order,
    );
    if let Some(e) = fault.get() {
        return Err(e);
    }
    Ok(total? * det)
}

/// Gauss-Legendre rule on a tetrahedron (collapsed cube), `order` points per direction.
///
/// # Usage
///
/// Like [`triangle_gauss`] with `x = u`, `y = s (1 - u)`, `z = t (1 - u)(1 - s)` and the factor
/// `(1 - u)^2 (1 - s)`. Exact for polynomials of total degree `2 * order - 3` or less.
/// `order^3` calls. The result has the units of `f` times volume.
///
/// # Errors
///
/// As [`triangle_gauss`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::cubature::tetrahedron_gauss;
/// let v = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// let r = tetrahedron_gauss(|x: f64, y: f64, z: f64| x * y * z, v, 3).unwrap();
/// assert!((r - 1.0 / 720.0).abs() < 1e-15);
/// ```
pub fn tetrahedron_gauss<T: Float, F: FnMut(T, T, T) -> T>(
    mut f: F,
    v: [[T; 3]; 4],
    order: u32,
) -> Result<T, Error<T>> {
    for p in &v {
        check_finite_points(p)?;
    }
    let det = tetra_volume(&v) * T::from_u32(6);
    let fault: Cell<Option<Error<T>>> = Cell::new(None);
    let keep = |r: Result<T, Error<T>>| match r {
        Ok(x) => x,
        Err(e) => {
            if fault.get().is_none() {
                fault.set(Some(e));
            }
            T::ZERO
        }
    };
    let total = gauss_legendre(
        |u| {
            let wu = T::ONE - u;
            keep(gauss_legendre(
                |s0| {
                    let s = s0 * wu;
                    let wv = T::ONE - s0;
                    keep(gauss_legendre(
                        |t0| {
                            let t = t0 * wu * wv;
                            let mut p = [T::ZERO; 3];
                            for d in 0..3 {
                                p[d] = v[0][d]
                                    + u * (v[1][d] - v[0][d])
                                    + s * (v[2][d] - v[0][d])
                                    + t * (v[3][d] - v[0][d]);
                            }
                            keep(call(p[0], f(p[0], p[1], p[2]))) * wu * wu * wv
                        },
                        T::ZERO,
                        T::ONE,
                        order,
                    ))
                },
                T::ZERO,
                T::ONE,
                order,
            ))
        },
        T::ZERO,
        T::ONE,
        order,
    );
    if let Some(e) = fault.get() {
        return Err(e);
    }
    Ok(total? * det)
}
