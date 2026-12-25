# ricemath-quad, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and it gives you the area and an estimate of its error.

## Install

You need `gfortran` and the Fortran Package Manager `fpm`. You also need the C library of this repository, because the Fortran module calls it. Build the C library from a clone of the repository:

```sh
cargo build --release -p ricemath-quad-capi
```

This makes `target/release/libricemath_quad_capi.so`. Then use the folder `fortran/` as a package. In the `fpm.toml` of your project add:

```toml
[dependencies]
ricemath-quad = { path = "path-to-the-clone/fortran" }
```

Tell the linker where the C library is, for example:

```sh
fpm run --link-flag "-Lpath-to-the-clone/target/release -Wl,-rpath,path-to-the-clone/target/release"
```

In your program write `use ricemath_quad`.

## Example

```fortran
!> Example of fortran/README.md: the area under sin(x) from 0 to pi, an area
!> from measured values, and one call that fails.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_quad
  implicit none

  real(c_double), parameter :: pi = 3.141592653589793238462643383279502884_c_double
  type(rm_quad_options) :: opt
  type(rm_quad_integral) :: res
  type(rm_quad_error_detail) :: detail
  real(c_double) :: area
  real(c_double) :: empty(0)
  integer :: stat

  call quad_options_default(opt, stat)
  call quad_qags(fsin, 0.0_c_double, pi, 50, opt, res, stat)
  print '(a,i0,a,f12.9,a,i0)', 'qags: stat=', stat, ' value=', res%value, ' status=', res%status

  call quad_trapezoid([0.0_c_double, 1.0_c_double, 2.0_c_double, 3.0_c_double], 0.5_c_double, &
                      area, stat)
  print '(a,i0,a,f6.3)', 'trapezoid: stat=', stat, ' area=', area

  call quad_trapezoid(empty, 0.5_c_double, area, stat, detail)
  print '(a,i0,a,a)', 'empty list: stat=', stat, ' kind=', quad_error_kind_name(stat)
  print '(a,a)', 'reason: ', quad_detail_reason(detail)

contains

  function fsin(x) result(y)
    real(c_double), intent(in) :: x
    real(c_double) :: y
    y = sin(x)
  end function fsin

end program example
```

It prints:

<!-- expected output of fortran/examples/example.f90 -->
```text
qags: stat=0 value= 2.000000000 status=0
trapezoid: stat=0 area= 2.250
empty list: stat=3 kind=invalid_input
reason: at least one sample is required
```

## How to read an error

Each call has an integer argument `stat`. It is `0` when the call worked. Any other number is an error code. The code is the kind plus 256 times the position of the bad argument plus one. The kind is the low byte: 2 for a value that is not finite, 3 for input that is not valid, 5 for a null pointer, 6 for an internal fault and 7 for an unknown error. The program does not stop: you get the code and the output is not changed.

- `quad_error_kind(stat)` gives the kind and `quad_error_kind_name(stat)` gives its name.
- Pass a variable of the type `rm_quad_error_detail` as the last argument to get the name of the argument and a reason in words. `quad_detail_reason(detail)` gives the reason. All fields are zero after a good call.
- In the result `rm_quad_integral`, the field `status` says how the work ended: 0 converged, 1 subdivision limit, 2 roundoff, 3 bad integrand, 4 no convergence, 5 divergent, 6 evaluation limit and 7 unknown. `quad_status_name(status)` gives the name. A status other than 0 still holds the best value found.

## Functions

All numbers are `real(c_double)`. The settings variable is `type(rm_quad_options)`; `quad_options_default` fills it with the default tolerances. A function `f` is a Fortran function with the interface `integrand`: it takes one `real(c_double)` and returns one. The argument `limit` is the size of the workspace of the C library: 50, 200 or 1000. The sampled rules also have single precision names that end in `_f32`. The function `quad_qagp` takes a list of rough points. The function `quad_epsilon_limit` guesses the limit of a series.

### qag
**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.  
**Inputs:**
- `f`: the function to add up. It takes one number and returns one number.
- `a`, `b`: the two ends of the interval, in the units of the input of `f`. Each must be a finite number. You can give them in reverse order.
- `pair`: the rule size (`RM_QUAD_PAIR_GK15` to `RM_QUAD_PAIR_GK61`). A bigger rule uses more points in each step.
- `limit`: the size of the workspace.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**Fortran:** `call quad_qag(f, a, b, pair, limit, options, result, stat [, detail])`.

