# Methods of ooura.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## ooura_sin

Calculates the integral from a to +inf of f(x) sin(omega x) dx with the double exponential formula of Ooura.

Equations: x = M p(t), p(t) = t / (1 - exp(-2t - a(1 - exp(-t)) - b(exp(t) - 1))), b = 1/4, M = pi / (omega h). The sum is the trapezoid sum in t with step h = 0.4 / 2^k and nodes t = n h; p'(t) is derived in closed form and p(0) = 1/(2 + a + b).

Steps: add the levels k = 0, 1, ... until the change is below the tolerance or the evaluation limit is near.

Range: omega > 0 and finite; `f` finite. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.

Source: Ooura (2005), equations 2.2 and 2.5, read directly.

## ooura_cos

Calculates the integral from a to +inf of f(x) cos(omega x) dx with the double exponential formula of Ooura.

Equations and steps: as `ooura_sin`, with nodes t = (n + 1/2) h.

Source: Ooura (2005), equations 2.2 and 2.5, read directly.
