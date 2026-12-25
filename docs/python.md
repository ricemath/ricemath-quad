# Python binding

## Units, precision and sources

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

## Status

Parts 1 to 4 are done: the standard-library ctypes package, every routine in
both precisions, fixture replay with equal bits, thread checks and this checked
example. The pyo3 package (`python/pyo3/`) is also done; see "pyo3 package".
The gate builds the pyo3 wheel.

## Why ctypes

The package adds no crate and needs only the Python standard library at runtime.
It loads the C library built by the offline, locked Cargo build. The separate pyo3 package is also implemented. The ctypes route needs no
Python extension build tool. Neither Python package exposes `qagp`.

## Install

The PyPI package `pyrmathquad` is an abi3 platform wheel with the compiled pyo3
module `pyrmathquad._native_pyo3` inside, so no build step is needed. It needs Python 3.11
or later and has no runtime dependency. `.github/workflows/wheels.yml` builds the wheels for
Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (x64).

```sh
pip install pyrmathquad
```

```python
import pyrmathquad
```

Without the compiled module (a source checkout), the ctypes layer loads
`RICEMATH_QUAD_LIB` if it is set, else the repository library in
`target/release/`.

To build from source, install cargo and maturin, then run:

```sh
cd python && maturin build --release -o ../target/wheels
```

## Setup

From the repository root, build the shared library and run the example:

```sh
cargo build --release -p ricemath-quad-capi
PYTHONPATH=python python3 python/examples/example.py
```

Use `--offline --locked -j 2` for the repository's offline build. Put `python/`
on `PYTHONPATH` to import `pyrmathquad`. By default the package loads the
platform's library from `target/release/`: `libricemath_quad_capi.so` on Linux,
`libricemath_quad_capi.dylib` on macOS or `ricemath_quad_capi.dll` on Windows.
Set `RICEMATH_QUAD_LIB=<path>` to load a shared library elsewhere; the package
must still be on the Python import path. Loading happens at import time.

## API

All public names are listed below. Unsuffixed functions use f64. Each `_f32`
twin uses the C float entry point, rounding arguments, samples and callback
returns to f32. Python receives both precisions as Python floats. Frozen result
records and `Options` are shared by both precisions.

