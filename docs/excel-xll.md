# ricemath-quad, Excel XLL add-in

The XLL is a native Excel add-in file. It gives the functions `QUAD.<ID>` in a cell, for example `=QUAD.TRAPEZOID(A1:A10, 0.5)`. It calls the C library of this repository, so the results are the same, bit for bit.

## Status

- 64-bit Excel for Windows only.
- The XLL is not signed. It is not published: there is no download site, no store listing and no package. You build it from a checkout.

## Which route

- The Office.js add-in ([docs/excel.md](excel.md)) works where Office.js exists: Excel on the web, on Mac and on Windows.
- The XLL works in Excel for Windows desktop only. It needs no web server. It is faster on large sheets.
- Both use the same names `QUAD.<ID>`. Load only one of them.

## Functions

Each function takes a range of numbers (a column, a row or a block, read row by row) and returns one number. The unit of the result is the unit of the samples times the unit of the coordinate.

| Excel name | Arguments | C function |
|---|---|---|
| `QUAD.TRAPEZOID` | `samples` (range, sample units), `dx` (number, coordinate units) | `rm_quad_trapezoid` |
| `QUAD.TRAPEZOID_X` | `x` (range, coordinate units), `y` (range, sample units) | `rm_quad_trapezoid_x` |
| `QUAD.SIMPSON` | `samples` (range, sample units), `dx` (number, coordinate units) | `rm_quad_simpson` |

These functions have no enum arguments, so there are no enum numbers to list.

## Errors

- `#NUM!`: the C library returned a status other than OK (for example `dx` is not a finite positive number, a sample is not finite, a range is empty, or `x` and `y` differ in length).
- `#VALUE!`: a cell is not a number, or Excel could not give the range.

## Build

`tools/gate.sh` builds the XLL with the mingw-w64 cross compiler and the Rust `x86_64-pc-windows-gnu` target. The output is `target/xll/ricemath_quad.xll`. The gate steps are: the static library of `capi`, the cross build with `-Werror`, clang-tidy and cppcheck, and the harness under wine.

## Install and unblock

These are owner steps. The build does not do them.

1. Copy `ricemath_quad.xll` to a trusted folder.
2. The add-in is never signed (owner decision D55). If you got the file by download, right-click it, choose Properties, tick Unblock, and choose OK. Do this before you add it.
3. In Excel: File > Options > Add-ins > Excel Add-ins > Go > Browse, and choose the file.
4. Windows SmartScreen or Excel may warn that the add-in is unsigned. This is expected. Continue only if you built the file yourself or trust its source.

There is no signing step and no certificate placeholder in the build.

## The declarations

The XLL needs the Excel C API types (`XLOPER12`, the callback numbers and the error codes). `excel-xll/src/xll_abi.h` holds our own text, written from the public reference. No Microsoft SDK file is in the tree and none is fetched. Because the declarations are our own text, they could differ from the real layout by mistake, so size checks pin the layout.

## Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- `clang-tidy` and `cppcheck` check `excel-xll/src/xll.c` and the harness.
- The harness `excel-xll/tests/harness.c` runs under wine in the prefix `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for Mono or Gecko. The harness loads the XLL, plays the Excel callback, and compares every UDF with the C library bit for bit on the fixture rows.
- The harness also checks this document: every registered Excel id is named, and the example below equals what the UDFs print. On a difference, it prints the first differing line.
- Harness exceptions use the syntax `// NOLINT(check-name): reason`.

## Example

The harness prints three UDF results and one `#NUM!` case with 12 significant digits.

<!-- expected output of the XLL harness example -->
```text
QUAD.TRAPEZOID({1;-3;7;2;5}, 0.5) = 4.5
QUAD.TRAPEZOID_X({0;1;3;4;6}, {1;-3;7;2;5}) = 14.5
QUAD.SIMPSON({1;-3;7;2;5}, 0.5) = 2.66666666667
QUAD.SIMPSON({1;-3;7;2;5}, NaN) = #NUM!
```
