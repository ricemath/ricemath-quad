# Integrate sampled data with trapezoid or Simpson rules

Compute an integral from measured samples using the composite trapezoid rule or composite Simpson's rule; samples in watts at times in seconds give energy in joules.
Use `trapezoid` or `simpson` for uniform spacing and `trapezoid_x` for explicit, possibly uneven coordinates.

## Compute energy from power samples

The samples below describe a linear power signal. Use a local dependency as shown in the [README](../../README.md#install-and-integrate-a-function).

```rust
use ricemath_quad::{simpson, trapezoid, trapezoid_x};
let power = [0.0_f64, 1.0, 2.0]; // watts
let time = [0.0_f64, 1.0, 2.0]; // seconds
let dx = 1.0; // seconds between samples
let energy = trapezoid(&power, dx).unwrap();
assert_eq!(energy, 2.0);
assert_eq!(trapezoid_x(&time, &power).unwrap(), energy);
assert_eq!(simpson(&power, dx).unwrap(), energy);
println!("energy = {energy} J");
```

## Inputs

Let X be coordinate units and Y sample units; output units are Y × X.

| Input | Unit | Valid range | Outside range |
| --- | --- | --- | --- |
| `y` | Y | At least one sample, all finite | `InvalidInput` |
| Uniform `dx` | X | Any finite spacing, including zero or negative | `InvalidInput` |
| Explicit `x` | X | Finite coordinates, same nonzero length as `y` | `InvalidInput` |
| Coordinate order | Dimensionless | Supplied order, including repeated or decreasing `x` | Accepted without sorting |

These functions take neither options nor a workspace. All accept f32 or f64 samples.

## Errors and how to handle them

For `Error::InvalidInput { reason }`, fix empty arrays, nonfinite values, nonfinite spacing, or mismatched lengths.
The functions return scalar values without convergence status or error estimates. Check your data resolution separately; these methods cannot recover unsampled signal structure.

## Accuracy and validation

The [validation report](../validation-report.json) records 64 rows each for `trapezoid` and `simpson`, and 40 for `trapezoid_x`, for each of f64 and f32.
It reports no numerical error maxima for sampled routines. Do not infer an accuracy bound from row counts.
Route O checks the exact rule at float samples; route X compares scipy's sampled rules. These comparisons do not bound error against an underlying continuous signal.
Route P checks linear data for trapezoid rules and cubic data with an odd number of dyadic points for Simpson; see the specs below.
For an even sample count of at least four, Simpson uses K. V. Cartwright's last-interval correction as implemented by scipy's `simpson`. The [spec](../../spec/simpson.yaml) records that citation via scipy; the paper was not read.

## Pitfalls

Pass adjacent-sample spacing as `dx`, not the total interval width. Keep time units consistent; the crate does not convert units.
One sample returns zero. With two samples, Simpson uses the trapezoid rule. Odd counts use composite Simpson; even counts use the correction described above.
Negative spacing changes orientation; zero spacing gives zero. `trapezoid_x` uses coordinates in supplied order, including zero-width and backward segments.
Using f64 can reduce arithmetic rounding compared with f32, but neither type supplies missing samples or an error estimate.

## Related

[Trapezoid spec](../../spec/trapezoid.yaml), [explicit-coordinate trapezoid spec](../../spec/trapezoid_x.yaml), [Simpson spec](../../spec/simpson.yaml).
[Finite function intervals](integrate-function-finite-interval.md), [infinite intervals](integrate-function-infinite-interval.md), [fixed Gauss rules](gauss-legendre-gauss-kronrod-quadrature.md).
