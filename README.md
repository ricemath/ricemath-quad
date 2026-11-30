# ricemath-quad

One-dimensional numerical integration in Rust for `f32` and `f64`: Gauss-Legendre rules, the six
Gauss-Kronrod pairs of QUADPACK, ports of the QUADPACK routines QAG, QAGS and QAGI (with the
epsilon algorithm), the double exponential rules tanh-sinh, exp-sinh and sinh-sinh, Romberg,
adaptive Simpson and rules for sampled data. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, `gauss_legendre`, `gauss_kronrod`, the node tables, the
oracle fixtures of every planned routine and the gate. The SkyBuild factory writes the other
routines row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (routine, source, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
