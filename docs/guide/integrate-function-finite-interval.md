# Integrate a function over a finite interval

Compute a definite integral over finite limits with QUADPACK QAGS or QAG, Takahasi–Mori tanh-sinh (double exponential), Romberg, or adaptive Simpson quadrature.
The result has integrand units times coordinate units: integrating power in watts over seconds gives energy in joules.

## Compute energy with QAGS

This model is P(t) = (t / 1 s)² W. QAGS uses a 21-point Gauss-Kronrod pair and Wynn epsilon extrapolation; QAG lets you choose a pair without extrapolation.
Use a local dependency as shown in the [README](../../README.md#install-and-integrate-a-function).

```rust
use ricemath_quad::{Options, Workspace, qags};
let options = Options::<f64>::default();
let mut workspace = Workspace::<f64, 50>::new();
let energy = qags(|t| t * t, 0.0, 1.0, &options, &mut workspace).unwrap();
assert!(energy.is_converged());
assert!((energy.value - 1.0 / 3.0).abs() <= options.tolerance(energy.value));
println!(
    "energy = {} J; estimated absolute error = {} J",
    energy.value, energy.abserr
);
```

## Inputs

Let X be coordinate units, Y integrand units, and I = Y × X.

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| `a`, `b` | X | Any finite limits, including reversed or equal | `InvalidInput` |
| `f(x)` | Y | Finite at every evaluated point | `NonFiniteValue` |
| `epsabs`, `epsrel` | I, dimensionless | Finite, nonnegative; if `epsabs = 0`, `epsrel >= max(50 * T::EPSILON, 0.5e-28)` | `InvalidInput` |
| `max_evaluations` | Calls | Positive integer | `InvalidInput` |
| QAG/QAGS workspace capacity `N` | Subintervals | Positive capacity for work | Zero/full capacity gives `SubdivisionLimit` |
| QAG `pair` | Dimensionless | Any `Pair` variant | Enum restricts choices |

Defaults: both tolerances are `1.49e-8` for `f64`, `3.45e-4` for `f32`; the evaluation budget is `100_000`. See [Options](../../src/options.rs).
QAG/QAGS take a workspace; `tanh_sinh`, `romberg`, and `adaptive_simpson` take only the closure, limits, and options.

## Errors and how to handle them

For `Error::InvalidInput`, fix limits or options using the reason; for `NonFiniteValue { x, value }`, inspect the model at `x`.
`Ok` can still contain `SubdivisionLimit`, `EvaluationLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, or `Divergent`. Check `is_converged()` before using the requested accuracy.
Increase workspace capacity or evaluation budget for the corresponding limit; inspect singularities or convergence for other statuses. A nonconverged result has the best available value and a less reliable error estimate.

## Accuracy and validation

The stop rule is `abserr <= max(epsabs, epsrel * abs(value))`; `abserr` is an estimate.
The [validation report](../validation-report.json) records these total convergences (`converged_rows + converged_extra`):

| Method | f64 converged / rows | f32 converged / rows |
| --- | --- | --- |
| QAG | 48 / 58 | 48 / 58 |
| QAGS | 57 / 58 | 57 / 58 |
| tanh-sinh | 42 / 58 | 50 / 58 |
| Romberg | 36 / 48 | 45 / 48 |
| Adaptive Simpson | 36 / 48 | 47 / 48 |

QAGS `max_o_ratio` is `9.622e-4` (f64), `4.435e-4` (f32): error divided by the route O tolerance on checked rows, not relative error or a guarantee. [QAGS spec](../../spec/qags.yaml) defines routes O, X, and P.

## Pitfalls

Keep `epsabs` in integral units. Near a zero integral, use a positive absolute tolerance. Do not request f64 precision from f32.
Reversed limits negate the result; equal limits return zero without a closure call. Romberg and adaptive Simpson evaluate endpoints and require finite values there; tanh-sinh skips endpoints and permits integrable endpoint singularities.

## Related

[QAG spec](../../spec/qag.yaml), [tanh-sinh](../../spec/tanh_sinh.yaml), [Romberg](../../spec/romberg.yaml), [adaptive Simpson](../../spec/adaptive_simpson.yaml).
[Infinite intervals](integrate-function-infinite-interval.md), [fixed Gauss rules](gauss-legendre-gauss-kronrod-quadrature.md), [sampled data](integrate-sampled-data.md).
