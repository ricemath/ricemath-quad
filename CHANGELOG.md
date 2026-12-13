# Changelog

## Unreleased

- The SIMD kernels now need the `simd` feature. A default build uses plain scalar code and has no unsafe code.
- A C library (static and shared) with a header and 36 functions. It gives the same results as the Rust library, bit for bit.
- A WebAssembly module and a JavaScript wrapper. They give the same results as the Rust library, bit for bit.
- New plain-language pages for the library and for each function.

## 0.1.1 (2026-12-08 on crates.io, 2026-12-10 on PyPI, 2026-12-11 on npm)

- The version is now 0.1.1 in the Rust crate (`ricemath-quad`), the Python package (`pyrmathquad`) and the npm package (`@ricemath/quad`).

## 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-quad`.
- Shared types: `Float` (`f32` and `f64`), `Options`, `Integral`, `Status`, `Error` and a workspace that you own. The crate needs no allocation and has no unsafe code.
- Fixed rules: `gauss_legendre` (27 orders) and `gauss_kronrod` (six QUADPACK pairs).
- Adaptive integration: `qag`, `qags` and `qagi`, with `EpsilonTable::push` for extrapolation.
- Double exponential integration: `tanh_sinh`, `exp_sinh` and `sinh_sinh`.
- Classic integration: `romberg` and `adaptive_simpson`.
- Measured data: `trapezoid`, `trapezoid_x` and `simpson`.
- Results are checked against independent high-precision references. The [validation report](docs/validation-report.json) shows the counts.
