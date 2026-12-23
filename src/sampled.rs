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

/// Computes the area under measured values that are the same distance apart.
/// Use it for readings taken every second, for example.
///
/// Integrates equally spaced samples using `sum dx * (y[i] + y[i+1]) / 2`.
///
/// The rule integrates the supplied floating-point samples. Exactness for linear
/// data assumes exact sample values; rounding while producing `y` adds sampling
/// error, which can dominate near a zero of the sampled function.
///
/// Negative and zero spacing are allowed. One sample gives zero. Empty samples,
/// nonfinite samples, or nonfinite `dx` give [`Error::InvalidInput`].
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/trapezoid.yaml` for source/read status.
///
/// Use this for measured values `y` on a uniform grid; use [`crate::trapezoid_x()`]
/// when coordinates are uneven, or [`crate::simpson()`] for a higher-order rule.
/// `y` must contain at least one finite sample; `dx` must be finite, in coordinate
/// units. The result has sample units times coordinate units.
/// Pass the spacing between adjacent samples, rather than the full interval width.
/// Negative or zero spacing is allowed; a single sample gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty samples, non-finite samples or non-finite `dx`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::trapezoid;
/// assert_eq!(trapezoid(&[0.0_f64, 1.0, 2.0], 1.0).unwrap(), 2.0);
/// ```
///
/// # How it fits
/// The method is the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule): straight lines between the values.
/// Use [`trapezoid_x`](fn@crate::trapezoid_x) when the distances differ, and [`simpson`](fn@crate::simpson) for smooth data.
///
/// # See also
///
/// [`crate::trapezoid_x()`] takes explicit coordinates; [`crate::simpson()`] uses a higher-order rule.
pub fn trapezoid<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>> {
    validate(y)?;
    validate(&[dx])?;
    let mut value = T::ZERO;
    for pair in y.windows(2) {
        if let [left, right] = pair {
            value += dx * (*left + *right) * T::HALF;
        }
    }
    Ok(value)
}

/// Computes the area under measured values when the distance between values changes.
/// Use it when each reading has its own time.
///
/// Integrates samples using `sum (x[i+1] - x[i]) * (y[i] + y[i+1]) / 2`.
///
/// The rule uses the supplied floating-point coordinates and samples. Rounding
/// while producing either slice adds error to the integral of the original
/// function, in addition to arithmetic rounding within this rule.
///
/// Coordinates are used in their supplied order, including repeated or decreasing
/// coordinates. One sample gives zero. Empty or unequal-length slices and any
/// nonfinite coordinate or sample give [`Error::InvalidInput`].
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/trapezoid_x.yaml` for source/read status.
///
/// Use this for samples `y` at uneven coordinates `x`; use [`crate::trapezoid()`]
/// for a uniform grid without storing coordinates.
/// Both slices must be nonempty, equally long, and contain only finite values.
/// `x` uses coordinate units; the result has sample units times coordinate units.
/// Coordinates are not sorted: repeated values give zero-width segments and
/// decreasing values give signed contributions. One coordinate/sample pair gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or unequal-length slices, or any non-finite
/// coordinate or sample.
///
/// # Examples
///
/// ```
/// use ricemath_quad::trapezoid_x;
/// assert_eq!(trapezoid_x(&[2.0_f64, 0.0], &[2.0, 0.0]).unwrap(), -2.0);
/// ```
///
/// # How it fits
/// The method is the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule) with a width for each strip.
/// Use [`trapezoid`](fn@crate::trapezoid) when the spacing is equal, and [`simpson`](fn@crate::simpson) for smooth data on equal spacing.
///
/// # See also
///
/// [`crate::trapezoid()`] takes uniform spacing; [`crate::simpson()`] uses uniform-grid quadratic panels.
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
        if let ([x0, x1], [y0, y1]) = (xs, ys) {
            value += (*x1 - *x0) * (*y0 + *y1) * T::HALF;
        }
    }
    Ok(value)
}

/// Computes the area under measured values that are the same distance apart, with a rule that follows curves better than the trapezoid rule.
/// Use it when the data is smooth.
///
/// Integrates equally spaced samples with Simpson's rule.
///
/// With an odd sample count, cubic exactness assumes exact sample values.
/// The rule uses the supplied floating-point samples, so rounding while
/// producing `y` adds sampling error. Near a root, this error can exceed a
/// rounding bound based only on the magnitudes of the supplied samples.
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
/// With an odd sample count, cubic exactness holds in exact arithmetic. The rule
/// operates on the supplied floating-point samples; rounding while evaluating a
/// polynomial is already part of those samples. When polynomial terms cancel,
/// comparison with an analytic integral must account for that evaluation error
/// and roundoff in the analytic integral, as well as arithmetic in this rule.
/// A tolerance based only on the magnitudes of the samples can be too small.
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`), including intermediate sums.
/// See the crate precision contract and `spec/simpson.yaml` for source/read status.
///
/// Use this for smooth sampled data on a uniform grid; use [`crate::trapezoid_x()`]
/// for uneven coordinates or [`crate::trapezoid()`] for linear interpolation.
/// `y` must contain at least one finite sample and `dx` must be finite, in coordinate
/// units. The result has sample units times coordinate units.
/// Pass adjacent spacing, rather than the full interval width; zero and negative
/// spacing are allowed. One sample gives zero and two use the trapezoid rule.
/// An even sample count uses the correction above, so no sample needs to be dropped.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty samples, non-finite samples or non-finite `dx`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::simpson;
/// assert_eq!(simpson(&[0.0_f64, 1.0, 4.0], 1.0).unwrap(), 8.0 / 3.0);
/// ```
///
/// # How it fits
/// The method is [Simpson's rule](https://en.wikipedia.org/wiki/Simpson%27s_rule): a parabola through each group of three values.
/// Use [`trapezoid`](fn@crate::trapezoid) for the simpler rule, and [`trapezoid_x`](fn@crate::trapezoid_x) when the distances differ.
///
/// # See also
///
/// [`crate::trapezoid()`] uses linear panels; [`crate::trapezoid_x()`] takes explicit coordinates.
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
    for panel in y.windows(3).step_by(2) {
        if let [left, middle, right] = panel {
            sum += *left + four * *middle + *right;
        }
    }
    let mut value = sum * (dx / three);
    if n % 2 == 0 {
        if let [.., third, second, last] = y {
            value += T::from_u32(5) * dx / twelve * *last + T::from_u32(2) * dx / three * *second
                - dx / twelve * *third;
        }
    }
    Ok(value)
}
