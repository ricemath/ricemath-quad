//! Exp-sinh (double exponential) integration over a half-infinite range.
//!
//! Status: planned. Row `EXP-SINH-AND-SINH-SINH-INFINITE-RANGES` writes this module and its test file
//! `tests/exp_sinh.rs`, and sets `status: implemented` in `spec/exp_sinh.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn exp_sinh<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: for `[a, +inf)` the substitution `x = a + exp(pi/2 sinh t)` and the trapezoid rule in
//! `t` with step `2^-k`, levels as in `tanh_sinh`; `(-inf, b]` uses `x = b - exp(pi/2 sinh t)`.
//! Exactly one limit must be infinite, else `InvalidInput`. `b < a` gives the negative value.
//! Stop the sum in `t` when the terms are below `EPSILON` times the sum or the node overflows.
//!
//! Source: the papers of the double exponential rules were not read (`read: none`). Route X of
//! the fixtures: `scipy.integrate.tanhsinh` (BSD-3-Clause), scipy 1.16.3.
