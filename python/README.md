# pyrmathquad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-quad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-quad/blob/main/vb/README.md)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

It is for Python users who do science and engineering calculations.
It has the QUADPACK routines QAG, QAGS and QAGI, Gauss-Legendre and Gauss-Kronrod rules,
and double exponential rules.
It also has Romberg, adaptive Simpson, and the sampled trapezoid and Simpson rules.
QUADPACK is a set of numerical integration methods.

## Install

```sh
pip install pyrmathquad
```

- Python 3.11 or later is required.
- Wheels support Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.
- Import the package with `import pyrmathquad as quad`.

Read the [install guide](https://github.com/ricemath/ricemath-quad/blob/main/docs/python-install.md),
the [wheel notes](https://github.com/ricemath/ricemath-quad/blob/main/docs/python-wheels.md)
and the [notes for Python users](https://github.com/ricemath/ricemath-quad/blob/main/docs/python-notes.md).
The [Python guide](https://github.com/ricemath/ricemath-quad/blob/main/docs/python.md)
has build instructions and implementation details.

**Platforms and packages:**

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (see the list above) | wheel | on PyPI |
| Other systems with a Rust compiler (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheel without abi3 | built by the workflow, not on PyPI yet |

## Quick start

This program integrates x squared from 0 to 1 with QAGS.
It then applies Simpson's rule to five samples with spacing 1.

```python
import pyrmathquad as quad

result = quad.qags(lambda x: x * x, 0.0, 1.0)
print(f"value: {result.value:.12f}")
print(f"converged: {result.status == quad.Status.CONVERGED}")
print(f"evaluations: {result.evaluations}")
print(f"simpson: {quad.simpson([1, 4, 9, 16, 25], 1):.6f}")
print(f"32-bit value: {quad.qags_f32(lambda x: x * x, 0.0, 1.0).value:.6f}")
```

```text
value: 0.333333333333
converged: True
evaluations: 21
simpson: 41.333333
32-bit value: 0.333333
```

This program shows how to read an input error. An empty list has no area to calculate.

```python
import pyrmathquad as quad

try:
    quad.trapezoid([], 1.0)
except quad.InvalidInputError as error:
    print(error.code_name)
    print(error.reason)
```

```text
invalid_input
at least one sample is required
```

## Functions

- [qag](#qag)
- [qags](#qags)
- [qagi](#qagi)
- [cauchy_pv](#cauchy_pv)
- [cauchy_pv_infinite](#cauchy_pv_infinite)
- [gauss_legendre](#gauss_legendre)
- [gauss_kronrod](#gauss_kronrod)
- [gauss_legendre_orders](#gauss_legendre_orders)
- [pair_points](#pair_points)
- [tanh_sinh](#tanh_sinh)
- [exp_sinh](#exp_sinh)
- [sinh_sinh](#sinh_sinh)
- [romberg](#romberg)
- [adaptive_simpson](#adaptive_simpson)
- [trapezoid](#trapezoid)
- [trapezoid_x](#trapezoid_x)
- [weights_trapezoid_x](#weights_trapezoid_x)
- [cumulative_trapezoid_x](#cumulative_trapezoid_x)
- [cumulative_trapezoid](#cumulative_trapezoid)
- [weights_simpson_x](#weights_simpson_x)
- [cumulative_simpson_x](#cumulative_simpson_x)
- [weights_between](#weights_between)
- [simpson_x](#simpson_x)
- [trapezoid_x_u](#trapezoid_x_u)
- [simpson_x_u](#simpson_x_u)
- [integral_u_cov](#integral_u_cov)
- [integral_u_with_common](#integral_u_with_common)
- [trapezoid_xy_u](#trapezoid_xy_u)
- [peak_area_with_baseline](#peak_area_with_baseline)
- [simpson](#simpson)
- [epsilon_limit](#epsilon_limit)
- [gauss_legendre_batch](#gauss_legendre_batch)
- [trapezoid_batch](#trapezoid_batch)
- [simpson_batch](#simpson_batch)
- [batch_kernel](#batch_kernel)
- [default_options](#default_options)

Each numerical function has an `_f32` form in the same section.
`gauss_legendre_orders`, `pair_points` and `batch_kernel` have one form only.
The call signatures use `Callable` and `Sequence` from `collections.abc`.
A callable is a function that you can call. A sequence is a list, tuple or similar ordered group.

Units in the tables use X for the horizontal axis and Y for the curve height.
For example, X can be seconds and Y can be litres per second.
The area then has units X × Y, or litres. Counts and relative errors have no unit.
A finite number is a number other than NaN (not a number) or infinity.
An integrand is the curve function `f`. An interval is a range between two ends.
A callback is a function that the library calls, such as `f`.
A sample is one measured value. A Gauss-Kronrod pair uses two rules on shared points.
The gap between their answers gives an error estimate.
A tolerance is the error that you accept. An adaptive method does more work where needed.
An error estimate describes the possible error. It is not a strict bound.
Extrapolation uses several estimates to guess their limit.
A double exponential method changes the variable to reduce the weight near the ends.

The batch functions calculate several integrals in one call.
Each independent integral is a series, also called a lane.
A buffer is an object that gives access to a block of numbers, such as `array.array`.
Use type code `"d"` for 64-bit buffers and `"f"` for `_f32` buffers.
Use type code `"i"` for the 32-bit integer output codes.
Buffers must store their numbers together with no gaps (C-contiguous).
Output buffers must be writable. Keep output buffers separate from each other.
These functions are available in the installed wheel.

### qag

**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

**Call:**

```text
qag(f: Callable[[float], float], a: float, b: float, pair: Pair = Pair.GK21, limit: int = 200, options: Options | None = None) -> Integral
qag_f32(f: Callable[[float], float], a: float, b: float, pair: Pair = Pair.GK21, limit: int = 200, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `pair` | `Pair` | None | Rule size; see below. | `Pair.GK15`, `GK21`, `GK31`, `GK41`, `GK51` or `GK61`. |
| `limit` | `int` | None | Maximum number of parts of the range. | 50, 200 or 1000; default 200. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

The default pair is `Pair.GK21`. The digits give the larger rule's point count.

**Result:** `Integral`, a frozen result object whose fields cannot be changed. Its fields are:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `value` | `float` | X × Y | Estimated area. |
| `abserr` | `float` | X × Y | Estimated absolute error. |
| `evaluations` | `int` | None | Number of calls of `f`. |
| `steps` | `int` | None | Number of parts or refinement levels used. |
| `status` | `Status` | None | Reason the method stopped. |

`Status.CONVERGED` means the error estimate meets the tolerance.
The other values are `SUBDIVISION_LIMIT`, `ROUNDOFF`, `BAD_INTEGRAND`,
`NO_CONVERGENCE`, `DIVERGENT`, `EVALUATION_LIMIT` and `UNKNOWN`.
They mean the part limit, rounding, a difficult curve, failed convergence,
a possibly divergent integral, the call budget, or an unknown stop, respectively.
They return the best estimate found. Always read `status` and `abserr`.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

result = quad.qag(lambda time: 2.0 * time, 0.0, 3.0, quad.Pair.GK21)
print(f"volume: {result.value:.6f}")
```

```text
volume: 9.000000
```

**Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).

### qags

**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

**Call:**

```text
qags(f: Callable[[float], float], a: float, b: float, limit: int = 200, options: Options | None = None) -> Integral
qags_f32(f: Callable[[float], float], a: float, b: float, limit: int = 200, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `limit` | `int` | None | Maximum number of parts of the range. | 50, 200 or 1000; default 200. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

result = quad.qags(lambda time: time * time, 0.0, 2.0)
print(f"area: {result.value:.6f}")
```

```text
area: 2.666667
```

**Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).

### qagi

**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

**Call:**

```text
qagi(f: Callable[[float], float], a: float, b: float, limit: int = 200, options: Options | None = None) -> Integral
qagi_f32(f: Callable[[float], float], a: float, b: float, limit: int = 200, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end, including infinite ends. | Not NaN; unequal; at least one infinite. Reverse order is allowed. |
| `limit` | `int` | None | Maximum number of parts of the range. | 50, 200 or 1000; default 200. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad
import math

result = quad.qagi(lambda time: math.exp(-time), 0.0, math.inf)
print(f"total: {result.value:.6f}")
```

```text
total: 1.000000
```

**Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).

### cauchy_pv

**In plain words:** Adds up the area under `f(x) / (x - c)` from `a` to `b` when the curve goes to infinity at `c` and the two sides cancel (the principal value). It is in the module `principal_value`.

**Call:**

```text
cauchy_pv(f: Callable[[float], float], a: float, b: float, c: float, limit: int = 200, options: Options | None = None) -> Integral
cauchy_pv_f32(f: Callable[[float], float], a: float, b: float, c: float, limit: int = 200, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve without the factor `1 / (x - c)`; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; `a` below `b`. |
| `c` | `float` | X | The pole. | Finite; not equal to `a` or `b`. |
| `limit` | `int` | None | Maximum number of parts of the range. | 50, 200 or 1000; default 200. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

# f = 1 on 0 to 1 with the pole at 0.25.
result = quad.cauchy_pv(lambda x: 1.0, 0.0, 1.0, 0.25)
print(f"total: {result.value:.6f}")
```

```text
total: 1.098612
```

**Method:** It adds the symmetric part `(f(c + t) - f(c - t)) / t` and the ordinary integral of the rest with `qags`.

### cauchy_pv_infinite

**In plain words:** Adds up the area under `f(x) / (x - c)` over the whole line as a principal value. It is in the module `principal_value`.

**Call:**

```text
cauchy_pv_infinite(f: Callable[[float], float], c: float, limit: int = 200, options: Options | None = None) -> Integral
cauchy_pv_infinite_f32(f: Callable[[float], float], c: float, limit: int = 200, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve without the factor `1 / (x - c)`; one number in, one real number out. | Return a finite value at each point used. |
| `c` | `float` | X | The pole. | Finite. |
| `limit` | `int` | None | Maximum number of parts of the range. | 50, 200 or 1000; default 200. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

# A Lorentz line with the pole at 0.5.
result = quad.cauchy_pv_infinite(lambda x: 1.0 / (1.0 + x * x), 0.5)
print(f"total: {result.value:.6f}")
```

```text
total: -1.256637
```

**Method:** It integrates `(f(c + t) - f(c - t)) / t` from 0 to infinity with `qagi`.

### gauss_legendre

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

**Call:**

```text
gauss_legendre(f: Callable[[float], float], a: float, b: float, n: int) -> float
gauss_legendre_f32(f: Callable[[float], float], a: float, b: float, n: int) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `n` | `int` | None | Number of points. | 1 to 20, 24, 32, 40, 48, 64, 96 or 128. |

**Result:** `float`, in X × Y units: the estimated area.

There is no error estimate. Check the result with more points.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

print(f"area: {quad.gauss_legendre(lambda time: time * time, 0.0, 2.0, 8):.6f}")
```

```text
area: 2.666667
```

**Method:** It sums `f` at the Gauss-Legendre points, each times its weight.

### gauss_kronrod

**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

**Call:**

```text
gauss_kronrod(f: Callable[[float], float], a: float, b: float, pair: Pair) -> RuleEstimate
gauss_kronrod_f32(f: Callable[[float], float], a: float, b: float, pair: Pair) -> RuleEstimate
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `pair` | `Pair` | None | Rule size; see below. | `Pair.GK15`, `GK21`, `GK31`, `GK41`, `GK51` or `GK61`. |

**Result:** `RuleEstimate`, a frozen result object whose fields cannot be changed. Its fields are:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `result` | `float` | X × Y | Estimated area. |
| `abserr` | `float` | X × Y | Estimated absolute error. |
| `resabs` | `float` | X × Y | Estimate of the area under `abs(f)`. |
| `resasc` | `float` | X × Y | Estimate of the absolute deviation of `f` from its mean. |
| `evaluations` | `int` | None | Number of calls of `f`. |

A Gauss-Kronrod pair compares two rules that share points.
Choose `Pair.GK15`, `Pair.GK21`, `Pair.GK31`, `Pair.GK41`, `Pair.GK51` or `Pair.GK61`.
The digits give the number of points in the larger rule.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

result = quad.gauss_kronrod(lambda time: time * time, 0.0, 2.0, quad.Pair.GK21)
print(f"area: {result.result:.6f}")
```

```text
area: 2.666667
```

**Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

### gauss_legendre_orders

**In plain words:** Lists the point counts that you can use with `gauss_legendre`.

**Call:**

```text
gauss_legendre_orders() -> tuple[int, ...]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | — | — | This function takes no inputs. | — |

**Result:** `tuple[int, ...]`, with no unit: all supported point counts in increasing order.

**Errors:** No numerical input error. See [Errors](#errors) for package and Python type errors.

**Example:**

```python
import pyrmathquad as quad

print(quad.gauss_legendre_orders())
```

```text
(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 24, 32, 40, 48, 64, 96, 128)
```

**Method:** It lists the supported Gauss-Legendre point counts.

### pair_points

**In plain words:** Tells you how many points a Gauss-Kronrod rule uses.

**Call:**

```text
pair_points(pair: int) -> int
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `pair` | `int` | None | A `Pair` value, or its integer code 1 to 6. | An unknown code gives zero. |

**Result:** `int`, with no unit: 15, 21, 31, 41, 51 or 61; zero for an unknown code.

**Errors:** No numerical input error. See [Errors](#errors) for package and Python type errors.

**Example:**

```python
import pyrmathquad as quad

print(quad.pair_points(quad.Pair.GK21))
print(quad.pair_points(0))
```

```text
21
0
```

**Method:** It looks up the Kronrod point count for the pair.

### tanh_sinh

**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

**Call:**

```text
tanh_sinh(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
tanh_sinh_f32(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad
import math

result = quad.tanh_sinh(lambda time: math.sqrt(time), 0.0, 1.0)
print(f"area: {result.value:.6f}")
```

```text
area: 0.666667
```

**Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.

### exp_sinh

**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

**Call:**

```text
exp_sinh(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
exp_sinh_f32(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of a one-sided range. | Not NaN; exactly one infinite. Reverse order is allowed. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad
import math

result = quad.exp_sinh(lambda time: math.exp(-time), 0.0, math.inf)
print(f"total: {result.value:.6f}")
```

```text
total: 1.000000
```

**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### sinh_sinh

**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

**Call:**

```text
sinh_sinh(f: Callable[[float], float], options: Options | None = None) -> Integral
sinh_sinh_f32(f: Callable[[float], float], options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

The range is the whole line, from minus infinity to plus infinity.

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad
import math

result = quad.sinh_sinh(lambda distance: math.exp(-distance * distance))
print(f"area: {result.value:.6f}")
```

```text
area: 1.772454
```

**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### romberg

**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

**Call:**

```text
romberg(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
romberg_f32(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

`f` must also be finite at both ends.

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

result = quad.romberg(lambda time: time * time, 0.0, 2.0)
print(f"area: {result.value:.6f}")
```

```text
area: 2.666667
```

**Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.

### adaptive_simpson

**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

**Call:**

```text
adaptive_simpson(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
adaptive_simpson_f32(f: Callable[[float], float], a: float, b: float, options: Options | None = None) -> Integral
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[float], float]` | X → Y | Curve to integrate; one number in, one real number out. | Return a finite value at each point used. |
| `a`, `b` | `float` | X | Start and end of the range. | Finite; reverse order is allowed. Equal ends give zero without calls of `f`. |
| `options` | `Options` or `None` | Mixed; see below | Accuracy and work budget. | `None` uses defaults. See [default_options](#default_options) for field limits. |

`f` must also be finite at both ends.

**Result:** `Integral`, in X × Y units. See the fields under [qag](#qag).

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Correct that input.
`NonFiniteValueError` (`QuadError`, built-in base `Exception`) means `f` returned
NaN or infinity. Check `x` and `value`, then correct the curve or choose another range.
An exception raised by `f` is raised again unchanged. Correct its cause in `f`.
A callback that does not return a real number raises `TypeError` (built-in base `Exception`).

**Example:**

```python
import pyrmathquad as quad

result = quad.adaptive_simpson(lambda time: time * time, 0.0, 2.0)
print(f"area: {result.value:.6f}")
```

```text
area: 2.666667
```

**Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

### trapezoid

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

**Call:**

```text
trapezoid(y: Sequence[float], dx: float) -> float
trapezoid_f32(y: Sequence[float], dx: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `Sequence[float]` | Y | Measured values in order. | At least one value; all finite. |
| `dx` | `float` | X | Distance between values. | Finite; zero and negative values are allowed. |

**Result:** `float`, in X × Y units: the estimated area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Check `reason` and correct the values or lengths.

**Example:**

```python
import pyrmathquad as quad

print(f"volume: {quad.trapezoid([2.0, 3.0, 4.0], 0.5):.6f}")
```

```text
volume: 3.000000
```

**Method:** It joins the values with straight lines and adds the areas of the strips.

### trapezoid_x

**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

**Call:**

```text
trapezoid_x(x: Sequence[float], y: Sequence[float]) -> float
trapezoid_x_f32(x: Sequence[float], y: Sequence[float]) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | X | Position of each value; order is used as given. | Finite; same length as `y`; need not increase. |
| `y` | `Sequence[float]` | Y | Measured values in order. | At least one value; all finite. |

**Result:** `float`, in X × Y units: the estimated area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Check `reason` and correct the values or lengths.

**Example:**

```python
import pyrmathquad as quad

print(f"volume: {quad.trapezoid_x([0.0, 0.5, 2.0], [2.0, 3.0, 4.0]):.6f}")
```

```text
volume: 6.500000
```

**Method:** It joins the values with straight lines and adds the areas of the strips.

### weights_trapezoid_x

**In plain words:** Gives the weight of each point in the trapezoid area, for places that are not evenly spaced. The area is the sum of weight times value.

**Call:**

```text
weights_trapezoid_x(x: Sequence[float]) -> list[float]
weights_trapezoid_x_f32(x: Sequence[float]) -> list[float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `list[float]` (a NumPy array when you gave one): one value per input point.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.weights_trapezoid_x([0.0, 1.0, 3.0])
print(", ".join(f"{v:.6f}" for v in result))
```

```text
0.500000, 1.500000, 1.000000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### cumulative_trapezoid_x

**In plain words:** Gives the running area under the line at each place, with the trapezoid rule. The first value is 0.

**Call:**

```text
cumulative_trapezoid_x(x: Sequence[float], y: Sequence[float]) -> list[float]
cumulative_trapezoid_x_f32(x: Sequence[float], y: Sequence[float]) -> list[float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `list[float]` (a NumPy array when you gave one): one value per input point.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.cumulative_trapezoid_x([0.0, 1.0, 3.0], [1.0, 2.0, 4.0])
print(", ".join(f"{v:.6f}" for v in result))
```

```text
0.000000, 1.500000, 7.500000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### cumulative_trapezoid

**In plain words:** Gives the running trapezoid area for values that are the same distance `dx` apart.

**Call:**

```text
cumulative_trapezoid(y: Sequence[float], dx: float) -> list[float]
cumulative_trapezoid_f32(y: Sequence[float], dx: float) -> list[float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `dx` | `float` | see below | Input `dx`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `list[float]` (a NumPy array when you gave one): one value per input point.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.cumulative_trapezoid([1.0, 2.0, 4.0], 0.5)
print(", ".join(f"{v:.6f}" for v in result))
```

```text
0.000000, 0.750000, 2.250000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### weights_simpson_x

**In plain words:** Gives the weight of each point for the Simpson area, for places that are not evenly spaced.

**Call:**

```text
weights_simpson_x(x: Sequence[float]) -> list[float]
weights_simpson_x_f32(x: Sequence[float]) -> list[float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `list[float]` (a NumPy array when you gave one): one value per input point.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.weights_simpson_x([0.0, 1.0, 3.0])
print(", ".join(f"{v:.6f}" for v in result))
```

```text
0.000000, 2.250000, 0.750000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### cumulative_simpson_x

**In plain words:** Gives the running Simpson area at each place, for places that are not evenly spaced.

**Call:**

```text
cumulative_simpson_x(x: Sequence[float], y: Sequence[float]) -> list[float]
cumulative_simpson_x_f32(x: Sequence[float], y: Sequence[float]) -> list[float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `list[float]` (a NumPy array when you gave one): one value per input point.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.cumulative_simpson_x([0.0, 1.0, 3.0], [1.0, 2.0, 4.0])
print(", ".join(f"{v:.6f}" for v in result))
```

```text
0.000000, 1.500000, 7.500000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### weights_between

**In plain words:** Gives the weights for the area between the limits `a` and `b`. Use it with `integral_u_cov` for one part of the data.

**Call:**

```text
weights_between(x: Sequence[float], a: float, b: float) -> list[float]
weights_between_f32(x: Sequence[float], a: float, b: float) -> list[float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `a` | `float` | see below | Input `a`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `b` | `float` | see below | Input `b`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `list[float]` (a NumPy array when you gave one): one value per input point.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.weights_between([0.0, 1.0, 3.0], 0.5, 2.0)
print(", ".join(f"{v:.6f}" for v in result))
```

```text
0.125000, 1.125000, 0.250000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### simpson_x

**In plain words:** Gives the Simpson area for places that are not evenly spaced.

**Call:**

```text
simpson_x(x: Sequence[float], y: Sequence[float]) -> float
simpson_x_f32(x: Sequence[float], y: Sequence[float]) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `float`: the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.simpson_x([0.0, 1.0, 3.0], [1.0, 2.0, 4.0])
print(f"{result:.6f}")
```

```text
7.500000
```

**Method:** It joins the values by straight strips or parabolas and sums weight times value.

### trapezoid_x_u

**In plain words:** Gives the trapezoid area and its standard uncertainty, when each value has its own independent uncertainty `u_y` (unit of `y`).

**Call:**

```text
trapezoid_x_u(x: Sequence[float], y: Sequence[float], u_y: Sequence[float]) -> tuple[float, float]
trapezoid_x_u_f32(x: Sequence[float], y: Sequence[float], u_y: Sequence[float]) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_y` | `Sequence[float]` | see below | Input `u_y`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `(value, uncertainty)`: the result and its standard uncertainty, in the unit of the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

value, uncertainty = quad.trapezoid_x_u([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1])
print(f"area: {value:.6f} +- {uncertainty:.6f}")
```

```text
area: 7.500000 +- 0.187083
```

**Method:** It sums weight times value; the uncertainty is the square root of the sum of the weights squared times the uncertainties squared (linked errors use the covariance matrix).

### simpson_x_u

**In plain words:** Gives the Simpson area and its standard uncertainty for independent uncertainties `u_y`.

**Call:**

```text
simpson_x_u(x: Sequence[float], y: Sequence[float], u_y: Sequence[float]) -> tuple[float, float]
simpson_x_u_f32(x: Sequence[float], y: Sequence[float], u_y: Sequence[float]) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_y` | `Sequence[float]` | see below | Input `u_y`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `(value, uncertainty)`: the result and its standard uncertainty, in the unit of the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.simpson_x_u([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1])
print(f"{result[0]:.6f} +- {result[1]:.6f}")
```

```text
7.500000 +- 0.237171
```

**Method:** It sums weight times value; the uncertainty is the square root of the sum of the weights squared times the uncertainties squared (linked errors use the covariance matrix).

### integral_u_cov

**In plain words:** Gives the area and its uncertainty when the errors of the values are linked. `cov` is the covariance matrix: `n * n` values row by row, in the unit of `y` squared.

**Call:**

```text
integral_u_cov(weights: Sequence[float], y: Sequence[float], cov: Sequence[float]) -> tuple[float, float]
integral_u_cov_f32(weights: Sequence[float], y: Sequence[float], cov: Sequence[float]) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `Sequence[float]` | see below | Input `weights`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `cov` | `Sequence[float]` | see below | Input `cov`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `(value, uncertainty)`: the result and its standard uncertainty, in the unit of the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.integral_u_cov(
    [0.5, 1.5, 1.0], [1.0, 2.0, 4.0], [0.01, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.01]
)
print(f"{result[0]:.6f} +- {result[1]:.6f}")
```

```text
7.500000 +- 0.187083
```

**Method:** It sums weight times value; the uncertainty is the square root of the sum of the weights squared times the uncertainties squared (linked errors use the covariance matrix).

### integral_u_with_common

**In plain words:** Gives the area and its uncertainty when each value has its own uncertainty and all values share one more uncertainty `u_common`.

**Call:**

```text
integral_u_with_common(weights: Sequence[float], y: Sequence[float], u_y: Sequence[float], u_common: float) -> tuple[float, float]
integral_u_with_common_f32(weights: Sequence[float], y: Sequence[float], u_y: Sequence[float], u_common: float) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `weights` | `Sequence[float]` | see below | Input `weights`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_y` | `Sequence[float]` | see below | Input `u_y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_common` | `float` | see below | Input `u_common`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `(value, uncertainty)`: the result and its standard uncertainty, in the unit of the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.integral_u_with_common([0.5, 1.5, 1.0], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1], 0.05)
print(f"{result[0]:.6f} +- {result[1]:.6f}")
```

```text
7.500000 +- 0.239792
```

**Method:** It sums weight times value; the uncertainty is the square root of the sum of the weights squared times the uncertainties squared (linked errors use the covariance matrix).

### trapezoid_xy_u

**In plain words:** Gives the trapezoid area and its uncertainty when both places and values are uncertain.

**Call:**

```text
trapezoid_xy_u(x: Sequence[float], u_x: Sequence[float], y: Sequence[float], u_y: Sequence[float]) -> tuple[float, float]
trapezoid_xy_u_f32(x: Sequence[float], u_x: Sequence[float], y: Sequence[float], u_y: Sequence[float]) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_x` | `Sequence[float]` | see below | Input `u_x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_y` | `Sequence[float]` | see below | Input `u_y`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `(value, uncertainty)`: the result and its standard uncertainty, in the unit of the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.trapezoid_xy_u([0.0, 1.0, 3.0], [0.1, 0.1, 0.1], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1])
print(f"{result[0]:.6f} +- {result[1]:.6f}")
```

```text
7.500000 +- 0.412311
```

**Method:** It sums weight times value; the uncertainty is the square root of the sum of the weights squared times the uncertainties squared (linked errors use the covariance matrix).

### peak_area_with_baseline

**In plain words:** Gives the area of a peak above a straight baseline and its uncertainty. The baseline comes from `n_base` points on each side of the peak.

**Call:**

```text
peak_area_with_baseline(x: Sequence[float], y: Sequence[float], u_y: Sequence[float], i_start: int, i_end: int, n_base: int) -> tuple[float, float]
peak_area_with_baseline_f32(x: Sequence[float], y: Sequence[float], u_y: Sequence[float], i_start: int, i_end: int, n_base: int) -> tuple[float, float]
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | see below | Input `x`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `y` | `Sequence[float]` | see below | Input `y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `u_y` | `Sequence[float]` | see below | Input `u_y`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `i_start` | `int` | see below | Input `i_start`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `i_end` | `int` | see below | Input `i_end`. | Finite; arrays have the same length (`cov`: `n * n`). |
| `n_base` | `int` | see below | Input `n_base`. | Finite; arrays have the same length (`cov`: `n * n`). |

**Result:** `(value, uncertainty)`: the result and its standard uncertainty, in the unit of the area.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input breaks a limit (unequal lengths, places that do not increase, a NaN, a negative uncertainty). Check `reason` and correct the values.

**Example:**

```python
import pyrmathquad as quad

result = quad.peak_area_with_baseline(
    [0.0, 1.0, 2.0, 3.0, 4.0, 5.0], [1.0, 1.0, 5.0, 6.0, 1.0, 1.0], [0.1] * 6, 2, 3, 2
)
print(f"{result[0]:.6f} +- {result[1]:.6f}")
```

```text
2.250000 +- 0.050000
```

**Method:** It sums weight times value; the uncertainty is the square root of the sum of the weights squared times the uncertainties squared (linked errors use the covariance matrix).

### simpson

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

**Call:**

```text
simpson(y: Sequence[float], dx: float) -> float
simpson_f32(y: Sequence[float], dx: float) -> float
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `Sequence[float]` | Y | Measured values in order. | At least one value; all finite. |
| `dx` | `float` | X | Distance between values. | Finite; zero and negative values are allowed. |

**Result:** `float`, in X × Y units: the estimated area.

One sample gives zero. Two samples use a trapezoid.
For an even number of samples, the last interval uses a three-point correction.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Check `reason` and correct the values or lengths.

**Example:**

```python
import pyrmathquad as quad

print(f"area: {quad.simpson([1.0, 4.0, 9.0, 16.0, 25.0], 1.0):.6f}")
```

```text
area: 41.333333
```

**Method:** It fits a parabola through each group of three values and adds the areas.

### epsilon_limit

**In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.

**Call:**

```text
epsilon_limit(terms: Sequence[float]) -> Extrapolation
epsilon_limit_f32(terms: Sequence[float]) -> Extrapolation
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `terms` | `Sequence[float]` | Term units | Successive estimates of a limit. | At least one term; all finite. |

**Result:** `Extrapolation`, a frozen object whose fields cannot be changed:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `value` | `float` | Term units | Last estimate of the limit. |
| `abserr` | `float` | Term units | Estimated absolute error. |

The largest finite value of the number type means that the error is unknown.
Each call starts a new sequence.

**Errors:** `InvalidInputError` (`QuadError`, built-in base `Exception`) means an input
breaks a limit in the table. Check `reason` and correct the values or lengths.

**Example:**

```python
import pyrmathquad as quad

result = quad.epsilon_limit([1.0 - 0.5**n for n in range(1, 8)])
print(f"limit: {result.value:.6f}")
```

```text
limit: 1.000000
```

**Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms so far.

### default_options

**In plain words:** Gives you the default accuracy settings and the limit on calls of your function.

**Call:**

```text
default_options() -> Options
default_options_f32() -> Options
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | — | — | This function takes no inputs. | — |

**Result:** `Options`, a frozen settings object whose fields cannot be changed:

| Field | Type | Unit | Meaning and limits |
|---|---|---|---|
| `epsabs` | `float` | X × Y | Absolute error to accept; finite and at least zero. |
| `epsrel` | `float` | None | Fractional error to accept; finite and at least zero. |
| `max_evaluations` | `int` | None | Maximum calls of `f`; at least 1. |

Both default tolerances are `1.49e-8` for the normal form.
Both are `3.45e-4` for `_f32`, rounded to that number type.
The default call budget is 100000.
Use `quad.Options(epsabs=1e-10, epsrel=1e-8, max_evaluations=100000)` to set your own values.
The integration functions check the fields when you pass the options.
If `epsabs` is zero, `epsrel` must be at least `max(50 * EPSILON, 0.5e-28)`.
Here `EPSILON` is the gap from 1 to the next number of the selected number type.
The stopping rule is `abserr <= max(epsabs, epsrel * abs(value))`.

**Errors:** No numerical input error. See [Errors](#errors) for package and Python type errors.

**Example:**

```python
import pyrmathquad as quad

options = quad.default_options()
print(options.epsabs, options.epsrel, options.max_evaluations)
print(quad.default_options_f32().max_evaluations)
```

```text
1.49e-08 1.49e-08 100000
100000
```

**Method:** It returns the default tolerances and call budget for the selected number type.

### gauss_legendre_batch

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

It applies the rule to several ranges in one call.

**Call:**

```text
gauss_legendre_batch(f: Callable[[int, list[float]], Sequence[float]], a: object, b: object, n: int, out_value: object, out_code: object) -> None
gauss_legendre_batch_f32(f: Callable[[int, list[float]], Sequence[float]], a: object, b: object, n: int, out_value: object, out_code: object) -> None
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `Callable[[int, list[float]], Sequence[float]]` | X → Y | Called as `f(first, xs)`; `first` is the first lane index and `xs` holds points for up to 64 lanes. | Return one real value per point, in the same order. |
| `a`, `b` | `object` (number buffer) | X | Start and end for each lane. | Equal lengths; finite values; reversed and equal ends allowed. |
| `n` | `int` | None | Points per rule. | 1 to 20, 24, 32, 40, 48, 64, 96 or 128. |
| `out_value` | `object` (writable number buffer) | X × Y | Area for each lane. | Same length as `a`; same number format. |
| `out_code` | `object` (writable integer buffer) | None | Result code for each lane. | Same length as `a`; format `"i"`. |

Callbacks can receive zero as a point for lanes that are finished or inactive.
Return a value for every point, including these lanes.
An empty batch is allowed. This fixed rule gives no error estimate.

**Result:** `None`, with no unit. The call writes one value and code per lane.
`out_value` has units X × Y. `out_code` has no unit.
A code of 0 means success. Code 3 means invalid numerical input.
Code 2 means a non-finite callback value. Code 7 means an unknown numerical failure.
A failed lane has NaN in `out_value`. Check every code before using the values.

**Errors:** `LengthMismatchError` (built-in base `ValueError`) means a buffer has the wrong length.
Read `argument`, `expected` and `found`, then correct that buffer.
`BufferError` (built-in base `Exception`) means a buffer has the wrong format,
has gaps, or is not writable when used as output. Use the buffer types above.
Wrong argument types can raise `TypeError` (built-in base `Exception`).
Out-of-range integer inputs can raise `OverflowError` (built-in base `ArithmeticError`).
`ValueError` (built-in base `Exception`) means the callback returned the wrong number
of values. Return one value for every point in `xs`.
A non-real callback value raises `TypeError`. Correct the callback return values.
An exception from the callback is raised again unchanged.
A buffer or callback exception leaves the output buffers unchanged.
Invalid `n` or non-finite ends give code 3 in the affected lanes.
NaN or infinity from the callback gives code 2 in the affected lanes.

**Example:**

```python
from array import array
import pyrmathquad as quad

a, b = array("d", [0.0, 0.0]), array("d", [2.0, 3.0])
areas, codes = array("d", [0.0, 0.0]), array("i", [0, 0])
quad.gauss_legendre_batch(lambda first, xs: [2.0 * x for x in xs], a, b, 4, areas, codes)
print([round(value, 6) for value in areas])
print(list(codes))
```

```text
[4.0, 9.0]
[0, 0]
```

**Method:** It applies the fixed Gauss-Legendre rule to each lane.

### trapezoid_batch

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

It applies the rule to several series in one call.

**Call:**

```text
trapezoid_batch(y: object, series: int, dx: object, out_value: object, out_code: object) -> None
trapezoid_batch_f32(y: object, series: int, dx: object, out_value: object, out_code: object) -> None
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `object` (number buffer) | Y | Samples; all series at sample 0, then all at sample 1, and so on. | Length is a multiple of `series`; finite values for a successful lane. |
| `series` | `int` | None | Number of independent series. | Nonnegative; zero requires empty buffers. |
| `dx` | `object` (number buffer) | X | Sample spacing for each series. | Length `series`; finite; zero and negative spacing allowed. |
| `out_value` | `object` (writable number buffer) | X × Y | Area for each series. | Length `series`; same number format as `y` and `dx`. |
| `out_code` | `object` (writable integer buffer) | None | Result code for each series. | Length `series`; format `"i"`. |

The position of sample `i` for series `lane` is `y[i * series + lane]`.
One sample gives zero. Two samples use the trapezoid rule.

**Result:** `None`, with no unit. The call writes one value and code per lane.
`out_value` has units X × Y. `out_code` has no unit.
A code of 0 means success. Code 3 means invalid numerical input.
Code 2 means a non-finite callback value. Code 7 means an unknown numerical failure.
A failed lane has NaN in `out_value`. Check every code before using the values.

**Errors:** `LengthMismatchError` (built-in base `ValueError`) means a buffer has the wrong length.
Read `argument`, `expected` and `found`, then correct that buffer.
`BufferError` (built-in base `Exception`) means a buffer has the wrong format,
has gaps, or is not writable when used as output. Use the buffer types above.
Wrong argument types can raise `TypeError` (built-in base `Exception`).
Out-of-range integer inputs can raise `OverflowError` (built-in base `ArithmeticError`).
`SampleLayoutError` (built-in base `ValueError`) means the samples cannot be divided
into `series` groups. Read `len` and `series`, then correct the layout or series count.
A buffer or layout exception leaves the outputs unchanged.
A series with no samples, a non-finite sample or non-finite spacing gets code 3.

**Example:**

```python
from array import array
import pyrmathquad as quad

# Two flow records, each with three readings one second apart.
y = array("d", [0.0, 0.0, 2.0, 4.0, 4.0, 8.0])
areas, codes = array("d", [0.0, 0.0]), array("i", [0, 0])
quad.trapezoid_batch(y, 2, array("d", [1.0, 1.0]), areas, codes)
print([round(value, 6) for value in areas])
print(list(codes))
```

```text
[4.0, 8.0]
[0, 0]
```

**Method:** It joins each series with straight lines and adds the areas of the strips.

### simpson_batch

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

It applies the rule to several series in one call.

**Call:**

```text
simpson_batch(y: object, series: int, dx: object, out_value: object, out_code: object) -> None
simpson_batch_f32(y: object, series: int, dx: object, out_value: object, out_code: object) -> None
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `object` (number buffer) | Y | Samples; all series at sample 0, then all at sample 1, and so on. | Length is a multiple of `series`; finite values for a successful lane. |
| `series` | `int` | None | Number of independent series. | Nonnegative; zero requires empty buffers. |
| `dx` | `object` (number buffer) | X | Sample spacing for each series. | Length `series`; finite; zero and negative spacing allowed. |
| `out_value` | `object` (writable number buffer) | X × Y | Area for each series. | Length `series`; same number format as `y` and `dx`. |
| `out_code` | `object` (writable integer buffer) | None | Result code for each series. | Length `series`; format `"i"`. |

The position of sample `i` for series `lane` is `y[i * series + lane]`.
One sample gives zero. Two samples use the trapezoid rule.

**Result:** `None`, with no unit. The call writes one value and code per lane.
`out_value` has units X × Y. `out_code` has no unit.
A code of 0 means success. Code 3 means invalid numerical input.
Code 2 means a non-finite callback value. Code 7 means an unknown numerical failure.
A failed lane has NaN in `out_value`. Check every code before using the values.

**Errors:** `LengthMismatchError` (built-in base `ValueError`) means a buffer has the wrong length.
Read `argument`, `expected` and `found`, then correct that buffer.
`BufferError` (built-in base `Exception`) means a buffer has the wrong format,
has gaps, or is not writable when used as output. Use the buffer types above.
Wrong argument types can raise `TypeError` (built-in base `Exception`).
Out-of-range integer inputs can raise `OverflowError` (built-in base `ArithmeticError`).
`SampleLayoutError` (built-in base `ValueError`) means the samples cannot be divided
into `series` groups. Read `len` and `series`, then correct the layout or series count.
A buffer or layout exception leaves the outputs unchanged.
A series with no samples, a non-finite sample or non-finite spacing gets code 3.

**Example:**

```python
from array import array
import pyrmathquad as quad

# Two flow records, each with three readings one second apart.
y = array("d", [0.0, 0.0, 1.0, 2.0, 4.0, 8.0])
areas, codes = array("d", [0.0, 0.0]), array("i", [0, 0])
quad.simpson_batch(y, 2, array("d", [1.0, 1.0]), areas, codes)
print([round(value, 6) for value in areas])
print(list(codes))
```

```text
[2.666667, 5.333333]
[0, 0]
```

**Method:** It applies Simpson's rule to each series, with the same end correction as the scalar function.

### batch_kernel

**In plain words:** Tells you which calculation kernel the batch functions use.

A kernel is the part of the program that calculates several results.

**Call:**

```text
batch_kernel() -> str
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | — | — | This function takes no inputs. | — |

**Result:** `str`, with no unit: `"scalar"`, `"x86-64-v3 avx2"` or `"aarch64 neon"`.
The name identifies the calculation path. It does not promise a speed gain.

**Errors:** No numerical input error. See [Errors](#errors) for package and Python type errors.

**Example:**

```python
import pyrmathquad as quad

kernel = quad.batch_kernel()
print(kernel in ("scalar", "x86-64-v3 avx2", "aarch64 neon"))
```

```text
True
```

**Method:** It reports the calculation kernel selected for the current build and processor.

## Errors

A failed scalar numerical call raises a subclass of `QuadError` (built-in base `Exception`).
`InvalidInputError` and `NonFiniteValueError` inherit from `QuadError`.

| Exception | Attributes to read | Cause and action |
|---|---|---|
| `InvalidInputError` | `code`, `code_name`, `reason` | An input is outside its limits. Correct the input named by `reason`. |
| `NonFiniteValueError` | `code`, `code_name`, `x`, `value` | A callback returned NaN or infinity. Correct the curve at `x`. |
| `QuadError` | `code`, `code_name` | Another numerical call failure. Report the code and call through the Help link. |
| `LengthMismatchError` (built-in base `ValueError`) | `argument`, `expected`, `found` | Batch buffer lengths differ. Correct the named buffer. |
| `SampleLayoutError` (built-in base `ValueError`) | `len`, `series` | Batch samples do not fit the series count. Correct their layout. |
| `LibraryNotFoundError` (built-in base `OSError`) | `args`, `__cause__` | The package cannot load. Reinstall the correct wheel or use the install guide. |

Wrong Python argument types can raise built-in `TypeError`, `ValueError` or `OverflowError`.
Use the types in each signature and values within the selected number type.
If your callback raises an exception, the call raises that same exception.
A status other than `Status.CONVERGED` is a result, not an exception.
Batch functions write numerical failures to `out_code`. Their buffer and layout errors raise exceptions.

This program reads the location and value from a failed callback.

```python
import pyrmathquad as quad

try:
    quad.gauss_legendre(lambda x: float("nan"), 0.0, 1.0, 1)
except quad.NonFiniteValueError as error:
    print(error.code, error.code_name)
    print(error.x, error.value)
```

```text
2 non_finite_value
0.5 nan
```

This batch call has a buffer with the wrong length.
The exception gives the argument name and both lengths.

```python
from array import array
import pyrmathquad as quad

try:
    quad.trapezoid_batch(array("d", [1.0, 2.0]), 1, array("d"), array("d", [0.0]), array("i", [0]))
except quad.LengthMismatchError as error:
    print(isinstance(error, ValueError))
    print(error.argument, error.expected, error.found)
```

```text
True
dx 1 0
```

## Number types

The existing names also select precision from their real arguments. Python `float`
arguments keep the original f64 calculation and result bits. When every supplied
real argument (including samples in arrays) is `numpy.float32`, the same name uses
f32 arithmetic, including intermediate sums and error estimates. NumPy is optional
and is never imported by this package. A mixture of float32 and Python floats uses
f64. Counts, callback functions and options do not select precision. For a function
without real arguments, use the explicit `_f32` name to choose f32.

```python
import pyrmathquad as quad

print(quad.trapezoid([0.0, 2.0], 0.5))
import numpy as np

print(quad.trapezoid([np.float32(0), np.float32(2)], np.float32(0.5)))
print(quad.trapezoid_f32([0.0, 2.0], 0.5))
from fractions import Fraction

print(quad.trapezoid([Fraction(0), Fraction(2)], Fraction(1, 2)))
```

```text
0.5
0.5
0.5
0.5
```

These bindings have no exact ratio or integer form: callbacks calculate floating
values, and the sampled-data C entry points also return floating values. Fractions
and integers retain their existing floating conversion; numeric result fields are Python
`float` values, never `Fraction` values. There is no rounded ratio binding to which the
2**53 + 1 rejection rule applies. Constructing `Fraction(1, 0)` raises
`ZeroDivisionError` before a call. Boolean real arguments are refused. Explicit
`_f32` calls reject finite inputs beyond the f32 range. Python callback arithmetic
still uses Python floats; native f32 calls round callback returns.

The following entries from the shared list need binding-specific explanations.
The batch ratio and integer forms cannot be carried by the C ABI used by the
ctypes package. The pyo3 module keeps its existing buffer-based f64 and f32 batch
forms; they require matching floating buffers, with no ratio or integer buffer
conversion. Uniform-grid uncertainty is available only in Rust; Python retains
its existing coordinate-based uncertainty functions. Other listed functions have
no Python binding, and thus no forms.

- `trapezoid_u`: The C ABI and Python package have no uniform-grid uncertainty binding.
- `simpson_u`: The C ABI and Python package have no uniform-grid uncertainty binding.
- `batch_kernel`: This is a Rust dispatch selector with no numeric input.
- `gauss_legendre_batch`: The ctypes package has no slice callback or batch workspace ABI.
- `trapezoid_batch`: The C ABI has no batch result/status arrays or conversion workspace.
- `simpson_batch`: The C ABI has no batch result/status arrays or conversion workspace.
- `genz_malik_rule`: The structured Rust rule has no Python binding or C layout.
- `genz_malik_box`: The structured Rust estimate has no Python binding or C layout.
- `cubature`: The package has no multidimensional callback or cubature workspace binding.
- `nested2`: The package has no nested callbacks or two-workspace binding.
- `nested3`: The package has no nested callbacks or three-workspace binding.
- `triangle_sym2`: The package has no vertex-array and multidimensional callback binding.
- `tetrahedron_sym2`: The package has no vertex-array and multidimensional callback binding.
- `triangle_gauss`: The package has no vertex-array and multidimensional callback binding.
- `tetrahedron_gauss`: The package has no vertex-array and multidimensional callback binding.
- `filon_sin`: The package has no oscillatory-rule binding.
- `filon_cos`: The package has no oscillatory-rule binding.
- `ooura_sin`: The package has no half-line Fourier-rule binding.
- `ooura_cos`: The package has no half-line Fourier-rule binding.
- `qagp`: The package has no interior-breakpoint array binding.

## Accuracy

The validation report checks each routine with f64 and f32 numbers.
It compares answers with mpmath calculations at 60 decimal digits and with independent
references such as SciPy. It also checks properties such as reversed limits.
The report's `max_o_ratio` divides the absolute error by the test tolerance.
It is not a relative error or a promise about every curve.
The largest reported error ratio for f64 is 0.4628 (`gl1`).
The largest reported error ratio for f32 is 0.495 (`gl1`).
Read the [validation report](https://github.com/ricemath/ricemath-quad/blob/main/docs/validation-report.json)
for the individual results and counts. These measurements do not give one largest absolute
error in physical units: the test curves use different scales.
Check `abserr` and `status` for your own problem.

## Release notes

**0.1.2 — 2026-12-14**

- Plain-language pages explain the library and each integration function.

**0.1.1 — 2026-12-10**

- First release of `pyrmathquad` on PyPI.
- Python functions calculate integrals of curves and measured data.

Read the full [Changelog](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the
[issues page](https://github.com/ricemath/ricemath-quad/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
