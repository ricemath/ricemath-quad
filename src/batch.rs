//! Allocation-free batches with the arithmetic order of the scalar rules.
pub(crate) mod kernel;
use crate::{Error, Float, outcome::check_finite_limits, tables};
use core::fmt;
/// Maximum number of lanes in a stack chunk.
pub const BATCH_CHUNK: usize = 64;
/// A batch shape error, detected before evaluating any lane.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// An argument has the wrong number of lanes.
    LengthMismatch {
        /// Name of the argument.
        argument: &'static str,
        /// Required length.
        expected: usize,
        /// Supplied length.
        found: usize,
    },
    /// Samples cannot be divided into the requested series.
    SampleLayout {
        /// Number of supplied samples.
        len: usize,
        /// Number of requested series.
        series: usize,
    },
}
#[rustfmt::skip]
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { argument, expected, found } =>
                write!(f, "{argument}: expected {expected} lanes, found {found}"),
            Self::SampleLayout { len, series } => write!(f, "cannot divide {len} samples into {series} series"),
        }
    }
}
impl core::error::Error for BatchError {}
/// The lane kernel used by this build.
/// ```
/// assert!(matches!(ricemath_quad::batch::batch_kernel(), "scalar" | "x86-64-v3 avx2"));
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    crate::simd::kernel_name()
}
/// Integrates each interval with one fixed Gauss-Legendre rule.
///
/// `f(first, xs, values)` writes `values[i]` for lane `first + i` at `xs[i]`.
/// Slices have equal length, at most [`BATCH_CHUNK`]. Per node, calls visit
/// `centr - absc`, then `centr + absc`, in scalar table order; the centre is called once.
/// Finished lanes (error or equal limits) and lanes never started receive zero;
/// their values are ignored.
/// # Errors
/// Unequal `b` or `out` lengths return [`BatchError::LengthMismatch`] before any call.
/// ```
/// use ricemath_quad::batch::gauss_legendre_batch;
/// let mut out = [Ok(0.0_f64)];
/// gauss_legendre_batch(|_, xs, vs| vs.copy_from_slice(xs), &[0.0], &[2.0], 2, &mut out)?;
/// assert_eq!(out[0], Ok(2.0));
/// # Ok::<(), ricemath_quad::batch::BatchError>(())
/// ```
#[rustfmt::skip]
pub fn gauss_legendre_batch<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    mut f: F,
    a: &[T],
    b: &[T],
    n: u32,
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError> {
    for (argument, found) in [("b", b.len()), ("out", out.len())] {
        if found != a.len() {
            return Err(BatchError::LengthMismatch { argument, expected: a.len(), found });
        }
    }
    for (chunk, ((a, b), out)) in a
        .chunks(BATCH_CHUNK)
        .zip(b.chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
        .enumerate()
    {
        let first = chunk * BATCH_CHUNK;
        let Some((xs, ws)) = tables::gauss_legendre(n) else {
            out.fill(Err(Error::InvalidInput {
                reason: "no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)",
            }));
            continue;
        };
        let mut centr = [T::ZERO; BATCH_CHUNK];
        let (mut half, mut sum, mut minus, mut plus, mut f1, mut f2) = (centr, centr, centr, centr, centr, centr);
        let mut active = [false; BATCH_CHUNK];
        for (((((&a, &b), o), c), h), on) in a.iter().zip(b).zip(out.iter_mut())
            .zip(&mut centr).zip(&mut half).zip(&mut active) {
            *o = check_finite_limits(a, b).map(|()| T::ZERO);
            *on = o.is_ok() && a != b;
            if *on { *c = T::HALF * (a + b); *h = T::HALF * (b - a); }
        }
        let len = out.len();
        let (centr, half) = (centr.split_at(len).0, half.split_at(len).0);
        let (sum, _) = sum.split_at_mut(len);
        let (active, _) = active.split_at_mut(len);
        let (minus, _) = minus.split_at_mut(len);
        let (plus, _) = plus.split_at_mut(len);
        let (f1, _) = f1.split_at_mut(len);
        let (f2, _) = f2.split_at_mut(len);
        for (&x, &w) in xs.iter().zip(ws) {
            if !active.iter().any(|&v| v) { break; }
            let w = T::from_f64(w);
            if x == 0.0 {
                minus.copy_from_slice(centr);
                evaluate(&mut f, first, minus, f1, active, out);
                T::gl_add_centre(sum, w, f1);
            } else {
                T::gl_nodes(centr, half, T::from_f64(x), minus, plus);
                evaluate(&mut f, first, minus, f1, active, out);
                evaluate(&mut f, first, plus, f2, active, out);
                T::gl_add_pair(sum, w, f1, f2);
            }
        }
        for (((o, &on), &s), &h) in out.iter_mut().zip(active.iter()).zip(sum.iter()).zip(half) {
            if on { *o = Ok(s * h); }
        }
    }
    Ok(())
}
#[rustfmt::skip]
fn evaluate<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    f: &mut F, first: usize, xs: &mut [T], values: &mut [T],
    active: &mut [bool], out: &mut [Result<T, Error<T>>],
) {
    for (x, &on) in xs.iter_mut().zip(active.iter()) {
        if !on { *x = T::ZERO; }
    }
    f(first, xs, values);
    for (((&x, &v), on), o) in xs.iter().zip(values.iter()).zip(active).zip(out) {
        if *on && !v.is_finite() {
            *o = Err(Error::NonFiniteValue { x, value: v });
            *on = false;
        }
    }
}
/// Integrates sample-major series: `y[i * series + k]` is sample `i` of lane `k`.
/// # Errors
/// Returns [`BatchError`] for an invalid layout or unequal `dx` or `out` lengths.
/// Empty series and non-finite samples or spacing give per-lane scalar errors.
/// ```
/// let mut out = [Ok(0.0_f64)];
/// ricemath_quad::batch::trapezoid_batch(&[0.0, 2.0], 1, &[1.0], &mut out)?;
/// assert_eq!(out[0], Ok(1.0));
/// # Ok::<(), ricemath_quad::batch::BatchError>(())
/// ```
#[rustfmt::skip]
pub fn trapezoid_batch<T: Float>(y: &[T], series: usize, dx: &[T], out: &mut [Result<T, Error<T>>])
    -> Result<(), BatchError> { sampled(y, series, dx, out, false) }
