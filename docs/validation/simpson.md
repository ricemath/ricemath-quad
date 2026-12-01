# simpson
Signature: pub fn simpson<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>>

Simpson's rule for samples with even spacing dx (the rule of scipy.integrate.simpson).
composite Simpson for odd n; Cartwright's correction of the last interval for even n >= 4; the trapezoid for n = 2

## Sources
- scipy.integrate.simpson, scipy 1.16.3 (BSD-3-Clause), scipy/integrate/_quadrature.py; locator: function simpson and _basic_simpson; read: direct
- Cartwright, K. V. (2017), Simpson's Rule Cumulative Integration with MS Excel and Irregularly-spaced Data, J. Math. Sci. Math. Educ. 12(2); locator: missing; read: via; via: the References of scipy.integrate.simpson, scipy 1.16.3; the paper was not read

## Validation routes
- Route O: the rule in exact arithmetic at the float samples, tests/fixtures/samples.tsv and samples_f32.tsv, rows simpson; |y - o| <= tol
  Test: tests/sampled.rs
- Route X: scipy.integrate.simpson (scipy 1.16.3 (BSD-3-Clause)) in float64 on the same samples; |y - x| <= tol + |x - o|
  Test: tests/sampled.rs
- Route P: exact for cubic data with an odd number of dyadic points; for odd n, y reversed with -dx gives -value
  Test: tests/sampled.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| simpson | f64 | 64 | 5.542e-2 |
| simpson | f32 | 64 | 2.829e-2 |

## Limits
None stated in the spec.
