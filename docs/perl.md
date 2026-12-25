# Math::RiceMath::Quad, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

The Perl module `Math::RiceMath::Quad` calls the C library of `ricemath-quad`. It gives the same numbers as the Rust crate. It works with `f64` and with single precision (`f32`). The module adds no numerical code of its own.

## Install

Install the module from CPAN with `cpanm Math::RiceMath::Quad`. See [Math::RiceMath::Quad on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Quad).

```sh
cpanm Math::RiceMath::Quad
```

The module needs the shared C library `libricemath_quad_capi`. Get a prebuilt copy from the [ricemath-quad releases page](https://github.com/ricemath/ricemath-quad/releases). Then set `RICEMATH_QUAD_LIB` to its absolute path. You can also install the library in a system folder, such as `/usr/local/lib`, and update the linker cache.

To install the module from a checkout of this repository instead, follow the steps below.

First build the shared C library. This step needs Rust:

```sh
git clone https://github.com/ricemath/ricemath-quad.git
cd ricemath-quad
cargo build --release -p ricemath-quad-capi
```

Then run a script with the module on the Perl include path:

```sh
perl -Iperl/lib perl/examples/example.pl
```

- **Perl version:** Perl 5.20 or newer.
- **Modules:** `FFI::Platypus` 2.00 or newer (the only run-time need). `Test2::V0` for the tests.
- **Platforms:** Linux (`libricemath_quad_capi.so`) and macOS (`libricemath_quad_capi.dylib`).
- **Library path:** the loader looks for `target/release/libricemath_quad_capi.so` in this checkout. It loads the library on the first call. To use another path, set the environment variable `RICEMATH_QUAD_LIB` to the absolute path of the shared library.
- **Install into Perl:** `cd perl`, then `perl Makefile.PL`, `make` and `make install`. This does not build or copy the shared library, so set `RICEMATH_QUAD_LIB`. `make install` needs permission to write to your Perl folders.
- **Import line:** nothing is exported by default. Name each function that you use:

```sh
perl -e 'use Math::RiceMath::Quad qw(qags simpson); print "ok\n"'
```

## Quick start

This program gets four results and then shows an error. It adds up the area under `x * x` from 0 to 1 with three rules, and under `1 / (1 + x * x)` from 0 to infinity. Then it asks for a workspace of 51 steps. That size is not valid, so the module throws an error object, and the program catches it with `eval`.

```perl
package main;
use strict;
use warnings;
use Carp                 qw(croak);
use POSIX                qw(HUGE_VAL);
use Math::RiceMath::Quad qw(qags gauss_legendre adaptive_simpson exp_sinh simpson_f32);

my $square = sub { my ($x) = @_; return $x * $x; };
my $qags   = qags( $square, 0, 1, undef, 50 );
croak 'qags did not converge' if $qags->{status};
printf "qags: %.12g\n",           $qags->{value};
printf "gauss_legendre: %.12g\n", gauss_legendre( $square, 0, 1, 8 );
my $adaptive = adaptive_simpson( $square, 0, 1, undef );
croak 'adaptive_simpson did not converge' if $adaptive->{status};
printf "adaptive_simpson: %.12g\n", $adaptive->{value};
my $infinite = exp_sinh( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, HUGE_VAL, undef );
croak 'exp_sinh did not converge' if $infinite->{status};
printf "exp_sinh: %.12g\n",   $infinite->{value};
printf "simpson_f32: %.6g\n", simpson_f32( [ 0, 1, 4 ], 0.5 );

my $ok = eval { qags( $square, 0, 1, undef, 51 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Quad::Error::InvalidInput');
    printf "error: %s field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
croak 'expected an invalid workspace error' if $ok;

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
qags: 0.333333333333
gauss_legendre: 0.333333333333
adaptive_simpson: 0.333333333333
exp_sinh: 1.57079632679
simpson_f32: 1.33333
error: invalid_input field=limit position=4
```

The script is the file [perl/examples/example.pl](https://github.com/ricemath/ricemath-quad/blob/main/perl/examples/example.pl).

## Functions

Every function is in the module `Math::RiceMath::Quad`. Import the names that you need. Each function has a twin with the suffix `_f32` for single precision. The twin takes the same arguments. In the tables, X is the unit of the coordinate and Y is the unit of the values of `f`. The result of an integral has the unit X × Y.

All 13 functions of the Rust crate are here, and so is `qagp`.

| Function | Call | What it does |
|---|---|---|
| [`qag`](#qag) | [`qag($f, $a, $b, $pair, $options, $work)` | Adds up the area under a curve between two points, and tells you how sure it is of the answer. |
| [`qags`](#qags) | [`qags($f, $a, $b, $options, $work)` | Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. |
| [`qagp`](#qagp) | [`qagp($f, $a, $b, $points, $options, $work)` | Adds up the area under a curve when you know the points inside the interval where the curve is rough. |
| [`qagi`](#qagi) | [`qagi($f, $a, $b, $options, $work)` | Adds up the area under a curve that goes on for ever. |
| [`cauchy_pv`](#cauchy_pv) | [`cauchy_pv($f, $a, $b, $c, $options, $work)` | Finds the principal value of the integral of f(x) / (x - c) when c lies inside the interval. |
| [`cauchy_pv_infinite`](#cauchy_pv_infinite) | [`cauchy_pv_infinite($f, $c, $options, $work)` | Finds the principal value of the integral of f(x) / (x - c) on the whole line. |
| [`tanh_sinh`](#tanh_sinh) | [`tanh_sinh($f, $a, $b, $options)` | Adds up the area under a curve when the curve is smooth inside but may blow up at an end. |
| [`exp_sinh`](#exp_sinh) | [`exp_sinh($f, $a, $b, $options)` | Adds up the area under a curve that goes on for ever on one side only. |
| [`sinh_sinh`](#sinh_sinh) | [`sinh_sinh($f, $options)` | Adds up the area under a curve that goes on for ever on both sides. |
| [`romberg`](#romberg) | [`romberg($f, $a, $b, $options)` | Adds up the area under a smooth curve with a few calls of `f`. |
| [`adaptive_simpson`](#adaptive_simpson) | [`adaptive_simpson($f, $a, $b, $options)` | Adds up the area under a curve and spends more calls of `f` only where the curve bends. |
| [`gauss_legendre`](#gauss_legendre) | [`gauss_legendre($f, $a, $b, $n)` | Adds up the area under a smooth curve with a fixed number of points. |
| [`gauss_kronrod`](#gauss_kronrod) | [`gauss_kronrod($f, $a, $b, $pair)` | Adds up the area under a curve with one rule, and also tells you how far off the answer may be. |
| [`trapezoid`](#trapezoid) | [`trapezoid($y, $dx)` | Adds up the area under a line of measured values that are the same distance apart. |
| [`trapezoid_x`](#trapezoid_x) | [`trapezoid_x($x, $y)` | Adds up the area under a line of measured values when the distance between values changes. |
| [`simpson`](#simpson) | [`simpson($y, $dx)` | Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. |

Each example below is a full script. The documentation test runs it and compares its output with the text block after it.

### `qag`

- **In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

- **Call:** `qag($f, $a, $b, $pair, $options, $work)`. The single precision twin is `qag_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `pair` | integer | none | The rule size: 1, 2, 3, 4, 5 or 6 select GK15, GK21, GK31, GK41, GK51 or GK61. | A bigger rule uses more points in each step. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |
| `work` | integer | count | The step capacity of the workspace. | Exactly 50, 200 or 1000. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use Math::RiceMath::Quad qw(qag);
my $r = qag( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2, undef, 50 );
printf "qag: %.12g\n", $r->{value};
```

```text
qag: 0.333333333333
```

- **Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).

### `qags`

- **In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

- **Call:** `qags($f, $a, $b, $options, $work)`. The single precision twin is `qags_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |
| `work` | integer | count | The step capacity of the workspace. | Exactly 50, 200 or 1000. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use Math::RiceMath::Quad qw(qags);
my $r = qags( sub { my ($x) = @_; return log $x; }, 0, 1, undef, 50 );
printf "qags: %.12g\n", $r->{value};
```

```text
qags: -1
```

- **Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).

### `qagp`

- **In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.

- **Call:** `qagp($f, $a, $b, $points, $options, $work)`. The single precision twin is `qagp_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `points` | array reference | X | The rough points inside the interval. | Finite, strictly increasing, strictly inside the interval. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |
| `work` | integer | count | The step capacity of the workspace. | Exactly 50, 200 or 1000. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`. `InvalidInput` also covers a point that is outside the interval or out of order.

- **Example:**

```perl
use Math::RiceMath::Quad qw(qagp);
my $r = qagp( sub { my ($x) = @_; return $x * $x; }, 0, 1, [0.5], undef, 50 );
printf "qagp: %.12g\n", $r->{value};
```

```text
qagp: 0.333333333333
```

- **Method:** It starts with one piece for each gap between the points, then splits and extrapolates as `qags` does (QUADPACK `dqagp`).

### `qagi`

- **In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

- **Call:** `qagi($f, $a, $b, $options, $work)`. The single precision twin is `qagi_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | At least one is infinite (`HUGE_VAL` or `-HUGE_VAL`). |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |
| `work` | integer | count | The step capacity of the workspace. | Exactly 50, 200 or 1000. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use POSIX qw(HUGE_VAL);
use Math::RiceMath::Quad qw(qagi);
my $r = qagi( sub { my ($x) = @_; return exp( -$x ); }, 0, HUGE_VAL, undef, 50 );
printf "qagi: %.12g\n", $r->{value};
```

```text
qagi: 1
```

- **Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).

### `cauchy_pv`

- **In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on `a` to `b`, where the pole `c` is inside the interval. `f` is the curve without the factor `1 / (x - c)`.

- **Call:** `cauchy_pv($f, $a, $b, $c, $options, $work)`. The single precision twin is `cauchy_pv_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function, without the factor `1 / (x - c)`. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite, `a < b`. |
| `c` | number | X | The pole. | Finite, not `a` or `b`. Outside `[a, b]` gives the ordinary integral. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |
| `work` | integer | count | The step capacity of the workspace. | Exactly 50, 200 or 1000. |

- **Result:** A hash reference. `value` (number, units of `f` × X) is the estimate. `abserr` is the error estimate, not a bound. `evaluations`, `steps` and `status` are as for `qagi`. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option, a limit, an end or `c` is not valid (`a >= b`, `c` equal to `a` or `b`): correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` is NaN or infinite at a point of the rule: make `f` finite. If `f` dies, the module rethrows your exception unchanged and it does not cross the C call.

- **Example:**

```perl
use Math::RiceMath::Quad qw(cauchy_pv);
my $r = cauchy_pv( sub { 1 }, 0, 1, 0.25, undef, 50 );
printf "cauchy_pv: %.12g\n", $r->{value};
```

```text
cauchy_pv: 1.09861228867
```

### `cauchy_pv_infinite`

- **In plain words:** Finds the Cauchy principal value of the integral of `f(x) / (x - c)` on the whole line.

- **Call:** `cauchy_pv_infinite($f, $c, $options, $work)`. The single precision twin is `cauchy_pv_infinite_f32`.

- **Inputs:** `f`, `options` and `work` as for `cauchy_pv`. `c` (number, X): the pole, finite.

- **Result:** A hash reference. `value` (number, units of `f` × X) is the estimate. `abserr` is the error estimate, not a bound. `evaluations`, `steps` and `status` are as for `qagi`. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option, a limit, an end or `c` is not valid (`a >= b`, `c` equal to `a` or `b`): correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` is NaN or infinite at a point of the rule: make `f` finite. If `f` dies, the module rethrows your exception unchanged and it does not cross the C call.

- **Example:**

```perl
use Math::RiceMath::Quad qw(cauchy_pv_infinite);
my $r = cauchy_pv_infinite( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0.5, undef, 50 );
printf "cauchy_pv_infinite: %.12g\n", $r->{value};
```

```text
cauchy_pv_infinite: -1.25663706144
```

### `tanh_sinh`

- **In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

- **Call:** `tanh_sinh($f, $a, $b, $options)`. The single precision twin is `tanh_sinh_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use Math::RiceMath::Quad qw(tanh_sinh);
my $r = tanh_sinh( sub { my ($x) = @_; return log $x; }, 0, 1, undef );
printf "tanh_sinh: %.12g\n", $r->{value};
```

```text
tanh_sinh: -1
```

- **Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.

### `exp_sinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

- **Call:** `exp_sinh($f, $a, $b, $options)`. The single precision twin is `exp_sinh_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Exactly one is infinite (`HUGE_VAL` or `-HUGE_VAL`). |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use POSIX qw(HUGE_VAL);
use Math::RiceMath::Quad qw(exp_sinh);
my $r = exp_sinh( sub { my ($x) = @_; return 1 / ( 1 + $x * $x ); }, 0, HUGE_VAL, undef );
printf "exp_sinh: %.12g\n", $r->{value};
```

```text
exp_sinh: 1.57079632679
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `sinh_sinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

- **Call:** `sinh_sinh($f, $options)`. The single precision twin is `sinh_sinh_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use Math::RiceMath::Quad qw(sinh_sinh);
my $r = sinh_sinh( sub { my ($x) = @_; return exp( -$x * $x ); }, undef );
printf "sinh_sinh: %.12g\n", $r->{value};
```

```text
sinh_sinh: 1.77245385091
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `romberg`

- **In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

- **Call:** `romberg($f, $a, $b, $options)`. The single precision twin is `romberg_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use Math::RiceMath::Quad qw(romberg);
my $r = romberg( sub { my ($x) = @_; return exp $x; }, 0, 1, undef );
printf "romberg: %.12g\n", $r->{value};
```

```text
romberg: 1.71828182846
```

- **Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.

### `adaptive_simpson`

- **In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

- **Call:** `adaptive_simpson($f, $a, $b, $options)`. The single precision twin is `adaptive_simpson_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `options` | hash reference or `undef` | X × Y, none, count | Keys `epsabs`, `epsrel` and `max_evaluations`. A missing key, `undef` or `{}` gives the default. | Tolerances finite and at least 0. `max_evaluations` at least 1. |

- **Result:** A hash reference. `value` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `evaluations` (integer) counts the calls of `f`. `steps` (integer) counts the steps. `status` (integer) says why it stopped: 0 means success. Read a field as `$r->{value}`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an option or a limit is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged. A nonzero `status` comes with no exception: read `status` before you use `value`.

- **Example:**

```perl
use POSIX qw(M_PI);
use Math::RiceMath::Quad qw(adaptive_simpson);
my $r = adaptive_simpson( sub { my ($x) = @_; return sin $x; }, 0, M_PI, undef );
printf "adaptive_simpson: %.12g\n", $r->{value};
```

```text
adaptive_simpson: 1.99999999999
```

- **Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

### `gauss_legendre`

- **In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

- **Call:** `gauss_legendre($f, $a, $b, $n)`. The single precision twin is `gauss_legendre_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `n` | integer | count | The number of points of the rule. | One of 1 to 20, 24, 32, 40, 48, 64, 96, 128. |

- **Result:** A number (X × Y). It is an ordinary Perl number.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when a limit is not finite or ``n`` is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged.

- **Example:**

```perl
use Math::RiceMath::Quad qw(gauss_legendre);
my $v = gauss_legendre( sub { my ($x) = @_; return $x**5; }, 0, 1, 3 );
printf "gauss_legendre: %.12g\n", $v;
```

```text
gauss_legendre: 0.166666666667
```

- **Method:** It sums `f` at the Gauss-Legendre points, each times its weight.

### `gauss_kronrod`

- **In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

- **Call:** `gauss_kronrod($f, $a, $b, $pair)`. The single precision twin is `gauss_kronrod_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | in X, out Y | The function to add up. It takes one number and returns one number. | Must return finite numbers. |
| `a`, `b` | number | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `pair` | integer | none | The rule size: 1, 2, 3, 4, 5 or 6 select GK15, GK21, GK31, GK41, GK51 or GK61. | A bigger rule uses more points in each step. |

- **Result:** A hash reference. `result` (number, X × Y) is the estimate. `abserr` (number, X × Y) is the error estimate, not a bound. `resabs` (number, X × Y) estimates the integral of `abs(f)`. `resasc` (number, X × Y) estimates the mean absolute deviation of `f`. `evaluations` (integer) counts the calls of `f`.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when a limit is not finite or ``pair`` is not valid: correct that argument. `Math::RiceMath::Quad::Error::NonFiniteValue` when `f` returns NaN or infinity: make `f` finite on the interval. If `f` dies, the module rethrows your exception unchanged.

- **Example:**

```perl
use Math::RiceMath::Quad qw(gauss_kronrod);
my $r = gauss_kronrod( sub { my ($x) = @_; return $x * $x; }, 0, 1, 2 );
printf "gauss_kronrod: %.12g\n", $r->{result};
```

```text
gauss_kronrod: 0.333333333333
```

- **Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

### `trapezoid`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

- **Call:** `trapezoid($y, $dx)`. The single precision twin is `trapezoid_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | array reference | Y | The measured values. | Finite and not empty. |
| `dx` | number | X | The distance between two values. | Finite. It can be negative or 0. |

- **Result:** A number (X × Y). It is an ordinary Perl number.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an array is empty, the two arrays differ in length or a value is not finite: correct the data.

- **Example:**

```perl
use Math::RiceMath::Quad qw(trapezoid);
printf "trapezoid: %.12g\n", trapezoid( [ 0, 1, 4, 9, 16 ], 1 );
```

```text
trapezoid: 22
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `trapezoid_x`

- **In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

- **Call:** `trapezoid_x($x, $y)`. The single precision twin is `trapezoid_x_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | X | The positions of the values. | Finite. Same length as `y`. |
| `y` | array reference | Y | The measured values. | Finite. Same length as `x`. |

- **Result:** A number (X × Y). It is an ordinary Perl number.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an array is empty, the two arrays differ in length or a value is not finite: correct the data.

- **Example:**

```perl
use Math::RiceMath::Quad qw(trapezoid_x);
printf "trapezoid_x: %.12g\n", trapezoid_x( [ 0, 1, 3 ], [ 0, 1, 9 ] );
```

```text
trapezoid_x: 10.5
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `simpson`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

- **Call:** `simpson($y, $dx)`. The single precision twin is `simpson_f32`. It takes the same arguments and rounds them to `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | array reference | Y | The measured values. | Finite and not empty. |
| `dx` | number | X | The distance between two values. | Finite. It can be negative or 0. |

- **Result:** A number (X × Y). It is an ordinary Perl number.

- **Errors:** `Math::RiceMath::Quad::Error::InvalidInput` when an array is empty, the two arrays differ in length or a value is not finite: correct the data.

- **Example:**

```perl
use Math::RiceMath::Quad qw(simpson);
printf "simpson: %.12g\n", simpson( [ 0, 1, 4, 9, 16 ], 1 );
```

```text
simpson: 21.3333333333
```

- **Method:** It fits a parabola through each group of three values and adds the areas.

## More functions

These functions are in the module too. Each has a single precision twin with the suffix `_f32`. Each throws `Math::RiceMath::Quad::Error::InvalidInput` for an invalid input, for example arrays of different length, a matrix that is not n by n, a wrong number of corners or a wave number that is not above 0. A function that takes a callback rethrows an exception of the callback.

| Function | Call | Result |
|---|---|---|
| `ooura_sin`, `ooura_cos` | `ooura_sin($f, $omega, $options)` | Integral hash reference: integral from 0 to infinity of `f(x) sin(omega x)` or `cos(omega x)`. |
| `filon_sin`, `filon_cos` | `filon_sin($f, $a, $b, $omega, $options)` | Integral hash reference: integral from `a` to `b` of `f(x) sin(omega x)` or `cos(omega x)`. |
| `cubature` | `cubature($f, \@lower, \@upper, $limit, $options)` | Integral hash reference. The box has 2 to 8 dimensions. `limit` is 25, 50 or 100. `f` gets one array reference with the point. |
| `triangle_sym2`, `triangle_gauss` | `triangle_sym2($f, \@corners)`, `triangle_gauss($f, \@corners, $order)` | A number. `corners` is 3 array references of 2 numbers. |
| `tetrahedron_sym2`, `tetrahedron_gauss` | `tetrahedron_sym2($f, \@corners)`, `tetrahedron_gauss($f, \@corners, $order)` | A number. `corners` is 4 array references of 3 numbers. |
| `simpson_x` | `simpson_x(\@x, \@y)` | A number. Simpson rule with the given positions. |
| `weights_trapezoid_x`, `weights_simpson_x` | `weights_trapezoid_x(\@x)` | Array reference of n weights. |
| `weights_between` | `weights_between(\@x, $a, $b)` | Array reference of n weights for the area between `a` and `b`. |
| `cumulative_trapezoid_x`, `cumulative_simpson_x` | `cumulative_trapezoid_x(\@x, \@y)` | Array reference of n running integrals. |
| `cumulative_trapezoid` | `cumulative_trapezoid(\@y, $dx)` | Array reference of n running integrals. The spacing is equal. |
| `trapezoid_x_u`, `simpson_x_u` | `trapezoid_x_u(\@x, \@y, \@u_y)` | Hash reference with `value` and `uncertainty`. |
| `trapezoid_xy_u` | `trapezoid_xy_u(\@x, \@u_x, \@y, \@u_y)` | Hash reference with `value` and `uncertainty`. |
| `integral_u_cov` | `integral_u_cov(\@weights, \@y, \@cov)` | Hash reference with `value` and `uncertainty`. `cov` is an n by n array of arrays. |
| `integral_u_with_common` | `integral_u_with_common(\@weights, \@y, \@u_y, $u_common)` | Hash reference with `value` and `uncertainty`. |
| `peak_area_with_baseline` | `peak_area_with_baseline(\@x, \@y, \@u_y, $i_start, $i_end, $n_base)` | Hash reference with `value` and `uncertainty`. Indexes start at 0. |
| `epsilon_limit` | `epsilon_limit(\@terms)` | Hash reference with `value` and `abserr`. |

The names of the single precision twins are `ooura_sin_f32`, `ooura_cos_f32`, `filon_sin_f32`, `filon_cos_f32`, `cubature_f32`, `triangle_sym2_f32`, `tetrahedron_sym2_f32`, `triangle_gauss_f32`, `tetrahedron_gauss_f32`, `simpson_x_f32`, `weights_trapezoid_x_f32`, `weights_simpson_x_f32`, `weights_between_f32`, `cumulative_trapezoid_x_f32`, `cumulative_simpson_x_f32`, `cumulative_trapezoid_f32`, `trapezoid_x_u_f32`, `simpson_x_u_f32`, `trapezoid_xy_u_f32`, `integral_u_cov_f32`, `integral_u_with_common_f32`, `peak_area_with_baseline_f32`, `epsilon_limit_f32`.

The C helpers for names, versions and table sizes (`code_name`, `error_kind`, `error_kind_name`, `status_name`, `version`, `gauss_legendre_order`, `gauss_legendre_order_count`, `pair_points`, `options_default`) are not functions of the module. Perl throws error classes, and it fills the default options when `options` is `undef`. The test `perl/t/05-coverage.t` reads the C header and fails when a function is not in Perl.

## Errors

A bad argument throws an object. Its class is under `Math::RiceMath::Quad::Error`. Catch it with `eval`, save `$@` at once, and test it with `ref` and `isa`:

```perl
my $ok = eval { qags( $f, 0, 1, undef, 51 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Quad::Error');
    printf "%s: %s\n", $error->kind_name, $error->reason;
}
```

- **Classes:** `InvalidInput`, `NonFiniteValue`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`. All are subclasses of `Math::RiceMath::Quad::Error`.
- **`InvalidInput`:** an argument or option is not valid. Correct it.
- **`NonFiniteValue`:** `f` returned NaN or infinity. Make `f` finite.
- **`LibraryNotFound`:** the shared library is not at the path that the loader tried. Build it, or set `RICEMATH_QUAD_LIB`.
- **Fields:** `status` (the full C return code), `kind`, `kind_name`, `position`, `field` and `reason`. `position` is the zero-based index of the argument in the C signature. It is not a Perl argument index. The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `undef` when the library gives no such detail.
- **Text:** if you print the object, you get `reason`, or `kind_name` when there is no reason.
- **Your own `die`:** an exception from your callback `f` waits until the C code returns. Then the module throws it again, unchanged.
- **Status codes:** an Integral hash has `status`. A nonzero value is not an exception. The hash holds the best estimate found.

| `status` | Meaning |
|---|---|
| 0 | The error estimate meets the tolerance. |
| 1 | The subdivision limit. Use a bigger `work`. |
| 2 | Roundoff error prevents convergence. |
| 3 | The function behaves badly. |
| 4 | No convergence. |
| 5 | The integral is probably divergent. |
| 6 | The limit of evaluations. |
| 7 | Unknown. |

## Number types

- **Numbers:** you pass ordinary Perl numbers. You get ordinary Perl numbers. An infinite limit is `POSIX::HUGE_VAL` or its negative.
- **Single precision:** a function with the suffix `_f32` rounds the inputs, the options, the samples and the values that `f` returns to `f32`. It does the sums in `f32`. Your own code in `f` still uses Perl numbers.
- **Options:** `options` is a hash reference with `epsabs` (absolute tolerance, X × Y), `epsrel` (relative tolerance, no unit) and `max_evaluations` (count). The defaults are `epsabs = epsrel = 1.49e-8` for `f64`, or `3.45e-4` for `f32`, and `max_evaluations = 100000`. The stop test is `max(epsabs, epsrel * abs(value))`. If `epsabs` is 0, `epsrel` must be at least `max(50 * EPSILON, 0.5e-28)` for the type.
- **Workspace:** `work` is the number of steps that the routine may store: 50, 200 or 1000. It is not the budget of evaluations.
- **Lists:** samples and points are array references.

## Accuracy

The tests compare each function in both precisions with the results of the Rust library. They check the result bits, the status codes and the error detail. The Perl module gives the same numbers as the C library, and the C library gives the same numbers as the Rust crate, bit for bit. The Rust crate is checked against independent high-precision references. The page for Rust lists the largest errors that the tests allow.

## Release notes

- **0.1.1:** the first Perl version. It is on CPAN, so `cpanm Math::RiceMath::Quad` works. It is also in this repository. It wraps the C library with `f64` and `f32` functions: `adaptive_simpson`, `exp_sinh`, `gauss_kronrod`, `gauss_legendre`, `qag`, `qagi`, `qagp`, `qags`, `romberg`, `simpson`, `sinh_sinh`, `tanh_sinh`, `trapezoid` and `trapezoid_x`.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-quad/issues).

## Technical notes

These notes are for people who work on the module.

### Units, precision and sources

Limits, break points and spacing use coordinate units X; callbacks and samples use
integrand units Y. Integrals, absolute errors and absolute tolerances use X × Y;
relative tolerances, counts, orders and codes are dimensionless. Sequence results
and errors use term units. Finite routines require finite limits; `qagi` requires
at least one infinite limit and `exp_sinh` exactly one. Samples must be finite and
nonempty, with matching coordinate lengths; spacing may be negative or zero.
The sections below give API names and ranges.

Core arithmetic, including sums and error estimates, uses the caller type (`f32`
or `f64`). Rounding published coefficients once from f64 to f32 is a separate
convention; Simpson's rational factors use caller-type arithmetic. Gauss/Kronrod
tables convert from f64 once (PLAN Q7); double exponential pi constants convert
before transforms. Callback arithmetic has host-language rounding even when its
arguments and returns round to the selected type.

See `spec/*.yaml` and `PROVENANCE.md` for sources and reading status. Unread papers/books use
`read: none`; absent locators use `missing`. Route labels and indirect citations do not claim direct reading.

### Status

`Math::RiceMath::Quad` version 0.1.2 is on CPAN: `cpanm Math::RiceMath::Quad` installs it. The source is in `perl/`.
It wraps the C library in both f64 and f32. The gate checks the example below,
the distribution tarball, and fixture replay against the Rust core.

### Why this route

FFI::Platypus calls the existing shared C library, so the binding adds no
numerical implementation and needs no Perl XS extension. Its only runtime
dependency is FFI::Platypus 2.00 or later. Perl 5.20 or later is required.
Test2::V0 is required for tests. The underlying algorithms, C result fields,
and validation rules are described in [the C API](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md).

### Lint and tests

Run the repository gate from its root:

```sh
nice -n 10 tools/gate.sh
```

The Perl steps run `perl -c` on modules, tests, and scripts; `podchecker` on
modules; `perlcritic` at severity 3 with `perl/.perlcriticrc`; and `perltidy`
with `perl/.perltidyrc`, comparing its output with every checked Perl file.
A lint exception must name one policy and a reason, using
`## no critic (Policy::Name) -- reason`.

The gate builds the catalog-enabled C library and Rust reference output,
then runs `prove -I perl/lib -r perl/t` with `RICEMATH_QUAD_LIB` and
`RICEMATH_QUAD_RESULTS` set. Replay tests compare both precisions, C codes,
result bits, and error detail. The documentation test `perl/t/20-docs.t`
compares this Perl block with the script, checks every exported name, runs
the script, and compares each output line with the marked text block.
`perl/t/21-dist.t` uses a temporary copy outside the checkout for
`perl Makefile.PL`, `make distcheck`, and `make dist`. It checks the tarball
contains the example and both new tests. It skips with a reason when `make`
is absent. It leaves no build products in `perl/` and does not upload anything.

To run only the new tests after building the shared library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
