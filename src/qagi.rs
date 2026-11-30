//! QUADPACK QAGI: integration over an infinite or a half-infinite range.
//!
//! Status: planned. Row `QAGI-INFINITE-RANGE` writes this module and its test file
//! `tests/qagi.rs`, and sets `status: implemented` in `spec/qagi.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub fn qagi<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>
//! ```
//!
//! Method: QUADPACK `dqagie`. One or both limits are infinite: `[a, +inf)` is `inf = 1`, bound
//! `a`; `(-inf, b]` is `inf = -1`, bound `b`; `(-inf, +inf)` is `inf = 2` (two calls of `f` for
//! each node). The range is mapped onto `(0, 1]` with `x = bound + (1 - t) / t` and the
//! transformed 15-point rule `dqk15i` is applied there. Write `dqk15i` in this module and use the
//! crate-internal loop of `qags` (row `QAGS-ADAPTIVE-WITH-EXTRAPOLATION`) with it. `b < a` is
//! allowed and gives the negative value. Two finite limits: `InvalidInput` (use `qags`).
//!
//! Source: QUADPACK `dqagie.f`, `dqk15i.f` and `dqagi.f` of netlib (public domain).
