//! Allocation-free batches with the arithmetic order of the scalar rules.
mod kernel;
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
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                argument,
                expected,
                found,
            } => write!(f, "{argument}: expected {expected} lanes, found {found}"),
            Self::SampleLayout { len, series } => {
                write!(f, "cannot divide {len} samples into {series} series")
            }
        }
    }
}
impl core::error::Error for BatchError {}
fn length(argument: &'static str, expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            argument,
            expected,
            found,
        })
    }
}
/// The lane kernel used by this build.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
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
/// Each output contains the scalar rule's value or error for that lane.
/// # Examples
/// ```
/// use ricemath_quad::batch::gauss_legendre_batch;
/// let mut out = [Ok(0.0_f64)];
/// gauss_legendre_batch(|_, xs, vs| vs.copy_from_slice(xs), &[0.0], &[2.0], 2, &mut out)?;
/// assert_eq!(out[0], Ok(2.0));
/// # Ok::<(), ricemath_quad::batch::BatchError>(())
/// ```
pub fn gauss_legendre_batch<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    mut f: F,
    a: &[T],
    b: &[T],
    n: u32,
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError> {
    length("b", a.len(), b.len())?;
    length("out", a.len(), out.len())?;
    for (chunk, ((aa, bb), oo)) in a
        .chunks(BATCH_CHUNK)
        .zip(b.chunks(BATCH_CHUNK))
        .zip(out.chunks_mut(BATCH_CHUNK))
        .enumerate()
    {
        gl_chunk(&mut f, chunk * BATCH_CHUNK, aa, bb, n, oo);
    }
    Ok(())
}
fn evaluate<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    f: &mut F,
    first: usize,
    xs: &mut [T],
    values: &mut [T],
    active: &mut [bool],
    out: &mut [Result<T, Error<T>>],
) {
    for (x, &on) in xs.iter_mut().zip(active.iter()) {
        if !on {
            *x = T::ZERO;
        }
    }
    f(first, xs, values);
    for (((&x, &v), on), o) in xs.iter().zip(values.iter()).zip(active).zip(out) {
        if *on && !v.is_finite() {
            *o = Err(Error::NonFiniteValue { x, value: v });
            *on = false;
        }
    }
}
fn gl_chunk<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    f: &mut F,
    first: usize,
    a: &[T],
    b: &[T],
    n: u32,
    out: &mut [Result<T, Error<T>>],
) {
    let Some((xs, ws)) = tables::gauss_legendre(n) else {
        out.fill(Err(Error::InvalidInput {
            reason: "no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)",
        }));
        return;
    };
    let mut centr = [T::ZERO; BATCH_CHUNK];
    let mut half = centr;
    let mut sum = centr;
    let mut minus = centr;
    let mut plus = centr;
    let mut f1 = centr;
    let mut f2 = centr;
    let mut active = [false; BATCH_CHUNK];
    for (((((&a, &b), o), c), h), on) in a
        .iter()
        .zip(b)
        .zip(out.iter_mut())
        .zip(&mut centr)
        .zip(&mut half)
        .zip(&mut active)
    {
        *o = check_finite_limits(a, b).map(|()| T::ZERO);
        *on = o.is_ok() && a != b;
        if *on {
            *c = T::HALF * (a + b);
            *h = T::HALF * (b - a);
        }
    }
    let len = out.len();
    let (minus, _) = minus.split_at_mut(len);
    let (plus, _) = plus.split_at_mut(len);
    let (f1, _) = f1.split_at_mut(len);
    let (f2, _) = f2.split_at_mut(len);
    for (&x, &w) in xs.iter().zip(ws) {
        if !active.iter().any(|&v| v) {
            break;
        }
        let w = T::from_f64(w);
        if x == 0.0 {
            minus.copy_from_slice(centr.split_at(len).0);
            evaluate(f, first, minus, f1, &mut active, out);
            kernel::gl_add_centre(&mut sum, w, f1);
        } else {
            kernel::gl_nodes(&centr, &half, T::from_f64(x), minus, plus);
            evaluate(f, first, minus, f1, &mut active, out);
            evaluate(f, first, plus, f2, &mut active, out);
            kernel::gl_add_pair(&mut sum, w, f1, f2);
        }
    }
    for (((o, &on), s), h) in out.iter_mut().zip(&active).zip(sum).zip(half) {
        if on {
            *o = Ok(s * h);
        }
    }
}
/// Integrates sample-major series: `y[i * series + k]` is sample `i` of lane `k`.
/// Each lane uses the scalar trapezoid rule, including its validation.
/// # Errors
/// Returns [`BatchError`] for an invalid layout or unequal `dx` or `out` lengths.
/// Empty series and non-finite samples or spacing give per-lane scalar errors.
/// # Examples
/// ```
/// use ricemath_quad::batch::trapezoid_batch;
/// let mut out = [Ok(0.0_f64)];
/// trapezoid_batch(&[0.0, 2.0], 1, &[1.0], &mut out)?;
/// assert_eq!(out[0], Ok(1.0));
/// # Ok::<(), ricemath_quad::batch::BatchError>(())
/// ```
pub fn trapezoid_batch<T: Float>(
    y: &[T],
    series: usize,
    dx: &[T],
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError> {
    sampled(y, series, dx, out, false)
}
/// Integrates sample-major series with the scalar Simpson rule and even-count correction.
/// One sample gives zero; two use the trapezoid rule.
/// # Errors
/// Returns [`BatchError`] for an invalid layout or unequal `dx` or `out` lengths.
/// Empty series and non-finite samples or spacing give per-lane scalar errors.
/// # Examples
/// ```
/// use ricemath_quad::batch::simpson_batch;
/// let mut out = [Ok(0.0_f64)];
/// simpson_batch(&[1.0, 1.0, 1.0], 1, &[1.0], &mut out)?;
/// assert_eq!(out[0], Ok(2.0));
/// # Ok::<(), ricemath_quad::batch::BatchError>(())
/// ```
pub fn simpson_batch<T: Float>(
    y: &[T],
    series: usize,
    dx: &[T],
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError> {
    sampled(y, series, dx, out, true)
}
fn sampled<T: Float>(
    y: &[T],
    series: usize,
    dx: &[T],
    out: &mut [Result<T, Error<T>>],
    simpson: bool,
) -> Result<(), BatchError> {
    if (series == 0 && !y.is_empty()) || (series != 0 && y.len() % series != 0) {
        return Err(BatchError::SampleLayout {
            len: y.len(),
            series,
        });
    }
    length("dx", series, dx.len())?;
    length("out", series, out.len())?;
    if series == 0 {
        return Ok(());
    }
    let n = y.len() / series;
    for (chunk, (dd, oo)) in dx
        .chunks(BATCH_CHUNK)
        .zip(out.chunks_mut(BATCH_CHUNK))
        .enumerate()
    {
        let first = chunk * BATCH_CHUNK;
        let mut sum = [T::ZERO; BATCH_CHUNK];
        for (o, &d) in oo.iter_mut().zip(dd) {
            *o = if n == 0 {
                Err(Error::InvalidInput {
                    reason: "at least one sample is required",
                })
            } else if !d.is_finite() {
                Err(Error::InvalidInput {
                    reason: "samples and spacing must be finite",
                })
            } else {
                Ok(T::ZERO)
            };
        }
        for row in y.chunks(series) {
            for (o, v) in oo.iter_mut().zip(lanes(row, first, dd.len())) {
                if !v.is_finite() {
                    *o = Err(Error::InvalidInput {
                        reason: "samples and spacing must be finite",
                    });
                }
            }
        }
        let step = if simpson && n >= 3 { 2 } else { 1 };
        let mut rows = y.chunks(series);
        while let (Some(a), Some(b)) = (rows.next(), rows.clone().next()) {
            if step == 2 {
                if let Some(c) = rows.clone().nth(1) {
                    kernel::simpson_add(
                        &mut sum,
                        lanes(a, first, dd.len()),
                        lanes(b, first, dd.len()),
                        lanes(c, first, dd.len()),
                    );
                }
                rows.next();
            } else {
                kernel::trapezoid_add(
                    &mut sum,
                    dd,
                    lanes(a, first, dd.len()),
                    lanes(b, first, dd.len()),
                );
            }
        }
        for (((o, s), &d), k) in oo.iter_mut().zip(sum).zip(dd).zip(first..) {
            if o.is_err() {
                continue;
            }
            *o = Ok(if step == 2 {
                finish(s, d, y, series, k)
            } else {
                s
            });
        }
    }
    Ok(())
}
fn lanes<T>(row: &[T], first: usize, len: usize) -> &[T] {
    row.get(first..first + len).unwrap_or(&[])
}
fn finish<T: Float>(sum: T, dx: T, y: &[T], series: usize, k: usize) -> T {
    let three = T::from_u32(3);
    let twelve = T::from_u32(12);
    let mut value = sum * (dx / three);
    if (y.len() / series) % 2 == 0 {
        let mut tail = y
            .chunks(series)
            .rev()
            .map(|r| r.get(k).copied().unwrap_or(T::ZERO));
        if let (Some(a), Some(b), Some(c)) = (tail.next(), tail.next(), tail.next()) {
            value += T::from_u32(5) * dx / twelve * a + T::from_u32(2) * dx / three * b
                - dx / twelve * c;
        }
    }
    value
}
