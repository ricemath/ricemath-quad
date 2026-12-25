# ricemath-quad, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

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
- A function that takes a callback (`rm_quad_fn` or `rm_quad_fn_f32`) cannot be called from COBOL. The C callback gets its `double` or `float` argument in a floating point register and returns its result in one. GnuCOBOL cannot read or write these in a called program, so a `PROCEDURE-POINTER` to a COBOL program does not work and the process can stop with a fault. Scalar `double` and `float` arguments BY VALUE also do not arrive: GnuCOBOL passes them in integer registers. So `rm_quad_trapezoid` and `rm_quad_simpson` (each also with `_f32`) cannot be called either. The functions with a callback that cannot be called are `rm_quad_qag`, `rm_quad_qags`, `rm_quad_qagp`, `rm_quad_qagi`, `rm_quad_tanh_sinh`, `rm_quad_exp_sinh`, `rm_quad_sinh_sinh`, `rm_quad_romberg`, `rm_quad_adaptive_simpson`, `rm_quad_gauss_kronrod`, `rm_quad_gauss_legendre`, `rm_quad_cauchy_pv` and `rm_quad_cauchy_pv_infinite`, each also with the `_f32` name. A C or Rust program can supply the callback and the COBOL program can call it.
- All other functions can be called: `rm_quad_trapezoid_x`, `rm_quad_simpson_x`, the weight and running-integral functions that take no number BY VALUE (`rm_quad_weights_trapezoid_x`, `rm_quad_weights_simpson_x`, `rm_quad_cumulative_trapezoid_x`, `rm_quad_cumulative_simpson_x`), the forms with an uncertainty (`rm_quad_trapezoid_x_u`, `rm_quad_simpson_x_u`, `rm_quad_integral_u_cov`, `rm_quad_trapezoid_xy_u`, `rm_quad_peak_area_with_baseline`), each also with `_f32`, and `rm_quad_epsilon_limit`, the option functions and the lookup functions `rm_quad_pair_points`, `rm_quad_gauss_legendre_order`, `rm_quad_gauss_legendre_order_count`, `rm_quad_code_name`, `rm_quad_error_kind`, `rm_quad_error_kind_name`, `rm_quad_status_name` and `rm_quad_version`.
- The functions `rm_quad_weights_between`, `rm_quad_cumulative_trapezoid`, `rm_quad_integral_u_with_common` and `rm_quad_qagp` (each also with `_f32`) cannot be called, for the reasons above. Their sections say so.
- The groups `RMQ-UNCERTAIN` and `RMQ-UNCERTAIN-F32` in `RMQSTRUC.cpy` hold a value and its standard deviation.

## Example

