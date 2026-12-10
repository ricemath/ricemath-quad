# ricemath-quad

`ricemath-quad` calculates one-dimensional integrals (quadrature) in Rust.
It is for engineers and scientists who must integrate a function or sampled data.
It uses Gauss-Legendre, Gauss-Kronrod, QUADPACK QAG/QAGS/QAGI, double exponential, Romberg, Simpson and trapezoid rules.
Each routine gives a value and, where the method has one, an error estimate.

- `no_std` when you disable the default `std` feature.
- No allocation: you supply the subdivision storage.
- No unsafe code in the default build.
- `f32` and `f64` for all scalar routines.
- The batch kernels give the same bits as the scalar rules.

## Install

```sh
cargo add ricemath-quad
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-quad = "0.1"
```

For `no_std` use, set `default-features = false` in the dependency entry.

## Example

This example integrates x² from 0 to 1 with QUADPACK QAGS.
Check convergence before you use the value. The absolute error is an estimate.

```rust
use ricemath_quad::{Options, Workspace, qags};
let options = Options::<f64>::default();
let mut workspace = Workspace::<f64, 50>::new();
let integral = qags(|x| x * x, 0.0, 1.0, &options, &mut workspace).unwrap();
assert!(integral.is_converged());
assert!((integral.value - 1.0 / 3.0).abs() <= integral.abserr);
assert!(integral.abserr <= options.tolerance(integral.value));
assert!(integral.evaluations <= options.max_evaluations);
assert!(integral.steps > 0);
assert_eq!(integral.status.ier(), 0);
```

## What you can calculate

The [guide index and “Which function do I need?” map](docs/guide/index.md)
helps you find a function by task or by method name.

- [Integrate a function over a finite interval](docs/guide/integrate-function-finite-interval.md): adaptive QUADPACK QAG/QAGS, tanh-sinh, Romberg and adaptive Simpson.
- [Integrate over infinite intervals](docs/guide/integrate-function-infinite-interval.md): QUADPACK QAGI, exp-sinh and sinh-sinh.
- [Apply fixed Gauss quadrature rules](docs/guide/gauss-legendre-gauss-kronrod-quadrature.md): Gauss-Legendre and Gauss-Kronrod.
- [Integrate sampled data](docs/guide/integrate-sampled-data.md): uniform or uneven trapezoid rules and the uniform Simpson rule.
- [Extrapolate a sequence limit](docs/guide/extrapolate-sequence-limit.md): Wynn's epsilon algorithm.

## Functions

This index follows the re-exports in [src/lib.rs](src/lib.rs).
The crate assigns no physical units. Let X mean coordinate units and Y mean integrand units.
Then I = Y × X means integral units (for example, seconds, watts and joules).
Limits, spacing and coordinates use X. Samples and closure outputs use Y.
`abserr` and `epsabs` use I. `epsrel`, counts and rule orders have no dimension.

| Function | Returns (units) | Main inputs (units) | Method and input note |
| --- | --- | --- | --- |
| `gauss_legendre` | `Result<T, Error<T>>`: value (I) | `f`: X → Y; `a`, `b` (X); `n` (count) | [Gauss-Legendre](spec/gauss_legendre.yaml); orders in `GAUSS_LEGENDRE_ORDERS`; no error estimate. |
| `gauss_kronrod` | `Result<RuleEstimate<T>, Error<T>>`: `result`, `abserr`, `resabs`, `resasc` (I) | `f`: X → Y; `a`, `b` (X); `Pair` | [Gauss-Kronrod](spec/gauss_kronrod.yaml); six QUADPACK pairs, one interval. |
| `qag` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); pair, options, workspace | [QUADPACK QAG](spec/qag.yaml); adaptive subdivision with a pair that you choose. |
| `qags` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options, workspace | [QUADPACK QAGS](spec/qags.yaml); finite range with epsilon extrapolation. |
| `qagi` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options, workspace | [QUADPACK QAGI](spec/qagi.yaml); one or two infinite limits. |
| `tanh_sinh` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Tanh-sinh](spec/tanh_sinh.yaml); finite range; endpoint singularities are permitted. |
| `exp_sinh` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Exp-sinh](spec/exp_sinh.yaml); exactly one infinite limit. |
| `sinh_sinh` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; options | [Sinh-sinh](spec/sinh_sinh.yaml); whole real line, no limit arguments. |
| `romberg` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Romberg](spec/romberg.yaml); trapezoid refinement and Richardson extrapolation. |
| `adaptive_simpson` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Adaptive Simpson](spec/adaptive_simpson.yaml); finite range with error correction. |
| `trapezoid` | `Result<T, Error<T>>`: value (I) | `y` (Y); `dx` (X) | [Composite trapezoid](spec/trapezoid.yaml); samples at equal spacing. |
| `trapezoid_x` | `Result<T, Error<T>>`: value (I) | `x` (X); `y` (Y) | [Composite trapezoid](spec/trapezoid_x.yaml); uses the coordinates in the given order. |
| `simpson` | `Result<T, Error<T>>`: value (I) | `y` (Y); `dx` (X) | [Composite Simpson](spec/simpson.yaml); scipy's Cartwright correction for even sample counts. |
| `EpsilonTable::push` | `Extrapolation<T>`: `value`, `abserr` (sequence units) | next sequence value (sequence units) | [Wynn epsilon](spec/epsilon_table.yaml), QUADPACK `dqelg`; a method on the exported table type. |

