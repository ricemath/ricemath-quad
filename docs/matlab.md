# ricemath-quad for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

This library finds the area under a curve with a computer. You give it a function (or a list of measured values) and the two ends of a range, and it gives you the area and an <abbr title="A number that says how far the answer may be from the true value.">estimate of its error</abbr>.

Use `ricemath.quad` to call the library from MATLAB or Octave.
An integral adds a rate over time to find a total, such as litres of water.
A callback is a function handle that supplies one value for each requested point.
A tolerance is the error that you accept. An error estimate describes the numerical uncertainty.

## Install

Build from a source checkout. There is no MATLAB or Octave download release.
The Octave binary package requires Octave 8 or later.
Rebuild the MEX file for each operating system, processor and Octave binary interface.
The commands below use Linux and a C compiler. They need Rust and Python 3.
Octave also needs `mkoctfile`, which comes with its development tools.

From the repository root, build the C library and the Octave gateway:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-quad-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_quad_mex.mex
```

Then run these commands in Octave from the repository root:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'), fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_quad_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
pkg('load', 'ricemath-quad');
```

`build_pkg` returns the archive path. Its output folder must be outside the checkout.
The installed package needs no compiler. In later Octave sessions, use
`pkg('load', 'ricemath-quad')`. To remove it, use
`pkg('uninstall', '-local', 'ricemath-quad')`.

For MATLAB, build the same C library. Use the R2018a MEX interface or later.
The MATLAB commands below are for Linux. MATLAB execution has not been verified.
Other platforms need matching compiler and linker options.
From the repository root in MATLAB:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_quad_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_quad_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

The `addpath` line makes the namespace available. No import is needed.
Use fully qualified calls such as `ricemath.quad.options_default()` in both systems.
The archive builder and `pkg` commands are for Octave only.

## Quick start

A pump supplies `3 + 0.12*t` litres per second for 10 seconds.
The total is 36 litres. Run this program after installation:

```matlab
flow = @(t) 3 + 0.12*t;
o = ricemath.quad.options_default();
r = ricemath.quad.qags(flow, 0, 10, 50, o);
fprintf('Water: %.2f L\n', r.value);
fprintf('Stop: %s\n', ricemath.quad.status_name(r.status));
```

```text
Water: 36.00 L
Stop: converged
```

Catch an invalid input with `try` and `catch`:

```matlab
try
    water = ricemath.quad.trapezoid([], 1);
catch caught
    fprintf('Error: %s\n', caught.identifier);
end
```

```text
Error: ricemath:quad:invalid_input
```

## Functions

