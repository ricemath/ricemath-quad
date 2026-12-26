# Methods of sinh_sinh.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## sinh_sinh

Calculates the integral of `f` over the whole line.

Equation: x = sinh(pi/2 sinh t); the trapezoid rule in t with step 2^-k.

Range: no limits. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
