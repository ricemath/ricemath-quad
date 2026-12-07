# C library

## Units, precision and sources

Limits, break points and spacing use coordinate units X; callbacks and samples use
integrand units Y. Integral values, absolute error estimates and absolute tolerances
use X × Y; relative tolerances, counts, orders, pair codes and status codes are
dimensionless. Sequence limits and their errors have the units of the sequence terms.
Finite-interval routines require finite limits; `qagi` requires at least one infinite
limit and `exp_sinh` exactly one. Samples must be finite and nonempty; explicit
coordinate and sample arrays must have equal lengths. Negative or zero spacing is
allowed. See the API sections below for each surface's names and argument ranges.

The core algorithms compute in the selected caller type (`f32` or `f64`), including
intermediate sums and error estimates. An f32 call is not an f64 integration rounded
at return. Computing published coefficients in f64 and rounding each once to f32 is
a separate convention: Simpson's rational factors instead use caller-type arithmetic.
Generated Gauss/Kronrod nodes and weights are stored in f64 and converted once to
the selected type (PLAN Q7). Double exponential pi constants are converted before
node transforms. Callback arithmetic in the host language has its own rounding;
rounding callback arguments and returns does not change that arithmetic.

Source, locator and reading status are recorded in the corresponding `spec/*.yaml`
files and `PROVENANCE.md` at the repository root. Unread texts use `read: none`;
missing locators remain `missing`. Descriptive route/function labels do not assert
a source reading, and a citation via another source does not claim direct reading.
The seed did not read the cited papers or the QUADPACK book.

The C library in `capi/` is a thin layer over the Rust crate, with no algorithm of
its own. Its results have the bits of the Rust crate: `capi/tests/replay.rs`
replays every fixture row through the C boundary for both f64 and f32 and compares
result fields with the core, bit for bit. The C library is not published.
The public header is [ricemath_quad.h](../capi/include/ricemath_quad.h).

## Build and link on Linux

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

## Functions

Names follow `rm_quad_<routine>` for f64 (`double`), with the ending `_f32`
for f32 (`float`). The f32 callbacks, options and result structs also end in `_f32`.
Integer fields have the same types in both precisions.

The common adaptive form is `(f, ctx, a, b, options, out, detail)`.
`options` points to a const options struct; `out` and optional `detail` point to
writable result and error structs. In the table, parameters are in call order;
“adds” means after `b` and before `options`. Fixed rules have no `options`.
Scalar results use `double *out` or `float *out`.
All 40 exported functions are listed below; the header gives full declarations.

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

## Callbacks and options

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

## Results, return codes and detail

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

## Error details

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

## Pairs, workspace and arrays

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

## Pointer and thread rules

A null callback, options pointer, output pointer, or array pointer with `n > 0`
returns kind 5 with its argument position before the call reads those inputs or invokes the callback.
`ctx` and `detail` may be null. Non-null inputs must be aligned, initialized and
readable. Outputs must be aligned, writable, exclusively accessible and disjoint
from inputs and from each other. Null checks do not validate non-null pointers.

There is no global state. Calls with separate data may run concurrently;
`capi/tests/threads.rs` checks concurrent results against sequential results.
A callback and its context must be safe for the threads that call it.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) uses default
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
