//! The epsilon algorithm of Wynn in the form of QUADPACK `dqelg`, for the extrapolation of `qags`.
//!
//! Status: planned. Row `EPSILON-ALGORITHM-EXTRAPOLATION-TABLE` writes this module and its test file
//! `tests/extrapolation.rs`, and sets `status: implemented` in `spec/epsilon_table.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the method, the citations
//! and the routes):
//!
//! ```text
//! pub struct EpsilonTable<T>
//! pub struct Extrapolation<T> { pub value: T, pub abserr: T }
//! pub fn new() -> Self
//! pub fn len(&self) -> usize
//! pub fn is_empty(&self) -> bool
//! pub fn append(&mut self, value: T)
//! pub fn push(&mut self, value: T) -> Extrapolation<T>
//! ```
//!
//! The methods are in `impl<T: Float> EpsilonTable<T>`; `EpsilonTable` also implements `Default`.
//! `EpsilonTable` holds the table `epstab` (52 values), `res3la` (3 values), the length `n`
//! (QUADPACK `numrl2`) and the call count `nres`. `append` stores a value without extrapolation
//! (as `rlist2(numrl2) = area` of `dqagse`). `push` appends the value and does one step of `dqelg`:
//! it returns the extrapolated value and its error estimate (`abserr = T::MAX` until `dqelg` has
//! three results, as QUADPACK `oflow`). `len` is `n` after the step (`dqelg` can make it smaller).
//!
//! Source: QUADPACK `dqelg.f` of netlib (public domain). The paper of Wynn (1956) and the book
//! of Piessens et al. (1983) were not read (`read: none`).
