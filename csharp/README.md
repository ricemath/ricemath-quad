# ricemath-quad for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Find the area under a curve, integrate measured samples, or estimate a sequence limit.
The package `RiceMath.Quad` targets .NET 10. It holds the C library, so you install no other library.

## Install

Until then, build it from the source. Build the C library, then build the assembly, then add a reference to it:

```sh
cargo build --release -p ricemath-quad-capi
dotnet build csharp/src/RiceMath.Quad.csproj -c Release
dotnet add reference csharp/src/bin/Release/RiceMath.Quad.dll
```

Set the environment variable `RICEMATH_QUAD_LIB` to the full path of the C library file (see the file names below). The assembly loads the C library from that file first.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Quad
```

The package holds the C library in `runtimes/<rid>/native/` for these platforms:
linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The package has no library for
win-arm64, because no workflow builds the C library for that platform. On win-arm64, build
the C library yourself and set `RICEMATH_QUAD_LIB`.

To build from the source instead, build the C library, then build the assembly:

```sh
cargo build --release -p ricemath-quad-capi
dotnet build csharp/src/RiceMath.Quad.csproj -c Release
```

Reference `RiceMath.Quad.dll` from your project. The assembly loads the C library from
the file named by the environment variable `RICEMATH_QUAD_LIB`, else from the library of
the package, else from the system search path. The file is `libricemath_quad_capi.so` on
Linux, `libricemath_quad_capi.dylib` on macOS and `ricemath_quad_capi.dll` on Windows.
If none works, the error names `RICEMATH_QUAD_LIB` and the file it expected.

## Quick start

```csharp
using RiceMath.Quad;

var result = Quad.Qags(x => x * x, 0.0, 2.0, 50, Quad.OptionsDefault());
Console.WriteLine($"area: {result.Value:F6} status: {result.Status}");
```

Output:

```text
area: 2.666667 status: Converged
```

## Values and units

Use `double` for double precision. Use `float` and the `F32` records for single precision.
If the input has units X and the curve has units Y, the integral and its error have units X × Y.
`Options(Epsabs, Epsrel, MaxEvaluations)` sets the absolute and relative tolerance and the
most calls of your function. Read `Status` as well as `Abserr`: `Converged` means the
tolerance was met. A slice is passed as `ReadOnlySpan<double>` or `ReadOnlySpan<float>`.
A function is passed as a delegate (`Integrand` or `IntegrandF32`). If your delegate throws,
the solve stops and the same exception is thrown again in C#; it never crosses the C call.

## Errors

When the C library rejects an input, the method throws `QuadException`. The status code
of the C library is never given as a number. The exception has `Kind` (an `ErrorKind`),
`Position`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field`
and `Reason`. The process does not stop.

```csharp
try
{
    Quad.GaussLegendre(x => x, 0.0, 1.0, 0);
}
catch (QuadException e)
{
    Console.WriteLine($"{e.Kind}: {e.Reason}");
}
```

Output:

```text
InvalidInput: no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)
```

## Functions that cannot be called this way

These C functions return numeric codes or names for codes. A code never goes back to the
caller as a number, so they have no method.

- `rm_quad_code_name`: return codes are not exposed as numbers
- `rm_quad_error_kind`: return codes are not exposed as numbers
- `rm_quad_error_kind_name`: return codes are not exposed as numbers
- `rm_quad_status_name`: IntegralStatus is an enum

## Functions

### `Qag`

**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.  
**Inputs:**
- `f`: a `Func`-like `Integrand` that takes a `double` and returns a `double`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `pair`: the rule size, `Pair.Gk15` to `Pair.Gk61`.
- `limit`: the most steps, 50, 200 or 1000.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Qag(f, a, b, pair, limit, options)`; each also has an overload with `float` and the `F32` records.

### `Qags`

**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `limit`: the most steps, 50, 200 or 1000.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Qags(f, a, b, limit, options)`; each also has an overload with `float` and the `F32` records.

### `Qagi`

