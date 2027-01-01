# ricemath-quad C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-quad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-quad/blob/main/vb/README.md)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

The C library is a thin layer over the Rust library. It has no algorithm of its own. It gives the same results as the Rust library, bit for bit. The header `ricemath_quad.h` also works in C++ (C++11 and later).

## Install

Build the C library from a checkout:

```sh
cargo build --release -p ricemath-quad-capi
```

- You need a Rust toolchain (1.85 or later) and a C99 compiler. The commands on this page are for Linux.
- The build makes `target/release/libricemath_quad_capi.a` (static) and `target/release/libricemath_quad_capi.so` (shared).
- The header is `capi/include/ricemath_quad.h`.

Link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o prog
```

Or link the shared library and set the search path when you run:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_quad_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The include line is:

```c
#include "ricemath_quad.h"
```

A program finds the shared library through an rpath or a standard system folder, not through the build folder: the library names itself by its file name (`libricemath_quad_capi.so` on Linux, `@rpath/libricemath_quad_capi.dylib` on macOS). Link with `-L` and the library folder, and the program then runs from wherever the library is installed.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-quad/releases).
A release tag of `v<version>` or `c-v<version>` builds the archives.
A manual workflow run makes build artifacts only.

The archive name is `ricemath-quad-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-quad-capi-<version>-<target>.zip`.
These targets are supported:

| Target | System |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64, GNU libc |
| `aarch64-unknown-linux-gnu` | Linux, ARM64, GNU libc |
| `x86_64-apple-darwin` | macOS, Intel |
| `aarch64-apple-darwin` | macOS, Apple silicon |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC |
| `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC |

### Archives for a processor level

Use the normal archive (the one with no level in its name) unless you know your processors.
It runs on every processor of its target. Its results are the reference.

| Archive name | Processor | Use |
|---|---|---|
| `ricemath-quad-capi-<version>-<target>` | any processor of the target | normal, recommended |
| `ricemath-quad-capi-<version>-<target>-x86-64-v3` | x86-64-v3 (AVX2 class) | Linux and Windows on x86-64 only |
| `ricemath-quad-capi-<version>-<target>-x86-64-v4` | x86-64-v4 (AVX-512 class) | Linux and Windows on x86-64 only |

The level builds use `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
They give the same results as the normal archive.
A level archive that the release build could not run has a line `<target> <level>: built and not run` in the release text.

To see the level of a Linux processor, run:

```sh
/lib64/ld-linux-x86-64.so.2 --help
```

The list at the end of the output marks each level as `supported` or not.
A program stops on a processor below the level of its archive (illegal instruction).


Each archive has an `include/` folder with the C99 header `ricemath_quad.h`.
The `lib/` folder has the shared library and the static library.
On Windows, it also has the DLL import library `ricemath_quad_capi.dll.lib`.
The archive includes `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

Download all the archives and `SHA256SUMS.txt` from the same release.
Put these files in one folder.
Use a SHA256 tool to check the files before you extract an archive.
With GNU Coreutils, run:

```sh
sha256sum -c SHA256SUMS.txt
```

Each line must end with `OK`.
If you download one archive only, keep only its line in a copy of `SHA256SUMS.txt`.
Run the same check on that copy.
Use the extracted `include/` and `lib/` folders in your compiler and linker paths.

## Quick start

**A result.** Fill the options, call `rm_quad_qags`, check the return code, then read the result.

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }

