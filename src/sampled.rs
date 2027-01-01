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
///
/// # References
///
/// - Method: `docs/methods/sampled.md#trapezoid`.
/// - `scipy-1-16-3`: see-also; locator `function trapezoid (numpy)`; read: none.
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
///
/// # References
///
/// - Method: `docs/methods/sampled.md#trapezoid_x`.
/// - `scipy-1-16-3`: see-also; locator `function trapezoid (numpy)`; read: none.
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
///
/// # References
///
/// - Method: `docs/methods/sampled.md#simpson`.
/// - `scipy-1-16-3`: algorithm; locator `function simpson and _basic_simpson`; read: direct.
/// - `cartwright2017`: see-also; locator `cited in the References of scipy.integrate.simpson (scipy 1.16.3); the paper was not read`; read: via.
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

// ---------------------------------------------------------------------------------------------
// Weights, running integrals and exact uncertainty of integrals of sampled data.
// All formulas are derived for the task text (piecewise-linear and piecewise-parabolic
// integration); no source code of another library was read. See
// `docs/expansion/sampled-data-with-uncertainty-rs.md`.
// ---------------------------------------------------------------------------------------------

fn bad<T>(reason: &'static str) -> Error<T> {
    Error::InvalidInput { reason }
}

/// `x` has at least two finite coordinates that rise strictly.
fn check_x<T: Float>(x: &[T]) -> Result<(), Error<T>> {
    if x.len() < 2 {
        return Err(bad("at least two coordinates are required"));
    }
    if x.iter().any(|v| !v.is_finite()) {
        return Err(bad("coordinates must be finite"));
    }
    // All values are finite here, so `<=` is the exact opposite of "rises".
    if x.iter().zip(x.iter().skip(1)).any(|(a, b)| *b <= *a) {
        return Err(bad("coordinates must rise strictly"));
    }
    Ok(())
}

/// Value `s[i]`; the callers have checked the lengths, so the default is never used.
fn at<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}

/// Sets `s[i] = v` (the callers have checked the length).
fn put<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(o) = s.get_mut(i) {
        *o = v;
    }
}

/// Adds `v` to `s[i]` (the callers have checked the length).
fn add_at<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(o) = s.get_mut(i) {
        *o += v;
    }
}

/// Dot product of weights and values (same length).
fn dot3<T: Float>(w: &[T; 3], y: &[T], first: usize) -> T {
    w.iter()
        .zip(y.iter().skip(first))
        .fold(T::ZERO, |acc, (a, b)| acc + *a * *b)
}

fn check_len<T: Float>(a: usize, b: usize) -> Result<(), Error<T>> {
    if a == b {
        Ok(())
    } else {
        Err(bad("slices must have the lengths that the call requires"))
    }
}

fn check_samples<T: Float>(y: &[T]) -> Result<(), Error<T>> {
    if y.iter().any(|v| !v.is_finite()) {
        return Err(bad("samples must be finite"));
    }
    Ok(())
}

fn check_unc<T: Float>(u: &[T]) -> Result<(), Error<T>> {
    if u.iter().any(|v| !v.is_finite() || *v < T::ZERO) {
        return Err(bad("uncertainties must be finite and not negative"));
    }
    Ok(())
}

/// Trapezoid weight of sample `i` (half the sum of the two adjacent intervals).
fn trap_weight<T: Float>(x: &[T], i: usize) -> T {
    let left = if i > 0 {
        at(x, i) - at(x, i - 1)
    } else {
        T::ZERO
    };
    let right = if i + 1 < x.len() {
        at(x, i + 1) - at(x, i)
    } else {
        T::ZERO
    };
    (left + right) * T::HALF
}

/// Weights `(w0, w1, w2)` of the parabola through three points on the first interval only.
fn head_weights<T: Float>(h0: T, h1: T) -> [T; 3] {
    let s = h0 + h1;
    let six = T::from_u32(6);
    let three = T::from_u32(3);
    let two = T::from_u32(2);
    let k = h0 / six;
    [
        k * ((two * h0 + three * h1) / s),
        k * ((h0 + three * h1) / h1),
        k * (T::ZERO - h0 * h0 / (h1 * s)),
    ]
}

