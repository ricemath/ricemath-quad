# ricemath-quad for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | <<cut 1465 chars by kit>>

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds i <<cut 263 chars by kit>>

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

### `options_default`

**In plain words:** Makes the default accuracy settings. Use these settings as the starting point for an integration.

**Call:** `o = ricemath.quad.options_default()`. Change fields before integration.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| None | — | — | No inputs | Use empty parentheses |

**Result:** Scalar struct: `epsabs` and `epsrel` are `double` scalars, initially 1.49e-08. `epsabs` has X × Y units; `epsrel` has unit 1. `max_evaluations` is `uint32`, initially 100000 calls.

**Errors:** `ricemath:quad:invalid_input` for arguments supplied to this no-input call. Call it with empty parentheses. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See <<cut 19 chars by kit>>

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

**Errors:** `ricemath:quad:invalid_input` for arguments supplied to this no-input call. Call it with empty parentheses. The C boundary can also report `ricemath:quad:null_pointer`, `ricemath:quad:panic` or `ricemath:quad:unknown_error`. See <<cut 19 chars by kit>>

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
| code | double or single array | 1 | Error kind; 0, 2, 3, 5, 6 or 7 | Integer from -2147483648 t
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 37170 bytes)
