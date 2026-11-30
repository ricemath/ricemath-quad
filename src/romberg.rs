//! Romberg integration: the trapezoid rule with Richardson extrapolation.
//!
//! Status: planned. Row `ROMBERG-AND-ADAPTIVE-SIMPSON` writes this module and its test file
//! `tests/romberg.rs`, and sets `status: implemented` in `spec/romberg.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn romberg<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: the trapezoid rule with `2^k` intervals, `k = 0, 1, ...` (each level adds the new
//! midpoints), and the Richardson table `R(k, j) = R(k, j-1) + (R(k, j-1) - R(k-1, j-1)) / (4^j - 1)`
//! in a fixed array of at most 20 levels (no allocation). The error estimate is
//! `|R(k, k) - R(k-1, k-1)|`; stop with `Converged` when it meets `options.tolerance(value)` at
//! level 5 or later. `steps` is the number of levels. The limits are evaluated: finite limits only.
//!
//! Source: the classical method; no source text was read (`read: none`). Route X of the
//! fixtures: `scipy.integrate.quad` (a different method).