/// Weights of the parabola through three points on the last interval only.
fn tail_weights<T: Float>(h0: T, h1: T) -> [T; 3] {
    let s = h0 + h1;
    let six = T::from_u32(6);
    let three = T::from_u32(3);
    let two = T::from_u32(2);
    let k = h1 / six;
    [
        k * (T::ZERO - h1 * h1 / (h0 * s)),
        k * ((h1 + three * h0) / h0),
        k * ((two * h1 + three * h0) / s),
    ]
}

/// Weights of the parabola through three points over both intervals.
fn pair_weights<T: Float>(h0: T, h1: T) -> [T; 3] {
    let s = h0 + h1;
    let k = s / T::from_u32(6);
    let two = T::from_u32(2);
    [
        k * (two - h1 / h0),
        k * (s * s / (h0 * h1)),
        k * (two - h0 / h1),
    ]
}

/// Writes the trapezoid weights of the points `x` into `out`, so that the integral is `sum out[i] * y[i]`.
///
/// `w_0 = (x_1 - x_0)/2`, `w_i = (x_{i+1} - x_{i-1})/2`, `w_{n-1} = (x_{n-1} - x_{n-2})/2`.
/// The weights have the unit of `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` has fewer than two points, a non-finite point or a
/// point that does not rise strictly, or when `out.len() != x.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::weights_trapezoid_x;
/// let mut w = [0.0_f64; 3];
/// weights_trapezoid_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
/// assert_eq!(w, [0.5, 1.5, 1.0]);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: the weights have the unit of `x`.
/// See `spec/weights_trapezoid_x.yaml` for source/read status.
///
/// # See also
/// [`cumulative_trapezoid_x`], [`weights_simpson_x`], [`trapezoid_x_u`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#weights_trapezoid_x`.
pub fn weights_trapezoid_x<T: Float>(x: &[T], out: &mut [T]) -> Result<(), Error<T>> {
    check_x(x)?;
    check_len(x.len(), out.len())?;
    for (i, o) in out.iter_mut().enumerate() {
        *o = trap_weight(x, i);
    }
    Ok(())
}

/// Writes the running trapezoid integral of samples at uneven points: `out[0] = 0` and
/// `out[i]` is the integral from `x[0]` to `x[i]`.
///
/// The result has sample units times coordinate units.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`weights_trapezoid_x`], for a non-finite
/// sample, and when `y.len() != x.len()` or `out.len() != x.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::cumulative_trapezoid_x;
/// let mut out = [0.0_f64; 3];
/// cumulative_trapezoid_x(&[0.0, 1.0, 3.0], &[1.0, 2.0, 4.0], &mut out).unwrap();
/// assert_eq!(out, [0.0, 1.5, 7.5]);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `out` has the unit of `y` times the unit of `x`.
/// See `spec/cumulative_trapezoid_x.yaml` for source/read status.
///
/// # See also
/// [`cumulative_trapezoid`], [`cumulative_simpson_x`], [`crate::trapezoid_x()`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#cumulative_trapezoid_x`.
pub fn cumulative_trapezoid_x<T: Float>(x: &[T], y: &[T], out: &mut [T]) -> Result<(), Error<T>> {
    check_x(x)?;
    check_len(x.len(), y.len())?;
    check_len(x.len(), out.len())?;
    check_samples(y)?;
    let mut acc = T::ZERO;
    put(out, 0, acc);
    for i in 1..x.len() {
        acc += (at(x, i) - at(x, i - 1)) * (at(y, i - 1) + at(y, i)) * T::HALF;
        put(out, i, acc);
    }
    Ok(())
}

