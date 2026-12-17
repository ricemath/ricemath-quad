# ricemath-quad, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and it gives you the area and an estimate of its error.

This page is for programs written in GnuCOBOL 3 or later. They call the C library of `ricemath-quad` with `CALL`. The numbers are the same as in the Rust crate. Single precision (`float`) and double precision (`double`) are both there.

## Install

1. Install GnuCOBOL 3 or later. The compiler is `cobc`.
2. Build the C library. In the source folder, run `cargo build --release -p ricemath-quad-capi`. This makes `target/release/libricemath_quad_capi.a` (static) and `target/release/libricemath_quad_capi.so` (shared).
3. Put the folder `cobol/copy` on the copybook path of your build (`cobc -I cobol/copy`). It has two copybooks: `RMQCONST.cpy` (status codes, pair keys and flags as level 78 names) and `RMQSTRUC.cpy` (the structs of the C header).
4. Compile with the static library: `cobc -x -free -fstatic-call -I cobol/copy -o example cobol/examples/example.cob target/release/libricemath_quad_capi.a -ldl -lpthread -lm`. For the shared library, link with `-L target/release -lricemath_quad_capi` and set `LD_LIBRARY_PATH`.

## How to call

- A `double` is `COMP-2` and a `float` is `COMP-1`. Integers have the width of the C type: `BINARY-LONG` (`int32_t`), `BINARY-LONG UNSIGNED` (`uint32_t`) and `BINARY-DOUBLE UNSIGNED` (`size_t`).
- Pass numbers `BY VALUE` where the C function takes them by value. Pass structs, result numbers and arrays `BY REFERENCE`. Pass `NULL` for the last argument (`detail`) when you do not need the error detail.
- The function result is the return code. Use `RETURNING` with a `BINARY-LONG` item.
- A callback is a `PROCEDURE-POINTER` to a COBOL program with the C signature. Write `SET F-PTR TO ENTRY "MY-FUNCTION"` and give the program `PROCEDURE DIVISION USING BY VALUE X BY VALUE CTX RETURNING R`. The `CTX` item is a `POINTER` that you pass through the call; it can address any COBOL group.
- Every function of the library can be called this way. No function is left out.

## Example