`Integral` also records `evaluations`, `steps` and `status`.
`Options::tolerance(value)` calculates the stop tolerance. `Options::validate()` checks the options.
`Workspace::<T, N>::new()` gives subdivision storage that the caller owns.
`Pair` identifies the Gauss-Kronrod pair. `VERSION` is the crate version.
The [batch module](src/batch.rs) has more functions under `ricemath_quad::batch`.

## Errors and inputs

The integration functions return `Result<_, Error<T>>`. `EpsilonTable::push` returns an estimate directly.

- `Error::InvalidInput { reason }`: invalid limits or options, an unsupported Gauss-Legendre order, empty samples, nonfinite samples or spacing, or `x` and `y` of different lengths.
- `Error::NonFiniteValue { x, value }`: the closure returned NaN or infinity at a sample point.
- `Ok(Integral)` can have a status that is not converged: `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent` or `EvaluationLimit`. It holds the best available value, but its error estimate is less reliable. Check `is_converged()` or `status`.

Finite-range routines require finite limits. QAGI requires at least one infinite limit.
Exp-sinh requires exactly one infinite limit. NaN limits and equal infinities are invalid.
If you reverse valid limits, the value changes sign. Equal finite limits return zero and do not call the closure.
Sample rules accept negative or zero spacing. `trapezoid_x` accepts repeated or decreasing coordinates.
One sample returns zero. Simpson with two samples uses the trapezoid rule.

Tolerances must be finite and not negative. `max_evaluations` must be positive.
When `epsabs` is zero, `epsrel` must be at least `max(50 * T::EPSILON, 0.5e-28)`.
The stop rule is `abserr <= max(epsabs, epsrel * abs(value))`.
The defaults are `epsabs = epsrel = 1.49e-8` for `f64` and `3.45e-4` for `f32`, and `max_evaluations = 100_000`.
See [Options](src/options.rs).
A full workspace returns `SubdivisionLimit`. Set its capacity with `Workspace::<T, N>`.

## Number types

All scalar routines support `f32` and `f64` through the sealed `Float` trait.
Set the type on the closure, the samples or the options.
For `no_std` use, disable the default `std` feature with `default-features = false`.
The crate allocates nothing and forbids unsafe code in the default build. Transcendental math uses `libm`.

## Accuracy and validation

- Route O uses mpmath at 60 digits. For adaptive routines it gives the exact integral. For fixed and sampled rules it gives the exact rule at the float nodes or samples. Thus it does not guarantee the error of a fixed rule against the integral.
- Route X uses independent references: scipy for adaptive and sampled routines, Gauss checks for fixed rules, and mpmath Shanks for sequences. The [specs](spec/) define each route.
- Route P checks counts, limits, reversed intervals, additivity and error estimates where the spec says so. These are tested properties, not universal guarantees.
- The [validation report](docs/validation-report.json) records each type separately: 58 rows per fixed rule and per QAG/QAGS/tanh-sinh, 24 QAGI, 19 exp-sinh, 5 sinh-sinh, 48 Romberg/adaptive Simpson, 64 trapezoid/Simpson, 40 uneven trapezoid and 7 sequences.
- For example, QAGS converges on 57/58 rows for each type: f64 has 57 required and 0 extra; f32 has 28 required and 29 extra. `max_o_ratio` is the error divided by the route tolerance on the rows that the route checks. It is not a relative error and not a promised accuracy.

