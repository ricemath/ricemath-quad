# Methods of sinh_sinh.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## sinh_sinh

Calculates the integral of `f` over the whole line.

Equation: x = sinh(pi/2 sinh t); the trapezoid rule in t with step 2^-k.

Derivation: (1) The trapezoid rule on the whole axis. For g analytic in the strip |Im t| < d and decaying, T(h) = h sum g(k h) has by Poisson summation the error T(h) - I = sum over k not 0 of G(2 pi k/h), with G the Fourier transform of g; for an analytic g, |G(w)| is of the order exp(-d |w|), so the error is of the order exp(-2 pi d/h). (2) The map. Put u = (pi/2) sinh t and x = sinh u. Then dx/dt = cosh u (pi/2) cosh t, so I = the integral over t of f(sinh u) (pi/2) cosh t cosh u. For |t| large, |x| is of the order exp(|u|)/2 and |u| is of the order (pi/4) exp(|t|), so x grows like exp((pi/4) exp(|t|)) and f(x) x' decays like exp(-s (pi/4) exp(|t|)) times a double exponential factor of the weight when f decays like |x|^(-1-s); the integrand is double exponential at both ends. The integrand is also smooth at t = 0 (x(0) = 0, x'(0) = pi/2). (3) The levels. With the step h_k = 2^-k the points of the level k - 1 are the even points of the level k, so T_k = T_{k-1}/2 + h_k (sum over the odd points t = (2 j + 1) h_k); the old values are used again. The sum is symmetric in t only when f is even, so both signs of t are evaluated.

Range: no limits. Errors: `Error::InvalidInput` when an option is not valid, a limit is NaN or infinite, or an argument is not valid; `Error::NonFiniteValue` when `f` returns NaN or infinity.