**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the ends; one or both can be infinite.
- `limit`: the most steps, 50, 200 or 1000.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Qagi(f, a, b, limit, options)`; each also has an overload with `float` and the `F32` records.

### `Qagp`

**In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `points`: a `ReadOnlySpan<double>` of places where the curve is rough.
- `limit`: the most steps, 50, 200 or 1000.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Qagp(f, a, b, points, limit, options)`; each also has an overload with `float` and the `F32` records.

### `CauchyPv`

**In plain words:** Adds up f(x) / (x - c) from `a` to `b` when `c` lies inside the range. The jump at `c` cancels from the two sides, so the result is finite. `f` does not include the factor 1 / (x - c).  
**Inputs:**
- `f`: the `Integrand` without the factor.
- `a`, `b`: the ends, with `a` below `b`.
- `c`: the pole, in the units of x, not equal to `a` or `b`.
- `limit`: the most steps, 50, 200 or 1000.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral`. The value and error estimate are in the units of `f` times the units of x.  
**It fails when:** A bad input, or an `f` that returns NaN or infinity at `c` or at a point of the rule, throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.CauchyPv(f, a, b, c, limit, options)`; each also has an overload with `float` and the `F32` records.  
**Example:** `Quad.CauchyPv(x => 1.0, 0.0, 1.0, 0.25, 200, Quad.OptionsDefault()).Value` is 1.0986122886681098, the logarithm of 3 (the test `PrincipalValue` checks it).

### `CauchyPvInfinite`

**In plain words:** The same sum over the whole line, from minus infinity to plus infinity.  
**Inputs:** `f`, `c`, `limit` and `options` as for `CauchyPv`; `c` is finite.  
**Result:** An `Integral`. The value and error estimate are in the units of `f` times the units of x.  
**It fails when:** A bad input, or an `f` that returns NaN or infinity, throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.CauchyPvInfinite(f, c, limit, options)`; each also has an overload with `float` and the `F32` records.

### `OouraSin`

**In plain words:** Adds up f(x) sin(omega x) from 0 to infinity.  
**Inputs:** `omega` is above 0.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.OouraSin(f, omega, options)`; each also has an overload with `float` and the `F32` records.

### `OouraCos`

**In plain words:** Adds up f(x) cos(omega x) from 0 to infinity.  
**Inputs:** `omega` is above 0.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.OouraCos(f, omega, options)`; each also has an overload with `float` and the `F32` records.

### `FilonSin`

**In plain words:** Adds up f(x) sin(omega x) over a finite range.  
**Inputs:** `a`, `b` and `omega` are finite.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.FilonSin(f, a, b, omega, options)`; each also has an overload with `float` and the `F32` records.

### `FilonCos`

**In plain words:** Adds up f(x) cos(omega x) over a finite range.  
**Inputs:** `a`, `b` and `omega` are finite.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.FilonCos(f, a, b, omega, options)`; each also has an overload with `float` and the `F32` records.

### `Cubature`

**In plain words:** Adds up a function of 2 to 8 variables over a box.  
**Inputs:** `f` is an `IntegrandN` that gets the point; `limit` is 25, 50 or 100.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.Cubature(f, lower, upper, limit, options)`; each also has an overload with `float` and the `F32` records.

### `TriangleSym2`

**In plain words:** Integrates over a triangle with a degree 2 rule.  
**Inputs:** `vertices` holds 3 corners of 2 values.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.TriangleSym2(f, vertices)`; each also has an overload with `float` and the `F32` records.

### `TetrahedronSym2`

**In plain words:** Integrates over a tetrahedron with a degree 2 rule.  
**Inputs:** `vertices` holds 4 corners of 3 values.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.TetrahedronSym2(f, vertices)`; each also has an overload with `float` and the `F32` records.

### `TriangleGauss`

**In plain words:** Integrates over a triangle with a Gauss rule.  
**Inputs:** `vertices` holds 3 corners of 2 values; `order` is 1 or more.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.TriangleGauss(f, vertices, order)`; each also has an overload with `float` and the `F32` records.

### `TetrahedronGauss`

**In plain words:** Integrates over a tetrahedron with a Gauss rule.  
**Inputs:** `vertices` holds 4 corners of 3 values; `order` is 1 or more.  
**Result:** The value and error estimate are in the units of `f` times the units of the integration variable.  
**It fails when:** A bad input or a function that returns NaN or infinity throws `QuadException`. An exception thrown by `f` reaches the caller.  
**Call:** `Quad.TetrahedronGauss(f, vertices, order)`; each also has an overload with `float` and the `F32` records.

### `TanhSinh`

**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.TanhSinh(f, a, b, options)`; each also has an overload with `float` and the `F32` records.

