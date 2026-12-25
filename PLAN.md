# PLAN: ricemath-quad

Status 2026-11-30: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner
to publish; nothing is published and `publish = false` remains set. The owner does the first
publish. Plan source: the owner's `ricemathplan` directory (row NUM-2).

## Scope of release 0.1

One-dimensional integration of a closure `f: FnMut(T) -> T` for `f32` and `f64`:

- Gauss-Legendre rules of 1 to 20, 24, 32, 40, 48, 64, 96 and 128 points (seed).
- The six Gauss-Kronrod pairs of QUADPACK, `dqk15` to `dqk61`, with the QUADPACK error estimate
  (seed).
- `qag`: global adaptive integration with a chosen pair (QUADPACK `dqag`/`dqage`).
- `EpsilonTable`: the epsilon algorithm of QUADPACK `dqelg`.
- `qags`: adaptive integration with extrapolation (QUADPACK `dqags`/`dqagse`, the routine of
  `scipy.integrate.quad`).
- `qags::qagp`: implemented finite integration with interior break points (`spec/qagp.yaml`),
  available through the Rust module and C and Perl surfaces.
- `qagi`: infinite and half-infinite ranges (QUADPACK `dqagi`/`dqagie`, `dqk15i`).
- The double exponential rules: `tanh_sinh` (finite range), `exp_sinh` (half-infinite),
  `sinh_sinh` (whole line).
- The classic rules: `romberg`, `adaptive_simpson`.
- Sampled data: `trapezoid`, `trapezoid_x`, `simpson` (the even-n rule of `scipy.integrate.simpson`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no unsafe code; no allocation;
`publish = false` until the owner publishes; no dependency on another ricemath crate.

Current checkout binding scope includes C, WebAssembly/JavaScript, Go/cgo, Perl, Excel,
and Python (the standard-library ctypes package and the pyo3 extension, including its batch
API). These surfaces are implemented additions to the original 0.1 inventory, not deferred
work. Python does not expose `qagp`; neither do WebAssembly/JavaScript, Go/cgo or Excel. Refer to each
binding's declarations and documentation for its actual inventory. Nothing is published.

Done after 0.1 (Rust only): the Ooura rule for Fourier integrals on a half-line and the adaptive Filon-type rule on a finite range (`ooura_sin`, `ooura_cos`, `filon_sin`, `filon_cos`).

Done after 0.1 (Rust only): integrals in 2 to 8 dimensions (`cubature` with the pair of degree 7 and 5), nested integration in 2 and 3 dimensions (`nested2`, `nested3`), and rules on a triangle and a tetrahedron (`triangle_sym2`, `tetrahedron_sym2`, `triangle_gauss`, `tetrahedron_gauss`) in the module `cubature`; see `docs/expansion/cubature-rs.md`.

Done after 0.1 (Rust only): sampled data with weights, running integrals, Simpson for uneven spacing, exact uncertainty and peak area over a baseline (13 functions in `sampled`; see `docs/expansion/sampled-data-with-uncertainty-rs.md`).

Done after 0.1 (Rust only): the Cauchy principal value of an integral of f(x)/(x - c) (`cauchy_pv` on a finite range, `cauchy_pv_infinite` on the whole line) in the module `principal_value`; see `docs/expansion/cauchy-principal-value.md`.

Later, not in 0.1: QUADPACK `qawo`/`qawf` (Fourier; the Rust rules above cover the same job with another method), `qaws` (algebraic and
log weights), `qawc` (the QUADPACK routine for the Cauchy principal value; `cauchy_pv` gives the value by another method), `qng`; Gauss-Jacobi, Gauss-Laguerre and Gauss-Hermite
rules; vector-valued integrands; the platform
matrix of the owner decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| Q1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and operations the rules need. All math except `abs`, `min`, `max` and the comparisons goes through `libm`. |
| Q2 | Signatures: `fn name<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, ...) -> Result<_, Error<T>>`. `b < a` is allowed and gives the negative value. The finite-range routines reject an infinite limit (`InvalidInput`); `qagi` and `exp_sinh` take one or two infinite limits, `sinh_sinh` takes none. `a == b` gives 0 with no call of `f` (QUADPACK calls `f`; owner may change). |
| Q3 | `Options<T> { epsabs, epsrel, max_evaluations }`, `#[non_exhaustive]`. Stop rule `abserr <= max(epsabs, epsrel |v|)` (QUADPACK `errbnd`). Defaults: f64 `1.49e-8` (scipy), f32 `3.45e-4` (owner may change); `max_evaluations = 100_000`. `validate` rejects NaN, negative values, `max_evaluations = 0` and the QUADPACK `ier = 6` case. |
| Q4 | `Integral<T> { value, abserr, evaluations, steps, status }`; `Status` is `Converged` or the QUADPACK codes `ier = 1` to `5`, plus `EvaluationLimit` (no QUADPACK code; `ier()` gives 1). A status other than `Converged` comes with the best value. |
| Q5 | `Error<T>` is `InvalidInput { reason }` or `NonFiniteValue { x, value }`. A NaN or infinite value of `f` stops the routine with `NonFiniteValue` (QUADPACK and scipy do not check; owner may change). |
| Q6 | The QUADPACK routines use a caller-owned `Workspace<T, const N: usize = 50>` (no allocation; 50 is the `limit` of `scipy.integrate.quad`). A full work area gives `SubdivisionLimit`. |
| Q7 | Node tables: `tools/oracle/rules.py` computes the Gauss-Legendre and Kronrod nodes and weights with mpmath at 90 digits (Newton on the Legendre recurrence; the Stieltjes polynomial for Kronrod), checks the exact degree, and compares with the data statements of the QUADPACK files: the limit is 2 units of the last printed digit (`dqk51.f` `wgk(26)` is 1.45 units off). The f32 tables are the f64 values rounded (`T::from_f64`); the generator checks that this gives the nearest f32 for every value. |
| Q8 | Fixtures: `problems` (82 problems, 58 finite, 24 infinite, 25 families, classes smooth, peaked, oscillatory, endpoint, interior, discontinuous, infinite), `rules` (every rule on every finite problem), `cases` (every routine on every problem it accepts), `samples`, `sequences`; each for f64 and f32. The exact rules are in the file headers. The rule rows use the exact sum of the rule at the float nodes (route O), so the rules are checked to rounding. |
| Q9 | Routes of the routines (exact rules in `tests/common/replay.rs`). O: `|v - o| <= tol` on `expect = converged` rows, `tol = 4 max(epsabs, epsrel |o|) + 64 eps max(l1, nf)`. X: scipy `quad` (QUADPACK, limit 50) or `tanhsinh` at the same tolerances, `|v - x| <= tol + |x - o|`. P: evaluation count, budget, honest error estimate (class smooth), reversed limits, additivity. A row is `converged` when the problem is not marked hard and the rule of the routine can meet the tolerance (header of `cases.tsv`; owner may change). The `qag` rows use `Pair::Gk21`. |
| Q10 | Tolerances of the case rows: f64 `epsabs = 1e-12`, `epsrel = 1e-10`; f32 `epsabs = 1e-5`, `epsrel = 1e-4`. Evaluation limits: `qag` and `qags` 2079 (21 (2 * 50 - 1)), `qagi` 1485 (2970 for both limits infinite), double exponential 4096, `romberg` 65537, `adaptive_simpson` 200001. |
| Q11 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec names). Only the seed rules are re-exported at the crate root now; the report row adds the other re-exports, so no row edits `src/lib.rs`. `tests/common/mod.rs` switches off `dead_code` for itself only. |
| Q12 | The test problems are written for this crate (`tools/oracle/problems.py`, not taken from a source), with a Rust mirror in `tests/common/catalog.rs`; the exact values are closed forms, checked against `mpmath.quad`. |