### qags
**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite. You can give them in reverse order.
- `limit`: the size of the workspace.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**Fortran:** `call quad_qags(f, a, b, limit, options, result, stat [, detail])`. For rough points that you know, use `quad_qagp(f, a, b, points, limit, options, result, stat [, detail])`.

### tanh_sinh
**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**Fortran:** `call quad_tanh_sinh(f, a, b, options, result, stat [, detail])`.

### romberg
**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status. It uses at most 20 levels.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**Fortran:** `call quad_romberg(f, a, b, options, result, stat [, detail])`.

### adaptive_simpson
**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**Fortran:** `call quad_adaptive_simpson(f, a, b, options, result, stat [, detail])`.

### gauss_legendre
**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `n`: the number of points. It must be 1 to 20, or 24, 32, 40, 48, 64, 96 or 128. `quad_gauss_legendre_order(i)` lists them.

**Result:** The value of the integral as one number.  
**It fails when:** `n` is not in the list, a limit is not finite, or `f` returns NaN or infinity.

**Fortran:** `call quad_gauss_legendre(f, a, b, n, value, stat [, detail])`, where `value` is a `real(c_double)`.

### gauss_kronrod
**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `pair`: the rule size, `RM_QUAD_PAIR_GK15`, `RM_QUAD_PAIR_GK21`, `RM_QUAD_PAIR_GK31`, `RM_QUAD_PAIR_GK41`, `RM_QUAD_PAIR_GK51` or `RM_QUAD_PAIR_GK61`.

**Result:** A `rm_quad_rule` with the value (`result`), an error estimate (`abserr`), and two more sums that QUADPACK names `resabs` and `resasc`.  
**It fails when:** A limit is not finite, or `f` returns NaN or infinity.

**Fortran:** `call quad_gauss_kronrod(f, a, b, pair, result, stat [, detail])`.

### qagi
**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends. At least one must be infinite. They must differ and must not be NaN.
- `limit`: the size of the workspace.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, a limit is NaN, the limits are equal, both limits are finite, or `f` returns NaN or infinity.

**Fortran:** `call quad_qagi(f, a, b, limit, options, result, stat [, detail])`. Make an infinite number with `ieee_value(1.0_c_double, ieee_positive_inf)`.

### cauchy_pv
**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on `a` to `b`. The pole `c` is inside the range. `f` is the curve without the factor `1 / (x - c)`.  
**Inputs:**
- `f`: the function, without the factor `1 / (x - c)`.
- `a`, `b`: the two finite ends, with `a < b`.
- `c`: the pole. It must be finite and different from `a` and `b`.
- `limit`: the size of the workspace.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status. The value is in units of `f` times units of `x`.  
**It fails when:** An option is not valid, an end or `c` is not finite, `a >= b`, `c` is `a` or `b`, or `f` returns NaN or infinity at a point that the rule uses.

**Fortran:** `call quad_cauchy_pv(f, a, b, c, limit, options, result, stat [, detail])`. Example: with `f(x) = 1`, `a = 0`, `b = 1`, `c = 0.25` the value is `log(3)`.

### cauchy_pv_infinite
**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on the whole line.  
**Inputs:** `f`, `limit` and `options` as for `cauchy_pv`. `c`: the pole, finite.  
**Result:** As for `cauchy_pv`.  
**It fails when:** As for `cauchy_pv`.

**Fortran:** `call quad_cauchy_pv_infinite(f, c, limit, options, result, stat [, detail])`.

The `_f32` C functions `rm_quad_cauchy_pv_f32` and `rm_quad_cauchy_pv_infinite_f32` are declared in module `ricemath_quad_c`. Module `ricemath_quad` has no `_f32` call for them, as for the other integration functions.

### exp_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.  
**Inputs:**
- `f`: the function to add up. It must stay finite far out.
- `a`, `b`: the two ends. Exactly one must be infinite.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity.

**Fortran:** `call quad_exp_sinh(f, a, b, options, result, stat [, detail])`.

