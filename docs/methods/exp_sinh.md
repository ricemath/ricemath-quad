# Methods of exp_sinh.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## exp_sinh

Calculates the integral of `f` over `[a, +inf)` or `(-inf, b]`.

Equation: x = a + exp(pi/2 sinh t) (x = b - exp(pi/2 sinh t) for the lower half line); the trapezoid rule in t with step 2^-k.

Range: one finite limit. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
