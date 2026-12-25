# ricemath-quad, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

ricemath-quad finds integrals: the area under a curve. In Excel, it gives you functions in the namespace `QUAD`. You type them in a cell, for example `=QUAD.TRAPEZOID(A1:A10, 0.5)`. They work on measured values in cells: values that are the same distance apart, values with their own positions, and the limit of a series of terms.

The add-in is a set of Office custom functions. Excel runs them as a WebAssembly module. This is the same Rust code as in the Rust library, so the results are the same, bit for bit.

## Install

There is no package in a registry. There is no AppSource listing and no npm package. You build the add-in from a checkout of this repository and load it by hand. There is no XLL file (the older Excel add-in file type) today.

Which one to choose: use this Office add-in. It runs in Excel versions that support custom functions and a shared runtime (a runtime that stays loaded between calls).

These are owner steps: you do them by hand, on your own machine. Run them from the root of the checkout.

1. Install the Rust target and build the module as described in [the wasm document](https://github.com/ricemath/ricemath-quad/blob/main/docs/wasm.md#build). The add-in builder expects the module at `target/wasm/ricemath_quad_wasm.wasm`.
2. Put the TypeScript tools on `PATH` (see the technical notes), then run:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder reports a skipped module copy if the wasm file is absent. A working add-in needs `target/excel/dist/excel/src/ricemath_quad_wasm.wasm`.
3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a certificate that the Excel host trusts. Keep the directory tree. The page is `https://localhost:3000/excel/src/functions.html`, the script is `/excel/src/register.js`, and the metadata is `/excel/generated/functions.json`. These URLs are for local tests, not published addresses.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/excel/manifest.xml`. Let the page load before you type a formula.
5. As an extra check, with network access and the validator installed, run `office-addin-manifest validate target/excel/dist/excel/manifest.xml`. The gate does not run this check. It does not prove that Excel loads the add-in.

There is no import line. After the upload, the `QUAD` functions are in every workbook.

## Quick start

Type a formula in a cell. Excel shows the result. The program below runs seven formulas outside Excel and prints what the cells show. Each line has the formula, `=>`, and the cell value. The first five lines give a result. The sixth line shows an error that you can cause: the two ranges have different lengths. The seventh line shows how the add-in maps another failure.

Run it from the root of the checkout:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_quad_wasm.wasm
```

Numbers use 12 significant digits. ` | ` separates the cells of a spilled row. The formulas use English Excel array constants (semicolons separate rows). Your Excel may use other separators.

<!-- expected output of excel/examples/example.ts -->
```text
=QUAD.TRAPEZOID({0;1;4},1) => 3.00000000000
=QUAD.TRAPEZOID_X({0;1;3},{0;1;9}) => 10.5000000000
=QUAD.SIMPSON({0;1;4},1) => 2.66666666667
=QUAD.DEFAULTS() => 1.49000000000e-8 | 1.49000000000e-8 | 100000.000000
=QUAD.EPSILON_LIMIT({1;1.5;1.75;1.875;1.9375;1.96875}) => 2.00000000000 | 2.00000000000
=QUAD.TRAPEZOID_X({0;1},{2}) => #NUM!: invalid input: coordinates and samples must have equal lengths
=QUAD.WEIGHTS_TRAPEZOID_X({0;1;3}) => 0.500000000000; 1.50000000000; 1.00000000000
=QUAD.CUMULATIVE_TRAPEZOID_X({0;1;3},{1;2;4}) => 0.00000000000; 1.50000000000; 7.50000000000
=QUAD.CUMULATIVE_TRAPEZOID({1;2;4},1) => 0.00000000000; 1.50000000000; 4.50000000000
=QUAD.WEIGHTS_SIMPSON_X({0;1;3}) => 0.00000000000; 2.25000000000; 0.750000000000
=QUAD.SIMPSON_X({0;1;3},{1;2;4}) => 7.50000000000
=QUAD.CUMULATIVE_SIMPSON_X({0;1;3},{1;2;4}) => 0.00000000000; 1.50000000000; 7.50000000000
=QUAD.WEIGHTS_BETWEEN({0;1;3},0.5,2) => 0.125000000000; 1.12500000000; 0.250000000000
=QUAD.TRAPEZOID_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1}) => 7.50000000000 | 0.187082869339
=QUAD.SIMPSON_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1}) => 7.50000000000 | 0.237170824513
=QUAD.INTEGRAL_U_COV({0.5;1.5;1},{1;2;4},{0.01,0,0;0,0.01,0;0,0,0.01}) => 7.50000000000 | 0.187082869339
=QUAD.INTEGRAL_U_WITH_COMMON({0.5;1.5;1},{1;2;4},{0.1;0.1;0.1},0.05) => 7.50000000000 | 0.239791576166
=QUAD.TRAPEZOID_XY_U({0;1;3},{0.01;0.01;0.01},{1;2;4},{0.1;0.1;0.1}) => 7.50000000000 | 0.190656759649
=QUAD.PEAK_AREA_WITH_BASELINE({0;1;2;3;4},{1;1;3;1;1},{0.1;0.1;0.1;0.1;0.1},1,3,1) => 2.00000000000 | 0.122474487139
=QUAD.WEIGHTS_TRAPEZOID_X({0;1;1}) => #NUM!: invalid input: coordinates must rise strictly
=QUAD.TRAPEZOID({0;1;4},1) [injected wrapper failure] => #VALUE!: unknown_error (code 7): example wrapper failure
```

## Functions

The namespace is `QUAD`. All calculations use double precision. Let X be the unit of the horizontal axis, Y the unit of the samples, and I = X × Y the unit of an integral. The library does not know physical units: you choose them.

| Excel name | Call | Result |
| --- | --- | --- |
| [`QUAD.TRAPEZOID`](#quadtrapezoid) | `=QUAD.TRAPEZOID(y, dx)` | Integral (I) |
| [`QUAD.TRAPEZOID_X`](#quadtrapezoid_x) | `=QUAD.TRAPEZOID_X(x, y)` | Integral (I) |
| [`QUAD.SIMPSON`](#quadsimpson) | `=QUAD.SIMPSON(y, dx)` | Integral (I) |
| [`QUAD.DEFAULTS`](#quaddefaults) | `=QUAD.DEFAULTS()` | One row of three cells |
| [`QUAD.EPSILON_LIMIT`](#quadepsilon_limit) | `=QUAD.EPSILON_LIMIT(terms)` | One row of two cells |
| [`QUAD.WEIGHTS_TRAPEZOID_X`](#quadweights_trapezoid_x) | `=QUAD.WEIGHTS_TRAPEZOID_X(x)` | One column of cells |
| [`QUAD.CUMULATIVE_TRAPEZOID_X`](#quadcumulative_trapezoid_x) | `=QUAD.CUMULATIVE_TRAPEZOID_X(x, y)` | One column of cells |
| [`QUAD.CUMULATIVE_TRAPEZOID`](#quadcumulative_trapezoid) | `=QUAD.CUMULATIVE_TRAPEZOID(y, dx)` | One column of cells |
| [`QUAD.WEIGHTS_SIMPSON_X`](#quadweights_simpson_x) | `=QUAD.WEIGHTS_SIMPSON_X(x)` | One column of cells |
| [`QUAD.SIMPSON_X`](#quadsimpson_x) | `=QUAD.SIMPSON_X(x, y)` | Integral (I) |
| [`QUAD.CUMULATIVE_SIMPSON_X`](#quadcumulative_simpson_x) | `=QUAD.CUMULATIVE_SIMPSON_X(x, y)` | One column of cells |
| [`QUAD.WEIGHTS_BETWEEN`](#quadweights_between) | `=QUAD.WEIGHTS_BETWEEN(x, a, b)` | One column of cells |
| [`QUAD.TRAPEZOID_X_U`](#quadtrapezoid_x_u) | `=QUAD.TRAPEZOID_X_U(x, y, u_y)` | One row of two cells: value and uncertainty |
| [`QUAD.SIMPSON_X_U`](#quadsimpson_x_u) | `=QUAD.SIMPSON_X_U(x, y, u_y)` | One row of two cells: value and uncertainty |
| [`QUAD.INTEGRAL_U_COV`](#quadintegral_u_cov) | `=QUAD.INTEGRAL_U_COV(weights, y, cov)` | One row of two cells: value and uncertainty |
| [`QUAD.INTEGRAL_U_WITH_COMMON`](#quadintegral_u_with_common) | `=QUAD.INTEGRAL_U_WITH_COMMON(weights, y, u_y, u_common)` | One row of two cells: value and uncertainty |
| [`QUAD.TRAPEZOID_XY_U`](#quadtrapezoid_xy_u) | `=QUAD.TRAPEZOID_XY_U(x, u_x, y, u_y)` | One row of two cells: value and uncertainty |
| [`QUAD.PEAK_AREA_WITH_BASELINE`](#quadpeak_area_with_baseline) | `=QUAD.PEAK_AREA_WITH_BASELINE(x, y, u_y, i_start, i_end, n_base)` | One row of two cells: value and uncertainty |

A range is read row by row. Use one row or one column when the order matters. Excel ranges hold data, not functions. So the functions that need a function to call are not in Excel. This holds for the oscillating functions `ooura_sin`, `ooura_cos`, `filon_sin` and `filon_cos`, and for the cubature functions that take a function of 2 to 8 numbers. For those, use the [WebAssembly wrapper](https://github.com/ricemath/ricemath-quad/blob/main/docs/wasm.md).

Not in this language: adaptive_simpson cauchy_pv cauchy_pv_infinite exp_sinh filon_cos filon_sin gauss_kronrod gauss_legendre ooura_cos ooura_sin qag qagi qags romberg sinh_sinh tanh_sinh

### `QUAD.TRAPEZOID`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.
- **Call:** `=QUAD.TRAPEZOID(y, dx)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | cell or range of numbers | Y (unit of the samples) | The measured values | At least one value. Each must be a finite number. |
| `dx` | number | X (unit of the horizontal axis) | The distance between two values | Finite. It can be zero or negative. |

- **Result:** One number, in X × Y. It is the area.
- **Errors:** `#NUM!` when `y` is empty, a value is not finite, or `dx` is not finite. Give at least one finite value in `y` and a finite `dx`.
- **Example:**

```text
=QUAD.TRAPEZOID({0;1;4},1) => 3.00000000000
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `QUAD.TRAPEZOID_X`

- **In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.
- **Call:** `=QUAD.TRAPEZOID_X(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | cell or range of numbers | X | The position of each value. The order is used as given. | At least one value. Each must be finite. Repeats and decreases are allowed. |
| `y` | cell or range of numbers | Y | The measured values | Finite. It must have as many values as `x`. |

- **Result:** One number, in X × Y. It is the area.
- **Errors:** `#NUM!` when a range is empty, the two ranges have different lengths, or a value is not finite. Make both ranges the same length and remove text and error cells.
- **Example:**

```text
=QUAD.TRAPEZOID_X({0;1;3},{0;1;9}) => 10.5000000000
=QUAD.TRAPEZOID_X({0;1},{2}) => #NUM!: invalid input: coordinates and samples must have equal lengths
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `QUAD.SIMPSON`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.
- **Call:** `=QUAD.SIMPSON(y, dx)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | cell or range of numbers | Y | The measured values | At least one value. Each must be finite. |
| `dx` | number | X | The distance between two values | Finite. It can be zero or negative. |

- **Result:** One number, in X × Y. It is the area. With an even number of intervals of 4 or more, it uses Simpson's rule. With two samples it uses the trapezoid rule. For other counts it uses the end correction of the Rust library.
- **Errors:** `#NUM!` when `y` is empty, a value is not finite, or `dx` is not finite. Give at least one finite value in `y` and a finite `dx`.
- **Example:**

```text
=QUAD.SIMPSON({0;1;4},1) => 2.66666666667
```

- **Method:** It fits a parabola through each group of three values and adds the areas.

### `QUAD.DEFAULTS`

- **In plain words:** Gives the standard accuracy settings of the library. Use it to see the goal that the library uses when you give none.
- **Call:** `=QUAD.DEFAULTS()`
- **Inputs:**

None. This function takes no argument.

- **Result:** One row of three cells. It spills to the right, so keep the next two cells free. The cells are `epsabs` (absolute tolerance, X × Y), `epsrel` (relative tolerance, no unit) and `maxEvaluations` (the most calls, a count).
- **Errors:** None. It does not fail.
- **Example:**

```text
=QUAD.DEFAULTS() => 1.49000000000e-8 | 1.49000000000e-8 | 100000.000000
```

- **Method:** It reads the default settings of the Rust library.

### `QUAD.EPSILON_LIMIT`

- **In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.
- **Call:** `=QUAD.EPSILON_LIMIT(terms)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `terms` | cell or range of numbers | L (unit of the sequence) | The terms of the series, in the order you give them | At least one term. Each must be finite. |

- **Result:** One row of two cells. It spills to the right, so keep the next cell free. The first cell is the best guess of the limit (L). The second cell is the estimated absolute error (L). The largest finite double number as error means that the error is unknown.
- **Errors:** `#NUM!` when `terms` is empty or a term is not finite. Give at least one finite term. Each call starts a new table, so no state stays between cells.
- **Example:**

```text
=QUAD.EPSILON_LIMIT({1;1.5;1.75;1.875;1.9375;1.96875}) => 2.00000000000 | 2.00000000000
```

- **Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms in turn and returns the last result.

### `QUAD.WEIGHTS_TRAPEZOID_X`

- **In plain words:** Give the weight of each sample in the trapezoid area.
- **Call:** `=QUAD.WEIGHTS_TRAPEZOID_X(x)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |

- **Result:** One column: the weight of each sample, in X units.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.WEIGHTS_TRAPEZOID_X({0;1;3}) => 0.500000000000; 1.50000000000; 1.00000000000
=QUAD.WEIGHTS_TRAPEZOID_X({0;1;1}) => #NUM!: invalid input: coordinates must rise strictly
```

### `QUAD.CUMULATIVE_TRAPEZOID_X`

- **In plain words:** Give the running trapezoid area at uneven positions.
- **Call:** `=QUAD.CUMULATIVE_TRAPEZOID_X(x, y)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |

- **Result:** One column: the area from the first position to each position, in X times Y; the first cell is 0.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.CUMULATIVE_TRAPEZOID_X({0;1;3},{1;2;4}) => 0.00000000000; 1.50000000000; 7.50000000000
```

### `QUAD.CUMULATIVE_TRAPEZOID`

- **In plain words:** Give the running trapezoid area at equal spacing.
- **Call:** `=QUAD.CUMULATIVE_TRAPEZOID(y, dx)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `y` | cell or range of numbers | Sample values in Y units; at least one; finite. |
| `dx` | number | Spacing in X units; finite. |

- **Result:** One column: the area so far at each sample, in X times Y; the first cell is 0.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.CUMULATIVE_TRAPEZOID({1;2;4},1) => 0.00000000000; 1.50000000000; 4.50000000000
```

### `QUAD.WEIGHTS_SIMPSON_X`

- **In plain words:** Give the weight of each sample in the Simpson area at uneven positions.
- **Call:** `=QUAD.WEIGHTS_SIMPSON_X(x)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |

- **Result:** One column: the weight of each sample, in X units.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.WEIGHTS_SIMPSON_X({0;1;3}) => 0.00000000000; 2.25000000000; 0.750000000000
```

### `QUAD.SIMPSON_X`

- **In plain words:** Integrate samples at uneven positions with Simpson pairs.
- **Call:** `=QUAD.SIMPSON_X(x, y)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |

- **Result:** The integral, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.SIMPSON_X({0;1;3},{1;2;4}) => 7.50000000000
```

### `QUAD.CUMULATIVE_SIMPSON_X`

- **In plain words:** Give the running Simpson-type area at uneven positions.
- **Call:** `=QUAD.CUMULATIVE_SIMPSON_X(x, y)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |

- **Result:** One column: the area from the first position to each position, in X times Y; the first cell is 0.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.CUMULATIVE_SIMPSON_X({0;1;3},{1;2;4}) => 0.00000000000; 1.50000000000; 7.50000000000
```

### `QUAD.WEIGHTS_BETWEEN`

- **In plain words:** Give the trapezoid weights for the area between two limits.
- **Call:** `=QUAD.WEIGHTS_BETWEEN(x, a, b)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `a` | number | Lower limit in X units; not below the first position. |
| `b` | number | Upper limit in X units; above a; not above the last position. |

- **Result:** One column: the weight of each sample, in X units.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.WEIGHTS_BETWEEN({0;1;3},0.5,2) => 0.125000000000; 1.12500000000; 0.250000000000
```

### `QUAD.TRAPEZOID_X_U`

- **In plain words:** Integrate with the trapezoid rule and give the exact uncertainty.
- **Call:** `=QUAD.TRAPEZOID_X_U(x, y, u_y)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |
| `u_y` | cell or range of numbers | Standard uncertainty of each value in Y units; finite; not negative; as many as x. |

- **Result:** One row: the integral and its uncertainty, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.TRAPEZOID_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1}) => 7.50000000000 | 0.187082869339
```

### `QUAD.SIMPSON_X_U`

- **In plain words:** Integrate with Simpson pairs and give the exact uncertainty.
- **Call:** `=QUAD.SIMPSON_X_U(x, y, u_y)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |
| `u_y` | cell or range of numbers | Standard uncertainty of each value in Y units; finite; not negative; as many as x. |

- **Result:** One row: the integral and its uncertainty, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.SIMPSON_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1}) => 7.50000000000 | 0.237170824513
```

### `QUAD.INTEGRAL_U_COV`

- **In plain words:** Give the weighted sum and its uncertainty from a full covariance matrix.
- **Call:** `=QUAD.INTEGRAL_U_COV(weights, y, cov)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `weights` | cell or range of numbers | Weight of each sample in X units; finite. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as weights. |
| `cov` | cell or range of numbers | Covariance matrix of the values in Y squared; n by n; read row by row; not negative on the diagonal. |

- **Result:** One row: the integral and its uncertainty, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.INTEGRAL_U_COV({0.5;1.5;1},{1;2;4},{0.01,0,0;0,0.01,0;0,0,0.01}) => 7.50000000000 | 0.187082869339
```

### `QUAD.INTEGRAL_U_WITH_COMMON`

- **In plain words:** Give the weighted sum and its uncertainty with one shared uncertainty.
- **Call:** `=QUAD.INTEGRAL_U_WITH_COMMON(weights, y, u_y, u_common)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `weights` | cell or range of numbers | Weight of each sample in X units; finite. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as weights. |
| `u_y` | cell or range of numbers | Independent standard uncertainty of each value in Y units; finite; not negative. |
| `u_common` | number | Standard uncertainty shared by all values in Y units; finite; not negative. |

- **Result:** One row: the integral and its uncertainty, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.INTEGRAL_U_WITH_COMMON({0.5;1.5;1},{1;2;4},{0.1;0.1;0.1},0.05) => 7.50000000000 | 0.239791576166
```

### `QUAD.TRAPEZOID_XY_U`

- **In plain words:** Integrate with the trapezoid rule when positions and values are uncertain.
- **Call:** `=QUAD.TRAPEZOID_XY_U(x, u_x, y, u_y)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `u_x` | cell or range of numbers | Standard uncertainty of each position in X units; finite; not negative; as many as x. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |
| `u_y` | cell or range of numbers | Standard uncertainty of each value in Y units; finite; not negative; as many as x. |

- **Result:** One row: the integral and its uncertainty, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.TRAPEZOID_XY_U({0;1;3},{0.01;0.01;0.01},{1;2;4},{0.1;0.1;0.1}) => 7.50000000000 | 0.190656759649
```

### `QUAD.PEAK_AREA_WITH_BASELINE`

- **In plain words:** Give the area of a peak above a straight baseline, with its uncertainty.
- **Call:** `=QUAD.PEAK_AREA_WITH_BASELINE(x, y, u_y, i_start, i_end, n_base)`
- **Inputs:**

| Name | Type | Meaning and limits |
| --- | --- | --- |
| `x` | cell or range of numbers | Positions in X units; at least two; finite; rising strictly. |
| `y` | cell or range of numbers | Sample values in Y units; finite; as many as x. |
| `u_y` | cell or range of numbers | Standard uncertainty of each value in Y units; finite; not negative; as many as x. |
| `i_start` | number | First sample of the peak, counted from 0; below i_end. |
| `i_end` | number | Last sample of the peak, counted from 0; below the sample count. |
| `n_base` | number | Samples in each baseline group; at least 1; both groups must lie inside the data. |

- **Result:** One row: the peak area and its uncertainty, in X times Y.
- **Errors:** `#NUM!` for a bad range, a wrong length, a value that is not finite, a position that does not rise, or a negative uncertainty. The message names the input. Fix the range and enter the formula again.
- **Example:**

```text
=QUAD.PEAK_AREA_WITH_BASELINE({0;1;2;3;4},{1;1;3;1;1},{0.1;0.1;0.1;0.1;0.1},1,3,1) => 2.00000000000 | 0.122474487139
```

## Errors

When a function fails, the cell shows an error. Hover over the cell to read the message.

| Cell | Cause | What to correct |
| --- | --- | --- |
| `#NUM!` | The input is not valid: an empty range, a value that is not finite, or ranges of different lengths. | Fix the input range. The message starts with `invalid input:` and gives the reason. |
| `#VALUE!` | Any other failure of the module. The message has the code name, the code number and the reason. | Report it on the issues page with the formula. |

`#N/A` is not given by any function today. An error that is not a library failure is passed to Excel as it is.

## Number types

Excel uses `f64` only (double precision, about 15 to 16 digits). There is no single precision (`f32`) function in Excel. A sum and its error estimate use `f64` too.

Callback arithmetic has host-language rounding. In Excel, the cell formula that gives the integrand is calculated by Excel, so its rounding is the rounding of Excel.

## Accuracy

The tests compare the result of each function in the add-in with the result of the Rust library for the same input. They compare the `f64` bits and the error cells. The largest difference is zero bits: the results are the same. The accuracy of the numbers themselves is that of the Rust library. See the [Rust page](https://github.com/ricemath/ricemath-quad/blob/main/README.md) for its checks.

## Release notes

Newest first. Only changes that an Excel user can see.

- Next: 13 functions for sampled data with uncertainty, from `QUAD.WEIGHTS_TRAPEZOID_X` to `QUAD.PEAK_AREA_WITH_BASELINE`.
- No release. The Excel add-in has no version number and no registry package. You build it from a checkout. The [full CHANGELOG](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md) lists the releases of the other languages.

## Help

Questions and faults: [issues page](https://github.com/ricemath/ricemath-quad/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for maintainers.

### Units, precision and sources

Limits, break points and spacing use coordinate units X; samples use integrand units Y. Integrals, absolute errors and absolute tolerances use X × Y; relative tolerances, counts, orders and codes are dimensionless. Samples must be finite and nonempty, with matching coordinate lengths; spacing may be negative or zero.

Excel selects `f64` only. Core arithmetic, including sums and error estimates, uses the caller type. Gauss/Kronrod tables convert from f64 once (PLAN Q7). See `spec/*.yaml` and `PROVENANCE.md` for sources and reading status. Unread papers and books use `read: none`; absent locators use `missing`.

Nothing is published: no AppSource listing or npm package. The Office.js chain provides dispatch, fixture replay, generated metadata, a manifest, a shared runtime and the checked example. The XLL chain follows this chain.

### How it works

The manifest selects namespace `QUAD` and the long-lived shared runtime page `excel/src/functions.html`. The page loads Office.js and `register.js`. After `Office.onReady`, registration fetches `ricemath_quad_wasm.wasm` relative to that script, loads the wrapper, calls `setEngine`, installs the Excel error factory, and associates every metadata ID with its TypeScript function.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`. Check it with:

```sh
node excel/tools/addin.mjs functions-json --check
```

The build emits JavaScript with TypeScript and copies the metadata, page, manifest, wrapper and built module, preserving relative paths. The wrapper copies ranges into module memory and calls the C ABI in `capi/` through `wasm/`. The Rust core performs the computations with `libm`; the Excel layer adds no numerical algorithm or runtime dependency. Fixture replay compares the returned f64 bits and mapped errors with direct Rust results. It excludes callback rows.

Error mapping: a `QuadError` with `codeName` `invalid_input` or `no_value` gives `#NUM!` with the hover message `invalid input: ` and the reason. Any other `QuadError` gives `#VALUE!` with the wrapper message. A non-`QuadError` exception is passed through. The seventh example line injects a wrapper failure through `call` to show the `#VALUE!` mapping; a valid formula does not give it.

### The example program

The test compares the output above and this source with the executable example.

```ts
// eslint-disable-next-line <rule> -- <reason>
```

### Example source

The page check compares this block with the file.

<!-- source of excel/examples/example.ts -->
```ts
import { readFile } from "node:fs/promises";
import { load, QuadError } from "../../wasm/js/quad.js";
import { call, setEngine } from "../src/engine.ts";
import {
  defaults,
  epsilon_limit,
  simpson,
  trapezoid,
  trapezoid_x,
  weights_trapezoid_x,
  cumulative_trapezoid_x,
  cumulative_trapezoid,
  weights_simpson_x,
  simpson_x,
  cumulative_simpson_x,
  weights_between,
  trapezoid_x_u,
  simpson_x_u,
  integral_u_cov,
  integral_u_with_common,
  trapezoid_xy_u,
  peak_area_with_baseline,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: node excel/examples/example.ts <wasm path>");
setEngine(await load(await readFile(modulePath)));

function row(formula: string, calculate: () => number | number[][]): void {
  try {
    const value = calculate();
    const cell = (number: number): string => number.toPrecision(12);
    const result =
      typeof value === "number"
        ? cell(value)
        : value.map((r) => r.map(cell).join(" | ")).join("; ");
    console.log(`${formula} => ${result}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    if (error.name !== "#NUM!" && error.name !== "#VALUE!") throw error;
    console.log(`${formula} => ${error.name}: ${error.message}`);
  }
}

row("=QUAD.TRAPEZOID({0;1;4},1)", (): number => trapezoid([[0], [1], [4]], 1));
row("=QUAD.TRAPEZOID_X({0;1;3},{0;1;9})", (): number =>
  trapezoid_x([[0], [1], [3]], [[0], [1], [9]]),
);
row("=QUAD.SIMPSON({0;1;4},1)", (): number => simpson([[0], [1], [4]], 1));
row("=QUAD.DEFAULTS()", (): number[][] => defaults());
row("=QUAD.EPSILON_LIMIT({1;1.5;1.75;1.875;1.9375;1.96875})", (): number[][] =>
  epsilon_limit([[1], [1.5], [1.75], [1.875], [1.9375], [1.96875]]),
);
row("=QUAD.TRAPEZOID_X({0;1},{2})", (): number => trapezoid_x([[0], [1]], [[2]]));
row("=QUAD.WEIGHTS_TRAPEZOID_X({0;1;3})", (): number[][] => weights_trapezoid_x([[0], [1], [3]]));
row("=QUAD.CUMULATIVE_TRAPEZOID_X({0;1;3},{1;2;4})", (): number[][] =>
  cumulative_trapezoid_x([[0], [1], [3]], [[1], [2], [4]]),
);
row("=QUAD.CUMULATIVE_TRAPEZOID({1;2;4},1)", (): number[][] =>
  cumulative_trapezoid([[1], [2], [4]], 1),
);
row("=QUAD.WEIGHTS_SIMPSON_X({0;1;3})", (): number[][] => weights_simpson_x([[0], [1], [3]]));
row("=QUAD.SIMPSON_X({0;1;3},{1;2;4})", (): number => simpson_x([[0], [1], [3]], [[1], [2], [4]]));
row("=QUAD.CUMULATIVE_SIMPSON_X({0;1;3},{1;2;4})", (): number[][] =>
  cumulative_simpson_x([[0], [1], [3]], [[1], [2], [4]]),
);
row("=QUAD.WEIGHTS_BETWEEN({0;1;3},0.5,2)", (): number[][] =>
  weights_between([[0], [1], [3]], 0.5, 2),
);
row("=QUAD.TRAPEZOID_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1})", (): number[][] =>
  trapezoid_x_u([[0], [1], [3]], [[1], [2], [4]], [[0.1], [0.1], [0.1]]),
);
row("=QUAD.SIMPSON_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1})", (): number[][] =>
  simpson_x_u([[0], [1], [3]], [[1], [2], [4]], [[0.1], [0.1], [0.1]]),
);
row("=QUAD.INTEGRAL_U_COV({0.5;1.5;1},{1;2;4},{0.01,0,0;0,0.01,0;0,0,0.01})", (): number[][] =>
  integral_u_cov(
    [[0.5], [1.5], [1]],
    [[1], [2], [4]],
    [
      [0.01, 0, 0],
      [0, 0.01, 0],
      [0, 0, 0.01],
    ],
  ),
);
row("=QUAD.INTEGRAL_U_WITH_COMMON({0.5;1.5;1},{1;2;4},{0.1;0.1;0.1},0.05)", (): number[][] =>
  integral_u_with_common([[0.5], [1.5], [1]], [[1], [2], [4]], [[0.1], [0.1], [0.1]], 0.05),
);
row("=QUAD.TRAPEZOID_XY_U({0;1;3},{0.01;0.01;0.01},{1;2;4},{0.1;0.1;0.1})", (): number[][] =>
  trapezoid_xy_u([[0], [1], [3]], [[0.01], [0.01], [0.01]], [[1], [2], [4]], [[0.1], [0.1], [0.1]]),
);
row(
  "=QUAD.PEAK_AREA_WITH_BASELINE({0;1;2;3;4},{1;1;3;1;1},{0.1;0.1;0.1;0.1;0.1},1,3,1)",
  (): number[][] =>
    peak_area_with_baseline(
      [[0], [1], [2], [3], [4]],
      [[1], [1], [3], [1], [1]],
      [[0.1], [0.1], [0.1], [0.1], [0.1]],
      1,
      3,
      1,
    ),
);
row("=QUAD.WEIGHTS_TRAPEZOID_X({0;1;1})", (): number[][] => weights_trapezoid_x([[0], [1], [1]]));
// Inject an ABI failure to demonstrate the error mapping without a broken module.
row("=QUAD.TRAPEZOID({0;1;4},1) [injected wrapper failure]", (): number =>
  call((): never => {
    throw new QuadError(7, "unknown_error", "example wrapper failure");
  }),
);
```

### Lint and tests

Install host tools as an owner step; the gate never runs `npm install`:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different prefix. The package is private, uses erasable TypeScript and has no runtime dependency. A lint exception is one line with the rule and the reason: `// eslint-disable-next-line <rule> -- <reason>`.

Run `nice -n 10 tools/gate.sh`. Its Excel steps are: functions.json matches the JSDoc; `tsc --strict --noEmit`; eslint and prettier; manifest check; custom functions under Node over the wasm module (every `excel/tests/*.test.ts`); add-in build. Steps report `SKIPPED` when tools or the wasm build are absent.

To run only the documentation tests after the wasm module is built:

```sh
RICEMATH_QUAD_WASM="$PWD/target/wasm/ricemath_quad_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The documentation test checks every function ID, each output line, and that every function example in the sections above is a line of the real output of the example program. A changed output line fails and names its document line.
