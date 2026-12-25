# ricemath-quad for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Find the area under a curve, integrate measured samples, or estimate a sequence limit.
Java 22 or later is required. No Java dependency or JNI code is needed.

## Install

The package is not on Maven Central yet. Until then, build it from the source. Build the C library, compile the classes and make the jar:

```sh
cargo build --release -p ricemath-quad-capi
mkdir -p target/java
javac --release 22 -d target/java java/src/main/java/com/ricemath/quad/*.java
jar --create --file target/ricemath-quad.jar -C target/java com/ricemath/quad
```

The native file is `libricemath_quad_capi.so` on Linux,
`libricemath_quad_capi.dylib` on macOS, or `ricemath_quad_capi.dll` on Windows.

Put `target/ricemath-quad.jar` on your class path. Set the system property `ricemath.quad.lib` (`-Dricemath.quad.lib=<full path of the native file>`) to the C library; the loader tries it first. Enable native access with `--enable-native-access=ALL-UNNAMED` when running.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-quad</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy):

```kotlin
implementation("com.ricemath:ricemath-quad:0.1.2")
```

The jar will hold the C library for each platform, so you install no C library. Platforms in the jar (folder `native/<os>-<arch>/` of the jar):

- `linux-x86_64`
- `linux-aarch64`
- `macos-x86_64`
- `macos-aarch64`
- `windows-x86_64`

The loader writes the file for your platform to a private temporary folder, loads it and removes it
when the process ends. On another platform it stops with an error that names the platform and the
property `ricemath.quad.lib`. Set `-Dricemath.quad.lib` (or `RICEMATH_QUAD_LIB`) to the full path of
your own build; the loader tries it first, then the jar, then the system library path.
Enable native access with `--enable-native-access=ALL-UNNAMED` when running.

## Quick start

Save this as `Example.java`:

```java
import com.ricemath.quad.Quad;

public class Example {
    public static void main(String[] args) {
        var result = Quad.qags(x -> x * x, 0.0, 2.0, 50, Quad.optionsDefault());
        System.out.printf(java.util.Locale.ROOT, "area: %.6f%n", result.value());
    }
}
```

```sh
javac --release 22 -cp target/ricemath-quad.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.quad.lib="$PWD/target/release/libricemath_quad_capi.so" -cp target/ricemath-quad.jar:. Example
```

Output:

```text
area: 2.666667
```

## Values and units

Use `double` bounds, `double[]` and `Quad.Function` for double precision.
Use `float` bounds, `float[]` and `Quad.FunctionF32` for float precision.
Each float overload returns its corresponding `F32` record or a float scalar.
`optionsDefaultF32()` has a distinct name because Java cannot overload by return type.
An `int` budget holds unsigned C bits; use positive values for ordinary budgets.

If coordinates have units X and curve values have units Y, the integral and its
absolute error have units X × Y. Relative tolerance, counts and rule keys have no units.
`Options(epsabs, epsrel, maxEvaluations)` sets absolute and relative tolerance and
the callback budget. Tolerances must be finite and nonnegative. The budget must
be nonzero. If epsabs is zero, epsrel must meet the C library's lower bound.
Defaults are 1.49e-8 for double and 3.45e-4 for float, with a budget of 100000.
`limit` is 50, 200 or 1000. `pair` is 1 to 6 for GK15, GK21, GK31, GK41, GK51 or GK61.

`Integral(value, abserr, evaluations, steps, status)` reports the best estimate.
Read `status()` as well as `abserr()`: `CONVERGED` means tolerance was met.
Other statuses are `SUBDIVISION_LIMIT`, `ROUNDOFF`, `BAD_INTEGRAND`,
`NO_CONVERGENCE`, `DIVERGENT`, `EVALUATION_LIMIT` and `UNKNOWN`.
These statuses retain the best result. They are enum values, never numeric return codes.
`Rule(result, abserr, resabs, resasc, evaluations)` adds the absolute-area and
absolute-deviation estimates. `Extrapolation(value, abserr)` estimates a sequence limit.
An error estimate of the largest finite value means unknown.

Each call owns a confined arena and releases it before returning. Arrays are copied.
Callbacks and result memory are never retained. Calls with separate data can run on
separate threads. A callback must synchronize its own shared state if needed.

## Errors