### `ExpSinh`

**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the ends of a half-infinite interval.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.ExpSinh(f, a, b, options)`; each also has an overload with `float` and the `F32` records.

### `SinhSinh`

**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.  
**Inputs:**
- `f`: the `Integrand`.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.SinhSinh(f, options)`; each also has an overload with `float` and the `F32` records.

### `Romberg`

**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Romberg(f, a, b, options)`; each also has an overload with `float` and the `F32` records.

### `AdaptiveSimpson`

**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `options`: the accuracy you want (`Options`), from `Quad.OptionsDefault()`.

**Result:** An `Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Status`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.AdaptiveSimpson(f, a, b, options)`; each also has an overload with `float` and the `F32` records.

### `GaussLegendre`

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `n`: the number of points.

**Result:** A `double`: the estimate of the integral.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.GaussLegendre(f, a, b, n)`; each also has an overload with `float` and the `F32` records.

### `GaussKronrod`

**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.  
**Inputs:**
- `f`: the `Integrand`.
- `a`, `b`: the two ends, in the units of the input of `f`.
- `pair`: the rule size, `Pair.Gk15` to `Pair.Gk61`.

**Result:** A `Rule` with `Result`, `Abserr`, `Resabs`, `Resasc` and `Evaluations`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.GaussKronrod(f, a, b, pair)`; each also has an overload with `float` and the `F32` records.

### `Trapezoid`

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.  
**Inputs:**
- `y`: a `ReadOnlySpan<double>` of measured values.
- `dx`: the gap between the values, in the units of the input.

**Result:** A `double`: the area.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Trapezoid(y, dx)`; each also has an overload with `float` and the `F32` records.

### `TrapezoidX`

**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.  
**Inputs:**
- `x`: a `ReadOnlySpan<double>` of places, in order.
- `y`: the values at those places.

**Result:** A `double`: the area.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.TrapezoidX(x, y)`; each also has an overload with `float` and the `F32` records.

### `Simpson`

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.  
**Inputs:**
- `y`: a `ReadOnlySpan<double>` of measured values.
- `dx`: the gap between the values.

**Result:** A `double`: the area.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.Simpson(y, dx)`; each also has an overload with `float` and the `F32` records.

### `EpsilonLimit`

**In plain words:** Estimates the limit of a sequence from its first terms.  
**Inputs:**
- `terms`: a `ReadOnlySpan<double>` of the first terms of a sequence.

**Result:** An `Extrapolation` with `Value` (the limit estimate) and `Abserr`.  
**It fails when:** A bad input, a NaN or infinite limit, or a function that returns NaN or infinity throws `QuadException`.  
**Call:** `Quad.EpsilonLimit(terms)`; each also has an overload with `float` and the `F32` records.

### `WeightsTrapezoidX`

**In plain words:** Gives the weight of each point in the trapezoid area, for places that are not evenly spaced. The area is the sum of weight times value.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** An array of `n` weights, in the unit of `x`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.WeightsTrapezoidX(x)`; each also has an overload with `float`.

### `CumulativeTrapezoidX`

**In plain words:** Gives the running area under the line, at each place, with the trapezoid rule. The first value is 0.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** An array of `n` running areas, in the unit of `x` times the unit of `y`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.CumulativeTrapezoidX(x, y)`; each also has an overload with `float`.

### `CumulativeTrapezoid`

**In plain words:** Gives the running trapezoid area for values that are the same distance `dx` apart.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** An array of `n` running areas.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.CumulativeTrapezoid(y, dx)`; each also has an overload with `float`.

### `WeightsSimpsonX`

