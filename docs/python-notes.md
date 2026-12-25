# pyrmathquad: notes for Python users

## Number types

Limits, spacing and tolerances are Python `float` values.
A Python `int` also works.
Counts, orders and `limit` are Python `int` values.
Every routine has an `_f32` form, for example `qags_f32`.
The `_f32` form rounds its arguments, samples and callback results to f32.
It returns Python floats that hold the f32 results.
`gauss_legendre_orders` and `pair_points` have no `_f32` form.

```python
import pyrmathquad as quad

print(quad.default_options().epsrel)
print(quad.default_options_f32().epsrel)
```

## Callbacks

An integrand is a callable `f(x)` that returns a real number.
A result that is not a real number raises `TypeError`.
If the callable raises an exception, the call raises the same exception.
A NaN or an infinity from the callable raises `NonFiniteValueError`.
This error has the fields `x` and `value`.

```python
import math

import pyrmathquad as quad

try:
    quad.qags(lambda x: math.nan, 0.0, 1.0)
except quad.NonFiniteValueError as err:
    print(err.code_name)
```

## Sequences in and out

Sampled rules take Python sequences of floats.
A list, a tuple and an `array.array` work.
A `str` raises `TypeError`.
The samples must be finite and not empty.
A NaN or an infinity in the samples or in the spacing raises `InvalidInputError`.
Each result is a Python float or a frozen record.
`gauss_legendre_orders` returns a tuple of integers.

```python
import array

import pyrmathquad as quad

print(quad.simpson([1, 4, 9, 16, 25], 1))
print(quad.trapezoid(array.array("d", [1, 4, 9, 16, 25]), 1))
```

## Result records and status

`qag`, `qags`, `qagi` and the other adaptive rules return an `Integral`.
`Integral` has the fields `value`, `abserr`, `evaluations`, `steps` and `status`.
The record is frozen.
The field `status` is a `Status` value.
A status that is not `CONVERGED` does not raise an exception.
Read `status` and `abserr` after every call.

```python
import pyrmathquad as quad

result = quad.qags(lambda x: x * x, 0.0, 1.0)
print(result.status == quad.Status.CONVERGED, result.evaluations)
```

## Exceptions

An error of the library raises `QuadError` or a subclass of it.
The class follows the status code of the C library:

| Code | Name | Python class | Fields |
|---|---|---|---|
| 2 | `non_finite_value` | `NonFiniteValueError` | `x`, `value` |
| 3 | `invalid_input` | `InvalidInputError` | `reason` |

Every `QuadError` has the fields `code` and `code_name`.
The Rust error `InvalidInput` becomes code 3 and the Rust error `NonFiniteValue` becomes code 2.
`LibraryNotFoundError` is an `OSError` and has none of these fields.

```python
import pyrmathquad as quad

try:
    quad.qags(lambda x: x, 0.0, 1.0, limit=51)
except quad.InvalidInputError as err:
    print(err.code, err.code_name, err.reason)
```

## Keyword arguments and defaults

Each routine accepts its arguments by position or by keyword.
`qag` has the defaults `pair=Pair.GK21`, `limit=200` and `options=None`.
`qags` and `qagi` have the defaults `limit=200` and `options=None`.
The other adaptive rules have the default `options=None`.
With `options=None`, a call uses the defaults of `default_options()`.
The `limit` must be 50, 200 or 1000.

```python
import pyrmathquad as quad

options = quad.Options(epsabs=1e-10, epsrel=1e-10, max_evaluations=10000)
result = quad.qags(lambda x: x * x, a=0.0, b=1.0, options=options)
print(result.status == quad.Status.CONVERGED)
```

## Threads and the GIL

A Python integrand needs the GIL for each evaluation.
The compiled module calls the integrand with the GIL held.
The batch functions `trapezoid_batch` and `simpson_batch` release the GIL while they calculate.
The ctypes layer releases the Python lock during each call of the C library.
It takes the lock again for a Python callback.
Each call has its own buffers and its own exception storage.
Protect shared state in your integrand.

## Compiled module and ctypes layer

The package has two layers.
The wheel holds the compiled pyo3 module `pyrmathquad._native_pyo3`.
When the module exists, `import pyrmathquad` takes its public names from the module.
`pyrmathquad._backend` is the module.
A source checkout without the compiled module uses the ctypes layer over a C library, and `pyrmathquad._backend` is `None`.
Both layers have the same names, signatures and exception classes.

```python
import pyrmathquad as quad

print(quad.__version__)
print(quad._backend is None)
```

The last line prints `False` for an installed wheel.
It prints `True` for a source checkout without the compiled module.

## Batch functions of the compiled module

The compiled module also has `gauss_legendre_batch`, `trapezoid_batch`, `simpson_batch` and their `_f32` forms.
They take the buffer protocol with the formats `d` (f64), `f` (f32) and `i` (codes).
The sample layout is sample-major: `y[i * series + lane]`.
`batch_kernel()` names the SIMD kernel in use.
The ctypes layer does not have these functions.
NumPy arrays work through the buffer protocol, and NumPy is not needed.

```python
# not run: the batch functions exist only in the compiled module.
import array

import pyrmathquad as quad

y = array.array("d", [1, 4, 9, 16, 25])
values = array.array("d", [0.0])
codes = array.array("i", [0])
quad.simpson_batch(y, 1, array.array("d", [1.0]), values, codes)
print(values[0], codes[0])
```

## Differences from the Rust API

The Rust functions take closures and a workspace.
The Python functions take a callable and the number `limit` (50, 200 or 1000) for the workspace size.
The Python functions return records, tuples and floats.
`qagp` is not in the Python package.
A finite-range routine accepts reversed limits and rejects infinite limits.
`qagi` needs at least one infinite limit, and `exp_sinh` needs exactly one.

## Source package and free-threaded Python

The source package holds the Rust sources of the library, of `capi/` and of `python/pyo3/`, and it holds no built C library.
The pyo3 module links the crate in `capi/` as a Rust library and keeps every exported C function (the list in `python/pyo3/src/keep.rs` is made by `tools/gen_keep.py` from the C header), so the ctypes layer loads the C functions from the module file when no other library is found.
The free-threaded wheel for Python 3.14t is built with `--no-default-features --features free-threaded`, which turns off abi3 and declares that the module does not need the GIL.
