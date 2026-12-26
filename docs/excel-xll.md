# ricemath-quad, Excel XLL add-in

The XLL is a native Excel add-in file. It gives the functions `QUAD.<ID>` in a cell, for example `=QUAD.TRAPEZOID(A1:A10, 0.5)`. It calls the C library of this repository, so the results are the same, bit for bit.

## Install

- It runs in 64-bit Excel for Windows only.
- The XLL is not signed.
- It is not published: there is no download site, no store listing and no package. You build it from a checkout.

### Build

Build the XLL with the mingw-w64 cross compiler and the Rust `x86_64-pc-windows-gnu` target. The output is `target/xll/ricemath_quad.xll`.

### Install and unblock

Do these steps by hand on your computer.

1. Copy `ricemath_quad.xll` to a trusted folder.
2. The add-in is never signed. If you got the file by download, right-click it, choose Properties, tick Unblock, and choose OK. Do this before you add it.
3. In Excel: File > Options > Add-ins > Excel Add-ins > Go > Browse, and choose the file.
4. Windows SmartScreen or Excel may warn that the add-in is unsigned. This is expected. Continue only if you built the file yourself or trust its source.

There is no signing step and no certificate placeholder in the build.

## Which route

- The Office.js add-in ([docs/excel.md](excel.md)) works where Office.js exists: Excel on the web, on Mac and on Windows.
- The XLL works in Excel for Windows desktop only. It needs no web server. It is faster on large sheets.
- Both use the same names `QUAD.<ID>`. Load only one of them.

## Functions

Each function takes a range of numbers (a column, a row or a block, read row by row) and returns one number, or an array where the table says so. The unit of the result is the unit of the samples times the unit of the coordinate.

| Excel name | Arguments | C function |
|---|---|---|
| `QUAD.TRAPEZOID` | `samples` (range, sample units), `dx` (number, coordinate units) | `rm_quad_trapezoid` |
| `QUAD.TRAPEZOID_X` | `x` (range, coordinate units), `y` (range, sample units) | `rm_quad_trapezoid_x` |
| `QUAD.SIMPSON` | `samples` (range, sample units), `dx` (number, coordinate units) | `rm_quad_simpson` |
| `QUAD.SIMPSON_X` | `x` (range, coordinate units), `y` (range, sample units) | `rm_quad_simpson_x` |
| `QUAD.WEIGHTS_TRAPEZOID_X` | `x` (range, coordinate units) | `rm_quad_weights_trapezoid_x` |
| `QUAD.WEIGHTS_SIMPSON_X` | `x` (range, coordinate units) | `rm_quad_weights_simpson_x` |
| `QUAD.CUMULATIVE_TRAPEZOID_X` | `x` (range, coordinate units), `y` (range, sample units) | `rm_quad_cumulative_trapezoid_x` |
| `QUAD.CUMULATIVE_SIMPSON_X` | `x` (range, coordinate units), `y` (range, sample units) | `rm_quad_cumulative_simpson_x` |
| `QUAD.CUMULATIVE_TRAPEZOID` | `y` (range, sample units), `dx` (number, coordinate units) | `rm_quad_cumulative_trapezoid` |
| `QUAD.WEIGHTS_BETWEEN` | `x` (range, coordinate units), `a`, `b` (numbers, coordinate units) | `rm_quad_weights_between` |
| `QUAD.TRAPEZOID_X_U` | `x` (range), `y` (range), `u_y` (range, standard deviation of each y) | `rm_quad_trapezoid_x_u` |
| `QUAD.SIMPSON_X_U` | `x` (range), `y` (range), `u_y` (range, standard deviation of each y) | `rm_quad_simpson_x_u` |
| `QUAD.INTEGRAL_U_COV` | `weights` (range), `y` (range), `cov` (range, n by n cells) | `rm_quad_integral_u_cov` |
| `QUAD.INTEGRAL_U_WITH_COMMON` | `weights` (range), `y` (range), `u_y` (range), `u_common` (number) | `rm_quad_integral_u_with_common` |
| `QUAD.TRAPEZOID_XY_U` | `x` (range), `u_x` (range), `y` (range), `u_y` (range) | `rm_quad_trapezoid_xy_u` |
| `QUAD.PEAK_AREA_WITH_BASELINE` | `x` (range), `y` (range), `u_y` (range), `i_start`, `i_end`, `n_base` (whole numbers) | `rm_quad_peak_area_with_baseline` |

