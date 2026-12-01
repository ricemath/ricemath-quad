# qag
Signature: pub fn qag<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, pair: Pair, options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>

Global adaptive integration over a finite interval with a Gauss-Kronrod pair (QUADPACK dqag/dqage).
bisect the subinterval with the largest error estimate until the sum of the estimates meets max(epsabs, epsrel |value|); roundoff and bad-integrand tests of dqage

## Sources
- QUADPACK by R. Piessens and E. de Doncker (the authors named in the files), netlib, public domain: dqag.f, dqage.f, dqpsrt.f; locator: subroutines dqag, dqage, dqpsrt (prologue and code); read: direct
- Piessens, R., de Doncker-Kapenga, E., Ueberhuber, C. W., Kahaner, D. K. (1983), QUADPACK: A Subroutine Package for Automatic Integration, Springer; locator: missing; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows qag; converged rows: |value - o| <= tol
  Test: tests/qag.rs
- Route X: scipy.integrate.quad (scipy 1.16.3 (BSD-3-Clause); QUADPACK qagse or qagie, limit 50) at the same tolerances; |value - x| <= tol + |x - o| (scipy has no qag; its qagse value is a reference value only)
  Test: tests/qag.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/qag.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| qag | f64 | 58 | 9.622e-4 |
| qag | f32 | 58 | 4.435e-4 |

## Limits
None stated in the spec.
