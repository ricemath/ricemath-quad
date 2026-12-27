# Methods of tanh_sinh.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## tanh_sinh

Calculates the integral of `f` over a finite interval, with end-point singularities allowed.

Equation: x = c + h tanh(pi/2 sinh t), with c the middle and h the half-width; the trapezoid rule in t with step 2^-k.

Steps: each level adds the new points; the nodes are computed as the distance from the nearer limit, so `f` is never called at an end; stop on tolerance or the evaluation limit.

Derivation: (1) The trapezoid rule on the whole axis. For g analytic in the strip |Im t| < d and decaying, T(h) = h sum g(k h) has by Poisson summation the error T(h) - I = sum over k not 0 of G(2 pi k/h), and |G(w)| is of the order exp(-d |w|) for an analytic g, so the error is of the order exp(-2 pi d/h). (2) The map. With the middle c and the half-width h0 (h0 = (b - a)/2; the symbol h of the step is a different number), put u = (pi/2) sinh t and x = c + h0 tanh u. Then dx/dt = h0 (pi/2) cosh t / cosh^2 u. For t to +-inf, cosh^2 u is of the order exp(2 |u|)/4 with |u| of the order (pi/4) exp(|t|), so the weight x' falls like exp(-(pi/2) exp(|t|)) times cosh t: a double exponential decay. Since f is bounded by a power of the distance to the end (an end-point singularity of the type (x - a)^(-1+s)), f(x(t)) x'(t) also decays double exponentially, because the distance to the end is of the order h0 * 2 exp(-2 |u|). So both tails of the integrand are double exponential and the sum may be cut at a finite range of t. (3) The nodes. 1 - tanh u = 2 exp(-u)/(exp(u) + exp(-u)) = 1/(1 + exp(2 u)) is accurate for the distance to the end, while c + h0 tanh u rounds to the end; the code uses the distance from the nearer limit as the node, so `f` is never called at an end. (4) The levels. With the step h_k = 2^-k the points of the level k - 1 are the even points of the level k, so T_k = T_{k-1}/2 + h_k (sum over the odd points t = (2 j + 1) h_k) and the old values are used again; the stop is on the tolerance or on the limit of calls.

Range: finite `a`, `b`. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