/// Writes the running trapezoid integral of equally spaced samples: `out[0] = 0`,
/// `out[i] = out[i-1] + dx (y[i-1] + y[i]) / 2`.
///
/// `dx` is the spacing in coordinate units and may be zero or negative.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or non-finite samples, a non-finite `dx`, or
/// `out.len() != y.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::cumulative_trapezoid;
/// let mut out = [0.0_f64; 3];
/// cumulative_trapezoid(&[0.0, 1.0, 2.0], 1.0, &mut out).unwrap();
/// assert_eq!(out, [0.0, 0.5, 2.0]);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `out` has the unit of `y` times the unit of `dx`.
/// See `spec/cumulative_trapezoid.yaml` for source/read status.
///
/// # See also
/// [`cumulative_trapezoid_x`], [`crate::trapezoid()`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#cumulative_trapezoid`.
pub fn cumulative_trapezoid<T: Float>(y: &[T], dx: T, out: &mut [T]) -> Result<(), Error<T>> {
    validate(y)?;
    validate(&[dx])?;
    check_len(y.len(), out.len())?;
    let mut acc = T::ZERO;
    put(out, 0, acc);
    for i in 1..y.len() {
        acc += dx * (at(y, i - 1) + at(y, i)) * T::HALF;
        put(out, i, acc);
    }
    Ok(())
}

/// Writes the Simpson weights for uneven spacing into `out`.
///
/// Pairs of intervals use the integral of the parabola through three points,
/// `((h0+h1)/6) [ (2 - h1/h0) y0 + ((h0+h1)^2/(h0 h1)) y1 + (2 - h0/h1) y2 ]`.
/// With an odd number of intervals the last interval alone uses the parabola through the last
/// three points. Two points give the trapezoid weights.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`weights_trapezoid_x`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::weights_simpson_x;
/// let mut w = [0.0_f64; 3];
/// weights_simpson_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
/// assert_eq!(w, [0.0, 2.25, 0.75]);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: the weights have the unit of `x`.
/// See `spec/weights_simpson_x.yaml` for source/read status.
///
/// # See also
/// [`simpson_x`], [`weights_trapezoid_x`], [`simpson_x_u`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#weights_simpson_x`.
pub fn weights_simpson_x<T: Float>(x: &[T], out: &mut [T]) -> Result<(), Error<T>> {
    check_x(x)?;
    check_len(x.len(), out.len())?;
    let n = x.len();
    for o in out.iter_mut() {
        *o = T::ZERO;
    }
    if n == 2 {
        return weights_trapezoid_x(x, out);
    }
    let intervals = n - 1;
    for p in 0..intervals / 2 {
        let i = 2 * p;
        let w = pair_weights(at(x, i + 1) - at(x, i), at(x, i + 2) - at(x, i + 1));
        for (k, wk) in w.iter().enumerate() {
            add_at(out, i + k, *wk);
        }
    }
    if intervals % 2 == 1 {
        let w = tail_weights(at(x, n - 2) - at(x, n - 3), at(x, n - 1) - at(x, n - 2));
        for (k, wk) in w.iter().enumerate() {
            add_at(out, n - 3 + k, *wk);
        }
    }
    Ok(())
}

/// Integrates samples at uneven points with Simpson's rule (see [`weights_simpson_x`]).
///
/// Exact for polynomials of degree 2 at any strictly rising spacing. Two points use the
/// trapezoid rule. The result has sample units times coordinate units.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`weights_trapezoid_x`], non-finite samples, or
/// `y.len() != x.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::simpson_x;
/// assert_eq!(simpson_x(&[0.0_f64, 1.0, 3.0], &[0.0, 1.0, 9.0]).unwrap(), 9.0);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: the result has the unit of `y` times the unit of `x`.
/// See `spec/simpson_x.yaml` for source/read status.
///
/// # See also
/// [`weights_simpson_x`], [`cumulative_simpson_x`], [`crate::simpson()`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#simpson_x`.
pub fn simpson_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>> {
    check_x(x)?;
    check_len(x.len(), y.len())?;
    check_samples(y)?;
    let n = x.len();
    if n == 2 {
        return Ok((at(x, 1) - at(x, 0)) * (at(y, 0) + at(y, 1)) * T::HALF);
    }
    let intervals = n - 1;
    let mut sum = T::ZERO;
    for p in 0..intervals / 2 {
        let i = 2 * p;
        let w = pair_weights(at(x, i + 1) - at(x, i), at(x, i + 2) - at(x, i + 1));
        sum += dot3(&w, y, i);
    }
    if intervals % 2 == 1 {
        let w = tail_weights(at(x, n - 2) - at(x, n - 3), at(x, n - 1) - at(x, n - 2));
        sum += dot3(&w, y, n - 3);
    }
    Ok(sum)
}

