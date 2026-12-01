# romberg
Signature: pub fn romberg<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Romberg integration: the trapezoid rule with 2^k intervals and Richardson extrapolation.
trapezoid levels k = 0, 1, ..., at most 20 (fixed array), Richardson table, error |R(k,k) - R(k-1,k-1)|

## Sources
- the classical Romberg method; locator: missing; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows romberg; converged rows: |value - o| <= tol
  Test: tests/romberg.rs
- Route X: scipy.integrate.quad (scipy 1.16.3 (BSD-3-Clause); QUADPACK qagse or qagie, limit 50) at the same tolerances; |value - x| <= tol + |x - o| (a different method; reference value only)
  Test: tests/romberg.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/romberg.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| romberg | f64 | 48 | 6.077e-4 |
| romberg | f32 | 48 | 4.512e-3 |

## Limits
None stated in the spec.
