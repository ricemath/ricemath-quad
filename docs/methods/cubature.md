# Methods of cubature.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## CubBox

Definition: a box is a list of lower and upper limits, one pair per axis; `new` builds it from the limits.

## genz_malik_rule

Gives the nodes and weights of the Genz-Malik rule of degree 7 and its embedded rule of degree 5 for a box in n dimensions.

Steps: the moment equations of 1, x^2, x^4, x^2 y^2, x^6, x^4 y^2, x^2 y^2 z^2 (degree 7) and 1, x^2, x^4, x^2 y^2 (degree 5) are solved for the weights with radii a = 9/70, b = 9/10, c = 9/19.

## genz_malik_box

Applies the rule of `genz_malik_rule` to one box: the value of degree 7, the error |I7 - I5| and the axis of the largest fourth difference.

## cubature

Calculates the integral of `f` over a box, adaptively.

Steps: the box with the largest error estimate |I7 - I5| is split along the axis with the largest fourth difference; one rule application costs 2^n + 2n^2 + 2n + 1 calls.

## nested2

Calculates a double integral as two nested `qag` calls with the pair of 21 points; the inner tolerance is a tenth of the outer.

## nested3

Calculates a triple integral as three nested `qag` calls with the pair of 21 points; the inner tolerances are a thirtieth of the outer.

## triangle_sym2

Integrates over the triangle with three edge midpoints and equal weights, from the barycentric moments E[l_i^2] = 1/6 and E[l_i l_j] = 1/12.

## tetrahedron_sym2

Integrates over the tetrahedron with four points (1 - 3s, s, s, s) and permutations, s = (5 - sqrt 5)/20 from 12 s^2 - 6 s + 3/5 = 0, and equal weights.

## triangle_gauss

Integrates over the triangle with a Gauss-Legendre rule of the given order in both variables, after x = u, y = s (1 - u) with the factor (1 - u). Exact to total degree 2 order - 2.

## tetrahedron_gauss

Integrates over the tetrahedron after x = u, y = s (1 - u), z = t (1 - u)(1 - s), with the factor (1 - u)^2 (1 - s). Exact to total degree 2 order - 3.
