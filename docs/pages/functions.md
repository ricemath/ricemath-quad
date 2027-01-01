# ricemath-quad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-quad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-quad/blob/main/vb/README.md)

## In plain words

This library finds the area under a curve with a computer. You give it a function (or a list of measured values) and the two ends of a range, and it gives you the area and an <abbr title="A number that says how far the answer may be from the true value.">estimate of its error</abbr>.

**What you can do with it:**
- Add up the area under a smooth curve between two points: [qag](#qag), [romberg](#romberg), [gauss_legendre](#gauss_legendre).
- Handle a curve that blows up or has a sharp point at one end: [qags](#qags), [tanh_sinh](#tanh_sinh).
- Tell the library where a curve is rough inside the range: [qagp](#qagp).
- Add up a curve that goes on for ever on one side or on both sides: [qagi](#qagi), [exp_sinh](#exp_sinh), [sinh_sinh](#sinh_sinh).
- Add up measured readings, such as one value each second: [trapezoid](#trapezoid), [trapezoid_x](#trapezoid_x), [simpson](#simpson).
- Run one rule and see how far off it may be: [gauss_kronrod](#gauss_kronrod).
- Guess the <abbr title="The value that a sequence of numbers approaches.">limit</abbr> of a slow <abbr title="An ordered list of numbers, called a sequence here.">series of numbers</abbr>: [EpsilonTable::push](#epsilontablepush).

**Who uses it:**
- Physicists add up a wave or a <abbr title="A curve that describes how likely different outcomes are.">probability curve</abbr>. For example, the area under the bell curve `exp(-x*x)` over all numbers is the square root of pi ([sinh_sinh](#sinh_sinh)).
- Engineers find the total water, charge or heat from readings taken at fixed times ([trapezoid](#trapezoid), [simpson](#simpson)).
- Statisticians find the area in the tail of a <abbr title="A curve that shows how likely each value is. The area under the whole curve is 1.">probability density</abbr> that has no end ([qagi](#qagi)).
- Programmers of small devices use it because the <abbr title="A Rust library package.">crate</abbr> allocates no memory and can run without the <abbr title="The collection of basic tools that a language supplies.">standard library</abbr>.

**Main topics:**
- [Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration): find an area by adding up values of the function at chosen points.
- [Gauss–Kronrod quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula): two rules on nearly the same points. The gap between them is the error estimate.
- [Adaptive quadrature](https://en.wikipedia.org/wiki/Adaptive_quadrature): split the range and work harder where the curve is hard.
- [QUADPACK](https://en.wikipedia.org/wiki/QUADPACK): a well-known set of integration routines. This library follows its methods.
- [Tanh-sinh quadrature](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature): change the variable so that the ends of the range hardly matter.
- [Improper integrals](https://en.wikipedia.org/wiki/Improper_integral): areas over a range that has no end, or where the curve blows up.
- [Series acceleration](https://en.wikipedia.org/wiki/Series_acceleration): guess the limit of a series from its first terms, for example with the [Shanks transformation](https://en.wikipedia.org/wiki/Shanks_transformation) that Wynn's epsilon algorithm computes.
- [Richardson extrapolation](https://en.wikipedia.org/wiki/Richardson_extrapolation): combine two rough answers into a better one ([Romberg's method](https://en.wikipedia.org/wiki/Romberg%27s_method)).
- [Trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule) and [Simpson's rule](https://en.wikipedia.org/wiki/Simpson%27s_rule): add up measured values with straight lines or with parabolas.
- [Gauss–Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature): a fixed set of points and weights that is exact for polynomials up to a high degree.

**A small example.** The area under `x * x * x` from 0 to 2 is 4. With [adaptive_simpson](#adaptive_simpson) the result is exactly 4.0, after 5 calls of `f` (from the doc test of that function):

```rust
use ricemath_quad::{adaptive_simpson, Options};
let r = adaptive_simpson(|x: f64| x * x * x, 0.0, 2.0, &Options::default()).unwrap();
assert_eq!(r.value, 4.0);
assert_eq!(r.evaluations, 5);
```

The library is written in [Rust](https://en.wikipedia.org/wiki/Rust_(programming_language)) and it has pages for other languages (see the list at the top).

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time, at the end. The form `name_u` takes measured numbers that you give as `f64`. The form `name_ratio` takes integers and exact ratios such as `(1, 3)`. When every input is exact, the ratio result is exact up to one final rounding to `f64`. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. The list of the number forms is in `docs/number-forms.tsv`.

## Words to know

- **[Integral](https://en.wikipedia.org/wiki/Integral)**: the area under a curve between two points.
- **[Integrand](https://en.wikipedia.org/wiki/Integrand)**: the function whose area you want.
- **[Interval](https://en.wikipedia.org/wiki/Interval_(mathematics))**: the range between two ends, `a` and `b`.
- **<abbr title="The error that you accept.">Tolerance</abbr>**: the error that you accept. A smaller tolerance gives a better answer and needs more work. See [approximation error](https://en.wikipedia.org/wiki/Approximation_error).
- **<abbr title="The error that you accept in the units of the area.">Absolute tolerance</abbr>** (`epsabs`): the error that you accept, in the units of the integral.
- **<abbr title="The error that you accept as a fraction of the answer.">Relative tolerance</abbr>** (`epsrel`): the error that you accept as a part of the answer. It has no unit.
- **<abbr title="A number that estimates how far the answer may be from the true value.">Error estimate</abbr>**: the number that the library gives to say how far the answer may be from the true value.
- **<abbr title="A word that says why a routine stopped.">Status</abbr>**: a word that says why the routine stopped. `Converged` means the answer meets your tolerance. Other words are `SubdivisionLimit`, `Roundoff` (see [round-off error](https://en.wikipedia.org/wiki/Round-off_error)), `BadIntegrand`, `NoConvergence`, `Divergent` and `EvaluationLimit`.
- **[Adaptive](https://en.wikipedia.org/wiki/Adaptive_quadrature)**: a method that spends more work where the curve is hard.
- **<abbr title="A block of memory that you supply for a routine to store its steps.">Workspace</abbr>**: a block of memory that you own. The adaptive routines keep their steps in it.
- **[QUADPACK](https://en.wikipedia.org/wiki/QUADPACK)**: a well-known set of integration routines. This library follows its methods.
- **[Extrapolation](https://en.wikipedia.org/wiki/Extrapolation)**: a way to guess the limit of a series of numbers from its first terms.
- **[Gauss–Kronrod pair](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula)**: two rules on the same points. The gap between them gives the error estimate.
- **[Double exponential method](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature)**: a method that changes the variable so that the ends of the range matter very little.
- **[Singularity](https://en.wikipedia.org/wiki/Singularity_(mathematics))**: a point where the curve blows up or has a sharp corner.
- **<abbr title="Measured values at selected positions.">Sampled data</abbr>**: a list of measured values instead of a function.
- **[Quadrature](https://en.wikipedia.org/wiki/Quadrature_(mathematics))**: an older word for finding an area. A quadrature rule is a recipe that adds up values of `f` at chosen points, each times a weight.
- **[Polynomial](https://en.wikipedia.org/wiki/Polynomial)**: a sum of powers of `x`, such as `x * x * x + 2 * x`. Its degree is the highest power.
- **<abbr title="A number that is neither infinity nor NaN.">Finite number</abbr>**: an ordinary number within the range of its type.
- **<abbr title="A special value that means not a number.">NaN</abbr>**: a value that cannot represent an ordinary number.
- **<abbr title="The gap between 1 and the next larger number of the same type.">Machine epsilon</abbr>**: the spacing near 1 for `f32` or `f64`, written `EPSILON` in the code.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic)**: the kind of number that `f32` and `f64` hold. It has a limited number of digits.

## How the parts fit together

Most calls follow one path: pick a function by the shape of the problem, set the accuracy with `Options`, call it, then read the `Status` and the error estimate.

![Which quad function fits which kind of problem](../images/choose-a-routine.svg)

- **Integrate a function** ([qag](#qag), [qags](#qags), [qagp](#qagp), [tanh_sinh](#tanh_sinh), [romberg](#romberg), [adaptive_simpson](#adaptive_simpson)): these take the ends of a finite range and an `Options` value. [qag](#qag), [qags](#qags) and [qagp](#qagp) also take a workspace.
  - Start with [qags](#qags) when you are not sure. Use [qag](#qag) when the curve is smooth and you want to pick the rule. Use [qagp](#qagp) when you know the rough points.
  - Use [tanh_sinh](#tanh_sinh) when `f` must not be called at the ends. Use [romberg](#romberg) or [adaptive_simpson](#adaptive_simpson) for plain smooth curves.
- **Fixed rules** ([gauss_legendre](#gauss_legendre), [gauss_kronrod](#gauss_kronrod)): one rule on one range, with no loop. [qag](#qag) applies the same kind of rule on each piece. Use these when you want to see one step.
- **Infinite intervals** ([qagi](#qagi), [exp_sinh](#exp_sinh), [sinh_sinh](#sinh_sinh)): use [qagi](#qagi) for any infinite range, with a workspace. [exp_sinh](#exp_sinh) (one end) and [sinh_sinh](#sinh_sinh) (both ends) need no workspace.
- **Measured data** ([trapezoid](#trapezoid), [trapezoid_x](#trapezoid_x), [simpson](#simpson)): use these when you have values and no function.
- **Sequences and settings** ([EpsilonTable::push](#epsilontablepush), [Options::validate](#optionsvalidate), [Options::tolerance](#optionstolerance)): [qags](#qags) uses the epsilon table inside. [Options::validate](#optionsvalidate) checks the settings that every integration function takes. [Options::tolerance](#optionstolerance) tells you the goal to compare with the error estimate.

The usual order of calls is: build `Options` (and a <abbr title="A block of memory that you own. The adaptive routines keep their steps in it.">`Workspace`</abbr> when the function needs one), call the integration function, check that the `Status` is `Converged`, then use the value.

## Integrate a function

Functions that find the area under a curve on a closed interval.

![A curve that is steep at x = 0 and an interval that is split in half again and again at the left end](../images/adaptive-splitting.svg)

The adaptive functions work like this picture. They split the piece with the largest error, so most of the work goes where the curve is hard.

Exact inputs: `trapezoid_batch_ratio` and `simpson_batch_ratio` take integers and exact ratios such as `(1, 3)`. A ratio is rounded to `f64` one time, and an integer that `f64` cannot hold is an error, not a rounded value: `(1, 3).to_f64()` gives `Some(0.3333333333333333)`, and `9_007_199_254_740_993_i64.to_f64()` gives `None`. The list of the number forms is in `docs/number-forms.tsv`.

### qag
**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.  
**Inputs:**
- `f`: the function to add up. It takes one number and returns one number.
- `a`, `b`: the two ends of the interval, in the units of the input of `f`. Each must be a finite number. You can give them in reverse order.
- `pair`: the rule size (`Gk15` to `Gk61`). A bigger rule uses more points in each step.
- `options`: the accuracy you want. See `Options`.
- `work`: a workspace that you own. It holds the steps. Its size `N` is fixed when you build it.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).  
**More detail:** The result is an estimate of the integral, and the error estimate says how far it may be from the true value. The rule on each piece is a [Gauss–Kronrod pair](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula) of the size you pick: `Gk15` has 15 points and `Gk61` has 61. The method is QUADPACK `dqag` (see [adaptive quadrature](https://en.wikipedia.org/wiki/Adaptive_quadrature)). It keeps a list of pieces in the workspace and always splits the piece with the largest error in two. It stops when the total error is at most `max(epsabs, epsrel * |value|)`, or when the workspace or the call budget runs out. Equal ends give zero without a call of `f`, and reversed ends give the negative value.  
**How it fits:** Use [qags](#qags) when the curve has a rough end. Use [qagi](#qagi) when an end is infinite. [gauss_kronrod](#gauss_kronrod) is the single rule that this function repeats on each piece.  
**Sources:** QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain), QUADPACK: A Subroutine Package for Automatic Integration (complete). Method: [docs/methods/qag.md#qag](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/qag.md#qag).

### qags
**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite. You can give them in reverse order.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).  
**More detail:** It uses the 21-point [Gauss–Kronrod pair](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula) on each piece, splits the piece with the largest error, and applies [Wynn's epsilon algorithm](https://en.wikipedia.org/wiki/Shanks_transformation) to the list of partial sums. Near a point where the curve blows up, the sums approach their limit in a regular way, and extrapolation finds that limit with few calls. The `Status` can be `Converged`, `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent` or `EvaluationLimit`; check it, because an answer with a bad status is still returned. Equal ends give zero without a call of `f`.  
**How it fits:** Use [qag](#qag) when you want to choose the rule size, or use [qagp](#qagp) when you know the rough points; [tanh_sinh](#tanh_sinh) is an alternative that never calls `f` at the ends. The epsilon extrapolation inside is the same as [EpsilonTable::push](#epsilontablepush).  
**Sources:** QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain), QUADPACK: A Subroutine Package for Automatic Integration, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/qags.md#qags](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/qags.md#qags).

### qagp
**In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `points`: the rough points. Each must lie strictly inside the interval, in order from `a` toward `b`. There must be fewer than `N` of them.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit or a point is not finite, a point is outside the interval or out of order, or `f` returns NaN or infinity.  
**Method:** It starts with one piece for each gap between the points, then splits and extrapolates as `qags` does (QUADPACK `dqagp`).  
**More detail:** You list the inner points where the curve is rough, for example a jump or a corner. The routine starts with one piece for each gap between the points, so a workspace slot is needed for each piece. Then it splits and extrapolates as [qags](#qags) does. Splitting at the rough points lets each piece be smooth. If the list is empty, it does the same as [qags](#qags). Reversed ends give the negative value.  
**How it fits:** Call [qags](#qags) instead when you do not know where the curve is rough. The function is in the module `qags` (`ricemath_quad::qags::qagp`).  
**Sources:** QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (complete). Method: [docs/methods/qags.md#qagp](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/qags.md#qagp).

### tanh_sinh
**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.  
**More detail:** The idea is a change of variable, `x = c + h * tanh(pi/2 * sinh(t))`, where `c` is the middle and `h` is the half-width of the interval. After the change, the ends of the interval are very far away in `t`, and the curve is tiny there. A plain trapezoid sum in `t` then works very well. The step starts at 1 and halves at each level, and the new level reuses the old sum. The error estimate is the difference between two levels, and the method is called [tanh-sinh quadrature](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature) or the double exponential rule. It never calls `f` at the ends, so `f` may blow up there, if the integral is still finite.  
**How it fits:** Use [qags](#qags) for the same kind of problem with adaptive splitting. Use [exp_sinh](#exp_sinh) or [sinh_sinh](#sinh_sinh) when an end is infinite. Unlike [qag](#qag), it needs no workspace.  
**Sources:** Double Exponential Formulas for Numerical Integration, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/tanh_sinh.md#tanh_sinh](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/tanh_sinh.md#tanh_sinh).

### romberg
**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`. It uses at most 20 levels.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.  
**More detail:** It computes the trapezoid sum with 1, 2, 4, 8, ... intervals. Then it combines the sums with [Richardson extrapolation](https://en.wikipedia.org/wiki/Richardson_extrapolation): each new column of the table removes the next error term, so the result is much better than any single trapezoid sum. For [Romberg's method](https://en.wikipedia.org/wiki/Romberg%27s_method), the error estimate is the gap between the two latest diagonal entries. It stops with `Converged` when this gap meets the tolerance at level 5 or later, with at most 20 levels. It calls `f` at both ends.  
**How it fits:** Use [adaptive_simpson](#adaptive_simpson) or [qag](#qag) when the curve is not smooth everywhere. Use [tanh_sinh](#tanh_sinh) when `f` blows up at an end. For measured values, use [trapezoid](#trapezoid) or [simpson](#simpson).  
**Sources:** none (complete). Method: [docs/methods/romberg.md#romberg](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/romberg.md#romberg).

### adaptive_simpson
**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.  
**More detail:** It computes [Simpson's rule](https://en.wikipedia.org/wiki/Simpson%27s_rule) on a piece and on its two halves. If the two results differ by at most 15 times the tolerance of that piece, it accepts the piece and adds one fifteenth of the difference as a correction. If not, it splits the piece and gives each half half of the tolerance. The fixed stack holds at most 50 levels, and a piece at level 50 is accepted with status `SubdivisionLimit`. Simpson's rule is exact for a cubic. `f` is called at both ends, so it must be finite there.  
**How it fits:** Use [romberg](#romberg) for smooth curves, or [qag](#qag) for a QUADPACK-style error estimate. Use [tanh_sinh](#tanh_sinh) when `f` blows up at an end. For values you already hold, use [simpson](#simpson).  
**Sources:** none (complete). Method: [docs/methods/adaptive_simpson.md#adaptive_simpson](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/adaptive_simpson.md#adaptive_simpson).

## Fixed rules

Functions that use a fixed list of points. They give no error estimate that you can trust, so check the answer yourself.

### gauss_legendre
**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `n`: the number of points. It must be 1 to 20, or 24, 32, 40, 48, 64, 96 or 128. The list is `GAUSS_LEGENDRE_ORDERS`.

**Result:** The value of the integral as one number.  
**It fails when:** `n` is not in the list, a limit is not finite, or `f` returns NaN or infinity.  
**Method:** It sums `f` at the Gauss-Legendre points, each times its weight.  
**More detail:** The rule is [Gauss–Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature). It calls `f` at `n` fixed points inside the interval and adds the values, each times a weight. The points are the roots of the Legendre polynomial of degree `n`, which makes the rule exact for polynomials up to degree `2n - 1`. For example, 3 points give the exact area for `x^5` over 0 to 1, which is 1/6. It gives no error estimate, so compare two different orders to check the answer. It calls `f` exactly `n` times (0 times when `a == b`).  
**How it fits:** Use [gauss_kronrod](#gauss_kronrod) when you want an error estimate for one step. Use [qag](#qag) to adapt to a tolerance. Use [tanh_sinh](#tanh_sinh) when `f` blows up at an end.  
**Sources:** tools/oracle/rules.py of this repository (generator of the node and weight tables) (complete). Method: [docs/methods/gauss.md#gauss_legendre](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/gauss.md#gauss_legendre).

### gauss_kronrod
**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `pair`: the rule size, `Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51` or `Gk61`.

**Result:** A `RuleEstimate` with the value, an error estimate, and two more sums that QUADPACK names `resabs` and `resasc`.  
**It fails when:** A limit is not finite, or `f` returns NaN or infinity.  
**Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).  
**More detail:** The rule is a [Gauss–Kronrod pair](https://en.wikipedia.org/wiki/Gauss%E2%80%93Kronrod_quadrature_formula). A Gauss rule with `n` points is extended by `n + 1` more points to a Kronrod rule with `2n + 1` points, and the Gauss points are reused. The Kronrod sum is the result, and the gap between the two sums sets the error estimate, which QUADPACK then scales and raises to a floor of `50 * epsilon * resabs`. The number of calls of `f` is the number of Kronrod points: 15, 21, 31, 41, 51 or 61. This function applies no tolerance and does not split the interval. It also returns `resabs` (the integral of `|f|`) and `resasc` (the integral of `|f - result / (b - a)|`), which the error estimate uses.  
**How it fits:** [qag](#qag) calls this rule on piece after piece until the total error is small. Use [gauss_legendre](#gauss_legendre) when you do not need an error estimate.  
**Sources:** QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain), QUADPACK: A Subroutine Package for Automatic Integration (complete). Method: [docs/methods/kronrod.md#gauss_kronrod](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/kronrod.md#gauss_kronrod).

## Infinite intervals

Functions for curves that go on for ever on one side or on both sides.

![Equal steps of t, and the points x equals tanh of pi over 2 times sinh t, which crowd toward both ends of the interval](../images/double-exponential-nodes.svg)

The double exponential functions ([exp_sinh](#exp_sinh), [sinh_sinh](#sinh_sinh) and [tanh_sinh](#tanh_sinh)) change the variable like this, so that the far ends have little weight.

### qagi
**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends. At least one must be infinite. They must differ and must not be NaN.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, the limits are equal, both limits are finite, or `f` returns NaN or infinity.  
**Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).  
**More detail:** It changes the variable with `x = bound + (1 - t) / t`, which maps the half-line from `bound` to infinity onto `t` in (0, 1]. A left tail uses the negative displacement. For the whole line it adds `f(x)` and `f(-x)`, with bound 0. On the new range it runs a 15-point Gauss–Kronrod rule, splitting and extrapolating as [qags](#qags) does. The curve must fall to zero fast enough for the [improper integral](https://en.wikipedia.org/wiki/Improper_integral) to exist. Reversed limits give the negative value, and equal limits are an error.  
**How it fits:** Use [exp_sinh](#exp_sinh) for one infinite end, or [sinh_sinh](#sinh_sinh) for both ends, when you do not want a workspace. Use [qags](#qags) when both ends are finite.  
**Sources:** QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain), QUADPACK: A Subroutine Package for Automatic Integration (complete). Method: [docs/methods/qagi.md#qagi](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/qagi.md#qagi).

### exp_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.  
**Inputs:**
- `f`: the function to add up. It must stay finite far out.
- `a`, `b`: the two ends. Exactly one must be infinite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity.  
**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.  
**More detail:** It changes the variable so that the infinite end is far away in the new variable, where the curve is tiny. Then it adds the new values with a trapezoid sum. Each level halves the step and calls `f` only at the new points. The error estimate is the difference between two levels. The method is the double exponential method, like [tanh_sinh](#tanh_sinh). With `f32`, keep the `f32` default tolerances, and check the status because `Ok` can still carry `EvaluationLimit` or `BadIntegrand`.  
**How it fits:** Use [sinh_sinh](#sinh_sinh) when both ends are infinite, [tanh_sinh](#tanh_sinh) when both are finite, and [qagi](#qagi) for an adaptive Gauss–Kronrod method.  
**Sources:** Double Exponential Formulas for Numerical Integration, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/exp_sinh.md#exp_sinh](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/exp_sinh.md#exp_sinh).

### sinh_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.  
**Inputs:**
- `f`: the function to add up. It must be finite at every number that is tried, also at zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, or `f` returns NaN or infinity.  
**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.  
**More detail:** It changes the variable so that both ends of the real line are far away, where the curve is tiny, then adds the new values with a trapezoid sum. Each level halves the step, and the error estimate is the difference between two levels. This is the double exponential method. It takes no limits, because the range is always the whole line. For example, `exp(-x * x)` gives the square root of pi (about 1.7724538509). A result that has not converged is the best value so far, so check the status.  
**How it fits:** Use [exp_sinh](#exp_sinh) when only one end is infinite. Use [qagi](#qagi) for adaptive splitting, or when you need reversed infinite limits.  
**Sources:** Double Exponential Formulas for Numerical Integration, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/sinh_sinh.md#sinh_sinh](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/sinh_sinh.md#sinh_sinh).

## Oscillating integrals

Functions for a curve multiplied by a sine or cosine wave, for example `sin(x) / x`. A plain rule needs very many points for a fast wave. These rules use the wave exactly, so they stay accurate from a slow wave to a very fast one. Go and JavaScript (WebAssembly) have `ooura_sin`, `ooura_cos`, `filon_sin` and `filon_cos` as `OouraSin`, `OouraCos`, `FilonSin`, `FilonCos` and `oouraSin`, `oouraCos`, `filonSin`, `filonCos`. C has them as `rm_quad_ooura_sin` and so on, and Ada as `Ooura_Sin`, `Ooura_Cos`, `Filon_Sin` and `Filon_Cos`. The Excel add-in cannot offer them, because a cell range holds data and not a function.

### ooura_sin
**In plain words:** Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number above zero, and it must fade away for large `x`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite and above zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** `omega` is not finite or not above zero, an option is not valid, or `f` returns NaN or infinity.  
**Method:** It changes the variable with the double exponential map of Ooura and adds with a trapezoid sum.  
**More detail:** The nodes sit near the zeros of the sine, so the terms of the sum fall very fast. Each level halves the step; the error estimate is the difference between two levels. For example, `f(x) = 1 / x` with `omega = 1` gives pi / 2, and `1 / sqrt(x)` gives the square root of pi / (2 omega). Measured: the error is below 1e-13 for omega from 1e-3 to 1e4 at the tolerance 1e-11. In Rust: `ooura_sin(|x: f64| 1.0 / x, 1.0, &Options::default())?`.  
**How it fits:** Use [ooura_cos](#ooura_cos) for the cosine, [filon_sin](#filon_sin) for a finite range, and [qagi](#qagi) when there is no wave.  
**Sources:** A Double Exponential Formula for the Fourier Transforms (complete). Method: [docs/methods/ooura.md#ooura_sin](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/ooura.md#ooura_sin).

### ooura_cos
**In plain words:** Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number above zero, and it must fade away for large `x`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite and above zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** `omega` is not finite or not above zero, an option is not valid, or `f` returns NaN or infinity.  
**Method:** It changes the variable with the double exponential map of Ooura and adds with a trapezoid sum.  
**More detail:** It works like [ooura_sin](#ooura_sin), with nodes half a step further. For example, `f(x) = 1 / (1 + x * x)` with `omega = 1` gives pi / (2 e). In Rust: `ooura_cos(|x: f64| 1.0 / (1.0 + x * x), 1.0, &Options::default())?`.  
**How it fits:** Use [ooura_sin](#ooura_sin) for the sine, and [filon_cos](#filon_cos) for a finite range.  
**Sources:** A Double Exponential Formula for the Fourier Transforms (complete). Method: [docs/methods/ooura.md#ooura_cos](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/ooura.md#ooura_cos).

### filon_sin
**In plain words:** Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number that is tried.
- `a`, `b`: the ends of the range. They must be finite. If `a` is above `b`, the result is the negative of the area from `b` to `a`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite. Zero is allowed.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** a limit or `omega` is not finite, an option is not valid, or `f` returns NaN or infinity.  
**Method:** It replaces `f` on each small piece by a degree 4 polynomial and integrates the polynomial times the wave exactly.  
**More detail:** Each piece uses five values of `f`. A piece is split in two when the whole piece and its two halves disagree. It is exact (to rounding) when `f` is a polynomial of degree 4 or less. For example, `f(x) = x` on 0 to 1 with `omega = 10` gives `sin(10) / 100 - cos(10) / 10`. In Rust: `filon_sin(|x: f64| x, 0.0, 1.0, 10.0, &Options::default())?`.  
**How it fits:** Use [filon_cos](#filon_cos) for the cosine, [ooura_sin](#ooura_sin) when the range has no end, and [qags](#qags) when there is no wave.  
**Sources:** none (not complete: differs from the source: the task text gives the classical Filon rule (a parabola on each pair of strips, factors alpha, beta, gamma of theta = omega h), but the code uses degree 4 interpolation at five Chebyshev-Lobatto nodes per panel with moments of x^k sin and x^k cos; derivation of the panel rule and of the moments is not written in full). Method: [docs/methods/filon.md#filon_sin](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/filon.md#filon_sin).

### filon_cos
**In plain words:** Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number that is tried.
- `a`, `b`: the ends of the range. They must be finite. If `a` is above `b`, the result is the negative of the area from `b` to `a`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite. Zero is allowed.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** a limit or `omega` is not finite, an option is not valid, or `f` returns NaN or infinity.  
**Method:** It replaces `f` on each small piece by a degree 4 polynomial and integrates the polynomial times the wave exactly.  
**More detail:** It works like [filon_sin](#filon_sin). For example, `f(x) = 1` on 0 to 1 with `omega = 100` gives `sin(100) / 100`. In Rust: `filon_cos(|_| 1.0_f64, 0.0, 1.0, 100.0, &Options::default())?`.  
**How it fits:** Use [filon_sin](#filon_sin) for the sine, and [ooura_cos](#ooura_cos) when the range has no end.  
**Sources:** none (not complete: differs from the source: the task text gives the classical Filon rule (a parabola on each pair of strips, factors alpha, beta, gamma of theta = omega h), but the code uses degree 4 interpolation at five Chebyshev-Lobatto nodes per panel with moments of x^k sin and x^k cos; derivation of the panel rule and of the moments is not written in full). Method: [docs/methods/filon.md#filon_cos](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/filon.md#filon_cos).

## Integrals with a pole on the path (principal value)

Functions for an integral of `f(x) / (x - c)` where the pole `c` lies inside the range. The integral is taken as the Cauchy principal value. They live in the module `principal_value`. You give `f` without the factor `1 / (x - c)`. They have no `_u` variant: a first-order rule needs the derivative of `f`. Languages: Rust, the C library, C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, Go, Ada, and WebAssembly and JavaScript have them. Go and Ada have native ports of the Rust code (`CauchyPV` and `CauchyPVInfinite` in Go; `Cauchy_Pv` and `Cauchy_Pv_Infinite` in Ada); WebAssembly and JavaScript have `cauchyPv` and `cauchyPvInfinite` in `quad.f64` and `quad.f32`. R and Fortran have the `double` form only. COBOL and Excel do not, because they cannot give a callback.

### cauchy_pv
**In plain words:** Adds up the area under `f(x) / (x - c)` from `a` to `b` when the curve goes to infinity at `c` and the two sides cancel (the principal value). It is in the module `principal_value`.  
**Inputs:**
- `f`: the function without the factor `1 / (x - c)`. It must be finite near `c`.
- `a`, `b`: the ends of the range, finite, with `a` below `b`.
- `c`: the pole, finite. If it is outside the range, the result is an ordinary integral. It must not be equal to `a` or `b`.
- `options`: the accuracy you want. The workspace is yours and holds the pieces.

**Result:** An `Integral` with the value, an error estimate (it includes the rounding-noise level near `c`), the number of calls of `f`, and a `Status`. The units are the units of `f` times the units of `x`.  
**It fails when:** an option is not valid, a limit or `c` is not finite, `a` is not below `b`, `c` equals `a` or `b`, or `f` returns NaN or infinity.  
**Method:** The part within the distance `d` of `c` (`d` is the nearer end) is the integral from 0 to `d` of `(f(c + t) - f(c - t)) / t`. The rest is an ordinary integral. Both use [qags](#qags).  
**More detail:** For example, `f(x) = 1` on 0 to 1 with `c = 0.25` gives `ln(3)`. In Rust: `cauchy_pv(|_| 1.0_f64, 0.0, 1.0, 0.25, &Options::default(), &mut Workspace::<_, 50>::new())?`. In Go: `quad.CauchyPV(func(float64) float64 { return 1 }, 0, 1, 0.25, quad.DefaultOptions[float64](), work)`. In Ada: `Cauchy_Pv (One'Access, 0.0, 1.0, 0.25, Types.Default_Options)`. In JavaScript: `quad.f64.cauchyPv(() => 1, 0, 1, 0.25)`. Each page of a language has an example whose output the gate checks.  
**How it fits:** Use [cauchy_pv_infinite](#cauchy_pv_infinite) for the whole line, and [qags](#qags) when there is no pole.  
**Sources:** QUADPACK: A Subroutine Package for Automatic Integration (complete). Method: [docs/methods/principal_value.md#cauchy_pv](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/principal_value.md#cauchy_pv).

### cauchy_pv_infinite
**In plain words:** Adds up the area under `f(x) / (x - c)` over the whole line as a principal value. It is in the module `principal_value`.  
**Inputs:**
- `f`: the function without the factor `1 / (x - c)`. It must be finite near `c` and `f(x) / x` must fall fast enough.
- `c`: the pole, finite.
- `options`: the accuracy you want. The workspace is yours.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** an option is not valid, `c` is not finite, or `f` returns NaN or infinity.  
**Method:** It integrates `(f(c + t) - f(c - t)) / t` from 0 to infinity with [qagi](#qagi).  
**More detail:** For example, `f(x) = 1 / (1 + x^2)` with `c = 0.5` gives `-pi * 0.5 / 1.25` (the Hilbert transform). In Rust: `cauchy_pv_infinite(|x: f64| 1.0 / (1.0 + x * x), 0.5, &Options::default(), &mut Workspace::<_, 50>::new())?`. In Go: `quad.CauchyPVInfinite(f, 0.5, opts, work)`. In Ada: `Cauchy_Pv_Infinite (F'Access, 0.5, Opts)`. In JavaScript: `quad.f64.cauchyPvInfinite(f, 0.5)`.  
**How it fits:** Use [cauchy_pv](#cauchy_pv) for a finite range.  
**Sources:** none (complete). Method: [docs/methods/principal_value.md#cauchy_pv_infinite](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/principal_value.md#cauchy_pv_infinite).

## Integrals in 2 or more dimensions

Functions for an integral over a box, over a region whose limits depend on the outer variables, or over a triangle or a tetrahedron. They live in the module `cubature`. A box of 2 to 8 dimensions is the job of [cubature](#cubature). Above 6 dimensions, or for a rough function, a quasi-Monte Carlo library (`qmc`) is the better choice. The functions with no `_u` variant have no first-order rule that is useful here, because the closures give values only. `cubature` is in Rust, Go, Ada (`Generic_Cubature`), R and JavaScript (WebAssembly, `quad.f64.cubature`). The four triangle and tetrahedron functions are in Rust, Ada (`Generic_Simplex`), R and JavaScript. Perl and Fortran have `cubature` and the four triangle and tetrahedron functions too (Fortran: `quad_cubature` and so on, with the `double` form only). The other functions of this section are not available in WebAssembly yet, and the Excel add-in cannot offer it, because a cell range holds no function.

### cubature
**In plain words:** Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest.  
**Inputs:**
- `f`: the function. It takes the point as a slice and must be finite at every point that is tried.
- `lower`, `upper`: the corners of the box. A limit may be infinite; the range is then mapped to a finite one.
- `options`: the accuracy you want.
- `boxes`: memory for the list of boxes. It gives the largest number of boxes.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** the lengths of `lower` and `upper` differ or are not 2 to 8, a limit is NaN, `boxes` is empty, an option is not valid, or `f` returns NaN or infinity. A full `boxes` or the evaluation limit gives the best value with a `Status` other than `Converged`.  
**Method:** It applies a rule of degree 7 and a rule of degree 5 on each box and splits the box with the largest difference.  
**More detail:** Each box takes 2^n + 2 n^2 + 2 n + 1 calls (17 for n = 2, 401 for n = 8). The rule is exact for every polynomial of total degree 7 or less. The box is split along the axis with the largest fourth difference. For example, `exp(x + y)` on the unit square gives `(e - 1)^2` with an error below 1e-8. In Rust: `cubature(|x: &[f64]| (x[0] + x[1]).exp(), &[0.0, 0.0], &[1.0, 1.0], &Options::default(), &mut boxes)?`.  
**How it fits:** Use [genz_malik_box](#genz_malik_box) for one rule application, [nested2](#nested2) when the limits depend on the outer variable, and [qag](#qag) in one dimension.  
**Sources:** Adaptive rule of degree 7 and 5 for a box (cited by name in the specs) (complete). Method: [docs/methods/cubature.md#cubature](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#cubature).

### genz_malik_rule
**In plain words:** Gives the points and weights of the rule that [cubature](#cubature) uses, for one number of dimensions.  
**Inputs:**
- `n`: the number of dimensions, 2 to 8.

**Result:** A `GenzMalikRule` with the squared radii and the weights.  
**It fails when:** `n` is below 2 or above 8.  
**Method:** It solves the moment equations of the monomials up to degree 6 for the weights.  
**More detail:** The squared radii are 9/70, 9/10 and 9/19. For example, in Rust: `genz_malik_rule::<f64>(3)?`.  
**How it fits:** Use it to check the rule. [cubature](#cubature) calls it.  
**Sources:** Adaptive rule of degree 7 and 5 for a box (cited by name in the specs) (complete). Method: [docs/methods/cubature.md#genz_malik_rule](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#genz_malik_rule).

### genz_malik_box
**In plain words:** Applies the rule of degree 7 and 5 once on a box and tells how far off the value may be.  
**Inputs:**
- `f`: the function. It takes the point as a slice.
- `lower`, `upper`: the finite corners of the box, 2 to 8 numbers each.

**Result:** A `BoxEstimate` with the value, an error estimate, the axis with the largest fourth difference and the number of calls.  
**It fails when:** the lengths differ or are not 2 to 8, a limit is not finite, or `f` returns NaN or infinity.  
**Method:** It uses the centre, 4 n points on the axes, 2 n (n - 1) points on the diagonals of the planes and the 2^n corners.  
**More detail:** The value is exact for every polynomial of total degree 7 or less. For example, `x * y` on 0 to 1 and 0 to 2 gives 1 with 17 calls. In Rust: `genz_malik_box(|x: &[f64]| x[0] * x[1], &[0.0, 0.0], &[1.0, 2.0])?`.  
**How it fits:** Use [cubature](#cubature) when you need the error to meet a tolerance.  
**Sources:** Adaptive rule of degree 7 and 5 for a box (cited by name in the specs) (complete). Method: [docs/methods/cubature.md#genz_malik_box](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#genz_malik_box).

### nested2
**In plain words:** Adds up `f(x, y)` for `x` between two numbers and `y` between two limits that are functions of `x`.  
**Inputs:**
- `f`: the function of `x` and `y`.
- `a`, `b`: the finite ends of the `x` range.
- `lower`, `upper`: the limits of `y` as functions of `x`.
- `options`: the accuracy you want.
- `outer`, `inner`: memory for the two integrations.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** a limit is not finite, an option is not valid, or `f` returns NaN or infinity.  
**Method:** It integrates over `y` for each `x` that the outer integration tries, with the 21 point Gauss-Kronrod rule.  
**More detail:** The inner tolerance is a tenth of the outer one. The evaluation limit applies to each one-dimensional integration, not to the total. For example, `f = 1` with `y` from 0 to `x` and `x` from 0 to 1 gives 1/2. In Rust: `nested2(|x, y| x * y, 0.0, 1.0, |_| 0.0, |x| x, &Options::default(), &mut outer, &mut inner)?`.  
**How it fits:** Use [nested3](#nested3) for 3 variables and [cubature](#cubature) for a box.  
**Sources:** none (complete). Method: [docs/methods/cubature.md#nested2](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#nested2).

### nested3
**In plain words:** Adds up `f(x, y, z)` where `y` and `z` have limits that depend on the outer variables.  
**Inputs:**
- `f`: the function of `x`, `y` and `z`.
- `a`, `b`: the finite ends of the `x` range.
- `ylo`, `yhi`: the limits of `y` as functions of `x`.
- `zlo`, `zhi`: the limits of `z` as functions of `x` and `y`.
- `options`: the accuracy you want.
- `outer`, `middle`, `inner`: memory for the three integrations.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** a limit is not finite, an option is not valid, or `f` returns NaN or infinity.  
**Method:** It nests three integrations with the 21 point Gauss-Kronrod rule.  
**More detail:** The cost is the product of the three one-dimensional costs. For example, `f = 1` with `0 <= z <= y <= x <= 1` gives 1/6. In Rust: `nested3(|x, y, z| x + y * z, 0.0, 1.0, |_| 0.0, |x| x, |_, _| 0.0, |_, y| y, &options, &mut w1, &mut w2, &mut w3)?`.  
**How it fits:** Use [nested2](#nested2) for 2 variables.  
**Sources:** none (complete). Method: [docs/methods/cubature.md#nested3](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#nested3).

### triangle_sym2
**In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 3 corners, each as `[x, y]`.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, or `f` returns NaN or infinity.  
**Method:** It uses the middle of each edge with equal weights.  
**More detail:** It is exact for every polynomial of total degree 2 or less and takes 3 calls. For example, `x * y` on the unit triangle gives 1/24.  
**How it fits:** Use [triangle_gauss](#triangle_gauss) for a higher degree.  
**Sources:** none (complete). Method: [docs/methods/cubature.md#triangle_sym2](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#triangle_sym2).

### tetrahedron_sym2
**In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 4 corners, each as `[x, y, z]`.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, or `f` returns NaN or infinity.  
**Method:** It uses four points with equal weights; each has the barycentric coordinates (1 - 3 s, s, s, s) with s = (5 - sqrt 5) / 20.  
**More detail:** It is exact for every polynomial of total degree 2 or less and takes 4 calls. For example, `x + y + z` on the unit tetrahedron gives 1/8.  
**How it fits:** Use [tetrahedron_gauss](#tetrahedron_gauss) for a higher degree.  
**Sources:** none (complete). Method: [docs/methods/cubature.md#tetrahedron_sym2](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#tetrahedron_sym2).

### triangle_gauss
**In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 3 corners, each as `[x, y]`.
- `order`: the number of points in each direction. It must be an order that [gauss_legendre](#gauss_legendre) has.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, `order` has no table, or `f` returns NaN or infinity.  
**Method:** It collapses one side of the unit square or cube to a point and multiplies by the factor of the map.  
**More detail:** It is exact for every polynomial of total degree 2 * order - 2 or less. For example, `x * x * y` on the unit triangle with order 3 gives 1/60.  
**How it fits:** Use [triangle_sym2](#triangle_sym2) for 3 calls.  
**Sources:** none (complete). Method: [docs/methods/cubature.md#triangle_gauss](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#triangle_gauss).

### tetrahedron_gauss
**In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 4 corners, each as `[x, y, z]`.
- `order`: the number of points in each direction. It must be an order that [gauss_legendre](#gauss_legendre) has.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, `order` has no table, or `f` returns NaN or infinity.  
**Method:** It collapses one side of the unit square or cube to a point and multiplies by the factor of the map.  
**More detail:** It is exact for every polynomial of total degree 2 * order - 3 or less. For example, `x * y * z` on the unit tetrahedron with order 3 gives 1/720.  
**How it fits:** Use [tetrahedron_sym2](#tetrahedron_sym2) for 4 calls.  
**Sources:** none (complete). Method: [docs/methods/cubature.md#tetrahedron_gauss](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/cubature.md#tetrahedron_gauss).

## Measured data

Functions for a list of measured values, when you have no function.
For an area with its uncertainty, see the [guide for numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).


![A hump-shaped curve sampled at five points, with four straight-topped strips under the lines between the points](../images/trapezoid-strips.svg)

The trapezoid rule adds up strips like these.

### trapezoid
**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values, in the units of the horizontal axis. It must be finite.

**Result:** The area as one number.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.  
**Method:** It joins the values with straight lines and adds the areas of the strips.  
**More detail:** The area under each pair of neighbouring values is a strip with a straight top. The strip has the area `dx * (y[i] + y[i+1]) / 2`. The method is the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule). It is exact for data on a straight line. It has no error estimate, and rounding in your own `y` values adds error. A single value gives zero, and a negative or zero `dx` is allowed.  
**How it fits:** Use [trapezoid_x](#trapezoid_x) when the distances differ. Use [simpson](#simpson) when the data is smooth and you want a better rule.  
**Sources:** scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/sampled.md#trapezoid](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/sampled.md#trapezoid).

### trapezoid_x
**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.  
**Inputs:**
- `x`: the position of each value. It must be finite. The order is used as given.
- `y`: the measured values. There must be as many as in `x`, and at least one. Each must be finite.

**Result:** The area as one number.  
**It fails when:** A list is empty, the two lists have different lengths, or a value is not finite.  
**Method:** It joins the values with straight lines and adds the areas of the strips.  
**More detail:** It sums `(x[i+1] - x[i]) * (y[i] + y[i+1]) / 2` over all strips. This is the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule) for values at uneven positions. It does not sort `x`. A repeated position gives a strip of width zero. A falling position gives a signed (negative) piece. A single pair gives zero.  
**How it fits:** Use [trapezoid](#trapezoid) when the values are the same distance apart, so you need not store `x`. Use [simpson](#simpson) for a higher-order rule on equal spacing.  
**Sources:** scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/sampled.md#trapezoid_x](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/sampled.md#trapezoid_x).

### simpson
**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values. It must be finite.

**Result:** The area as one number. When the number of intervals is even and at least 4, it uses Simpson's rule. For other counts it uses the rule that the code documents.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.  
**Method:** It fits a parabola through each group of three values and adds the areas.  
**More detail:** The method is [Simpson's rule](https://en.wikipedia.org/wiki/Simpson%27s_rule): a parabola through each group of three values. With an odd number of values, it adds `dx / 3 * (y[i] + 4 * y[i+1] + y[i+2])` for each pair of intervals. This is exact for a cubic, if the values are exact. With an even number of 4 or more, it applies this to the first `n - 1` values and adds an end correction, the one that scipy 1.16.3 uses. Two values use the trapezoid rule and one value gives zero. For example, the values `0, 1, 4` with `dx = 1` give 8/3.  
**How it fits:** Use [trapezoid](#trapezoid) for the simpler rule on equal spacing, or [trapezoid_x](#trapezoid_x) when the distances differ.  
**Sources:** Simpson's Rule Cumulative Integration with MS Excel and Irregularly-spaced Data, scipy 1.16.3 (BSD-3-Clause): scipy.integrate.quad, tanhsinh, trapezoid, simpson (scipy/integrate/_quadrature.py) (complete). Method: [docs/methods/sampled.md#simpson](https://github.com/ricemath/ricemath-quad/blob/main/docs/methods/sampled.md#simpson).

## Sampled data: weights, running integrals and uncertainty

These functions are in the module `ricemath_quad::sampled`. The caller gives every output slice. Positions `x` must be finite and rise strictly; every function fails with `InvalidInput` for a bad list, a wrong length or a negative uncertainty. The units are in the README.

### sampled::weights_trapezoid_x
**In plain words:** Gives the weight of each measured value in the trapezoid area, so that the area is the sum of weight times value. Use it to reuse the weights for many value lists or for uncertainty.  
**Result:** The weights in `out`, the same length as `x`.  
**Example:** `weights_trapezoid_x(&[0.0, 1.0, 3.0], &mut w)` gives `[0.5, 1.5, 1.0]`.

### sampled::cumulative_trapezoid_x
**In plain words:** Gives the running area under measured values at uneven positions. Use it to see how much has built up at each reading, such as energy so far.  
**Result:** `out[0]` is zero; `out[i]` is the area from `x[0]` to `x[i]`.  
**Example:** `cumulative_trapezoid_x(&[0.0, 1.0, 3.0], &[1.0, 2.0, 4.0], &mut out)` gives `[0.0, 1.5, 7.5]`.

### sampled::cumulative_trapezoid
**In plain words:** Gives the running area under measured values that are the same distance apart. Use it for readings taken every second, to see the total so far.  
**Result:** `out[0]` is zero; `out[i] = out[i-1] + dx (y[i-1] + y[i]) / 2`.  
**Example:** `cumulative_trapezoid(&[0.0, 1.0, 2.0], 1.0, &mut out)` gives `[0.0, 0.5, 2.0]`.

### sampled::weights_simpson_x
**In plain words:** Gives the weight of each measured value in Simpson's rule for uneven positions. Use it to reuse the weights or to find the uncertainty of the area.  
**Result:** The weights in `out`. Pairs of strips use a parabola; an odd last strip uses the parabola through the last three points.  
**Example:** `weights_simpson_x(&[0.0, 1.0, 3.0], &mut w)` gives `[0.0, 2.25, 0.75]`.

### sampled::simpson_x
**In plain words:** Adds up the area under measured values at uneven positions with a rule that follows curves. Use it when the data is smooth and the readings are not evenly spaced.  
**Result:** The area. It is exact for a parabola.  
**Example:** `simpson_x(&[0.0, 1.0, 3.0], &[0.0, 1.0, 9.0])` gives `9.0`; the trapezoid rule gives `10.5`.

### sampled::cumulative_simpson_x
**In plain words:** Gives the running area under measured values at uneven positions with a rule that follows curves. Use it to see the total so far when the data is smooth.  
**Result:** `out[0]` is zero. Strip `i >= 1` uses the parabola through points `i-1`, `i` and `i+1`; the first strip uses the first three points.  
**Example:** `cumulative_simpson_x(&[0.0, 1.0, 3.0], &[0.0, 1.0, 9.0], &mut out)` gives about `[0.0, 0.3333, 9.0]`.

### sampled::weights_between
**In plain words:** Gives the weights for the area between two positions that need not be measured positions. Use it to integrate over a part of the data, such as a time window.  
**Result:** The weights in `out`; a cut point shares its weight between its two neighbours. It needs `x[0] <= a < b <= x[n-1]`.  
**Example:** `weights_between(&[0.0, 1.0, 3.0], 0.5, 2.0, &mut w)` gives `[0.125, 1.125, 0.25]`.

### sampled::trapezoid_x_u
**In plain words:** Gives the trapezoid area and its uncertainty when each measured value has an independent uncertainty. Use it to report a result with its error.  
**Result:** `(area, u)` with `u = sqrt(sum w_i^2 u_i^2)`.  
**Example:** `trapezoid_x_u(&[0.0, 1.0, 3.0], &[1.0, 2.0, 4.0], &[0.1; 3])` gives `(7.5, 0.187083)`.

### sampled::simpson_x_u
**In plain words:** Gives the Simpson area at uneven positions and its uncertainty for independent value uncertainties. Use it for smooth data when you must report the error.  
**Result:** `(area, u)`. The caller gives `work`, a slice as long as `x`, for the weights.  
**Example:** `simpson_x_u(&[0.0, 1.0, 3.0], &[0.0, 1.0, 9.0], &[0.1; 3], &mut work)` gives `(9.0, 0.237171)`.

### sampled::integral_u_cov
**In plain words:** Gives an area and its uncertainty when the errors of the measured values are linked. Use it when you know the covariance matrix of the values.  
**Result:** `(sum w y, sqrt(w' V w))`; the matrix has `n * n` values, row by row.  
**Example:** `integral_u_cov(&[0.5, 0.5], &[1.0, 3.0], &[1.0; 4])` gives `(2.0, 1.0)`.

### sampled::integral_u_with_common
**In plain words:** Gives an area and its uncertainty when each value has its own error and all values share one more error. Use it for a common calibration error.  
**Result:** `(sum w y, sqrt(sum w_i^2 u_i^2 + (u_common sum w_i)^2))`.  
**Example:** `integral_u_with_common(&[0.5, 0.5], &[1.0, 3.0], &[0.0; 2], 0.1)` gives `(2.0, 0.1)`.

### sampled::trapezoid_xy_u
**In plain words:** Gives the trapezoid area and its uncertainty when both the positions and the values are uncertain. Use it when the clock or the scale also has an error.  
**Result:** `(area, u)` with independent errors in `x` and `y`.  
**Example:** `trapezoid_xy_u(&[0.0, 1.0], &[0.1, 0.1], &[1.0, 1.0], &[0.0; 2])` gives `(1.0, 0.141421)`.

### sampled::peak_area_with_baseline
**In plain words:** Gives the area of a peak above a straight baseline, with its uncertainty. Use it for a peak in a chromatogram or a spectrum.  
**Result:** `(area, u)`. The baseline joins the mean point of `n_base` samples that end at `i_start` and the mean point of `n_base` samples that start at `i_end`.  
**Example:** with `y = [1, 1, 3, 1, 1]` at `x = 0..4`, `peak_area_with_baseline(&x, &y, &[0.1; 5], 1, 3, 1)` gives `(2.0, 0.122474)`.

## Sampled data in the other languages

Perl and Fortran have all 13 functions above too, each with a single precision twin (`_f32`). Their names are the Rust names (Perl) and the Rust names with the prefix `quad_` (Fortran), for example `cumulative_simpson_x` and `quad_cumulative_simpson_x`. Fortran gives a result list or a record `rm_quad_uncertain`; Perl gives an array reference or a hash reference.

Go, Ada, WebAssembly with JavaScript, and the Excel add-in have all 13 functions above now. Each has the plain call first: give the lists, get the result. A result with a value and an uncertainty is a struct in Go (`Uncertain`), a record in Ada (`Uncertain_Result`), an object `{ value, uncertainty }` in JavaScript, and one row of two cells in Excel. The Excel functions that give a list return one column of cells. Go, Ada and Excel offer every function; no function is left out. The language pages have the inputs, units, errors and a checked example: [Go](../go.md#sampled-data-with-uncertainty), [Ada](../ada.md#sampled-data-with-uncertainty), [WebAssembly and JavaScript](../wasm.md#sampled-data-with-uncertainty), [Excel](../excel.md#functions).

| Rust | Go | Ada | JavaScript | Excel |
|---|---|---|---|---|
| `weights_trapezoid_x` | `WeightsTrapezoidX` | `Weights_Trapezoid_X` | `weightsTrapezoidX` | `QUAD.WEIGHTS_TRAPEZOID_X` |
| `cumulative_trapezoid_x` | `CumulativeTrapezoidX` | `Cumulative_Trapezoid_X` | `cumulativeTrapezoidX` | `QUAD.CUMULATIVE_TRAPEZOID_X` |
| `cumulative_trapezoid` | `CumulativeTrapezoid` | `Cumulative_Trapezoid` | `cumulativeTrapezoid` | `QUAD.CUMULATIVE_TRAPEZOID` |
| `weights_simpson_x` | `WeightsSimpsonX` | `Weights_Simpson_X` | `weightsSimpsonX` | `QUAD.WEIGHTS_SIMPSON_X` |
| `simpson_x` | `SimpsonX` | `Simpson_X` | `simpsonX` | `QUAD.SIMPSON_X` |
| `cumulative_simpson_x` | `CumulativeSimpsonX` | `Cumulative_Simpson_X` | `cumulativeSimpsonX` | `QUAD.CUMULATIVE_SIMPSON_X` |
| `weights_between` | `WeightsBetween` | `Weights_Between` | `weightsBetween` | `QUAD.WEIGHTS_BETWEEN` |
| `trapezoid_x_u` | `TrapezoidXU` | `Trapezoid_X_U` | `trapezoidXU` | `QUAD.TRAPEZOID_X_U` |
| `simpson_x_u` | `SimpsonXU` | `Simpson_X_U` | `simpsonXU` | `QUAD.SIMPSON_X_U` |
| `integral_u_cov` | `IntegralUCov` | `Integral_U_Cov` | `integralUCov` | `QUAD.INTEGRAL_U_COV` |
| `integral_u_with_common` | `IntegralUWithCommon` | `Integral_U_With_Common` | `integralUWithCommon` | `QUAD.INTEGRAL_U_WITH_COMMON` |
| `trapezoid_xy_u` | `TrapezoidXYU` | `Trapezoid_XY_U` | `trapezoidXyU` | `QUAD.TRAPEZOID_XY_U` |
| `peak_area_with_baseline` | `PeakAreaWithBaseline` | `Peak_Area_With_Baseline` | `peakAreaWithBaseline` | `QUAD.PEAK_AREA_WITH_BASELINE` |

MATLAB and Octave have all 13 functions as `ricemath.quad.<name>` with the Rust name, for example `ricemath.quad.weights_trapezoid_x`. A result with an uncertainty is a struct with the fields `value` and `uncertainty`. A list result is a column vector. The Excel XLL (the native add-in file, see [its page](../excel-xll.md)) has all 13 functions as `QUAD.<NAME>`. A result with an uncertainty is one row of three cells: `value`, `std_dev` and `note`. A list result is one column of cells. COBOL can call 10 of them (`simpson_x`, `weights_trapezoid_x`, `weights_simpson_x`, `cumulative_trapezoid_x`, `cumulative_simpson_x`, `trapezoid_x_u`, `simpson_x_u`, `integral_u_cov`, `trapezoid_xy_u` and `peak_area_with_baseline`, with the groups `RMQ-UNCERTAIN` and `RMQ-UNCERTAIN-F32`). It cannot call `weights_between`, `cumulative_trapezoid` and `integral_u_with_common`, because GnuCOBOL cannot pass a `double` BY VALUE; the [COBOL page](../../cobol/README.md) says so for each function.

## Sequences and settings

Helpers for series of numbers and for the accuracy settings.

### EpsilonTable::push

**In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.  
**Inputs:**
- `value`: the next term of the series. It is a number of type `f32` or `f64`.

**Result:** An `Extrapolation` with the best guess of the limit and an error estimate. An error of the largest number means unknown.  
**It fails when:** It does not fail. It returns a result for each term.  
**Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms so far.  
**More detail:** Many series approach their limit slowly. The Wynn epsilon algorithm (QUADPACK `dqelg`) finds a pattern in the last terms and guesses where the series is going. It is a form of [series acceleration](https://en.wikipedia.org/wiki/Series_acceleration). The table holds at most 50 elements, and the first two calls return an error of the largest number, which means unknown. For example, the terms 1.5, 1.25 and 1.125 give a guess of 1.0. Do not also call `append` with the same term.  
**How it fits:** [qags](#qags) feeds this table with the partial sums of an integral. [romberg](#romberg) uses a different method, Richardson extrapolation, for trapezoid sums.

### Options::validate

**In plain words:** Checks the accuracy settings before you use them. Use it when you build settings from user input.  
**Inputs:**
- `epsabs`: the absolute tolerance, in the units of the integral. Finite and at least 0.
- `epsrel`: the relative tolerance, with no unit. Finite and at least 0.
- `max_evaluations`: the most calls of `f`. At least 1.

**Result:** Nothing when the settings are valid.  
**It fails when:** A tolerance is negative or not finite, `max_evaluations` is 0, or `epsabs` is 0 and `epsrel` is below the lowest value that the number type allows.  
**Method:** It compares each field with its range.  
**More detail:** The defaults for `f64` are `epsabs = epsrel = 1.49e-8` and `max_evaluations = 100000`. For `f32`, the tolerances are `3.45e-4`. A relative-only tolerance (`epsabs` is 0) must not be below `max(50 * EPSILON, 0.5e-28)` for the number type, because the roundoff of the type would stop the answer from ever meeting it. Do not ask `f32` for the precision of `f64`. Every integration function calls this check itself, so you need it only to report a bad setting early.  
**How it fits:** Call it after you change `Options` fields from user input. [Options::tolerance](#optionstolerance) uses valid settings to give the goal for the error estimate.

### Options::tolerance

**In plain words:** Tells you the largest error that the settings accept for a given value. Use it to compare an error estimate with the goal.  
**Inputs:**
- `v`: the value of the integral. It must be finite. It has the units of the integral.

**Result:** The tolerance `max(epsabs, epsrel * |v|)`.  
**It fails when:** It does not fail. It does not check the settings.  
**Method:** It takes the larger of the absolute and the scaled relative tolerance.  
**More detail:** A routine stops with `Converged` when its error estimate is at most this number. Here `max(epsabs, epsrel * |v|)` means: the absolute tolerance, or the relative tolerance times the size of the value, whichever is larger. This is the rule of QUADPACK. For the defaults and `v = -2.0`, the result is `2.0 * epsrel`. Near `v = 0` the relative part is tiny, so keep `epsabs` above 0 there.  
**How it fits:** Use it with the `abserr` of a result to see how close the result is to the goal. [Options::validate](#optionsvalidate) checks the fields first.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