`QuadException` is an unchecked exception. Read `kind`, `field` and `reason` first.
Its fields copy the C error detail: `code`, `set`, `expected`, `found`, `index`,
`expectedValue` and `foundValue`. The count fields hold unsigned 64-bit patterns;
use `Long.toUnsignedString` to print them. `set` bits 1, 2, 4, 8 and 16 say which of
expected, found, index, expectedValue and foundValue are present.
The kinds are `NON_FINITE_VALUE`, `INVALID_INPUT`, `NULL_POINTER`, `PANIC`
and `UNKNOWN_ERROR`. `SUCCESS` is only used when decoding metadata.

```java
try {
    Quad.qag(x -> x, 0.0, 1.0, 0, 50, Quad.optionsDefault());
} catch (com.ricemath.quad.QuadException error) {
    System.out.println(error.kind + " " + error.field);
}
```

Output:

```text
INVALID_INPUT pair
```

A callback exception stops the solve and is thrown again as the same Java object.
NaN or infinity returned by a callback raises `NON_FINITE_VALUE` with field `f`.
Null Java inputs raise `NullPointerException`. Unequal x and y array lengths raise
`IllegalArgumentException` before the native call.

## Functions

The calls below show double precision. Float overloads have the same names,
with float arguments, `FunctionF32`, `OptionsF32` and `F32` result records.
All functions of the C header are available. No C function is excluded.

### gaussLegendre

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

**Call:** `gaussLegendre(f, a, b, n) → double`

n is a supported order. See gaussLegendreOrder below.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### gaussKronrod

**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

**Call:** `gaussKronrod(f, a, b, pair) → Rule`

pair is 1 to 6.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### qag

**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

**Call:** `qag(f, a, b, pair, limit, options) → Integral`

Choose a pair and workspace limit.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### qags

**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

**Call:** `qags(f, a, b, limit, options) → Integral`

Choose a workspace limit.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### qagi

**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

**Call:** `qagi(f, a, b, limit, options) → Integral`

At least one bound is infinite; neither is NaN and bounds differ.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### qagp

**In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.

**Call:** `qagp(f, a, b, points, limit, options) → Integral`

points is a double[] strictly inside the bounds, ordered toward b, with fewer than limit points.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### cauchyPv

**In plain words:** Adds up f(x) / (x - c) from a to b when c lies inside the range. The jump at c cancels from the two sides, so the result is finite. f does not include the factor 1 / (x - c).

**Call:** `cauchyPv(f, a, b, c, limit, options) → Integral`

**Inputs:** f maps an X coordinate to a Y value, without the factor. a is below b. c is the pole, in X units, not equal to a or b. limit is 50, 200 or 1000.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or f is not finite at c or at a sample. An exception thrown by f reaches the caller.

**Example:** `Quad.cauchyPv(x -> 1.0, 0.0, 1.0, 0.25, 200, Quad.optionsDefault()).value()` is 1.0986122886681098, the logarithm of 3 (`BehaviorTest` checks it). Each function also has an overload with float values.

### cauchyPvInfinite

**In plain words:** The same sum over the whole line, from minus infinity to plus infinity.

**Call:** `cauchyPvInfinite(f, c, limit, options) → Integral`

**Inputs:** f, c, limit and options as for cauchyPv; c is finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### oouraSin

**In plain words:** Adds up f(x) sin(omega x) from 0 to infinity.

**Call:** `oouraSin(f, omega, options) → Integral`

**Inputs:** omega is above 0, in radians per X unit.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### oouraCos

**In plain words:** Adds up f(x) cos(omega x) from 0 to infinity.

**Call:** `oouraCos(f, omega, options) → Integral`

**Inputs:** omega is above 0, in radians per X unit.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### filonSin

**In plain words:** Adds up f(x) sin(omega x) over a finite range, also for large omega.

**Call:** `filonSin(f, a, b, omega, options) → Integral`

**Inputs:** a and b are finite; omega is finite and may be zero or negative.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### filonCos

**In plain words:** Adds up f(x) cos(omega x) over a finite range, also for large omega.

**Call:** `filonCos(f, a, b, omega, options) → Integral`

**Inputs:** a and b are finite; omega is finite and may be zero or negative.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### cubature

**In plain words:** Adds up a function of 2 to 8 variables over a box.

**Call:** `cubature(f, lower, upper, limit, options) → Integral`

