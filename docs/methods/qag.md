# Methods of qag.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## qag

Calculates the integral of `f` over `[a, b]` by adaptive bisection with a Gauss-Kronrod pair chosen by the caller.

Equation: I = integral from a to b of f(x) dx, in the units of f times the units of x.

Steps the code does: (1) apply the chosen pair (`gauss_kronrod`) to `[a, b]`; (2) if the error estimate is at most max(epsabs, epsrel |I|), stop; (3) otherwise bisect the subinterval with the largest error estimate and apply the pair to both halves; (4) update the sum and the sum of the estimates; (5) run the roundoff and bad-integrand tests of `dqage`; (6) stop when the estimate meets the tolerance, when the workspace is full, when the evaluation limit would be passed, or when a test fires. The status gives the reason.

Range: any finite `a`, `b`; `b < a` gives the negative of the integral. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.

Source: QUADPACK `dqag`, `dqage`, `dqpsrt` (netlib, public domain), read directly.