The weights and running-integral functions return a column with one number for each sample. Enter them as array formulas, or let Excel spill the column. The functions that end in `_U` return one row with three cells: `value`, `std_dev` and `note`. The `value` is the same number as the plain function. The `std_dev` is the standard deviation of the value. The `note` is a short text that names the assumption about the uncertainties. `i_start` is the index of the first peak sample and `i_end` is the index after the last peak sample, both counted from 0. A fraction or a negative number in `i_start`, `i_end` or `n_base` gives `#NUM!`. For `cov`, give n by n cells, where n is the number of samples.

No function that takes a callback is in the XLL, because a cell cannot hold a function: `gauss_legendre`, `gauss_kronrod`, `qag`, `qags`, `qagi`, `qagp`, `cauchy_pv`, `cauchy_pv_infinite`, `tanh_sinh`, `exp_sinh`, `sinh_sinh`, `romberg`, `adaptive_simpson`, `ooura_sin`, `ooura_cos`, `filon_sin`, `filon_cos`, `cubature`, `triangle_sym2`, `tetrahedron_sym2`, `triangle_gauss` and `tetrahedron_gauss`. The functions that look up names, tables or options (`options_default`, `gauss_legendre_order_count`, `gauss_legendre_order`, `pair_points`, `code_name`, `error_kind`, `error_kind_name`, `status_name`, `version`) have no use in a cell. `epsilon_limit` takes a list of series terms and not a sample grid, and is not in the XLL.

These functions have no enum arguments, so there are no enum numbers to list.

## Errors

- `#NUM!`: the C library returned a status other than OK (for example `dx` is not a finite positive number, a sample is not finite, a range is empty, or `x` and `y` differ in length).
- `#VALUE!`: a cell is not a number, or Excel could not give the range.

## The declarations

The XLL needs the Excel C API types (`XLOPER12`, the callback numbers and the error codes). `excel-xll/src/xll_abi.h` holds our own text, written from the public reference. No Microsoft SDK file is in the tree and none is fetched. Because the declarations are our own text, they could differ from the real layout by mistake, so size checks pin the layout.

## Example

The harness prints three UDF results and one `#NUM!` case with 12 significant digits.

<!-- expected output of the XLL harness example -->
```text
QUAD.TRAPEZOID({1;-3;7;2;5}, 0.5) = 4.5
QUAD.TRAPEZOID_X({0;1;3;4;6}, {1;-3;7;2;5}) = 14.5
QUAD.SIMPSON({1;-3;7;2;5}, 0.5) = 2.66666666667
QUAD.SIMPSON({1;-3;7;2;5}, NaN) = #NUM!
```

## Technical notes

### Build in the gate

`tools/gate.sh` builds the XLL with the mingw-w64 cross compiler and the Rust `x86_64-pc-windows-gnu` target. The output is `target/xll/ricemath_quad.xll`. The gate steps are: the static library of `capi`, the cross build with `-Werror`, clang-tidy and cppcheck, and the harness under wine.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- `clang-tidy` and `cppcheck` check `excel-xll/src/xll.c` and the harness.
- The harness `excel-xll/tests/harness.c` runs under wine in the prefix `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for Mono or Gecko. The harness loads the XLL, plays the Excel callback, and compares every UDF with the C library bit for bit on the fixture rows.
- The harness also checks this document: every registered Excel id is named, and the example below equals what the UDFs print. On a difference, it prints the first differing line.
- Harness exceptions use the syntax `// NOLINT(check-name): reason`.