```cobol
*> Example of cobol/README.md: three integrals, a sampled rule and one error.
IDENTIFICATION DIVISION.
PROGRAM-ID. RMQ-EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "RMQCONST.cpy".
COPY "RMQSTRUC.cpy".
01 WS-RC                         USAGE BINARY-LONG.
01 WS-LIMIT                      USAGE BINARY-LONG UNSIGNED.
01 WS-A                          USAGE COMP-2.
01 WS-B                          USAGE COMP-2.
01 WS-DX                         USAGE COMP-2.
01 WS-VALUE                      USAGE COMP-2.
01 WS-NSIZE                      USAGE BINARY-DOUBLE UNSIGNED.
01 WS-INF-BITS                   USAGE BINARY-DOUBLE UNSIGNED
                                 VALUE 9218868437227405312.
01 WS-INF REDEFINES WS-INF-BITS  USAGE COMP-2.
01 WS-Y-TABLE.
   05 WS-Y                       USAGE COMP-2 OCCURS 5 TIMES.
01 WS-I                          PIC 9 COMP-5.
01 WS-SHOWN                      PIC 9.9(9).
01 WS-SHOWN-BIG                  PIC 99.9(9).
01 WS-COUNT                      PIC Z(3)9.
01 WS-POSITION                   PIC S9(4) COMP-5.
01 WS-CODE-ED                    PIC Z(8)9.
01 WS-POS-ED                     PIC Z(3)9.
01 WS-QUOTIENT                   PIC S9(9) COMP-5.
01 WS-TEXT                       PIC X(160).
01 WS-NAME                       PIC X(40).
01 F-PTR                         USAGE PROCEDURE-POINTER.
01 NULL-PTR                      USAGE POINTER VALUE NULL.
01 STR-PTR                       USAGE POINTER.
LINKAGE SECTION.
01 C-STRING                      PIC X(160).

PROCEDURE DIVISION.
MAIN-PARA.
    SET F-PTR TO ENTRY "RMQ-EX-F"
    CALL "rm_quad_options_default" USING BY REFERENCE RMQ-OPTIONS
        RETURNING WS-RC
    IF WS-RC NOT = RMQ-OK
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    MOVE 50 TO WS-LIMIT
    MOVE ZERO TO WS-A
    MOVE 1 TO WS-B
    CALL "rm_quad_qags" USING BY VALUE F-PTR BY VALUE NULL-PTR
        BY VALUE WS-A BY VALUE WS-B BY VALUE WS-LIMIT
        BY REFERENCE RMQ-OPTIONS BY REFERENCE RMQ-INTEGRAL
        BY VALUE NULL-PTR RETURNING WS-RC
    PERFORM SHOW-INTEGRAL
    DISPLAY "qags: " WS-SHOWN " evaluations "
        FUNCTION TRIM(WS-COUNT) " " FUNCTION TRIM(WS-NAME)

    MOVE WS-INF TO WS-B
    CALL "rm_quad_qagi" USING BY VALUE F-PTR BY VALUE NULL-PTR
        BY VALUE WS-A BY VALUE WS-B BY VALUE WS-LIMIT
        BY REFERENCE RMQ-OPTIONS BY REFERENCE RMQ-INTEGRAL
        BY VALUE NULL-PTR RETURNING WS-RC
    PERFORM SHOW-INTEGRAL
    DISPLAY "qagi: " WS-SHOWN " evaluations "
        FUNCTION TRIM(WS-COUNT) " " FUNCTION TRIM(WS-NAME)

    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5
        COMPUTE WS-Y(WS-I) = WS-I * WS-I
    END-PERFORM
    MOVE 5 TO WS-NSIZE
    MOVE 1 TO WS-DX
    CALL "rm_quad_simpson" USING BY REFERENCE WS-Y(1)
        BY VALUE WS-NSIZE BY VALUE WS-DX BY REFERENCE WS-VALUE
        BY VALUE NULL-PTR RETURNING WS-RC
    COMPUTE WS-SHOWN-BIG ROUNDED = WS-VALUE
    DISPLAY "simpson: " WS-SHOWN-BIG

*> A limit that is not 50, 200 or 1000 gives a code, not a stop.
    MOVE 51 TO WS-LIMIT
    MOVE ZERO TO WS-B
    MOVE 1 TO WS-B
    CALL "rm_quad_qags" USING BY VALUE F-PTR BY VALUE NULL-PTR
        BY VALUE WS-A BY VALUE WS-B BY VALUE WS-LIMIT
        BY REFERENCE RMQ-OPTIONS BY REFERENCE RMQ-INTEGRAL
        BY REFERENCE RMQ-ERROR-DETAIL RETURNING WS-RC
    CALL "rm_quad_error_kind_name" USING BY VALUE WS-RC
        RETURNING STR-PTR
    PERFORM CUT-STRING
    DIVIDE WS-RC BY 256 GIVING WS-QUOTIENT
    COMPUTE WS-POSITION = WS-QUOTIENT - 1
    MOVE WS-RC TO WS-CODE-ED
    MOVE WS-POSITION TO WS-POS-ED
    DISPLAY "error: " FUNCTION TRIM(WS-CODE-ED) " "
        FUNCTION TRIM(WS-TEXT) " position " FUNCTION TRIM(WS-POS-ED)
    MOVE SPACES TO WS-TEXT
    UNSTRING RMQ-DETAIL-FIELD DELIMITED BY X"00" INTO WS-NAME
    UNSTRING RMQ-DETAIL-REASON DELIMITED BY X"00" INTO WS-TEXT
    DISPLAY "detail: " FUNCTION TRIM(WS-NAME) ": "
        FUNCTION TRIM(WS-TEXT)
    STOP RUN.

SHOW-INTEGRAL.
    COMPUTE WS-SHOWN ROUNDED = RMQ-INT-VALUE
    MOVE RMQ-INT-EVALUATIONS TO WS-COUNT
    CALL "rm_quad_status_name" USING BY VALUE RMQ-INT-STATUS
        RETURNING STR-PTR
    PERFORM CUT-STRING
    MOVE WS-TEXT TO WS-NAME.

*> Copy the C string at STR-PTR (static, ends with a NUL byte) into WS-TEXT.
CUT-STRING.
    SET ADDRESS OF C-STRING TO STR-PTR
    MOVE SPACES TO WS-TEXT
    UNSTRING C-STRING DELIMITED BY X"00" INTO WS-TEXT.
END PROGRAM RMQ-EXAMPLE.

*> The integrand 1 / (1 + x x) as a callback: double f(double x, void *ctx).
IDENTIFICATION DIVISION.
PROGRAM-ID. RMQ-EX-F.
DATA DIVISION.
LINKAGE SECTION.
01 L-X                           USAGE COMP-2.
01 L-CTX                         USAGE POINTER.
01 L-R                           USAGE COMP-2.
PROCEDURE DIVISION USING BY VALUE L-X BY VALUE L-CTX RETURNING L-R.
    COMPUTE L-R = 1 / (1 + L-X * L-X)
    GOBACK.
END PROGRAM RMQ-EX-F.
```

It prints:

<!-- expected output of cobol/examples/example.cob -->
```text
qags: 0.785398163 evaluations 21 converged
qagi: 1.570796327 evaluations 45 converged
simpson: 41.333333333
error: 1283 invalid_input position 4
detail: limit: limit must be 50, 200 or 1000
```

## How to read an error

