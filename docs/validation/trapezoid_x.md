# trapezoid_x
Signature: pub fn trapezoid_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>>

The trapezoid rule for samples at the points x (uneven spacing).
sum (x[i+1] - x[i]) (y[i] + y[i+1]) / 2

## Sources
- scipy.integrate.trapezoid, scipy 1.16.3 (BSD-3-Clause), scipy/integrate/_quadrature.py; locator: function trapezoid (numpy); read: none

## Validation routes
- Route O: the rule in exact arithmetic at the float samples, tests/fixtures/samples.tsv and samples_f32.tsv, rows trapezoid_x; |y - o| <= tol
  Test: tests/sampled.rs
- Route X: scipy.integrate.trapezoid (scipy 1.16.3 (BSD-3-Clause)) in float64 on the same samples; |y - x| <= tol + |x - o|
  Test: tests/sampled.rs
- Route P: exact for linear data on dyadic points; x and y reversed give -value
  Test: tests/sampled.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| trapezoid_x | f64 | 40 | 3.006e-2 |
| trapezoid_x | f32 | 40 | 4.208e-2 |

## Limits
None stated in the spec.
