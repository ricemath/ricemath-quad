# filon_sin
Signature: pub fn filon_sin<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, omega: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Adaptive Filon-type rule for the integral of f(x) sin(omega x) on a finite range.
degree 4 interpolation of f at five Chebyshev-Lobatto nodes on each panel; the moments of x^k sin and x^k cos on [-1, 1] by Taylor series (|omega| half-length < 4) or by upward integration by parts; bisection when the whole and the two halves differ

## Sources
- Filon-type quadrature (derived for this crate from integration by parts; no QUADPACK code copied); locator: missing; read: none

## Validation routes
- Route O: closed forms and exact integration by parts at 60 digits (mpmath, tools/oracle/gen_oscillatory.py), tests/fixtures/oscillatory.tsv; |value - o| <= 1e-8 * max(1, |o|) at epsabs = epsrel = 1e-11, observed below 1e-13
  Test: tests/oscillatory.rs
- Route X: second reference: mpmath.quad on pieces for the rational rows; the three integrals of the task check within 2e-8 at the default options
  Test: tests/oscillatory.rs
- Route P: properties: invalid input for each limited argument, a budget that stops the rule, evaluations equal the probe count, omega = 0 and reversed limits for the finite rules
  Test: tests/oscillatory.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| filon_sin | f64 | 23 | 5.695e-6 |

## Limits
None stated in the spec.