/// Writes the running Simpson integral at uneven points: `out[0] = 0` and `out[i]` is the
/// integral from `x[0]` to `x[i]`.
///
/// Rule: interval `i >= 1` (from `x[i]` to `x[i+1]`) uses the parabola through `x[i-1]`, `x[i]`
/// and `x[i+1]`, integrated over that interval only. The first interval uses the parabola
/// through `x[0]`, `x[1]` and `x[2]`. Two points use the trapezoid rule. The running values
/// are exact for polynomials of degree 2. The last value is not the same number as
/// [`simpson_x`], which pairs intervals.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`cumulative_trapezoid_x`].
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::cumulative_simpson_x;
/// let mut out = [0.0_f64; 3];
/// cumulative_simpson_x(&[0.0, 1.0, 3.0], &[0.0, 1.0, 9.0], &mut out).unwrap();
/// assert!((out[1] - 1.0 / 3.0).abs() < 1e-15 && (out[2] - 9.0).abs() < 1e-14);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `out` has the unit of `y` times the unit of `x`.
/// See `spec/cumulative_simpson_x.yaml` for source/read status.
///
/// # See also
/// [`cumulative_trapezoid_x`], [`simpson_x`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#cumulative_simpson_x`.
pub fn cumulative_simpson_x<T: Float>(x: &[T], y: &[T], out: &mut [T]) -> Result<(), Error<T>> {
    check_x(x)?;
    check_len(x.len(), y.len())?;
    check_len(x.len(), out.len())?;
    check_samples(y)?;
    let n = x.len();
    let mut acc = T::ZERO;
    put(out, 0, acc);
    for i in 0..n - 1 {
        if n == 2 {
            acc += (at(x, 1) - at(x, 0)) * (at(y, 0) + at(y, 1)) * T::HALF;
        } else if i == 0 {
            let w = head_weights(at(x, 1) - at(x, 0), at(x, 2) - at(x, 1));
            acc += dot3(&w, y, 0);
        } else {
            let w = tail_weights(at(x, i) - at(x, i - 1), at(x, i + 1) - at(x, i));
            acc += dot3(&w, y, i - 1);
        }
        put(out, i + 1, acc);
    }
    Ok(())
}

/// Writes the trapezoid weights for the integral of the piecewise-linear interpolant of `y`
/// from `a` to `b`, with `x[0] <= a < b <= x[n-1]`.
///
/// A cut point shares its weight between the two neighbouring samples. The weights have the
/// unit of `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`weights_trapezoid_x`], non-finite `a` or `b`,
/// `a >= b`, or a limit outside `[x[0], x[n-1]]`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::weights_between;
/// let mut w = [0.0_f64; 3];
/// weights_between(&[0.0, 1.0, 3.0], 0.5, 2.0, &mut w).unwrap();
/// assert_eq!(w, [0.125, 1.125, 0.25]);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `a`, `b` and the weights have the unit of `x`.
/// See `spec/weights_between.yaml` for source/read status.
///
/// # See also
/// [`weights_trapezoid_x`], [`integral_u_cov`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#weights_between`.
pub fn weights_between<T: Float>(x: &[T], a: T, b: T, out: &mut [T]) -> Result<(), Error<T>> {
    check_x(x)?;
    check_len(x.len(), out.len())?;
    let n = x.len();
    if !a.is_finite() || !b.is_finite() || a >= b || a < at(x, 0) || b > at(x, n - 1) {
        return Err(bad("limits must satisfy x[0] <= a < b <= x[n-1]"));
    }
    for o in out.iter_mut() {
        *o = T::ZERO;
    }
    for i in 0..n - 1 {
        let (xi, xn) = (at(x, i), at(x, i + 1));
        let lo = a.max(xi);
        let hi = b.min(xn);
        if lo < hi {
            let h = xn - xi;
            let s_lo = (lo - xi) / h;
            let s_hi = (hi - xi) / h;
            let half_w = (hi - lo) * T::HALF;
            add_at(out, i, half_w * ((T::ONE - s_lo) + (T::ONE - s_hi)));
            add_at(out, i + 1, half_w * (s_lo + s_hi));
        }
    }
    Ok(())
}

