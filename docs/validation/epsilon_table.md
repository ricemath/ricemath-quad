# epsilon_table
Signature: pub fn push(&mut self, value: T) -> Extrapolation<T>

The epsilon algorithm of Wynn in the form of QUADPACK dqelg: a table that extrapolates a sequence, with an error estimate.
dqelg: the epsilon table of at most 50 elements (limexp), the error estimate from the last three results (res3la)

## Sources
- QUADPACK by R. Piessens and E. de Doncker (the authors named in the files), netlib, public domain: dqelg.f; locator: subroutine dqelg (prologue and code); read: direct
- Wynn, P. (1956), On a device for computing the e_m(S_n) transformation, MTAC 10; locator: missing; read: none

## Validation routes
- Route O: the exact limit of each sequence (mpmath), tests/fixtures/sequences.tsv and sequences_f32.tsv; |value - o| <= tol
  Test: tests/extrapolation.rs
- Route X: mpmath.shanks (the epsilon algorithm in exact arithmetic) on the same float terms; |value - x| <= tol + |x - o|
  Test: tests/extrapolation.rs
- Route P: abserr is not negative and not NaN; T::MAX until three results exist (as dqelg)
  Test: tests/extrapolation.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| sequences | f64 | 7 | 1.999e-4 |
| sequences | f32 | 7 | 1.687e-4 |

## Limits
None stated in the spec.
