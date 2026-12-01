# Extrapolate a sequence limit with Wynn's epsilon algorithm

Estimate a sequence limit with P. Wynn's epsilon algorithm in QUADPACK `dqelg` form; the limit and absolute error estimate have the same units as the sequence terms.
Use `EpsilonTable::push` for successive approximations or partial sums. It returns an `Extrapolation` directly, without a convergence status.

## Estimate the limit of successive approximations

The dimensionless sequence below is 1 + 2⁻ⁿ for n starting at 1. Its limit is 1.
Use a local dependency as shown in the [README](../../README.md#install-and-integrate-a-function).

```rust
use ricemath_quad::EpsilonTable;
let mut table = EpsilonTable::<f64>::new();
let first = table.push(1.5);
let second = table.push(1.25);
assert_eq!(first.abserr, f64::MAX);
assert_eq!(second.abserr, f64::MAX);
let estimate = table.push(1.125);
assert!((estimate.value - 1.0).abs() <= f64::EPSILON);
assert_eq!(estimate.abserr, f64::MAX);
println!(
    "limit estimate = {}; absolute error still unknown",
    estimate.value
);
```

## Inputs

Let S be the units of the sequence, such as joules for successive energy estimates.

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| `value` in `push(value)` | S | Next finite sequence term, `f32` or `f64` | No `Result` error check; validate terms before pushing |
| Table type `T` | Dimensionless choice | `f32` or `f64` | Sealed `Float` trait restricts types |

Both `Extrapolation::value` and `abserr` use S. There are no options, tolerance arguments, or integrand evaluations.
Create a fresh table for each sequence. The condensed table uses fixed storage with at most 50 elements; its length can decrease during extrapolation.

## Errors and how to handle them

`abserr == T::MAX` means unknown, not a usable error size. The first two pushes always report it; the example shows that it can persist after the value improves.
Later steps estimate error from the last three results unless the table detects convergence directly.
Check that the estimate and its error are finite, that the error is not `T::MAX`, and that it meets your application's tolerance before accepting it. These checks do not prove the sequence converges.

## Accuracy and validation

The [validation report](../validation-report.json) records seven sequence rows for each of f64 and f32; it gives no sequence-wide accuracy bound.
The [epsilon-table spec](../../spec/epsilon_table.yaml) defines route O against exact sequence limits, route X against mpmath Shanks extrapolation on the same float terms, and route P for the error estimate and unknown-error sentinel.
The estimate is not a guaranteed bound on the distance to the limit. Rounding still applies even when extrapolation removes the leading sequence error.

## Pitfalls

Push successive approximations or partial sums, not individual series increments when you want the sum's limit.
`push` already appends the term; do not also call `append` for it. `append` alone stores a term without extrapolation.
`len()` is the current condensed table length, not the total number of terms supplied. A plausible value cannot establish convergence of a divergent sequence.
For function integrals with extrapolation, use [QAGS](integrate-function-finite-interval.md); for trapezoid refinement with Richardson extrapolation, see Romberg on that page.

## Related

[Guide index](index.md), [root function index](../../README.md#find-an-integration-function), [epsilon-table source and rustdoc](../../src/extrapolation.rs).
[Finite intervals](integrate-function-finite-interval.md), [infinite intervals](integrate-function-infinite-interval.md), [fixed Gauss rules](gauss-legendre-gauss-kronrod-quadrature.md), [sampled data](integrate-sampled-data.md).
