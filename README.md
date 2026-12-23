# ricemath-quad

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | <<cut 1511 chars by kit>>

**Perl:** install the module with `cpanm Math::RiceMath::Quad`. See [docs/perl.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md#install).

**Ada:** add the crate with `alr with ricemath_quad`. See [docs/ada.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md#install).

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds i <<cut 263 chars by kit>>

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

The crate assigns no physical units. Let X mean coordinate units and Y mean integrand units.
Then I = Y × X means integral units (for example, seconds, watts and joules).
Limits, spacing and coordinates use X. Samples and closure outputs use Y.
`abserr` and `epsabs` use I. `epsrel`, counts and rule orders have no dimension.

`T` means either `f32` or `f64`. `F: FnMut(T) -> T` is a closure that can change its own state.
The examples use `f64`. Use `Options::<f32>` and `f32` samples for single precision.
NaN means “not a number”. Finite numbers exclude NaN and both infinities.
Signatures below are declarations. Each Example is a complete program.

- [`gauss_legendre`](#gauss_legendre): returns `Result<T, Error<T>>`: value (I); inputs `f`: X → Y; `a`, `b` (X); `n` (count). [Gauss-Legendre](https://github.com/ricemath/ricemath-quad/blob/main/spec/gauss_legendre.yaml); orders in `GAUSS_ <<cut 36 chars by kit>>
- [`gauss_kronrod`](#gauss_kronrod): returns `Result<RuleEstimate<T>, Error<T>>`: `result`, `abserr`, `resabs`, `resasc` (I); inputs `f`: X → Y; `a`, `b` (X); `Pair`. [Gauss-Kronrod](https://github.com/ricemath/ricemath-quad/blob/main/spec/ <<cut 54 chars by kit>>
- [`qag`](#qag): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); pair, options, workspace. [QUADPACK QAG](https://github.com/ricemath/ricemath-quad/blob/main/spec/qag.yaml); adaptive subdivis <<cut 32 chars by kit>>
- [`qags`](#qags): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options, workspace. [QUADPACK QAGS](https://github.com/ricemath/ricemath-quad/blob/main/spec/qags.yaml); finite range with e <<cut 21 chars by kit>>
- [`qagi`](#qagi): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options, workspace. [QUADPACK QAGI](https://github.com/ricemath/ricemath-quad/blob/main/spec/qagi.yaml); one or two infinite <<cut 8 chars by kit>>
- [`tanh_sinh`](#tanh_sinh): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Tanh-sinh](https://github.com/ricemath/ricemath-quad/blob/main/spec/tanh_sinh.yaml); finite range; endpo <<cut 32 chars by kit>>
- [`exp_sinh`](#exp_sinh): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Exp-sinh](https://github.com/ricemath/ricemath-quad/blob/main/spec/exp_sinh.yaml); exactly one infinite li <<cut 4 chars by kit>>
- [`sinh_sinh`](#sinh_sinh): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; options. [Sinh-sinh](https://github.com/ricemath/ricemath-quad/blob/main/spec/sinh_sinh.yaml); whole real line, no limit argumen <<cut 3 chars by kit>>
- [`romberg`](#romberg): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Romberg](https://github.com/ricemath/ricemath-quad/blob/main/spec/romberg.yaml); trapezoid refinement and Ri <<cut 23 chars by kit>>
- [`adaptive_simpson`](#adaptive_simpson): returns `Result<Integral<T>, Error<T>>`: `value`, `abserr` (I); inputs `f`: X → Y; `a`, `b` (X); options. [Adaptive Simpson](https://github.com/ricemath/ricemath-quad/blob/main/spec/adaptive_simpso <<cut 44 chars by kit>>
- [`trapezoid`](#trapezoid): returns `Result<T, Error<T>>`: value (I); inputs `y` (Y); `dx` (X). [Composite trapezoid](https://github.com/ricemath/ricemath-quad/blob/main/spec/trapezoid.yaml); samples at equal spacing.
- [`trapezoid_x`](#trapezoid_x): returns `Result<T, Error<T>>`: value (I); inputs `x` (X); `y` (Y). [Composite trapezoid](https://github.com/ricemath/ricemath-quad/blob/main/spec/trapezoid_x.yaml); uses the coordinates in the given order.
- [`simpson`](#simpson): returns `Result<T, Error<T>>`: value (I); inputs `y` (Y); `dx` (X). [Composite Simpson](https://github.com/ricemath/ricemath-quad/blob/main/spec/simpson.yaml); scipy's Cartwright correction for even sample counts.
- [`EpsilonTable::push`](#epsilontablepush): returns `Extrapolation<T>`: `value`, `abserr` (sequence units); inputs next sequence value (sequence units). [Wynn epsilon](https://github.com/ricemath/ricemath-quad/blob/main/spec/epsilon_table. <<cut 61 chars by kit>>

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

**Result:** `Result<T, Error<T>>`: the integral
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 54594 bytes)
