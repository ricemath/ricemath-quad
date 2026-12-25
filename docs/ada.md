# Ada package Ricemath_Quad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Ricemath Quad finds the area under a curve (a definite integral). You give it a function and two limits. It gives back the value, a number that tells how far off the value may be, and a status. This is a native Ada 2022 port of the Rust crate `ricemath-quad`. It has no dependency. It works with `Float` and `Long_Float`.

## Install

The crate is not in the Alire index yet. Until then, use a copy of this repository.

With Alire, make a copy of the repository, then add the crate from the folder `ada` of the copy:

```sh
git clone https://github.com/ricemath/ricemath-quad.git
alr with ricemath_quad --use=<path of the copy>/ada
```

Without Alire, add the project file to your own project and build with `gprbuild`:

```ada
with "path/to/ricemath-quad/ada/ricemath_quad.gpr";
```

You need GNAT with Ada 2022 support. Add `-gnat2022` to the compiler switches of your project.

## Units and limits

Limits, spacing and the argument of the integrand use units X. The integrand returns units Y. Integrals and absolute errors use X times Y. Relative tolerances, counts and orders have no unit. Finite routines need finite limits. `Exp_Sinh` needs exactly one infinite limit. `Sinh_Sinh` has no limits. Samples must be finite and not empty.

## How to call a function

Each function lives in a generic package. Instantiate the packages once for your float type. This example uses `Long_Float`. For `Float`, use `Ricemath_Quad.Float_Types` and `Float`.

```ada
subtype Real is Long_Float;
package Types renames Ricemath_Quad.Long_Float_Types;
package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
package Kronrod is new
  Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
package Qag is new
  Ricemath_Quad.Generic_Qag (Real, Types, Floats, Gauss, Kronrod);
```

The integrand has the type `not null access function (X : Real) return Real`. Pass `Name'Access` of a function that is declared at the same level as the instance, or deeper.

`Types.Options` has the fields `Epsabs`, `Epsrel` and `Max_Evaluations`. `Types.Default_Options` gives the default values. `Types.Tolerance` gives the tolerance `max (Epsabs, Epsrel * |V|)` and `Types.Invalid_Options` gives the reason when options are not valid.

An adaptive function returns a `Types.Outcome`. When `Ok` is true, `Value` is a `Types.Integral` with `Value`, `Abserr`, `Evaluations`, `Steps` and `Result_Status`. When `Ok` is false, `Failure` is a `Types.Error`. `Types.Message` gives its text. No function raises an exception for bad input. An `Ok` result can still have a status other than `Converged`: check `Result_Status`. `Ricemath_Quad.Ier` gives the QUADPACK code of a status.

## Integrate a function

### Qag
**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

**Ada call** (in `Ricemath_Quad.Generic_Qag`):

```ada
function Qag
  (F : Gauss.Integrand; A, B : Real; P : Kronrod.Pair_Id;
   Opts : Types.Options; Capacity : Natural := Default_Capacity)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand, `Real` to `Real`. `A`, `B`: finite limits in units of x (may be reversed). `P`: the pair, `Gk15` to `Gk61` (from `Ricemath_Quad.Generated_Tables`). `Opts`: the options. `Capacity`: the number of steps kept (50 by default).

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options or a limit that is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** see the program in the Example section.

### Romberg
**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

**Ada call** (in `Ricemath_Quad.Generic_Romberg`):

```ada
function Romberg
  (F : Integrand; A, B : Real; Opts : Types.Options)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand. `A`, `B`: finite limits in units of x. `Opts`: the options.

**Units:** Integrand units times x units. It uses at most 20 levels.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options or a limit that is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** instantiate `Ricemath_Quad.Generic_Romberg` as shown above, then call `Romberg` in the same way as in the Example section.

### Tanh_Sinh
**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

**Ada call** (in `Ricemath_Quad.Generic_Tanh_Sinh`):

