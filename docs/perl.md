# Perl binding

## Units, precision and sources

Limits, break points and spacing use coordinate units X; callbacks and samples use
integrand units Y. Integral values, absolute error estimates and absolute tolerances
use X × Y; relative tolerances, counts, orders, pair codes and status codes are
dimensionless. Sequence limits and their errors have the units of the sequence terms.
Finite-interval routines require finite limits; `qagi` requires at least one infinite
limit and `exp_sinh` exactly one. Samples must be finite and nonempty; explicit
coordinate and sample arrays must have equal lengths. Negative or zero spacing is
allowed. See the API sections below for each surface's names and argument ranges.

The core algorithms compute in the selected caller type (`f32` or `f64`), including
intermediate sums and error estimates. An f32 call is not an f64 integration rounded
at return. Computing published coefficients in f64 and rounding each once to f32 is
a separate convention: Simpson's rational factors instead use caller-type arithmetic.
Generated Gauss/Kronrod nodes and weights are stored in f64 and converted once to
the selected type (PLAN Q7). Double exponential pi constants are converted before
node transforms. Callback arithmetic in the host language has its own rounding;
rounding callback arguments and returns does not change that arithmetic.

Source, locator and reading status are recorded in the corresponding `spec/*.yaml`
files and `PROVENANCE.md` at the repository root. Unread texts use `read: none`;
missing locators remain `missing`. Descriptive route/function labels do not assert
a source reading, and a citation via another source does not claim direct reading.
The seed did not read the cited papers or the QUADPACK book.

## Status

`Math::RiceMath::Quad` version 0.1.0 is in `perl/`; it is not on CPAN.
It wraps the C library in both f64 and f32. The gate checks the example below,
the distribution tarball, and fixture replay against the Rust core.

## Why this route

FFI::Platypus calls the existing shared C library, so the binding adds no
numerical implementation and needs no Perl XS extension. Its only runtime
dependency is FFI::Platypus 2.00 or later. Perl 5.20 or later is required.
Test2::V0 is required for tests. The underlying algorithms, C result fields,
and validation rules are described in [the C API](c-api.md).

## Setup

From the repository root, with the Perl modules above installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-quad-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader defaults to `target/release/libricemath_quad_capi.so` relative to
this checkout (`libricemath_quad_capi.dylib` on macOS). It loads the library
on the first numerical call. Set `RICEMATH_QUAD_LIB` to an absolute shared
library path to override this location. Keep `perl/lib` on the Perl include
path, or install the local distribution:

```sh
cd perl
perl Makefile.PL
make
make install
```

Installation does not build or bundle the Rust shared library. Set
`RICEMATH_QUAD_LIB` when using an installed distribution. `make install`
requires permission to write to the chosen Perl installation; a local Perl
installation prefix is also possible.

## API

Nothing is exported by default. Import names explicitly with
`use Math::RiceMath::Quad qw(qags simpson);`. Every entry in `@EXPORT_OK` is
listed here. Unsuffixed functions call C double routines. Each `_f32` twin
calls the C float routine, rounding inputs, options, samples, and callback
returns to f32. Returned numbers are ordinary Perl numbers.

| Function | f32 twin | Arguments in Perl order | Result |
|---|---|---|---|
| `adaptive_simpson` | `adaptive_simpson_f32` | `(f, a, b, options)` | Integral hash |
| `exp_sinh` | `exp_sinh_f32` | `(f, a, b, options)`; exactly one infinite limit | Integral hash |
| `gauss_legendre` | `gauss_legendre_f32` | `(f, a, b, n)`; supported rule order | Number |
| `gauss_kronrod` | `gauss_kronrod_f32` | `(f, a, b, pair)` | Rule hash |
| `qag` | `qag_f32` | `(f, a, b, pair, options, work)` | Integral hash |
| `qags` | `qags_f32` | `(f, a, b, options, work)` | Integral hash |
| `qagp` | `qagp_f32` | `(f, a, b, points, options, work)`; breakpoint array reference | Integral hash |
| `qagi` | `qagi_f32` | `(f, a, b, options, work)`; at least one infinite limit | Integral hash |
| `romberg` | `romberg_f32` | `(f, a, b, options)` | Integral hash |
| `trapezoid` | `trapezoid_f32` | `(y, dx)`; sample array reference and spacing | Number |
| `trapezoid_x` | `trapezoid_x_f32` | `(x, y)`; coordinate and sample array references of equal length | Number |
| `simpson` | `simpson_f32` | `(y, dx)`; sample array reference and spacing | Number |
| `sinh_sinh` | `sinh_sinh_f32` | `(f, options)`; whole real line | Integral hash |
| `tanh_sinh` | `tanh_sinh_f32` | `(f, a, b, options)` | Integral hash |