## Batch API and SIMD

The batch kernels are scalar by default. To use SIMD, run `cargo add ricemath-quad --features simd`.
Only the opt-in `simd` feature compiles the unsafe architecture kernels.

- `gauss_legendre_batch` applies one rule to many intervals. The callback calculates up to 64 lanes at once.
- `trapezoid_batch` and `simpson_batch` integrate many series of equal length in sample-major layout.
- Shape errors are the typed `BatchError`. The crate finds them before it calculates a lane.
- The results have the same bits as the scalar rules.
- Kernels: x86-64-v3 AVX2 (selected at run time), aarch64 NEON, and scalar on other targets. Set `RICEMATH_QUAD_BATCH_KERNEL=scalar` to force the scalar kernel.
- The measured speed-ups are in [docs/benchmarks.md](docs/benchmarks.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python: the package `pyrmathquad` in `python/` (ctypes and pyo3, f64 and f32).
Status: partial. It does not expose `qagp`. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library for C: static and shared libraries in `capi/`, a thin layer over this crate.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript: a module, a wrapper and TypeScript declarations in `wasm/`.
Install from npm: `npm install @ricemath/quad`.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a port for Go: a standard-library port for `float32` and `float64` in `go/`.
Status: partial. It does not include `qagp`. See [docs/go.md](docs/go.md).

Install: `go get ricemath.com/quad@latest`. Documentation: https://pkg.go.dev/ricemath.com/quad

### Perl

The repository of this crate also contains a binding over the C library for Perl: `Math::RiceMath::Quad` in `perl/` with FFI::Platypus.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel: Office.js custom functions over the WebAssembly wrapper.
Status: partial. It has only the sampled rules, the defaults and the epsilon limit, in `f64`. See [docs/excel.md](docs/excel.md).

## Citations and licence

The read states below are the states that [spec/](spec/) and [PROVENANCE.md](PROVENANCE.md) record.
They do not claim that this document consulted the papers. The full notices are in [NOTICE](NOTICE).

- QUADPACK, Robert Piessens, Elise de Doncker-Kapenga, Christoph W. Ueberhuber, and David K. Kahaner: [netlib Fortran routines](https://netlib.org/quadpack/), public domain; `read: direct`. Locators: the named subroutines' prologues and code, plus the rule data statements, as listed per spec.
- Piessens et al. (1983), *QUADPACK: A Subroutine Package for Automatic Integration*: `read: none`; locator: missing.
- Gauss (1814 and later texts), Gauss-Legendre rule: `read: none`; locator: missing. Repository table generator: `read: direct`; locators: `gauss_legendre`, `check_degree`, and `kronrod` in `tools/oracle/rules.py`.
- H. Takahasi and M. Mori (1974), *Double exponential formulas for numerical integration*: `read: none`; locator: missing. The exp-sinh and sinh-sinh specs also cite later double exponential papers with locator missing.
- P. Wynn (1956), *On a device for computing the e_m(S_n) transformation*: `read: none`; locator: missing.
- Classical Romberg, Simpson, and trapezoid methods: paper locators missing; `read: none` where the specs record a classical-method citation.
- scipy 1.16.3, BSD-3-Clause: Simpson source `read: direct`, locator: `simpson` and `_basic_simpson` in `scipy/integrate/_quadrature.py`. The reference-only `quad`, `tanhsinh`, and `trapezoid` citations record `read: none` (behaviour only, or numpy's trapezoid).
- K. V. Cartwright (2017), *Simpson's Rule Cumulative Integration with MS Excel and Irregularly-spaced Data*: `read: via` scipy's `simpson` references; paper not read; locator: missing.
- mpmath 1.3.0 and numpy 2.3.5, BSD-3-Clause: documentation permitted for oracle generation; provenance records their use, without a separate `read` field. `libm`, MIT OR Apache-2.0, is the Rust dependency.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
