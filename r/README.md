# ricemathquad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

This is the package for R users. It finds the integral of an R function or of a list of measured values.

## Install

The package needs the ricemath-quad C library. Get the library from the [releases page](https://github.com/ricemath/ricemath-quad/releases), or build it from the source folder. Then install the package from the `r` folder:

```sh
RICEMATH_QUAD_INCLUDE=/path/to/capi/include RICEMATH_QUAD_LIBDIR=/path/to/library/folder R CMD INSTALL r
```

- R 4.1 or later is required.
- `RICEMATH_QUAD_INCLUDE` is the folder with `ricemath_quad.h`.
- `RICEMATH_QUAD_LIBDIR` is the folder with `libricemath_quad_capi`.
- Load the package with `library(ricemathquad)`.

## Quick start

This program integrates x squared from 0 to 1 with `qags`. It then applies Simpson's rule to five samples with spacing 1.

```r
library(ricemathquad)

result <- qags(function(x) x * x, 0, 1)
cat(sprintf("value: %.12f\n", result$value))
cat(sprintf("converged: %s\n", result$status == "converged"))
cat(sprintf("evaluations: %d\n", as.integer(result$evaluations)))
cat(sprintf("simpson: %.6f\n", simpson(c(1, 4, 9, 16, 25), 1)))
```

```text
value: 0.333333333333
converged: TRUE
evaluations: 21
simpson: 41.333333
```

## Errors

A function stops with an R error when the input is not valid, or when your function `f` stops with an error or returns something that is not one finite number. The error has the class `ricemath_quad_error`. Your R session goes on. Catch it with `tryCatch`. An empty list has no area to calculate, so `trapezoid` fails on it:

```r
library(ricemathquad)

msg <- tryCatch(trapezoid(numeric(0), 1), ricemath_quad_error = function(e) "error caught")
print(msg)
```

```text
[1] "error caught"
```

The message names the kind of the error and, when the library gives one, the argument and the reason. The field `status` of a result tells you if the value is sure: `converged` is good. Other words (for example `subdivision_limit`) mean the value is the best guess, so check `abserr`.

## Functions

Words used below. `X` is the unit of the limits. `Y` is the unit of the function value. An integral has the unit X × Y. Helpers: `default_options()` returns the default accuracy as a list with `epsabs`, `epsrel` and `max_evaluations`. `gauss_legendre_orders()` lists the orders that `gauss_legendre` accepts. `library_version()` gives the version of the C library.

### Integrate a function

#### qag

**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

**Call:** `qag(f, a, b, pair = 21L, limit = 200L, options = default_options())`

**Inputs:** `f` is an R function of one number. `a`, `b`: the ends of the interval, in the units of the input of `f`; finite; reverse order is allowed. `pair`: the rule size, 15, 21, 31, 41, 51 or 61. `limit`: the most parts, 50, 200 or 1000. `options`: the accuracy, a list from `default_options()`.

**Result:** A list with `value`, `abserr` (the error estimate), `evaluations`, `steps` and `status`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### qags

**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

**Call:** `qags(f, a, b, limit = 200L, options = default_options())`

**Inputs:** `f`, `a`, `b`, `limit` and `options` as in `qag`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### qagp

**In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.

**Call:** `qagp(f, a, b, points, limit = 200L, options = default_options())`

**Inputs:** As `qags`, and `points`: numbers inside the interval where the curve is not smooth.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### tanh_sinh

**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

**Call:** `tanh_sinh(f, a, b, options = default_options())`

**Inputs:** `f`, `a`, `b` (finite) and `options` as in `qag`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### romberg

**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

**Call:** `romberg(f, a, b, options = default_options())`

**Inputs:** `f`, `a`, `b` (finite) and `options` as in `qag`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### adaptive_simpson

**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

**Call:** `adaptive_simpson(f, a, b, options = default_options())`

**Inputs:** `f`, `a`, `b` (finite) and `options` as in `qag`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

### Fixed rules

#### gauss_legendre

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

**Call:** `gauss_legendre(f, a, b, n)`

**Inputs:** `f`, `a`, `b` as in `qag`. `n`: the order; see `gauss_legendre_orders()`.

**Result:** One number: the integral, in the unit X × Y.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### gauss_kronrod

**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

**Call:** `gauss_kronrod(f, a, b, pair = 21L)`

**Inputs:** `f`, `a`, `b` and `pair` as in `qag`.

**Result:** A list with `result`, `abserr`, `resabs`, `resasc` and `evaluations`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

### Principal value

#### cauchy_pv

**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on `a` to `b`, where the pole `c` is inside the range. `f` is the curve without the factor `1 / (x - c)`.

**Call:** `cauchy_pv(f, a, b, c, limit = 200L, options = default_options())`

**Inputs:** `f`, `limit` and `options` as in `qag`. `a`, `b`: finite ends with `a < b`. `c`: the pole, finite and not equal to `a` or `b`. Units: the result is in units of `f` times units of `x`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid (for example `c == a`), `f` is not finite at the points that are used, or `f` returns something that is not one number. The function then stops with an error of class `ricemath_quad_error`. An error in `f` stops the call and does not cross the C call.

**Example:**

```r
cauchy_pv(function(x) 1, 0, 1, 0.25)$value  # ln(3) = 1.098612...
```

#### cauchy_pv_infinite

**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on the whole line.

**Call:** `cauchy_pv_infinite(f, c, limit = 200L, options = default_options())`

**Inputs:** as for `cauchy_pv`, with no `a` and `b`.

**Result:** A list as for `qag`.

**It fails when:** as for `cauchy_pv`.

The R package has the `double` functions only. It has no `_f32` twins, because R has no single precision number.

### Infinite intervals

#### qagi

**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

**Call:** `qagi(f, a, b, limit = 200L, options = default_options())`

**Inputs:** `f`, `limit` and `options` as in `qag`. `a`, `b`: the ends; one or both may be `Inf` or `-Inf`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### exp_sinh

**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

**Call:** `exp_sinh(f, a, b, options = default_options())`

**Inputs:** `f` and `options` as in `qag`. One of `a`, `b` is finite and the other is `Inf` or `-Inf`.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### sinh_sinh

**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

**Call:** `sinh_sinh(f, options = default_options())`

**Inputs:** `f` and `options` as in `qag`. The range is the whole line.

**Result:** A list as for `qag`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

### Oscillating integrals

#### ooura_sin

**In plain words:** Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`.

**Call:** `ooura_sin(f, omega, options = default_options())`

**Inputs:** `f`: the function; `omega`: the frequency, finite and above 0; `options`: the accuracy list from `default_options()`.

**Result:** A list with `value`, `abserr`, `evaluations`, `steps` and `status`.

**It fails when:** the input is not valid, a value is NaN or infinite, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### ooura_cos

**In plain words:** Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`.

**Call:** `ooura_cos(f, omega, options = default_options())`

**Inputs:** `f`: the function; `omega`: the frequency, finite and above 0; `options`: the accuracy list from `default_options()`.

**Result:** A list with `value`, `abserr`, `evaluations`, `steps` and `status`.

**It fails when:** the input is not valid, a value is NaN or infinite, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### filon_sin

**In plain words:** Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points.

**Call:** `filon_sin(f, a, b, omega, options = default_options())`

**Inputs:** `f`: the function; `a` and `b`: the limits; `omega`: the frequency; `options`: the accuracy list from `default_options()`.

**Result:** A list with `value`, `abserr`, `evaluations`, `steps` and `status`.

**It fails when:** the input is not valid, a value is NaN or infinite, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### filon_cos

**In plain words:** Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`.

**Call:** `filon_cos(f, a, b, omega, options = default_options())`

**Inputs:** `f`: the function; `a` and `b`: the limits; `omega`: the frequency; `options`: the accuracy list from `default_options()`.

**Result:** A list with `value`, `abserr`, `evaluations`, `steps` and `status`.

**It fails when:** the input is not valid, a value is NaN or infinite, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

### Several variables

#### cubature

**In plain words:** Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest.

**Call:** `cubature(f, lower, upper, limit = 50L, options = default_options())`

**Inputs:** `f`: a function that gets one numeric vector with one number per variable; `lower` and `upper`: the corners of the box, 2 to 8 numbers each and the same length; `limit`: 25, 50 or 100 boxes; `options`: the accuracy list from `default_options()`.

**Result:** A list with `value`, `abserr`, `evaluations`, `steps` and `status`.

**It fails when:** the input is not valid, a value is NaN or infinite, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### triangle_sym2

**In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.

**Call:** `triangle_sym2(f, v)`

**Inputs:** `f`: the function of the coordinates (it gets one vector); `v`: the 3 corners, as 6 numbers one corner after the other, or a matrix with one corner per row.

**Result:** One number: the value of the integral, in the units of `f` times area or volume.

**It fails when:** a corner is not finite, the number of corners is wrong, `order` has no table, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### tetrahedron_sym2

**In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.

**Call:** `tetrahedron_sym2(f, v)`

**Inputs:** `f`: the function of the coordinates; `v`: the 4 corners, as 12 numbers one corner after the other, or a matrix with one corner per row.

**Result:** One number: the value of the integral, in the units of `f` times area or volume.

**It fails when:** a corner is not finite, the number of corners is wrong, `order` has no table, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### triangle_gauss

**In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.

**Call:** `triangle_gauss(f, v, order)`

**Inputs:** `f` and `v` as in `triangle_sym2`; `order`: the number of points in each direction. It must be one of `gauss_legendre_orders()`.

**Result:** One number: the value of the integral, in the units of `f` times area or volume.

**It fails when:** a corner is not finite, the number of corners is wrong, `order` has no table, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### tetrahedron_gauss

**In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.

**Call:** `tetrahedron_gauss(f, v, order)`

**Inputs:** `f` and `v` as in `tetrahedron_sym2`; `order`: the number of points in each direction. It must be one of `gauss_legendre_orders()`.

**Result:** One number: the value of the integral, in the units of `f` times area or volume.

**It fails when:** a corner is not finite, the number of corners is wrong, `order` has no table, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

### Measured data

#### trapezoid

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

**Call:** `trapezoid(y, dx)`

**Inputs:** `y`: measured values (numeric vector). `dx`: the spacing of the samples, in the unit of the horizontal axis.

**Result:** One number: the area.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### trapezoid_x

**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

**Call:** `trapezoid_x(x, y)`

**Inputs:** `x`: the positions; `y`: the values; the same length.

**Result:** One number: the area.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### simpson

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

**Call:** `simpson(y, dx)`

**Inputs:** `y` and `dx` as in `trapezoid`.

**Result:** One number: the area.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

#### simpson_x

**In plain words:** Adds up the area under a line of measured values with a Simpson rule when the distance between values changes.

**Call:** `simpson_x(x, y)`

**Inputs:** `x`: the positions; `y`: the values; the same length.

**Result:** One number: the area.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### trapezoid_x_u

**In plain words:** Adds up the area under measured values with the trapezoid rule and gives the uncertainty of the area.

**Call:** `trapezoid_x_u(x, y, u_y)`

**Inputs:** `x`, `y` and `u_y` (the uncertainty of each value); the same length.

**Result:** A list with `value` and `uncertainty`.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### simpson_x_u

**In plain words:** Adds up the area under measured values with the Simpson rule and gives the uncertainty of the area.

**Call:** `simpson_x_u(x, y, u_y)`

**Inputs:** `x`, `y` and `u_y`; the same length.

**Result:** A list with `value` and `uncertainty`.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### trapezoid_xy_u

**In plain words:** Adds up the area under measured values with the trapezoid rule when the positions also have an uncertainty.

**Call:** `trapezoid_xy_u(x, u_x, y, u_y)`

**Inputs:** `x`, `u_x`, `y` and `u_y`; the same length.

**Result:** A list with `value` and `uncertainty`.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### weights_trapezoid_x

**In plain words:** Gives the weight of each measured value in the trapezoid rule.

**Call:** `weights_trapezoid_x(x)`

**Inputs:** `x`: the positions.

**Result:** A numeric vector with one value per input position.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### weights_simpson_x

**In plain words:** Gives the weight of each measured value in the Simpson rule.

**Call:** `weights_simpson_x(x)`

**Inputs:** `x`: the positions.

**Result:** A numeric vector with one value per input position.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### weights_between

**In plain words:** Gives the weight of each measured value for the area between two limits `a` and `b`.

**Call:** `weights_between(x, a, b)`

**Inputs:** `x`: the positions; `a` and `b`: the limits.

**Result:** A numeric vector with one value per input position.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### cumulative_trapezoid

**In plain words:** Gives the running trapezoid area of equally spaced values.

**Call:** `cumulative_trapezoid(y, dx)`

**Inputs:** `y`: the values; `dx`: the distance between values.

**Result:** A numeric vector of the same length as `y`; the first number is 0.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### cumulative_trapezoid_x

**In plain words:** Gives the running trapezoid area of values at given positions.

**Call:** `cumulative_trapezoid_x(x, y)`

**Inputs:** `x`: the positions; `y`: the values; the same length.

**Result:** A numeric vector of the same length as `y`; the first number is 0.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### cumulative_simpson_x

**In plain words:** Gives the running Simpson area of values at given positions.

**Call:** `cumulative_simpson_x(x, y)`

**Inputs:** `x`: the positions; `y`: the values; the same length.

**Result:** A numeric vector of the same length as `y`; the first number is 0.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### integral_u_with_common

**In plain words:** Adds up weighted values and gives the uncertainty when each value has its own uncertainty and all share one common uncertainty.

**Call:** `integral_u_with_common(weights, y, u_y, u_common)`

**Inputs:** `weights`, `y` and `u_y`: the same length; `u_common`: the common uncertainty.

**Result:** A list with `value` and `uncertainty`.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### integral_u_cov

**In plain words:** Adds up weighted values and gives the uncertainty from a full covariance matrix.

**Call:** `integral_u_cov(weights, y, cov)`

**Inputs:** `weights` and `y`: the same length n; `cov`: an n by n matrix.

**Result:** A list with `value` and `uncertainty`.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

#### peak_area_with_baseline

**In plain words:** Gives the area of a peak above a straight baseline and its uncertainty.

**Call:** `peak_area_with_baseline(x, y, u_y, i_start, i_end, n_base)`

**Inputs:** `x`, `y` and `u_y`: the same length; `i_start` and `i_end`: the first and last index of the peak, counted from 0; `n_base`: the number of values at each end that give the baseline.

**Result:** A list with `value` and `uncertainty`.

**It fails when:** the input is not valid, the lengths differ, or a value is NaN or infinite. The function then stops with an error of class `ricemath_quad_error`.

### Sequences and settings

#### epsilon_limit

**In plain words:** None

**Call:** `epsilon_limit(terms)`

**Inputs:** `terms`: the first terms of a sequence (numeric vector).

**Result:** A list with `value` (the guessed limit) and `abserr`.

**It fails when:** the input is not valid, a limit is NaN, or `f` returns NaN, infinity or something that is not one number. The function then stops with an error of class `ricemath_quad_error`.

## Release notes

**0.1.1**

- First version of the R package. It has the functions `qag`, `qags`, `qagi`, `qagp`, `tanh_sinh`, `exp_sinh`, `sinh_sinh`, `romberg`, `adaptive_simpson`, `gauss_legendre`, `gauss_kronrod`, `trapezoid`, `trapezoid_x`, `simpson` and `epsilon_limit`.

**0.1.2**

- New functions: `ooura_sin`, `ooura_cos`, `filon_sin`, `filon_cos`, `cubature`, `triangle_sym2`, `tetrahedron_sym2`, `triangle_gauss`, `tetrahedron_gauss`, and the functions for measured data with uncertainty (`simpson_x`, `trapezoid_x_u`, `simpson_x_u`, `trapezoid_xy_u`, `weights_trapezoid_x`, `weights_simpson_x`, `weights_between`, `cumulative_trapezoid`, `cumulative_trapezoid_x`, `cumulative_simpson_x`, `integral_u_with_common`, `integral_u_cov`, `peak_area_with_baseline`). The test reads the C header and names each function that R lacks.

## Source

The source folder is <https://github.com/ricemath/ricemath-quad/tree/main/r>.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-quad/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