**Inputs:** f takes a double[] point. lower and upper have one value per dimension. limit is 25, 50 or 100 boxes.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### triangleSym2

**In plain words:** Integrates a function of 2 variables over a triangle with a degree 2 rule.

**Call:** `triangleSym2(f, vertices) → double`

**Inputs:** vertices holds 3 corners of 2 values, row by row.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### tetrahedronSym2

**In plain words:** Integrates a function of 3 variables over a tetrahedron with a degree 2 rule.

**Call:** `tetrahedronSym2(f, vertices) → double`

**Inputs:** vertices holds 4 corners of 3 values, row by row.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### triangleGauss

**In plain words:** Integrates over a triangle with a Gauss rule of higher degree.

**Call:** `triangleGauss(f, vertices, order) → double`

**Inputs:** vertices holds 3 corners of 2 values. order is the Gauss order, 1 or more.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### tetrahedronGauss

**In plain words:** Integrates over a tetrahedron with a Gauss rule of higher degree.

**Call:** `tetrahedronGauss(f, vertices, order) → double`

**Inputs:** vertices holds 4 corners of 3 values. order is the Gauss order, 1 or more.

**Result:** The value and error estimate are in the units of f times the units of the integration variable. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite. An exception thrown by f reaches the caller.

### tanhSinh

**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

**Call:** `tanhSinh(f, a, b, options) → Integral`

Bounds are finite.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### expSinh

**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

**Call:** `expSinh(f, a, b, options) → Integral`

Exactly one bound is infinite; reversed bounds are allowed.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### sinhSinh

**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

**Call:** `sinhSinh(f, options) → Integral`

Integrates over the whole real line. No bounds are passed.

**Inputs:** f maps an X coordinate to a Y value. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### romberg

**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

**Call:** `romberg(f, a, b, options) → Integral`

Bounds and endpoint samples must be finite.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### adaptiveSimpson

**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

**Call:** `adaptiveSimpson(f, a, b, options) → Integral`

Bounds and endpoint samples must be finite.

**Inputs:** f maps an X coordinate to a Y value. a and b are coordinates in X units. Unless stated otherwise, bounds must be finite; reversed bounds negate the result and equal bounds give zero without calls. All sampled callback values must be finite.

**Result:** The value and error estimate are in X × Y units. Counts have no units.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### trapezoid

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

**Call:** `trapezoid(y, dx) → double`

y is a double[] in Y units; dx is spacing in X units. Result is in X × Y. At least one sample is required; one-element data gives zero.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### trapezoidX

**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

**Call:** `trapezoidX(x, y) → double`

x and y are double[] with equal lengths. x is in X units; y is in Y units. Coordinates may decrease. Result is in X × Y.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### simpson

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

**Call:** `simpson(y, dx) → double`

y is a double[] in Y units; dx is spacing in X units. Result is in X × Y. At least one sample is required; one-element data gives zero.

**It fails when:** Inputs break the stated limits or a sample is not finite.

### epsilonLimit

**Call:** `epsilonLimit(terms) → Extrapolation`. Pass all partial sums as a
`double[]` or `float[]`. At least one term is required. The result and error
have the same units as the terms. It applies Wynn epsilon extrapolation.

### weightsTrapezoidX

**In plain words:** Gives the weight of each point in the trapezoid area, for places that are not evenly spaced. The area is the sum of weight times value.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** An array of `n` weights, in the unit of `x`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.weightsTrapezoidX(x)`; each also has an overload with `float`.

### cumulativeTrapezoidX

**In plain words:** Gives the running area under the line, at each place, with the trapezoid rule. The first value is 0.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** An array of `n` running areas, in the unit of `x` times the unit of `y`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.cumulativeTrapezoidX(x, y)`; each also has an overload with `float`.

### cumulativeTrapezoid

**In plain words:** Gives the running trapezoid area for values that are the same distance `dx` apart.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** An array of `n` running areas.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.cumulativeTrapezoid(y, dx)`; each also has an overload with `float`.

### weightsSimpsonX

**In plain words:** Gives the weight of each point for the Simpson area, for places that are not evenly spaced.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** An array of `n` weights, in the unit of `x`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.weightsSimpsonX(x)`; each also has an overload with `float`.

### cumulativeSimpsonX

