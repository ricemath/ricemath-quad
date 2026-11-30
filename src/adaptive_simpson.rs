//! Adaptive Simpson integration.
//!
//! Status: planned. Row `ROMBERG-AND-ADAPTIVE-SIMPSON` writes this module and its test file
//! `tests/adaptive_simpson.rs`, and sets `status: implemented` in `spec/adaptive_simpson.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn adaptive_simpson<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: Simpson's rule on an interval and on its two halves; accept when
//! `|S_left + S_right - S| <= 15 * tol` and add `(S_left + S_right - S) / 15`; else recurse into the
//! halves with `tol / 2` each. The start tolerance is `options.tolerance` of the first Simpson
//! value. Use a fixed stack of at most 50 levels (no allocation, no recursion deeper than 50); a
//! level-50 interval is accepted and the status becomes `SubdivisionLimit`. `abserr` is the sum of
//! `|S_left + S_right - S| / 15`. `steps` is the number of accepted intervals. The limits are
//! evaluated: finite limits only.
//!
//! Source: the classical method; no source text was read (`read: none`). Route X of the
//! fixtures: `scipy.integrate.quad` (a different method).
