# qagi
Signature: pub fn qagi<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>

Integration over an infinite or half-infinite range (QUADPACK dqagi/dqagie with dqk15i).
map the range onto (0, 1] with x = bound + (1 - t) / t, then dqagie: the transformed 15-point rule dqk15i, bisection and extrapolation

## Sources
- QUADPACK by R. Piessens and E. de Doncker (the authors named in the files), netlib, public domain: dqagi.f, dqagie.f, dqk15i.f; locator: subroutines dqagi, dqagie, dqk15i (prologue and code); read: direct
- Piessens, R., de Doncker-Kapenga, E., Ueberhuber, C. W., Kahaner, D. K. (1983), QUADPACK: A Subroutine Package for Automatic Integration, Springer; locator: missing; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows qagi; converged rows: |value - o| <= tol
  Test: tests/qagi.rs
- Route X: scipy.integrate.quad (scipy 1.16.3 (BSD-3-Clause); QUADPACK qagse or qagie, limit 50) at the same tolerances; |value - x| <= tol + |x - o|
  Test: tests/qagi.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/qagi.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| qagi | f64 | 24 | 4.506e-4 |
| qagi | f32 | 24 | 2.512e-4 |

## Limits
None stated in the spec.