**In plain words:** Gives the running Simpson area at each place, for places that are not evenly spaced.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** An array of `n` running areas.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.cumulativeSimpsonX(x, y)`; each also has an overload with `float`.

### weightsBetween

**In plain words:** Gives the weights for the area between the limits `a` and `b` (inside the range of `x`). Use it with `IntegralUCov` for one part of the data.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** An array of `n` weights.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.weightsBetween(x, a, b)`; each also has an overload with `float`.

### simpsonX

**In plain words:** Gives the Simpson area for places that are not evenly spaced.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** A number: the area.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.simpsonX(x, y)`; each also has an overload with `float`.

### trapezoidXU

**In plain words:** Gives the trapezoid area and its standard uncertainty, when each value `y` has its own independent uncertainty `u_y` (same unit as `y`).  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** The area and its uncertainty, in the unit of `x` times the unit of `y`.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.trapezoidXU(x, y, uY)`; each also has an overload with `float` and the `UncertainF32` record.

### simpsonXU

**In plain words:** Gives the Simpson area and its standard uncertainty for independent uncertainties `u_y`. The library uses a work buffer that the binding makes for you.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.simpsonXU(x, y, uY)`; each also has an overload with `float` and the `UncertainF32` record.

### integralUCov

**In plain words:** Gives the area and its uncertainty when the errors of the values are linked. `cov` is the covariance matrix, `n * n` values row by row, in the unit of `y` squared.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.integralUCov(weights, y, cov)`; each also has an overload with `float` and the `UncertainF32` record.

### integralUWithCommon

**In plain words:** Gives the area and its uncertainty when each value has its own uncertainty and all values share one more uncertainty `u_common` (for example a scale error).  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.integralUWithCommon(weights, y, uY, uCommon)`; each also has an overload with `float` and the `UncertainF32` record.

### trapezoidXyU

**In plain words:** Gives the trapezoid area and its uncertainty when both places and values are uncertain.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** The area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.trapezoidXyU(x, uX, y, uY)`; each also has an overload with `float` and the `UncertainF32` record.

### peakAreaWithBaseline

**In plain words:** Gives the area of a peak above a straight baseline, and its uncertainty. The baseline comes from `n_base` points on each side of the peak.  
**Inputs:** the arrays have the same length `n`; the call checks this and throws `IllegalArgumentException` otherwise.  
**Result:** The peak area and its uncertainty.  
**It fails when:** An input is not valid (for example places that do not increase, or a NaN) throws `QuadException`.  
**Call:** `Quad.peakAreaWithBaseline(x, y, uY, iStart, iEnd, nBase)`; each also has an overload with `float` and the `UncertainF32` record.

### Example: area with uncertainty

```java
var r = Quad.trapezoidXU(new double[] {0, 1, 3}, new double[] {1, 2, 4}, new double[] {0.1, 0.1, 0.1});
System.out.printf("%s %.5f%n", r.value(), r.uncertainty());
```

Output: `7.5 0.18708`

### optionsDefault

**Call:** `optionsDefault() → Options`, `optionsDefaultF32() → OptionsF32`.
Returns the defaults described above. Takes no input.

### gaussLegendreOrderCount

**Call:** `gaussLegendreOrderCount() → long`. Returns the number of supported orders.

### gaussLegendreOrder

**Call:** `gaussLegendreOrder(index) → long`. index is zero-based; returns the point
count or zero for an invalid index. Counts have no units.

### pairPoints

**Call:** `pairPoints(pair) → long`. Returns the Kronrod point count or zero for
an invalid key. Counts have no units.

### version

**Call:** `version() → String`. Returns the native core version. No input or units.

### errorKind

**Call:** `errorKind(code) → ErrorKind`. Decodes an encoded C error for diagnostics.
It has no units. Normal computing calls throw QuadException instead of returning codes.

### errorKindName

**Call:** `errorKindName(code) → String`. Returns the error kind name from an encoded C error.

### codeName

**Call:** `codeName(code) → String`. Returns the name of an error kind number,
or "unknown". This metadata decoder has no units.

### statusName

**Call:** `statusName(status) → String`. Takes a `Status` enum and returns its native name.

## Release notes

0.1.2 (2026-12-22): Java 22 FFM binding for both precisions, sampled data,
break points, sequence limits and detailed errors.

## Help

[Java package and examples](https://github.com/ricemath/ricemath-quad/tree/main/java).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