| Python function | f32 twin | C function (append `_f32` for twin) | Arguments and result |
|---|---|---|---|
| `default_options` | `default_options_f32` | `rm_quad_options_default` | `()` → `Options` |
| `gauss_legendre` | `gauss_legendre_f32` | `rm_quad_gauss_legendre` | `(f, a, b, n)` → float |
| `gauss_kronrod` | `gauss_kronrod_f32` | `rm_quad_gauss_kronrod` | `(f, a, b, pair)` → `RuleEstimate` |
| `qag` | `qag_f32` | `rm_quad_qag` | `(f, a, b, pair=Pair.GK21, limit=200, options=None)` → `Integral` |
| `qags` | `qags_f32` | `rm_quad_qags` | `(f, a, b, limit=200, options=None)` → `Integral` |
| `qagi` | `qagi_f32` | `rm_quad_qagi` | Same as `qags`; infinite endpoints allowed |
| `cauchy_pv` | `cauchy_pv_f32` | `rm_quad_cauchy_pv` | `(f, a, b, c, limit=200, options=None)` → `Integral`; `f` leaves out `1 / (x - c)` |
| `cauchy_pv_infinite` | `cauchy_pv_infinite_f32` | `rm_quad_cauchy_pv_infinite` | `(f, c, limit=200, options=None)` → `Integral`, whole line |
| `tanh_sinh` | `tanh_sinh_f32` | `rm_quad_tanh_sinh` | `(f, a, b, options=None)` → `Integral` |
| `exp_sinh` | `exp_sinh_f32` | `rm_quad_exp_sinh` | Same form; one infinite endpoint |
| `sinh_sinh` | `sinh_sinh_f32` | `rm_quad_sinh_sinh` | `(f, options=None)` → `Integral`, whole line |
| `romberg` | `romberg_f32` | `rm_quad_romberg` | `(f, a, b, options=None)` → `Integral` |
| `adaptive_simpson` | `adaptive_simpson_f32` | `rm_quad_adaptive_simpson` | `(f, a, b, options=None)` → `Integral` |
| `trapezoid` | `trapezoid_f32` | `rm_quad_trapezoid` | `(y, dx)` → float |
| `trapezoid_x` | `trapezoid_x_f32` | `rm_quad_trapezoid_x` | `(x, y)` → float; lengths must agree |
| `simpson` | `simpson_f32` | `rm_quad_simpson` | `(y, dx)` → float |
| `weights_trapezoid_x` | `weights_trapezoid_x_f32` | `rm_quad_weights_trapezoid_x` | `(x)` → list of weights; NumPy arrays are used without a copy in the ctypes layer |
| `cumulative_trapezoid_x` | `cumulative_trapezoid_x_f32` | `rm_quad_cumulative_trapezoid_x` | `(x, y)` → list of running areas; NumPy arrays are used without a copy in the ctypes layer |
| `cumulative_trapezoid` | `cumulative_trapezoid_f32` | `rm_quad_cumulative_trapezoid` | `(y, dx)` → list of running areas; NumPy arrays are used without a copy in the ctypes layer |
| `weights_simpson_x` | `weights_simpson_x_f32` | `rm_quad_weights_simpson_x` | `(x)` → list of weights; NumPy arrays are used without a copy in the ctypes layer |
| `cumulative_simpson_x` | `cumulative_simpson_x_f32` | `rm_quad_cumulative_simpson_x` | `(x, y)` → list of running areas; NumPy arrays are used without a copy in the ctypes layer |
| `weights_between` | `weights_between_f32` | `rm_quad_weights_between` | `(x, a, b)` → list of weights; NumPy arrays are used without a copy in the ctypes layer |
| `simpson_x` | `simpson_x_f32` | `rm_quad_simpson_x` | `(x, y)` → float; NumPy arrays are used without a copy in the ctypes layer |
| `trapezoid_x_u` | `trapezoid_x_u_f32` | `rm_quad_trapezoid_x_u` | `(x, y, u_y)` → `(value, uncertainty)`; NumPy arrays are used without a copy in the ctypes layer |
| `simpson_x_u` | `simpson_x_u_f32` | `rm_quad_simpson_x_u` | `(x, y, u_y)` → `(value, uncertainty)`; NumPy arrays are used without a copy in the ctypes layer |
| `integral_u_cov` | `integral_u_cov_f32` | `rm_quad_integral_u_cov` | `(weights, y, cov)` → `(value, uncertainty)`; `cov` is n*n, row by row; NumPy arrays are used without a copy in the ctypes layer |
| `integral_u_with_common` | `integral_u_with_common_f32` | `rm_quad_integral_u_with_common` | `(weights, y, u_y, u_common)` → `(value, uncertainty)`; NumPy arrays are used without a copy in the ctypes layer |
| `trapezoid_xy_u` | `trapezoid_xy_u_f32` | `rm_quad_trapezoid_xy_u` | `(x, u_x, y, u_y)` → `(value, uncertainty)`; NumPy arrays are used without a copy in the ctypes layer |
| `peak_area_with_baseline` | `peak_area_with_baseline_f32` | `rm_quad_peak_area_with_baseline` | `(x, y, u_y, i_start, i_end, n_base)` → `(value, uncertainty)`; NumPy arrays are used without a copy in the ctypes layer |
| `epsilon_limit` | `epsilon_limit_f32` | `rm_quad_epsilon_limit` | `(terms)` → `Extrapolation` |
| `gauss_legendre_orders` | — | `rm_quad_gauss_legendre_order_count`, `rm_quad_gauss_legendre_order` | `()` → tuple of supported orders |
| `pair_points` | — | `rm_quad_pair_points` | `(pair)` → Kronrod point count, or 0 for invalid pair |

| Public type | C counterpart | Fields or values |
|---|---|---|
| `Options` | `rm_quad_options`, `rm_quad_options_f32` | `epsabs`, `epsrel`, `max_evaluations` |
| `Integral` | `rm_quad_integral`, `rm_quad_integral_f32` | `value`, `abserr`, `evaluations`, `steps`, `status` |
| `RuleEstimate` | `rm_quad_rule`, `rm_quad_rule_f32` | `result`, `abserr`, `resabs`, `resasc`, `evaluations` |
| `Extrapolation` | `rm_quad_extrapolation`, `rm_quad_extrapolation_f32` | `value`, `abserr` |
| `Status` | `RM_QUAD_STATUS_*` | Integer enum: `CONVERGED=0`, `SUBDIVISION_LIMIT=1`, `ROUNDOFF=2`, `BAD_INTEGRAND=3`, `NO_CONVERGENCE=4`, `DIVERGENT=5`, `EVALUATION_LIMIT=6`, `UNKNOWN=7` |
| `Pair` | `RM_QUAD_PAIR_*` | Integer enum: `GK15=1`, `GK21=2`, `GK31=3`, `GK41=4`, `GK51=5`, `GK61=6` |
| `QuadError` | Nonzero native return code | Base exception; `code`, `code_name` |
| `InvalidInputError` | Code 3, `rm_quad_error.reason` | Inherits `code`, `code_name`; adds `reason` |
| `NonFiniteValueError` | Code 2, `rm_quad_error` | Inherits `code`, `code_name`; adds offending `x`, `value` |
| `LibraryNotFoundError` | Shared library load failure | Subclass of `OSError`; message in `args`, chained loader error in `__cause__` |

A non-converged status is an `Integral.status` field, not an exception. Inspect
it even when a call returns normally: the result contains the best estimate
found. `abserr` is an absolute error estimate; `resabs` estimates the integral of
`abs(f)` and `resasc` its absolute deviation from its mean. `evaluations` counts
samples and `steps` counts subintervals or levels.

