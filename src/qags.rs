//! QUADPACK QAGS: global adaptive integration with extrapolation (the routine of `scipy.integrate.quad`).
//!
//! Status: planned. Row `QAGS-ADAPTIVE-WITH-EXTRAPOLATION` writes this module and its test file
//! `tests/qags.rs`, and sets `status: implemented` in `spec/qags.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn qags<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: QUADPACK `dqagse` with the 21-point pair (`crate::kronrod::apply` with `Pair::Gk21`,
//! seed) and the epsilon algorithm (`crate::extrapolation::EpsilonTable`, row
//! `EPSILON-ALGORITHM-EXTRAPOLATION-TABLE`). Port the whole control flow of `dqagse`: the first
//! rule, the bisection loop, `dqpsrt`, the extrapolation on the small intervals (`level`,
//! `erlarg`, `ertest`, `ktmin`), the status codes `ier = 1` to `5` and the final result rules.
//! Write the loop as a crate-internal function that takes the local rule as a closure
//! `FnMut(T, T) -> Result<RuleEstimate<T>, Error<T>>`, so that `qagi` (row
//! `QAGI-INFINITE-RANGE`) uses the same loop with its transformed 15-point rule. Finite limits
//! only; `a == b` gives value 0, 0 evaluations, status `Converged`.
//!
//! Source: QUADPACK `dqagse.f`, `dqpsrt.f` and `dqags.f` of netlib (public domain). Behaviour
//! reference: `scipy.integrate.quad` (BSD-3-Clause), scipy 1.16.3: route X of the fixtures.
