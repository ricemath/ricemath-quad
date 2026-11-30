//! QUADPACK QAG: global adaptive integration with a Gauss-Kronrod pair of your choice.
//!
//! Status: planned. Row `QAG-GLOBAL-ADAPTIVE-GAUSS-KRONROD` writes this module and its test file
//! `tests/qag.rs`, and sets `status: implemented` in `spec/qag.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn qag<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, pair: Pair, options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: QUADPACK `dqage` (the driver `dqag` adds only the work array checks). Start with one
//! rule on `[a, b]`; then bisect the subinterval with the largest error estimate, apply the pair
//! to both halves, and stop when the sum of the error estimates is at most
//! `options.tolerance(sum of results)` (QUADPACK `errbnd`). Port the roundoff tests (`iroff1`,
//! `iroff2`, `ier = 2`), the bad-integrand test (`ier = 3`) and the subdivision limit (`ier = 1`)
//! of `dqage`, and the order of the error list of `dqpsrt`. The rule is `crate::kronrod::apply`
//! (crate-internal, seed; call it, do not edit it). Finite limits only; `a == b` gives value 0,
//! 0 evaluations, status `Converged`. The work area holds the final partition.
//!
//! Source: QUADPACK `dqage.f`, `dqpsrt.f` and `dqag.f` of netlib (public domain; sha256 in
//! `PROVENANCE.md`). The book of Piessens et al. (1983) was not read (`read: none`).
