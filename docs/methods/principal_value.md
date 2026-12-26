# Methods of principal_value.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## cauchy_pv

Calculates the Cauchy principal value of the integral of f(x)/(x - c) over `[a, b]`, with c inside.

Equation: PV = integral from a to b of f(x)/(x - c) dx = lim over e to 0 of (integral from a to c - e + integral from c + e to b).

Derivation: let d = min(c - a, b - c). Split `[a, b]` into `[c - d, c + d]` and the rest. On `[c - d, c + d]` substitute x = c + t on the right half and x = c - t on the left half. The two parts are integral from e to d of f(c + t)/t dt and integral from e to d of f(c - t)/(-t) dt. Their sum is the integral from e to d of (f(c + t) - f(c - t))/t dt, and the limit e to 0 exists when f is smooth near c. The rest is an ordinary integral of f(x)/(x - c) outside `[c - d, c + d]`.

Steps the code does: both integrals go through `qags` and the caller's workspace; the absolute tolerance is raised to the rounding-noise level and that level is added to abserr.

## cauchy_pv_infinite

Calculates the principal value of the integral of f(x)/(x - c) over the whole line.

Equation: PV = integral from 0 to +inf of (f(c + t) - f(c - t))/t dt.

Derivation: start from PV = lim over e to 0 of (integral from -inf to c - e + integral from c + e to +inf) of f(x)/(x - c) dx. Substitute x = c + t on the right part and x = c - t on the left part: the right part is the integral from e to inf of f(c + t)/t dt and the left part is the integral from e to inf of f(c - t)/(-t) dt. Add them.

Steps the code does: the integral goes through `qagi`; the absolute tolerance is raised to 1000 EPSILON |f(c)| and that level is added to abserr.