Each function returns `0` when it worked. Any other number is an error code. The code is the kind plus 256 times the position of the bad argument plus one. The kind is the low byte: 2 for a value that is not finite, 3 for input that is not valid, 5 for a null pointer, 6 for an internal fault and 7 for an unknown error. The program does not stop: you get the code and the output is not changed.

- `rm_quad_error_kind` gives the kind of a code and `rm_quad_error_kind_name` gives its name.
- Pass the group `RMQ-ERROR-DETAIL` as the last argument to get the name of the argument and a reason in words. All fields are zero after a good call.
- In the result `RMQ-INTEGRAL`, the field `RMQ-INT-STATUS` says how the work ended: 0 converged, 1 subdivision limit, 2 roundoff, 3 bad integrand, 4 no convergence, 5 divergent, 6 evaluation limit and 7 unknown. `rm_quad_status_name` gives the name. A status other than 0 still holds the best value found.

## Functions

Each function is a `CALL` of the name shown. The settings group is `RMQ-OPTIONS`; `rm_quad_options_default` fills it with the default tolerances.

### adaptive_simpson
**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_adaptive_simpson"`; for single precision `CALL "rm_quad_adaptive_simpson_f32"`.

### exp_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.  
**Inputs:**
- `f`: the function to add up. It must stay finite far out.
- `a`, `b`: the two ends. Exactly one must be infinite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_exp_sinh"`; for single precision `CALL "rm_quad_exp_sinh_f32"`.

### gauss_kronrod
**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `pair`: the rule size, `Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51` or `Gk61`.

**Result:** A `RuleEstimate` with the value, an error estimate, and two more sums that QUADPACK names `resabs` and `resasc`.  
**It fails when:** A limit is not finite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_gauss_kronrod"`; for single precision `CALL "rm_quad_gauss_kronrod_f32"`.

### gauss_legendre
**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `n`: the number of points. It must be 1 to 20, or 24, 32, 40, 48, 64, 96 or 128. The list is `GAUSS_LEGENDRE_ORDERS`.

**Result:** The value of the integral as one number.  
**It fails when:** `n` is not in the list, a limit is not finite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_gauss_legendre"`; for single precision `CALL "rm_quad_gauss_legendre_f32"`.

### qag
**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.  
**Inputs:**
- `f`: the function to add up. It takes one number and returns one number.
- `a`, `b`: the two ends of the interval, in the units of the input of `f`. Each must be a finite number. You can give them in reverse order.
- `pair`: the rule size (`Gk15` to `Gk61`). A bigger rule uses more points in each step.
- `options`: the accuracy you want. See `Options`.
- `work`: a workspace that you own. It holds the steps. Its size `N` is fixed when you build it.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_qag"`; for single precision `CALL "rm_quad_qag_f32"`.

### qagi
**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends. At least one must be infinite. They must differ and must not be NaN.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, the limits are equal, both limits are finite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_qagi"`; for single precision `CALL "rm_quad_qagi_f32"`.

### qags
**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite. You can give them in reverse order.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_qags"`; for single precision `CALL "rm_quad_qags_f32"`.

### romberg
**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`. It uses at most 20 levels.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_romberg"`; for single precision `CALL "rm_quad_romberg_f32"`.

### simpson
**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values. It must be finite.

**Result:** The area as one number. When the number of intervals is even and at least 4, it uses Simpson's rule. For other counts it uses the rule that the code documents.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.

**COBOL:** `CALL "rm_quad_simpson"`; for single precision `CALL "rm_quad_simpson_f32"`.

### sinh_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.  
**Inputs:**
- `f`: the function to add up. It must be finite at every number that is tried, also at zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_sinh_sinh"`; for single precision `CALL "rm_quad_sinh_sinh_f32"`.

### tanh_sinh
**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** `CALL "rm_quad_tanh_sinh"`; for single precision `CALL "rm_quad_tanh_sinh_f32"`.

### trapezoid
**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values, in the units of the horizontal axis. It must be finite.

**Result:** The area as one number.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.

**COBOL:** `CALL "rm_quad_trapezoid"`; for single precision `CALL "rm_quad_trapezoid_f32"`.

### trapezoid_x
**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.  
**Inputs:**
- `x`: the position of each value. It must be finite. The order is used as given.
- `y`: the measured values. There must be as many as in `x`, and at least one. Each must be finite.

**Result:** The area as one number.  
**It fails when:** A list is empty, the two lists have different lengths, or a value is not finite.

**COBOL:** `CALL "rm_quad_trapezoid_x"`; for single precision `CALL "rm_quad_trapezoid_x_f32"`.

## Release notes

- 0.1.1: the COBOL binding. Copybooks for the constants and structs of the C header, an example, and tests that compare the results with the reference cases of the library.

## Source

The source folder is https://github.com/ricemath/ricemath-quad/tree/main/cobol .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
