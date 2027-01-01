# Methods of sampled.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## simpson

Calculates the integral of equally spaced samples with the composite Simpson rule.

Equation: for odd n, I = dx/3 [y_0 + 4 y_1 + 2 y_2 + ... + 4 y_{n-2} + y_{n-1}].

Steps: odd n uses the formula above; even n >= 4 adds the correction of Cartwright to the last interval; n = 2 uses the trapezoid rule.

Errors: `Error::InvalidInput` for fewer than 2 samples or a non-finite `dx`.

Source: scipy 1.16.3 `simpson` and `_basic_simpson`, read directly (BSD-3-Clause).

## trapezoid

Calculates the integral of equally spaced samples by the trapezoid rule.

Equation: I = sum from i = 0 to n-2 of dx (y_i + y_{i+1}) / 2, in the units of y times the units of dx.

Derivation: start from the equation "the integral of a straight line y(x) through (x_i, y_i) and (x_{i+1}, y_{i+1}) over one strip". The line is y_i + (y_{i+1} - y_i)(x - x_i)/dx. Its integral over the strip is y_i dx + (y_{i+1} - y_i) dx / 2 = dx (y_i + y_{i+1}) / 2. Add the strips.

Errors: `Error::InvalidInput` for fewer than 2 samples or a non-finite `dx` or `y`.

## trapezoid_x

Calculates the integral of samples at given x by the trapezoid rule.

Equation: I = sum (x_{i+1} - x_i)(y_i + y_{i+1}) / 2.

Derivation: the same as `trapezoid`, with the strip width h_i = x_{i+1} - x_i instead of dx: the integral of the straight line through two points over one strip is h_i (y_i + y_{i+1}) / 2. Add the strips.

Errors: `Error::InvalidInput` for different lengths, fewer than 2 points or non-finite values.

## cumulative_trapezoid

Gives the running integral of equally spaced samples.

Equation: out[0] = 0, out[i] = out[i-1] + dx (y[i-1] + y[i]) / 2.

Derivation: out[i] is the integral from x_0 to x_i of the piecewise-linear curve through the samples. The integral over one strip of that curve is dx (y[i-1] + y[i]) / 2 (see `trapezoid`); the integral up to x_i is the integral up to x_{i-1} plus the last strip.

## cumulative_trapezoid_x

Gives the running integral of samples at given x.

Equation: out[0] = 0, out[i] = out[i-1] + (x_i - x_{i-1})(y_{i-1} + y_i)/2.

Derivation: as `cumulative_trapezoid`, with the strip width x_i - x_{i-1}.

## weights_trapezoid_x

Gives the weights w_i such that the trapezoid integral is sum w_i y_i.

Equation: w_0 = (x_1 - x_0)/2, w_i = (x_{i+1} - x_{i-1})/2, w_{n-1} = (x_{n-1} - x_{n-2})/2.

Derivation: start from I = sum_i h_i (y_i + y_{i+1})/2 with h_i = x_{i+1} - x_i. The sample y_i appears in the strip i-1 and in the strip i, each with the factor 1/2 of its width. So w_i = (h_{i-1} + h_i)/2 = (x_{i+1} - x_{i-1})/2; the end samples appear once.

## trapezoid_x_u

Gives the trapezoid integral and its standard uncertainty from the uncertainties of the y values.

Equations: I = sum w_i y_i with w from `weights_trapezoid_x`; u^2 = sum w_i^2 u_i^2.

Derivation: start from the first-order propagation of the uncertainty of a linear sum (the standard rule u^2 = sum (dI/dy_i)^2 u_i^2 for uncorrelated inputs). Here dI/dy_i = w_i because I is linear in y. The y values are not correlated. So u^2 = sum w_i^2 u_i^2.

## simpson_x_u

Gives the Simpson integral and its standard uncertainty from the uncertainties of the y values.