**In plain words:** Gives the weight of each point for the Simpson area, for places that are not evenly spaced.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** An array of `n` weights, in the unit of `x`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.WeightsSimpsonX(x)`; each also has an overload with `float`.

### `CumulativeSimpsonX`

**In plain words:** Gives the running Simpson area at each place, for places that are not evenly spaced.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** An array of `n` running areas.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.CumulativeSimpsonX(x, y)`; each also has an overload with `float`.

### `WeightsBetween`

**In plain words:** Gives the weights for the area between the limits `a` and `b` (inside the range of `x`). Use it with `IntegralUCov` for one part of the data.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** An array of `n` weights.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.WeightsBetween(x, a, b)`; each also has an overload with `float`.

### `SimpsonX`

**In plain words:** Gives the Simpson area for places that are not evenly spaced.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** A number: the area.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.SimpsonX(x, y)`; each also has an overload with `float`.

### `TrapezoidXU`

**In plain words:** Gives the trapezoid area and its standard uncertainty, when each value `y` has its own independent uncertainty `u_y` (same unit as `y`).  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** The area and its uncertainty, in the unit of `x` times the unit of `y`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.TrapezoidXU(x, y, uY)`; each also has an overload with `float` and the `UncertainF32` record.

### `SimpsonXU`

**In plain words:** Gives the Simpson area and its standard uncertainty for independent uncertainties `u_y`. The library uses a work buffer that the binding makes for you.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.SimpsonXU(x, y, uY)`; each also has an overload with `float` and the `UncertainF32` record.

### `IntegralUCov`

**In plain words:** Gives the area and its uncertainty when the errors of the values are linked. `cov` is the covariance matrix, `n * n` values row by row, in the unit of `y` squared.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.IntegralUCov(weights, y, cov)`; each also has an overload with `float` and the `UncertainF32` record.

### `IntegralUWithCommon`

**In plain words:** Gives the area and its uncertainty when each value has its own uncertainty and all values share one more uncertainty `u_common` (for example a scale error).  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.IntegralUWithCommon(weights, y, uY, uCommon)`; each also has an overload with `float` and the `UncertainF32` record.

### `TrapezoidXyU`

**In plain words:** Gives the trapezoid area and its uncertainty when both places and values are uncertain.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.TrapezoidXyU(x, uX, y, uY)`; each also has an overload with `float` and the `UncertainF32` record.

### `PeakAreaWithBaseline`

**In plain words:** Gives the area of a peak above a straight baseline, and its uncertainty. The baseline comes from `n_base` points on each side of the peak.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `ArgumentException` otherwise.  
**Result:** The peak area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.PeakAreaWithBaseline(x, y, uY, iStart, iEnd, nBase)`; each also has an overload with `float` and the `UncertainF32` record.

### Example: area with uncertainty

```csharp
var r = Quad.TrapezoidXU(new double[] { 0, 1, 3 }, new double[] { 1, 2, 4 }, new double[] { 0.1, 0.1, 0.1 });
Console.WriteLine($"{r.Value} {r.Uncertainty:F5}");
```

Output: `7.5 0.18708`

### `Version`

Returns the version text of the C library.

### `OptionsDefault`

Returns the default `Options`: tolerance 1.49e-8 and a budget of 100000 calls. `OptionsDefaultF32` returns the `float` form.

### `GaussLegendreOrderCount`

Returns how many orders the Gauss–Legendre rule has.

### `GaussLegendreOrder`

Returns the order at a given index, from 0.

### `PairPoints`

Returns how many points a `Pair` uses, for example 21 for `Pair.Gk21`.

## F#

```fsharp
open RiceMath.Quad

let r = Quad.Qags((fun x -> x * x), 0.0, 2.0, 50u, Quad.OptionsDefault())
printfn "area: %.6f" r.Value
```

## Visual Basic

```vb
Imports RiceMath.Quad

Module Example
    Sub Main()
        Dim r = Quad.Qags(Function(x As Double) x * x, 0.0, 2.0, 50UI, Quad.OptionsDefault())
        Console.WriteLine("area: " & r.Value.ToString("F6", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Release notes

- 0.1.2: first C# and .NET binding, with `double` and `float` forms of each function.

## Help

[C# package and examples](https://github.com/ricemath/ricemath-quad/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