Pass `f` as a code reference taking one coordinate and returning one number.
Use `POSIX::HUGE_VAL` and its negative for infinite limits. Finite-range
routines require finite limits. Reversed valid limits negate the result.
Sample arrays and breakpoint lists are array references; `qagp` requires
finite, strictly increasing interior breakpoints. The full input constraints
are in the C API and the corresponding [specifications](../spec/).

`options` is a hash reference with `epsabs`, `epsrel`, and/or
`max_evaluations`; `undef` or `{}` uses native defaults for unspecified fields.
Defaults are `epsabs = epsrel = 1.49e-8` for f64 or `3.45e-4` for f32,
and `max_evaluations = 100000`. Tolerances must be finite and nonnegative,
and the evaluation budget must be positive. With zero `epsabs`, `epsrel`
must be at least `max(50 * EPSILON, 0.5e-28)` for the chosen precision.
The stopping tolerance is `max(epsabs, epsrel * abs(value))`.

Supply `work` explicitly as 50, 200, or 1000. It is the subdivision workspace
capacity, not the evaluation budget. `pair` is an integer: 1, 2, 3, 4, 5,
or 6 selects GK15, GK21, GK31, GK41, GK51, or GK61 respectively.
Gauss-Legendre orders are 1 through 20, 24, 32, 40, 48, 64, 96, and 128.

An Integral hash contains `value`, `abserr`, `evaluations`, `steps`, and
`status`. A Rule hash contains `result`, `abserr`, `resabs`, `resasc`, and
`evaluations`. `abserr` is an absolute error estimate, not a bound.
`resabs` estimates the integral of `abs(f)`; `resasc` estimates absolute
deviation from the mean. Counts are integers. These are hash references,
so use `$result->{value}` rather than method calls.

Check `status` before using an Integral: 0 means converged; 1 subdivision
limit; 2 roundoff; 3 bad integrand; 4 no convergence; 5 divergent; 6 evaluation
limit; 7 unknown. A nonzero Integral status returns the best available
estimate and does not throw an exception.

## Errors

Nonzero C return codes throw objects derived from `Math::RiceMath::Quad::Error`.
Catch with `eval`, save `$@` immediately, and check `ref` and `->isa`, as in
the example. Subclasses are `InvalidInput`, `NonFiniteValue`, `NullPointer`,
`Panic`, `UnknownError`, and `LibraryNotFound`, all under that namespace.
`LibraryNotFound` describes the environment-selected and repository library
locations. A callback exception is retained until C returns, then rethrown
unchanged. No Perl exception unwinds across the C boundary.

Native error objects provide `status` (the full C return code), `kind`,
`kind_name`, `position` (zero-based C argument index when encoded), `field`,
and `reason`. `position` refers to the C signature, which includes callback
context and pointer arguments; it is not a Perl argument index. Optional
`expected`, `found`, `index`, `expected_value`, and `found_value` are `undef`
when the native detail does not mark them present. Stringification gives
`reason` or `kind_name`. Loader errors and callback exceptions need not carry
native detail fields. Each native call owns its output and error detail.

## Lint and tests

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

## Example

[perl/examples/example.pl](../perl/examples/example.pl) integrates a polynomial
with QAGS, Gauss-Legendre, and adaptive Simpson, integrates a half-infinite
rational function with exp-sinh, and integrates samples with f32 Simpson.
It also catches an invalid workspace size. Decimal formatting gives fixed
text output. The following script is checked against the executable file.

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
