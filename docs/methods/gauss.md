# Methods of gauss.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## gauss_legendre

Calculates the integral of `f` over `[a, b]` with the n-point Gauss-Legendre rule.

Equations: nodes x_i are the roots of the Legendre polynomial P_n; weights w_i = 2 / ((1 - x_i^2) P_n'(x_i)^2); I = hlgth sum w_i f(centr -+ hlgth x_i), centr = (a + b)/2, hlgth = (b - a)/2. The rule is exact for polynomials up to degree 2n - 1.

Steps: sum the symmetric pairs from the largest node, plus the centre node when n is odd. `a == b` gives 0 without a call of `f`. The tables were made with mpmath at 90 digits.

Range: n from the list `GAUSS_LEGENDRE_ORDERS`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.

Source: the generator `tools/oracle/rules.py` of this repository (constants).
