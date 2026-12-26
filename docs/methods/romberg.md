# Methods of romberg.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## romberg

Calculates the integral of `f` over `[a, b]` by Romberg extrapolation.

Steps: the trapezoid sums at levels k = 0, 1, ... (at most 20, a fixed array); the Richardson table R(k, j); the error estimate is |R(k,k) - R(k-1,k-1)|.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
