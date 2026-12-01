# exp_sinh
Signature: pub fn exp_sinh<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Exp-sinh (double exponential) integration over a half-infinite range.
x = a + exp(pi/2 sinh t) for [a, +inf) (x = b - exp(pi/2 sinh t) for (-inf, b]), the trapezoid rule in t with step 2^-k

## Sources
- the double exponential rules (Takahasi and Mori 1974, and later papers); locator: missing; read: none
- scipy.integrate.tanhsinh, scipy 1.16.3 (BSD-3-Clause); locator: behaviour only (route X); the source was not read; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows exp_sinh; converged rows: |value - o| <= tol
  Test: tests/exp_sinh.rs
- Route X: scipy.integrate.tanhsinh (scipy 1.16.3 (BSD-3-Clause)) at the same tolerances; |value - x| <= tol + |x - o|
  Test: tests/exp_sinh.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/exp_sinh.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| exp_sinh | f64 | 19 | 1.929e-5 |
| exp_sinh | f32 | 19 | 1.520e-3 |

## Limits
None stated in the spec.
