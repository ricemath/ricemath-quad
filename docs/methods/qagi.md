# Methods of qagi.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## qagi

Calculates the integral of `f` over a half line or the whole line.

Equations: for `[bound, +inf)` x = bound + (1 - t)/t with t in (0, 1], and dx = dt / t^2; the integral becomes the integral over t of f(bound + (1 - t)/t) / t^2. A whole line is the sum of the two half lines.

Steps the code does: (1) map the range onto (0, 1]; (2) apply the transformed 15-point rule `dqk15i` to the interval; (3) bisect and extrapolate as in `qags`.

Range: the bound must be finite. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.

Source: QUADPACK `dqagi`, `dqagie`, `dqk15i`, read directly.
