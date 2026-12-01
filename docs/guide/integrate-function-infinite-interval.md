# Integrate a function over infinite intervals

Compute an improper integral over a half-line or the whole real line with QUADPACK QAGI, exp-sinh, or sinh-sinh double exponential quadrature; output units are integrand units times coordinate units.
QAGI transforms the range and uses a 15-point rule with adaptive subdivision and extrapolation. Exp-sinh handles a half-line; sinh-sinh handles the whole line.

## Compute a half-line integral with QAGI

Here x and the integrand are dimensionless. The closure is 1 / (1 + x)² on the positive half-line.
Use a local dependency as shown in the [README](../../README.md#install-and-integrate-a-function).

```rust
use ricemath_quad::{Options, Workspace, qagi};
let options = Options::<f64>::default();
let mut workspace = Workspace::<f64, 50>::new();
let result = qagi(
    |x| 1.0 / (1.0 + x) / (1.0 + x),
    0.0,
    f64::INFINITY,
    &options,
    &mut workspace,
)
.unwrap();
assert!(result.is_converged());
assert!((result.value - 1.0).abs() <= options.tolerance(result.value));
println!(
    "integral = {}; estimated absolute error = {} (dimensionless)",
    result.value, result.abserr
);
```

## Inputs

Let X be coordinate units, Y integrand units, and I = Y × X.

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| QAGI `a`, `b` | X | At least one infinite limit; no NaN or equal infinities | `InvalidInput` |
| Exp-sinh `a`, `b` | X | Exactly one infinite limit; no NaN | `InvalidInput` |
| Sinh-sinh limits | X | Implicit whole real line; no limit arguments | Not applicable |
| `f(x)` | Y | Finite at each evaluated point | `NonFiniteValue` |
| `epsabs`, `epsrel` | I, dimensionless | Finite, nonnegative; if `epsabs = 0`, `epsrel >= max(50 * T::EPSILON, 0.5e-28)` | `InvalidInput` |
| `max_evaluations` | Calls | Positive integer | `InvalidInput` |
| QAGI workspace `N` | Subintervals | Positive capacity for work | Zero/full capacity gives `SubdivisionLimit` |

Defaults: both tolerances are `1.49e-8` for `f64`, `3.45e-4` for `f32`; the evaluation budget is `100_000`. See [Options](../../src/options.rs).
Exp-sinh takes the closure, limits, and options; sinh-sinh takes the closure and options. Neither takes a workspace.

## Errors and how to handle them

For `InvalidInput`, fix limits or options. For `NonFiniteValue { x, value }`, inspect tail arithmetic at `x`.
Always check `is_converged()`: `Ok` may carry a best available value with a less reliable error estimate.
For `SubdivisionLimit` enlarge the QAGI workspace; for `EvaluationLimit` increase the budget if justified. Inspect the model for `Roundoff`, `BadIntegrand`, `NoConvergence`, or `Divergent`; increasing a budget does not establish convergence.

## Accuracy and validation

The stop rule is `abserr <= max(epsabs, epsrel * abs(value))`; `abserr` is an estimate.
The [validation report](../validation-report.json) records total convergences (`converged_rows + converged_extra`):

| Method | f64 converged / rows | f32 converged / rows | max_o_ratio f64 / f32 |
| --- | --- | --- | --- |
| QAGI | 23 / 24 | 22 / 24 | `4.506e-4` / `2.512e-4` |
| Exp-sinh | 18 / 19 | 18 / 19 | `1.929e-5` / `1.520e-3` |
| Sinh-sinh | 5 / 5 | 5 / 5 | `1.550e-6` / `5.788e-4` |

`max_o_ratio` divides error by the route O tolerance on checked rows; it is not relative error or a guarantee. Routes compare exact integrals and scipy references and check properties; see the specs below.

## Pitfalls

An infinite interval does not imply a convergent integral. Avoid `inf / inf` forms in the tails.
Keep `epsabs` in integral units; near cancellation use a positive absolute tolerance. Do not copy f64 tolerances to f32.
Reversing valid limits negates the value. Use an infinite-range method rather than passing infinities to a finite-range routine.
The double exponential rules are associated with Takahasi and Mori; their citations and read states are in the specs.

## Related

[QAGI spec](../../spec/qagi.yaml), [exp-sinh spec](../../spec/exp_sinh.yaml), [sinh-sinh spec](../../spec/sinh_sinh.yaml).
[Finite intervals](integrate-function-finite-interval.md), [fixed Gauss rules](gauss-legendre-gauss-kronrod-quadrature.md), [sampled data](integrate-sampled-data.md).
