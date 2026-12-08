# ricemath-quad

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 18:17:19 UTC
Development branch: `dev-002`
Commits main..dev-002: 111
Commits to the 500 close: 389

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 137 | 2 | 0 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `QUAD-REFACTORY-9-REPLAY-VALIDATION-REPORT`

Last cycle close: none recorded.
<!-- factory-progress:end -->
One-dimensional numerical integration (quadrature) in Rust for engineers and scientists, using Gauss-Legendre, Gauss-Kronrod, QUADPACK QAG/QAGS/QAGI, double exponential, Romberg, Simpson, and trapezoid rules.

## What you can compute

Use the [guide index and “Which function do I need?” map](docs/guide/index.md)
to choose a function by task or method name.

- [Integrate a function over a finite interval](docs/guide/integrate-function-finite-interval.md): adaptive QUADPACK QAG/QAGS, tanh-sinh, Romberg, and adaptive Simpson.
- [Integrate over infinite intervals](docs/guide/integrate-function-infinite-interval.md): QUADPACK QAGI, exp-sinh, and sinh-sinh.
- [Apply fixed Gauss quadrature rules](docs/guide/gauss-legendre-gauss-kronrod-quadrature.md): Gauss-Legendre and Gauss-Kronrod.
- [Integrate sampled data](docs/guide/integrate-sampled-data.md): uniform or uneven trapezoid rules and uniform Simpson's rule.
- [Extrapolate a sequence limit](docs/guide/extrapolate-sequence-limit.md): Wynn's epsilon algorithm.

## Install and integrate a function

Release 0.1.0 is prepared for the owner to publish; it is not on crates.io.
Use a local checkout as a dependency, replacing the path with its location:

```toml
[dependencies]
ricemath-quad = { path = "/path/to/ricemath-quad", version = "0.1.0" }
```

Compute the integral of x² from 0 to 1 with QUADPACK QAGS.
Check convergence before using the value. The absolute error is an estimate.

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

## Find an integration function

This index follows the re-exports in [src/lib.rs](src/lib.rs).
The crate assigns no physical units: let X mean coordinate units, Y mean integrand units,
and I = Y × X mean integral units (for example, seconds, watts, and joules).
Limits, spacing, and coordinates use X; samples and closure outputs use Y.
`abserr` and `epsabs` use I; `epsrel`, counts, and rule orders are dimensionless.