/// Sums `w y` and `(w u)^2`; returns the value and the standard uncertainty.
fn weighted<T: Float>(w: &[T], y: &[T], u: &[T]) -> (T, T) {
    let mut value = T::ZERO;
    let mut var = T::ZERO;
    for ((wi, yi), ui) in w.iter().zip(y).zip(u) {
        value += *wi * *yi;
        let t = *wi * *ui;
        var += t * t;
    }
    (value, var.sqrt())
}

/// Trapezoid integral and its standard uncertainty for independent sample uncertainties:
/// `u(I)^2 = sum w_i^2 u_i^2`. Returns `(I, u)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`cumulative_trapezoid_x`] and for a negative or
/// non-finite uncertainty or `u_y.len() != x.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::trapezoid_x_u;
/// let (i, u) = trapezoid_x_u(&[0.0_f64, 1.0, 3.0], &[1.0, 2.0, 4.0], &[0.1; 3]).unwrap();
/// assert_eq!(i, 7.5);
/// assert!((u - 0.1 * 3.5_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `u_y` has the unit of `y`; the uncertainty has the unit of the integral.
/// See `spec/trapezoid_x_u.yaml` for source/read status.
///
/// # See also
/// [`simpson_x_u`], [`trapezoid_xy_u`], [`crate::trapezoid_x()`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#trapezoid_x_u`.
pub fn trapezoid_x_u<T: Float>(x: &[T], y: &[T], u_y: &[T]) -> Result<(T, T), Error<T>> {
    check_x(x)?;
    check_len(x.len(), y.len())?;
    check_len(x.len(), u_y.len())?;
    check_samples(y)?;
    check_unc(u_y)?;
    let mut value = T::ZERO;
    let mut var = T::ZERO;
    for i in 0..x.len() {
        let w = trap_weight(x, i);
        value += w * at(y, i);
        let t = w * at(u_y, i);
        var += t * t;
    }
    Ok((value, var.sqrt()))
}

/// Simpson integral at uneven points and its standard uncertainty for independent samples.
/// Returns `(I, u)`. The caller gives `work`, a slice of `x.len()` values for the weights.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`simpson_x`] and [`trapezoid_x_u`], and when
/// `work.len() != x.len()`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::simpson_x_u;
/// let mut work = [0.0_f64; 3];
/// let (i, u) = simpson_x_u(&[0.0, 1.0, 3.0], &[0.0, 1.0, 9.0], &[0.1; 3], &mut work).unwrap();
/// assert_eq!(i, 9.0);
/// assert!((u - 0.1 * (2.25_f64 * 2.25 + 0.75 * 0.75).sqrt()).abs() < 1e-15);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `u_y` has the unit of `y`; the uncertainty has the unit of the integral.
/// See `spec/simpson_x_u.yaml` for source/read status.
///
/// # See also
/// [`trapezoid_x_u`], [`simpson_x`], [`weights_simpson_x`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#simpson_x_u`.
pub fn simpson_x_u<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    work: &mut [T],
) -> Result<(T, T), Error<T>> {
    check_len(x.len(), y.len())?;
    check_len(x.len(), u_y.len())?;
    check_samples(y)?;
    check_unc(u_y)?;
    weights_simpson_x(x, work)?;
    Ok(weighted(work, y, u_y))
}

