# sinh_sinh
Signature: pub fn sinh_sinh<T: Float, F: FnMut(T) -> T>(f: F, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Sinh-sinh (double exponential) integration over the whole real line.
x = sinh(pi/2 sinh t), the trapezoid rule in t with step 2^-k

## Sources
- the double exponential rules (Takahasi and Mori 1974, and later papers); locator: missing; read: none
- scipy.integrate.tanhsinh, scipy 1.16.3 (BSD-3-Clause); locator: behaviour only (route X); the source was not read; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows sinh_sinh; converged rows: |value - o| <= tol
  Test: tests/sinh_sinh.rs
- Route X: scipy.integrate.tanhsinh (scipy 1.16.3 (BSD-3-Clause)) at the same tolerances; |value - x| <= tol + |x - o|
  Test: tests/sinh_sinh.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/sinh_sinh.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| sinh_sinh | f64 | 5 | 1.550e-6 |
| sinh_sinh | f32 | 5 | 5.788e-4 |

## Limits
None stated in the spec.