## Arithmetic precision and citations

Algorithms use the caller type (`f32` or `f64`) for intermediate arithmetic, transforms,
sums and error estimates. They do not integrate in f64 and cast the final result to f32.
Published coefficient rounding (evaluate a coefficient formula in f64, round that coefficient
once to f32) is distinct from this algorithm convention. Simpson's rational factors are
computed in the caller type. Tables follow Q7; double exponential pi constants are converted
from f64 to the caller type before the transform. User callback rounding is additional.

Specifications record the original source-reading status. No unread book or paper has a
verified locator: their `read: none` entries use `locator: missing`. Other unread entries
may retain descriptive route/function labels; these do not assert a source reading.
`read: via` names the intermediary;
it does not claim direct reading. Documentation updates do not change those historical reads.

## Differences from QUADPACK and scipy

- `a == b` gives 0 with no call (QUADPACK calls `f` once per rule).
- A non-finite value of `f` is an error (`NonFiniteValue`); QUADPACK and scipy go on with it.
- An infinite limit in a finite-range routine is `InvalidInput`.
- The evaluation limit (`EvaluationLimit`) is new; QUADPACK has only the subdivision limit.
- The work area is a fixed array of the caller (`N` subintervals), not `limit` and `lenw` arrays.
- QUADPACK uses `d1mach`; this crate uses `Float::EPSILON` and `Float::MIN_POSITIVE` of the type,
  also for f32.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, Gauss-Legendre, Gauss-Kronrod, tables, catalog, fixtures, stubs, specs, gate | - |
| QAG-GLOBAL-ADAPTIVE-GAUSS-KRONROD | `qag` | - |
| EPSILON-ALGORITHM-EXTRAPOLATION-TABLE | `extrapolation`: `EpsilonTable` | - |
| TANH-SINH-FINITE-RANGE | `tanh_sinh` | - |
| EXP-SINH-AND-SINH-SINH-INFINITE-RANGES | `exp_sinh`, `sinh_sinh` | - |
| ROMBERG-AND-ADAPTIVE-SIMPSON | `romberg`, `adaptive_simpson` | - |
| SAMPLED-DATA-TRAPEZOID-AND-SIMPSON | `sampled`: `trapezoid`, `trapezoid_x`, `simpson` | - |
| QAGS-ADAPTIVE-WITH-EXTRAPOLATION | `qags` (and the crate-internal loop that `qagi` uses) | epsilon row |
| QAGI-INFINITE-RANGE | `qagi` with `dqk15i` | qags row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README function table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md`, package list (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for every routine and rule, error detail, header, C smoke test, thread test, fixture replay through C with equal bits, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/` with `.d.ts`, smoke test and types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |

Each of the first six rows edits only its own module, test and spec files, so they run in
parallel without conflicts.

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is
  not installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The `converged` rows of the planned routines are a forecast of the generator (from the
  scipy results and the class of each problem), not a measurement of this crate. A row that
  cannot meet a row marked `converged` reports it; it does not change the fixture.
- The tolerance of the sequence rows has a `sqrt(eps)` part for the float epsilon table: it is
  not measured against a float `dqelg`.
- The QUADPACK book and the papers of the rules were not read (citations `read: none`).
