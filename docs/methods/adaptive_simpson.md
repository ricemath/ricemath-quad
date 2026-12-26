# Methods of adaptive_simpson.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## adaptive_simpson

Calculates the integral of `f` over `[a, b]` by adaptive Simpson steps.

Steps: Simpson on an interval (S1) and on its two halves (S2); accept when |S2 - S1| <= 15 tol; otherwise halve the interval with tol / 2 for each half; the accepted value is S2 + (S2 - S1)/15.

Derivation: on [a, b] with h = (b - a)/2 and the midpoint m, Simpson's rule S1 = (h/3)(f(a) + 4 f(m) + f(b)) is the integral of the parabola through the three points. It is exact for cubics: the integral of the parabola error term (x - a)(x - m)(x - b) over [a, b] is 0 by symmetry about m, so the next term, the fourth derivative, is the first that stays. The error is I - S1 = -(h^5/90) f''''(xi). Put E = -(h^5/90) f''''. The two halves have the half width h/2, each with the error -((h/2)^5/90) f'''' (the fourth derivative is nearly the same on both), so the sum S2 of the two Simpson values has the error 2 E/32 = E/16. Then I - S1 = E and I - S2 = E/16, so S2 - S1 = (15/16) E, which gives E = (16/15)(S2 - S1) and I - S2 = (S2 - S1)/15. Hence the corrected value S2 + (S2 - S1)/15 cancels the leading error term and the estimate of the error of S2 is |S2 - S1|/15. The test is |S2 - S1| <= 15 tol, which is the estimate <= tol. When a half is split again, the two halves share the total, so each gets tol/2. The code stops at a depth of 50 and the value then holds whatever the last level gave.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
