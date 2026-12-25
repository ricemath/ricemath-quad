# ricemath-quad for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Find the area under a curve, integrate measured samples, or estimate a sequence limit.
This Kotlin package is a thin layer over the Java package. It is for the desktop and server JVM,
Java 22 or later. It is not for Android.

## Install

Build from the source folder with `javac` and `kotlinc`. You need Java 22 or later and the Kotlin
compiler. Build the C library first:

```sh
cargo build --release -p ricemath-quad-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/quad/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/quad/kotlin/*.kt
```

The native file is `libricemath_quad_capi.so` on Linux, `libricemath_quad_capi.dylib` on macOS, or
`ricemath_quad_capi.dll` on Windows. When you run a program, add `target/kotlin/classes`,
`target/kotlin/java` and `kotlin-stdlib.jar` to the class path. Add
`--enable-native-access=ALL-UNNAMED` and set `-Dricemath.quad.lib` to the full path of the native file.

## Quick start

Save this as `Example.kt`:

```kotlin
import com.ricemath.quad.kotlin.qags

fun main() {
    val result = qags({ x -> x * x }, 0.0, 2.0)
    println("area: %.6f".format(java.util.Locale.ROOT, result.value))
}
```

Compile and run it:

```sh
kotlinc -jvm-target 22 -cp target/kotlin/classes:target/kotlin/java Example.kt -d target/kotlin/example
java --enable-native-access=ALL-UNNAMED -Dricemath.quad.lib="$PWD/target/release/libricemath_quad_capi.so" \
  -cp target/kotlin/example:target/kotlin/classes:target/kotlin/java:kotlin-stdlib.jar ExampleKt
```

Output:

```text
area: 2.666667
```

## Values and units

Use `Double` values, `DoubleArray` and `(Double) -> Double` for double precision.
Use `Float` values, `FloatArray` and `(Float) -> Float` for float precision.
The float forms give results with the suffix `F32`, for example `IntegralF32`.
Give each integrand as a Kotlin lambda. Arguments have names and defaults: `limit` is 50,
`pair` is 2 (GK21), and `options` is `Options.default()` (or `OptionsF32.default()`).

If coordinates have units X and curve values have units Y, the integral and its
error have units X × Y. Relative tolerance, counts and rule keys have no units.
`Options(epsabs, epsrel, maxEvaluations)` sets the absolute tolerance, the relative tolerance and the
budget of callback calls. `limit` is 50, 200 or 1000. `pair` is 1 to 6 for GK15, GK21, GK31, GK41, GK51 or GK61.

A result has field names. `Integral` has `value`, `abserr`, `evaluations`, `steps` and `status`.
Read `status` as well as `abserr`: `CONVERGED` means the tolerance was met. `Rule` has `result`, `abserr`,
`resabs`, `resasc` and `evaluations`. `Extrapolation` has `value` and `abserr`. `Uncertain` has `value` and
`uncertainty`.

## Errors

The library throws `QuadException`. Read `kind`, `field` and `reason` first. It has also `code`, `set`,
`expected`, `found`, `index`, `expectedValue` and `foundValue`. The kinds are `NON_FINITE_VALUE`,
`INVALID_INPUT`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.

Save this as `ErrorExample.kt`:

```kotlin
import com.ricemath.quad.kotlin.QuadException
import com.ricemath.quad.kotlin.qag

fun main() {
    try {
        qag({ x -> x }, 0.0, 1.0, pair = 0)
    } catch (error: QuadException) {
        println("${error.kind} ${error.field}")
    }
}
```

Output:

```text
INVALID_INPUT pair
```

When your lambda throws an exception, the solve stops and you get the same exception back. A callback
that returns NaN or infinity gives `NON_FINITE_VALUE` with the field `f`. Arrays of different length give
`IllegalArgumentException`.

## Functions

Each function exists for `Double` and for `Float`. The two forms share one line. All functions of the C
header are available. Source of the list: the words of the
[function list](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/functions.md).