```ada
function Tanh_Sinh
  (F : Integrand; A, B : Real; Opts : Types.Options)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand. `A`, `B`: finite limits in units of x. `Opts`: the options. `F` is never called at the ends.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options or a limit that is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** instantiate `Ricemath_Quad.Generic_Tanh_Sinh` as shown above, then call `Tanh_Sinh` in the same way as in the Example section.

### Adaptive_Simpson
**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

**Ada call** (in `Ricemath_Quad.Generic_Adaptive_Simpson`):

```ada
function Adaptive_Simpson
  (F : Integrand; A, B : Real; Opts : Types.Options)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand. `A`, `B`: finite limits in units of x. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options or a limit that is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** instantiate `Ricemath_Quad.Generic_Adaptive_Simpson` as shown above, then call `Adaptive_Simpson` in the same way as in the Example section.

### Qagp
**In plain words:** Adds up the area under a curve when you know the places where the curve is rough, for example a jump or a corner. Give these places as break points.

**Ada call** (in `Ricemath_Quad.Generic_Qags`):

```ada
function Qagp
  (F : Gauss.Integrand; A, B : Real; Points : Real_Vector;
   Opts : Types.Options; Capacity : Natural := Default_Capacity)
   return Types.Outcome;
```

**Inputs:** `F`, `A`, `B`, `Opts` and `Capacity` as for `Qag`. `Points`: the break points, strictly inside the interval, in the order from `A` toward `B`. There must be fewer points than `Capacity`. An empty list calls `Qags`.

**Units:** Integrand units times x units. The points are in units of x.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options, a limit that is not finite, or bad points (reason `points`); `Non_Finite_Value` when `F` returns NaN or infinity.

The test `ada/tests/qagp_tests.adb` replays the reference rows of `qagp.tsv` and calls `Qagp` with invalid input.

## Fixed rules

### Gauss_Legendre
**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

**Ada call** (in `Ricemath_Quad.Generic_Gauss`):

```ada
function Gauss_Legendre
  (F : Integrand; A, B : Real; N : Natural) return Value_Result;
```

**Inputs:** `F`: the integrand. `A`, `B`: finite limits in units of x. `N`: the number of points, one of `Gauss_Legendre_Orders` (1 to 20, 24, 32, 40, 48, 64, 96, 128).

**Units:** Integrand units times x units. The result is a `Value_Result` with one number.

**Result:** See the call above.

**It fails when:** `Invalid_Input` when `N` has no rule or a limit is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** the error case in the Example section.

### Gauss_Kronrod
**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

**Ada call** (in `Ricemath_Quad.Generic_Kronrod`):

```ada
function Gauss_Kronrod
  (F : Gauss.Integrand; A, B : Real; P : Pair_Id)
   return Estimate_Result;
```

**Inputs:** `F`: the integrand. `A`, `B`: finite limits in units of x. `P`: the pair, `Gk15` to `Gk61`.

**Units:** Integrand units times x units. The result is a `Rule_Estimate` with `Result`, `Abserr`, `Resabs`, `Resasc` and `Evaluations`.

**Result:** See the call above.

**It fails when:** `Invalid_Input` when a limit is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** instantiate `Ricemath_Quad.Generic_Kronrod` as shown above, then call `Gauss_Kronrod` in the same way as in the Example section.

## Infinite intervals

### Exp_Sinh
**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

**Ada call** (in `Ricemath_Quad.Generic_Exp_Sinh`):

```ada
function Exp_Sinh
  (F : Integrand; A, B : Real; Opts : Types.Options)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand. `A`, `B`: the limits in units of x; exactly one must be infinite. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options, a NaN limit, or not exactly one infinite limit; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** instantiate `Ricemath_Quad.Generic_Exp_Sinh` as shown above, then call `Exp_Sinh` in the same way as in the Example section.

### Sinh_Sinh
**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

**Ada call** (in `Ricemath_Quad.Generic_Sinh_Sinh`):

```ada
function Sinh_Sinh
  (F : Integrand; Opts : Types.Options) return Types.Outcome;
```

**Inputs:** `F`: the integrand, on the whole real line. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` for bad options; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** instantiate `Ricemath_Quad.Generic_Sinh_Sinh` as shown above, then call `Sinh_Sinh` in the same way as in the Example section.

## Oscillating integrals

