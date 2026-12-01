# adaptive_simpson
Signature: pub fn adaptive_simpson<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Adaptive Simpson integration with a fixed stack of at most 50 levels.
Simpson on an interval and its halves, accept when |S2 - S1| <= 15 tol, else halve with tol / 2; correction (S2 - S1) / 15

## Sources
- the classical adaptive Simpson method; locator: missing; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows adaptive_simpson; converged rows: |value - o| <= tol
  Test: tests/adaptive_simpson.rs
- Route X: scipy.integrate.quad (scipy 1.16.3 (BSD-3-Clause); QUADPACK qagse or qagie, limit 50) at the same tolerances; |value - x| <= tol + |x - o| (a different method; reference value only)
  Test: tests/adaptive_simpson.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/adaptive_simpson.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| adaptive_simpson | f64 | 48 | 3.973e-2 |
| adaptive_simpson | f32 | 48 | 9.539e-2 |

## Limits
None stated in the spec.
