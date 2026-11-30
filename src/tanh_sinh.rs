//! Tanh-sinh (double exponential) integration over a finite range.
//!
//! Status: planned. Row `TANH-SINH-FINITE-RANGE` writes this module and its test file
//! `tests/tanh_sinh.rs`, and sets `status: implemented` in `spec/tanh_sinh.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn tanh_sinh<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: the substitution `x = c + h tanh(pi/2 sinh t)` (`c` the center, `h` the half length) and
//! the trapezoid rule in `t` with step `2^-k`, `k = 0, 1, 2, ...`; each level adds only the new
//! points. Compute each node as its distance from the nearer limit (`a + d` or `b - d`, with
//! `d = h / (exp(pi/2 sinh t) cosh(pi/2 sinh t))`), so that nodes near a limit have full precision
//! and an end-point singularity is not evaluated at the limit. Stop the sum in `t` when the terms
//! are below `EPSILON` times the sum, or when the node is a limit. The error estimate of a level is
//! the difference from the level before; stop with `Converged` when it meets
//! `options.tolerance(value)`. `steps` is the number of levels. The limits are never evaluated.
//!
//! Source: Takahasi and Mori (1974) and Bailey, Jeyabalan and Li (2005) were not read
//! (`read: none`). Route X of the fixtures: `scipy.integrate.tanhsinh` (BSD-3-Clause), scipy
//! 1.16.3.