/// Integral `sum w y` and its uncertainty `sqrt(w' V w)` for a covariance matrix `V` of the
/// samples, given row by row (`cov.len() == n * n`). Returns `(I, u)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for mismatched lengths, non-finite values, a negative or non-finite
/// diagonal of `cov`, or a `cov` that gives a clearly negative variance (not positive
/// semidefinite).
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::integral_u_cov;
/// let (i, u) = integral_u_cov(&[0.5_f64, 0.5], &[1.0, 3.0], &[1.0, 1.0, 1.0, 1.0]).unwrap();
/// assert_eq!((i, u), (2.0, 1.0));
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `cov` has the unit of `y` squared; the uncertainty has the unit of the integral.
/// See `spec/integral_u_cov.yaml` for source/read status.
///
/// # See also
/// [`integral_u_with_common`], [`weights_trapezoid_x`], [`weights_simpson_x`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#integral_u_cov`.
pub fn integral_u_cov<T: Float>(weights: &[T], y: &[T], cov: &[T]) -> Result<(T, T), Error<T>> {
    let n = weights.len();
    check_len(n, y.len())?;
    check_len(n.saturating_mul(n), cov.len())?;
    check_samples(y)?;
    check_samples(weights)?;
    check_samples(cov)?;
    let mut value = T::ZERO;
    let mut var = T::ZERO;
    let mut scale = T::ZERO;
    for (i, (wi, yi)) in weights.iter().zip(y).enumerate() {
        if at(cov, i * n + i) < T::ZERO {
            return Err(bad("covariance diagonal must not be negative"));
        }
        value += *wi * *yi;
        let mut row = T::ZERO;
        for (vij, wj) in cov.iter().skip(i * n).take(n).zip(weights) {
            row += *vij * *wj;
            scale += (*wi * *vij * *wj).abs();
        }
        var += *wi * row;
    }
    if var < T::ZERO {
        let tol =
            scale * T::EPSILON * T::from_u32(8) * T::from_u32(u32::try_from(n).unwrap_or(u32::MAX));
        if var.abs() > tol {
            return Err(bad("covariance matrix is not positive semidefinite"));
        }
        var = T::ZERO;
    }
    Ok((value, var.sqrt()))
}

/// Integral `sum w y` with independent uncertainties `u_y` and one common systematic
/// uncertainty `u_common` on all samples (full correlation):
/// `u^2 = sum w_i^2 u_i^2 + (u_common sum w_i)^2`. Returns `(I, u)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for mismatched lengths, non-finite values, or a negative
/// uncertainty.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::integral_u_with_common;
/// let (i, u) = integral_u_with_common(&[0.5_f64, 0.5], &[1.0, 3.0], &[0.0, 0.0], 0.1).unwrap();
/// assert_eq!((i, u), (2.0, 0.1));
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `u_y` and `u_common` have the unit of `y`; the uncertainty has the unit of the integral.
/// See `spec/integral_u_with_common.yaml` for source/read status.
///
/// # See also
/// [`integral_u_cov`], [`trapezoid_x_u`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#integral_u_with_common`.
pub fn integral_u_with_common<T: Float>(
    weights: &[T],
    y: &[T],
    u_y: &[T],
    u_common: T,
) -> Result<(T, T), Error<T>> {
    check_len(weights.len(), y.len())?;
    check_len(weights.len(), u_y.len())?;
    check_samples(weights)?;
    check_samples(y)?;
    check_unc(u_y)?;
    check_unc(&[u_common])?;
    let (value, u_ind) = weighted(weights, y, u_y);
    let mut sw = T::ZERO;
    for w in weights {
        sw += *w;
    }
    let c = u_common * sw;
    Ok((value, (u_ind * u_ind + c * c).sqrt()))
}

/// Uniform-grid trapezoid integral and its standard uncertainty for independent sample
/// uncertainties: `u(I) = |dx| * sqrt(sum w_i^2 u_i^2)` with `w = 1/2` at the ends and `1` inside.
/// Returns `(I, u)`; `I` is the result of [`crate::trapezoid()`] bit for bit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `y`, `dx`, `u_y` or a length that differs.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::trapezoid_u;
/// let (i, u) = trapezoid_u(&[1.0_f64, 2.0, 4.0], &[0.1; 3], 1.0).unwrap();
/// assert_eq!(i, 4.5);
/// assert!((u - 0.1 * 1.5_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `u_y` has the unit of `y`; the uncertainty has the unit of the integral.
/// See `spec/trapezoid_u.yaml` for source/read status.
///
/// # See also
/// [`trapezoid_x_u`], [`simpson_u`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#trapezoid_u`.
pub fn trapezoid_u<T: Float>(y: &[T], u_y: &[T], dx: T) -> Result<(T, T), Error<T>> {
    let value = trapezoid(y, dx)?;
    check_len(y.len(), u_y.len())?;
    check_unc(u_y)?;
    let last = y.len().saturating_sub(1);
    let mut var = T::ZERO;
    if last > 0 {
        for (i, ui) in u_y.iter().enumerate() {
            let w = if i == 0 || i == last { T::HALF } else { T::ONE };
            let t = w * *ui;
            var += t * t;
        }
    }
    Ok((value, dx.abs() * var.sqrt()))
}

