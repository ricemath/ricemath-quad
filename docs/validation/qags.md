# qags
Signature: pub fn qags<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>

Global adaptive integration over a finite interval with the epsilon algorithm (QUADPACK dqags/dqagse, the routine of scipy.integrate.quad).
dqagse: the 21-point pair, bisection of the largest error, extrapolation of the sequence of sums over the small intervals with dqelg

## Sources
- QUADPACK by R. Piessens and E. de Doncker (the authors named in the files), netlib, public domain: dqags.f, dqagse.f, dqpsrt.f; locator: subroutines dqags, dqagse, dqpsrt (prologue and code); read: direct
- Piessens, R., de Doncker-Kapenga, E., Ueberhuber, C. W., Kahaner, D. K. (1983), QUADPACK: A Subroutine Package for Automatic Integration, Springer; locator: missing; read: none
- scipy.integrate.quad, scipy 1.16.3 (BSD-3-Clause); locator: behaviour only (route X); the source was not read; read: none

## Validation routes
- Route O: the exact integral (closed form in mpmath at 60 digits, cross-checked with mpmath.quad), tests/fixtures/cases.tsv and cases_f32.tsv, rows qags; converged rows: |value - o| <= tol
  Test: tests/qags.rs
- Route X: scipy.integrate.quad (scipy 1.16.3 (BSD-3-Clause); QUADPACK qagse or qagie, limit 50) at the same tolerances; |value - x| <= tol + |x - o|; x_neval and x_ier are information, not a demand
  Test: tests/qags.rs
- Route P: the replay rules of tests/common/replay.rs: evaluations equal the probe count and stay within max_evals; converged rows: status Converged, abserr <= 2 * tolerance(value), the true error is not above abserr (class smooth), reversed limits give -o, the two halves add to o (class smooth)
  Test: tests/qags.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| qags | f64 | 58 | 9.622e-4 |
| qags | f32 | 58 | 4.435e-4 |

## Limits
None stated in the spec.
