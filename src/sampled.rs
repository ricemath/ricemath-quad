#![expect(
    clippy::indexing_slicing,
    clippy::missing_errors_doc,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Integration of sampled data with even or uneven spacing.
//!
//! Simpson's rule uses the even-sample correction specified by
//! `scipy.integrate.simpson` in scipy 1.16.3.

use crate::{Error, Float};

fn validate<T: Float>(values: &[T]) -> Result<(), Error<T>> {
    if values.is_empty() {
        return Err(Error::InvalidInput {
            reason: "at least one sample is required",
        });
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err(Error::InvalidInput {
            reason: "samples and spacing must be finite",
        });
    }
    Ok(())
}

/// Integrates equally spaced samples using `sum dx * (y[i] + y[i+1]) / 2`.
///
/// Negative and zero spacing are allowed. One sample gives zero. Empty samples,
/// nonfinite samples, or nonfinite `dx` give [`Error::InvalidInput`].
///
/// # Examples
/// ```
/// use ricemath_quad::sampled::trapezoid;
/// assert_eq!(trapezoid(&[0.0_f64, 1.0, 2.0], 1.0).unwrap(), 2.0);
/// ```
pub fn trapezoid<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>> {
    validate(y)?;
    validate(&[dx])?;
    let mut value = T::ZERO;
    for pair in y.windows(2) {
        value += dx * (pair[0] + pair[1]) * T::HALF;
    }
    Ok(value)
}

/// Integrates samples using `sum (x[i+1] - x[i]) * (y[i] + y[i+1]) / 2`.
///
/// Coordinates are used in their supplied order, including repeated or decreasing
/// coordinates. One sample gives zero. Empty or unequal-length slices and any
/// nonfinite coordinate or sample give [`Error::InvalidInput`].
///
/// # Examples
/// ```
/// use ricemath_quad::sampled::trapezoid_x;
/// assert_eq!(trapezoid_x(&[2.0_f64, 0.0], &[2.0, 0.0]).unwrap(), -2.0);
/// ```
pub fn trapezoid_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>> {
    if x.len() != y.len() {
        return Err(Error::InvalidInput {
            reason: "coordinates and samples must have equal lengths",
        });
    }
    validate(x)?;
    validate(y)?;
    let mut value = T::ZERO;
    for (xs, ys) in x.windows(2).zip(y.windows(2)) {
        value += (xs[1] - xs[0]) * (ys[0] + ys[1]) * T::HALF;
    }
    Ok(value)
}

/// Integrates equally spaced samples with Simpson's rule.
///
/// Odd sample counts use `dx / 3 * sum (y[i] + 4*y[i+1] + y[i+2])`
/// over successive pairs of intervals. Even counts of at least four apply this
/// to the first `n - 1` samples and add
/// `5*dx/12*y[n-1] + 2*dx/3*y[n-2] - dx/12*y[n-3]`,
/// the correction used by scipy 1.16.3.
/// Two samples use the trapezoid rule; one gives zero. Negative and zero spacing
/// are allowed. Empty samples, nonfinite samples, or nonfinite `dx` give
/// [`Error::InvalidInput`].
///
/// # Examples
/// ```
/// use ricemath_quad::sampled::simpson;
/// assert_eq!(simpson(&[0.0_f64, 1.0, 4.0], 1.0).unwrap(), 8.0 / 3.0);
/// ```
pub fn simpson<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>> {
    validate(y)?;
    validate(&[dx])?;
    let n = y.len();
    if n < 3 {
        return trapezoid(y, dx);
    }
    let three = T::from_u32(3);
    let four = T::from_u32(4);
    let twelve = T::from_u32(12);
    let mut sum = T::ZERO;
    for i in (0..n - 2).step_by(2) {
        sum += y[i] + four * y[i + 1] + y[i + 2];
    }
    let mut value = sum * (dx / three);
    if n % 2 == 0 {
        value += T::from_u32(5) * dx / twelve * y[n - 1] + T::from_u32(2) * dx / three * y[n - 2]
            - dx / twelve * y[n - 3];
    }
    Ok(value)
}
