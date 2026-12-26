# Methods of tanh_sinh.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## tanh_sinh

Calculates the integral of `f` over a finite interval, with end-point singularities allowed.

Equation: x = c + h tanh(pi/2 sinh t), with c the middle and h the half-width; the trapezoid rule in t with step 2^-k.

Steps: each level adds the new points; the nodes are computed as the distance from the nearer limit, so `f` is never called at an end; stop on tolerance or the evaluation limit.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