The four functions live in `Ricemath_Quad.Generic_Ooura` (`Ooura_Sin`, `Ooura_Cos`; integral from 0 to infinity) and `Ricemath_Quad.Generic_Filon` (`Filon_Sin`, `Filon_Cos`; finite range). Instantiate each with `Real`, `Types` and `Floats`, as shown in the program below. The integrand type of each package is its own `Integrand`.

### Ooura_Sin
**In plain words:** Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`.

**Ada call** (in `Ricemath_Quad.Generic_Ooura`):

```ada
function Ooura_Sin
  (F : Integrand; Omega : Real; Opts : Types.Options) return Types.Outcome;
```

**Inputs:** `F`: the integrand, `Real` to `Real`; it must be finite at every number above 0 and fade away for large `X`. `Omega`: how fast the wave swings, in radians for each unit of x; it must be finite and above 0. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` when `Omega` is not finite or not above 0, or for bad options; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** see the program in the Oscillating integrals section.

### Ooura_Cos
**In plain words:** Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`.

**Ada call** (in `Ricemath_Quad.Generic_Ooura`):

```ada
function Ooura_Cos
  (F : Integrand; Omega : Real; Opts : Types.Options) return Types.Outcome;
```

**Inputs:** `F`: the integrand, `Real` to `Real`; it must be finite at every number above 0 and fade away for large `X`. `Omega`: how fast the wave swings, in radians for each unit of x; it must be finite and above 0. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` when `Omega` is not finite or not above 0, or for bad options; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** see the program in the Oscillating integrals section.

### Filon_Sin
**In plain words:** Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points.

**Ada call** (in `Ricemath_Quad.Generic_Filon`):

```ada
function Filon_Sin
  (F : Integrand; A, B, Omega : Real; Opts : Types.Options)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand, `Real` to `Real`; it must be finite at every number that is tried. `A`, `B`: finite limits in units of x (may be reversed; the result then changes sign). `Omega`: how fast the wave swings, in radians for each unit of x; it must be finite, and 0 is allowed. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` when a limit or `Omega` is not finite, or for bad options; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** see the program in the Oscillating integrals section.

### Filon_Cos
**In plain words:** Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`.

**Ada call** (in `Ricemath_Quad.Generic_Filon`):

```ada
function Filon_Cos
  (F : Integrand; A, B, Omega : Real; Opts : Types.Options)
   return Types.Outcome;
```

**Inputs:** `F`: the integrand, `Real` to `Real`; it must be finite at every number that is tried. `A`, `B`: finite limits in units of x (may be reversed; the result then changes sign). `Omega`: how fast the wave swings, in radians for each unit of x; it must be finite, and 0 is allowed. `Opts`: the options.

**Units:** Integrand units times x units.

**Result:** A `Types.Outcome`.

**It fails when:** `Invalid_Input` when a limit or `Omega` is not finite, or for bad options; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** see the program in the Oscillating integrals section.

The program `ada/examples/oscillating_example.adb` below is run by an AUnit test, which compares its code and its output with this page. It calls the four functions, then shows the error value of `Ooura_Sin` with `Omega` of 0.

<!-- code of ada/examples/oscillating_example.adb -->
```ada
with Ada.Text_IO;
with Ricemath_Quad.Generic_Filon;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Ooura;
with Ricemath_Quad.Long_Float_Types;

