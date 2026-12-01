# gauss_kronrod
Signature: pub fn gauss_kronrod<T: Float, F: FnMut(T) -> T>(

One QUADPACK Gauss-Kronrod pair (dqk15 to dqk61) on [a, b], with result, abserr, resabs and resasc.
the (2n + 1)-point Kronrod rule and its n-point Gauss rule; abserr = resasc min(1, (200 |resk - resg| h / resasc)^1.5), at least 50 eps resabs

## Sources
- QUADPACK by R. Piessens and E. de Doncker (the authors named in the files), netlib, public domain: dqk15.f, dqk21.f, dqk31.f, dqk41.f, dqk51.f, dqk61.f; locator: subroutines dqk15 to dqk61 (prologue, data statements and code); read: direct
- Piessens, R., de Doncker-Kapenga, E., Ueberhuber, C. W., Kahaner, D. K. (1983), QUADPACK: A Subroutine Package for Automatic Integration, Springer; locator: missing; read: none
- tools/oracle/rules.py of this repository (Kronrod nodes from the Stieltjes polynomial); locator: function kronrod; read: direct

## Validation routes
- Route O: the rule and its QUADPACK sums in exact arithmetic at the float nodes, tests/fixtures/rules.tsv and rules_f32.tsv, rows gk<n>; |result - o_rule| <= tol, abserr in [abserr_lo, abserr_hi]
  Test: tests/kronrod.rs
- Route X: the node and weight tables agree with the data statements of the QUADPACK files (generator check, at most 2 units of the last printed digit)
  Test: tests/kronrod.rs
- Route P: the Kronrod points as calls; reversed limits give -result (same bits) and the same abserr, resabs, resasc; exact for x^k up to 3n + 1 (n even) or 3n + 2 (n odd); for est_ok rows |result - o| <= abserr + tol
  Test: tests/kronrod.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| gk15 | f64 | 58 | 2.111e-1 |
| gk21 | f64 | 58 | 1.425e-1 |
| gk31 | f64 | 58 | 7.935e-2 |
| gk41 | f64 | 58 | 8.053e-2 |
| gk51 | f64 | 58 | 6.375e-2 |
| gk61 | f64 | 58 | 3.123e-2 |
| gk15 | f32 | 58 | 1.521e-2 |
| gk21 | f32 | 58 | 1.694e-2 |
| gk31 | f32 | 58 | 1.172e-2 |
| gk41 | f32 | 58 | 1.017e-2 |
| gk51 | f32 | 58 | 1.734e-2 |
| gk61 | f32 | 58 | 7.479e-3 |

## Limits
None stated in the spec.
