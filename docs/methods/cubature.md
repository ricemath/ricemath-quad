# Methods of cubature.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## CubBox

Definition: a box is a list of lower and upper limits, one pair per axis; `new` builds it from the limits.

## genz_malik_rule

Gives the nodes and weights of the Genz-Malik rule of degree 7 and its embedded rule of degree 5 for a box in n dimensions.

Steps: the moment equations of 1, x^2, x^4, x^2 y^2, x^6, x^4 y^2, x^2 y^2 z^2 (degree 7) and 1, x^2, x^4, x^2 y^2 (degree 5) are solved for the weights with radii a = 9/70, b = 9/10, c = 9/19.

Derivation: work on the reference box [-1, 1]^n and take the mean over the box, so the weights add to 1 and the caller multiplies by the volume. The mean values of the monomials are E[x^2] = 1/3, E[x^4] = 1/5, E[x^6] = 1/7, E[x^2 y^2] = 1/9, E[x^4 y^2] = 1/15 and E[x^2 y^2 z^2] = 1/27, because E[x^k] = 1/(k + 1) for even k on [-1, 1] and the axes are independent. A monomial with an odd power has mean 0. The nodes are symmetric under sign changes and under permutation of the axes, so each odd monomial also has the value 0 in the rule: the rule is exact for all odd monomials. The nodes (the symbols a, b, c of the code are squared radii) are: the centre, weight w1; the 2n points +-sqrt(a) e_i, weight w2; the 2n points +-sqrt(b) e_i, weight w3; the 4 n (n - 1)/2 points +-sqrt(b) e_i +-sqrt(b) e_j, weight w4; the 2^n vertices (+-sqrt(c), ..., +-sqrt(c)), weight w5 each. Put np = 4 (n - 1) (the points of the pair group with a given axis non-zero) and v5 = 2^n w5. Count the points with x_1 non-zero:
- x^2: 2 a w2 + 2 b w3 + np b w4 + c v5 = 1/3.
- x^4: 2 a^2 w2 + 2 b^2 w3 + np b^2 w4 + c^2 v5 = 1/5.
- x^2 y^2: only the 4 pair points on the axes 1 and 2 and the vertices have both x and y non-zero, so 4 b^2 w4 + c^2 v5 = 1/9.
- x^2 y^2 z^2: only the vertices, so c^3 v5 = 1/27, hence v5 = 1/(27 c^3).
- x^4 y^2: 4 b^3 w4 + c^3 v5 = 1/15.
- x^6: 2 a^3 w2 + 2 b^3 w3 + np b^3 w4 + c^3 v5 = 1/7.
- 1: w1 + 2 n (w2 + w3) + 2 n (n - 1) w4 + 2^n w5 = 1.
The x^2 y^2 equation with v5 gives w4 = (1/9 - 1/(27 c)) / (4 b^2). The x^4 y^2 equation then gives b = 4 c / (5 (3 c - 1)); c = 9/19 gives b = 9/10. The x^2 and x^4 equations are two linear equations in w2 and w3 with the determinant a b (b - a); Cramer's rule gives the code lines `w2 = (r2 b^2 - b r4)/(2 det)` and `w3 = (a r4 - a^2 r2)/(2 det)`, with r2 and r4 the right sides after the pair and vertex parts are moved over. The x^6 equation fixes a: a = 9/70 solves it for c = 9/19 (the test `genz_malik_moment_equations` checks all seven equations and the sum of the weights for n = 2 to 8). The crate fixes c = 9/19 because the equations leave one free number. The embedded rule of degree 5 has no vertices: 4 b^2 p4 = 1/9 gives p4 = 1/(36 b^2), and the x^2, x^4 and 1 equations give q2, q3 and q1 in the same way with the right sides 1/3 - np b p4 and 1/5 - np b^2 p4.

## genz_malik_box

Applies the rule of `genz_malik_rule` to one box: the value of degree 7, the error |I7 - I5| and the axis of the largest fourth difference.

