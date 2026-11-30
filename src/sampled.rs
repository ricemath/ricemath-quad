//! Rules for sampled data: the trapezoid rule (even and uneven spacing) and Simpson's rule.
//!
//! Status: planned. Row `SAMPLED-DATA-TRAPEZOID-AND-SIMPSON` writes this module and its test file
//! `tests/sampled.rs`, and sets `status: implemented` in `spec/trapezoid.yaml`, `spec/trapezoid_x.yaml`, `spec/simpson.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn trapezoid<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>>
//! pub fn trapezoid_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>>
//! pub fn simpson<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>>
//! ```
//!
//! `trapezoid`: `sum dx * (y[i] + y[i+1]) / 2`. `trapezoid_x`: `sum (x[i+1] - x[i]) * (y[i] + y[i+1]) / 2`
//! (any order of `x`). `simpson`: the rule of `scipy.integrate.simpson` (scipy 1.16.3) for even
//! spacing: an odd number of samples gives the composite rule `dx / 3 * sum (y0 + 4 y1 + y2)`; an
//! even number `n >= 4` gives the composite rule on the first `n - 1` samples plus
//! `5 dx / 12 * y[n-1] + 2 dx / 3 * y[n-2] - dx / 12 * y[n-3]` (Cartwright's correction); `n = 2`
//! gives the trapezoid. One sample gives 0. No sample, a length difference of `x` and `y`, or a
//! value that is not finite gives `InvalidInput`.
//!
//! Source: `scipy.integrate.trapezoid` and `scipy.integrate.simpson` (BSD-3-Clause), scipy 1.16.3,
//! `scipy/integrate/_quadrature.py` (the Simpson code was read directly; the trapezoid code was
//! not read); Cartwright (2017) was not read (`read: via scipy`).