| Function | Returns (units) | Main inputs (units) | Method and input note |
| --- | --- | --- | --- |
| `gauss_legendre` | `Result<T, Error<T>>`: value (I) | `f`: X → Y; `a`, `b` (X); `n` (count) | [Gauss-Legendre](spec/gauss_legendre.yaml); orders in `GAUSS_LEGENDRE_ORDERS`; no error estimate. |
| `gauss_kronrod` | `Result<RuleEstimate<T>, Error<T>>`: `result`, `abserr`, `resabs`, `resasc` (I) | `f`: X → Y; `a`, `b` (X); `Pair` | [Gauss-Kronrod](spec/gauss_kronrod.yaml); six QUADPACK pairs, a single interval. |
| `qag` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); pair, options, workspace | [QUADPACK QAG](spec/qag.yaml); adaptive subdivision with a chosen pair. |
| `qags` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options, workspace | [QUADPACK QAGS](spec/qags.yaml); finite range with epsilon extrapolation. |
| `qagi` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options, workspace | [QUADPACK QAGI](spec/qagi.yaml); at least one infinite limit. |
| `tanh_sinh` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Tanh-sinh](spec/tanh_sinh.yaml); finite range, endpoint singularities permitted. |
| `exp_sinh` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Exp-sinh](spec/exp_sinh.yaml); exactly one infinite limit. |
| `sinh_sinh` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; options | [Sinh-sinh](spec/sinh_sinh.yaml); whole real line, no limit arguments. |
| `romberg` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Romberg](spec/romberg.yaml); trapezoid refinement and Richardson extrapolation. |
| `adaptive_simpson` | `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I) | `f`: X → Y; `a`, `b` (X); options | [Adaptive Simpson](spec/adaptive_simpson.yaml); finite range with error correction. |
| `trapezoid` | `Result<T, Error<T>>`: value (I) | `y` (Y); `dx` (X) | [Composite trapezoid](spec/trapezoid.yaml); equally spaced samples. |
| `trapezoid_x` | `Result<T, Error<T>>`: value (I) | `x` (X); `y` (Y) | [Composite trapezoid](spec/trapezoid_x.yaml); coordinates used in supplied order. |
| `simpson` | `Result<T, Error<T>>`: value (I) | `y` (Y); `dx` (X) | [Composite Simpson](spec/simpson.yaml); scipy's Cartwright correction for even sample counts. |
| `EpsilonTable::push` | `Extrapolation<T>`: `value`, `abserr` (sequence units) | next sequence value (sequence units) | [Wynn epsilon](spec/epsilon_table.yaml), QUADPACK `dqelg`; a method on the exported table type. |

`Integral` also records `evaluations`, `steps`, and `status`.
`Options::tolerance(value)` computes the stopping tolerance; `Options::validate()` checks options.
`Workspace::<T, N>::new()` provides caller-owned subdivision storage.
`Pair` describes the Gauss-Kronrod pair; `VERSION` is the crate version.
The [batch module](src/batch.rs) provides additional functions under `ricemath_quad::batch`.

## Handle errors and choose inputs

Integration functions return `Result<_, Error<T>>`. `EpsilonTable::push` returns an estimate directly.

- `Error::InvalidInput { reason }`: invalid limits or options, unsupported Gauss-Legendre order, empty samples, nonfinite samples or spacing, or unequal `x`/`y` lengths.
- `Error::NonFiniteValue { x, value }`: a closure returned NaN or infinity at a sampled point.
- `Ok(Integral)` can have a nonconverged status: `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent`, or `EvaluationLimit`. It contains the best available value; its error estimate is less reliable. Check `is_converged()` or `status`.

Finite-range routines require finite limits. QAGI requires at least one infinite limit;
exp-sinh requires exactly one. NaN limits and equal infinities are invalid.
Reversing valid limits negates the value. Equal finite limits return zero without calling the closure.
Sample rules accept negative or zero spacing; `trapezoid_x` accepts repeated or decreasing coordinates.
One sample returns zero; Simpson with two samples uses the trapezoid rule.

Tolerances must be finite and nonnegative, and `max_evaluations` must be positive.
When `epsabs` is zero, `epsrel` must be at least `max(50 * T::EPSILON, 0.5e-28)`.
The stop rule is `abserr <= max(epsabs, epsrel * abs(value))`.
Defaults are `epsabs = epsrel = 1.49e-8` for `f64`, `3.45e-4` for `f32`,
and `max_evaluations = 100_000`; see [Options](src/options.rs).
A full workspace returns `SubdivisionLimit`; choose its capacity with `Workspace::<T, N>`.

All scalar routines support `f32` and `f64` through the sealed `Float` trait.
Choose the type on the closure, samples, or options. Disable the default `std` feature with
`default-features = false` in the dependency entry for `no_std` use.
The Rust crate allocates nothing and forbids unsafe code in the default build. Transcendental math uses `libm`.

## Check accuracy and validation

- Route O uses mpmath at 60 digits: exact integrals for adaptive routines, exact rules at float nodes or samples for fixed and sampled rules. This does not guarantee a fixed rule's error against the integral.
- Route X uses independent references: scipy for adaptive and sampled routines, Gauss checks for fixed rules, and mpmath Shanks for sequences; [specs](spec/) define each route.
- Route P checks counts, limits, reversed intervals, additivity, and error estimates where specified; these are tested properties, not universal guarantees.
- The [validation report](docs/validation-report.json) records each type separately: 58 rows per fixed rule and per QAG/QAGS/tanh-sinh, 24 QAGI, 19 exp-sinh, 5 sinh-sinh, 48 Romberg/adaptive Simpson, 64 trapezoid/Simpson, 40 uneven trapezoid, and 7 sequences.
- For example, QAGS converges on 57/58 rows for each type: f64 has 57 required and 0 extra; f32 has 28 required and 29 extra. `max_o_ratio` is error divided by the route tolerance on the rows that route checks, not relative error or a promised accuracy.

## Batch API and SIMD

Batch kernels are scalar by default; enable SIMD with `cargo add ricemath-quad --features simd`.
Only the opt-in `simd` feature compiles the unsafe architecture kernels.

- `gauss_legendre_batch` applies one rule to many intervals; the callback evaluates up to 64 lanes at once.
- `trapezoid_batch` and `simpson_batch` integrate many series of equal length in sample-major layout.
- Shape errors are the typed `BatchError`, found before any lane is evaluated.
- Results are the same bits as the scalar rules.
- Kernels: x86-64-v3 AVX2 chosen at run time, aarch64 NEON, scalar elsewhere. Set `RICEMATH_QUAD_BATCH_KERNEL=scalar` to force the scalar kernel.
- Measured speed-ups are in [docs/benchmarks.md](docs/benchmarks.md).

## Use other languages

- [C library](docs/c-api.md): static and shared libraries in `capi/`.
- [JavaScript and WebAssembly](docs/wasm.md): module, wrapper, and TypeScript declarations in `wasm/`.
- [Excel add-in](docs/excel.md)
- [Go](docs/go.md): standard-library port for `float32` and `float64` in `go/`.
- [Python](docs/python.md): package `pyrmathquad` in `python/` binds the C library with ctypes (standard library only), every routine in f64 and f32, replayed bit for bit against the fixtures; not published.
- PyPI: the Python package `pyrmathquad` is a platform wheel with the C library inside (`pip install pyrmathquad`).
- Perl: `Math::RiceMath::Quad` in `perl/` binds the C library with FFI::Platypus; see [docs/perl.md](docs/perl.md). Not on CPAN.

## Citations and licence

Read states below are the recorded states in [spec/](spec/) and [PROVENANCE.md](PROVENANCE.md),
not claims that the papers were consulted for this documentation. Full notices are in [NOTICE](NOTICE).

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