/// Uniform-grid Simpson integral and its standard uncertainty for independent sample
/// uncertainties: `u(I) = |dx| * sqrt(sum w_i^2 u_i^2)` with the weights of [`crate::simpson()`].
/// Returns `(I, u)`; `I` is the result of [`crate::simpson()`] bit for bit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `y`, `dx`, `u_y` or a length that differs.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::simpson_u;
/// let (i, u) = simpson_u(&[0.0_f64, 1.0, 4.0], &[0.3; 3], 1.0).unwrap();
/// assert_eq!(i, 2.0 + 2.0 / 3.0);
/// assert!((u - 0.3 * (1.0_f64 + 16.0 + 1.0).sqrt() / 3.0).abs() < 1e-15);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `u_y` has the unit of `y`; the uncertainty has the unit of the integral.
/// See `spec/simpson_u.yaml` for source/read status.
///
/// # See also
/// [`simpson_x_u`], [`trapezoid_u`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#simpson_u`.
pub fn simpson_u<T: Float>(y: &[T], u_y: &[T], dx: T) -> Result<(T, T), Error<T>> {
    let value = simpson(y, dx)?;
    check_len(y.len(), u_y.len())?;
    check_unc(u_y)?;
    let n = y.len();
    if n < 3 {
        return trapezoid_u(y, u_y, dx).map(|(_, u)| (value, u));
    }
    let (one, two, four) = (T::ONE, T::from_u32(2), T::from_u32(4));
    let three = T::from_u32(3);
    let twelve = T::from_u32(12);
    // Weights in units of `dx`. Odd `n`: 1,4,2,...,4,1 over 3. Even `n`: the same pattern on
    // the first `n - 1` points, then the tail terms of `simpson`.
    let m = if n % 2 == 0 { n - 1 } else { n };
    let mut var = T::ZERO;
    for (i, ui) in u_y.iter().enumerate() {
        let mut w = if i >= m {
            T::ZERO
        } else if i == 0 || i == m - 1 {
            one / three
        } else if i % 2 == 1 {
            four / three
        } else {
            two / three
        };
        if n % 2 == 0 {
            if i == n - 1 {
                w += T::from_u32(5) / twelve;
            } else if i == n - 2 {
                w += two / three;
            } else if i == n - 3 {
                w -= one / twelve;
            }
        }
        let t = w * *ui;
        var += t * t;
    }
    Ok((value, dx.abs() * var.sqrt()))
}

/// Trapezoid integral with uncertain coordinates and samples (all independent). Returns
/// `(I, u)` with `u^2 = sum w_i^2 u_y_i^2 + sum (dI/dx_i)^2 u_x_i^2`, where
/// `dI/dx_0 = -(y_0 + y_1)/2`, `dI/dx_i = (y_{i-1} - y_{i+1})/2` and
/// `dI/dx_{n-1} = (y_{n-2} + y_{n-1})/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`trapezoid_x_u`] and for a bad `u_x`.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::trapezoid_xy_u;
/// let (i, u) = trapezoid_xy_u(&[0.0_f64, 1.0], &[0.1, 0.1], &[1.0, 1.0], &[0.0, 0.0]).unwrap();
/// assert_eq!(i, 1.0);
/// assert!((u - 0.1 * 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: `u_x` has the unit of `x`, `u_y` the unit of `y`; the uncertainty has the unit of the integral.
/// See `spec/trapezoid_xy_u.yaml` for source/read status.
///
/// # See also
/// [`trapezoid_x_u`], [`integral_u_cov`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#trapezoid_xy_u`.
pub fn trapezoid_xy_u<T: Float>(
    x: &[T],
    u_x: &[T],
    y: &[T],
    u_y: &[T],
) -> Result<(T, T), Error<T>> {
    check_x(x)?;
    check_len(x.len(), u_x.len())?;
    check_len(x.len(), y.len())?;
    check_len(x.len(), u_y.len())?;
    check_samples(y)?;
    check_unc(u_x)?;
    check_unc(u_y)?;
    let n = x.len();
    let mut value = T::ZERO;
    let mut var = T::ZERO;
    for i in 0..n {
        let w = trap_weight(x, i);
        value += w * at(y, i);
        let d = if i == 0 {
            T::ZERO - (at(y, 0) + at(y, 1)) * T::HALF
        } else if i == n - 1 {
            (at(y, n - 2) + at(y, n - 1)) * T::HALF
        } else {
            (at(y, i - 1) - at(y, i + 1)) * T::HALF
        };
        let (a, b) = (w * at(u_y, i), d * at(u_x, i));
        var += a * a + b * b;
    }
    Ok((value, var.sqrt()))
}

