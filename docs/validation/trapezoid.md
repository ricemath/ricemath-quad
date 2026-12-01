# trapezoid
Signature: pub fn trapezoid<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>>

The trapezoid rule for samples with even spacing dx.
sum dx (y[i] + y[i+1]) / 2

## Sources
- scipy.integrate.trapezoid, scipy 1.16.3 (BSD-3-Clause), scipy/integrate/_quadrature.py; locator: function trapezoid (numpy); read: none

## Validation routes
- Route O: the rule in exact arithmetic at the float samples, tests/fixtures/samples.tsv and samples_f32.tsv, rows trapezoid; |y - o| <= tol
  Test: tests/sampled.rs
- Route X: scipy.integrate.trapezoid (scipy 1.16.3 (BSD-3-Clause)) in float64 on the same samples; |y - x| <= tol + |x - o|
  Test: tests/sampled.rs
- Route P: exact for linear data on dyadic points; y reversed with -dx gives -value
  Test: tests/sampled.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| trapezoid | f64 | 64 | 6.121e-2 |
| trapezoid | f32 | 64 | 3.249e-2 |

## Limits
None stated in the spec.
