# ooura_cos
Signature: pub fn ooura_cos<T: Float, F: FnMut(T) -> T>(f: F, omega: T, options: &Options<T>) -> Result<Integral<T>, Error<T>>

Double exponential rule of Ooura for the integral of f(x) cos(omega x) from 0 to infinity.
x = M p(t), p(t) = t / (1 - exp(-2t - a(1 - exp(-t)) - b(exp(t) - 1))), b = 1/4, M = pi / (omega h); trapezoid sum in t with step h = 0.4 / 2^k; nodes t = (n + 1/2) h; p' derived in closed form, p(0) = 1/(2 + a + b)

## Sources
- T. Ooura, A Double Exponential Formula for the Fourier Transforms, Publ. RIMS Kyoto Univ. 41 (2005) 971-977; locator: equations 2.2 and 2.5; read: direct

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
| ooura_cos | f64 | 7 | 3.144e-8 |

## Limits
None stated in the spec.