Equations: I = sum w_i y_i with w from `weights_simpson_x` (in the caller's work slice); u^2 = sum w_i^2 u_i^2.

Derivation: start from the first-order propagation of the uncertainty of a linear sum (the standard rule u^2 = sum (dI/dy_i)^2 u_i^2 for uncorrelated inputs). Here dI/dy_i = w_i because I is linear in y. So u^2 = sum w_i^2 u_i^2. The weights are those of `weights_simpson_x`.

## integral_u_cov

Gives the uncertainty of I = sum w_i y_i when the y values have a covariance matrix V (n * n values, row by row).

Equation: u^2 = w' V w.

Derivation: start from the first-order propagation of a linear sum with correlated inputs, u^2 = sum_i sum_j (dI/dy_i) V_ij (dI/dy_j). Here dI/dy_i = w_i because I is linear in y. So u^2 = sum_i sum_j w_i V_ij w_j = w' V w.

## integral_u_with_common

Gives the uncertainty of I = sum w_i y_i when each y_i has its own uncertainty u_i and all share one common error with uncertainty u_common (full correlation of the common part).

Equation: u^2 = sum w_i^2 u_i^2 + (u_common sum w_i)^2.

Derivation: write y_i = z_i + c with independent z_i (uncertainty u_i) and one error c common to all (uncertainty u_common). Then I = sum w_i z_i + c sum w_i. The two parts are independent, so their variances add: sum w_i^2 u_i^2 + (sum w_i)^2 u_common^2.

## trapezoid_xy_u

Gives the trapezoid integral and its standard uncertainty when both x and y have uncertainties (uncorrelated).

Equation: u^2 = sum w_i^2 u_y_i^2 + sum (dI/dx_i)^2 u_x_i^2, with dI/dx_0 = -(y_0 + y_1)/2, dI/dx_i = (y_{i-1} - y_{i+1})/2 and dI/dx_{n-1} = (y_{n-2} + y_{n-1})/2.

Derivation: start from I = sum_i (x_{i+1} - x_i)(y_i + y_{i+1})/2 and the first-order propagation the first-order propagation of the uncertainty of a linear sum . The derivative with respect to y_i is w_i (see `weights_trapezoid_x`). The variable x_i appears in the strip i-1 as +(x_i)(y_{i-1} + y_i)/2 and in the strip i as -(x_i)(y_i + y_{i+1})/2, so dI/dx_i = (y_{i-1} + y_i)/2 - (y_i + y_{i+1})/2 = (y_{i-1} - y_{i+1})/2. At the ends only one strip has x_0 or x_{n-1}, which gives -(y_0 + y_1)/2 and (y_{n-2} + y_{n-1})/2.

## weights_simpson_x

Gives the weights w_i such that the piecewise-parabolic integral is sum w_i y_i, for any spacing.

Equations: for a pair of strips h0, h1: ((h0 + h1)/6) [(2 - h1/h0), (h0 + h1)^2/(h0 h1), (2 - h0/h1)]; the last interval, when the number of samples is even, uses (h1/6) [-h1^2/(h0 (h0 + h1)), (h1 + 3 h0)/h0, (2 h1 + 3 h0)/(h0 + h1)].

Steps: pairs of strips from the start; the last strip when the count of samples is even uses the last-interval formula. Two points use the trapezoid weights.

Derivation: take three samples at t = 0, h0, h0 + h1 =: s (shift x so that the first is 0). The Lagrange parabola is p(t) = y0 L0(t) + y1 L1(t) + y2 L2(t) with L0 = (t - h0)(t - s)/(h0 s), L1 = t (t - s)/(h0 (-h1)) = t (s - t)/(h0 h1) and L2 = t (t - h0)/(s h1). The weight of a sample is the integral of its basis polynomial. For a pair of strips integrate over [0, s]: the integral of t^2 over [0, s] is s^3/3 and of t is s^2/2. For L1: the integral of t (s - t) is s^3/2 - s^3/3 = s^3/6, so w1 = s^3/(6 h0 h1) = ((h0 + h1)/6) (h0 + h1)^2/(h0 h1). For L0: the integral of (t - h0)(t - s) = t^2 - (h0 + s) t + h0 s is s^3/3 - (h0 + s) s^2/2 + h0 s^2 = -s^3/6 + h0 s^2/2 = (s^2/6)(3 h0 - s) = (s^2/6)(2 h0 - h1); divided by h0 s this is w0 = (s/6)(2 - h1/h0). By the mirror symmetry (swap h0 and h1) w2 = (s/6)(2 - h0/h1). The three add to s, as they must for the exactness of the constant. Last single interval (the number of samples is even): the parabola of the last three samples (h0, h1 the last two strips) is integrated over the last strip [h0, s] only. With L0, L1, L2 as above, the integral over [h0, s] gives (h1/6) [-h1^2/(h0 (h0 + h1)), (h1 + 3 h0)/h0, (2 h1 + 3 h0)/(h0 + h1)] (the three weights add to h1). The rule is exact for every polynomial of degree 2, because the parabola through three points of a degree 2 polynomial is the polynomial itself. For equal strips h0 = h1 = h the pair weights are h/3 [1, 4, 1]. The weights of the pairs are added into the samples they share, so an interior pair end gets the sum of two parts.

## simpson_x

Calculates the integral of samples at given x with piecewise parabolas: the sum of the weights of `weights_simpson_x` times y; two points use the trapezoid rule.

Derivation: the integral of the piecewise parabola through the samples is linear in y, so it is sum w_i y_i with the weights of `weights_simpson_x` (see its derivation: each pair of strips integrates its Lagrange parabola, and an even number of samples integrates the parabola of the last three samples over the last strip only). The sum is the integral of that curve over [x_0, x_{n-1}]; for a polynomial of degree 2 or less it is exact.

## cumulative_simpson_x

Gives the running integral with piecewise parabolas.

Steps: the strip i >= 1 uses the parabola through x_{i-1}, x_i, x_{i+1}; the first strip uses x_0, x_1, x_2; n = 2 uses the trapezoid rule.

Derivation: out[i] is the integral from x_0 to x_i of a piecewise parabola, built strip by strip: out[i + 1] = out[i] + the integral of one parabola over the strip [x_i, x_{i+1}]. For the first strip the parabola is the one through x_0, x_1, x_2, integrated over [x_0, x_1]: with h0 = x_1 - x_0 and h1 = x_2 - x_1 the weights are (h0/6) [(2 h0 + 3 h1)/(h0 + h1), (h0 + 3 h1)/h1, -h0^2/(h1 (h0 + h1))] (the mirror of the last-interval weights of `weights_simpson_x`). For a later strip the parabola is the one through x_{i-1}, x_i, x_{i+1}, integrated over its last strip [x_i, x_{i+1}]: the last-interval weights of `weights_simpson_x` with h0 = x_i - x_{i-1} and h1 = x_{i+1} - x_i. Each step is exact for a polynomial of degree 2.

## weights_between

Gives weights for the integral of the piecewise-linear curve over `[a, b]` inside the sample range.

Steps: per strip, the integral of the straight line over the part of the strip inside `[a, b]`; a cut point shares its weight between its two neighbours.

Derivation: on the strip [x_i, x_{i+1}] of width h the piecewise-linear curve is y_i (1 - s) + y_{i+1} s with s = (x - x_i)/h. Take the part [lo, hi] of the strip inside [a, b], with s_lo = (lo - x_i)/h and s_hi = (hi - x_i)/h. The integral over x is h times the integral over s from s_lo to s_hi, which is (hi - lo) times the mean of the line, that is (hi - lo)/2 times its value at s_lo plus its value at s_hi (a line is its own trapezoid). So the part adds (hi - lo)/2 ((1 - s_lo) + (1 - s_hi)) to the weight of y_i and (hi - lo)/2 (s_lo + s_hi) to the weight of y_{i+1}. A strip outside [a, b] has lo >= hi and adds nothing. The weights are the sum over the strips; for a = x_0 and b = x_{n-1} they are the weights of `weights_trapezoid_x`. Example: x = (0, 1, 3), a = 0.5, b = 2 gives (0.125, 1.125, 0.25).

## peak_area_with_baseline

Gives the peak area above a straight baseline and its uncertainty.

Steps: the baseline passes through (mean x, mean y) of the n_base samples ending at i_start and of those starting at i_end; the area is the trapezoid integral of y - baseline from x[i_start] to x[i_end]; u^2 = sum w_i^2 u_i^2.

Derivation: the baseline passes through (xa, ya) and (xb, yb), the means of the n_base samples that end at i_start and of the n_base samples that start at i_end. At the midpoint m of [x_s, x_e] (x_s = x[i_start], x_e = x[i_end]) the line has the value (1 - c) ya + c yb with c = (m - xa)/(xb - xa). The integral of a line over [x_s, x_e] is its value at the midpoint times the width W = x_e - x_s, so the baseline area is W (1 - c) ya + W c yb. This is linear in the samples: each sample of the first window has the weight W (1 - c)/n_base, each of the second window W c/n_base. The area of the samples is the trapezoid integral from x_s to x_e, in which the sample i has the weight (left strip + right strip)/2 for the strips inside [x_s, x_e]. The peak area is the difference, so the weight of the sample i is w_i = (trapezoid weight) - (baseline weight); a sample in both sets (i_start is in the first window, i_end in the second) has both parts. The value is sum w_i y_i. Because it is a linear form of independent samples, u^2 = sum w_i^2 u_i^2 (first-order propagation, see `trapezoid_x_u`).

## trapezoid_u

Gives the uniform-grid trapezoid integral and its standard uncertainty from the uncertainties of the y values.

Equations: I = dx sum w_i y_i as in `trapezoid`; u = |dx| sqrt(sum w_i^2 u_i^2).

Derivation: start from the first-order propagation of the uncertainty of a linear sum (the standard rule u^2 = sum (dI/dy_i)^2 u_i^2 for uncorrelated inputs). Here dI/dy_i = dx w_i because I is linear in y. So u^2 = dx^2 sum w_i^2 u_i^2. The value is the result of `trapezoid` bit for bit.

## simpson_u

Gives the uniform-grid simpson integral and its standard uncertainty from the uncertainties of the y values.

Equations: I = dx sum w_i y_i as in `simpson`; u = |dx| sqrt(sum w_i^2 u_i^2).

Derivation: start from the first-order propagation of the uncertainty of a linear sum (the standard rule u^2 = sum (dI/dy_i)^2 u_i^2 for uncorrelated inputs). Here dI/dy_i = dx w_i because I is linear in y. So u^2 = dx^2 sum w_i^2 u_i^2. The value is the result of `simpson` bit for bit.
