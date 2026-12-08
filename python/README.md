# pyrmathquad

This package calculates one-dimensional integrals (quadrature) in f64 and f32.
It is for Python users who do science and engineering calculations.
It has the QUADPACK routines QAG, QAGS and QAGI, Gauss-Legendre and Gauss-Kronrod rules, and double exponential rules.
It also has Romberg, adaptive Simpson, and the sampled trapezoid and Simpson rules.

## Install

```sh
pip install pyrmathquad
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-quad/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-quad/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-quad/blob/main/docs/python-notes.md).

## Example

This example integrates x squared from 0 to 1 with QAGS.
It then applies Simpson's rule to five samples with spacing 1.

```python
import pyrmathquad as quad

result = quad.qags(lambda x: x * x, 0.0, 1.0)
print(f"value: {result.value:.12f}")
print(f"converged: {result.status == quad.Status.CONVERGED}")
print(f"evaluations: {result.evaluations}")
print(f"simpson: {quad.simpson([1, 4, 9, 16, 25], 1):.6f}")
```

The program prints these lines:

```text
value: 0.333333333333
converged: True
evaluations: 21
simpson: 41.333333
```

## What you can calculate

Each function has an `_f32` form that rounds to f32, except `gauss_legendre_orders` and `pair_points`.

- Adaptive QUADPACK: `qag`, `qags`, `qagi`.
- Fixed rules: `gauss_legendre`, `gauss_kronrod`, `gauss_legendre_orders`, `pair_points`.
- Double exponential rules: `tanh_sinh`, `exp_sinh`, `sinh_sinh`.
- Other adaptive rules: `romberg`, `adaptive_simpson`.
- Sampled data: `trapezoid`, `trapezoid_x`, `simpson`.
- Sequences: `epsilon_limit`.
- Options: `default_options` and the `Options` class.

A result is a frozen record: `Integral`, `RuleEstimate` or `Extrapolation`.
A non-converged `Integral.status` (a `Status` value) is not an exception.
Always read `status` and `abserr`.

## Errors and number types

A failed call raises a subclass of `QuadError`.

- `InvalidInputError`: an argument is not valid. It has the field `reason`.
- `NonFiniteValueError`: the integrand returned NaN or infinity. It has the fields `x` and `value`.
- `LibraryNotFoundError` (an `OSError`): the native library did not load.

`QuadError` has the fields `code` and `code_name`.
If your integrand raises an exception, the call raises that same exception.
Limits, samples and results are Python `float`.
The `_f32` form rounds its arguments, samples and callback returns to f32.

## Accuracy

The validation report checks each routine at f64 and at f32.
Route O uses mpmath at 60 digits, and route X uses independent references such as SciPy.
The value `max_o_ratio` is the error divided by the route tolerance.
It is not a relative error and not a promised accuracy.
Read the [validation report](https://github.com/ricemath/ricemath-quad/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-quad` (https://crates.io/crates/ricemath-quad).
The [Python guide](https://github.com/ricemath/ricemath-quad/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
