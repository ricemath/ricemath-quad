# tanh_sinh
Signature: pub fn tanh_sinh<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Tanh-sinh (double exponential) integration over a finite interval; end-point singularities are permitted.
x = c + h tanh(pi/2 sinh t), the trapezoid rule in t with step 2^-k, each level adds the new points; nodes computed as the distance from the nearer limit

## Sources
- Takahasi, H., Mori, M. (1974), Double exponential formulas for numerical integration, Publ. RIMS Kyoto Univ. 9; locator: missing; read: none
- scipy.integrate.tanhsinh, scipy 1.16.3 (BSD-3-Clause); locator: behaviour only (route X); the source was not read; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows tanh_sinh; converged rows: |value - o| <= tol
  Test: tests/tanh_sinh.rs
- Route X: scipy.integrate.tanhsinh (scipy 1.16.3 (BSD-3-Clause)) at the same tolerances; |value - x| <= tol + |x - o|
  Test: tests/tanh_sinh.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/tanh_sinh.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| tanh_sinh | f64 | 58 | 2.349e-3 |
| tanh_sinh | f32 | 58 | 8.639e-2 |

## Limits
None stated in the spec.
