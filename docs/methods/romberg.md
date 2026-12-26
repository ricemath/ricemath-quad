# Methods of romberg.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## romberg

Calculates the integral of `f` over `[a, b]` by Romberg extrapolation.

Steps: the trapezoid sums at levels k = 0, 1, ... (at most 20, a fixed array); the Richardson table R(k, j); the error estimate is |R(k,k) - R(k-1,k-1)|.

Derivation: let T(h) be the trapezoid sum with the step h on [a, b]. Euler-Maclaurin: integrate by parts with the periodic Bernoulli polynomials; the boundary terms of the odd derivatives remain, and for a smooth f the error is T(h) - I = c1 h^2 + c2 h^4 + c3 h^6 + ..., with c1 = (f'(b) - f'(a))/12, c2 = -(f'''(b) - f'''(a))/720 and so on: a series in even powers of h only, because the Bernoulli numbers of odd index (above 1) are 0. Write T(k, 0) for the sum with h_k = (b - a)/2^k. The sum with the step h/2 has the error c1 h^2/4 + c2 h^4/16 + ..., so 4 T(h/2) - T(h) = 3 I + (4/16 - 1) c2 h^4 + ...: the h^2 term cancels. In general T(k, j) = T(k, j-1) + (T(k, j-1) - T(k-1, j-1))/(4^j - 1) removes the term h^(2 j) of the series of the entries of the column j - 1, because the two entries differ in the step by a factor 2 and the term of the power 2 j has the ratio 4^j. The first column is the trapezoid sums; a new level k needs only the 2^(k-1) new midpoints, as T(k, 0) = T(k-1, 0)/2 + h_k * (sum of f at the new midpoints). The code keeps one row of the table. The estimate of the error is |T(k, k) - T(k-1, k-1)|: the last diagonal entry minus the one before it; the code stops at k >= 5 within the tolerance, or at 20 levels.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
