# Changelog

## Unreleased

- SIMD kernels require the opt-in `simd` feature; default builds use scalar kernels and forbid unsafe code.

- C library `capi/`: static and shared library, header `capi/include/ricemath_quad.h`, 36 functions, every fixture row replayed through C with equal bits, not published.
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/quad`, private, not published); the case, sample and sequence fixtures replay under Node with the bits of the Rust core.

## 0.1.0 (not yet published)

- Shared API: the sealed `Float` trait (`f32`, `f64`, `libm`), `Options`, `Integral`, `Status`,
  `Error` and caller-owned `Workspace`; `no_std`, no allocation and no unsafe code.
- Fixed rules: `gauss_legendre` (27 orders) and `gauss_kronrod` (six QUADPACK pairs).
- Adaptive QUADPACK integration: `qag`, `qags` and `qagi`, with `EpsilonTable::push` for
  Wynn epsilon extrapolation (`dqelg`).
- Double exponential integration: `tanh_sinh`, `exp_sinh` and `sinh_sinh`.
- Classic integration: `romberg` and `adaptive_simpson`.
- Sampled data: `trapezoid`, `trapezoid_x` and `simpson`, including the scipy even-sample rule.
- All routines and extrapolation types are re-exported at the crate root. Generated tables,
  independent mpmath/scipy fixtures and property checks cover both float types.
- [Validation report](docs/validation-report.json), reproduced by
  `examples/validation_report.rs` and compared by the gate; the README summarizes measured
  convergence counts and route O ratios.
- Version 0.1.0 metadata and an [owner release checklist](docs/release-checklist-0.1.md).
  Publishing remains disabled; the owner performs the first publish.
