# ricemath-quad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

## Words to know

- **Integral**: the area under a curve between two points.
- **Integrand**: the function whose area you want.
- **Interval**: the range between two ends, `a` and `b`.
- **Tolerance**: the error that you accept. A smaller tolerance gives a better answer and needs more work.
- **Absolute tolerance** (`epsabs`): the error that you accept, in the units of the integral.
- **Relative tolerance** (`epsrel`): the error that you accept as a part of the answer. It has no unit.
- **Error estimate**: the number that the library gives to say how far the answer may be from the true value.
- **Status**: a word that says why the routine stopped. `Converged` means the answer meets your tolerance. Other words are `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent` and `EvaluationLimit`.
- **Adaptive**: a method that spends more work where the curve is hard.
- **Workspace**: a block of memory that you own. The adaptive routines keep their steps in it.
- **QUADPACK**: a well-known set of integration routines. This library follows its methods.
- **Extrapolation**: a way to guess the limit of a series of numbers from its first terms.
- **Gauss-Kronrod pair**: two rules on the same points. The gap between them gives the error estimate.
- **Double exponential method**: a method that changes the variable so that the ends of the range matter very little.
- **Singularity**: a point where the curve blows up or has a sharp corner.
- **Sampled data**: a list of measured values instead of a function.

## Integrate a function

Functions that find the area under a curve on a closed interval.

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
### tanh_sinh
**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.
### romberg
**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`. It uses at most 20 levels.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.
### adaptive_simpson
**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.  
**Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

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
### gauss_kronrod
**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `pair`: the rule size, `Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51` or `Gk61`.

**Result:** A `RuleEstimate` with the value, an error estimate, and two more sums that QUADPACK names `resabs` and `resasc`.  
**It fails when:** A limit is not finite, or `f` returns NaN or infinity.  
**Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

## Infinite intervals

Functions for curves that go on for ever on one side or on both sides.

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
### exp_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.  
**Inputs:**
- `f`: the function to add up. It must stay finite far out.
- `a`, `b`: the two ends. Exactly one must be infinite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity.  
**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.
### sinh_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.  
**Inputs:**
- `f`: the function to add up. It must be finite at every number that is tried, also at zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, or `f` returns NaN or infinity.  
**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

## Measured data

Functions for a list of measured values, when you have no function.

### trapezoid
**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values, in the units of the horizontal axis. It must be finite.

**Result:** The area as one number.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.  
**Method:** It joins the values with straight lines and adds the areas of the strips.
### trapezoid_x
**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.  
**Inputs:**
- `x`: the position of each value. It must be finite. The order is used as given.
- `y`: the measured values. There must be as many as in `x`, and at least one. Each must be finite.

**Result:** The area as one number.  
**It fails when:** A list is empty, the two lists have different lengths, or a value is not finite.  
**Method:** It joins the values with straight lines and adds the areas of the strips.
### simpson
**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values. It must be finite.

**Result:** The area as one number. When the number of intervals is even and at least 4, it uses Simpson's rule. For other counts it uses the rule that the code documents.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.  
**Method:** It fits a parabola through each group of three values and adds the areas.

## Sequences and settings

Helpers for series of numbers and for the accuracy settings.

### EpsilonTable::push

**In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.  
**Inputs:**
- `value`: the next term of the series. It is a number of type `f32` or `f64`.

**Result:** An `Extrapolation` with the best guess of the limit and an error estimate. An error of the largest number means unknown.  
**It fails when:** It does not fail. It returns a result for each term.  
**Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms so far.
### Options::validate

**In plain words:** Checks the accuracy settings before you use them. Use it when you build settings from user input.  
**Inputs:**
- `epsabs`: the absolute tolerance, in the units of the integral. Finite and at least 0.
- `epsrel`: the relative tolerance, with no unit. Finite and at least 0.
- `max_evaluations`: the most calls of `f`. At least 1.

**Result:** Nothing when the settings are valid.  
**It fails when:** A tolerance is negative or not finite, `max_evaluations` is 0, or `epsabs` is 0 and `epsrel` is below the lowest value that the number type allows.  
**Method:** It compares each field with its range.
### Options::tolerance

**In plain words:** Tells you the largest error that the settings accept for a given value. Use it to compare an error estimate with the goal.  
**Inputs:**
- `v`: the value of the integral. It must be finite. It has the units of the integral.

**Result:** The tolerance `max(epsabs, epsrel * |v|)`.  
**It fails when:** It does not fail. It does not check the settings.  
**Method:** It takes the larger of the absolute and the scaled relative tolerance.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