In the tables, X means the coordinate unit and Y means the value unit.
For flow over time, X is seconds and Y is litres per second. X × Y is litres.
A unit of 1 means no physical unit.
All arrays must be real and full, rather than sparse.
Numeric integration arguments use `double`. Each call has a one-output form
and a two-output form: `[result, err] = ricemath.quad.name(...)`.
See [Errors](#errors) for both forms.

| Function | Use |
| --- | --- |
| [`options_default`](#options_default) | Makes the default accuracy settings. |
| [`options_default_f32`](#options_default_f32) | Makes the default accuracy settings. |
| [`gauss_legendre_order_count`](#gauss_legendre_order_count) | Tells you how many fixed Gauss-Legendre rule sizes are available. |
| [`gauss_legendre_order`](#gauss_legendre_order) | Tells you the number of points for one supported Gauss-Legendre rule. |
| [`pair_points`](#pair_points) | Tells you how many points a Gauss-Kronrod pair uses. |
| [`code_name`](#code_name) | Tells you the name of an error kind. |
| [`error_kind`](#error_kind) | Gets the error kind from a full C return code. |
| [`error_kind_name`](#error_kind_name) | Tells you the error kind name for a full C return code. |
| [`status_name`](#status_name) | Tells you why an integration routine stopped. |
| [`version`](#version) | Tells you the version of the loaded library. |
| [`gauss_legendre`](#gauss_legendre) | Adds up the area under a smooth curve with a fixed number of points. |
| [`gauss_kronrod`](#gauss_kronrod) | Adds up the area under a curve with one rule, and also tells you how far off the answer may be. |
| [`qag`](#qag) | Adds up the area under a curve between two points, and tells you how sure it is of the answer. |
| [`qags`](#qags) | Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. |
| [`qagp`](#qagp) | Adds up the area under a curve when you know the points inside the interval where the curve is rough. |
| [`qagi`](#qagi) | Adds up the area under a curve that goes on for ever. |
| [`tanh_sinh`](#tanh_sinh) | Adds up the area under a curve when the curve is smooth inside but may blow up at an end. |
| [`exp_sinh`](#exp_sinh) | Adds up the area under a curve that goes on for ever on one side only. |
| [`sinh_sinh`](#sinh_sinh) | Adds up the area under a curve that goes on for ever on both sides. |
| [`romberg`](#romberg) | Adds up the area under a smooth curve with a few calls of f. |
| [`adaptive_simpson`](#adaptive_simpson) | Adds up the area under a curve and spends more calls of f only where the curve bends. |
| [`trapezoid`](#trapezoid) | Adds up the area under a line of measured values that are the same distance apart. |
| [`trapezoid_x`](#trapezoid_x) | Adds up the area under a line of measured values when the distance between values changes. |
| [`simpson`](#simpson) | Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than trapezoid. |
| [`epsilon_limit`](#epsilon_limit) | Guesses the limit of a series of numbers that get closer and closer to it. |
| [`ooura_sin`](#ooura_sin) | Adds up the area under a curve times a sine wave, from 0 to infinity. |
| [`ooura_cos`](#ooura_cos) | Adds up the area under a curve times a cosine wave, from 0 to infinity. |
| [`filon_sin`](#filon_sin) | Adds up the area under a curve times a sine wave between two points. |
| [`filon_cos`](#filon_cos) | Adds up the area under a curve times a cosine wave between two points. |
| [`cauchy_pv`](#cauchy_pv) | Adds up f(x) / (x - c) between two points when c lies between them. |
| [`cauchy_pv_infinite`](#cauchy_pv_infinite) | Adds up f(x) / (x - c) over the whole line. |
| [`cubature`](#cubature) | Adds up the volume under a function of 2 to 8 variables on a box. |
| [`triangle_sym2`](#triangle_sym2) | Adds up a function over a triangle with a fixed low-degree rule. |
| [`tetrahedron_sym2`](#tetrahedron_sym2) | Adds up a function over a tetrahedron with a fixed low-degree rule. |
| [`triangle_gauss`](#triangle_gauss) | Adds up a function over a triangle with a Gauss rule of a chosen order. |
| [`tetrahedron_gauss`](#tetrahedron_gauss) | Adds up a function over a tetrahedron with a Gauss rule of a chosen order. |
| [`weights_trapezoid_x`](#weights_trapezoid_x) | Gives the weight of each sample in the trapezoid sum when the distance between values changes. |
| [`cumulative_trapezoid_x`](#cumulative_trapezoid_x) | Gives the running area under a line of measured values when the distance between values changes. |
| [`cumulative_trapezoid`](#cumulative_trapezoid) | Gives the running area under a line of measured values that are the same distance apart. |
| [`weights_simpson_x`](#weights_simpson_x) | Gives the weight of each sample in the Simpson sum when the distance between values changes. |
| [`cumulative_simpson_x`](#cumulative_simpson_x) | Gives the running area under a line of measured values when the distance between values changes, with Simpson panels. |
| [`weights_between`](#weights_between) | Gives the weight of each sample for the area between two limits. |
| [`simpson_x`](#simpson_x) | Adds up the area under a line of measured values with Simpson panels when the distance between values changes. |
| [`trapezoid_x_u`](#trapezoid_x_u) | Adds up the area under measured values with the trapezoid rule, and tells you how sure it is when each y has an uncertainty. |
| [`simpson_x_u`](#simpson_x_u) | Adds up the area under measured values with Simpson panels, and tells you how sure it is when each y has an uncertainty. |
| [`integral_u_cov`](#integral_u_cov) | Adds up weighted values and gives the uncertainty from a full covariance matrix of the values. |
| [`integral_u_with_common`](#integral_u_with_common) | Adds up weighted values when each y has an uncertainty and all y share one more uncertainty. |
| [`trapezoid_xy_u`](#trapezoid_xy_u) | Adds up the area under measured values with the trapezoid rule when both x and y have uncertainties. |
| [`peak_area_with_baseline`](#peak_area_with_baseline) | Gives the area of a peak above a straight baseline found from samples next to the peak, with its uncertainty. |

### `options_default`

**In plain words:** Makes the default accuracy settings. Use these settings as the starting point for an integration.

**Call:** `o = ricemath.quad.options_default()`. Change fields before integration.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | — | — | No inputs | Use empty parentheses |

**Result:** Scalar struct: `epsabs` and `epsrel` are `double` scalars, initially 1.49e-08. `epsabs` has X × Y units; `epsrel` has unit 1. `max_evaluations` is `uint32`, initially 100000 calls.

**Errors:** `ricemath:quad:invalid_input` for arguments supplied to this no-input call. Call it with empty parentheses. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
fprintf('Tolerance: %.6g; calls: %u\n', o.epsabs, o.max_evaluations);
```

```text
Tolerance: 1.49e-08; calls: 100000
```

**Method:** Returns the library default options.

### `options_default_f32`

**In plain words:** Makes the default accuracy settings. Use these settings as the starting point for an integration.

**Call:** `o = ricemath.quad.options_default_f32()`. The single defaults do not select single integration arithmetic.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | — | — | No inputs | Use empty parentheses |

**Result:** Scalar struct: `epsabs` and `epsrel` are `single` scalars, initially 0.000345. `epsabs` has X × Y units; `epsrel` has unit 1. `max_evaluations` is `uint32`, initially 100000 calls.

**Errors:** `ricemath:quad:invalid_input` for arguments supplied to this no-input call. Call it with empty parentheses. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default_f32();
fprintf('Tolerance: %.6g; calls: %u\n', o.epsabs, o.max_evaluations);
```

```text
Tolerance: 0.000345; calls: 100000
```

**Method:** Returns the library default options.

### `gauss_legendre_order_count`

**In plain words:** Tells you how many fixed Gauss-Legendre rule sizes are available.

**Call:** `count = ricemath.quad.gauss_legendre_order_count()`. 

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | — | — | No inputs | Use empty parentheses |

**Result:** Double scalar count, with unit 1.

**Errors:** `ricemath:quad:invalid_input` for arguments supplied to this no-input call. Call it with empty parentheses.

**Example:**

```matlab
fprintf('Rule sizes: %.0f\n', ricemath.quad.gauss_legendre_order_count());
```

```text
Rule sizes: 27
```

**Method:** Returns the length of the supported order list.

### `gauss_legendre_order`

**In plain words:** Tells you the number of points for one supported Gauss-Legendre rule.

**Call:** `result = ricemath.quad.gauss_legendre_order(index)`. Preserves input shape. Single inputs must represent the integer exactly.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| index | double or single array | 1 | Zero-based position in the rule list | Integer from 0 to 4294967295 |

**Result:** Numeric array with the input class and shape. Each value is a rule order, with unit 1. Out-of-range positions give 0.

**Errors:** `ricemath:quad:invalid_input` for the wrong argument count, class, shape or integer range. Supply the inputs in the table.

**Example:**

```matlab
fprintf('First rule: %.0f points\n', ricemath.quad.gauss_legendre_order(0));
```

```text
First rule: 1 points
```

**Method:** Looks up the supported rule order.

### `pair_points`

**In plain words:** Tells you how many points a Gauss-Kronrod pair uses.

**Call:** `result = ricemath.quad.pair_points(pair)`. Preserves input shape. Single inputs must represent the integer exactly.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| pair | double or single array | 1 | Rule number; 1–6 select 15, 21, 31, 41, 51, 61 points | Integer from 0 to 4294967295 |

**Result:** Numeric array with the input class and shape. Each value is a point count, with unit 1. Unknown pairs give 0.

**Errors:** `ricemath:quad:invalid_input` for the wrong argument count, class, shape or integer range. Supply the inputs in the table.

**Example:**

```matlab
fprintf('Rule: %.0f points\n', ricemath.quad.pair_points(2));
```

```text
Rule: 21 points
```

**Method:** Looks up the Kronrod point count.

### `code_name`

**In plain words:** Tells you the name of an error kind. Use error_kind_name for a full C return code.

**Call:** `result = ricemath.quad.code_name(code)`. Preserves input shape. Single inputs must represent the integer exactly.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| code | double or single array | 1 | Error kind; 0, 2, 3, 5, 6 or 7 | Integer from -2147483648 to 2147483647 |

**Result:** Character array for a scalar input; cell array of character arrays otherwise, with the input shape. Unknown kinds give `unknown`. Text has no unit.

**Errors:** `ricemath:quad:invalid_input` for the wrong argument count, class, shape or integer range. Supply the inputs in the table.

**Example:**

```matlab
fprintf('Kind: %s\n', ricemath.quad.code_name(3));
```

```text
Kind: invalid_input
```

**Method:** Looks up an error kind name.

### `error_kind`

**In plain words:** Gets the error kind from a full C return code.

**Call:** `result = ricemath.quad.error_kind(code)`. Preserves input shape. Single inputs must represent the integer exactly.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| code | double or single array | 1 | Full return code, such as err.status | Integer from -2147483648 to 2147483647 |

**Result:** Numeric array with the input class and shape, with unit 1. Each element is the low 8 bits of the code.

**Errors:** `ricemath:quad:invalid_input` for the wrong argument count, class, shape or integer range. Supply the inputs in the table.

**Example:**

```matlab
[water, err] = ricemath.quad.trapezoid([], 1);
fprintf('Kind: %.0f\n', ricemath.quad.error_kind(err.status));
```

```text
Kind: 3
```

**Method:** Extracts the low 8 bits of each code.

### `error_kind_name`

**In plain words:** Tells you the error kind name for a full C return code.

**Call:** `result = ricemath.quad.error_kind_name(code)`. Preserves input shape. Single inputs must represent the integer exactly.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| code | double or single array | 1 | Full return code, such as err.status | Integer from -2147483648 to 2147483647 |

**Result:** Character array for a scalar input; cell array of character arrays otherwise, with the input shape. Unknown kinds give `unknown`. Text has no unit.

**Errors:** `ricemath:quad:invalid_input` for the wrong argument count, class, shape or integer range. Supply the inputs in the table.

**Example:**

```matlab
[water, err] = ricemath.quad.trapezoid([], 1);
fprintf('Problem: %s\n', ricemath.quad.error_kind_name(err.status));
```

```text
Problem: invalid_input
```

**Method:** Extracts the error kind and looks up its name.

### `status_name`

**In plain words:** Tells you why an integration routine stopped.

**Call:** `result = ricemath.quad.status_name(status)`. Preserves input shape. Single inputs must represent the integer exactly.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| status | double or single array | 1 | Integral status; 0–6 have defined names | Integer from -2147483648 to 2147483647 |

**Result:** Character array for a scalar input; cell array of character arrays otherwise, with the input shape. Unknown statuses give `unknown`. Text has no unit.

**Errors:** `ricemath:quad:invalid_input` for the wrong argument count, class, shape or integer range. Supply the inputs in the table.

**Example:**

```matlab
o = ricemath.quad.options_default();
r = ricemath.quad.qags(@(t) 3 + 0.12*t, 0, 10, 50, o);
fprintf('Pump calculation: %s\n', ricemath.quad.status_name(r.status));
```

```text
Pump calculation: converged
```

**Method:** Looks up the integration stop status.

### `version`

**In plain words:** Tells you the version of the loaded library.

**Call:** `text = ricemath.quad.version()`. 

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | — | — | No inputs | Use empty parentheses |

**Result:** Character array with the version text. No unit.

**Errors:** `ricemath:quad:invalid_input` for arguments supplied to this no-input call. Call it with empty parentheses.

**Example:**

```matlab
fprintf('Library: %s\n', ricemath.quad.version());
```

```text
Library: 0.1.2
```

**Method:** Returns the library version string.

### `gauss_legendre`

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

**Call:** `r = ricemath.quad.gauss_legendre(f, a, b, n)`. Equal finite ends return zero without calling f.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| n | double scalar | 1 | Number of points | Integer 1–20, 24, 32, 40, 48, 64, 96 or 128 |

**Result:** Double scalar integral in X × Y units. No error estimate is returned.

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
% Pump flow in L/s over seconds.
r = ricemath.quad.gauss_legendre(@(t) 3 + 0.12*t, 0, 10, 5);
fprintf('Water: %.6f L\n', r);
```

```text
Water: 36.000000 L
```

**Method:** Sums weighted values at Gauss-Legendre points.

### `gauss_kronrod`

**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

**Call:** `r = ricemath.quad.gauss_kronrod(f, a, b, pair)`. Equal finite ends return zero without calling f.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| pair | double scalar | 1 | Gauss-Kronrod rule number | Integer 1–6 |

**Result:** Scalar struct: `result` is the integral, `abserr` is its absolute error estimate, `resabs` estimates the integral of |f|, and `resasc` estimates the integral of the absolute deviation from the mean. These fields are double in X × Y units. `evaluations` is a uint32 callback count with unit 1.

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
% Pump flow in L/s over seconds.
r = ricemath.quad.gauss_kronrod(@(t) 3 + 0.12*t, 0, 10, 2);
fprintf('Water: %.6f L\n', r.result);
```

```text
Water: 36.000000 L
```

**Method:** Compares Gauss and Kronrod sums with the QUADPACK error estimate.

### `qag`

**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

**Call:** `r = ricemath.quad.qag(f, a, b, pair, limit, o)`. Equal finite ends return zero without calling f.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| pair | double scalar | 1 | Gauss-Kronrod rule number | Integer 1–6 |
| limit | double scalar | 1 | Maximum stored subintervals | 50, 200 or 1000 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Pump flow in L/s over seconds.
r = ricemath.quad.qag(@(t) 3 + 0.12*t, 0, 10, 2, 50, o);
fprintf('Water: %.6f L\n', r.value);
```

```text
Water: 36.000000 L
```

**Method:** Splits the interval where the error is largest (QUADPACK dqag).

### `qags`

**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

**Call:** `r = ricemath.quad.qags(f, a, b, limit, o)`. Equal finite ends return zero without calling f.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| limit | double scalar | 1 | Maximum stored subintervals | 50, 200 or 1000 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Pump flow in L/s over seconds.
r = ricemath.quad.qags(@(t) 3 + 0.12*t, 0, 10, 50, o);
fprintf('Water: %.6f L\n', r.value);
```

```text
Water: 36.000000 L
```

**Method:** Splits intervals and applies Wynn epsilon extrapolation (QUADPACK dqags).

### `qagp`

**In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.

**Call:** `r = ricemath.quad.qagp(f, a, b, points, limit, o)`. Use the interval conditions in the input table.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| points | double vector | X | Known rough points | Finite, strictly inside, ordered from a toward b; count less than limit |
| limit | double scalar | 1 | Maximum stored subintervals | 50, 200 or 1000 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Pump flow in L/s over seconds.
r = ricemath.quad.qagp(@(t) 2 + abs(t - 5), 0, 10, [5], 50, o);
fprintf('Water: %.6f L\n', r.value);
```

```text
Water: 45.000000 L
```

**Method:** Starts at the supplied break points, then splits and extrapolates as qags does.

### `qagi`

**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

**Call:** `r = ricemath.quad.qagi(f, a, b, limit, o)`. Use the interval conditions in the input table.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Infinite interval ends | No NaN; at least one infinite end and distinct ends |
| limit | double scalar | 1 | Maximum stored subintervals | 50, 200 or 1000 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Mass rate in mg/s over seconds.
r = ricemath.quad.qagi(@(t) 12*exp(-t/3), 0, Inf, 50, o);
fprintf('Mass: %.6f mg\n', r.value);
```

```text
Mass: 36.000000 mg
```

**Method:** Maps the infinite interval to a finite one, then splits and extrapolates (QUADPACK dqagi).

### `tanh_sinh`

**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

**Call:** `r = ricemath.quad.tanh_sinh(f, a, b, o)`. Equal finite ends return zero without calling f.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Pump flow in L/s over seconds.
r = ricemath.quad.tanh_sinh(@(t) 3 + 0.12*t, 0, 10, o);
fprintf('Water: %.6f L\n', r.value);
```

```text
Water: 36.000000 L
```

**Method:** Uses a tanh-sinh double exponential change of variable and trapezoid sums.

### `exp_sinh`

**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

**Call:** `r = ricemath.quad.exp_sinh(f, a, b, o)`. Use the interval conditions in the input table.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Infinite interval ends | No NaN; exactly one infinite end |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Mass rate in mg/s over seconds.
r = ricemath.quad.exp_sinh(@(t) 12*exp(-t/3), 0, Inf, o);
fprintf('Mass: %.6f mg\n', r.value);
```

```text
Mass: 36.000000 mg
```

**Method:** Uses an exp-sinh double exponential change of variable and trapezoid sums.

### `sinh_sinh`

**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

**Call:** `r = ricemath.quad.sinh_sinh(f, o)`. Use the interval conditions in the input table.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Mass rate in mg/s over seconds.
r = ricemath.quad.sinh_sinh(@(t) 10/(1 + t*t), o);
fprintf('Mass: %.6f mg\n', r.value);
```

```text
Mass: 31.415927 mg
```

**Method:** Uses a sinh-sinh double exponential change of variable and trapezoid sums.

### `romberg`

**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

**Call:** `r = ricemath.quad.romberg(f, a, b, o)`. The callback must also be finite at both ends.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Pump flow in L/s over seconds.
r = ricemath.quad.romberg(@(t) 3 + 0.12*t, 0, 10, o);
fprintf('Water: %.6f L\n', r.value);
```

```text
Water: 36.000000 L
```

**Method:** Improves repeated trapezoid sums with Richardson extrapolation.

### `adaptive_simpson`

**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

**Call:** `r = ricemath.quad.adaptive_simpson(f, a, b, o)`. The callback must also be finite at both ends.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite; reversed limits are allowed |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. Other statuses keep the best estimate. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for inputs outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity; make it finite at sampled points. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result; return one real numeric scalar. Errors raised by your callback keep their own identifiers. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Pump flow in L/s over seconds.
r = ricemath.quad.adaptive_simpson(@(t) 3 + 0.12*t, 0, 10, o);
fprintf('Water: %.6f L\n', r.value);
```

```text
Water: 36.000000 L
```

**Method:** Splits Simpson panels until the estimated error is small enough.

### `trapezoid`

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

**Call:** `water = ricemath.quad.trapezoid(y, dx)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| y | double vector | Y | Measured values | Nonempty and finite |
| dx | double scalar | X | Spacing between adjacent samples | Finite; zero and negative values are allowed |

**Result:** Double scalar area in X × Y units. One sample gives zero. No error estimate is returned.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, or the wrong argument class or shape; supply finite full double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
% Flow readings in L/s; coordinates or spacing in seconds.
water = ricemath.quad.trapezoid([3, 3.3, 3.6, 3.9, 4.2], 2.5);
fprintf('Water: %.2f L\n', water);
```

```text
Water: 36.00 L
```

**Method:** Joins adjacent samples with straight lines and sums strip areas.

### `trapezoid_x`

**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

**Call:** `water = ricemath.quad.trapezoid_x(x, y)`. Arrays flatten in column order. Coordinates are not sorted.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite; same element count as y |
| y | double vector | Y | Measured values | Nonempty and finite |

**Result:** Double scalar area in X × Y units. One sample gives zero. No error estimate is returned.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, or the wrong argument class or shape; supply finite full double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors). Unequal array lengths also throw invalid_input; supply matching coordinates.

**Example:**

```matlab
% Flow readings in L/s; coordinates or spacing in seconds.
water = ricemath.quad.trapezoid_x([0, 2, 5], [3, 3.24, 3.6]);
fprintf('Water: %.2f L\n', water);
```

```text
Water: 16.50 L
```

**Method:** Joins adjacent samples with straight lines and sums strip areas.

### `simpson`

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

**Call:** `water = ricemath.quad.simpson(y, dx)`. Arrays flatten in column order. Simpson uses parabolic panels for three or more samples.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| y | double vector | Y | Measured values | Nonempty and finite |
| dx | double scalar | X | Spacing between adjacent samples | Finite; zero and negative values are allowed |

**Result:** Double scalar area in X × Y units. One sample gives zero. No error estimate is returned.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, or the wrong argument class or shape; supply finite full double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
% Flow readings in L/s; coordinates or spacing in seconds.
water = ricemath.quad.simpson([3, 3.3, 3.6, 3.9, 4.2], 2.5);
fprintf('Water: %.2f L\n', water);
```

```text
Water: 36.00 L
```

**Method:** Uses Simpson parabolic panels with the scipy even-sample correction; two samples use a trapezoid.

### `epsilon_limit`

**In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.

**Call:** `r = ricemath.quad.epsilon_limit(terms)`. Arrays flatten in column order. Long sequences are processed with bounded internal storage.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| terms | double vector | Y | Successive estimates of a limit | At least one term; use finite values |

**Result:** Scalar struct: `value` is the estimated limit and `abserr` is its error estimate. Both are double scalars in Y units. An error estimate of `realmax` means unknown.

**Errors:** `ricemath:quad:invalid_input` for empty terms or the wrong class or shape; supply a nonempty full double array. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
% Successive estimates of a room equilibrium temperature in degrees C.
r = ricemath.quad.epsilon_limit([18, 19, 19.5, 19.75, 19.875, 19.9375]);
fprintf('Temperature: %.2f C\n', r.value);
```

```text
Temperature: 20.00 C
```

**Method:** Applies the Wynn epsilon algorithm (QUADPACK dqelg) in sequence order.

### `ooura_sin`

**In plain words:** Adds up the area under f(x) times sin(omega x), from 0 to infinity. Use it for a decaying signal measured against a sine wave.

**Call:** `r = ricemath.quad.ooura_sin(f, omega, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| omega | double scalar | 1/X | Angular frequency of the sine wave | Finite and above 0 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for omega that is not finite and above 0; correct omega. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Decay of a signal with time in s, against a 2 rad/s wave.
r = ricemath.quad.ooura_sin(@(t) exp(-t), 2, o);
fprintf('Area: %.6f\n', r.value);
```

```text
Area: 0.400000
```

**Method:** Ooura double exponential rule for Fourier integrals.

### `ooura_cos`

**In plain words:** Adds up the area under f(x) times cos(omega x), from 0 to infinity. Use it for a decaying signal measured against a cosine wave.

**Call:** `r = ricemath.quad.ooura_cos(f, omega, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| omega | double scalar | 1/X | Angular frequency of the cosine wave | Finite and above 0 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for omega that is not finite and above 0; correct omega. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Decay of a signal with time in s, against a 2 rad/s wave.
r = ricemath.quad.ooura_cos(@(t) exp(-t), 2, o);
fprintf('Area: %.6f\n', r.value);
```

```text
Area: 0.200000
```

**Method:** Ooura double exponential rule for Fourier integrals.

### `cauchy_pv`

**In plain words:** Adds up the area under f(x) / (x - c) from a to b, when the pole c lies between a and b. The jump at c cancels from the two sides. f does not include the factor 1 / (x - c).

**Call:** `r = ricemath.quad.cauchy_pv(f, a, b, c, limit, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X, without the factor 1 / (x - c) | Return one finite real numeric scalar |
| a | double scalar | X | Lower end | Finite, below b |
| b | double scalar | X | Upper end | Finite |
| c | double scalar | X | The pole | Finite, not equal to a or b |
| limit | double scalar | 1 | Most steps | 50, 200 or 1000 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for bad options, an end that is not finite, a not below b, or c equal to a or b; correct the input. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity at c or at a sample. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors). Only double values are offered here, so the float version of the C function has no MATLAB call.

**Example:**

```matlab
o = ricemath.quad.options_default();
% f is 1 on 0 to 1 s with the pole at 0.25 s.
r = ricemath.quad.cauchy_pv(@(x) 1, 0, 1, 0.25, 200, o);
fprintf('Area: %.6f\n', r.value);
```

```text
Area: 1.098612
```

**Method:** Symmetric difference quotient around c, then the ordinary rule on the rest.

### `cauchy_pv_infinite`

**In plain words:** Adds up the area under f(x) / (x - c) over the whole line, from minus infinity to plus infinity. f does not include the factor 1 / (x - c).

**Call:** `r = ricemath.quad.cauchy_pv_infinite(f, c, limit, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X, without the factor 1 / (x - c) | Return one finite real numeric scalar |
| c | double scalar | X | The pole | Finite |
| limit | double scalar | 1 | Most steps | 50, 200 or 1000 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for bad options or a c that is not finite; correct the input. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity at c or at a sample. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors). Only double values are offered here, so the float version of the C function has no MATLAB call.

**Example:**

```matlab
o = ricemath.quad.options_default();
% A Lorentz line with the pole at 0.5 m.
r = ricemath.quad.cauchy_pv_infinite(@(x) 1 / (1 + x^2), 0.5, 200, o);
fprintf('Area: %.6f\n', r.value);
```

```text
Area: -1.256637
```

**Method:** Symmetric difference quotient around c, then the ordinary rule on the rest.

### `filon_sin`

**In plain words:** Adds up the area under f(x) times sin(omega x) between two points. Use it when the sine wave oscillates fast over the interval.

**Call:** `r = ricemath.quad.filon_sin(f, a, b, omega, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite |
| omega | double scalar | 1/X | Angular frequency of the sine wave | Finite |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for ends or omega that are not finite; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Ramp of 1 per m over 1 m, against a 3 rad/m wave.
r = ricemath.quad.filon_sin(@(x) x, 0, 1, 3, o);
fprintf('Area: %.6f\n', r.value);
```

```text
Area: 0.345677
```

**Method:** Filon-type rule on adaptive subintervals.

### `filon_cos`

**In plain words:** Adds up the area under f(x) times cos(omega x) between two points. Use it when the cosine wave oscillates fast over the interval.

**Call:** `r = ricemath.quad.filon_cos(f, a, b, omega, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one scalar double coordinate in X | Return one finite real numeric scalar |
| a, b | double scalars | X | Interval ends | Finite |
| omega | double scalar | 1/X | Angular frequency of the cosine wave | Finite |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double in X × Y units. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for ends or omega that are not finite; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Ramp of 1 per m over 1 m, against a 3 rad/m wave.
r = ricemath.quad.filon_cos(@(x) x, 0, 1, 3, o);
fprintf('Area: %.6f\n', r.value);
```

```text
Area: -0.174070
```

**Method:** Filon-type rule on adaptive subintervals.

### `cubature`

**In plain words:** Adds up the volume under a function of 2 to 8 variables on a box. Use it for a plain integral over a rectangle or a box.

**Call:** `r = ricemath.quad.cubature(f, dimension, lower, upper, limit, o)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one column vector of dimension doubles | Return one finite real numeric scalar |
| dimension | double scalar | 1 | Number of variables | 2 to 8 |
| lower, upper | double vectors | X | Box corners, one value per variable | Finite; each of length dimension |
| limit | double scalar | 1 | Maximum stored boxes | 25, 50 or 100 |
| o | scalar struct | mixed | Accuracy settings | See Accuracy; all three fields are required |

**Result:** Scalar struct: `value` is the integral and `abserr` is its absolute error estimate, both double. `evaluations` counts callback calls and `steps` counts steps; both are uint32 with unit 1. `status` is a double scalar code with unit 1; 0 means the error goal was met. See [Errors](#errors).

**Errors:** `ricemath:quad:invalid_input` for a dimension, limit or box outside the table limits; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
o = ricemath.quad.options_default();
% Product of two lengths in m over a 2 m by 3 m plate.
r = ricemath.quad.cubature(@(x) x(1) * x(2), 2, [0 0], [2 3], 50, o);
fprintf('Total: %.6f\n', r.value);
```

```text
Total: 9.000000
```

**Method:** Adaptive Genz-Malik rule.

### `triangle_sym2`

**In plain words:** Adds up a function of two variables over a triangle with a fixed degree 2 rule. Use it for a smooth function on a small triangle.

**Call:** `v = ricemath.quad.triangle_sym2(f, vertices)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one column vector of 2 doubles | Return one finite real numeric scalar |
| vertices | double vector | X | Three corners, 2 values each, in order x1 y1 x2 y2 x3 y3 | 6 finite values |

**Result:** Double scalar in X² × Y units.

**Errors:** `ricemath:quad:invalid_input` for a wrong vertices length or a non-finite value; correct the vertices. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
% Sum of x and y over the triangle with corners (0,0), (1,0) and (0,1) in m.
v = ricemath.quad.triangle_sym2(@(x) x(1) + x(2), [0 0 1 0 0 1]);
fprintf('Total: %.6f\n', v);
```

```text
Total: 0.333333
```

**Method:** Symmetric degree 2 rule.

### `tetrahedron_sym2`

**In plain words:** Adds up a function of three variables over a tetrahedron with a fixed degree 2 rule. Use it for a smooth function on a small solid.

**Call:** `v = ricemath.quad.tetrahedron_sym2(f, vertices)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one column vector of 3 doubles | Return one finite real numeric scalar |
| vertices | double vector | X | Four corners, 3 values each, in order | 12 finite values |

**Result:** Double scalar in X³ × Y units.

**Errors:** `ricemath:quad:invalid_input` for a wrong vertices length or a non-finite value; correct the vertices. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
% Sum of x, y and z over the unit corner tetrahedron in m.
corners = [0 0 0 1 0 0 0 1 0 0 0 1];
v = ricemath.quad.tetrahedron_sym2(@(x) x(1) + x(2) + x(3), corners);
fprintf('Total: %.6f\n', v);
```

```text
Total: 0.125000
```

**Method:** Symmetric degree 2 rule.

### `triangle_gauss`

**In plain words:** Adds up a function of two variables over a triangle with a Gauss rule of the order you choose. Use it when the function needs a higher degree than triangle_sym2.

**Call:** `v = ricemath.quad.triangle_gauss(f, vertices, order)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one column vector of 2 doubles | Return one finite real numeric scalar |
| vertices | double vector | X | Three corners, 2 values each, in order x1 y1 x2 y2 x3 y3 | 6 finite values |
| order | double scalar | 1 | Points per direction | A whole number of at least 1 |

**Result:** Double scalar in X² × Y units.

**Errors:** `ricemath:quad:invalid_input` for a wrong vertices length, a non-finite value or an unsupported order; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
% Sum of x and y over the triangle with corners (0,0), (1,0) and (0,1) in m.
v = ricemath.quad.triangle_gauss(@(x) x(1) + x(2), [0 0 1 0 0 1], 3);
fprintf('Total: %.6f\n', v);
```

```text
Total: 0.333333
```

**Method:** Gauss rule mapped to the triangle.

### `tetrahedron_gauss`

**In plain words:** Adds up a function of three variables over a tetrahedron with a Gauss rule of the order you choose. Use it when the function needs a higher degree than tetrahedron_sym2.

**Call:** `v = ricemath.quad.tetrahedron_gauss(f, vertices, order)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| f | function_handle | Y | Value for one column vector of 3 doubles | Return one finite real numeric scalar |
| vertices | double vector | X | Four corners, 3 values each, in order | 12 finite values |
| order | double scalar | 1 | Points per direction | A whole number of at least 1 |

**Result:** Double scalar in X³ × Y units.

**Errors:** `ricemath:quad:invalid_input` for a wrong vertices length, a non-finite value or an unsupported order; correct those inputs. `ricemath:quad:non_finite_value` if the callback returns NaN or infinity. `ricemath:quad:callback` for a nonnumeric, complex or nonscalar callback result. Errors raised by your callback keep their own identifiers. See [Errors](#errors).

**Example:**

```matlab
% Sum of x, y and z over the unit corner tetrahedron in m.
corners = [0 0 0 1 0 0 0 1 0 0 0 1];
v = ricemath.quad.tetrahedron_gauss(@(x) x(1) + x(2) + x(3), corners, 3);
fprintf('Total: %.6f\n', v);
```

```text
Total: 0.125000
```

**Method:** Gauss rule mapped to the tetrahedron.

### `weights_trapezoid_x`

**In plain words:** Gives the weight of each sample in the trapezoid sum when the distance between values changes. Multiply each weight by its y and add to get the area.

**Call:** `w = ricemath.quad.weights_trapezoid_x(x)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |

**Result:** Double column vector with one weight for each x, in X units.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
w = ricemath.quad.weights_trapezoid_x(x);
fprintf('Weights: %s\n', mat2str(w.'));
```

```text
Weights: [0.5 1.5 1.5 0.5]
```

**Method:** Each weight is half of the sum of the two strips next to the sample.

### `cumulative_trapezoid_x`

**In plain words:** Gives the running area under a line of measured values when the distance between values changes. Use it for the total so far at each reading.

**Call:** `c = ricemath.quad.cumulative_trapezoid_x(x, y)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| y | double vector | Y | Measured values | Finite; same element count as x |

**Result:** Double column vector with one value for each x. The first value is zero. The last value is the area that `trapezoid_x` gives.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
y = [1, 2, 4, 3];
c = ricemath.quad.cumulative_trapezoid_x(x, y);
fprintf('Running area: %s\n', mat2str(c.'));
```

```text
Running area: [0 1.5 7.5 11]
```

**Method:** Joins adjacent samples with straight lines and adds each strip to the total so far.

### `cumulative_trapezoid`

**In plain words:** Gives the running area under a line of measured values that are the same distance apart.

**Call:** `c = ricemath.quad.cumulative_trapezoid(y, dx)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| y | double vector | Y | Measured values | Nonempty and finite |
| dx | double scalar | X | Spacing between adjacent samples | Finite |

**Result:** Double column vector with one value for each y. The first value is zero.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
y = [1, 2, 4, 3];
c = ricemath.quad.cumulative_trapezoid(y, 0.5);
fprintf('Running area: %s\n', mat2str(c.'));
```

```text
Running area: [0 0.75 2.25 4]
```

**Method:** Joins adjacent samples with straight lines and adds each strip to the total so far.

### `weights_simpson_x`

**In plain words:** Gives the weight of each sample in the Simpson sum when the distance between values changes.

**Call:** `w = ricemath.quad.weights_simpson_x(x)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |

**Result:** Double column vector with one weight for each x, in X units.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
w = ricemath.quad.weights_simpson_x(x);
fprintf('Sum of weights: %.4f\n', sum(w));
```

```text
Sum of weights: 4.0000
```

**Method:** Uses parabolic panels. The weights add up to the length of the range.

### `cumulative_simpson_x`

**In plain words:** Gives the running area under a line of measured values when the distance between values changes, with Simpson panels.

**Call:** `c = ricemath.quad.cumulative_simpson_x(x, y)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| y | double vector | Y | Measured values | Finite; same element count as x |

**Result:** Double column vector with one value for each x. The first value is zero.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
y = [1, 2, 4, 3];
c = ricemath.quad.cumulative_simpson_x(x, y);
fprintf('Running area: %s\n', mat2str(c.', 5));
```

```text
Running area: [0 1.5 7.5 11.111]
```

**Method:** Adds the area of each Simpson panel to the total so far.

### `weights_between`

**In plain words:** Gives the weight of each sample for the area between two limits. Samples outside the limits get weight zero.

**Call:** `w = ricemath.quad.weights_between(x, a, b)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| a | double scalar | X | Lower limit | Finite |
| b | double scalar | X | Upper limit | Finite |

**Result:** Double column vector with one weight for each x.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
w = ricemath.quad.weights_between(x, 0.5, 3.5);
fprintf('Weights: %s\n', mat2str(w.', 5));
```

```text
Weights: [0.125 1.375 1.375 0.125]
```

**Method:** Cuts the trapezoid strips at the two limits.

### `simpson_x`

**In plain words:** Adds up the area under a line of measured values with Simpson panels when the distance between values changes.

**Call:** `water = ricemath.quad.simpson_x(x, y)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| y | double vector | Y | Measured values | Finite; same element count as x |

**Result:** Double scalar area in X × Y units.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
y = [1, 2, 4, 3];
water = ricemath.quad.simpson_x(x, y);
fprintf('Area: %.4f\n', water);
```

```text
Area: 11.1111
```

**Method:** Uses parabolic panels. No error estimate is returned.

### `trapezoid_x_u`

**In plain words:** Adds up the area under measured values with the trapezoid rule, and tells you how sure it is when each y has an uncertainty.

**Call:** `r = ricemath.quad.trapezoid_x_u(x, y, u_y)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| y | double vector | Y | Measured values | Finite; same element count as x |
| u_y | double vector | Y | Standard deviation of each y | Finite and not negative; same element count as y |

**Result:** Struct with `value` (area, X × Y units) and `uncertainty` (standard deviation of the area, same units).

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
y = [1, 2, 4, 3];
u = [0.1, 0.1, 0.2, 0.1];
r = ricemath.quad.trapezoid_x_u(x, y, u);
fprintf('Area: %.4f +/- %.4f\n', r.value, r.uncertainty);
```

```text
Area: 11.0000 +/- 0.3428
```

**Method:** Adds the weighted uncertainties of the y values in quadrature. The x values are exact.

### `simpson_x_u`

**In plain words:** Adds up the area under measured values with Simpson panels, and tells you how sure it is when each y has an uncertainty.

**Call:** `r = ricemath.quad.simpson_x_u(x, y, u_y)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| y | double vector | Y | Measured values | Finite; same element count as x |
| u_y | double vector | Y | Standard deviation of each y | Finite and not negative; same element count as y |

**Result:** Struct with `value` and `uncertainty`, as for `trapezoid_x_u`.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
y = [1, 2, 4, 3];
u = [0.1, 0.1, 0.2, 0.1];
r = ricemath.quad.simpson_x_u(x, y, u);
fprintf('Area: %.4f +/- %.4f\n', r.value, r.uncertainty);
```

```text
Area: 11.1111 +/- 0.3500
```

**Method:** Adds the weighted uncertainties of the y values in quadrature. The x values are exact.

### `integral_u_cov`

**In plain words:** Adds up weighted values and gives the uncertainty from a full covariance matrix of the values.

**Call:** `r = ricemath.quad.integral_u_cov(weights, y, cov)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| weights | double vector | X | Weight of each sample | Finite |
| y | double vector | Y | Measured values | Finite; same element count as weights |
| cov | double vector | Y² | Covariance matrix, n × n values row by row | Finite; n × n values |

**Result:** Struct with `value` and `uncertainty`.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
r = ricemath.quad.integral_u_cov([1, 2, 1], [1, 2, 3], eye(3));
fprintf('Value: %.4f +/- %.4f\n', r.value, r.uncertainty);
```

```text
Value: 8.0000 +/- 2.4495
```

**Method:** The value is the sum of weight times y. The uncertainty is the square root of w'Cw.

### `integral_u_with_common`

**In plain words:** Adds up weighted values when each y has an uncertainty and all y share one more uncertainty.

**Call:** `r = ricemath.quad.integral_u_with_common(weights, y, u_y, u_common)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| weights | double vector | X | Weight of each sample | Finite |
| y | double vector | Y | Measured values | Finite; same element count as weights |
| u_y | double vector | Y | Standard deviation of each y | Finite and not negative; same element count as y |
| u_common | double scalar | Y | Uncertainty that all y share | Finite and not negative |

**Result:** Struct with `value` and `uncertainty`.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
r = ricemath.quad.integral_u_with_common([1, 2, 1], [1, 2, 3], [0.1, 0.1, 0.1], 0.2);
fprintf('Value: %.4f +/- %.4f\n', r.value, r.uncertainty);
```

```text
Value: 8.0000 +/- 0.8367
```

**Method:** Adds the own uncertainties in quadrature, and the shared one in full correlation.

### `trapezoid_xy_u`

**In plain words:** Adds up the area under measured values with the trapezoid rule when both x and y have uncertainties.

**Call:** `r = ricemath.quad.trapezoid_xy_u(x, u_x, y, u_y)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| u_x | double vector | X | Standard deviation of each x | Finite and not negative; same element count as x |
| y | double vector | Y | Measured values | Finite; same element count as x |
| u_y | double vector | Y | Standard deviation of each y | Finite and not negative; same element count as y |

**Result:** Struct with `value` and `uncertainty`.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
x = [0, 1, 3, 4];
y = [1, 2, 4, 3];
u = [0.1, 0.1, 0.2, 0.1];
r = ricemath.quad.trapezoid_xy_u(x, 0.1 * ones(1, 4), y, u);
fprintf('Area: %.4f +/- %.4f\n', r.value, r.uncertainty);
```

```text
Area: 11.0000 +/- 0.5362
```

**Method:** Adds the uncertainties of x and y in quadrature through the partial derivatives of the sum.

### `peak_area_with_baseline`

**In plain words:** Gives the area of a peak above a straight baseline found from samples next to the peak, with its uncertainty.

**Call:** `r = ricemath.quad.peak_area_with_baseline(x, y, u_y, i_start, i_end, n_base)`. Arrays flatten in column order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | double vector | X | Coordinates in supplied order | Finite and rising; at least 2 values |
| y | double vector | Y | Measured values | Finite; same element count as x |
| u_y | double vector | Y | Standard deviation of each y | Finite and not negative; same element count as y |
| i_start | integer | - | First index of the peak, from zero | Less than i_end |
| i_end | integer | - | Last index of the peak, from zero | Less than the element count |
| n_base | integer | - | Samples at each side used for the baseline | At least 1 |

**Result:** Struct with `value` and `uncertainty`.

**Errors:** `ricemath:quad:invalid_input` for empty data, non-finite data, unequal lengths, or the wrong argument class or shape; supply matching finite double data. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See [Errors](#errors).

**Example:**

```matlab
r = ricemath.quad.peak_area_with_baseline(0:9, [1 1 1 4 6 4 1 1 1 1], 0.1 * ones(1, 10), 3, 6, 3);
fprintf('Peak: %.4f +/- %.4f\n', r.value, r.uncertainty);
```

```text
Peak: 8.0000 +/- 0.1732
```

**Method:** Fits a line to the baseline samples and subtracts it from the trapezoid area of the peak.

## Errors

With one output, a C error throws `ricemath:quad:<kind_name>`.
With two outputs, a C error returns `result = []` and an `err` struct.
On success, `err = []`. Input class, shape and argument count errors always throw.
Callback errors also throw in both forms.

Use two outputs when you want to inspect a C error without an exception.
This example requests an unsupported rule size for a pump-flow calculation:

```matlab
[water, err] = ricemath.quad.gauss_legendre(@(t) 3 + 0.12*t, 0, 10, 0);
if ~isempty(err)
    fprintf('Error: %s; no result: %d\n', err.kind_name, isempty(water));
end
```

```text
Error: invalid_input; no result: 1
```

Use `try` and `catch` as well if you need to handle input-shape or callback errors.
The [quick start](#quick-start) shows this form.

| Identifier suffix | Cause | Action |
| --- | --- | --- |
| `invalid_input` | Invalid inputs or options | Correct the input limits in the function table. |
| `non_finite_value` | Callback returned NaN or infinity | Supply a finite callback value at every sampled point. |
| `callback` | Callback returned a nonnumeric, complex or nonscalar value | Return one real numeric scalar. |
| `null_pointer` | Invalid pointer at the C boundary | Rebuild matching wrappers and gateway; report the call if it persists. |
| `panic` | C library caught a Rust panic | Report the call and library version. |
| `unknown_error` | C library reported an unknown error | Report the call and library version. |

User callback exceptions keep their original identifier. Missing MEX binaries and host
memory failures use MATLAB or Octave's own errors. Check the installation path first.

`err.status` is the full C error code, with no physical unit.
It equals `kind + 256*(position + 1)` for a named argument.
Positions start at zero in the C signature, including context and output arguments.
Errors without a named argument use the kind alone.
Use `error_kind` or `error_kind_name` to decode a full code.
Use `code_name` only on the extracted kind.

The other error fields are `kind_name`, `message`, `field`, `reason`,
`expected`, `found`, `index`, `expected_value` and `found_value`.
Text fields describe the input and cause. Optional numeric fields are empty when unset.
Counts and indexes use uint64; indexes start at zero.
Value fields use double and the units of the reported input.

An integral's `status` is a separate stop code. It is not a C call error:

| Status | Name | Action |
| --- | --- | --- |
| 0 | `converged` | The estimated error meets the tolerance. |
| 1 | `subdivision_limit` | Increase limit to the next supported capacity, or split the interval. |
| 2 | `roundoff` | Relax the tolerance or rescale the problem. |
| 3 | `bad_integrand` | Inspect the curve near difficult points. |
| 4 | `no_convergence` | Split the interval or choose another method. |
| 5 | `divergent` | Check that the integral exists. |
| 6 | `evaluation_limit` | Increase o.max_evaluations. |
| Other | `unknown` | Check the loaded library version. |

A nonzero stop status still returns the best value and its estimated error.
Check it before you use the value.

## Number types

All integration, sampled-data and sequence calls use double arithmetic.
Supply real full double numeric arguments, except for the numeric fields of `o`.
Callbacks receive a double scalar. Their real numeric scalar result converts to double.
Arrays flatten in column order; use vectors to make the order clear.
Metadata calls with one input also accept single arrays and preserve shape.
Their numeric output preserves the input class. Text output is a character array for
one element, or a cell array with the input shape otherwise.

`options_default_f32` returns single tolerances. It does not enable single integration.
The MATLAB and Octave wrappers have the same function signatures and result fields.

## Accuracy

The adaptive methods aim for `abserr <= max(o.epsabs, o.epsrel*abs(r.value))`.
`epsabs` has integral units; `epsrel` has no unit.
Both must be finite and at least zero.
If `epsabs` is zero, double integration needs
`epsrel >= max(50*eps(1.0), 0.5e-28)`.
Supply an integer `max_evaluations` from 1 to 4294967295.
Start with `options_default()` and change only the fields you need.

Error estimates are not guarantees. Check a difficult integral with a tighter tolerance
or a second method. Gauss-Legendre and the sampled-data functions return no error estimate.
Measurement error is separate from numerical error.
For qagp, give the known rough points in the direction from a to b.
For infinite ranges, the curve must fall fast enough for its integral to exist.

## Release notes

The current library version is 0.1.2. The MATLAB and Octave binding is available from
this source checkout. There is no separate MATLAB or Octave release date.
See the [release history](../CHANGELOG.md) for library changes.

## Help

Use `help ricemath.quad.qags` for a wrapper's calling convention.
See the [function guide](pages/functions.md) to choose a method and the
[C API](c-api.md) for the underlying return codes.
Report problems at the [project issue tracker](https://github.com/ricemath/ricemath-quad/issues).
Include the library version, MATLAB or Octave version, operating system, and a small call.

## Technical notes

The namespace uses one MEX gateway to the Rust C library.
Library transcendental operations use libm. Host callback functions such as `exp` can
round differently between MATLAB and Octave.
The checked outputs on this page use the displayed print precision.
See [provenance](../PROVENANCE.md) for algorithm sources and their reading status.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