```cobol
*> Example of cobol/README.md: one sampled rule, a limit and one error.
IDENTIFICATION DIVISION.
PROGRAM-ID. RMQ-EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "RMQCONST.cpy".
COPY "RMQSTRUC.cpy".
01 WS-RC                         USAGE BINARY-LONG.
01 WS-X-TABLE.
   05 WS-X                       USAGE COMP-2 OCCURS 5 TIMES.
01 WS-VALUE                      USAGE COMP-2.
01 WS-NSIZE                      USAGE BINARY-DOUBLE UNSIGNED.
01 WS-Y-TABLE.
   05 WS-Y                       USAGE COMP-2 OCCURS 5 TIMES.
01 WS-TERM-TABLE.
   05 WS-TERM                    USAGE COMP-2 OCCURS 8 TIMES.
01 WS-I                          PIC 9 COMP-5.
01 WS-SUM                        USAGE COMP-2.
01 WS-SHOWN                      PIC 99.9(9).
01 WS-POSITION                   PIC S9(4) COMP-5.
01 WS-CODE-ED                    PIC Z(8)9.
01 WS-POS-ED                     PIC Z(3)9.
01 WS-QUOTIENT                   PIC S9(9) COMP-5.
01 WS-TEXT                       PIC X(160).
01 WS-NAME                       PIC X(40).
01 NULL-PTR                      USAGE POINTER VALUE NULL.
01 STR-PTR                       USAGE POINTER.
LINKAGE SECTION.
01 C-STRING                      PIC X(160).

PROCEDURE DIVISION.
MAIN-PARA.
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5
        COMPUTE WS-X(WS-I) = WS-I - 1
        COMPUTE WS-Y(WS-I) = WS-I * WS-I
    END-PERFORM
    MOVE 5 TO WS-NSIZE
    CALL "rm_quad_trapezoid_x" USING BY REFERENCE WS-X(1)
        BY REFERENCE WS-Y(1) BY VALUE WS-NSIZE
        BY REFERENCE WS-VALUE BY VALUE NULL-PTR RETURNING WS-RC
    COMPUTE WS-SHOWN ROUNDED = WS-VALUE
    DISPLAY "trapezoid_x: " WS-SHOWN

*> Partial sums of 1/2 + 1/4 + ... have the limit 1.
    MOVE ZERO TO WS-SUM
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 8
        COMPUTE WS-SUM = WS-SUM + 0.5 ** WS-I
        MOVE WS-SUM TO WS-TERM(WS-I)
    END-PERFORM
    MOVE 8 TO WS-NSIZE
    CALL "rm_quad_epsilon_limit" USING BY REFERENCE WS-TERM(1)
        BY VALUE WS-NSIZE BY REFERENCE RMQ-EXTRAPOLATION
        BY VALUE NULL-PTR RETURNING WS-RC
    COMPUTE WS-SHOWN ROUNDED = RMQ-EXT-VALUE
    DISPLAY "limit: " WS-SHOWN

*> An empty list of terms gives a code, not a stop.
    MOVE ZERO TO WS-NSIZE
    CALL "rm_quad_epsilon_limit" USING BY REFERENCE WS-TERM(1)
        BY VALUE WS-NSIZE BY REFERENCE RMQ-EXTRAPOLATION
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

*> Copy the C string at STR-PTR (static, ends with a NUL byte) into WS-TEXT.
CUT-STRING.
    SET ADDRESS OF C-STRING TO STR-PTR
    MOVE SPACES TO WS-TEXT
    UNSTRING C-STRING DELIMITED BY X"00" INTO WS-TEXT.
END PROGRAM RMQ-EXAMPLE.
```

It prints:

<!-- expected output of cobol/examples/example.cob -->
```text
trapezoid_x: 42.000000000
limit: 01.000000000
error: 515 invalid_input position 1
detail: n: at least one term is required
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

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### exp_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.  
**Inputs:**
- `f`: the function to add up. It must stay finite far out.
- `a`, `b`: the two ends. Exactly one must be infinite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### gauss_kronrod
**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `pair`: the rule size, `Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51` or `Gk61`.

**Result:** A `RuleEstimate` with the value, an error estimate, and two more sums that QUADPACK names `resabs` and `resasc`.  
**It fails when:** A limit is not finite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### gauss_legendre
**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `n`: the number of points. It must be 1 to 20, or 24, 32, 40, 48, 64, 96 or 128. The list is `GAUSS_LEGENDRE_ORDERS`.

**Result:** The value of the integral as one number.  
**It fails when:** `n` is not in the list, a limit is not finite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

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

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### qagi
**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends. At least one must be infinite. They must differ and must not be NaN.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN, the limits are equal, both limits are finite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### cauchy_pv
**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on `a` to `b`. The pole `c` is inside the range. `f` is the curve without the factor `1 / (x - c)`.  
**Inputs:** `f`, `a`, `b`, the pole `c`, `options` and `work`. The result is in units of `f` times units of `x`.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, an end or `c` is not finite, `a >= b`, `c` is `a` or `b`, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name. Reason: GnuCOBOL cannot supply the callback. The C name is `rm_quad_cauchy_pv`.

### cauchy_pv_infinite
**In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on the whole line.  
**Inputs:** `f`, the pole `c`, `options` and `work`.

**Result:** An `Integral`, as for `cauchy_pv`.  
**It fails when:** As for `cauchy_pv`.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name. The C name is `rm_quad_cauchy_pv_infinite`.

### qags
**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite. You can give them in reverse order.
- `options`: the accuracy you want.
- `work`: a workspace that you own.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### romberg
**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.  
**Inputs:**
- `f`: the function to add up. It must return a finite value at both ends.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`. It uses at most 20 levels.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### simpson
**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values. It must be finite.

**Result:** The area as one number. When the number of intervals is even and at least 4, it uses Simpson's rule. For other counts it uses the rule that the code documents.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.

**COBOL:** Cannot be called from COBOL: it takes a number BY VALUE (see How to call). The same holds for the single precision name.

