# Apply fixed Gauss-Legendre and Gauss-Kronrod quadrature

Compute a definite integral with a fixed Gauss-Legendre rule or a QUADPACK Gauss-Kronrod pair; output units are integrand units times coordinate units.
Gauss-Legendre returns a value without an error estimate. Gauss-Kronrod returns `RuleEstimate` with `result`, `abserr`, `resabs`, `resasc`, and `evaluations`; it does not adaptively subdivide.

## Compute energy with both fixed rules

This model is P(t) = (t / 1 s)² W, integrated over seconds to get joules.
Use a local dependency as shown in the [README](../../README.md#install-and-integrate-a-function).

```rust
use ricemath_quad::{Pair, gauss_kronrod, gauss_legendre};
let energy = gauss_legendre(|t: f64| t * t, 0.0, 1.0, 2).unwrap();
let estimate = gauss_kronrod(|t: f64| t * t, 0.0, 1.0, Pair::Gk21).unwrap();
assert!((energy - estimate.result).abs() <= estimate.abserr);
assert_eq!(estimate.evaluations, 21);
println!(
    "Gauss-Legendre = {energy} J; Gauss-Kronrod = {} J; estimated error = {} J",
    estimate.result, estimate.abserr
);
```

## Inputs

Let X be coordinate units, Y integrand units, and I = Y × X.

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| `a`, `b` | X | Any finite limits, including equal or reversed | `InvalidInput` |
| `f(x)` | Y | Finite at every evaluated point | `NonFiniteValue` |
| Gauss-Legendre `n` | Points | 1–20, 24, 32, 40, 48, 64, 96, 128; exported as `GAUSS_LEGENDRE_ORDERS` | `InvalidInput` |
| Gauss-Kronrod `pair` | Dimensionless | `Pair::Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51`, `Gk61` | Enum restricts choices |

No options or workspace are needed. Gauss-Legendre uses `n` evaluations; Gauss-Kronrod uses the number in the pair name. Equal limits use no evaluations.
The estimate's `result`, `abserr`, `resabs`, and `resasc` all have units I.

## Errors and how to handle them

For `InvalidInput`, check finite limits and the supported order list. For `NonFiniteValue { x, value }`, inspect the closure at `x`.
A successful fixed rule has no convergence status or requested tolerance. If you need tolerance-driven subdivision, use [QAG or QAGS](integrate-function-finite-interval.md).

## Accuracy and validation

The [validation report](../validation-report.json) has 58 rows per order or pair for each of f64 and f32.
For the example's `gl2`, `max_o_ratio` is `3.751e-1` (f64) and `4.338e-2` (f32); for `gk21`, it is `1.425e-1` and `1.694e-2`.
These ratios measure error against the exact rule at float nodes divided by route tolerance. They do not bound error against the integral.
Gauss-Legendre has no error-estimate rows; each Gauss-Kronrod pair has 22 `est_rows` per type for the selected error-estimate checks.
The [Gauss-Legendre spec](../../spec/gauss_legendre.yaml) states polynomial exactness through degree `2n - 1`; floating-point rounding still applies.
The [Gauss-Kronrod spec](../../spec/gauss_kronrod.yaml) defines QUADPACK's error estimate and routes O, X, and P. The estimate is not a universal error bound.

## Pitfalls

A pair name counts Kronrod points, not Gauss points: `Gk21` embeds a 10-point Gauss rule.
Narrow peaks or discontinuities can be missed by fixed nodes. Comparing orders is not a convergence guarantee.
For f32, increasing order cannot remove rounding limits. Keep coordinate and integrand units consistent when interpreting `abserr`.
Reversed limits negate the value; Gauss-Kronrod error and absolute-sum fields keep their signs. Equal finite limits return zero without calling the closure.

## Related

[Root function index](../../README.md#find-an-integration-function), [Gauss-Legendre source](../../src/gauss.rs), [Gauss-Kronrod source](../../src/kronrod.rs).
[Finite intervals](integrate-function-finite-interval.md), [infinite intervals](integrate-function-infinite-interval.md), [sampled data](integrate-sampled-data.md).
