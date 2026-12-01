# ricemath-quad

One-dimensional numerical integration in Rust for `f32` and `f64`: Gauss-Legendre rules, the six
Gauss-Kronrod pairs of QUADPACK, ports of the QUADPACK routines QAG, QAGS and QAGI (with the
epsilon algorithm), the double exponential rules tanh-sinh, exp-sinh and sinh-sinh, Romberg,
adaptive Simpson and rules for sampled data. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

Release 0.1 is ready for the owner to publish. All release routines and the validation
report are implemented. Nothing is on crates.io yet; the crate keeps `publish = false`.
See the [release checklist](docs/release-checklist-0.1.md) for the owner steps.

Every routine is checked against the exact integral of a catalog of 82 test problems (mpmath at
60 digits), against scipy 1.16.3 (`quad`, `tanhsinh`, `trapezoid`, `simpson`), and by properties
(evaluation counts, reversed limits, additivity, an error estimate that is not below the true
error).

```rust
use ricemath_quad::{Pair, gauss_kronrod};
let r = gauss_kronrod(|x: f64| x.cos(), 0.0, 1.0, Pair::Gk21).unwrap();
assert!((r.result - 1.0_f64.sin()).abs() <= r.abserr);
```

## Routines

Values below come from [the validation report](docs/validation-report.json), for `f64` and
`f32` separately. Converged counts are `(converged_rows + converged_extra) / rows`: required
fixture rows plus other rows that returned `Converged`, over all replayed rows.
Route O ratios are the largest `|value - oracle| / tolerance` reported by the replay.
For fixed rules they compare against the rule in exact arithmetic at float nodes, and the
table takes the maximum over all 27 orders or six pairs. Adaptive ratios cover required
converged rows only. A dash means the report does not provide that measurement; fixed rules,
sampled rules and sequences do not report convergence counts. Sample and sequence row counts
are included below for context. See [the specs](spec/) for methods and validation routes.

| Function | Method | Source | Converged f64 | Converged f32 | Max O ratio f64 | Max O ratio f32 |
|---|---|---|---|---|---|---|
| `gauss_legendre` | Fixed Gauss-Legendre, 27 orders | Gauss-Legendre; Newton roots and weights ([spec](spec/gauss_legendre.yaml)) | — | — | 4.628e-01 | 4.950e-01 |
| `gauss_kronrod` | Fixed Gauss-Kronrod, six pairs | `dqk15.f`, `dqk21.f`, `dqk31.f`, `dqk41.f`, `dqk51.f`, `dqk61.f` | — | — | 2.111e-01 | 1.734e-02 |
| `qag` | Global adaptive Gauss-Kronrod | `dqag.f`, `dqage.f`, `dqpsrt.f` | (33 + 15) / 58 | (28 + 20) / 58 | 9.622e-04 | 4.435e-04 |
| `qags` | Adaptive Gauss-Kronrod with extrapolation | `dqags.f`, `dqagse.f`, `dqpsrt.f`, `dqelg.f` | (57 + 0) / 58 | (28 + 29) / 58 | 9.622e-04 | 4.435e-04 |
| `qagi` | Infinite-range mapping with extrapolation | `dqagi.f`, `dqagie.f`, `dqk15i.f`, `dqpsrt.f`, `dqelg.f` | (23 + 0) / 24 | (18 + 4) / 24 | 4.506e-04 | 2.512e-04 |
| `tanh_sinh` | Double exponential, finite interval | Tanh-sinh ([spec](spec/tanh_sinh.yaml)) | (34 + 8) / 58 | (22 + 28) / 58 | 2.349e-03 | 8.639e-02 |
| `exp_sinh` | Double exponential, half-infinite interval | Exp-sinh ([spec](spec/exp_sinh.yaml)) | (18 + 0) / 19 | (13 + 5) / 19 | 1.929e-05 | 1.520e-03 |
| `sinh_sinh` | Double exponential, whole line | Sinh-sinh ([spec](spec/sinh_sinh.yaml)) | (5 + 0) / 5 | (5 + 0) / 5 | 1.550e-06 | 5.788e-04 |
| `romberg` | Trapezoid levels with Richardson extrapolation | Classical Romberg ([spec](spec/romberg.yaml)) | (22 + 14) / 48 | (22 + 23) / 48 | 6.077e-04 | 4.512e-03 |
| `adaptive_simpson` | Adaptive Simpson with error correction | Classical adaptive Simpson ([spec](spec/adaptive_simpson.yaml)) | (22 + 14) / 48 | (22 + 25) / 48 | 3.973e-02 | 9.539e-02 |
| `trapezoid` | Composite trapezoid, uniform spacing | Trapezoid rule ([spec](spec/trapezoid.yaml)) | — | — | — | — |
| `trapezoid_x` | Composite trapezoid, uneven spacing | Trapezoid rule ([spec](spec/trapezoid_x.yaml)) | — | — | — | — |
| `simpson` | Composite Simpson with even-sample correction | scipy 1.16.3 `simpson`, Cartwright correction ([spec](spec/simpson.yaml)) | — | — | — | — |
| `EpsilonTable::push` | Wynn epsilon extrapolation | `dqelg.f` ([spec](spec/epsilon_table.yaml)) | — | — | — | — |

For each type, the report replays 58 rows per Gauss-Legendre order or Gauss-Kronrod pair,
64 `trapezoid` rows, 40 `trapezoid_x` rows, 64 `simpson` rows and 7 sequences.

## C library

The C library in `capi/` provides static and shared libraries; see [docs/c-api.md](docs/c-api.md) for building, linking and an example.
The Rust library has no unsafe code, and the C library uses `unsafe` only at the C boundary.
The C library is not published.

## Python

The package `ricemath_quad` in `python/` binds the C library with ctypes (standard library only).
Every routine is available in f64 and f32, replayed bit for bit against the fixtures.
The package is not published; see [docs/python.md](docs/python.md) for setup, the API and a checked example.

## JavaScript and WebAssembly

The WebAssembly module in `wasm/` exposes the routines through a JavaScript wrapper with declarations for both precisions.
See [docs/wasm.md](docs/wasm.md) for building, calling it from Node and the checked example.
The JavaScript wrapper is not published.

## Go

A pure Go port of every routine is in `go/` (package `quad`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Go module is not published.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle 2 (dev-002) starts from the dev-001 close-out (12676855ef98).