### sinh_sinh
**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.  
**Inputs:**
- `f`: the function to add up. It must be finite at every number that is tried, also at zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### ooura_sin
**In plain words:** Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number above zero, and it must fade away for large `x`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite and above zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** `omega` is not finite or not above zero, an option is not valid, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### ooura_cos
**In plain words:** Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number above zero, and it must fade away for large `x`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite and above zero.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** `omega` is not finite or not above zero, an option is not valid, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### filon_sin
**In plain words:** Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number that is tried.
- `a`, `b`: the ends of the range. They must be finite. If `a` is above `b`, the result is the negative of the area from `b` to `a`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite. Zero is allowed.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** a limit or `omega` is not finite, an option is not valid, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### filon_cos
**In plain words:** Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`.  
**Inputs:**
- `f`: the function that multiplies the wave. It must be finite at every number that is tried.
- `a`, `b`: the ends of the range. They must be finite. If `a` is above `b`, the result is the negative of the area from `b` to `a`.
- `omega`: how fast the wave swings, in radians for each unit of `x`. It must be finite. Zero is allowed.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** a limit or `omega` is not finite, an option is not valid, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### tanh_sinh
**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.  
**Inputs:**
- `f`: the function to add up.
- `a`, `b`: the two ends of the interval. Each must be finite.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### cubature
**In plain words:** Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest.  
**Inputs:**
- `f`: the function. It takes the point as a slice and must be finite at every point that is tried.
- `lower`, `upper`: the corners of the box. A limit may be infinite; the range is then mapped to a finite one.
- `options`: the accuracy you want.
- `boxes`: memory for the list of boxes. It gives the largest number of boxes.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** the lengths of `lower` and `upper` differ or are not 2 to 8, a limit is NaN, `boxes` is empty, an option is not valid, or `f` returns NaN or infinity. A full `boxes` or the evaluation limit gives the best value with a `Status` other than `Converged`.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### triangle_sym2
**In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 3 corners, each as `[x, y]`.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### tetrahedron_sym2
**In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 4 corners, each as `[x, y, z]`.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### triangle_gauss
**In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 3 corners, each as `[x, y]`.
- `order`: the number of points in each direction. It must be an order that [gauss_legendre](#gauss_legendre) has.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, `order` has no table, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### tetrahedron_gauss
**In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.  
**Inputs:**
- `f`: the function of the coordinates.
- `v`: the 4 corners, each as `[x, y, z]`.
- `order`: the number of points in each direction. It must be an order that [gauss_legendre](#gauss_legendre) has.

**Result:** The value of the integral, in the units of `f` times area or volume.  
**It fails when:** a corner is not finite, `order` has no table, or `f` returns NaN or infinity.  

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

### trapezoid
**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.  
**Inputs:**
- `y`: the measured values. There must be at least one. Each must be finite.
- `dx`: the distance between two values, in the units of the horizontal axis. It must be finite.

**Result:** The area as one number.  
**It fails when:** `y` is empty, a value is not finite, or `dx` is not finite.

**COBOL:** Cannot be called from COBOL: it takes a number BY VALUE (see How to call). The same holds for the single precision name.

### trapezoid_x
**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.  
**Inputs:**
- `x`: the position of each value. It must be finite. The order is used as given.
- `y`: the measured values. There must be as many as in `x`, and at least one. Each must be finite.

**Result:** The area as one number.  
**It fails when:** A list is empty, the two lists have different lengths, or a value is not finite.

**COBOL:** `CALL "rm_quad_trapezoid_x"`; for single precision `CALL "rm_quad_trapezoid_x_f32"`.

### simpson_x
**In plain words:** Adds up the area under a line of measured values with parabola panels when the distance between values changes. Use it when the data is smooth and each reading has its own time.  
**Inputs:**
- `x`: the position of each value. It must be finite and rise.
- `y`: the measured values. There must be as many as in `x`. Each must be finite.

**Result:** The area as one number.  
**It fails when:** A list is empty, the two lists differ in length, `x` does not rise, or a value is not finite.

**COBOL:** `CALL "rm_quad_simpson_x"`; for single precision `CALL "rm_quad_simpson_x_f32"`. The test program `cobol/tests/rmq-sampled.cob` calls it.

### weights_trapezoid_x
**In plain words:** Gives the weight of each value in the trapezoid sum. Multiply each weight by its `y` and add to get the area.  
**Inputs:**
- `x`: the position of each value. It must be finite and rise.
- `n`: the number of values.
- `buf`: a table with room for `n` numbers.

**Result:** `n` weights in `buf`.  
**It fails when:** `x` is empty, does not rise, or is not finite.

**COBOL:** `CALL "rm_quad_weights_trapezoid_x"`. The result goes into a table of `COMP-2` items with one item for each sample; for single precision use `COMP-1` items and the name with `_f32`.

### weights_simpson_x
**In plain words:** Gives the weight of each value in the Simpson sum. Multiply each weight by its `y` and add to get the area.  
**Inputs:**
- `x`: the position of each value. It must be finite and rise.
- `n`: the number of values.
- `buf`: a table with room for `n` numbers.

**Result:** `n` weights in `buf`.  
**It fails when:** `x` is empty, does not rise, or is not finite.

**COBOL:** `CALL "rm_quad_weights_simpson_x"`. The result goes into a table of `COMP-2` items with one item for each sample; for single precision use `COMP-1` items and the name with `_f32`.

### weights_between
**In plain words:** Gives the weights for the area between two limits `a` and `b`. Values outside the limits get weight zero.  
**Inputs:**
- `x`: the position of each value.
- `a` and `b`: the limits, in the units of `x`.
- `buf`: a table with room for `n` numbers.

**Result:** `n` weights in `buf`.  
**It fails when:** `x` does not rise, a limit is not finite, or a value is not finite.

**COBOL:** Cannot be called from COBOL: it takes a number BY VALUE (see How to call). The same holds for the single precision name.

### cumulative_trapezoid_x
**In plain words:** Gives the running area under a line of measured values when the distance between values changes. Use it for the total so far at each reading.  
**Inputs:**
- `x`: the position of each value. It must be finite and rise.
- `y`: the measured values, as many as in `x`.
- `n`: the number of values.
- `buf`: a table with room for `n` numbers.

**Result:** `n` running areas in `buf`. The first is zero and the last is the result of `trapezoid_x`.  
**It fails when:** `x` is empty, not rising, or not finite; or a value is not finite.

**COBOL:** `CALL "rm_quad_cumulative_trapezoid_x"`. The result goes into a table of `COMP-2` items with one item for each sample; for single precision use `COMP-1` items and the name with `_f32`.

### cumulative_simpson_x
**In plain words:** Gives the running area under a line of measured values with parabola panels.  
**Inputs:**
- `x`: the position of each value. It must be finite and rise.
- `y`: the measured values, as many as in `x`.
- `n`: the number of values.
- `buf`: a table with room for `n` numbers.

**Result:** `n` running areas in `buf`. The first is zero.  
**It fails when:** `x` is empty, not rising, or not finite; or a value is not finite.

**COBOL:** `CALL "rm_quad_cumulative_simpson_x"`. The result goes into a table of `COMP-2` items with one item for each sample; for single precision use `COMP-1` items and the name with `_f32`.

### cumulative_trapezoid
**In plain words:** Gives the running area under a line of measured values that are the same distance apart.  
**Inputs:**
- `y`: the measured values.
- `dx`: the distance between two values.
- `buf`: a table with room for `n` numbers.

**Result:** `n` running areas in `buf`.  
**It fails when:** `y` is empty, or a value or `dx` is not finite.

**COBOL:** Cannot be called from COBOL: it takes a number BY VALUE (see How to call). The same holds for the single precision name.

### trapezoid_x_u
**In plain words:** Adds up the area under measured values with the trapezoid rule, and gives the uncertainty of the area when each value has a standard deviation.  
**Inputs:**
- `x`: the position of each value. It is taken as exact.
- `y`: the measured values.
- `u_y`: the standard deviation of each value. It must not be negative.
- `n`: the number of values.

**Result:** The area and its standard deviation.  
**It fails when:** A list is empty, the lists differ in length, `x` does not rise, or a number is not finite or an uncertainty is negative.

**COBOL:** `CALL "rm_quad_trapezoid_x_u"`. The result goes into the group `RMQ-UNCERTAIN` (`RMQ-UNC-VALUE`, `RMQ-UNC-UNCERTAINTY`); for single precision use `RMQ-UNCERTAIN-F32` and the name with `_f32`.

### simpson_x_u
**In plain words:** Adds up the area under measured values with parabola panels, and gives the uncertainty of the area when each value has a standard deviation.  
**Inputs:**
- `x`: the position of each value. It is taken as exact.
- `y`: the measured values.
- `u_y`: the standard deviation of each value.
- `n`: the number of values.
- `work`: a table with room for `n` numbers, used inside the call.

**Result:** The area and its standard deviation.  
**It fails when:** A list is empty, the lists differ in length, `x` does not rise, or a number is not finite or an uncertainty is negative.

**COBOL:** `CALL "rm_quad_simpson_x_u"`. The result goes into the group `RMQ-UNCERTAIN` (`RMQ-UNC-VALUE`, `RMQ-UNC-UNCERTAINTY`); for single precision use `RMQ-UNCERTAIN-F32` and the name with `_f32`.

### integral_u_cov
**In plain words:** Adds up weighted values and gives the uncertainty from the full covariance matrix of the values.  
**Inputs:**
- `weights`: the weight of each value.
- `y`: the values.
- `cov`: the covariance matrix, `n` times `n` numbers, row by row.
- `n`: the number of values.

**Result:** The sum and its standard deviation.  
**It fails when:** A list is empty, a number is not finite, or the matrix is not a valid covariance matrix.

**COBOL:** `CALL "rm_quad_integral_u_cov"`. The result goes into the group `RMQ-UNCERTAIN` (`RMQ-UNC-VALUE`, `RMQ-UNC-UNCERTAINTY`); for single precision use `RMQ-UNCERTAIN-F32` and the name with `_f32`.

### integral_u_with_common
**In plain words:** Adds up weighted values when each value has its own standard deviation and all values share one more standard deviation.  
**Inputs:**
- `weights`: the weight of each value.
- `y`: the values.
- `u_y`: the own standard deviation of each value.
- `u_common`: the shared standard deviation.

**Result:** The sum and its standard deviation.  
**It fails when:** A list is empty, a number is not finite, or an uncertainty is negative.

**COBOL:** Cannot be called from COBOL: it takes a number BY VALUE (see How to call). The same holds for the single precision name.

### trapezoid_xy_u
**In plain words:** Adds up the area under measured values with the trapezoid rule when both the positions and the values have a standard deviation.  
**Inputs:**
- `x`: the position of each value.
- `u_x`: the standard deviation of each position.
- `y`: the measured values.
- `u_y`: the standard deviation of each value.
- `n`: the number of values.

**Result:** The area and its standard deviation.  
**It fails when:** A list is empty, the lists differ in length, `x` does not rise, or a number is not finite or an uncertainty is negative.

**COBOL:** `CALL "rm_quad_trapezoid_xy_u"`. The result goes into the group `RMQ-UNCERTAIN` (`RMQ-UNC-VALUE`, `RMQ-UNC-UNCERTAINTY`); for single precision use `RMQ-UNCERTAIN-F32` and the name with `_f32`.

### peak_area_with_baseline
**In plain words:** Gives the area of a peak above a straight baseline taken from the values next to the peak, with its uncertainty.  
**Inputs:**
- `x`, `y`, `u_y`: positions, values and standard deviations.
- `n`: the number of values.
- `i_start`: the index of the first peak value, counted from 0.
- `i_end`: the index after the last peak value.
- `n_base`: the number of values on each side used for the baseline.

**Result:** The peak area and its standard deviation.  
**It fails when:** `i_start` is not below `i_end`, an index is out of range, `n_base` is zero or too large, or a number is not finite.

**COBOL:** `CALL "rm_quad_peak_area_with_baseline"`; the three index arguments are `BINARY-DOUBLE UNSIGNED` items BY VALUE. The result goes into the group `RMQ-UNCERTAIN` (`RMQ-UNC-VALUE`, `RMQ-UNC-UNCERTAINTY`); for single precision use `RMQ-UNCERTAIN-F32` and the name with `_f32`.

### qagp
**In plain words:** Adds up the area under a curve when you know points inside the interval where the curve is rough.  
**Inputs:**
- `f`: the function.
- `a` and `b`: the limits.
- `points`: the rough points.
- `options`: the accuracy you want.

**Result:** An `Integral` with the value, an error estimate, the number of calls of `f`, and a `Status`.  
**It fails when:** A limit is not finite, a point is outside the limits, an option is not valid, or `f` returns NaN or infinity.

**COBOL:** Cannot be called from COBOL: it takes a callback (see How to call). The same holds for the single precision name.

## Release notes

- 0.1.1: the COBOL binding. Copybooks for the constants and structs of the C header, an example, and tests that compare the results with the reference cases of the library.

## Source

The source folder is https://github.com/ricemath/ricemath-quad/tree/main/cobol .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
