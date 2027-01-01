# ricemath-quad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-quad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-quad/blob/main/vb/README.md)

**Perl:** install the module with `cpanm Math::RiceMath::Quad`. See [docs/perl.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md#install).

**Ada:** install with `alr with ricemath_quad`. If the registry does not have this version, build it from a copy of this repository; see [the install steps](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md#install).

This library finds the area under a curve with a computer. You give it a function (or a list of measured values) and the two ends of a range, and it gives you the area and an <abbr title="A number that says how far the answer may be from the true value.">estimate of its error</abbr>.

- `no_std` when you disable the default `std` feature.
- No allocation: you supply the subdivision storage.
- No unsafe code in the default build.
- `f32` and `f64` for all scalar routines.
- The batch kernels give the same bits as the scalar rules.

## Install

```sh
cargo add ricemath-quad
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-quad = "0.1"
```

For `no_std` use, set `default-features = false` in the dependency entry.

See [worked examples](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/examples.md) for common integration tasks.

Rust 1.85 or later is required. The crate uses Rust edition 2024.
Use `use ricemath_quad::{Options, Workspace, qags};` to import the first example.
The scalar code supports targets with `libm`, including `no_std` targets.
Builds are checked for Linux x86-64 and aarch64, WebAssembly, and `thumbv7em-none-eabihf`.

## Quick start

This program integrates power in watts over time in seconds. The result is energy in joules.
Check convergence before you use the value. The absolute error is an estimate.

```rust
use ricemath_quad::{qags, Options, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut workspace = Workspace::<f64, 50>::new();
    let integral =
        qags(|x| x * x, 0.0, 1.0, &options, &mut workspace).unwrap();
    assert!(integral.is_converged());
    assert!((integral.value - 1.0 / 3.0).abs() <= integral.abserr);
    assert!(integral.abserr <= options.tolerance(integral.value));
    assert!(integral.evaluations <= options.max_evaluations);
    assert!(integral.steps > 0);
    assert_eq!(integral.status.ier(), 0);
    println!(
        "energy = {:.6} J; converged = {}",
        integral.value,
        integral.is_converged()
    );
}
```

```text
energy = 0.333333 J; converged = true
```

This program handles an empty list of samples. Supply at least one finite sample to correct this error.

```rust
use ricemath_quad::{trapezoid, Error};
fn main() {
    match trapezoid::<f64>(&[], 1.0) {
        Err(Error::InvalidInput { reason }) => {
            println!("Check the samples: {reason}")
        }
        other => panic!("expected an input error, got {other:?}"),
    }
}
```

```text
Check the samples: at least one sample is required
```

## Functions

#### Words to know

- **Integral**: the area under a curve between two points.
- **Integrand**: the function whose area you want.
- **Interval**: the range between two ends, `a` and `b`.
- **Tolerance**: the error that you accept. A smaller tolerance gives a better answer and needs more work.
- **Absolute tolerance** (`epsabs`): the error that you accept, in the units of the integral.
- **Relative tolerance** (`epsrel`): the error that you accept as a part of the answer. It has no unit.
- **Error estimate**: the number that the library gives to say how far the answer may be from the true value.
- **Status**: a word that says why the routine stopped. `Converged` means the answer meets your tolerance. Other words are `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent` and `EvaluationLimit`.
- **Adaptive**: a method that spends more work where the curve is hard.
- **Workspace**: a block of memory that you own. The adaptive routines keep their steps in it.
- **QUADPACK**: a well-known set of integration routines. This library follows its methods.
- **Extrapolation**: a way to guess the limit of a series of numbers from its first terms.
- **Gauss-Kronrod pair**: two rules on the same points. The gap between them gives the error estimate.
- **Double exponential method**: a method that changes the variable so that the ends of the range matter very little.
- **Singularity**: a point where the curve blows up or has a sharp corner.
- **Sampled data**: a list of measured values instead of a function.

#### What you can calculate

The [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/index.md)
helps you find a function by task or by method name.

- [Integrate a function over a finite interval](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/integrate-function-finite-interval.md): adaptive QUADPACK QAG/QAGS, tanh-sinh, Romberg and adaptive Simpson.
- [Integrate over infinite intervals](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/integrate-function-infinite-interval.md): QUADPACK QAGI, exp-sinh and sinh-sinh.
- [Apply fixed Gauss quadrature rules](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/gauss-legendre-gauss-kronrod-quadrature.md): Gauss-Legendre and Gauss-Kronrod.
- [Integrate sampled data](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/integrate-sampled-data.md): uniform or uneven trapezoid rules and the uniform Simpson rule.
- [Excel XLL](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel-xll.md)
- MATLAB/Octave functions: [docs/matlab.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md)
- [Extrapolate a sequence limit](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/extrapolate-sequence-limit.md): Wynn's epsilon algorithm.
- [Numbers with an uncertainty](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/numbers-with-an-uncertainty.md): an area with its standard uncertainty from measured data.

The crate assigns no physical units. Let X mean coordinate units and Y mean integrand units.
Then I = Y × X means integral units (for example, seconds, watts and joules).
Limits, spacing and coordinates use X. Samples and closure outputs use Y.
`abserr` and `epsabs` use I. `epsrel`, counts and rule orders have no dimension.

`T` means either `f32` or `f64`. `F: FnMut(T) -> T` is a closure that can change its own state.
The examples use `f64`. Use `Options::<f32>` and `f32` samples for single precision.
NaN means “not a number”. Finite numbers exclude NaN and both infinities.
Signatures below are declarations. Each Example is a complete program.

- [`gauss_legendre`](#gauss_legendre): returns `Result<T, Error<T>>`: value (I); inputs `f`: X → Y; `a`, `b` (X); `n` (count). [Gauss-Legendre](https://github.com/ricemath/ricemath-quad/blob/main/spec/gauss_legendre.yaml); orders in `GAUSS_LEGENDRE_ORDERS`; no error estimate.
- [`gauss_kronrod`](#gauss_kronrod): returns `Result<RuleEstimate<T>, Error<T>>`: `result`, `abserr`, `resabs`, `resasc` (I); inputs `f`: X → Y; `a`, `b` (X); `Pair`. [Gauss-Kronrod](https://github.com/ricemath/ricemath-quad/blob/main/spec/gauss_kronrod.yaml); six QUADPACK pairs, one interval.
- [`qag`](#qag): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); pair, options, workspace. [QUADPACK QAG](https://github.com/ricemath/ricemath-quad/blob/main/spec/qag.yaml); adaptive subdivision with a pair that you choose.
- [`qags`](#qags): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options, workspace. [QUADPACK QAGS](https://github.com/ricemath/ricemath-quad/blob/main/spec/qags.yaml); finite range with epsilon extrapolation.
- [`qagi`](#qagi): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options, workspace. [QUADPACK QAGI](https://github.com/ricemath/ricemath-quad/blob/main/spec/qagi.yaml); one or two infinite limits.
- [`tanh_sinh`](#tanh_sinh): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Tanh-sinh](https://github.com/ricemath/ricemath-quad/blob/main/spec/tanh_sinh.yaml); finite range; endpoint singularities are permitted.
- [`exp_sinh`](#exp_sinh): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Exp-sinh](https://github.com/ricemath/ricemath-quad/blob/main/spec/exp_sinh.yaml); exactly one infinite limit.
- [`sinh_sinh`](#sinh_sinh): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; options. [Sinh-sinh](https://github.com/ricemath/ricemath-quad/blob/main/spec/sinh_sinh.yaml); whole real line, no limit arguments.
- [`ooura_sin`](#ooura_sin): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `omega` (rad/X); options. [Ooura Sin](https://github.com/ricemath/ricemath-quad/blob/main/spec/ooura_sin.yaml); Ooura double exponential rule; half-line, `omega` above 0.
- [`ooura_cos`](#ooura_cos): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `omega` (rad/X); options. [Ooura Cos](https://github.com/ricemath/ricemath-quad/blob/main/spec/ooura_cos.yaml); Ooura double exponential rule; half-line, `omega` above 0.
- [`filon_sin`](#filon_sin): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); `omega` (rad/X); options. [Filon Sin](https://github.com/ricemath/ricemath-quad/blob/main/spec/filon_sin.yaml); Adaptive Filon-type rule; finite range, any finite `omega`.
- [`filon_cos`](#filon_cos): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); `omega` (rad/X); options. [Filon Cos](https://github.com/ricemath/ricemath-quad/blob/main/spec/filon_cos.yaml); Adaptive Filon-type rule; finite range, any finite `omega`.
- [`cauchy_pv`](#cauchy_pv): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b`, `c` (X); options; workspace. [Cauchy Pv](https://github.com/ricemath/ricemath-quad/blob/main/spec/cauchy_pv.yaml); Principal value of f(x)/(x - c) on a finite range.
- [`cauchy_pv_infinite`](#cauchy_pv_infinite): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `c` (X); options; workspace. [Cauchy Pv Infinite](https://github.com/ricemath/ricemath-quad/blob/main/spec/cauchy_pv_infinite.yaml); Principal value of f(x)/(x - c) on the whole line.
- [`romberg`](#romberg): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Romberg](https://github.com/ricemath/ricemath-quad/blob/main/spec/romberg.yaml); trapezoid refinement and Richardson extrapolation.
- [`adaptive_simpson`](#adaptive_simpson): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Adaptive Simpson](https://github.com/ricemath/ricemath-quad/blob/main/spec/adaptive_simpson.yaml); finite range with error correction.
- [`trapezoid`](#trapezoid): returns `Result<T, Error<T>>`: value (I); inputs `y` (Y); `dx` (X). [Composite trapezoid](https://github.com/ricemath/ricemath-quad/blob/main/spec/trapezoid.yaml); samples at equal spacing.
- [`trapezoid_x`](#trapezoid_x): returns `Result<T, Error<T>>`: value (I); inputs `x` (X); `y` (Y). [Composite trapezoid](https://github.com/ricemath/ricemath-quad/blob/main/spec/trapezoid_x.yaml); uses the coordinates in the given order.
- [`simpson`](#simpson): returns `Result<T, Error<T>>`: value (I); inputs `y` (Y); `dx` (X). [Composite Simpson](https://github.com/ricemath/ricemath-quad/blob/main/spec/simpson.yaml); scipy's Cartwright correction for even sample counts.
- [`EpsilonTable::push`](#epsilontablepush): returns `Extrapolation<T>`: `value`, `abserr` (sequence units); inputs next sequence value (sequence units). [Wynn epsilon](https://github.com/ricemath/ricemath-quad/blob/main/spec/epsilon_table.yaml), QUADPACK `dqelg`; a method on the exported table type.

| More functions |
| --- |
| [`qagp`](#qagp) |
| [`Options::validate`](#optionsvalidate) |
| [`Options::tolerance`](#optionstolerance) |
| [`EpsilonTable::new`](#epsilontablenew) |
| [`EpsilonTable::len`](#epsilontablelen) |
| [`EpsilonTable::is_empty`](#epsilontableis_empty) |
| [`EpsilonTable::append`](#epsilontableappend) |
| [`Workspace::new`](#workspacenew) |
| [`Workspace::capacity`](#workspacecapacity) |
| [`Workspace::len`](#workspacelen) |
| [`Workspace::is_empty`](#workspaceis_empty) |
| [`Workspace::clear`](#workspaceclear) |
| [`Workspace::segments`](#workspacesegments) |
| [`Workspace::largest_error`](#workspacelargest_error) |
| [`Workspace::sums`](#workspacesums) |
| [`Pair::key`](#pairkey) |
| [`Pair::gauss_points`](#pairgauss_points) |
| [`Pair::kronrod_points`](#pairkronrod_points) |
| [`Pair::name`](#pairname) |
| [`Integral::is_converged`](#integralis_converged) |
| [`Status::ier`](#statusier) |
| [`batch::gauss_legendre_batch`](#batchgauss_legendre_batch) |
| [`batch::trapezoid_batch`](#batchtrapezoid_batch) |
| [`batch::simpson_batch`](#batchsimpson_batch) |
| [`batch::batch_kernel`](#batchbatch_kernel) |

`VERSION` is the crate version. `GAUSS_LEGENDRE_ORDERS` lists the supported orders.

### gauss_legendre

**In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

**Call:**

```rust,ignore
pub fn gauss_legendre<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    n: u32,
) -> Result<T, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `n`: type `u32`; unit count. Number of points. 1–20, 24, 32, 40, 48, 64, 96, or 128.

**Result:** `Result<T, Error<T>>`: the integral in I. There is no error estimate.

`Error<T>` has two variants. `InvalidInput` has `reason: &'static str`, a message with no unit.
`NonFiniteValue` has `x: T` in X and `value: T` in Y. They record the failed call.
The enum is non-exhaustive. Include a fallback arm when you match it.

**Errors:** `InvalidInput`: choose a listed order and finite limits. `NonFiniteValue`: correct the closure so that it returns finite values.

**Example:**

```rust
use ricemath_quad::gauss_legendre;
fn main() {
    let energy = gauss_legendre(|t: f64| t * t, 0.0, 1.0, 8).unwrap();
    println!("energy = {energy:.6} J");
}
```

```text
energy = 0.333333 J
```

**Method:** It sums `f` at the Gauss-Legendre points, each times its weight.

### gauss_kronrod

**In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

**Call:**

```rust,ignore
pub fn gauss_kronrod<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    pair: Pair,
) -> Result<RuleEstimate<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `pair`: type `Pair`; unit none. Gauss-Kronrod rule. One of the six variants below.

**Result:** `Result<RuleEstimate<T>, Error<T>>`: one rule estimate with these fields.

`Pair` has six variants: `Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51`, and `Gk61`.
Their Gauss/Kronrod point counts are 7/15, 10/21, 15/31, 20/41, 25/51, and 30/61.
`Pair::ALL` lists them in this order. The counts have no unit.

Field of `RuleEstimate<T>`:

- `result`: type `T`; unit I. Kronrod integral estimate.
- `abserr`: type `T`; unit I. Estimated absolute error.
- `resabs`: type `T`; unit I. Estimate of the integral of the absolute curve value.
- `resasc`: type `T`; unit I. Estimate of the integral of the absolute difference from the mean curve value.
- `evaluations`: type `u32`; unit count. Calls of `f`; zero for equal ends.

**Errors:** `InvalidInput`: supply finite limits. `NonFiniteValue`: correct the closure so that it returns finite values.

**Example:**

```rust
use ricemath_quad::{gauss_kronrod, Pair};
fn main() {
    let energy =
        gauss_kronrod(|t: f64| t * t, 0.0, 1.0, Pair::Gk21).unwrap();
    println!(
        "energy = {:.6} J; calls = {}",
        energy.result, energy.evaluations
    );
}
```

```text
energy = 0.333333 J; calls = 21
```

**Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

### qag

**In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

**Call:**

```rust,ignore
pub fn qag<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F,
    a: T,
    b: T,
    pair: Pair,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.
- `work`: type `&mut Workspace<T, N>`; unit count. Storage for at most `N` parts. Fixed capacity; no allocation.
- `pair`: type `Pair`; unit none. Gauss-Kronrod rule. One of the six variants below.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

An adaptive method puts more work where the curve is hard. `Options<T>` has these public fields.
Start with `Options::default()` and change the fields that you need. The struct is non-exhaustive.

- `epsabs`: type `T`; unit I. Accepted absolute error; finite and at least zero.
- `epsrel`: type `T`; unit none. Accepted relative error; finite and at least zero.
- `max_evaluations`: type `u32`; unit count. Largest number of calls; at least one.

`Integral<T>` has these fields.

- `value`: type `T`; unit I. Best integral estimate.
- `abserr`: type `T`; unit I. Estimated absolute error.
- `evaluations`: type `u32`; unit count. Calls of the curve function.
- `steps`: type `u32`; unit count. Final number of parts; refinement levels for Romberg and double exponential methods.
- `status`: type `Status`; unit none. Reason the method stopped.

`Status` is non-exhaustive. Its variants are `Converged`, `SubdivisionLimit`, `Roundoff`,
`BadIntegrand`, `NoConvergence`, `Divergent`, and `EvaluationLimit`.
See [Errors](#errors) for their meanings and corrections.
`Workspace<T, N>` has no public fields. It stores up to `N` parts, with a default of 50.
A routine clears the workspace at the start. It leaves the final parts there for inspection.

**Errors:** `InvalidInput { reason }`: correct non-finite limits or invalid options. `NonFiniteValue { x, value }`: change the closure or split the interval so that each returned value is finite. A nonconverged status still returns `Ok`; see [Errors](#errors).

**Example:**

```rust
use ricemath_quad::{qag, Options, Pair, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut work = Workspace::<f64, 50>::new();
    let area =
        qag(|t: f64| t * t, 0.0, 1.0, Pair::Gk21, &options, &mut work)
            .unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 0.333333; converged = true
```

**Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).

### qags

**In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

**Call:**

```rust,ignore
pub fn qags<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.
- `work`: type `&mut Workspace<T, N>`; unit count. Storage for at most `N` parts. Fixed capacity; no allocation.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput { reason }`: correct non-finite limits or invalid options. `NonFiniteValue { x, value }`: change the closure or split the interval so that each returned value is finite. A nonconverged status still returns `Ok`; see [Errors](#errors).

**Example:**

```rust
use ricemath_quad::{qags, Options, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut work = Workspace::<f64, 50>::new();
    let area =
        qags(|t: f64| t * t, 0.0, 1.0, &options, &mut work).unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 0.333333; converged = true
```

**Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).

### qagp

**In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough. It is in the module `qags`, not at the crate root.

**Call:**

```rust,ignore
pub fn qagp<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F,
    a: T,
    b: T,
    points: &[T],
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.
- `work`: type `&mut Workspace<T, N>`; unit count. Storage for at most `N` parts. Fixed capacity; no allocation.
- `points`: type `&[T]`; unit X. Known rough points. Finite; strictly inside, in order from `a` to `b`; fewer than `N`.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput { reason }`: correct non-finite limits or invalid options. `NonFiniteValue { x, value }`: change the closure or split the interval so that each returned value is finite. A nonconverged status still returns `Ok`; see [Errors](#errors). `InvalidInput` also requires you to correct unordered, outside, or excess break points.

**Example:**

```rust
use ricemath_quad::{Options, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut work = Workspace::<f64, 50>::new();
    let area = ricemath_quad::qags::qagp(
        |t: f64| t * t,
        0.0,
        1.0,
        &[0.5],
        &options,
        &mut work,
    )
    .unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 0.333333; converged = true
```

**Method:** It starts with one piece for each gap between the points, then splits and extrapolates as `qags` does (QUADPACK `dqagp`).

### qagi

**In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

**Call:**

```rust,ignore
pub fn qagi<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. At least one infinite; distinct; no NaN; either order.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.
- `work`: type `&mut Workspace<T, N>`; unit count. Storage for at most `N` parts. Fixed capacity; no allocation.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: correct options and limits to meet the input table. `NonFiniteValue`: make the closure finite at every point tried, including distant tail points. Check the returned status as well.

**Example:**

```rust
use ricemath_quad::{qagi, Options, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut work = Workspace::<f64, 50>::new();
    let area = qagi(
        |x: f64| 1.0 / (1.0 + x) / (1.0 + x),
        0.0,
        f64::INFINITY,
        &options,
        &mut work,
    )
    .unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 1.000000; converged = true
```

**Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).

### tanh_sinh

**In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

**Call:**

```rust,ignore
pub fn tanh_sinh<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput { reason }`: correct non-finite limits or invalid options. `NonFiniteValue { x, value }`: change the closure or split the interval so that each returned value is finite. A nonconverged status still returns `Ok`; see [Errors](#errors).

**Example:**

```rust
use ricemath_quad::{tanh_sinh, Options};
fn main() {
    let options = Options::<f64>::default();
    let area = tanh_sinh(|t: f64| t * t, 0.0, 1.0, &options).unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 0.333333; converged = true
```

**Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.

### exp_sinh

**In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

**Call:**

```rust,ignore
pub fn exp_sinh<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Ends of the interval. Exactly one infinite; no NaN; either order.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: correct options and limits to meet the input table. `NonFiniteValue`: make the closure finite at every point tried, including distant tail points. Check the returned status as well.

**Example:**

```rust
use ricemath_quad::{exp_sinh, Options};
fn main() {
    let options = Options::<f64>::default();
    let area = exp_sinh(
        |x: f64| 1.0 / (1.0 + x) / (1.0 + x),
        0.0,
        f64::INFINITY,
        &options,
    )
    .unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 1.000000; converged = true
```

**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### sinh_sinh

**In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

**Call:**

```rust,ignore
pub fn sinh_sinh<T: Float, F: FnMut(T) -> T>(
    f: F,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Return finite values at each point tried.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: correct the options. `NonFiniteValue`: make the closure finite at all tried points, including zero and both tails. Check the returned status as well.

**Example:**

```rust
use ricemath_quad::{sinh_sinh, Options};
fn main() {
    let options = Options::<f64>::default();
    let area =
        sinh_sinh(|x: f64| 1.0 / (1.0 + x * x), &options).unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 3.141593; converged = true
```

**Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### ooura_sin

**In plain words:** Adds up `f(x)` times `sin(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / x`.

**Call:**

```rust,ignore
pub fn ooura_sin<T: Float, F: FnMut(T) -> T>(
    f: F,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve that multiplies the wave. Finite at each point above 0 and fading for large `x`.
- `omega`: type `T`; unit rad/X. Finite and above 0.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use `omega` finite and above 0, and valid options. `NonFiniteValue`: make the closure finite at all tried points.

**Example:**

```rust
use ricemath_quad::{ooura::ooura_sin, Options};
fn main() {
    let options = Options::<f64>::default();
    let area = ooura_sin(|x: f64| 1.0 / x, 1.0, &options).unwrap();
    println!("area = {:.6}", area.value);
}
```

```text
area = 1.570796
```

**Method:** It changes the variable with the double exponential map of Ooura and uses a trapezoid sum; the error estimate is the difference of two levels.

### ooura_cos

**In plain words:** Adds up `f(x)` times `cos(omega * x)` from zero to infinity. Use it when `f` fades slowly, like `1 / (1 + x * x)`.

**Call:**

```rust,ignore
pub fn ooura_cos<T: Float, F: FnMut(T) -> T>(
    f: F,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve that multiplies the wave. Finite at each point above 0 and fading for large `x`.
- `omega`: type `T`; unit rad/X. Finite and above 0.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use `omega` finite and above 0, and valid options. `NonFiniteValue`: make the closure finite at all tried points.

**Example:**

```rust
use ricemath_quad::{ooura::ooura_cos, Options};
fn main() {
    let options = Options::<f64>::default();
    let area =
        ooura_cos(|x: f64| 1.0 / (1.0 + x * x), 1.0, &options)
            .unwrap();
    println!("area = {:.6}", area.value);
}
```

```text
area = 0.577864
```

**Method:** It changes the variable with the double exponential map of Ooura and uses a trapezoid sum; the error estimate is the difference of two levels.

### filon_sin

**In plain words:** Adds up `f(x)` times `sin(omega * x)` over a finite range. Use it for a fast wave where a plain rule would need very many points.

**Call:**

```rust,ignore
pub fn filon_sin<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve that multiplies the wave. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Finite ends of the range; `a > b` gives the negative.
- `omega`: type `T`; unit rad/X. Finite; zero is allowed.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use finite limits and `omega`, and valid options. `NonFiniteValue`: make the closure finite at all tried points.

**Example:**

```rust
use ricemath_quad::{filon::filon_sin, Options};
fn main() {
    let options = Options::<f64>::default();
    let area = filon_sin(|x: f64| x, 0.0, 1.0, 10.0, &options).unwrap();
    println!("area = {:.6}", area.value);
}
```

```text
area = 0.078467
```

**Method:** It replaces `f` on each piece by a degree 4 polynomial and integrates it times the wave exactly; a piece is split when the estimates differ.

### filon_cos

**In plain words:** Adds up `f(x)` times `cos(omega * x)` over a finite range. With `omega = 0` it is the plain integral of `f`.

**Call:**

```rust,ignore
pub fn filon_cos<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    omega: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve that multiplies the wave. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Finite ends of the range; `a > b` gives the negative.
- `omega`: type `T`; unit rad/X. Finite; zero is allowed.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use finite limits and `omega`, and valid options. `NonFiniteValue`: make the closure finite at all tried points.

**Example:**

```rust
use ricemath_quad::{filon::filon_cos, Options};
fn main() {
    let options = Options::<f64>::default();
    let area =
        filon_cos(|_| 1.0_f64, 0.0, 1.0, 100.0, &options)
            .unwrap();
    println!("area = {:.6}", area.value);
}
```

```text
area = -0.005064
```

**Method:** It replaces `f` on each piece by a degree 4 polynomial and integrates it times the wave exactly; a piece is split when the estimates differ.

### cauchy_pv

**In plain words:** Adds up the area under `f(x) / (x - c)` from `a` to `b` when the curve goes to infinity at `c` and the two sides cancel (the principal value). It is in the module `principal_value`.

**Call:**

```rust,ignore
pub fn cauchy_pv<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F,
    a: T,
    b: T,
    c: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Function without the factor `1 / (x - c)`. Return finite values at each point tried.
- `a`, `b`: type `T`; unit X. Finite ends of the range, `a < b`.
- `c`: type `T`; unit X. Finite pole; not equal to `a` or `b`. Outside the range it gives an ordinary integral.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.
- `work`: type `&mut Workspace<T, N>`; unit none. Memory for the pieces.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use finite `a`, `b` and `c` with `a < b` and `c` not at an end, and valid options. `NonFiniteValue`: make the closure finite at all tried points.

**Example:**

```rust
use ricemath_quad::{
    principal_value::cauchy_pv, Options, Workspace,
};
fn main() {
    let options = Options::<f64>::default();
    let mut work = Workspace::<f64, 50>::new();
    let r = cauchy_pv(
        |_| 1.0_f64, 0.0, 1.0, 0.25, &options, &mut work,
    )
    .unwrap();
    println!("value = {:.6}", r.value);
}
```

```text
value = 1.098612
```

**Method:** It integrates `(f(c + t) - f(c - t)) / t` for `t` from 0 to the distance of the nearer end, and the rest as an ordinary integral, both with [qags](#qags).

### cauchy_pv_infinite

**In plain words:** Adds up the area under `f(x) / (x - c)` over the whole line as a principal value. It is in the module `principal_value`.

**Call:**

```rust,ignore
pub fn cauchy_pv_infinite<T: Float, F: FnMut(T) -> T, const N: usize>(
    f: F,
    c: T,
    options: &Options<T>,
    work: &mut Workspace<T, N>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Function without the factor `1 / (x - c)`. Return finite values at each point tried.
- `c`: type `T`; unit X. Finite pole.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.
- `work`: type `&mut Workspace<T, N>`; unit none. Memory for the pieces.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use a finite `c` and valid options. `NonFiniteValue`: make the closure finite at all tried points.

**Example:**

```rust
use ricemath_quad::{
    principal_value::cauchy_pv_infinite, Options, Workspace,
};
fn main() {
    let options = Options::<f64>::default();
    let mut work = Workspace::<f64, 50>::new();
    let r = cauchy_pv_infinite(
        |x: f64| 1.0 / (1.0 + x * x), 0.5, &options, &mut work,
    )
    .unwrap();
    println!("value = {:.6}", r.value);
}
```

```text
value = -1.256637
```

**Method:** It integrates `(f(c + t) - f(c - t)) / t` for `t` from 0 to infinity with [qagi](#qagi).

### cubature

**In plain words:** Adds up a function of 2 to 8 variables over a box, and splits the box where the estimate of the error is largest.

**Call:**

```rust,ignore
pub fn cubature<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    lower: &[T],
    upper: &[T],
    options: &Options<T>,
    boxes: &mut [CubBox<T>],
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(&[T]) -> T`; unit X → Y. Function of the point. Finite at each point that is tried.
- `lower`: type `&[T]`; unit X. Lower corner, 2 to 8 numbers. A limit may be minus infinity.
- `upper`: type `&[T]`; unit X. Upper corner, same length. A limit may be plus infinity.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget.
- `boxes`: type `&mut [CubBox<T>]`; unit boxes. Your memory for the list of boxes; at least 1.

**Result:** `Result<Integral<T>, Error<T>>`. The fields are the same as in [qag](#qag); `steps` counts boxes. `value` and `abserr` use the unit of `f` times the box volume; counts and status have no unit.

**Errors:** `InvalidInput`: use 2 to 8 limits in each of `lower` and `upper`, no NaN limit, a nonempty `boxes` and valid options with room for one rule application. `NonFiniteValue`: make `f` finite at all tried points. A full `boxes` or the call budget gives the best value and a status other than `Converged`.

**Example:**

```rust
use ricemath_quad::cubature::{cubature, CubBox};
use ricemath_quad::Options;
fn main() {
    let mut boxes = vec![CubBox::<f64>::new(); 200];
    let options = Options::<f64>::default();
    let area = cubature(
        |x: &[f64]| (x[0] + x[1]).exp(),
        &[0.0, 0.0],
        &[1.0, 1.0],
        &options,
        &mut boxes,
    )
    .unwrap();
    println!("value = {:.6}", area.value);
}
```

```text
value = 2.952492
```

**Method:** It applies a rule of degree 7 with an embedded rule of degree 5 on a box, and splits the box with the largest error along the axis with the largest fourth difference. The error of a box is the gap between the two rules.

### genz_malik_rule

**In plain words:** Gives the points and weights of the rule that [cubature](#cubature) uses, for one number of dimensions.

**Call:**

```rust,ignore
pub fn genz_malik_rule<T: Float>(
    n: usize,
) -> Result<GenzMalikRule<T>, Error<T>>;
```

**Inputs:**

- `n`: type `usize`; unit dimensions. Number of dimensions, 2 to 8.

**Result:** `Result<GenzMalikRule<T>, Error<T>>`. The squared radii and the weights of the rule; all have no unit.

**Errors:** `InvalidInput`: use `n` from 2 to 8.

**Example:**

```rust
use ricemath_quad::cubature::genz_malik_rule;
fn main() {
    let rule = genz_malik_rule::<f64>(3).unwrap();
    println!("c = {:.6}", rule.c);
}
```

```text
c = 0.473684
```

**Method:** It solves the moment equations of the monomials up to degree 6 for the weights.

### genz_malik_box

**In plain words:** Applies the rule of degree 7 and 5 once on a box and tells how far off the value may be.

**Call:**

```rust,ignore
pub fn genz_malik_box<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    lower: &[T],
    upper: &[T],
) -> Result<BoxEstimate<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(&[T]) -> T`; unit X → Y. Function of the point.
- `lower`: type `&[T]`; unit X. Finite lower corner, 2 to 8 numbers.
- `upper`: type `&[T]`; unit X. Finite upper corner, same length.

**Result:** `Result<BoxEstimate<T>, Error<T>>`. `value` and `error` use the unit of `f` times the box volume; `axis` and `evaluations` have no unit.

**Errors:** `InvalidInput`: use 2 to 8 finite limits in each of `lower` and `upper`. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::genz_malik_box;
fn main() {
    let r = genz_malik_box(
        |x: &[f64]| x[0] * x[1],
        &[0.0, 0.0],
        &[1.0, 2.0],
    )
    .unwrap();
    println!("value = {:.6}, calls = {}", r.value, r.evaluations);
}
```

```text
value = 1.000000, calls = 17
```

**Method:** It applies the rule of degree 7 and the rule of degree 5 once; the gap between them is the error estimate.

### nested2

**In plain words:** Adds up `f(x, y)` for `x` between two numbers and `y` between two limits that are functions of `x`.

**Call:**

```rust,ignore
pub fn nested2<T, F, G, H, const N: usize, const M: usize>(
    f: F,
    a: T,
    b: T,
    lower: G,
    upper: H,
    options: &Options<T>,
    outer: &mut Workspace<T, N>,
    inner: &mut Workspace<T, M>,
) -> Result<Integral<T>, Error<T>>
where
    F: FnMut(T, T) -> T,
    G: FnMut(T) -> T,
    H: FnMut(T) -> T;
```

**Inputs:**

- `f`: type `F: FnMut(T, T) -> T`; unit X, X → Y. Function of `x` and `y`.
- `a`, `b`: type `T`; unit X. Finite ends of the `x` range.
- `lower`, `upper`: type `G`, `H: FnMut(T) -> T`; unit X → X. Finite limits of `y` for each `x`.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget for each level.
- `outer`, `inner`: type `&mut Workspace<T, N>`, `&mut Workspace<T, M>`; unit subintervals. Your memory for the two levels.

**Result:** `Result<Integral<T>, Error<T>>`. The fields are the same as in [qag](#qag); `evaluations` counts calls of `f`. `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use finite `a`, `b` and finite limits from the two functions, and valid options. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::nested2;
use ricemath_quad::{Options, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut outer = Workspace::<f64, 50>::new();
    let mut inner = Workspace::<f64, 50>::new();
    let r = nested2(
        |x: f64, y: f64| x * y,
        0.0,
        1.0,
        |_| 0.0,
        |x| x,
        &options,
        &mut outer,
        &mut inner,
    )
    .unwrap();
    println!("value = {:.6}", r.value);
}
```

```text
value = 0.125000
```

**Method:** It integrates over `y` for each `x` that the outer integration tries, both with the Gauss-Kronrod pair of 21 points.

### nested3

**In plain words:** Adds up `f(x, y, z)` where `y` and `z` have limits that depend on the outer variables.

**Call:**

```rust,ignore
pub fn nested3<
    T, F, G1, H1, G2, H2,
    const N: usize, const M: usize, const K: usize,
>(
    f: F,
    a: T,
    b: T,
    ylo: G1,
    yhi: H1,
    zlo: G2,
    zhi: H2,
    options: &Options<T>,
    outer: &mut Workspace<T, N>,
    middle: &mut Workspace<T, M>,
    inner: &mut Workspace<T, K>,
) -> Result<Integral<T>, Error<T>>
where
    F: FnMut(T, T, T) -> T,
    G1: FnMut(T) -> T,
    H1: FnMut(T) -> T,
    G2: FnMut(T, T) -> T,
    H2: FnMut(T, T) -> T;
```

**Inputs:**

- `f`: type `F: FnMut(T, T, T) -> T`; unit X, X, X → Y. Function of `x`, `y` and `z`.
- `a`, `b`: type `T`; unit X. Finite ends of the `x` range.
- `ylo`, `yhi`: type `G1`, `H1: FnMut(T) -> T`; unit X → X. Finite limits of `y`.
- `zlo`, `zhi`: type `G2`, `H2: FnMut(T, T) -> T`; unit X, X → X. Finite limits of `z`.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget for each level.
- `outer`, `middle`, `inner`: type `&mut Workspace<T, N>`, `&mut Workspace<T, M>`, `&mut Workspace<T, K>`; unit subintervals. Your memory for the three levels.

**Result:** `Result<Integral<T>, Error<T>>`. The fields are the same as in [qag](#qag); `evaluations` counts calls of `f`. `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput`: use finite `a`, `b` and finite limits from the four functions, and valid options. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::nested3;
use ricemath_quad::{Options, Workspace};
fn main() {
    let options = Options::<f64>::default();
    let mut w1 = Workspace::<f64, 20>::new();
    let mut w2 = Workspace::<f64, 20>::new();
    let mut w3 = Workspace::<f64, 20>::new();
    let r = nested3(
        |_, _, _| 1.0,
        0.0,
        1.0,
        |_| 0.0,
        |x| x,
        |_, _| 0.0,
        |_, y| y,
        &options,
        &mut w1,
        &mut w2,
        &mut w3,
    )
    .unwrap();
    println!("value = {:.6}", r.value);
}
```

```text
value = 0.166667
```

**Method:** It nests three integrations with the Gauss-Kronrod pair of 21 points.

### triangle_sym2

**In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.

**Call:**

```rust,ignore
pub fn triangle_sym2<T: Float, F: FnMut(T, T) -> T>(
    f: F,
    v: [[T; 2]; 3],
) -> Result<T, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T, T) -> T`; unit X, X → Y. Function of the point.
- `v`: type `[[T; 2]; 3]`; unit X. The three corners, each `[x, y]`. Finite.

**Result:** `Result<T, Error<T>>`. The value of the integral, in the unit of `f` times the area or the volume.

**Errors:** `InvalidInput`: use finite corners. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::triangle_sym2;
fn main() {
    let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let v = triangle_sym2(|x: f64, y: f64| x * y, corners).unwrap();
    println!("value = {:.6}", v);
}
```

```text
value = 0.041667
```

**Method:** It uses the middle of each edge with equal weights; it is exact for degree 2.

### tetrahedron_sym2

**In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.

**Call:**

```rust,ignore
pub fn tetrahedron_sym2<T: Float, F: FnMut(T, T, T) -> T>(
    f: F,
    v: [[T; 3]; 4],
) -> Result<T, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T, T, T) -> T`; unit X, X, X → Y. Function of the point.
- `v`: type `[[T; 3]; 4]`; unit X. The four corners, each `[x, y, z]`. Finite.

**Result:** `Result<T, Error<T>>`. The value of the integral, in the unit of `f` times the area or the volume.

**Errors:** `InvalidInput`: use finite corners. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::tetrahedron_sym2;
fn main() {
    let corners = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let f = |x: f64, y: f64, z: f64| x + y + z;
    let v = tetrahedron_sym2(f, corners).unwrap();
    println!("value = {:.6}", v);
}
```

```text
value = 0.125000
```

**Method:** It uses four symmetric points with equal weights; it is exact for degree 2.

### triangle_gauss

**In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.

**Call:**

```rust,ignore
pub fn triangle_gauss<T: Float, F: FnMut(T, T) -> T>(
    f: F,
    v: [[T; 2]; 3],
    order: u32,
) -> Result<T, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T, T) -> T`; unit X, X → Y. Function of the point.
- `v`: type `[[T; 2]; 3]`; unit X. The three corners, each `[x, y]`. Finite.
- `order`: type `u32`; unit points. Points in each direction; an order of `GAUSS_LEGENDRE_ORDERS`.

**Result:** `Result<T, Error<T>>`. The value of the integral, in the unit of `f` times the area or the volume.

**Errors:** `InvalidInput`: use finite corners and an order that has a table. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::triangle_gauss;
fn main() {
    let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let f = |x: f64, y: f64| x * x * y;
    let v = triangle_gauss(f, corners, 3).unwrap();
    println!("value = {:.6}", v);
}
```

```text
value = 0.016667
```

**Method:** It maps the unit square onto the triangle and uses Gauss-Legendre in both directions; it is exact up to degree `2 * order - 2`.

### tetrahedron_gauss

**In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.

**Call:**

```rust,ignore
pub fn tetrahedron_gauss<T: Float, F: FnMut(T, T, T) -> T>(
    f: F,
    v: [[T; 3]; 4],
    order: u32,
) -> Result<T, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T, T, T) -> T`; unit X, X, X → Y. Function of the point.
- `v`: type `[[T; 3]; 4]`; unit X. The four corners, each `[x, y, z]`. Finite.
- `order`: type `u32`; unit points. Points in each direction; an order of `GAUSS_LEGENDRE_ORDERS`.

**Result:** `Result<T, Error<T>>`. The value of the integral, in the unit of `f` times the area or the volume.

**Errors:** `InvalidInput`: use finite corners and an order that has a table. `NonFiniteValue`: make `f` finite at all tried points.

**Example:**

```rust
use ricemath_quad::cubature::tetrahedron_gauss;
fn main() {
    let corners = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let f = |x: f64, y: f64, z: f64| x * y * z;
    let v = tetrahedron_gauss(f, corners, 3).unwrap();
    println!("value = {:.6}", v);
}
```

```text
value = 0.001389
```

**Method:** It maps the unit cube onto the tetrahedron and uses Gauss-Legendre in all directions; it is exact up to degree `2 * order - 3`.

### romberg

**In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

**Call:**

```rust,ignore
pub fn romberg<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Finite at all tried points, including both ends.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

Romberg uses at most 20 refinement levels.

**Errors:** `InvalidInput { reason }`: correct non-finite limits or invalid options. `NonFiniteValue { x, value }`: change the closure or split the interval so that each returned value is finite. A nonconverged status still returns `Ok`; see [Errors](#errors).

**Example:**

```rust
use ricemath_quad::{romberg, Options};
fn main() {
    let options = Options::<f64>::default();
    let area = romberg(|t: f64| t * t, 0.0, 1.0, &options).unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 0.333333; converged = true
```

**Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.

### adaptive_simpson

**In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

**Call:**

```rust,ignore
pub fn adaptive_simpson<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Integral<T>, Error<T>>;
```

**Inputs:**

- `f`: type `F: FnMut(T) -> T`; unit X → Y. Curve to integrate. Finite at all tried points, including both ends.
- `a`, `b`: type `T`; unit X. Ends of the interval. Finite; either order; equal ends give zero without calls.
- `options`: type `&Options<T>`; unit mixed. Accuracy and call budget. Valid fields as described below.

**Result:** `Result<Integral<T>, Error<T>>`. On success, the fields are the same as in [qag](#qag). `value` and `abserr` use I; counts and status have no unit.

**Errors:** `InvalidInput { reason }`: correct non-finite limits or invalid options. `NonFiniteValue { x, value }`: change the closure or split the interval so that each returned value is finite. A nonconverged status still returns `Ok`; see [Errors](#errors).

**Example:**

```rust
use ricemath_quad::{adaptive_simpson, Options};
fn main() {
    let options = Options::<f64>::default();
    let area =
        adaptive_simpson(|t: f64| t * t, 0.0, 1.0, &options).unwrap();
    assert!(area.is_converged());
    println!(
        "area = {:.6}; converged = {}",
        area.value,
        area.is_converged()
    );
}
```

```text
area = 0.333333; converged = true
```

**Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

### trapezoid

**In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

**Call:**

```rust,ignore
pub fn trapezoid<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values. At least one; all finite.
- `dx`: type `T`; unit X. Space between samples. Finite; zero and negative values allowed.

**Result:** `Result<T, Error<T>>`: the area in I. One sample gives zero. There is no error estimate.

**Errors:** `InvalidInput`: supply nonempty finite samples and finite spacing.

**Example:**

```rust
use ricemath_quad::trapezoid;
fn main() {
    let power = [0.0_f64, 1.0, 2.0]; // watts, sampled in seconds
    let energy = trapezoid(&power, 1.0).unwrap();
    println!("energy = {energy:.6} J");
}
```

```text
energy = 2.000000 J
```

**Method:** It joins the values with straight lines and adds the areas of the strips.

### trapezoid_x

**In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

**Call:**

```rust,ignore
pub fn trapezoid_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values. At least one; all finite.
- `x`: type `&[T]`; unit X. Coordinates in supplied order. Finite; same length as `y`; repeats and decreasing values allowed.

**Result:** `Result<T, Error<T>>`: the area in I. One sample gives zero. There is no error estimate.

**Errors:** `InvalidInput`: supply nonempty finite samples and finite spacing with equal list lengths.

**Example:**

```rust
use ricemath_quad::trapezoid_x;
fn main() {
    let power = [0.0_f64, 1.0, 2.0]; // watts, sampled in seconds
    let energy = trapezoid_x(&[0.0, 1.0, 2.0], &power).unwrap();
    println!("energy = {energy:.6} J");
}
```

```text
energy = 2.000000 J
```

**Method:** It joins the values with straight lines and adds the areas of the strips.

### simpson

**In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

**Call:**

```rust,ignore
pub fn simpson<T: Float>(y: &[T], dx: T) -> Result<T, Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values. At least one; all finite.
- `dx`: type `T`; unit X. Space between samples. Finite; zero and negative values allowed.

**Result:** `Result<T, Error<T>>`: the area in I. One sample gives zero. There is no error estimate.

Two samples use the trapezoid rule. Odd sample counts use Simpson panels. Even counts of at least four samples use the scipy Cartwright correction on the last interval.

**Errors:** `InvalidInput`: supply nonempty finite samples and finite spacing.

**Example:**

```rust
use ricemath_quad::simpson;
fn main() {
    let power = [0.0_f64, 1.0, 2.0]; // watts, sampled in seconds
    let energy = simpson(&power, 1.0).unwrap();
    println!("energy = {energy:.6} J");
}
```

```text
energy = 2.000000 J
```

**Method:** It fits a parabola through each group of three values and adds the areas.

### sampled::weights_trapezoid_x

**In plain words:** Gives the weight of each measured value in the trapezoid area, so that the area is the sum of weight times value. Use it to reuse the weights for many value lists or for uncertainty.

**Call:**

```text
pub fn weights_trapezoid_x<T: Float>(x: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `out`: type `&mut [T]`; unit X. Output weights. Same length as `x`.

**Result:** `Result<(), Error<T>>`: `out[i]` holds the weight of sample `i`. End samples get half a strip; inner samples get half the sum of the two strips next to them.

**Errors:** `InvalidInput`: supply finite positions that rise strictly, and an output slice of the same length.

**Example:**

```rust
use ricemath_quad::sampled::weights_trapezoid_x;
fn main() {
    let mut w = [0.0_f64; 3];
    weights_trapezoid_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
    println!("{w:?}");
}
```

```text
[0.5, 1.5, 1.0]
```

**Method:** It adds half of each strip width to the two samples at the ends of the strip.

### sampled::cumulative_trapezoid_x

**In plain words:** Gives the running area under measured values at uneven positions. Use it to see how much has built up at each reading, such as energy so far.

**Call:**

```text
pub fn cumulative_trapezoid_x<T: Float>(x: &[T], y: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `out`: type `&mut [T]`; unit I (Y times X). Output. Same length as `x`.

**Result:** `Result<(), Error<T>>`: `out[0]` is zero and `out[i]` is the trapezoid area from `x[0]` to `x[i]`.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::cumulative_trapezoid_x;
fn main() {
    let mut out = [0.0_f64; 3];
    let x = [0.0, 1.0, 3.0];
    cumulative_trapezoid_x(&x, &[1.0, 2.0, 4.0], &mut out).unwrap();
    println!("{out:?}");
}
```

```text
[0.0, 1.5, 7.5]
```

**Method:** It adds one strip at a time: width times the mean of the two values.

### sampled::cumulative_trapezoid

**In plain words:** Gives the running area under measured values that are the same distance apart. Use it for readings taken every second, to see the total so far.

**Call:**

```text
pub fn cumulative_trapezoid<T: Float>(y: &[T], dx: T, out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values. At least one; finite.
- `dx`: type `T`; unit X. Space between samples. Finite; zero and negative values allowed.
- `out`: type `&mut [T]`; unit I (Y times X). Output. Same length as `y`.

**Result:** `Result<(), Error<T>>`: `out[0]` is zero and `out[i] = out[i-1] + dx (y[i-1] + y[i]) / 2`.

**Errors:** `InvalidInput`: supply nonempty finite samples, a finite `dx` and an output slice of the same length.

**Example:**

```rust
use ricemath_quad::sampled::cumulative_trapezoid;
fn main() {
    let mut out = [0.0_f64; 3];
    cumulative_trapezoid(&[0.0, 1.0, 2.0], 1.0, &mut out).unwrap();
    println!("{out:?}");
}
```

```text
[0.0, 0.5, 2.0]
```

**Method:** It adds one strip at a time: `dx` times the mean of the two values.

### sampled::weights_simpson_x

**In plain words:** Gives the weight of each measured value in Simpson's rule for uneven positions. Use it to reuse the weights or to find the uncertainty of the area.

**Call:**

```text
pub fn weights_simpson_x<T: Float>(x: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `out`: type `&mut [T]`; unit X. Output weights. Same length as `x`.

**Result:** `Result<(), Error<T>>`: weights `w` so that the area is the sum of `w[i] y[i]`. Two points give the trapezoid weights.

**Errors:** `InvalidInput`: supply finite positions that rise strictly, and an output slice of the same length.

**Example:**

```rust
use ricemath_quad::sampled::weights_simpson_x;
fn main() {
    let mut w = [0.0_f64; 3];
    weights_simpson_x(&[0.0, 1.0, 3.0], &mut w).unwrap();
    println!("{w:?}");
}
```

```text
[0.0, 2.25, 0.75]
```

**Method:** It integrates the parabola through each group of three points over two strips. With an odd number of strips, the last strip alone uses the parabola through the last three points.

### sampled::simpson_x

**In plain words:** Adds up the area under measured values at uneven positions with a rule that follows curves. Use it when the data is smooth and the readings are not evenly spaced.

**Call:**

```text
pub fn simpson_x<T: Float>(x: &[T], y: &[T]) -> Result<T, Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.

**Result:** `Result<T, Error<T>>`: the area in I (Y times X). It is exact for a parabola.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::simpson_x;
fn main() {
    let x = [0.0_f64, 1.0, 3.0];
    let area = simpson_x(&x, &[0.0, 1.0, 9.0]).unwrap();
    println!("{area}");
}
```

```text
9
```

**Method:** It sums the weights of `weights_simpson_x` times the values.

### sampled::cumulative_simpson_x

**In plain words:** Gives the running area under measured values at uneven positions with a rule that follows curves. Use it to see the total so far when the data is smooth.

**Call:**

```text
pub fn cumulative_simpson_x<T: Float>(x: &[T], y: &[T], out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `out`: type `&mut [T]`; unit I (Y times X). Output. Same length as `x`.

**Result:** `Result<(), Error<T>>`: `out[0]` is zero and `out[i]` is the area from `x[0]` to `x[i]`. It is exact for a parabola.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::cumulative_simpson_x;
fn main() {
    let mut out = [0.0_f64; 3];
    let x = [0.0, 1.0, 3.0];
    cumulative_simpson_x(&x, &[0.0, 1.0, 9.0], &mut out).unwrap();
    println!("{:.6} {:.6}", out[1], out[2]);
}
```

```text
0.333333 9.000000
```

**Method:** Strip `i` (from `x[i]` to `x[i+1]`, `i >= 1`) uses the parabola through `x[i-1]`, `x[i]` and `x[i+1]`. The first strip uses the parabola through the first three points. Two points use the trapezoid rule.

### sampled::weights_between

**In plain words:** Gives the weights for the area between two positions that need not be measured positions. Use it to integrate over a part of the data, such as a time window.

**Call:**

```text
pub fn weights_between<T: Float>(x: &[T], a: T, b: T, out: &mut [T]) -> Result<(), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `a`: type `T`; unit X. Lower limit. Not below `x[0]`; below `b`.
- `b`: type `T`; unit X. Upper limit. Not above the last position.
- `out`: type `&mut [T]`; unit X. Output weights. Same length as `x`.

**Result:** `Result<(), Error<T>>`: weights for the area of the straight-line interpolation from `a` to `b`. A cut point shares its weight between its two neighbours.

**Errors:** `InvalidInput`: supply limits with `x[0] <= a < b <= x[n-1]` and the checks of `weights_trapezoid_x`.

**Example:**

```rust
use ricemath_quad::sampled::weights_between;
fn main() {
    let mut w = [0.0_f64; 3];
    weights_between(&[0.0, 1.0, 3.0], 0.5, 2.0, &mut w).unwrap();
    println!("{w:?}");
}
```

```text
[0.125, 1.125, 0.25]
```

**Method:** For each strip it integrates the straight line between the two values over the part of the strip inside `a` to `b`.

### sampled::trapezoid_x_u

**In plain words:** Gives the trapezoid area and its uncertainty when each measured value has an independent uncertainty. Use it to report a result with its error.

**Call:**

```text
pub fn trapezoid_x_u<T: Float>(x: &[T], y: &[T], u_y: &[T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.

**Result:** `Result<(T, T), Error<T>>`: the area and its standard uncertainty, `sqrt(sum w_i^2 u_i^2)`.

**Errors:** `InvalidInput`: supply equal-length slices, finite values, non-negative uncertainties and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::trapezoid_x_u;
fn main() {
    let x = [0.0_f64, 1.0, 3.0];
    let y = [1.0, 2.0, 4.0];
    let (i, u) = trapezoid_x_u(&x, &y, &[0.1; 3]).unwrap();
    println!("{i} {u:.6}");
}
```

```text
7.5 0.187083
```

**Method:** The area is a weighted sum of the values, so the uncertainty follows exactly from the weights.

### sampled::trapezoid_u

**In plain words:** Gives the trapezoid area of values on an even grid and its uncertainty when each value has an independent uncertainty.

**Call:**

```text
pub fn trapezoid_u<T: Float>(y: &[T], u_y: &[T], dx: T) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.
- `dx`: type `T`; unit X. Distance between values; finite.

**Result:** `Result<(T, T), Error<T>>`: the same area as `trapezoid` and its standard uncertainty.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and non-negative uncertainties.

**Example:**

```rust
use ricemath_quad::sampled::trapezoid_u;
fn main() {
    let y = [1.0_f64, 2.0, 4.0];
    let (i, u) = trapezoid_u(&y, &[0.1; 3], 1.0).unwrap();
    println!("{i} {u:.6}");
}
```

```text
4.5 0.122474
```

**Method:** The area is a weighted sum of the values, so the uncertainty follows exactly from the weights.

### sampled::simpson_u

**In plain words:** Gives the Simpson area of values on an even grid and its uncertainty when each value has an independent uncertainty.

**Call:**

```text
pub fn simpson_u<T: Float>(y: &[T], u_y: &[T], dx: T) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `y`: type `&[T]`; unit Y. Measured values; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.
- `dx`: type `T`; unit X. Distance between values; finite.

**Result:** `Result<(T, T), Error<T>>`: the same area as `simpson` and its standard uncertainty.

**Errors:** `InvalidInput`: supply equal-length slices, finite values and non-negative uncertainties.

**Example:**

```rust
use ricemath_quad::sampled::simpson_u;
fn main() {
    let y = [0.0_f64, 1.0, 4.0];
    let (i, u) = simpson_u(&y, &[0.1; 3], 1.0).unwrap();
    println!("{i} {u:.6}");
}
```

```text
2.6666666666666665 0.141421
```

**Method:** The area is a weighted sum of the values, so the uncertainty follows exactly from the weights.

### sampled::simpson_x_u

**In plain words:** Gives the Simpson area at uneven positions and its uncertainty for independent value uncertainties. Use it for smooth data when you must report the error.

**Call:**

```text
pub fn simpson_x_u<T: Float>(x: &[T], y: &[T], u_y: &[T], work: &mut [T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.
- `work`: type `&mut [T]`; unit X. Memory for the weights. Same length as `x`.

**Result:** `Result<(T, T), Error<T>>`: the area and its standard uncertainty.

**Errors:** `InvalidInput`: the checks of `simpson_x` and `trapezoid_x_u`, and a `work` slice of the wrong length.

**Example:**

```rust
use ricemath_quad::sampled::simpson_x_u;
fn main() {
    let mut work = [0.0_f64; 3];
    let x = [0.0, 1.0, 3.0];
    let y = [0.0, 1.0, 9.0];
    let (i, u) = simpson_x_u(&x, &y, &[0.1; 3], &mut work).unwrap();
    println!("{i} {u:.6}");
}
```

```text
9 0.237171
```

**Method:** It computes the weights of `weights_simpson_x` in `work`, then the weighted sums.

### sampled::integral_u_cov

**In plain words:** Gives an area and its uncertainty when the errors of the measured values are linked. Use it when you know the covariance matrix of the values.

**Call:**

```text
pub fn integral_u_cov<T: Float>(weights: &[T], y: &[T], cov: &[T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `weights`: type `&[T]`; unit X. Weights of the rule. Finite.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `weights`; finite.
- `cov`: type `&[T]`; unit Y squared. Covariance matrix, row by row, `n * n` values. Symmetric, positive semidefinite.

**Result:** `Result<(T, T), Error<T>>`: the area `sum w y` and its uncertainty `sqrt(w' V w)`.

**Errors:** `InvalidInput`: supply matching lengths, finite values, a non-negative diagonal and a matrix that is not clearly indefinite.

**Example:**

```rust
use ricemath_quad::sampled::integral_u_cov;
fn main() {
    let cov = [1.0_f64; 4];
    let w = [0.5, 0.5];
    let (i, u) = integral_u_cov(&w, &[1.0, 3.0], &cov).unwrap();
    println!("{i} {u}");
}
```

```text
2 1
```

**Method:** It evaluates the quadratic form of the weights and the covariance matrix.

### sampled::integral_u_with_common

**In plain words:** Gives an area and its uncertainty when each value has its own error and all values share one more error. Use it for a common calibration error.

**Call:**

```text
pub fn integral_u_with_common<T: Float>(weights: &[T], y: &[T], u_y: &[T], u_common: T) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `weights`: type `&[T]`; unit X. Weights of the rule. Finite.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `weights`; finite.
- `u_y`: type `&[T]`; unit Y. Independent uncertainty of each value. Same length; finite; not negative.
- `u_common`: type `T`; unit Y. Shared uncertainty of all values. Finite; not negative.

**Result:** `Result<(T, T), Error<T>>`: the area and `sqrt(sum w_i^2 u_i^2 + (u_common sum w_i)^2)`.

**Errors:** `InvalidInput`: supply matching lengths, finite values and non-negative uncertainties.

**Example:**

```rust
use ricemath_quad::sampled::integral_u_with_common;
fn main() {
    let w = [0.5_f64, 0.5];
    let y = [1.0, 3.0];
    let uy = [0.0; 2];
    let (i, u) = integral_u_with_common(&w, &y, &uy, 0.1).unwrap();
    println!("{i} {u:.3}");
}
```

```text
2 0.100
```

**Method:** The shared error moves all values together, so it adds the square of `u_common` times the sum of the weights.

### sampled::trapezoid_xy_u

**In plain words:** Gives the trapezoid area and its uncertainty when both the positions and the values are uncertain. Use it when the clock or the scale also has an error.

**Call:**

```text
pub fn trapezoid_xy_u<T: Float>(x: &[T], u_x: &[T], y: &[T], u_y: &[T]) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `u_x`: type `&[T]`; unit X. Standard uncertainty of each position. Same length; finite; not negative.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.

**Result:** `Result<(T, T), Error<T>>`: the area and its uncertainty. All errors are independent.

**Errors:** `InvalidInput`: supply equal-length slices, finite values, non-negative uncertainties and positions that rise strictly.

**Example:**

```rust
use ricemath_quad::sampled::trapezoid_xy_u;
fn main() {
    let (x, u_x) = ([0.0_f64, 1.0], [0.1, 0.1]);
    let y = [1.0, 1.0];
    let (i, u) = trapezoid_xy_u(&x, &u_x, &y, &[0.0; 2]).unwrap();
    println!("{i} {u:.6}");
}
```

```text
1 0.141421
```

**Method:** The slope of the area with respect to each position is `-(y0+y1)/2` at the first position, `(y[i-1]-y[i+1])/2` inside and `(y[n-2]+y[n-1])/2` at the last position.

### sampled::peak_area_with_baseline

**In plain words:** Gives the area of a peak above a straight baseline, with its uncertainty. Use it for a peak in a chromatogram or a spectrum.

**Call:**

```text
pub fn peak_area_with_baseline<T: Float>(x: &[T], y: &[T], u_y: &[T], i_start: usize, i_end: usize, n_base: usize) -> Result<(T, T), Error<T>>;
```

**Inputs:**

- `x`: type `&[T]`; unit X. Positions. At least two; finite; strictly rising.
- `y`: type `&[T]`; unit Y. Measured values. Same length as `x`; finite.
- `u_y`: type `&[T]`; unit Y. Standard uncertainty of each value. Same length; finite; not negative.
- `i_start`: type `usize`; unit index. First sample of the peak. Below `i_end`.
- `i_end`: type `usize`; unit index. Last sample of the peak. Below `x.len()`.
- `n_base`: type `usize`; unit count. Samples in each baseline group. At least one; both groups must lie inside the data.

**Result:** `Result<(T, T), Error<T>>`: the trapezoid area of `y` minus the baseline from `x[i_start]` to `x[i_end]`, and its exact uncertainty.

**Errors:** `InvalidInput`: supply indices in range, `n_base >= 1`, a baseline window inside the data and the checks of `trapezoid_x_u`.

**Example:**

```rust
use ricemath_quad::sampled::peak_area_with_baseline;
fn main() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [1.0, 1.0, 3.0, 1.0, 1.0];
    let uy = [0.1; 5];
    let (a, u) = peak_area_with_baseline(&x, &y, &uy, 1, 3, 1).unwrap();
    println!("{a} {u:.6}");
}
```

```text
2 0.122474
```

**Method:** The baseline is the line through the mean position and mean value of the `n_base` samples that end at `i_start` and of the `n_base` samples that start at `i_end`. The area is a weighted sum of the values, so the uncertainty is exact.

### EpsilonTable::push

**In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.

**Call:**

```rust,ignore
pub fn push(&mut self, value: T) -> Extrapolation<T>;
```

**Inputs:**

- `self`: type `&mut EpsilonTable<T>`; unit sequence. Table for one sequence. Use terms in order.
- `value`: type `T`; unit sequence. Next term. Supply a finite term.

**Result:** `Extrapolation<T>`: `value: T` is the guessed limit; `abserr: T` is the estimated absolute error. Both use sequence units. `T::MAX` means unknown.

`EpsilonTable<T>` has no public fields. The condensed table can shrink during extrapolation.

**Errors:** No `Result` error. Non-finite terms are not rejected; use finite terms.

**Example:**

```rust
use ricemath_quad::EpsilonTable;
fn main() {
    let mut table = EpsilonTable::<f64>::new();
    table.push(1.5);
    table.push(1.25);
    let estimate = table.push(1.125);
    println!(
        "limit = {:.6}; error unknown = {}",
        estimate.value,
        estimate.abserr == f64::MAX
    );
}
```

```text
limit = 1.000000; error unknown = true
```

**Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms so far.

### Options::validate

**In plain words:** Checks the accuracy settings before you use them. Use it when you build settings from user input.

**Call:**

```rust,ignore
pub fn validate(&self) -> Result<(), Error<T>>;
```

**Inputs:**

- `self`: type `&Options<T>`; unit mixed. Accuracy settings. See the fields under qag and the tolerance floor under Errors.

**Result:** `Result<(), Error<T>>`: `Ok(())` means valid; no unit.

**Errors:** `InvalidInput { reason }`: correct negative or non-finite tolerances, a zero call budget, or relative tolerance below the floor when `epsabs` is zero.

**Example:**

```rust
use ricemath_quad::Options;
fn main() {
    let options = Options::<f32>::default();
    println!("valid = {}", options.validate().is_ok());
}
```

```text
valid = true
```

**Method:** It compares each field with its range.

### Options::tolerance

**In plain words:** Tells you the largest error that the settings accept for a given value. Use it to compare an error estimate with the goal.

**Call:**

```rust,ignore
pub fn tolerance(&self, v: T) -> T;
```

**Inputs:**

- `self`: type `&Options<T>`; unit mixed. Accuracy settings. Validate first.
- `v`: type `T`; unit I. Integral estimate. Finite.

**Result:** `T` in I: the larger of `epsabs` and `epsrel * abs(v)`.

**Errors:** None. This method does not validate the settings.

**Example:**

```rust
use ricemath_quad::Options;
fn main() {
    let options = Options::<f64>::default();
    println!("tolerance = {:.10}", options.tolerance(2.0));
}
```

```text
tolerance = 0.0000000298
```

**Method:** It takes the larger of the absolute and the scaled relative tolerance.

### EpsilonTable::new

**In plain words:** Creates an empty table for one sequence.

**Call:**

```rust,ignore
pub fn new() -> Self;
```

**Inputs:**

- `T`, `N` (workspace only): type type, `usize`; unit none, count. Number type and fixed capacity. `T` is `f32` or `f64`; `N` can be zero.

**Result:** Self: an empty `EpsilonTable<T>` with no public fields.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::EpsilonTable;
fn main() {
    let table = EpsilonTable::<f64>::new();
    println!("empty = {}", table.is_empty());
}
```

```text
empty = true
```

**Method:** It fills fixed storage with zero values.

### EpsilonTable::len

**In plain words:** Tells you how many entries are in the condensed sequence table.

**Call:**

```rust,ignore
pub fn len(&self) -> usize;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `usize`, count: current table length; it can shrink after extrapolation.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::EpsilonTable;
fn main() {
    let mut table = EpsilonTable::<f64>::new();
    table.append(1.5);
    println!("entries = {}", table.len());
}
```

```text
entries = 1
```

**Method:** It reads the current table length.

### EpsilonTable::is_empty

**In plain words:** Tells you whether the sequence table has no entries.

**Call:**

```rust,ignore
pub fn is_empty(&self) -> bool;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `bool`, no unit: true when the table length is zero.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::EpsilonTable;
fn main() {
    let table = EpsilonTable::<f32>::new();
    println!("empty = {}", table.is_empty());
}
```

```text
empty = true
```

**Method:** It compares the table length with zero.

### EpsilonTable::append

**In plain words:** Stores the next sequence term without estimating the limit.

**Call:**

```rust,ignore
pub fn append(&mut self, value: T);
```

**Inputs:**

- `self`: type `&mut Self`; unit none. Existing object. Any constructed object.
- `value`: type `T`; unit sequence. Next term. Finite; supply in sequence order.

**Result:** `()`, no unit: updates the table without returning an estimate.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::EpsilonTable;
fn main() {
    let mut table = EpsilonTable::<f64>::new();
    table.append(1.5);
    println!("entries = {}", table.len());
}
```

```text
entries = 1
```

**Method:** It stores the term and discards the oldest two entries if the 50-entry limit is reached.

### Workspace::new

**In plain words:** Creates fixed storage for the parts of an interval.

**Call:**

```rust,ignore
pub fn new() -> Self;
```

**Inputs:**

- `T`, `N` (workspace only): type type, `usize`; unit none, count. Number type and fixed capacity. `T` is `f32` or `f64`; `N` can be zero.

**Result:** Self: an empty `Workspace<T, N>` with no public fields.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Workspace;
fn main() {
    let work = Workspace::<f64, 50>::new();
    println!("capacity = {}; used = {}", work.capacity(), work.len());
}
```

```text
capacity = 50; used = 0
```

**Method:** It initializes an array of `N` empty parts.

### Workspace::capacity

**In plain words:** Tells you the largest number of parts that the workspace can hold.

**Call:**

```rust,ignore
pub fn capacity(&self) -> usize;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `usize`, count: `N`, unchanged by integration.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Workspace;
fn main() {
    let work = Workspace::<f32, 50>::new();
    println!("capacity = {}", work.capacity());
}
```

```text
capacity = 50
```

**Method:** It returns the fixed capacity `N`.

### Workspace::len

**In plain words:** Tells you the number of parts now stored in the workspace.

**Call:**

```rust,ignore
pub fn len(&self) -> usize;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `usize`, count: from zero to `N`.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Workspace;
fn main() {
    let work = Workspace::<f64, 50>::new();
    println!("used = {}", work.len());
}
```

```text
used = 0
```

**Method:** It reads the stored part count.

### Workspace::is_empty

**In plain words:** Tells you whether the workspace has no stored parts.

**Call:**

```rust,ignore
pub fn is_empty(&self) -> bool;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `bool`, no unit: true when the used part count is zero.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Workspace;
fn main() {
    let work = Workspace::<f64, 50>::new();
    println!("empty = {}", work.is_empty());
}
```

```text
empty = true
```

**Method:** It compares the used part count with zero.

### Workspace::clear

**In plain words:** Removes the stored parts so that you can reuse the workspace.

**Call:**

```rust,ignore
pub fn clear(&mut self);
```

**Inputs:**

- `self`: type `&mut Self`; unit none. Existing object. Any constructed object.

**Result:** `()`, no unit: the used length becomes zero; capacity stays the same.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::{Options, Workspace, qags};
fn main() {
    let mut work = Workspace::<f64, 50>::new();
    qags(|x| x * x, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    work.clear();
    println!("used = {}; capacity = {}", work.len(), work.capacity());
}
```

```text
used = 0; capacity = 50
```

**Method:** It sets the used part count to zero.

### Workspace::segments

**In plain words:** Gives you the parts retained by the last integration.

**Call:**

```rust,ignore
pub fn segments(&self) -> &[Segment<T>];
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `&[Segment<T>]`: borrowed stored parts; see their fields below.

Field of `Segment<T>`:

- `a`, `b`: type `T`; unit X. Ends of the part.
- `result`: type `T`; unit I. Integral estimate for the part.
- `abserr`: type `T`; unit I. Absolute error estimate for the part.
- `level`: type `u32`; unit count. Number of splits that made the part.

For QAGI the parts use transformed coordinates, rather than the original infinite range.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::{Options, Workspace, qags};
fn main() {
    let mut work = Workspace::<f64, 50>::new();
    qags(|x| x * x, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    println!("parts = {}", work.segments().len());
}
```

```text
parts = 1
```

**Method:** It borrows the used prefix of the storage array.

### Workspace::largest_error

**In plain words:** Finds the stored part with the largest estimated error.

**Call:**

```rust,ignore
pub fn largest_error(&self) -> Option<usize>;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `Option<usize>`, index: first largest error, or `None` for empty storage.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::{Options, Workspace, qags};
fn main() {
    let mut work = Workspace::<f64, 50>::new();
    qags(|x| x * x, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    println!("largest error index = {:?}", work.largest_error());
}
```

```text
largest error index = Some(0)
```

**Method:** It compares the error estimates in index order.

### Workspace::sums

**In plain words:** Adds the stored integral values and their estimated errors.

**Call:**

```rust,ignore
pub fn sums(&self) -> (T, T);
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `(T, T)` in I: integral sum and absolute error sum; both zero when empty.

QAGI applies reversed-limit signs only to the returned integral. Its stored sums can have a different sign.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::{Options, Workspace, qags};
fn main() {
    let mut work = Workspace::<f64, 50>::new();
    qags(|x| x * x, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    println!("sum = {:.6}", work.sums().0);
}
```

```text
sum = 0.333333
```

**Method:** It adds both fields in index order; extrapolated QAGS or QAGI results can differ.

### Pair::key

**In plain words:** Gives the QUADPACK code for a Gauss-Kronrod pair.

**Call:**

```rust,ignore
pub fn key(self) -> u32;
```

**Inputs:**

- `self`: type `Self`; unit none. Existing object. Any constructed object.

**Result:** `u32`, no unit: key from 1 to 6, in `Pair::ALL` order.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Pair;
fn main() {
    println!("key = {}", Pair::Gk21.key());
}
```

```text
key = 2
```

**Method:** It maps the pair variant to its QUADPACK key.

### Pair::gauss_points

**In plain words:** Tells you the number of points in the smaller Gauss rule.

**Call:**

```rust,ignore
pub fn gauss_points(self) -> u32;
```

**Inputs:**

- `self`: type `Self`; unit none. Existing object. Any constructed object.

**Result:** `u32`, count: 7, 10, 15, 20, 25, or 30.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Pair;
fn main() {
    println!("Gauss points = {}", Pair::Gk21.gauss_points());
}
```

```text
Gauss points = 10
```

**Method:** It maps the pair to its Gauss point count.

### Pair::kronrod_points

**In plain words:** Tells you the number of points in the larger Kronrod rule.

**Call:**

```rust,ignore
pub fn kronrod_points(self) -> u32;
```

**Inputs:**

- `self`: type `Self`; unit none. Existing object. Any constructed object.

**Result:** `u32`, count: 15, 21, 31, 41, 51, or 61.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Pair;
fn main() {
    println!("Kronrod points = {}", Pair::Gk21.kronrod_points());
}
```

```text
Kronrod points = 21
```

**Method:** It calculates twice the Gauss point count plus one.

### Pair::name

**In plain words:** Gives a short name for the Gauss-Kronrod pair.

**Call:**

```rust,ignore
pub fn name(self) -> &'static str;
```

**Inputs:**

- `self`: type `Self`; unit none. Existing object. Any constructed object.

**Result:** `&'static str`, no unit: the pair label.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Pair;
fn main() {
    println!("pair = {}", Pair::Gk21.name());
}
```

```text
pair = gk21
```

**Method:** It maps the pair variant to a fixed text label.

### Integral::is_converged

**In plain words:** Tells you whether the integral result met the requested tolerance.

**Call:**

```rust,ignore
pub fn is_converged(&self) -> bool;
```

**Inputs:**

- `self`: type `&Self`; unit none. Existing object. Any constructed object.

**Result:** `bool`, no unit: true only for `Status::Converged`.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::{qags, Options, Workspace};
fn main() {
    let area = qags(
        |x: f64| x * x,
        0.0,
        1.0,
        &Options::default(),
        &mut Workspace::<_, 50>::new(),
    )
    .unwrap();
    println!("converged = {}", area.is_converged());
}
```

```text
converged = true
```

**Method:** It compares the stored status with `Converged`; it does not recompute the error.

### Status::ier

**In plain words:** Gives the QUADPACK code for the reason that integration stopped.

**Call:**

```rust,ignore
pub fn ier(self) -> u32;
```

**Inputs:**

- `self`: type `Self`; unit none. Existing object. Any constructed object.

**Result:** `u32`, no unit: codes 0–5; both subdivision and evaluation limits map to 1.

**Errors:** None. The method returns no `Result` error.

**Example:**

```rust
use ricemath_quad::Status;
fn main() {
    println!(
        "converged code = {}; budget code = {}",
        Status::Converged.ier(),
        Status::EvaluationLimit.ier()
    );
}
```

```text
converged code = 0; budget code = 1
```

**Method:** It maps each status to the closest QUADPACK code.

### batch::gauss_legendre_batch

**In plain words:** Applies one Gauss-Legendre rule to many intervals in one call.

**Call:**

```rust,ignore
pub fn gauss_legendre_batch<T: Float, F: FnMut(usize, &[T], &mut [T])>(
    f: F,
    a: &[T],
    b: &[T],
    n: u32,
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError>;
```

**Inputs:**

- `out`: type `&mut [Result<T, Error<T>>]`; unit I. One output per interval or series. Must match the number of lanes.
- `f`: type `F: FnMut(usize, &[T], &mut [T])`; unit X → Y. Writes values for the supplied points. Equal slice lengths, at most 64; use `first + i` for lane parameters.
- `a`, `b`: type `&[T]`; unit X. One pair of ends per lane. Equal lengths; finite limits per lane.
- `n`: type `u32`; unit count. One order for all lanes. A supported Gauss-Legendre order.

**Result:** `Result<(), BatchError>`, no unit: writes one `Result<T, Error<T>>` per lane to `out`; each successful value uses I.

`BatchError` is non-exhaustive. `LengthMismatch` has `argument: &'static str`, `expected: usize`,
and `found: usize`. They name the wrong argument and the required and supplied counts.
`SampleLayout` has `len: usize` and `series: usize`. They give the sample count and requested series count.
All these fields have no physical unit. Shape errors are detected before any lane is calculated.
`Ok(())` means that the shape was valid. Check each `out[k]` for a lane error.

**Errors:** `BatchError::LengthMismatch`: make `b` and `out` as long as `a`. Each `out[k]` can also hold `InvalidInput` for an unsupported order or non-finite limits, or `NonFiniteValue` for a non-finite callback value. Correct that lane and check every output.

**Example:**

```rust
fn main() {
    let mut out = [Ok(0.0_f64); 2];
    ricemath_quad::batch::gauss_legendre_batch(
        |_, times, values| {
            for (t, p) in times.iter().zip(values) {
                *p = t * t;
            }
        },
        &[0.0, 0.0],
        &[1.0, 2.0],
        8,
        &mut out,
    )
    .unwrap();
    println!(
        "energy = {:.6}, {:.6} J",
        out[0].unwrap(),
        out[1].unwrap()
    );
}
```

```text
energy = 0.333333, 2.666667 J
```

**Method:** It applies the scalar Gauss-Legendre operation order to each lane.

### batch::trapezoid_batch

**In plain words:** Applies the trapezoid rule to many equally spaced series in one call.

**Call:**

```rust,ignore
pub fn trapezoid_batch<T: Float>(
    y: &[T],
    series: usize,
    dx: &[T],
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError>;
```

**Inputs:**

- `out`: type `&mut [Result<T, Error<T>>]`; unit I. One output per interval or series. Must match the number of lanes.
- `y`: type `&[T]`; unit Y. All series at sample 0, then all at sample 1, and so on. Length divisible by `series`; finite samples per lane.
- `series`: type `usize`; unit count. Number of series. Zero only with empty samples and outputs.
- `dx`: type `&[T]`; unit X. One sample spacing per series. Length equals `series`; each spacing finite.

**Result:** `Result<(), BatchError>`, no unit: writes one `Result<T, Error<T>>` per lane to `out`; each successful value uses I.

**Errors:** `BatchError::SampleLayout`: make the sample count divisible by `series`; zero series requires empty data. `BatchError::LengthMismatch`: give one spacing and output per series. Each lane can hold `InvalidInput` for no samples, non-finite samples, or non-finite spacing. Correct the named input and check every output.

**Example:**

```rust
fn main() {
    let mut out = [Ok(0.0_f64); 2];
    // Two power series: [0, 1, 2] W and [0, 2, 4] W.
    ricemath_quad::batch::trapezoid_batch(
        &[0.0, 0.0, 1.0, 2.0, 2.0, 4.0],
        2,
        &[1.0, 1.0],
        &mut out,
    )
    .unwrap();
    println!(
        "energy = {:.6}, {:.6} J",
        out[0].unwrap(),
        out[1].unwrap()
    );
}
```

```text
energy = 2.000000, 4.000000 J
```

**Method:** It applies the scalar trapezoid rule to each series in the same arithmetic order.

### batch::simpson_batch

**In plain words:** Applies the simpson rule to many equally spaced series in one call.

**Call:**

```rust,ignore
pub fn simpson_batch<T: Float>(
    y: &[T],
    series: usize,
    dx: &[T],
    out: &mut [Result<T, Error<T>>],
) -> Result<(), BatchError>;
```

**Inputs:**

- `out`: type `&mut [Result<T, Error<T>>]`; unit I. One output per interval or series. Must match the number of lanes.
- `y`: type `&[T]`; unit Y. All series at sample 0, then all at sample 1, and so on. Length divisible by `series`; finite samples per lane.
- `series`: type `usize`; unit count. Number of series. Zero only with empty samples and outputs.
- `dx`: type `&[T]`; unit X. One sample spacing per series. Length equals `series`; each spacing finite.

**Result:** `Result<(), BatchError>`, no unit: writes one `Result<T, Error<T>>` per lane to `out`; each successful value uses I.

**Errors:** `BatchError::SampleLayout`: make the sample count divisible by `series`; zero series requires empty data. `BatchError::LengthMismatch`: give one spacing and output per series. Each lane can hold `InvalidInput` for no samples, non-finite samples, or non-finite spacing. Correct the named input and check every output.

**Example:**

```rust
fn main() {
    let mut out = [Ok(0.0_f64); 2];
    // Two power series: [0, 1, 2] W and [0, 2, 4] W.
    ricemath_quad::batch::simpson_batch(
        &[0.0, 0.0, 1.0, 2.0, 2.0, 4.0],
        2,
        &[1.0, 1.0],
        &mut out,
    )
    .unwrap();
    println!(
        "energy = {:.6}, {:.6} J",
        out[0].unwrap(),
        out[1].unwrap()
    );
}
```

```text
energy = 2.000000, 4.000000 J
```

**Method:** It applies the scalar simpson rule to each series in the same arithmetic order.

### batch::batch_kernel

**In plain words:** Tells you which arithmetic kernel the batch functions use.

**Call:**

```rust,ignore
pub fn batch_kernel() -> &'static str;
```

**Inputs:**

- No arguments.

**Result:** `&'static str`, no unit: `scalar`, `x86-64-v3 avx2`, or `aarch64 neon`.

**Errors:** None.

**Example:**

```rust
fn main() {
    println!(
        "known kernel = {}",
        matches!(
            ricemath_quad::batch::batch_kernel(),
            "scalar" | "x86-64-v3 avx2" | "aarch64 neon"
        )
    );
}
```

```text
known kernel = true
```

**Method:** It reports the selected batch kernel.

#### Batch API and SIMD

The batch kernels are scalar by default. To use SIMD, run `cargo add ricemath-quad --features simd`.
Only the opt-in `simd` feature compiles the unsafe architecture kernels.

- `gauss_legendre_batch` applies one rule to many intervals. The callback calculates up to 64 lanes at once.
- `trapezoid_batch` and `simpson_batch` integrate many series of equal length in sample-major layout.
- Shape errors are the typed `BatchError`. The crate finds them before it calculates a lane.
- The results have the same bits as the scalar rules.
- Kernels: x86-64-v3 AVX2 (selected at run time), aarch64 NEON, and scalar on other targets. Set `RICEMATH_QUAD_BATCH_KERNEL=scalar` to force the scalar kernel.
- The measured speed-ups are in [docs/benchmarks.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/benchmarks.md).

## Errors

The integration functions return `Result<_, Error<T>>`. `EpsilonTable::push` returns an estimate directly.

- `Error::InvalidInput { reason }`: invalid limits or options, an unsupported Gauss-Legendre order, empty samples, nonfinite samples or spacing, or `x` and `y` of different lengths.
- `Error::NonFiniteValue { x, value }`: the closure returned NaN or infinity at a sample point.
- `Ok(Integral)` can have a status that is not converged: `SubdivisionLimit`, `Roundoff`, `BadIntegrand`, `NoConvergence`, `Divergent` or `EvaluationLimit`. It holds the best available value, but its error estimate is less reliable. Check `is_converged()` or `status`.

Finite-range routines require finite limits. QAGI requires at least one infinite limit.
Exp-sinh requires exactly one infinite limit. NaN limits and equal infinities are invalid.
If you reverse valid limits, the value changes sign. Equal finite limits return zero and do not call the closure.
Sample rules accept negative or zero spacing. `trapezoid_x` accepts repeated or decreasing coordinates.
One sample returns zero. Simpson with two samples uses the trapezoid rule.

Tolerances must be finite and not negative. `max_evaluations` must be positive.
When `epsabs` is zero, `epsrel` must be at least `max(50 * T::EPSILON, 0.5e-28)`.
The stop rule is `abserr <= max(epsabs, epsrel * abs(value))`.
The defaults are `epsabs = epsrel = 1.49e-8` for `f64` and `3.45e-4` for `f32`, and `max_evaluations = 100_000`.
See [Options](https://github.com/ricemath/ricemath-quad/blob/main/src/options.rs).
A full workspace returns `SubdivisionLimit`. Set its capacity with `Workspace::<T, N>`.

| Status | Meaning | What to try |
| --- | --- | --- |
| `Converged` | The estimate meets the tolerance. | Use the result after checking that the method fits the problem. |
| `SubdivisionLimit` | The workspace is full. | Use a larger workspace or split at known rough points. |
| `Roundoff` | Rounding prevents the requested accuracy. | Relax the tolerance or use `f64`. |
| `BadIntegrand` | The curve is too difficult at some points. | Split the range or use a method suited to its singularities. |
| `NoConvergence` | Extrapolation did not converge. | Split the range or try another method. |
| `Divergent` | The integral may diverge or converge too slowly. | Check that a finite integral exists and handle tails separately. |
| `EvaluationLimit` | The next step exceeds the call budget. | Increase `max_evaluations` or split the problem. |

## Number types

All scalar routines support `f32` and `f64` through the sealed `Float` trait.
A sealed trait prevents other crates from adding number types.
Set the type on the closure, the samples or the options.
For `no_std` use, disable the default `std` feature with `default-features = false`.
The crate allocates nothing and forbids unsafe code in the default build. Transcendental math uses `libm`.

Arithmetic uses the caller type throughout. An `f32` integration is not calculated in `f64` and cast at the end.
Tables start as `f64` constants and convert once to the caller type.
The double exponential pi constants also convert before use.
Your closure has its own rounding error. Attainable accuracy depends on the number type.

Exact inputs: `trapezoid_batch_ratio` and `simpson_batch_ratio` take integers and exact ratios such as `(1, 3)`. A ratio is rounded to `f64` one time, and an integer that `f64` cannot hold is an error, not a rounded value: `(1, 3).to_f64()` gives `Some(0.3333333333333333)`, and `9_007_199_254_740_993_i64.to_f64()` gives `None`. The list of the number forms is in `docs/number-forms.tsv`.

## Accuracy

- The high-precision comparison uses mpmath at 60 digits. For adaptive routines it gives a high-precision reference for the integral. For fixed and sampled rules it gives a high-precision value of the rule at the float nodes or samples. Thus it does not guarantee the error of a fixed rule against the integral.
- A second comparison uses separate references: scipy for adaptive and sampled routines, Gauss rule comparisons for fixed rules, and mpmath Shanks for sequences. The [specs](https://github.com/ricemath/ricemath-quad/blob/main/spec/) define each route.
- The property checks cover counts, limits, reversed intervals, additivity and error estimates where the spec says so. These are tested properties, not universal guarantees.
- The [validation report](https://github.com/ricemath/ricemath-quad/blob/main/docs/validation-report.json) records each type separately: 58 rows per fixed rule and per QAG/QAGS/tanh-sinh, 24 QAGI, 19 exp-sinh, 5 sinh-sinh, 48 Romberg/adaptive Simpson, 64 trapezoid/Simpson, 40 uneven trapezoid and 7 sequences. It also has one `f64` entry for each function of the cubature, oscillating-integral and principal-value modules; their reference data holds no `f32` rows. A documented function that has no reference rows is not in the report; `tests/validation_report_coverage.rs` lists it with a reason.
- For example, QAGS converges on 57/58 rows for each type: f64 has 57 required and 0 extra; f32 has 28 required and 29 extra. `max_o_ratio` is the error divided by the comparison tolerance on the rows that the comparison checks. It is not a relative error and not a promised accuracy.

The largest recorded error divided by its comparison tolerance is below 1 for every entry of the report, for `f64` and for `f32`.
These are scaled errors, not absolute errors or relative errors against every true integral.
Fixed-rule comparisons measure rounding at the rule nodes. They do not bound the error of the rule against the integral.

## Sources

QAG, QAGS, QAGP, and QAGI follow the public-domain QUADPACK Fortran routines.
The fixed rules use Gauss-Legendre points and the six QUADPACK Gauss-Kronrod pairs.
The double exponential methods change the variable before a trapezoid sum.
Romberg uses Richardson extrapolation; the sequence table uses Wynn epsilon extrapolation.
The sampled Simpson method follows scipy 1.16.3, including its Cartwright end correction.
The sampled trapezoid method joins each pair of values with a straight line.

See [PROVENANCE.md](https://github.com/ricemath/ricemath-quad/blob/main/PROVENANCE.md) for authors, licences, locators, and source-reading states.
The QUADPACK book and the cited papers were not read for the original implementation.
The source-reading record distinguishes direct reading, reading through another source, and no reading.
Full source notices are in [NOTICE](https://github.com/ricemath/ricemath-quad/blob/main/NOTICE).

## Release notes

### 0.1.2 (2026-12-14)

- SIMD kernels require the opt-in `simd` feature. The default uses scalar code and has no unsafe code.
- Plain-language pages explain the library and each function.

### 0.1.1 (2026-12-08)

The crate version is 0.1.1. The functions are the same as in 0.1.0.

### 0.1.0 (2026-12-08)

- First Rust release. Shared types support `f32` and `f64` without allocation.
- Fixed Gauss-Legendre rules with 27 orders and six Gauss-Kronrod pairs.
- Adaptive QAG, QAGS, and QAGI methods, with epsilon extrapolation.
- Tanh-sinh, exp-sinh, and sinh-sinh methods.
- Romberg, adaptive Simpson, and sampled trapezoid and Simpson methods.
- Results checked against independent high-precision references.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-quad/issues).

The [bibliography](https://github.com/ricemath/ricemath-quad/blob/main/docs/bibliography/README.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