/// Integrates sample-major series with the scalar Simpson rule and even-count correction.
/// One sample gives zero; two use the trapezoid rule.
/// # Errors
/// Returns [`BatchError`] for an invalid layout or unequal `dx` or `out` lengths.
/// Empty series and non-finite samples or spacing give per-lane scalar errors.
/// ```
/// let mut out = [Ok(0.0_f64)];
/// ricemath_quad::batch::simpson_batch(&[1.0, 1.0, 1.0], 1, &[1.0], &mut out)?;
/// assert_eq!(out[0], Ok(2.0));
/// # Ok::<(), ricemath_quad::batch::BatchError>(())
/// ```
#[rustfmt::skip]
pub fn simpson_batch<T: Float>(y: &[T], series: usize, dx: &[T], out: &mut [Result<T, Error<T>>])
    -> Result<(), BatchError> { sampled(y, series, dx, out, true) }
#[rustfmt::skip]
fn sampled<T: Float>(
    y: &[T], series: usize, dx: &[T], out: &mut [Result<T, Error<T>>], simpson: bool,
) -> Result<(), BatchError> {
    if (series == 0 && !y.is_empty()) || (series != 0 && y.len() % series != 0) {
        return Err(BatchError::SampleLayout { len: y.len(), series });
    }
    for (argument, found) in [("dx", dx.len()), ("out", out.len())] {
        if found != series {
            return Err(BatchError::LengthMismatch { argument, expected: series, found });
        }
    }
    if series == 0 { return Ok(()); }
    let n = y.len() / series;
    for (chunk, (dd, oo)) in dx.chunks(BATCH_CHUNK).zip(out.chunks_mut(BATCH_CHUNK)).enumerate() {
        let first = chunk * BATCH_CHUNK;
        let mut sum = [T::ZERO; BATCH_CHUNK];
        let (sum, _) = sum.split_at_mut(dd.len());
        if n == 0 {
            oo.fill(Err(Error::InvalidInput { reason: "at least one sample is required" }));
            continue;
        }
        oo.fill(Ok(T::ZERO));
        for row in core::iter::once(dd).chain(y.chunks(series).map(|r| r.get(first..first + dd.len()).unwrap_or(&[]))) {
            for (o, v) in oo.iter_mut().zip(row) {
                if !v.is_finite() { *o = Err(Error::InvalidInput { reason: "samples and spacing must be finite" }); }
            }
        }
        let step = if simpson && n >= 3 { 2 } else { 1 };
        let mut rows = y.chunks(series).map(|r| r.get(first..first + dd.len()).unwrap_or(&[]));
        while let (Some(a), Some(b)) = (rows.next(), rows.clone().next()) {
            if step == 2 {
                if let Some(c) = rows.clone().nth(1) { T::simpson_add(sum, a, b, c); }
                rows.next();
            } else { T::trapezoid_add(sum, dd, a, b); }
        }
        for (((o, &s), &d), k) in oo.iter_mut().zip(sum.iter()).zip(dd).zip(first..) {
            if o.is_err() { continue; }
            let mut value = s;
            if step == 2 {
                let three = T::from_u32(3);
                let twelve = T::from_u32(12);
                value *= d / three;
                if n % 2 == 0 {
                    let mut tail = y.chunks(series).rev().filter_map(|r| r.get(k).copied());
                    if let (Some(a), Some(b), Some(c)) = (tail.next(), tail.next(), tail.next()) {
                        value += T::from_u32(5) * d / twelve * a + T::from_u32(2) * d / three * b
                            - d / twelve * c;
                    }
                }
            }
            *o = Ok(value);
        }
    }
    Ok(())
}
