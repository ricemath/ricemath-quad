# Oscillating integrals (Rust)

Row QUAD-OSCILLATING-INTEGRALS-RS. Finishes the item of `docs/expansion/x02-double-exponential-rule-for.md`.
Nothing is published. `capi/` and the other language folders are not changed; the next tasks add them.

## New signatures

All four are at the crate root and in the modules `ooura` and `filon`. `T` is `f32` or `f64` (trait `Float`).
Each returns `Result<Integral<T>, Error<T>>`. No workspace argument: the work memory is a few locals
(Filon: a stack of 64 panels on the call stack). No allocation, `no_std`, `libm` only.

```rust
pub fn ooura_sin<T: Float, F: FnMut(T) -> T>(f: F, omega: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
pub fn ooura_cos<T: Float, F: FnMut(T) -> T>(f: F, omega: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
pub fn filon_sin<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, omega: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
pub fn filon_cos<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, omega: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>
```

- `ooura_*`: integral from 0 to infinity; `omega` finite and above 0, else `Error::InvalidInput`.
- `filon_*`: finite `a`, `b`, `omega` (zero and negative allowed); `a > b` gives the negative; `a == b` gives 0 with 0 calls.
- Errors: invalid options or arguments give `Error::InvalidInput`; NaN or infinity from `f` gives `Error::NonFiniteValue`.
- Outcome: `Integral { value, abserr, evaluations, steps, status }`; `Status::Converged`, `EvaluationLimit`,
  `NoConvergence` (Ooura after 8 levels) or `SubdivisionLimit` (Filon, 64 panels deep).

## Methods

- Ooura (Publ. RIMS Kyoto Univ. 41 (2005) 971-977, equations 2.2 and 2.5, read: direct on 2026-12-23):
  `x = M p(t)`, `p(t) = t / (1 - exp(-q(t)))`, `q = 2t + a(1 - e^-t) + b(e^t - 1)`, `b = 1/4`,
  `a = b / sqrt(1 + ln(1 + pi/(wh)) / (4wh))`, `M = pi/(wh)`. Sine nodes `t = n h`, cosine nodes `t = (n + 1/2) h`.
  `p'(t) = (E - t (1 - E) q') / E^2` with `E = 1 - e^-q` (by `exp_m1`), `p(0) = 1/(2 + a + b)`,
  `p'(0) = (c0^2 - (b - a)) / (2 c0^2)` with `c0 = 2 + a + b`. Sum from both sides until two terms are below
  `EPSILON` times the sum, or `q` is above `0.7 * digits + 3`. `h` starts at 0.4 and halves; the error estimate is
  the difference of the last two levels (the nodes change with `h`, so levels do not share calls).
- Filon-type: degree 4 interpolation at five Chebyshev-Lobatto nodes on each panel, moments of `x^k sin` and
  `x^k cos` on `[-1, 1]` exact by Taylor series (`|omega| half-length < 4`) or upward integration by parts.
  Panel split in two when whole and halves differ by more than the share of the tolerance. Derived here; no QUADPACK code.

## Measured accuracy

Reference: `tests/fixtures/oscillatory.tsv` (made by `tools/oracle/gen_oscillatory.py`, mpmath at 60 digits, closed
forms and exact integration by parts). Test: `tests/oscillatory.rs` at `epsabs = epsrel = 1e-11`.

- Ooura, 23 rows (`sin(x)/x`, `sin(x)/sqrt(x)` for `omega` from 1e-3 to 1e4; `cos(x)/(1+x^2)` for 1e-3 to 30): worst relative error 3.4e-14.
- Filon, 50 rows (`x`, a quartic, `exp(x)`, `1/(1+x^2)`; `omega` from 0 to 1000): worst relative error 5.7e-14.
- The three integrals of the task (default options) agree within 2e-8.

## Languages that have the functions now

- Go: `OouraSin`, `OouraCos`, `FilonSin`, `FilonCos` (`go/oscillating.go`, test `go/oscillating_test.go`).
- WebAssembly and JavaScript: `oouraSin`, `oouraCos`, `filonSin`, `filonCos` (`wasm/js/quad.js`, test `wasm/tests/oscillating.mjs`).
- Excel add-in: not offered. An Excel range holds data, not a function to call; `docs/excel.md` names the four functions and sends the reader to the WebAssembly wrapper.
- Ada: not yet.

## Left out, with the reason

- `_u` (uncertainty) versions: the crate has no `_u` function for any rule, so none is added. The error estimates are
  level or split differences, not a first-order propagation rule.
- C, wasm, Python, Go, Perl, Ada, MATLAB, Excel, Java bindings: the next tasks. `tools/check_pages.py` lists the four
  names in `RUST_ONLY`; a binding task removes the names it covers.
- QUADPACK `qawo`/`qawf`: not built; these rules cover the same job.
- Filon degree: fixed at 4, so polynomials of higher degree are not exact on one panel.

## Languages

Rust and the C library (`rm_quad_ooura_sin`, `rm_quad_ooura_cos`, `rm_quad_filon_sin`, `rm_quad_filon_cos`, with `_f32`) have these functions. The other languages do not yet.