| Function | What it does | Inputs and result |
|---|---|---|
| `gaussLegendre` | Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `n` (a count). Result: a number in X × Y units. |
| `gaussKronrod` | Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `pair` (rule key, 1 to 6). Result: a `Rule` with the value and the errors in X × Y units. |
| `qag` | Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `pair` (rule key, 1 to 6); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `qags` | Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `qagi` | Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `cauchyPv` | Adds up the area under `f(x) / (x - c)` from `a` to `b` when the curve goes to infinity at `c` and the two sides cancel (the principal value). It is in the module `principal_value`. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `c` (X units); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `cauchyPvInfinite` | Adds up the area under `f(x) / (x - c)` over the whole line as a principal value. It is in the module `principal_value`. | Inputs: `f` (the curve, X in and Y out); `c` (X units); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `qagp` | Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `points` (X units); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `tanhSinh` | Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `expSinh` | Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `sinhSinh` | Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers. | Inputs: `f` (the curve, X in and Y out); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `romberg` | Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `adaptiveSimpson` | Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `trapezoid` | Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example. | Inputs: `y` (Y units); `dx` (X units). Result: a number in X × Y units. |
| `trapezoidX` | Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time. | Inputs: `x` (X units); `y` (Y units). Result: a number in X × Y units. |
| `simpson` | Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth. | Inputs: `y` (Y units); `dx` (X units). Result: a number in X × Y units. |
| `epsilonLimit` | Gives the weight of each point in the trapezoid area, for places that are not evenly spaced. The area is the sum of weight times value. | Inputs: `terms` (Y units). Result: `value` and `abserr` in the unit of the terms. |
| `oouraSin` | Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`. | Inputs: `f` (the curve, X in and Y out); `omega` (1/X); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `oouraCos` | Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`. | Inputs: `f` (the curve, X in and Y out); `omega` (1/X); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `filonSin` | Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `omega` (1/X); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `filonCos` | Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`. | Inputs: `f` (the curve, X in and Y out); `a` (X units); `b` (X units); `omega` (1/X); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `cubature` | Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest. | Inputs: `f` (the curve, X in and Y out); `lower` (X units); `upper` (X units); `limit` (a count); `options`. Result: an `Integral` with `value` and `abserr` in X × Y units, counts, and `status`. |
| `triangleSym2` | Adds up a function over a triangle with a symmetric rule of degree 2. | Inputs: `f` (the curve, X in and Y out); `vertices` (X units). Result: a number in X × Y units. |
| `tetrahedronSym2` | Adds up a function over a tetrahedron with a symmetric rule of degree 2. | Inputs: `f` (the curve, X in and Y out); `vertices` (X units). Result: a number in X × Y units. |
| `triangleGauss` | Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule. | Inputs: `f` (the curve, X in and Y out); `vertices` (X units); `order` (a count). Result: a number in X × Y units. |
| `tetrahedronGauss` | Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule. | Inputs: `f` (the curve, X in and Y out); `vertices` (X units); `order` (a count). Result: a number in X × Y units. |
| `weightsTrapezoidX` | Gives the weight of each measured value in the trapezoid area, so that the area is the sum of weight times value. Use it to reuse the weights for many value lists or for uncertainty. | Inputs: `x` (X units). Result: an array of weights in X units. |
| `cumulativeTrapezoidX` | Gives the running area under measured values at uneven positions. Use it to see how much has built up at each reading, such as energy so far. | Inputs: `x` (X units); `y` (Y units). Result: an array in X × Y units. |
| `cumulativeTrapezoid` | Gives the running area under measured values that are the same distance apart. Use it for readings taken every second, to see the total so far. | Inputs: `y` (Y units); `dx` (X units). Result: an array in X × Y units. |
| `weightsSimpsonX` | Gives the weight of each measured value in Simpson's rule for uneven positions. Use it to reuse the weights or to find the uncertainty of the area. | Inputs: `x` (X units). Result: an array of weights in X units. |
| `cumulativeSimpsonX` | Gives the running area under measured values at uneven positions with a rule that follows curves. Use it to see the total so far when the data is smooth. | Inputs: `x` (X units); `y` (Y units). Result: an array in X × Y units. |
| `weightsBetween` | Gives the weights for the area between two positions that need not be measured positions. Use it to integrate over a part of the data, such as a time window. | Inputs: `x` (X units); `a` (X units); `b` (X units). Result: an array of weights in X units. |
| `simpsonX` | Adds up the area under measured values at uneven positions with a rule that follows curves. Use it when the data is smooth and the readings are not evenly spaced. | Inputs: `x` (X units); `y` (Y units). Result: a number in X × Y units. |
| `trapezoidXU` | Gives the trapezoid area and its uncertainty when each measured value has an independent uncertainty. Use it to report a result with its error. | Inputs: `x` (X units); `y` (Y units); `uY` (Y units). Result: `value` and `uncertainty` in X × Y units. |
| `simpsonXU` | Gives the Simpson area at uneven positions and its uncertainty for independent value uncertainties. Use it for smooth data when you must report the error. | Inputs: `x` (X units); `y` (Y units); `uY` (Y units). Result: `value` and `uncertainty` in X × Y units. |
| `integralUCov` | Gives an area and its uncertainty when the errors of the measured values are linked. Use it when you know the covariance matrix of the values. | Inputs: `weights` (X units); `y` (Y units); `cov` (Y times Y units). Result: `value` and `uncertainty` in X × Y units. |
| `integralUWithCommon` | Gives an area and its uncertainty when each value has its own error and all values share one more error. Use it for a common calibration error. | Inputs: `weights` (X units); `y` (Y units); `uY` (Y units); `uCommon` (Y units). Result: `value` and `uncertainty` in X × Y units. |
| `trapezoidXyU` | Gives the trapezoid area and its uncertainty when both the positions and the values are uncertain. Use it when the clock or the scale also has an error. | Inputs: `x` (X units); `uX` (X units); `y` (Y units); `uY` (Y units). Result: `value` and `uncertainty` in X × Y units. |
| `peakAreaWithBaseline` | Gives the area of a peak above a straight baseline, with its uncertainty. Use it for a peak in a chromatogram or a spectrum. | Inputs: `x` (X units); `y` (Y units); `uY` (Y units); `iStart` (an index); `iEnd` (an index); `nBase` (a count). Result: `value` and `uncertainty` in X × Y units. |
| `optionsDefault` | Gives the default tolerances (the `float` form is `Options.default()` and `OptionsF32.default()`). | Inputs: none. Result: tolerances with no unit; the budget is a count. |
| `gaussLegendreOrderCount` | Counts the orders that `gaussLegendre` supports. | Inputs: none. Result: a count, no unit. |
| `gaussLegendreOrder` | Gives one supported order of `gaussLegendre`. | Inputs: `index` (a count). Result: an order, no unit. |
| `pairPoints` | Gives the number of points of a Gauss-Kronrod pair. | Inputs: `pair` (1 to 6). Result: a count, no unit. |
| `version` | Gives the version of the C library. | Inputs: none. Result: text. |
| `codeName` | Gives the name of an encoded error. | Inputs: `code` (a number). Result: text. |
| `errorKind` | Gives the kind of an encoded error. | Inputs: `code` (a number). Result: an `ErrorKind`. |
| `errorKindName` | Gives the name of the kind of an encoded error. | Inputs: `code` (a number). Result: text. |
| `statusName` | Gives the name of a status. | Inputs: `status`. Result: text. |


## Release notes

0.1.2 (2026-12-22): the first Kotlin package, a layer over the Java package, for both precisions.

## Help

[Kotlin source folder](https://github.com/ricemath/ricemath-quad/tree/main/kotlin).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
