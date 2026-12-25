# ricemath-quad for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-quad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-quad/blob/main/vb/README.md)

Find the area under a curve, integrate measured samples, or estimate a sequence limit.
This page is for VB.NET with .NET 10 or newer. Visual Basic calls the C# assembly `RiceMath.Quad`,
which calls the C library. There is no second wrapper. VBA in Office (Excel macros) is not
covered here: use the [Excel page](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md).

## Install

Build the C library with cargo, then add a project reference to the C# project.

```sh
cargo build --release -p ricemath-quad-capi
```

In your `.vbproj` file add a project reference to `csharp/src/RiceMath.Quad.csproj`:

```text
<ItemGroup>
  <ProjectReference Include="path-to-the-library/csharp/src/RiceMath.Quad.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_QUAD_LIB` to the file `libricemath_quad_capi.so`
(`.dylib` on macOS, `.dll` on Windows) before you run your program.

## Quick start

Save this as `Program.vb`:

```vb
Imports RiceMath.Quad

Module Program
    Sub Main()
        ' The integral of x squared from 0 to 1 with the QAGS rule.
        Dim result As Integral = Quad.Qags(Function(x As Double) x * x, 0.0, 1.0, 50UI, Quad.OptionsDefault())
        Console.WriteLine("value = " & result.Value.ToString("R", Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("status = " & result.Status.ToString())

        ' An input that the library rejects gives an error with its kind and field.
        Try
            Quad.Qag(Function(x As Double) x, 0.0, 1.0, CType(0, Pair), 50UI, Quad.OptionsDefault())
        Catch e As QuadException
            Console.WriteLine("error kind = " & e.Kind.ToString() & ", field = " & e.Field)
        End Try
    End Sub
End Module
```

Output:

```text
value = 0.33333333333333337
status = Converged
error kind = InvalidInput, field = pair
```

## Values and units

Use `Double` or `Single` values and arrays of them. Each function has a `Double` form and a
`Single` form. The type of your `Function` lambda chooses the form: write
`Function(x As Double) x * x` or `Function(x As Single) x * x`. If coordinates have units X and curve
values have units Y, the integral and its error have units X times Y. Tolerances and counts have no
units unless the page of the function says so. `Quad.OptionsDefault()` gives the default tolerances.

A result is a structure with named fields. An `Integral` has `Value`, `Abserr`, `Evaluations`,
`Steps` and `Status`. Read `Status` as well as `Abserr`: `Converged` means the tolerance was met.

## Errors

A function that the library rejects raises `QuadException`. Read `Kind` and `Field` first. It has
also `Reason`, `Position`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. The values
of `ErrorKind` are `NonFiniteValue`, `InvalidInput`, `NullPointer`, `Panic` and `Unknown`. The example
above shows the output for a wrong `pair`. A rejected input does not stop the process: catch the
error with `Try` and `Catch`.

If your lambda returns NaN or infinity, you get `NonFiniteValue`. In VB, a function that takes an
array of numbers accepts an ordinary array, for example `Quad.Trapezoid(New Double() {1.0, 1.0}, 1.0)`.
A function of several variables takes a `ReadOnlySpan`, which a VB lambda cannot declare: call
those functions from C# and use the C# page.

## Functions

Visual Basic has the same functions as C#, for `Double` and for `Single`. The two forms share one
line in the table of the [C# page](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md#functions).
That table gives, for each function, the inputs with units, the result with its unit, and the words
of the [function list](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/functions.md).
Each function is a shared function of `Quad`, for example `Quad.Qags`, `Quad.Qag`, `Quad.Trapezoid`,
`Quad.Simpson` and `Quad.EpsilonLimit`.

## Release notes

0.1.2 (2026-12-25): the first Visual Basic examples and tests, over the C# assembly.

## Help

[Visual Basic source folder](https://github.com/ricemath/ricemath-quad/tree/main/vb).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