int main(void) {
    rm_quad_options options;
    rm_quad_integral r;
    const double y[] = {1, 4, 9, 16, 25};
    double area;
    rm_quad_options_default(&options);
    if (rm_quad_qags(f, NULL, 0, 1, 50, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_simpson(y, 5, 1, &area, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g\n", area);
    return 0;
}
```

```text
0.785398163397 converged
41.3333333333
```

**An error.** The limit 51 is not allowed, so the call returns a nonzero code. The detail struct says why.

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }

int main(void) {
    rm_quad_options options;
    rm_quad_integral r;
    rm_quad_error_detail detail;
    int32_t code;
    rm_quad_options_default(&options);
    code = rm_quad_qags(f, NULL, 0, 1, 51, &options, &r, &detail);
    printf("code %d: %s at argument %d\n", (int)code, rm_quad_error_kind_name(code), (int)(code >> 8) - 1);
    printf("field %s: %s\n", detail.field, detail.reason);
    return 0;
}
```

```text
code 1283: invalid_input at argument 4
field limit: limit must be 50, 200 or 1000
```

## Functions

Each routine has two forms. `rm_quad_<name>` uses `double` (double precision). `rm_quad_<name>_f32` uses `float` (single precision), with the structs and callbacks that end in `_f32`. Every function returns an `int32_t` return code: 0 is success. Read the result only after you check the code. X is the unit of the coordinate. Y is the unit of the values of `f` and of samples. An integral and its error use X·Y.

| Function | Purpose |
|---|---|
| [`qag`](#qag) | Adds up the area under a curve between two points, and tells you how sure it is of the answer. |
| [`qags`](#qags) | Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. |
| [`qagp`](#qagp) | Adds up the area under a curve when you know the points inside the interval where the curve is rough. |
| [`qagi`](#qagi) | Adds up the area under a curve that goes on for ever. |
| [`cauchy_pv`](#cauchy_pv) | Finds the Cauchy principal value of the integral of f(x) / (x - c) when c lies inside the range. |
| [`cauchy_pv_infinite`](#cauchy_pv_infinite) | Finds the Cauchy principal value of f(x) / (x - c) on the whole line. |
| [`tanh_sinh`](#tanh_sinh) | Adds up the area under a curve when the curve is smooth inside but may blow up at an end. |
| [`exp_sinh`](#exp_sinh) | Adds up the area under a curve that goes on for ever on one side only. |
| [`sinh_sinh`](#sinh_sinh) | Adds up the area under a curve that goes on for ever on both sides. |
| [`ooura_sin`](#ooura_sin) | Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`. |
| [`ooura_cos`](#ooura_cos) | Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`. |
| [`filon_sin`](#filon_sin) | Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points. |
| [`filon_cos`](#filon_cos) | Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`. |
| [`romberg`](#romberg) | Adds up the area under a smooth curve with a few calls of `f`. |
| [`adaptive_simpson`](#adaptive_simpson) | Adds up the area under a curve and spends more calls of `f` only where the curve bends. |
| [`gauss_legendre`](#gauss_legendre) | Adds up the area under a smooth curve with a fixed number of points. |
| [`gauss_kronrod`](#gauss_kronrod) | Adds up the area under a curve with one rule, and also tells you how far off the answer may be. |
| [`cubature`](#cubature) | Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest. |
| [`triangle_sym2`](#triangle_sym2) | Adds up a function over a triangle with a symmetric rule of degree 2. |
| [`tetrahedron_sym2`](#tetrahedron_sym2) | Adds up a function over a tetrahedron with a symmetric rule of degree 2. |
| [`triangle_gauss`](#triangle_gauss) | Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule. |
| [`tetrahedron_gauss`](#tetrahedron_gauss) | Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule. |
| [`trapezoid`](#trapezoid) | Adds up the area under a line of measured values that are the same distance apart. |
| [`trapezoid_x`](#trapezoid_x) | Adds up the area under a line of measured values when the distance between values changes. |
| [`simpson`](#simpson) | Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. |
| [`epsilon_limit`](#epsilon_limit) | Guesses the limit of a series of numbers that get closer and closer to it. |
| [`options_default`](#options_default) | Fills an options struct with the default accuracy settings. Use it before you call an adaptive routine. |
| [Helper functions](#helper-functions) | Name a code, a status or a version, and list the allowed sizes. |

### `qag`

- **In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

- **Call:**

```c
int32_t rm_quad_qag(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, uint32_t limit, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_qag_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, uint32_t limit, const rm_quad_options_f32 *options,
    rm_quad_integral_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite; reverse order allowed |
| b | `double` | X | Second end. | Finite; reverse order allowed |
| pair | `uint32_t` | none | Rule size. | 1 to 6 (`RM_QUAD_PAIR_GK15` to `RM_QUAD_PAIR_GK61`) |
| limit | `uint32_t` | count | Size of the work area (on the stack). | 50, 200 or 1000 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }
static float f32(float x, void *ctx) { (void)ctx; return 1.0f / (1.0f + x * x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_qag(f, NULL, 0, 1, 2, 50, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_qag_f32(f32, NULL, 0, 1, 2, 50, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
0.785398163397 converged
0.7854
```

- **Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).

### `qags`

- **In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

- **Call:**

```c
int32_t rm_quad_qags(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);
int32_t rm_quad_qags_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite; reverse order allowed |
| b | `double` | X | Second end. | Finite; reverse order allowed |
| limit | `uint32_t` | count | Size of the work area (on the stack). | 50, 200 or 1000 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / sqrt(x); }
static float f32(float x, void *ctx) { (void)ctx; return 1.0f / sqrtf(x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_qags(f, NULL, 0, 1, 50, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_qags_f32(f32, NULL, 0, 1, 50, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
2 converged
2
```

- **Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).

### `qagp`

- **In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.

- **Call:**

```c
int32_t rm_quad_qagp(rm_quad_fn f, void *ctx, double a, double b,
    const double *points, size_t npoints, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);
int32_t rm_quad_qagp_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const float *points, size_t npoints, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite |
| b | `double` | X | Second end. | Finite |
| points | `const double *` | X | Rough points inside the interval. | May be null when `npoints` is 0. Strictly ordered from `a` toward `b`, strictly inside the interval |
| npoints | `size_t` | count | Number of points. | Fewer than `limit` |
| limit | `uint32_t` | count | Size of the work area (on the stack). | 50, 200 or 1000 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit or a point is not finite, a point is outside the interval or out of order, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return sqrt(fabs(x - 0.5)); }
static float f32(float x, void *ctx) { (void)ctx; return sqrtf(fabsf(x - 0.5f)); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    const double pts[] = {0.5};
    const float pts32[] = {0.5f};
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_qagp(f, NULL, 0, 1, pts, 1, 50, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_qagp_f32(f32, NULL, 0, 1, pts32, 1, 50, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
0.471404520791 converged
0.4714
```

- **Method:** It starts with one piece for each gap between the points, then splits and extrapolates as `qags` does (QUADPACK `dqagp`).

### `qagi`

- **In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

- **Call:**

```c
int32_t rm_quad_qagi(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);
int32_t rm_quad_qagi_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Not NaN. At least one end is infinite |
| b | `double` | X | Second end. | Not NaN. Must differ from `a` |
| limit | `uint32_t` | count | Size of the work area (on the stack). | 50, 200 or 1000 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN, the limits are equal, both limits are finite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }
static float f32(float x, void *ctx) { (void)ctx; return 1.0f / (1.0f + x * x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_qagi(f, NULL, 0, INFINITY, 50, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_qagi_f32(f32, NULL, 0, INFINITY, 50, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
1.57079632679 converged
1.5708
```

- **Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).

### `cauchy_pv`

- **In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on `a` to `b`, where the pole `c` is inside the range. `f` does not include the factor `1 / (x - c)`.

- **Call:**

```c
int32_t rm_quad_cauchy_pv(rm_quad_fn f, void *ctx, double a, double b, double c,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);
int32_t rm_quad_cauchy_pv_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float c,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:** `f`, `ctx`, `limit`, `options`, `out` and `detail` as for `rm_quad_qagi`. `a`, `b` (X): finite, `a < b`. `c` (X): finite, not `a` or `b`. A `c` outside `[a, b]` gives the ordinary integral of `f(x) / (x - c)`.

- **Result:** Return value 0 and `*out` as a `rm_quad_integral`. `value` and `abserr` are in units of `f` times X.

- **Errors:** A nonzero return code as for `rm_quad_qagi`: `RM_QUAD_INVALID_INPUT` for bad options, a non-finite end or `c`, `a >= b`, `c == a` or `c == b`; `RM_QUAD_NON_FINITE_VALUE` when `f` is not finite at a point that is used. `f` must not unwind or `longjmp` across the call.

- **Example:** With `f(x) = 1`, `a = 0`, `b = 1`, `c = 0.25` and `limit = 200` the value is `log(3)`, 1.0986122886681098 (the test `capi/tests/principal_value_replay.rs` replays the reference rows).

### `cauchy_pv_infinite`

- **In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on the whole line.

- **Call:**

```c
int32_t rm_quad_cauchy_pv_infinite(rm_quad_fn f, void *ctx, double c,
    uint32_t limit, const rm_quad_options *options, rm_quad_integral *out,
    rm_quad_error_detail *detail);
int32_t rm_quad_cauchy_pv_infinite_f32(rm_quad_fn_f32 f, void *ctx, float c,
    uint32_t limit, const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:** As for `rm_quad_cauchy_pv`, with no `a` and `b`. `c` (X): finite.

- **Result and errors:** As for `rm_quad_cauchy_pv`.

### `tanh_sinh`

- **In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

- **Call:**

```c
int32_t rm_quad_tanh_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_tanh_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite |
| b | `double` | X | Second end. | Finite |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return log(x); }
static float f32(float x, void *ctx) { (void)ctx; return logf(x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_tanh_sinh(f, NULL, 0, 1, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_tanh_sinh_f32(f32, NULL, 0, 1, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
-1 converged
-1
```

- **Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.

### `exp_sinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

- **Call:**

```c
int32_t rm_quad_exp_sinh(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_exp_sinh_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Exactly one of `a` and `b` is infinite |
| b | `double` | X | Second end. | Not NaN |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return exp(-x); }
static float f32(float x, void *ctx) { (void)ctx; return expf(-x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_exp_sinh(f, NULL, 0, INFINITY, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_exp_sinh_f32(f32, NULL, 0, INFINITY, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
1 converged
1
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `sinh_sinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

- **Call:**

```c
int32_t rm_quad_sinh_sinh(rm_quad_fn f, void *ctx, const rm_quad_options *options,
    rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_sinh_sinh_f32(rm_quad_fn_f32 f, void *ctx,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return exp(-x * x); }
static float f32(float x, void *ctx) { (void)ctx; return expf(-x * x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_sinh_sinh(f, NULL, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_sinh_sinh_f32(f32, NULL, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
1.77245385091 converged
1.7725
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `ooura_sin`

- **In plain words:** Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`.

- **Call:**

```c
int32_t rm_quad_ooura_sin(rm_quad_fn f, void *ctx, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_ooura_sin_f32(rm_quad_fn_f32 f, void *ctx, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| omega | `double` | radian per X | How fast the wave swings. | Finite and above 0 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: `omega` is not finite or not above 0, an option is not valid, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double inv_x(double x, void *ctx) { (void)ctx; return 1.0 / x; }
static double lorentz(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }
static double ramp(double x, void *ctx) { (void)ctx; return x; }
static double one(double x, void *ctx) { (void)x; (void)ctx; return 1.0; }
static float inv_x32(float x, void *ctx) { (void)ctx; return 1.0f / x; }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_ooura_sin(inv_x, NULL, 1.0, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("ooura_sin %.10g\n", r.value);
    if (rm_quad_ooura_cos(lorentz, NULL, 1.0, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("ooura_cos %.10g\n", r.value);
    if (rm_quad_filon_sin(ramp, NULL, 0.0, 1.0, 10.0, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("filon_sin %.10g\n", r.value);
    if (rm_quad_filon_cos(one, NULL, 0.0, 1.0, 100.0, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("filon_cos %.10g\n", r.value);
    if (rm_quad_ooura_sin_f32(inv_x32, NULL, 1.0f, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("ooura_sin_f32 %.5g\n", (double)r32.value);
    return 0;
}
```

```text
ooura_sin 1.570796327
ooura_cos 0.5778636749
filon_sin 0.0784669418
filon_cos -0.005063656411
ooura_sin_f32 1.5708
```

- **Method:** It changes the variable with the double exponential map of Ooura and adds with a trapezoid sum (the integral runs from 0 to infinity).

### `ooura_cos`

- **In plain words:** Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`.

- **Call:**

```c
int32_t rm_quad_ooura_cos(rm_quad_fn f, void *ctx, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_ooura_cos_f32(rm_quad_fn_f32 f, void *ctx, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| omega | `double` | radian per X | How fast the wave swings. | Finite and above 0 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: `omega` is not finite or not above 0, an option is not valid, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `ooura_sin` calls this function too.

- **Method:** It changes the variable with the double exponential map of Ooura and adds with a trapezoid sum (the integral runs from 0 to infinity).

### `filon_sin`

- **In plain words:** Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points.

- **Call:**

```c
int32_t rm_quad_filon_sin(rm_quad_fn f, void *ctx, double a, double b, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_filon_sin_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite; reverse order allowed (the result changes sign) |
| b | `double` | X | Second end. | Finite; reverse order allowed (the result changes sign) |
| omega | `double` | radian per X | How fast the wave swings. | Finite; 0 is allowed |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: a limit or `omega` is not finite, an option is not valid, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `ooura_sin` calls this function too.

- **Method:** It replaces `f` on each small piece by a degree 4 polynomial and integrates the polynomial times the wave exactly.

### `filon_cos`

- **In plain words:** Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`.

- **Call:**

```c
int32_t rm_quad_filon_cos(rm_quad_fn f, void *ctx, double a, double b, double omega,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_filon_cos_f32(rm_quad_fn_f32 f, void *ctx, float a, float b, float omega,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite; reverse order allowed (the result changes sign) |
| b | `double` | X | Second end. | Finite; reverse order allowed (the result changes sign) |
| omega | `double` | radian per X | How fast the wave swings. | Finite; 0 is allowed |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: a limit or `omega` is not finite, an option is not valid, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `ooura_sin` calls this function too.

- **Method:** It replaces `f` on each small piece by a degree 4 polynomial and integrates the polynomial times the wave exactly.

### `romberg`

- **In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

- **Call:**

```c
int32_t rm_quad_romberg(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_romberg_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite |
| b | `double` | X | Second end. | Finite |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`. Romberg uses at most 20 levels.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }
static float f32(float x, void *ctx) { (void)ctx; return 1.0f / (1.0f + x * x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_romberg(f, NULL, 0, 1, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_romberg_f32(f32, NULL, 0, 1, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
0.78539816341 converged
0.7854
```

- **Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.

### `adaptive_simpson`

- **In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

- **Call:**

```c
int32_t rm_quad_adaptive_simpson(rm_quad_fn f, void *ctx, double a, double b,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_adaptive_simpson_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out,
    rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite |
| b | `double` | X | Second end. | Finite |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return sin(x); }
static float f32(float x, void *ctx) { (void)ctx; return sinf(x); }

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    rm_quad_integral r;
    rm_quad_integral_f32 r32;
    rm_quad_options_default(&options);
    rm_quad_options_default_f32(&options32);
    if (rm_quad_adaptive_simpson(f, NULL, 0, 3.14159265358979323846, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %s\n", r.value, rm_quad_status_name(r.status));
    if (rm_quad_adaptive_simpson_f32(f32, NULL, 0, 3.14159265358979323846f, &options32, &r32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)r32.value);
    return 0;
}
```

```text
1.99999999999 converged
2
```

- **Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

### `gauss_legendre`

- **In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

- **Call:**

```c
int32_t rm_quad_gauss_legendre(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t n, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_gauss_legendre_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t n, float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite |
| b | `double` | X | Second end. | Finite |
| n | `uint32_t` | count | Number of points. | 1 to 20, 24, 32, 40, 48, 64, 96 or 128 (`rm_quad_gauss_legendre_order` lists them) |
| out | `double *` | X·Y | Where the value goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: `n` is not in the list, a limit is not finite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }
static float f32(float x, void *ctx) { (void)ctx; return 1.0f / (1.0f + x * x); }

int main(void) {
    double v;
    float v32;
    if (rm_quad_gauss_legendre(f, NULL, 0, 1, 8, &v, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g\n", v);
    if (rm_quad_gauss_legendre_f32(f32, NULL, 0, 1, 8, &v32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)v32);
    return 0;
}
```

```text
0.78539816338
0.7854
```

- **Method:** It sums `f` at the Gauss-Legendre points, each times its weight.

### `gauss_kronrod`

- **In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

- **Call:**

```c
int32_t rm_quad_gauss_kronrod(rm_quad_fn f, void *ctx, double a, double b,
    uint32_t pair, rm_quad_rule *out, rm_quad_error_detail *detail);
int32_t rm_quad_gauss_kronrod_f32(rm_quad_fn_f32 f, void *ctx, float a, float b,
    uint32_t pair, rm_quad_rule_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn` | in X, out Y | Callback `double f(double x, void *ctx)`. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| a | `double` | X | First end. | Finite |
| b | `double` | X | Second end. | Finite |
| pair | `uint32_t` | none | Rule size. | 1 to 6 (`RM_QUAD_PAIR_GK15` to `RM_QUAD_PAIR_GK61`) |
| out | `rm_quad_rule *` | see Result | Where the result goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_rule`: `double result` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `double resabs` (X·Y, the integral of the absolute value of `f`), `double resasc` (X·Y, the deviation of the absolute value of `f` from its mean) and `uint32_t evaluations` (count). Single precision: `rm_quad_rule_f32`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: A limit is not finite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double f(double x, void *ctx) { (void)ctx; return 1.0 / (1.0 + x * x); }
static float f32(float x, void *ctx) { (void)ctx; return 1.0f / (1.0f + x * x); }

int main(void) {
    rm_quad_rule rule;
    rm_quad_rule_f32 rule32;
    if (rm_quad_gauss_kronrod(f, NULL, 0, 1, 2, &rule, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %.2e %u\n", rule.result, rule.abserr, (unsigned)rule.evaluations);
    if (rm_quad_gauss_kronrod_f32(f32, NULL, 0, 1, 2, &rule32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)rule32.result);
    return 0;
}
```

```text
0.785398163397 8.72e-15 21
0.7854
```

- **Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

### `cubature`

- **In plain words:** Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest.

- **Call:**

```c
int32_t rm_quad_cubature(rm_quad_fn_n f, void *ctx, uint32_t dimension,
    const double *lower, const double *upper, uint32_t limit,
    const rm_quad_options *options, rm_quad_integral *out, rm_quad_error_detail *detail);
int32_t rm_quad_cubature_f32(rm_quad_fn_n_f32 f, void *ctx, uint32_t dimension,
    const float *lower, const float *upper, uint32_t limit,
    const rm_quad_options_f32 *options, rm_quad_integral_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn_n` | in X, out Y | Callback `double f(const double *x, size_t n, void *ctx)`. It gets the point `x` of `n` values. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| dimension | `uint32_t` | count | Number of variables. | 2 to 8 |
| lower | `const double *` | X | The lower corner of the box, `dimension` values. | Not null. No NaN. A limit may be infinite; the range is then mapped to a finite one |
| upper | `const double *` | X | The upper corner of the box, `dimension` values. | Not null. No NaN. A limit may be infinite; the range is then mapped to a finite one |
| limit | `uint32_t` | count | The largest number of boxes (on the stack). | 25, 50 or 100 |
| options | `const rm_quad_options *` | `epsabs` X·Y; `epsrel` none; `max_evaluations` count | Accuracy goals and the call budget. Fill it with `rm_quad_options_default`. | Not null. `epsabs`, `epsrel` finite and at least 0; `max_evaluations` at least 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| out | `rm_quad_integral *` | see Result | Where the result goes. | Not null. Writable. Not shared with another argument |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_integral`: `double value` (X·Y, the integral), `double abserr` (X·Y, the error estimate), `uint32_t evaluations` (count of calls of `f`), `uint32_t steps` (count of subintervals or levels) and `int32_t status` (0 `RM_QUAD_STATUS_CONVERGED`, 1 `SUBDIVISION_LIMIT`, 2 `ROUNDOFF`, 3 `BAD_INTEGRAND`, 4 `NO_CONVERGENCE`, 5 `DIVERGENT`, 6 `EVALUATION_LIMIT`, 7 `UNKNOWN`). A status other than 0 comes with return code 0 and the best value found. Single precision: `rm_quad_integral_f32` has `float` in place of `double`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: `dimension` is not 2 to 8, a limit is NaN, `limit` is not 25, 50 or 100, an option is not valid, or `f` returns NaN or infinity. A full box list or the evaluation limit gives the best value with a status other than 0. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(const float *x, size_t n, void *ctx)`. The units, limits and errors are the same.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

static double exp_sum(const double *x, size_t n, void *ctx) { (void)n; (void)ctx; return exp(x[0] + x[1]); }
static double xy(const double *x, size_t n, void *ctx) { (void)n; (void)ctx; return x[0] * x[1]; }
static double xyz_sum(const double *x, size_t n, void *ctx) { (void)n; (void)ctx; return x[0] + x[1] + x[2]; }
static double xxy(const double *x, size_t n, void *ctx) { (void)n; (void)ctx; return x[0] * x[0] * x[1]; }
static double xyz(const double *x, size_t n, void *ctx) { (void)n; (void)ctx; return x[0] * x[1] * x[2]; }
static float xy32(const float *x, size_t n, void *ctx) { (void)n; (void)ctx; return x[0] * x[1]; }

int main(void) {
    const double lower[2] = {0.0, 0.0};
    const double upper[2] = {1.0, 1.0};
    const double tri[6] = {0, 0, 1, 0, 0, 1};
    const double tet[12] = {0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1};
    const float tri32[6] = {0, 0, 1, 0, 0, 1};
    rm_quad_options options;
    rm_quad_integral r;
    double v;
    float v32;
    rm_quad_options_default(&options);
    if (rm_quad_cubature(exp_sum, NULL, 2, lower, upper, 25, &options, &r, NULL) != RM_QUAD_OK) return 1;
    printf("cubature %.8g\n", r.value);
    if (rm_quad_triangle_sym2(xy, NULL, tri, &v, NULL) != RM_QUAD_OK) return 1;
    printf("triangle_sym2 %.8g\n", v);
    if (rm_quad_tetrahedron_sym2(xyz_sum, NULL, tet, &v, NULL) != RM_QUAD_OK) return 1;
    printf("tetrahedron_sym2 %.8g\n", v);
    if (rm_quad_triangle_gauss(xxy, NULL, tri, 3, &v, NULL) != RM_QUAD_OK) return 1;
    printf("triangle_gauss %.8g\n", v);
    if (rm_quad_tetrahedron_gauss(xyz, NULL, tet, 3, &v, NULL) != RM_QUAD_OK) return 1;
    printf("tetrahedron_gauss %.8g\n", v);
    if (rm_quad_triangle_sym2_f32(xy32, NULL, tri32, &v32, NULL) != RM_QUAD_OK) return 1;
    printf("triangle_sym2_f32 %.5g\n", (double)v32);
    return 0;
}
```

```text
cubature 2.9524924
triangle_sym2 0.041666667
tetrahedron_sym2 0.125
triangle_gauss 0.016666667
tetrahedron_gauss 0.0013888889
triangle_sym2_f32 0.041667
```

- **Method:** It applies a rule of degree 7 and a rule of degree 5 on each box and splits the box with the largest difference.

### `triangle_sym2`

- **In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.

- **Call:**

```c
int32_t rm_quad_triangle_sym2(rm_quad_fn_n f, void *ctx, const double *vertices,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_triangle_sym2_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn_n` | in X, out Y | Callback `double f(const double *x, size_t n, void *ctx)`. It gets the point `x` of `n` values. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| vertices | `const double *` | X | The 3 corners, one after the other, 2 values each (x, y). That is 6 values. | Not null. All finite |
| out | `double *` | X·Y | Where the value goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: a corner is not finite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(const float *x, size_t n, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `cubature` calls this function too.

- **Method:** It uses the middle of each edge with equal weights.

### `tetrahedron_sym2`

- **In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.

- **Call:**

```c
int32_t rm_quad_tetrahedron_sym2(rm_quad_fn_n f, void *ctx, const double *vertices,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_sym2_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn_n` | in X, out Y | Callback `double f(const double *x, size_t n, void *ctx)`. It gets the point `x` of `n` values. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| vertices | `const double *` | X | The 4 corners, one after the other, 3 values each (x, y, z). That is 12 values. | Not null. All finite |
| out | `double *` | X·Y | Where the value goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: a corner is not finite, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(const float *x, size_t n, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `cubature` calls this function too.

- **Method:** It uses four points with equal weights; each has the barycentric coordinates (1 - 3 s, s, s, s) with s = (5 - sqrt 5) / 20.

### `triangle_gauss`

- **In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.

- **Call:**

```c
int32_t rm_quad_triangle_gauss(rm_quad_fn_n f, void *ctx, const double *vertices,
    uint32_t order, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_triangle_gauss_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    uint32_t order, float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn_n` | in X, out Y | Callback `double f(const double *x, size_t n, void *ctx)`. It gets the point `x` of `n` values. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| vertices | `const double *` | X | The 3 corners, one after the other, 2 values each (x, y). That is 6 values. | Not null. All finite |
| order | `uint32_t` | count | Number of points in each direction. | 1 to 20, 24, 32, 40, 48, 64, 96 or 128 (`rm_quad_gauss_legendre_order` lists them) |
| out | `double *` | X·Y | Where the value goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: a corner is not finite, `order` has no table, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(const float *x, size_t n, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `cubature` calls this function too.

- **Method:** It collapses one side of the unit square or cube to a point and multiplies by the factor of the map.

### `tetrahedron_gauss`

- **In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.

- **Call:**

```c
int32_t rm_quad_tetrahedron_gauss(rm_quad_fn_n f, void *ctx, const double *vertices,
    uint32_t order, double *out, rm_quad_error_detail *detail);
int32_t rm_quad_tetrahedron_gauss_f32(rm_quad_fn_n_f32 f, void *ctx, const float *vertices,
    uint32_t order, float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `rm_quad_fn_n` | in X, out Y | Callback `double f(const double *x, size_t n, void *ctx)`. It gets the point `x` of `n` values. | Not null. Must return a finite value. Must not unwind or `longjmp` |
| ctx | `void *` | none | Passed unchanged to `f`. | May be null. The caller owns it. Valid during the call |
| vertices | `const double *` | X | The 4 corners, one after the other, 3 values each (x, y, z). That is 12 values. | Not null. All finite |
| order | `uint32_t` | count | Number of points in each direction. | 1 to 20, 24, 32, 40, 48, 64, 96 or 128 (`rm_quad_gauss_legendre_order` lists them) |
| out | `double *` | X·Y | Where the value goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: a corner is not finite, `order` has no table, or `f` returns NaN or infinity. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(const float *x, size_t n, void *ctx)`. The units, limits and errors are the same.

- **Example:**

The example of `cubature` calls this function too.

- **Method:** It collapses one side of the unit square or cube to a point and multiplies by the factor of the map.

### `trapezoid`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

- **Call:**

```c
int32_t rm_quad_trapezoid(const double *y, size_t n, double dx,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_trapezoid_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| y | `const double *` | Y | Measured values. | Null only when `n` is 0 (then the call fails with code 3). `n` finite values |
| n | `size_t` | count | Number of values. | At least 1 |
| dx | `double` | X | Spacing. | Finite; may be negative or zero |
| out | `double *` | X·Y | Where the area goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: `y` is empty, a value is not finite, or `dx` is not finite. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

int main(void) {
    double v;
    float v32;
    const double y[] = {1, 4, 9, 16, 25};
    const float y32[] = {1, 4, 9, 16, 25};
    if (rm_quad_trapezoid(y, 5, 1, &v, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g\n", v);
    if (rm_quad_trapezoid_f32(y32, 5, 1, &v32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)v32);
    return 0;
}
```

```text
42
42
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `trapezoid_x`

- **In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

- **Call:**

```c
int32_t rm_quad_trapezoid_x(const double *x, const double *y, size_t n,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_trapezoid_x_f32(const float *x, const float *y, size_t n,
    float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | `const double *` | X | Position of each value. | `n` finite values. Used in the order given |
| y | `const double *` | Y | Measured values. | Null only when `n` is 0 (then the call fails with code 3). `n` finite values |
| n | `size_t` | count | Number of values. | At least 1 |
| out | `double *` | X·Y | Where the area goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: A list is empty, the two lists have different lengths, or a value is not finite. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

int main(void) {
    double v;
    float v32;
    const double x[] = {0, 1, 3, 4};
    const double y[] = {1, 2, 4, 8};
    const float x32[] = {0, 1, 3, 4};
    const float y32[] = {1, 2, 4, 8};
    if (rm_quad_trapezoid_x(x, y, 4, &v, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g\n", v);
    if (rm_quad_trapezoid_x_f32(x32, y32, 4, &v32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)v32);
    return 0;
}
```

```text
13.5
13.5
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `simpson`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

- **Call:**

```c
int32_t rm_quad_simpson(const double *y, size_t n, double dx,
    double *out, rm_quad_error_detail *detail);
int32_t rm_quad_simpson_f32(const float *y, size_t n, float dx,
    float *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| y | `const double *` | Y | Measured values. | Null only when `n` is 0 (then the call fails with code 3). `n` finite values |
| n | `size_t` | count | Number of values. | At least 1 |
| dx | `double` | X | Spacing. | Finite; may be negative or zero |
| out | `double *` | X·Y | Where the area goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is the value, one `double` (X·Y). Single precision: `float`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: `y` is empty, a value is not finite, or `dx` is not finite. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

int main(void) {
    double v;
    float v32;
    const double y[] = {1, 4, 9, 16, 25};
    const float y32[] = {1, 4, 9, 16, 25};
    if (rm_quad_simpson(y, 5, 1, &v, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g\n", v);
    if (rm_quad_simpson_f32(y32, 5, 1, &v32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)v32);
    return 0;
}
```

```text
41.3333333333
41.333
```

- **Method:** It fits a parabola through each group of three values and adds the areas.

### `epsilon_limit`

- **In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.

- **Call:**

```c
int32_t rm_quad_epsilon_limit(const double *terms, size_t n,
    rm_quad_extrapolation *out, rm_quad_error_detail *detail);
int32_t rm_quad_epsilon_limit_f32(const float *terms, size_t n,
    rm_quad_extrapolation_f32 *out, rm_quad_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| terms | `const double *` | term unit | Terms of a sequence, in order. | `n` finite values |
| n | `size_t` | count | Number of terms. | At least 1 |
| out | `rm_quad_extrapolation *` | term unit | Where the result goes. | Not null. Writable |
| detail | `rm_quad_error_detail *` | none | Where the error detail goes. | May be null. Written once for every outcome |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_extrapolation`: `double value` (term unit, the guessed limit) and `double abserr` (term unit, the error estimate). Single precision: `rm_quad_extrapolation_f32`.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: It does not fail. It returns a result for each term. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

int main(void) {
    double terms[8];
    float terms32[8];
    double sum = 0;
    int k;
    rm_quad_extrapolation e;
    rm_quad_extrapolation_f32 e32;
    for (k = 0; k < 8; k++) {
        sum += (k % 2 == 0 ? 1.0 : -1.0) / (2 * k + 1);
        terms[k] = sum;
        terms32[k] = (float)sum;
    }
    if (rm_quad_epsilon_limit(terms, 8, &e, NULL) != RM_QUAD_OK) return 1;
    printf("%.12g %.2e\n", e.value, e.abserr);
    if (rm_quad_epsilon_limit_f32(terms32, 8, &e32, NULL) != RM_QUAD_OK) return 1;
    printf("%.5g\n", (double)e32.value);
    return 0;
}
```

```text
0.785396825397 2.45e-04
0.7854
```

- **Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms so far.

### `options_default`

- **In plain words:** Fills an options struct with the default accuracy settings. Use it before you call an adaptive routine.

- **Call:**

```c
int32_t rm_quad_options_default(rm_quad_options *out);
int32_t rm_quad_options_default_f32(rm_quad_options_f32 *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| out | `rm_quad_options *` | see Result | Where the settings go. | Not null. Writable |

- **Result:** The return value is an `int32_t` code (0 is success). On success `*out` is a `rm_quad_options`: `double epsabs` (X·Y), `double epsrel` (none) and `uint32_t max_evaluations` (count). Single precision: `rm_quad_options_f32`. There is no `detail` argument.

- **Errors:** A nonzero return code. It is `kind + 256 * (position + 1)`; the kind is 2 (`RM_QUAD_NON_FINITE_VALUE`, `f` returned NaN or infinity), 3 (`RM_QUAD_INVALID_INPUT`), 5 (`RM_QUAD_NULL_POINTER`), 6 (`RM_QUAD_PANIC`) or 7 (`RM_QUAD_UNKNOWN_ERROR`). The call fails when: A pointer is null. Read `detail->reason` and `detail->field`, correct that argument, and call again. A failed call leaves `*out` unchanged.

- **Single precision:** the second declaration above. Its callback is `float f(float x, void *ctx)`. The units, limits and errors are the same. The last line of the example shows it.

- **Example:**

```c
#include <math.h>
#include <stdio.h>
#include "ricemath_quad.h"

int main(void) {
    rm_quad_options options;
    rm_quad_options_f32 options32;
    if (rm_quad_options_default(&options) != RM_QUAD_OK) return 1;
    printf("%g %g %u\n", options.epsabs, options.epsrel, (unsigned)options.max_evaluations);
    if (rm_quad_options_default_f32(&options32) != RM_QUAD_OK) return 1;
    printf("%g %g %u\n", (double)options32.epsabs, (double)options32.epsrel, (unsigned)options32.max_evaluations);
    return 0;
}
```

```text
1.49e-08 1.49e-08 100000
0.000345 0.000345 100000
```

- **Method:** It copies the default `Options` of the library for the type.

### Helper functions

These functions return their data directly, not a return code. A returned string is NUL-terminated and static. Do not free it. An unknown code or status gives the string `unknown`.

| Function | Call | Result |
|---|---|---|
| `rm_quad_gauss_legendre_order_count` | `uint32_t rm_quad_gauss_legendre_order_count(void)` | How many Gauss-Legendre orders exist |
| `rm_quad_gauss_legendre_order` | `uint32_t rm_quad_gauss_legendre_order(uint32_t index)` | The order at a zero-based index, or 0 for a bad index |
| `rm_quad_pair_points` | `uint32_t rm_quad_pair_points(uint32_t pair)` | The Kronrod point count of a pair, or 0 for a bad pair |
| `rm_quad_code_name` | `const char *rm_quad_code_name(int32_t kind)` | The name of an error kind |
| `rm_quad_error_kind` | `int32_t rm_quad_error_kind(int32_t code)` | `code & 255` |
| `rm_quad_error_kind_name` | `const char *rm_quad_error_kind_name(int32_t code)` | The name of the kind of a return code |
| `rm_quad_status_name` | `const char *rm_quad_status_name(int32_t status)` | The name of an integral status |
| `rm_quad_version` | `const char *rm_quad_version(void)` | The version of the core library |

## Errors

A computing function returns 0 on success. On failure it returns `kind + 256 * (position + 1)`. `position` is the zero-based place of the faulty argument among all C arguments except `detail` (`ctx` and `out` count). If no argument is named, the code is the kind alone.

- `rm_quad_error_kind(code)` gives the kind (`code & 255`).
- `rm_quad_error_kind_name(code)` gives its name.
- `(code >> 8) - 1` gives the position. Position -1 means no named argument.
- Example: code 1283 is kind 3 (`invalid_input`) at position 4.
- A code can be decoded on any thread, at any time. There is no error state.

| Kind | Header name | Name | Cause | What to correct |
|---|---|---|---|---|
| 0 | `RM_QUAD_OK` | `ok` | Output written | Nothing |
| 2 | `RM_QUAD_NON_FINITE_VALUE` | `non_finite_value` | The callback returned NaN or infinity | Make `f` finite |
| 3 | `RM_QUAD_INVALID_INPUT` | `invalid_input` | An argument is out of range | Read `detail->reason` |
| 5 | `RM_QUAD_NULL_POINTER` | `null_pointer` | A required pointer is null | Give a valid pointer |
| 6 | `RM_QUAD_PANIC` | `panic` | The library caught an internal panic | Report it |
| 7 | `RM_QUAD_UNKNOWN_ERROR` | `unknown_error` | An error that has no name | Report it |

The last argument of each computing function is `rm_quad_error_detail *detail`. It may be null. When it is not null, the library writes the whole struct once for every outcome, and zero bytes on success. Fields: `code` (the full return code), `set` (bit mask of valid numeric fields), `expected_value` (the callback argument `x` for kind 2), `found_value` (the callback result for kind 2), `field` (the name of the faulty argument; 32 bytes) and `reason` (text; 128 bytes). The full layout is in the technical notes below.

An integral `status` other than 0 is not an error. The call returns code 0 and the best value found. Check the return code first, then the status.

## Number types

- `double` is double precision. `float` is single precision (`_f32` names). Core arithmetic uses the caller type.
- Counts and orders: `uint32_t`. Array lengths: `size_t`. Return codes and statuses: `int32_t`.
- A callback has the type `double (*rm_quad_fn)(double x, void *ctx)` or `float (*rm_quad_fn_f32)(float x, void *ctx)`. It must accept every `x` of the interval. It must not unwind or `longjmp` out of the library.
- A null `ctx` or `detail` is allowed. A null callback, options pointer, output pointer, or array pointer with `n > 0` returns kind 5.
- You own all memory. The library keeps no pointer after the call. The work area is on the stack. The library has no global state, so calls with separate data may run at the same time.
- Array lengths use `size_t`. With `n = 0`, no array is read.

The [shared list](number-forms.tsv) controls which new forms exist. The
[C coverage report](c-number-forms.tsv) records each listed function and its reason
when a form is absent. A `-` in the shared list does not request a new C form.
Existing C names remain available, including the single precision infinite-range
routines whose shared list has no finite example.


`trapezoid_u` and `simpson_u`: not exported. These Rust uniform-grid uncertainty
forms require a separate C binding task. The plain C `trapezoid` and `simpson`
functions remain available.

For example, these calls use the same sample values with `double` and `float`:

```c
#include <stdio.h>
#include "ricemath_quad.h"
int main(void) {
    const double y[] = {0.0, 1.0, 2.0};
    const float yf[] = {0.0f, 1.0f, 2.0f};
    double value = 0.0;
    float valuef = 0.0f;
    int code = rm_quad_trapezoid(y, 3, 1.0, &value, NULL);
    int codef = rm_quad_trapezoid_f32(yf, 3, 1.0f, &valuef, NULL);
    printf("double: code %d, value %.0f\n", code, value);
    printf("float: code %d, value %.0f\n", codef, (double)valuef);
    return code || codef;
}
```

```text
double: code 0, value 2
float: code 0, value 2
```

No current C computing function has a requested `_ratio` or `_i64` form.
The shared list marks both forms `-` for all functions in the present C ABI.
The two listed rounded ratio forms, `trapezoid_batch` and `simpson_batch`, have
no C batch output/status array or caller-owned conversion workspace interface.
Adding such an interface is separate work; these functions therefore have no
C `_f32`, `_ratio` or `_i64` form. `gauss_legendre_batch` also has no C slice-valued
batch callback or workspace interface. No conversion buffer is allocated by C.

The other listed functions without C forms are `genz_malik_rule` and
`genz_malik_box` (their structured Rust results have no C layout), `nested2` and
`nested3` (the nested bound callbacks and multiple workspaces have no C interface),
and `batch_kernel` (an internal dispatch selector with no real input).

C silently converts an `int64_t` argument to `double`, including integers above
2^53: passing 9007199254740993 to a plain `double` parameter gives
9007199254740992. An explicit `_i64` entry point is necessary to reject this
loss or preserve an exact result. An `int32_t` fits in `int64_t` without loss.
Until a function's shared list requests a ratio form, C has no exact integer or
ratio call for it. There is consequently no C ratio denominator to validate;
no function accepts a ratio with denominator zero. A finite `double` above the
`float` range becomes infinite when converted to `float`; finite-input routines
reject that value and leave their output unchanged.

## Accuracy

- The results of the C library were compared with the Rust library on every test case, for single and double precision. All bits are equal.
- The Rust library was compared with independent high-precision references (60 digits) and with SciPy. The largest ratio of an error to its test tolerance in the validation report is 0.495. A ratio below 1 means that the error stayed inside the tolerance. It is not a relative error and not a promised accuracy.
- The full numbers are in the [validation report](https://github.com/ricemath/ricemath-quad/blob/main/docs/validation-report.json).

## Release notes

- A C library (static and shared) with a header. It gives the same results as the Rust library, bit for bit. Build it from a checkout of this repository.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-quad/issues).

## Technical notes

### Units, precision and sources

Limits, break points and spacing use coordinate units X; callbacks and samples use
integrand units Y. Integrals, absolute errors and absolute tolerances use X × Y;
relative tolerances, counts, orders and codes are dimensionless. Sequence results
and errors use term units. Finite routines require finite limits; `qagi` requires
at least one infinite limit and `exp_sinh` exactly one. Samples must be finite and
nonempty, with matching coordinate lengths; spacing may be negative or zero.
The sections below give API names and ranges.

Core arithmetic, including sums and error estimates, uses the caller type (`f32`
or `f64`). Rounding published coefficients once from f64 to f32 is a separate
convention; Simpson's rational factors use caller-type arithmetic. Gauss/Kronrod
tables convert from f64 once (PLAN Q7); double exponential pi constants convert
before transforms. Callback arithmetic has host-language rounding even when its
arguments and returns round to the selected type.

See `spec/*.yaml` and `PROVENANCE.md` for sources and reading status. Unread papers/books use
`read: none`; absent locators use `missing`. Route labels and indirect citations do not claim direct reading.

The C library in `capi/` is a thin layer over the Rust crate, with no algorithm of
its own. Its results have the bits of the Rust crate: `capi/tests/replay.rs`
replays every fixture row through the C boundary for both f64 and f32 and compares
result fields with the core, bit for bit. Build the C library from the source steps above.
The public header is [ricemath_quad.h](https://github.com/ricemath/ricemath-quad/blob/main/capi/include/ricemath_quad.h).

### Build and link on Linux

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-quad-capi
```

For a program named `prog.c`, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm
./a.out
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_quad_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

A `no_std` build of the C library for microcontrollers is not made yet.
The Rust core supports `no_std`; the current C boundary uses `std` to catch panics.

### Functions

Names follow `rm_quad_<routine>` for f64 (`double`), with the ending `_f32`
for f32 (`float`). The f32 callbacks, options and result structs also end in `_f32`.
Integer fields have the same types in both precisions.

The common adaptive form is `(f, ctx, a, b, options, out, detail)`.
`options` points to a const options struct; `out` and optional `detail` point to
writable result and error structs. In the table, parameters are in call order;
“adds” means after `b` and before `options`. Fixed rules have no `options`.
Scalar results use `double *out` or `float *out`.
All 58 exported functions are listed below; the header gives full declarations.

| C function | Core function or data | Differences from common form |
|---|---|---|
| `rm_quad_options_default` | `Options::<f64>::default` | Only `out` (options struct) |
| `rm_quad_options_default_f32` | `Options::<f32>::default` | Only `out` (options struct) |
| `rm_quad_gauss_legendre` | `gauss_legendre` | `(f, ctx, a, b, n, out, detail)`; scalar output |
| `rm_quad_gauss_legendre_f32` | `gauss_legendre` | `(f, ctx, a, b, n, out, detail)`; scalar output |
| `rm_quad_gauss_kronrod` | `gauss_kronrod` | `(f, ctx, a, b, pair, out, detail)`; rule output |
| `rm_quad_gauss_kronrod_f32` | `gauss_kronrod` | `(f, ctx, a, b, pair, out, detail)`; rule output |
| `rm_quad_qag` | `qag` | Adds `pair, limit` |
| `rm_quad_qag_f32` | `qag` | Adds `pair, limit` |
| `rm_quad_qags` | `qags` | Adds `limit` |
| `rm_quad_qags_f32` | `qags` | Adds `limit` |
| `rm_quad_qagi` | `qagi` | Adds `limit`; infinite endpoints allowed |
| `rm_quad_qagi_f32` | `qagi` | Adds `limit`; infinite endpoints allowed |
| `rm_quad_qagp` | `qags::qagp` | `(f, ctx, a, b, points, npoints, limit, options, out, detail)` |
| `rm_quad_qagp_f32` | `qags::qagp` | `(f, ctx, a, b, points, npoints, limit, options, out, detail)` |
| `rm_quad_tanh_sinh` | `tanh_sinh` | Common form |
| `rm_quad_tanh_sinh_f32` | `tanh_sinh` | Common form |
| `rm_quad_exp_sinh` | `exp_sinh` | Common form; one infinite endpoint |
| `rm_quad_exp_sinh_f32` | `exp_sinh` | Common form; one infinite endpoint |
| `rm_quad_sinh_sinh` | `sinh_sinh` | Omits `a, b`; whole line |
| `rm_quad_sinh_sinh_f32` | `sinh_sinh` | Omits `a, b`; whole line |
| `rm_quad_romberg` | `romberg` | Common form |
| `rm_quad_romberg_f32` | `romberg` | Common form |
| `rm_quad_adaptive_simpson` | `adaptive_simpson` | Common form |
| `rm_quad_adaptive_simpson_f32` | `adaptive_simpson` | Common form |
| `rm_quad_trapezoid` | `sampled::trapezoid` | `(y, n, dx, out, detail)`; scalar output |
| `rm_quad_trapezoid_f32` | `sampled::trapezoid` | `(y, n, dx, out, detail)`; scalar output |
| `rm_quad_trapezoid_x` | `sampled::trapezoid_x` | `(x, y, n, out, detail)`; scalar output |
| `rm_quad_trapezoid_x_f32` | `sampled::trapezoid_x` | `(x, y, n, out, detail)`; scalar output |
| `rm_quad_simpson` | `sampled::simpson` | `(y, n, dx, out, detail)`; scalar output |
| `rm_quad_simpson_f32` | `sampled::simpson` | `(y, n, dx, out, detail)`; scalar output |
| `rm_quad_epsilon_limit` | `EpsilonTable::push` | `(terms, n, out, detail)`; extrapolation output |
| `rm_quad_epsilon_limit_f32` | `EpsilonTable::push` | `(terms, n, out, detail)`; extrapolation output |
| `rm_quad_ooura_sin` | `ooura::ooura_sin` | `(f, ctx, omega, options, out, detail)`; integral from 0 to infinity |
| `rm_quad_ooura_sin_f32` | `ooura::ooura_sin` | `(f, ctx, omega, options, out, detail)`; integral from 0 to infinity |
| `rm_quad_ooura_cos` | `ooura::ooura_cos` | `(f, ctx, omega, options, out, detail)`; integral from 0 to infinity |
| `rm_quad_ooura_cos_f32` | `ooura::ooura_cos` | `(f, ctx, omega, options, out, detail)`; integral from 0 to infinity |
| `rm_quad_filon_sin` | `filon::filon_sin` | Adds `omega` |
| `rm_quad_filon_sin_f32` | `filon::filon_sin` | Adds `omega` |
| `rm_quad_filon_cos` | `filon::filon_cos` | Adds `omega` |
| `rm_quad_filon_cos_f32` | `filon::filon_cos` | Adds `omega` |
| `rm_quad_cubature` | `cubature::cubature` | `(f, ctx, dimension, lower, upper, limit, options, out, detail)`; callback gets a point |
| `rm_quad_cubature_f32` | `cubature::cubature` | `(f, ctx, dimension, lower, upper, limit, options, out, detail)`; callback gets a point |
| `rm_quad_triangle_sym2` | `cubature::triangle_sym2` | `(f, ctx, vertices, out, detail)`; scalar output |
| `rm_quad_triangle_sym2_f32` | `cubature::triangle_sym2` | `(f, ctx, vertices, out, detail)`; scalar output |
| `rm_quad_tetrahedron_sym2` | `cubature::tetrahedron_sym2` | `(f, ctx, vertices, out, detail)`; scalar output |
| `rm_quad_tetrahedron_sym2_f32` | `cubature::tetrahedron_sym2` | `(f, ctx, vertices, out, detail)`; scalar output |
| `rm_quad_triangle_gauss` | `cubature::triangle_gauss` | `(f, ctx, vertices, order, out, detail)`; scalar output |
| `rm_quad_triangle_gauss_f32` | `cubature::triangle_gauss` | `(f, ctx, vertices, order, out, detail)`; scalar output |
| `rm_quad_tetrahedron_gauss` | `cubature::tetrahedron_gauss` | `(f, ctx, vertices, order, out, detail)`; scalar output |
| `rm_quad_tetrahedron_gauss_f32` | `cubature::tetrahedron_gauss` | `(f, ctx, vertices, order, out, detail)`; scalar output |
| `rm_quad_gauss_legendre_order_count` | `GAUSS_LEGENDRE_ORDERS.len` | No parameters; returns `uint32_t` count |
| `rm_quad_gauss_legendre_order` | `GAUSS_LEGENDRE_ORDERS` | `(index)`; returns order, or 0 for invalid index |
| `rm_quad_pair_points` | `Pair::kronrod_points` | `(pair)`; returns point count, or 0 for invalid pair |
| `rm_quad_code_name` | C error-kind mapping | `(kind)`; returns static string |
| `rm_quad_error_kind` | C error-kind extraction | `(code)`; returns `code & 255` |
| `rm_quad_error_kind_name` | C error-kind mapping | `(code)`; returns static string |
| `rm_quad_status_name` | `Status` mapping | `(status)`; returns static string |
| `rm_quad_version` | `VERSION` | No parameters; returns static core version string |

The last eight helpers return their data directly, rather than a return code.
Returned strings are NUL-terminated, static and must not be freed.
Unknown codes or statuses give the string `unknown`.

### Callbacks and options

The callback types are `double (*rm_quad_fn)(double x, void *ctx)` and
`float (*rm_quad_fn_f32)(float x, void *ctx)`. Each sample passes the same
caller-owned `ctx` pointer unchanged. It may be null if the callback accepts null.
Keep its data valid for the call. Callbacks must accept every sample and must
not invalidate the input or output objects, unwind, or `longjmp` out of the library.

`rm_quad_options` contains `double epsabs`, `double epsrel` and
`uint32_t max_evaluations`. Initialize it with `rm_quad_options_default(&options)`;
use `rm_quad_options_default_f32` for `rm_quad_options_f32`.
Both tolerances default to `1.49e-8` for f64 and `3.45e-4` for f32;
the evaluation budget defaults to `100000`. Fields can then be changed.
Tolerances must be finite and nonnegative; the budget must be at least 1.
If `epsabs` is zero, `epsrel` must be at least
`max(50 * EPSILON, 0.5e-28)` for the selected precision.
The convergence test is `abserr <= max(epsabs, epsrel * abs(value))`.

QAGP points must be strictly ordered from `a` toward `b`, inside the interval,
with fewer than `limit` points. With `npoints == 0`, QAGP gives the result of
`qags`; `points` may be null when `npoints` is 0.

### Results, return codes and detail

| Struct | Fields |
|---|---|
| `rm_quad_integral` | `double value, abserr`; `uint32_t evaluations, steps`; `int32_t status` |
| `rm_quad_rule` | `double result, abserr, resabs, resasc`; `uint32_t evaluations` |
| `rm_quad_extrapolation` | `double value, abserr` |

Each struct has an `_f32` counterpart with `float` in place of `double`.
`abserr` is an absolute error estimate. For a rule, `resabs` estimates the integral
of the absolute integrand and `resasc` its absolute deviation from its mean.
`evaluations` counts callback calls; `steps` counts subintervals or levels.

| Error kind | Header name | `rm_quad_code_name` | Meaning |
|---|---|---|---|
| 0 | `RM_QUAD_OK` | `ok` | Output written |
| 2 | `RM_QUAD_NON_FINITE_VALUE` | `non_finite_value` | Callback returned NaN or infinity |
| 3 | `RM_QUAD_INVALID_INPUT` | `invalid_input` | Invalid input; see reason |
| 5 | `RM_QUAD_NULL_POINTER` | `null_pointer` | Required pointer is null |
| 6 | `RM_QUAD_PANIC` | `panic` | Rust panic caught at the boundary |
| 7 | `RM_QUAD_UNKNOWN_ERROR` | `unknown_error` | Unmapped core error |

Computing functions and options defaults return 0 on success. Errors return
`kind + 256 * (position + 1)`, where `position` is zero-based among all C
arguments except `detail`. Both `ctx` and `out` count. If no argument is named,
the code is the kind alone. Both precisions use these argument lists:

| Routine (without `rm_quad_` or `_f32`) | Arguments used for positions |
|---|---|
| `options_default` | `out` |
| `gauss_legendre` | `f, ctx, a, b, n, out` |
| `gauss_kronrod` | `f, ctx, a, b, pair, out` |
| `qag` | `f, ctx, a, b, pair, limit, options, out` |
| `qags`, `qagi` | `f, ctx, a, b, limit, options, out` |
| `qagp` | `f, ctx, a, b, points, npoints, limit, options, out` |
| `tanh_sinh`, `exp_sinh`, `romberg`, `adaptive_simpson` | `f, ctx, a, b, options, out` |
| `sinh_sinh` | `f, ctx, options, out` |
| `trapezoid`, `simpson` | `y, n, dx, out` |
| `trapezoid_x` | `x, y, n, out` |
| `epsilon_limit` | `terms, n, out` |

A null pointer names itself; the first null in argument order wins. Arrays count
only when their length is positive. Non-finite callback results name `f`.
The C checks name `pair`, `limit`, or `n` for empty epsilon terms. Core invalid
input, panic and unknown errors have no argument name.

Decode the kind with `rm_quad_error_kind(code)` (`code & 255`), its static name
with `rm_quad_error_kind_name(code)`, and the position with `(code >> 8) - 1`.
Position -1 means no named argument. For example, code 1283 is kind 3,
`invalid_input`, at position 4. `rm_quad_code_name` continues to take a kind.
The code carries the kind and argument position; the reason and numbers are in
the detail struct.
There is no error state: a code can be decoded on any thread, after other calls
or after the originating thread exits.

Kinds 1 and 4 are unused. Integral status is a separate field:

| Status | Header name | `rm_quad_status_name` |
|---|---|---|
| 0 | `RM_QUAD_STATUS_CONVERGED` | `converged` |
| 1 | `RM_QUAD_STATUS_SUBDIVISION_LIMIT` | `subdivision_limit` |
| 2 | `RM_QUAD_STATUS_ROUNDOFF` | `roundoff` |
| 3 | `RM_QUAD_STATUS_BAD_INTEGRAND` | `bad_integrand` |
| 4 | `RM_QUAD_STATUS_NO_CONVERGENCE` | `no_convergence` |
| 5 | `RM_QUAD_STATUS_DIVERGENT` | `divergent` |
| 6 | `RM_QUAD_STATUS_EVALUATION_LIMIT` | `evaluation_limit` |
| 7 | `RM_QUAD_STATUS_UNKNOWN` | `unknown` |

Statuses 1 through 5 correspond to QUADPACK `ier` codes.
A status other than 0 still comes with return code 0 and the best value found.
Check the return code before reading `out`, then inspect the integral status.
Every nonzero return code leaves `out` unchanged.

Rust panics that unwind inside the boundary are caught and return code 6.
This does not permit callbacks to unwind across the C ABI, and cannot catch
process aborts or repair invalid pointers.

### Error details

The last argument of each computing function is `rm_quad_error_detail *detail`.
Null is allowed and never causes a null pointer error. There is one struct for
f64 and f32; f32 numbers widen exactly to `double`.

```c
typedef struct rm_quad_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_quad_error_detail;
```

The size is 208 bytes. Offsets in bytes are:

| Field | Offset |
|---|---|
| `code` | 0 |
| `set` | 4 |
| `expected` | 8 |
| `found` | 16 |
| `index` | 24 |
| `expected_value` | 32 |
| `found_value` | 40 |
| `field` | 48 |
| `reason` | 80 |

`code` holds the full return code. A numeric field is valid only when its bit
is present in `set`; fields without their bit are zero.

| Bit macro | Value | Numeric field |
|---|---|---|
| `RM_QUAD_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_QUAD_DETAIL_FOUND` | 2 | `found` |
| `RM_QUAD_DETAIL_INDEX` | 4 | `index` |
| `RM_QUAD_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_QUAD_DETAIL_FOUND_VALUE` | 16 | `found_value` |

This crate fills only `expected_value` (the callback argument `x`) and
`found_value` (the non-finite callback `value`), with `set` 24. It leaves
`expected`, `found` and `index` zero. Other errors have `set` zero.

`field` is `f` for a non-finite callback value, the argument name for a null
pointer, or `pair`, `limit` or `n` for the C checks. It is empty for core invalid
input, panic and unknown errors. `reason` contains the core invalid-input reason
or the C-layer reason, including `the pointer is null` for a null pointer and
`the library had an internal error` for a caught panic. Both text fields are
UTF-8, NUL-terminated and zero padded; truncation preserves UTF-8 boundaries
(at most 31 bytes for `field` and 127 for `reason`).

The library writes the whole struct once for every outcome and never reads it.
Success writes every byte as zero. Supply one struct per call in progress,
aligned, writable and exclusively accessible, with no overlap with any other
argument; overlap is not checked.

The options defaults (`rm_quad_options_default`, `rm_quad_options_default_f32`)
and the fixed helpers (`rm_quad_error_kind`, `rm_quad_error_kind_name`,
`rm_quad_code_name`, `rm_quad_status_name`, `rm_quad_version`,
`rm_quad_gauss_legendre_order_count`, `rm_quad_gauss_legendre_order`,
`rm_quad_pair_points`) have no `detail` argument.

### Pairs, workspace and arrays

| `pair` | Header name | Kronrod points |
|---|---|---|
| 1 | `RM_QUAD_PAIR_GK15` | 15 |
| 2 | `RM_QUAD_PAIR_GK21` | 21 |
| 3 | `RM_QUAD_PAIR_GK31` | 31 |
| 4 | `RM_QUAD_PAIR_GK41` | 41 |
| 5 | `RM_QUAD_PAIR_GK51` | 51 |
| 6 | `RM_QUAD_PAIR_GK61` | 61 |

Other pair keys are invalid input for integration. Gauss-Legendre accepts orders
1 through 20, 24, 32, 40, 48, 64, 96 and 128; use the order helpers to enumerate.
`rm_quad_gauss_legendre_order` uses a zero-based index.

For `qag`, `qags` and `qagi`, `limit` must be 50, 200 or 1000. The work area is
on the stack of each call; allow enough stack for the selected capacity.
C does not receive the final partition of the work area or a workspace object.

Array lengths `n` use `size_t`. With `n = 0`, no array is read and array pointers
may be null; the core still validates the empty input and can return code 3.
With `n > 0`, each array must contain `n` aligned, initialized, readable elements
in one allocation, with total byte size at most `isize::MAX`, valid for the call.
`rm_quad_epsilon_limit` takes all sequence terms in one call and returns the last
extrapolation. At least one term is required; the library gives no epsilon table
object to retain between calls.

### Pointer and thread rules

A null callback, options pointer, output pointer, or array pointer with `n > 0`
returns kind 5 with its argument position before the call reads those inputs or invokes the callback.
`ctx` and `detail` may be null. Non-null inputs must be aligned, initialized and
readable. Outputs must be aligned, writable, exclusively accessible and disjoint
from inputs and from each other. Null checks do not validate non-null pointers.

There is no global state. Calls with separate data may run concurrently;
`capi/tests/threads.rs` checks concurrent results against sequential results.
A callback and its context must be safe for the threads that call it.

### Example

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-quad/blob/main/capi/examples/example.c) uses default
options, prints three integrals and sampled Simpson data, then shows error detail
for an unsupported workspace limit. The gate builds it with both libraries and
compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
qags: 0.785398163397 error 8.72e-15 evaluations 21 converged
qagi: 1.57079632679 error 2.58e-10 evaluations 45 converged
tanh_sinh_f32: 0.7854 error 8.24e-05 evaluations 29 converged
simpson: 41.3333333333
error: 1283 invalid_input position 4: limit must be 50, 200 or 1000
detail: limit: limit must be 50, 200 or 1000
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