/// Area of a peak over a straight baseline, with the exact uncertainty. Returns `(area, u)`.
///
/// The baseline is the straight line through (mean `x`, mean `y`) of the `n_base` samples that
/// end at `i_start` and of the `n_base` samples that start at `i_end`. The area is the
/// trapezoid integral of `y - baseline` from `x[i_start]` to `x[i_end]`. It is linear in `y`,
/// so `u^2 = sum w_i^2 u_i^2` over the samples `i_start - n_base + 1 ..= i_end + n_base - 1`.
/// Adding a line `a + b x` to `y` does not change the area. `n_base = 1` uses the two end
/// samples.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the faults of [`trapezoid_x_u`], `i_start >= i_end`,
/// `i_end >= x.len()`, `n_base == 0`, or a baseline window that leaves the data.
///
/// # Examples
///
/// ```
/// use ricemath_quad::sampled::peak_area_with_baseline;
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
/// let y = [1.0, 1.0, 3.0, 1.0, 1.0];
/// let (area, _u) = peak_area_with_baseline(&x, &y, &[0.1; 5], 1, 3, 1).unwrap();
/// assert_eq!(area, 2.0);
/// ```
///
/// # Usage
/// Arithmetic uses the caller type `T` (`f32` or `f64`). Units: the area has the unit of `y` times the unit of `x`; indices count samples.
/// See `spec/peak_area_with_baseline.yaml` for source/read status.
///
/// # See also
/// [`trapezoid_x_u`], [`weights_between`].
///
/// # References
///
/// - Method: `docs/methods/sampled.md#peak_area_with_baseline`.
pub fn peak_area_with_baseline<T: Float>(
    x: &[T],
    y: &[T],
    u_y: &[T],
    i_start: usize,
    i_end: usize,
    n_base: usize,
) -> Result<(T, T), Error<T>> {
    check_x(x)?;
    check_len(x.len(), y.len())?;
    check_len(x.len(), u_y.len())?;
    check_samples(y)?;
    check_unc(u_y)?;
    let n = x.len();
    if n_base == 0 || i_start >= i_end || i_end >= n || i_start + 1 < n_base || i_end + n_base > n {
        return Err(bad("indices or baseline window out of range"));
    }
    let nb = T::from_u32(u32::try_from(n_base).map_err(|_| bad("n_base is too large"))?);
    let first = i_start + 1 - n_base;
    let last = i_end + n_base - 1;
    let mut xa = T::ZERO;
    let mut xb = T::ZERO;
    for k in 0..n_base {
        xa += at(x, first + k);
        xb += at(x, i_end + k);
    }
    xa = xa / nb;
    xb = xb / nb;
    let (x_s, x_e) = (at(x, i_start), at(x, i_end));
    let width = x_e - x_s;
    let c = ((x_s + x_e) * T::HALF - xa) / (xb - xa);
    let g_start = width * (T::ONE - c) / nb;
    let g_end = width * c / nb;
    let mut value = T::ZERO;
    let mut var = T::ZERO;
    for i in first..=last {
        let left = if i > i_start && i <= i_end {
            at(x, i) - at(x, i - 1)
        } else {
            T::ZERO
        };
        let right = if i >= i_start && i < i_end {
            at(x, i + 1) - at(x, i)
        } else {
            T::ZERO
        };
        let mut w = (left + right) * T::HALF;
        if i <= i_start {
            w -= g_start;
        }
        if i >= i_end {
            w -= g_end;
        }
        value += w * at(y, i);
        let t = w * at(u_y, i);
        var += t * t;
    }
    Ok((value, var.sqrt()))
}
