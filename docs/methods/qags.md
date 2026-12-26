# Methods of qags.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## qags

Calculates the integral of `f` over `[a, b]` with adaptive bisection and extrapolation, for integrands with end-point singularities.

Equation: I = integral from a to b of f(x) dx.

Steps the code does: (1) apply the 21-point Gauss-Kronrod pair; (2) bisect the interval with the largest error estimate; (3) keep the sums over the small intervals in a sequence and extrapolate it with the epsilon table (`EpsilonTable::push`, QUADPACK `dqelg`); (4) use the extrapolated value when its estimate is smaller; (5) stop on tolerance, on a full workspace, on the evaluation limit, or on one of the roundoff and divergence tests of `dqagse`.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.

Source: QUADPACK `dqags`, `dqagse`, `dqpsrt`, read directly. The behaviour of `scipy.integrate.quad` is only a test reference (route X); its source was not read.

## qagp

Calculates the integral of `f` over `[a, b]` when the caller lists interior points where `f` is rough.

Steps the code does: the interval is cut at the listed points, the 21-point Gauss-Kronrod pair is applied to each piece (21 calls per piece, 42 per bisection), then the shared `qags` loop bisects globally and extrapolates by level.

Range and errors: as `qags`; the listed points must lie inside `(a, b)`.

Definition: the integral over [a, b] is the sum of the integrals over the pieces between the points a, p1, ..., pk, b in rising order (additivity of the integral), so a point where `f` is rough is only ever an end of a piece, where the Gauss-Kronrod nodes (which are all inside) never fall on it. The code applies the pair of 21 points to each piece (the pair is defined in its own entry, `gauss_kronrod`), then the loop of `qags` (its own entry) bisects the piece with the largest error estimate and extrapolates; the stop rule is that of `qags`. A list of points that is not in rising order inside the interval, or that has N or more points, gives `Error::InvalidInput`; an empty list gives the plain `qags` path. Nothing else is taken from a source.