`options=None` reads native defaults: both tolerances are `1.49e-8` for f64 or
`3.45e-4` for f32, with `max_evaluations=100000`. Construct `Options` to override
them. Tolerances must be finite and nonnegative, and the budget at least 1.
With zero `epsabs`, `epsrel` must be at least `max(50 * EPSILON, 0.5e-28)`.
The stopping test is `abserr <= max(epsabs, epsrel * abs(value))`.

The workspace `limit` must be 50, 200 or 1000; each call owns its stack workspace.
Finite-range routines accept reversed limits but reject infinite endpoints.
Sampled routines take Python sequences; the binding copies them into native
arrays. `epsilon_limit` requires at least one term and returns the last
extrapolation, with no persistent table object. For the underlying numerical
methods and C validation rules, see [the C API](c-api.md).

## Callbacks

Pass a callable `f(x)` returning a real number. If it raises, the binding retains
the original exception, stops native integration with NaN and raises that same
exception after returning from C. Exceptions never unwind across the C ABI.
A non-real return raises `TypeError`. A returned NaN or infinity instead raises
`NonFiniteValueError`, including the sample and returned value.

The C header specifies no global state: calls on separate data can run at the
same time. ctypes releases the Python lock during the C call and takes it again
for a Python callback. Native callbacks can therefore run without the Python
lock; Python integrands still require it for each evaluation. Protect any shared
mutable state in user callbacks. Each binding call owns its callback exception
storage and native outputs, so an exception in one thread belongs to that call.
`python/tests/test_threads.py` compares eight threads against serial calls in
both precisions, four times over, and checks exception isolation.

## Equal bits

Part 3's `python/tests/test_replay.py` replays all 986 catalog calls, covering
every routine in f64 and f32, against the Rust core's fixture replay output.
Native catalog callbacks run through the C library's test-only `catalog`
feature; result fields match bit for bit and return codes agree. Python
callbacks also replay the arithmetic families `runge`, `lorentz`, `alg2` and
`alg4`. The gate builds the catalog library separately in `target/python`;
normal use does not require that feature.

Python's `math` functions may differ in the last bit from the Rust core's `libm`.
The native catalog uses the core's arithmetic and transcendental functions;
the Python arithmetic callback checks do not claim equal bits for Python
transcendental functions or for arbitrary rearrangements of arithmetic.

## pyo3 package

`python/pyo3/` holds a second binding, the module `pyrmathquad._native_pyo3`, written with
pyo3. It has its own `Cargo.lock` and is not in the workspace.

The wheel `pyrmathquad` uses the compiled module: `python/pyproject.toml` builds with maturin,
and `import pyrmathquad` takes its names from `pyrmathquad._native_pyo3` when that module is present.
The ctypes layer (`pyrmathquad/_native.py`, `_rules.py`, `_sampled.py`) stays in the package as
the fallback for a self-built C library: a source checkout without the compiled module loads
it through `RICEMATH_QUAD_LIB`. `python/pyo3/tests/test_parity.py` checks that both expose the
same names, signatures and error classes.

Build the wheel with `cd python && maturin build --offline --release`. The wheel
is abi3: one wheel serves Python 3.11 and newer.

The package has the same names, parameters and exception classes as the ctypes package.
Each routine exists in f64 and in f32 (suffix `_f32`).

The batch functions `gauss_legendre_batch`, `trapezoid_batch` and `simpson_batch` (and their
`_f32` forms) take the buffer protocol. The formats are `d` (f64), `f` (f32) and `i` (codes).
The sample layout is sample-major: `y[i * series + lane]`. numpy arrays work through the
buffer protocol; numpy is not needed. `batch_kernel()` names the SIMD kernel in use.

Equal bits: `python/pyo3/tests/test_replay.py` replays the catalog calls of `target/python/catalog_results.tsv`
through the pyo3 functions. The Python callable calls the catalog callback of the C library
through ctypes, so the integrand values are the Rust `libm` bits. Codes and result bits
equal the Rust core. The batch functions replay the sample lines and the finite catalog
problems.

Call overhead: `python/pyo3/bench/overhead.py` measures nanoseconds per call (median of
5 repeats). The numbers vary per machine, and the gate does not compare them.

The table of a full run is not yet in this document: run `python/pyo3/bench/overhead.py` and paste its table and `Machine:` line here.

## Example

[python/examples/example.py](../python/examples/example.py) uses default options
for `qags` and `qagi` of `1 / (1 + x * x)`. It rounds every operation of the f32
integrand with `ctypes.c_float`, integrates five samples with Simpson's rule,
and catches `InvalidInputError` for `limit=51`. Run it as shown in Setup. The
gate compares its output with this block, which also equals the checked
[C example](../capi/examples/example.c) output.

<!-- expected output of python/examples/example.py -->
```text
qags: 0.785398163397 error 8.72e-15 evaluations 21 converged
qagi: 1.57079632679 error 2.58e-10 evaluations 45 converged
tanh_sinh_f32: 0.7854 error 8.24e-05 evaluations 29 converged
simpson: 41.3333333333
error: 3 invalid_input: limit must be 50, 200 or 1000
```
