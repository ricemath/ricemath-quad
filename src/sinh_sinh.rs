//! Sinh-sinh (double exponential) integration over the whole real line.
//!
//! Status: planned. Row `EXP-SINH-AND-SINH-SINH-INFINITE-RANGES` writes this module and its test file
//! `tests/sinh_sinh.rs`, and sets `status: implemented` in `spec/sinh_sinh.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn sinh_sinh<T: Float, F: FnMut(T) -> T>(f: F, options: &Options<T>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: the substitution `x = sinh(pi/2 sinh t)` and the trapezoid rule in `t` with step
//! `2^-k`, levels as in `tanh_sinh`. The range is `(-inf, +inf)`.
//!
//! Source: the papers of the double exponential rules were not read (`read: none`). Route X of
//! the fixtures: `scipy.integrate.tanhsinh` (BSD-3-Clause), scipy 1.16.3.