Derivation: the box with centre m and half-widths h maps to the reference box by x = m + h t, so the integral is vol * the mean of f over the nodes with the weights of `genz_malik_rule`, with vol = product of 2 h_i. The error estimate is the definition |I7 - I5| = vol |sum (w7 - w5) f|. For the axis choice, take along axis i the sums F_a = f(m + sqrt(a) h_i e_i) + f(m - sqrt(a) h_i e_i) and F_b in the same way with b, and f0 = f(m). Taylor: F_a - 2 f0 = a g'' + a^2 g''''/12 + ..., F_b - 2 f0 = b g'' + b^2 g''''/12 + ..., where g(t) = f(m + t h_i e_i). Then D_i = (F_b - 2 f0) - (b/a)(F_a - 2 f0) = b (b - a) g''''/12 + ...: the second-derivative parts cancel, so D_i measures the fourth derivative along the axis. The axis with the largest |D_i| is the one that a split helps most.

## cubature

Calculates the integral of `f` over a box, adaptively.

Steps: the box with the largest error estimate |I7 - I5| is split along the axis with the largest fourth difference; one rule application costs 2^n + 2n^2 + 2n + 1 calls.

Derivation: the integral over a box is the sum of the integrals over the two halves of a split (additivity of the integral), so the sum of the values of the boxes of a partition is the integral of the whole box. The rule is applied to each box of the partition; the value is the sum of the I7 values and the error estimate is the sum of the |I7 - I5| values. Definition of the rule of choice: take the box with the largest estimate and halve it on the axis of `genz_malik_box`; stop when the sum of the estimates is within the tolerance or the limit of calls is reached. The call count: 1 centre, 4 n axis points (two radii, two signs), 2 n (n - 1) pair points (n (n - 1)/2 pairs of axes, 4 sign choices) and 2^n vertices, so 1 + 4 n + 2 n (n - 1) + 2^n = 2^n + 2 n^2 + 2 n + 1.

## nested2

Calculates a double integral as two nested `qag` calls with the pair of 21 points; the inner tolerance is a tenth of the outer.

Definition: for a box or a region a <= x <= b, lower(x) <= y <= upper(x), the value is the integral over x of F(x), F(x) = the integral over y of f(x, y) (Fubini's theorem, for a continuous or absolutely integrable f). The outer `qag` integrates F, and each value of F comes from an inner `qag`. The inner result has an error, and the outer rule sees that error as an error of its integrand, so the inner tolerance must be smaller than the outer one: the code takes epsabs / 10 divided by the range of the inner variable, and epsrel / 10 (not less than 100 times the machine epsilon). Reversed limits give the negative value. The reported error is the outer estimate plus the largest inner estimate times its range. Edge cases: a non-finite limit or `f` value is an error.

## nested3

Calculates a triple integral as three nested `qag` calls with the pair of 21 points; the inner tolerances are a thirtieth of the outer.

Definition: as `nested2` with one more level: the integral over x of the integral over y of the integral over z of f (Fubini). The two inner levels see their errors as errors of the integrand of the level above, so the code gives each inner level epsabs / 30 divided by the range of its variable and epsrel / 30 (not less than 100 times the machine epsilon), the factor being 10 times the number of the inner levels. Reversed limits give the negative value; a non-finite limit or `f` value is an error.

## triangle_sym2

Integrates over the triangle with three edge midpoints and equal weights, from the barycentric moments E[l_i^2] = 1/6 and E[l_i l_j] = 1/12.

Derivation: the map from the barycentric coordinates (l1, l2, l3), l1 + l2 + l3 = 1, to x is affine, so a polynomial of total degree d in x and y is a polynomial of degree d in l1, l2 (and l3 = 1 - l1 - l2), and the integral over the triangle is area times the mean over the reference triangle. The mean over the triangle of l1^i l2^j l3^k is 2! i! j! k!/(i + j + k + 2)!. Hence E[1] = 1, E[l_i] = 2/3! = 1/3, E[l_i^2] = 2 * 2/4! = 1/6 and E[l_i l_j] = 2/4! = 1/12. Every polynomial of degree 2 is a combination of 1, l_i and l_i l_j (use l1 + l2 + l3 = 1 to write the squares and the products), so a rule that matches these four means is exact for degree 2. The rule: the three points with the coordinates (1/2, 1/2, 0) and the permutations, each with the weight 1/3. Then E[l_1] = (1/2 + 1/2 + 0)/3 = 1/3, E[l_1^2] = (1/4 + 1/4 + 0)/3 = 1/6 and E[l_1 l_2] = (1/4 + 0 + 0)/3 = 1/12, as required. The value is area * (f(m12) + f(m23) + f(m13))/3 with area = |det|/2 of the edge vectors; a degenerate triangle has area 0 and gives 0.

## tetrahedron_sym2

Integrates over the tetrahedron with four points (1 - 3s, s, s, s) and permutations, s = (5 - sqrt 5)/20 from 12 s^2 - 6 s + 3/5 = 0, and equal weights.

Derivation: as for the triangle, the mean over the tetrahedron of l1^i l2^j l3^k l4^m is 3! i! j! k! m!/(i + j + k + m + 3)!, so E[l_i] = 3!/4! = 1/4, E[l_i^2] = 3! 2/5! = 1/10 and E[l_i l_j] = 3!/5! = 1/20. The four points have the barycentric coordinates (1 - 3 s, s, s, s) and the permutations, each with the weight 1/4. Then E[l_1] = (1 - 3 s + 3 s)/4 = 1/4. E[l_1^2] = ((1 - 3 s)^2 + 3 s^2)/4 = (1 - 6 s + 12 s^2)/4, and the requirement 1/10 gives 12 s^2 - 6 s + 3/5 = 0, so s = (5 +- sqrt 5)/20; the code takes the root (5 - sqrt 5)/20, which is in (0, 1/3), so all coordinates are positive. E[l_1 l_2] = (2 s (1 - 3 s) + 2 s^2)/4 = (s - 2 s^2)/2, and the requirement 1/20 gives 20 s^2 - 10 s + 1 = 0, which is the same equation (multiply the first by 5/3). So the rule is exact for degree 2. The value is volume * the mean of f at the four points, volume = |det|/6.

## triangle_gauss

Integrates over the triangle with a Gauss-Legendre rule of the given order in both variables, after x = u, y = s (1 - u) with the factor (1 - u). Exact to total degree 2 order - 2.

Derivation: on the reference triangle with the vertices (0, 0), (1, 0), (0, 1) put x = u, y = s (1 - u), (u, s) in [0, 1]^2. The Jacobian is the determinant of [[1, 0], [-s, 1 - u]], which is 1 - u. So the integral of x^p y^q is the integral over u of u^p (1 - u)^(q + 1) times the integral over s of s^q. The degree in u is p + q + 1 and the degree in s is q; for a polynomial of total degree d both are at most d + 1. A Gauss-Legendre rule with n points is exact to degree 2 n - 1 in one variable, so the product rule is exact when d + 1 <= 2 n - 1, that is d <= 2 n - 2. A general triangle is an affine image of the reference triangle; the affine map keeps the total degree and has the constant Jacobian |det| = 2 * area, so the same degree holds and the result is multiplied by 2 * area for the reference weights that add to 1/2. The rule makes n^2 calls.

## tetrahedron_gauss

Integrates over the tetrahedron after x = u, y = s (1 - u), z = t (1 - u)(1 - s), with the factor (1 - u)^2 (1 - s). Exact to total degree 2 order - 3.

Derivation: on the reference tetrahedron put x = u, y = s (1 - u), z = t (1 - u)(1 - s), (u, s, t) in [0, 1]^3. The Jacobian matrix is triangular, with the diagonal 1, 1 - u and (1 - u)(1 - s), so the factor is (1 - u)^2 (1 - s). The monomial x^p y^q z^r becomes u^p s^q (1 - u)^q t^r (1 - u)^r (1 - s)^r, and with the factor the degree in u is p + q + r + 2, in s it is q + r + 1 and in t it is r. For total degree d the largest is d + 2 in u, and the other two are at most d + 1. A Gauss-Legendre rule with n points is exact to 2 n - 1, so the product rule is exact when d + 2 <= 2 n - 1, that is d <= 2 n - 3. A general tetrahedron is an affine image, which keeps the degree and has the constant Jacobian 6 * volume. The rule makes n^3 calls.
