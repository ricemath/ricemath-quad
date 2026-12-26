# Methods of filon.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## filon_sin

Calculates the integral of f(x) sin(omega x) over a finite interval.

Steps: degree 4 interpolation of f at five Chebyshev-Lobatto nodes on each panel; the moments of x^k sin and x^k cos on [-1, 1] by Taylor series (|omega| half-length < 4) or by upward integration by parts; bisection when the whole and the two halves differ.

Source: Filon-type quadrature, derived for this crate from integration by parts; no code was copied.

Range: finite limits, finite omega. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.

## filon_cos

Calculates the integral of f(x) cos(omega x) over a finite interval.

Steps: degree 4 interpolation of f at five Chebyshev-Lobatto nodes on each panel; the moments of x^k sin and x^k cos on [-1, 1] by Taylor series (|omega| half-length < 4) or by upward integration by parts; bisection when the whole and the two halves differ.

Source: Filon-type quadrature, derived for this crate from integration by parts; no code was copied.

Range: finite limits, finite omega. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