### sinh_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.  
**Inputs:**
- `f`: the function to add up. It must be finite at every number that is tried, also at zero.
- `options`: the accuracy you want.

**Result:** A `rm_quad_integral` with the value, an error estimate, the number of calls of `f`, and a status.  
**It fails when:** An option is not valid, or `f` returns NaN or infinity.

**Fortran:** `call quad_sinh_sinh(f, options, result, stat [, detail])`.

### trapezoid
**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values, in the units of the horizontal axis. It must be finite.

**Result:** The area as one number.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.

**Fortran:** `call quad_trapezoid(y, dx, area, stat [, detail])`, where `y` is a `real(c_double)` array. One value gives the area 0. For single precision use `quad_trapezoid_f32`.

### trapezoid_x
**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.  
**Inputs:**
- `x`: the position of each value. It must be finite. The order is used as given.
- `y`: the measured values. There must be as many as in `x`, and at least one. Each must be finite.

**Result:** The area as one number.  
**It fails when:** A list is empty, the two lists have different lengths, or a value is not finite.

**Fortran:** `call quad_trapezoid_x(x, y, area, stat [, detail])`. For single precision use `quad_trapezoid_x_f32`.

### simpson
**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values. It must be finite.

**Result:** The area as one number. When the number of intervals is even and at least 4, it uses Simpson's rule. For other counts it uses the rule that the code documents.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.

**Fortran:** `call quad_simpson(y, dx, area, stat [, detail])`. For single precision use `quad_simpson_f32`.

### Functions added later

Each call has the form `call quad_<name>(..., result, stat [, detail])`. `stat` is 0 or the C return code. A bad input never stops the program. A list of the wrong length gives `RM_QUAD_INVALID_INPUT`.

| Call | Arguments before `result` |
|---|---|
| `quad_ooura_sin`, `quad_ooura_cos` | `f, omega, options` (integral from 0 to infinity; `result` is `rm_quad_integral`) |
| `quad_filon_sin`, `quad_filon_cos` | `f, a, b, omega, options` |
| `quad_cubature` | `f, lower, upper, limit, options`. `f` takes a vector `x(:)`. The dimension is `size(lower)`. |
| `quad_triangle_sym2`, `quad_triangle_gauss` | `f, vertices(2, 3)` and, for the Gauss rule, `order`. `result` is a number. |
| `quad_tetrahedron_sym2`, `quad_tetrahedron_gauss` | `f, vertices(3, 4)` and, for the Gauss rule, `order`. |
| `quad_simpson_x` | `x, y` (also `_f32`) |
| `quad_weights_trapezoid_x`, `quad_weights_simpson_x` | `x`; `result` is an array of `size(x)` weights (also `_f32`) |
| `quad_weights_between` | `x, a, b` (also `_f32`) |
| `quad_cumulative_trapezoid_x`, `quad_cumulative_simpson_x` | `x, y`; `result` is an array (also `_f32`) |
| `quad_cumulative_trapezoid` | `y, dx` (also `_f32`) |
| `quad_trapezoid_x_u`, `quad_simpson_x_u` | `x, y, u_y`; `result` is `rm_quad_uncertain` (also `_f32`, with `rm_quad_uncertain_f32`) |
| `quad_trapezoid_xy_u` | `x, u_x, y, u_y` (also `_f32`) |
| `quad_integral_u_cov` | `weights, y, cov(n, n)`, where `cov(i, j)` is row i and column j (also `_f32`) |
| `quad_integral_u_with_common` | `weights, y, u_y, u_common` (also `_f32`) |
| `quad_peak_area_with_baseline` | `x, y, u_y, i_start, i_end, n_base`. Indexes start at 0 (also `_f32`). |

The single precision (`_f32`) twins of the functions that take a callback are not offered in Fortran: the callback interface uses `c_double` only. This is the same for `quad_qag` and the other callback functions. The script `fortran/check_coverage.sh` reads the C header and fails when a function is not in the Fortran source, except these twins. `fortran/run_tests.sh` runs it.

## Release notes

- 0.1.1: the Fortran binding. A module `ricemath_quad` over the C library, an example, and tests that compare the results with the reference cases of the library.

## Source

The source folder is https://github.com/ricemath/ricemath-quad/tree/main/fortran .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
