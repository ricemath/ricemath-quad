# Methods of adaptive_simpson.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## adaptive_simpson

Calculates the integral of `f` over `[a, b]` by adaptive Simpson steps.

Steps: Simpson on an interval (S1) and on its two halves (S2); accept when |S2 - S1| <= 15 tol; otherwise halve the interval with tol / 2 for each half; the accepted value is S2 + (S2 - S1)/15.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
