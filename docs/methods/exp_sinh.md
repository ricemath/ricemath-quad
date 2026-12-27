# Methods of exp_sinh.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## exp_sinh

Calculates the integral of `f` over `[a, +inf)` or `(-inf, b]`.

Equation: x = a + exp(pi/2 sinh t) (x = b - exp(pi/2 sinh t) for the lower half line); the trapezoid rule in t with step 2^-k.

Derivation: (1) The trapezoid rule on the whole axis. For g analytic in the strip |Im t| < d and decaying, I = the integral of g and T(h) = h sum g(k h). Poisson summation gives T(h) = sum over k of G(2 pi k/h), with G the Fourier transform of g, so T(h) - I = sum over k not 0 of G(2 pi k/h). A function analytic in the strip has |G(w)| of the order exp(-d |w|), so the error is of the order exp(-2 pi d/h): it falls faster than any power of h. (2) The map. Put x = a + exp(u), u = (pi/2) sinh t. Then dx/dt = exp(u) (pi/2) cosh t, so I = the integral over t of f(a + exp(u)) (pi/2) cosh t exp(u). For t to +inf the factor exp(u) grows, so f must decay at least as fast as 1/x^(1+s); then f(x) x' is of the order exp(-s u) times exp(u) times cosh t, which is a double exponential decay exp(-s (pi/4) exp(t)). For t to -inf, exp(u) goes to 0 as exp(-(pi/4) exp(|t|)), which is also double exponential, so the end point a is never reached and the nodes close to a are given as distances. Both tails of the integrand are double exponential, so the sum may stop at a finite range of t with a small error, and the strip width d is limited only by the poles of the map. For the lower half line x = b - exp(u) and the sign of the sum is reversed. (3) The levels. The step is h_k = 2^-k. The points of the level k - 1 are the points t = j h_{k-1} = 2 j h_k, which are the even points of the level k, so the level k calculates only the odd points t = (2 j + 1) h_k and the sum is T_k = T_{k-1}/2 + h_k (sum over the odd points of f(x(t)) x'(t)). The old values are used again. The test stops when |T_k - T_{k-1}| is within the tolerance or the limit of calls is reached.

Range: one finite limit. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