procedure Oscillating_Example is
   subtype Real is Long_Float;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Floats is new Ricemath_Quad.Generic_Floats (Real);
   package Ooura is new Ricemath_Quad.Generic_Ooura (Real, Types, Floats);
   package Filon is new Ricemath_Quad.Generic_Filon (Real, Types, Floats);

   function Inverse (X : Real) return Real
   is (1.0 / X);
   function Lorentz (X : Real) return Real
   is (1.0 / (1.0 + X * X));
   function Ramp (X : Real) return Real
   is (X);
   function One (X : Real) return Real
   is (1.0 + 0.0 * X);

   Opts : constant Types.Options := Types.Default_Options;
   S    : constant Types.Outcome :=
     Ooura.Ooura_Sin (Inverse'Access, 1.0, Opts);
   C    : constant Types.Outcome :=
     Ooura.Ooura_Cos (Lorentz'Access, 1.0, Opts);
   FS   : constant Types.Outcome :=
     Filon.Filon_Sin (Ramp'Access, 0.0, 1.0, 10.0, Opts);
   FC   : constant Types.Outcome :=
     Filon.Filon_Cos (One'Access, 0.0, 1.0, 100.0, Opts);
   Bad  : constant Types.Outcome :=
     Ooura.Ooura_Sin (Inverse'Access, 0.0, Opts);
begin
   if S.Ok and then C.Ok and then FS.Ok and then FC.Ok then
      Ada.Text_IO.Put_Line ("ooura_sin: " & Types.Image (S.Value.Value));
      Ada.Text_IO.Put_Line ("ooura_cos: " & Types.Image (C.Value.Value));
      Ada.Text_IO.Put_Line ("filon_sin: " & Types.Image (FS.Value.Value));
      Ada.Text_IO.Put_Line ("filon_cos: " & Types.Image (FC.Value.Value));
   end if;
   if not Bad.Ok then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (Bad.Failure));
   end if;
end Oscillating_Example;
```

<!-- expected output of ada/examples/oscillating_example.adb -->
```text
ooura_sin: 1.5707963267948943
ooura_cos: 0.577863674895461
filon_sin: 0.07846694179875163
filon_cos: -0.005063656411097593
error: invalid input: omega must be finite and above 0
```

## Cauchy principal value

Both functions live in `Ricemath_Quad.Generic_Principal_Value`. Instantiate it with the packages of `Qags`, as shown for `Qag` above, and one instance of `Ricemath_Quad.Generic_Qags`.

### Cauchy_Pv
**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` from `A` to `B`. The pole `C` is inside the range. `F` is the curve without the factor `1 / (x - c)`. It is a native Ada port of `cauchy_pv`.

**Ada call:**

```ada
function Cauchy_Pv
  (F : Gauss.Integrand; A, B, C : Real; Opts : Types.Options;
   Capacity : Natural := Default_Capacity) return Types.Outcome;
```

**Inputs:** `F`: the integrand without the factor `1 / (x - c)`. `A`, `B`: finite limits with `A` below `B`. `C`: the finite pole. If it is outside the range the integral is an ordinary one. `Opts`: the options. `Capacity`: the number of segments of the work area.

**Units:** `A`, `B` and `C` are in units of x. The value and `Abserr` are in units of the integrand times x. `Evaluations` counts calls of `F`; a difference quotient counts two.

**Result:** A `Types.Outcome`. `Value` is a `Types.Integral`; the error estimate includes the rounding-noise level near `C`.

**It fails when:** `Invalid_Input` for bad options, a limit or `C` that is not finite, `A >= B`, `C = A` or `C = B`; `Non_Finite_Value` when `F` returns NaN or infinity.

**Example:** the principal value of `1 / (x - 0.25)` on 0 to 1 is `ln (3)`. After the instantiation, the call is:

```ada
Result : constant Types.Outcome :=
  Cauchy_Pv (One'Access, 0.0, 1.0, 0.25, Types.Default_Options);
```

Here `One` returns `1.0`. The test `ada/tests/principal_value_tests.adb` runs this call and checks that `Value` rounds to the line below.

<!-- expected output of ada/tests/principal_value_tests.adb -->
```text
Cauchy_Pv: 1.098612289 Converged
```

### Cauchy_Pv_Infinite
**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` over the whole line. It is a native Ada port of `cauchy_pv_infinite`.

**Ada call:**

```ada
function Cauchy_Pv_Infinite
  (F : Gauss.Integrand; C : Real; Opts : Types.Options;
   Capacity : Natural := Default_Capacity) return Types.Outcome;
```

**Inputs:** `F`: the integrand without the factor `1 / (x - c)`; `f(x) / x` must fall fast enough. `C`: the finite pole. `Opts`: the options. `Capacity`: as above.

**Units:** As for `Cauchy_Pv`.

**Result:** A `Types.Outcome`, as for `Cauchy_Pv`.

**It fails when:** `Invalid_Input` for bad options or a `C` that is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

## Triangle and tetrahedron

The four functions live in `Ricemath_Quad.Generic_Simplex`. Instantiate it with `Real`, the `Types` and `Floats` packages and the `Gauss` package of `Gauss_Legendre`. `F` gets a `Point` with 2 values (triangle) or 3 values (tetrahedron). `V` is an array `Corners` with one corner per row: 3 by 2 or 4 by 3 values.

### Triangle_Sym2
**In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.

It is a native Ada port of `triangle_sym2`.

**Ada call:**

```ada
function Triangle_Sym2 (F : Integrand; V : Corners) return Gauss.Value_Result;
```

**Inputs:** `F`: the function of the coordinates. `V`: the 3 corners.

**Units:** `V` is in units of x. The value has the units of `F` times area or volume.

**Result:** A `Gauss.Value_Result`. `Value` is the integral.

**It fails when:** `Invalid_Input` when `V` has the wrong shape or a corner is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

### Tetrahedron_Sym2
**In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.

It is a native Ada port of `tetrahedron_sym2`.

**Ada call:**

```ada
function Tetrahedron_Sym2 (F : Integrand; V : Corners) return Gauss.Value_Result;
```

**Inputs:** `F`: the function of the coordinates. `V`: the 4 corners.

**Units:** `V` is in units of x. The value has the units of `F` times area or volume.

**Result:** A `Gauss.Value_Result`. `Value` is the integral.

**It fails when:** `Invalid_Input` when `V` has the wrong shape or a corner is not finite; `Non_Finite_Value` when `F` returns NaN or infinity.

### Triangle_Gauss
**In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.

It is a native Ada port of `triangle_gauss`.

**Ada call:**

```ada
function Triangle_Gauss (F : Integrand; V : Corners; Order : Natural) return Gauss.Value_Result;
```

**Inputs:** `F` and `V` as for `Triangle_Sym2`. `Order`: the number of points in each direction; it is one of `Gauss_Legendre_Orders`.

**Units:** `V` is in units of x. The value has the units of `F` times area or volume.

**Result:** A `Gauss.Value_Result`. `Value` is the integral.

**It fails when:** `Invalid_Input` when `V` has the wrong shape or a corner is not finite, or when `Order` has no table; `Non_Finite_Value` when `F` returns NaN or infinity.

### Tetrahedron_Gauss
**In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.

It is a native Ada port of `tetrahedron_gauss`.

**Ada call:**

```ada
function Tetrahedron_Gauss (F : Integrand; V : Corners; Order : Natural) return Gauss.Value_Result;
```

**Inputs:** `F` and `V` as for `Tetrahedron_Sym2`. `Order`: as for `Triangle_Gauss`.

**Units:** `V` is in units of x. The value has the units of `F` times area or volume.

**Result:** A `Gauss.Value_Result`. `Value` is the integral.

**It fails when:** `Invalid_Input` when `V` has the wrong shape or a corner is not finite, or when `Order` has no table; `Non_Finite_Value` when `F` returns NaN or infinity.

The test `ada/tests/simplex_tests.adb` replays the reference rows of `cubature.tsv` and calls each function with invalid input.

## Measured data

### Trapezoid
**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result;
```

**Inputs:** `Y`: the samples (at least one, all finite). `Dx`: the spacing, finite, in units of x.

**Units:** Sample units times x units.

**Result:** See the call above.

**It fails when:** `Invalid_Input` for no samples, a sample that is not finite, or `Dx` that is not finite.

**Example:** instantiate `Ricemath_Quad.Generic_Sampled` as shown above, then call `Trapezoid` in the same way as in the Example section.

### Trapezoid_X
**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Trapezoid_X (X, Y : Real_Array) return Sample_Result;
```

**Inputs:** `X`: the position of each sample, in units of x. `Y`: the samples. Both must have the same length, at least one, and be finite.

**Units:** Sample units times x units.

**Result:** See the call above.

**It fails when:** `Invalid_Input` for unequal lengths, no samples, or a value that is not finite.

**Example:** instantiate `Ricemath_Quad.Generic_Sampled` as shown above, then call `Trapezoid_X` in the same way as in the Example section.

### Simpson
**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Simpson (Y : Real_Array; Dx : Real) return Sample_Result;
```

**Inputs:** `Y`: the samples (at least one, all finite). `Dx`: the spacing, finite, in units of x.

**Units:** Sample units times x units.

**Result:** See the call above.

**It fails when:** `Invalid_Input` for no samples, a sample that is not finite, or `Dx` that is not finite.

**Example:** instantiate `Ricemath_Quad.Generic_Sampled` as shown above, then call `Simpson` in the same way as in the Example section.

Not in this language: `qags`, `qagi`, `cubature`, `triangle_sym2`, `tetrahedron_sym2`, `triangle_gauss`, `tetrahedron_gauss`.

## Example

The program is `ada/examples/quad_example.adb`. It integrates `x * x` on [0, 3] with `Qag` and `Gk21`, then shows the error value of a function that returns infinity.

<!-- code of ada/examples/quad_example.adb -->
```ada
with Ada.Text_IO;
with Ricemath_Quad.Generated_Tables;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Qag;
with Ricemath_Quad.Long_Float_Types;

procedure Quad_Example is
   subtype Real is Long_Float;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Floats is new Ricemath_Quad.Generic_Floats (Real);
   package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
   package Kronrod is new
     Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
   package Qag is new
     Ricemath_Quad.Generic_Qag (Real, Types, Floats, Gauss, Kronrod);

   function Square (X : Real) return Real
   is (X * X);
   function Broken (X : Real) return Real
   is (Real'Last * (2.0 + abs X));

   Outcome : Types.Outcome;
   Rule    : Gauss.Value_Result;
begin
   Outcome :=
     Qag.Qag
       (Square'Access,
        0.0,
        3.0,
        Ricemath_Quad.Generated_Tables.Gk21,
        Types.Default_Options);
   Ada.Text_IO.Put_Line
     ("qag: "
      & Types.Image (Outcome.Value.Value)
      & " "
      & Ricemath_Quad.Status'Image (Outcome.Value.Result_Status)
      & " evaluations"
      & Natural'Image (Outcome.Value.Evaluations));
   Rule := Gauss.Gauss_Legendre (Broken'Access, 0.0, 1.0, 5);
   if not Rule.Ok then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (Rule.Failure));
   end if;
end Quad_Example;
```

<!-- expected output of ada/examples/quad_example.adb -->
```text
qag: 9.000000000000002 CONVERGED evaluations 21
error: the integrand returned inf at x = 0.04691007703066802
```

An AUnit test runs the program and compares its code and its output with this page.

## Sampled data with uncertainty

The Ada port has all 13 functions of `ricemath_quad::sampled`. It is a translation of the Rust code. A result with a value and an uncertainty is the record `Uncertain_Result`; a failure is `Ok => False` with `Failure`. A function that fills an array has an `out` array and a `Status : out Status_Result`. An array output must have the length that the call needs. On a failure it holds zeros. `I_Start`, `I_End` and `N_Base` count from 0 as in Rust.

### Weights_Trapezoid_X
**In plain words:** Gives the weight of each measured value in the trapezoid area. The area is the sum of weight times value.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
procedure Weights_Trapezoid_X (X : Real_Array; Weights : out Real_Array; Status : out Status_Result);
```

**Inputs:** `X`: positions, at least two, finite, rising strictly. `Weights`: the output, the same length as `X`.

**Result:** `Weights` holds one weight per sample, in x units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Cumulative_Trapezoid_X
**In plain words:** Gives the running trapezoid area at uneven positions.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
procedure Cumulative_Trapezoid_X (X, Y : Real_Array; Running : out Real_Array; Status : out Status_Result);
```

**Inputs:** `X`: positions as above. `Y`: the values, finite, as many as `X`. `Running`: the output, the same length.

**Result:** `Running (first)` is 0. Each next value is the area from the first position. Units: x times y.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Cumulative_Trapezoid
**In plain words:** Gives the running trapezoid area when the values are the same distance apart.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
procedure Cumulative_Trapezoid (Y : Real_Array; Dx : Real; Running : out Real_Array; Status : out Status_Result);
```

**Inputs:** `Y`: the values, at least one, finite. `Dx`: the spacing, finite. `Running`: the output, the same length as `Y`.

**Result:** `Running (first)` is 0. Units: x times y.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Weights_Simpson_X
**In plain words:** Gives the weight of each measured value in Simpson's rule at uneven positions.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
procedure Weights_Simpson_X (X : Real_Array; Weights : out Real_Array; Status : out Status_Result);
```

**Inputs:** `X`: positions as above. `Weights`: the output, the same length as `X`.

**Result:** One weight per sample, in x units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Simpson_X
**In plain words:** Adds up the area at uneven positions with a rule that follows curves.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Simpson_X (X, Y : Real_Array) return Sample_Result;
```

**Inputs:** `X`: positions as above. `Y`: the values, finite, as many as `X`.

**Result:** The area, in x times y units, as a `Sample_Result`.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Cumulative_Simpson_X
**In plain words:** Gives the running area at uneven positions with a rule that follows curves.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
procedure Cumulative_Simpson_X (X, Y : Real_Array; Running : out Real_Array; Status : out Status_Result);
```

**Inputs:** `X` and `Y` as above. `Running`: the output, the same length.

**Result:** `Running (first)` is 0. Units: x times y.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Weights_Between
**In plain words:** Gives the trapezoid weights for the area between two limits.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
procedure Weights_Between (X : Real_Array; A, B : Real; Weights : out Real_Array; Status : out Status_Result);
```

**Inputs:** `X`: positions as above. `A`, `B`: the limits in x units; `X (first) <= A < B <= X (last)`.

**Result:** One weight per sample, in x units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Trapezoid_X_U
**In plain words:** Gives the trapezoid area and its exact uncertainty.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Trapezoid_X_U (X, Y, U_Y : Real_Array) return Uncertain_Result;
```

**Inputs:** `X`, `Y` as above. `U_Y`: the standard uncertainty of each value, finite and not negative, in y units.

**Result:** `Value` and `Uncertainty` in x times y units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Simpson_X_U
**In plain words:** Gives the area from Simpson's rule at uneven positions and its uncertainty.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Simpson_X_U (X, Y, U_Y : Real_Array; Work : in out Real_Array) return Uncertain_Result;
```

**Inputs:** `X`, `Y`, `U_Y` as above. `Work`: a scratch array with the length of `X`.

**Result:** `Value` and `Uncertainty` in x times y units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Integral_U_Cov
**In plain words:** Gives the weighted sum and its uncertainty from a full covariance matrix.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Integral_U_Cov (Weights, Y, Cov : Real_Array) return Uncertain_Result;
```

**Inputs:** `Weights`: one per sample. `Y`: the values. `Cov`: the n by n covariance in y squared, row by row; the diagonal is not negative.

**Result:** `Value` and `Uncertainty` in x times y units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Integral_U_With_Common
**In plain words:** Gives the weighted sum and its uncertainty when all values share one uncertainty as well.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Integral_U_With_Common (Weights, Y, U_Y : Real_Array; U_Common : Real) return Uncertain_Result;
```

**Inputs:** `Weights`, `Y`, `U_Y` as above. `U_Common`: the shared standard uncertainty, finite and not negative.

**Result:** `Value` and `Uncertainty` in x times y units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Trapezoid_XY_U
**In plain words:** Gives the trapezoid area and its uncertainty when positions and values are uncertain.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Trapezoid_XY_U (X, U_X, Y, U_Y : Real_Array) return Uncertain_Result;
```

**Inputs:** `X`, `Y` as above. `U_X`, `U_Y`: the standard uncertainties, finite and not negative.

**Result:** `Value` and `Uncertainty` in x times y units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

### Peak_Area_With_Baseline
**In plain words:** Gives the area of a peak above a straight baseline, with its uncertainty.

**Ada call** (in `Ricemath_Quad.Generic_Sampled`):

```ada
function Peak_Area_With_Baseline (X, Y, U_Y : Real_Array; I_Start, I_End, N_Base : Natural) return Uncertain_Result;
```

**Inputs:** `X`, `Y`, `U_Y` as above. `I_Start`, `I_End`: the first and last sample of the peak, counted from 0. `N_Base`: the samples in each baseline group, at least 1.

**Result:** `Value` and `Uncertainty` in x times y units.

**It fails when:** `Invalid_Input` for a bad list, a wrong length, positions that do not rise, or a negative uncertainty. The reason text names the input. No exception is raised.

An AUnit test replays `tests/data/sampled_cases.tsv` (read in place) with the tolerance 1e-13 of the Rust test, and tests one invalid input. The program `ada/examples/sampled_example.adb` below is run by a second AUnit test, which compares its code and its output with this page.

<!-- code of ada/examples/sampled_example.adb -->
```ada
with Ada.Text_IO;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Sampled;
with Ricemath_Quad.Long_Float_Types;

procedure Sampled_Example is
   subtype Real is Long_Float;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Floats is new Ricemath_Quad.Generic_Floats (Real);
   package Sampled is new Ricemath_Quad.Generic_Sampled (Real, Types, Floats);
   use Sampled;

   Area : constant Uncertain_Result :=
     Trapezoid_X_U ([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1]);
   Bad  : constant Sample_Result :=
     Simpson_X ([0.0, 1.0, 1.0], [1.0, 1.0, 1.0]);
begin
   if Area.Ok then
      Ada.Text_IO.Put_Line
        ("trapezoid_x_u: "
         & Types.Image (Area.Value)
         & " "
         & Types.Image (Area.Uncertainty));
   end if;
   if not Bad.Ok then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (Bad.Failure));
   end if;
end Sampled_Example;
```

<!-- expected output of ada/examples/sampled_example.adb -->
```text
trapezoid_x_u: 7.5 0.18708286933869708
error: invalid input: coordinates must rise strictly
```

## Cubature in Ada

The function lives in `Ricemath_Quad.Generic_Cubature`. Instantiate it with `Real`, the `Types` package and the `Floats` package. `F` gets a `Point` with one value for each dimension.

### Cubature
**In plain words:** Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest.

It is a native Ada port of `cubature`.

**Ada call:**

```ada
function Cubature
  (F : Integrand; Lower : Point; Upper : Point; Opts : Types.Options;
   Capacity : Natural := 200) return Types.Outcome;
```

**Inputs:** `F`: the function of the coordinates. `Lower` and `Upper`: the corners of the box, 2 to 8 values each. A limit can be infinite. `Opts`: the options. `Capacity`: the largest number of boxes.

**Units:** The limits are in units of x. The value has the units of `F` times the volume of the box.

**Result:** A `Types.Outcome`. `Value.Value` is the integral and `Value.Abserr` is the error estimate. The status is `Converged`, `Subdivision_Limit` (the list of boxes is full) or `Evaluation_Limit`. Reversed limits give the negative value.

**It fails when:** `Invalid_Input` for bad options, limits of different length or not 2 to 8, a NaN limit, `Capacity` of 0, or `Max_Evaluations` below one rule application; `Non_Finite_Value` when `F` returns NaN or infinity.

The test `ada/tests/cubature_tests.adb` replays the reference rows `exp_sum` and `peak` of `cubature.tsv` and calls `Cubature` with invalid input.

## Functions that are not in the Ada port

All functions of the C header have an Ada function, except the ones that Ada gives in another way: the error names, the options, the order tables and the version. The script `tools/check_ada_coverage.py` reads the C header and fails when a function is missing from `ada/src` and not in its list of exceptions.

## Release notes

- New: `Triangle_Sym2`, `Tetrahedron_Sym2`, `Triangle_Gauss`, `Tetrahedron_Gauss` and `Qagp`. `Cubature` is new in `Generic_Cubature`.
- Next: the 13 sampled-data functions with uncertainty (`Weights_Trapezoid_X` to `Peak_Area_With_Baseline`).
- 0.1.1: the first Ada release. It has `Qag`, `Romberg`, `Tanh_Sinh`, `Adaptive_Simpson`, `Gauss_Legendre`, `Gauss_Kronrod`, `Exp_Sinh`, `Sinh_Sinh`, `Trapezoid`, `Trapezoid_X` and `Simpson`. `Qags`, `Qagi` and `Qagp` came later.
- Added: `Ooura_Sin`, `Ooura_Cos`, `Filon_Sin` and `Filon_Cos`.

## Tests

Run `tools/gate.sh` from the root of the repository. It builds the crate with warnings as errors, checks the format and the SPARK units, and runs the AUnit tests for `Float` and `Long_Float`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
