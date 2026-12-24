# quad, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/quad.svg)](https://pkg.go.dev/ricemath.com/quad)

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-quad/blob/main/docs/pages/under-construction.md#vb)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

The Go package `quad` is a port of the Rust crate `ricemath-quad`. It uses the Go standard library only. It needs no cgo and no other module.

## Install

Install it with `go get ricemath.com/quad@v0.1.2`. To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-quad.git
cd ricemath-quad/go
go build ./...
go test ./...
```

To use the package in your own module, point your module at the checkout. Replace `/path/to` with the folder of your checkout:

```sh
go mod edit -require=ricemath.com/quad@v0.0.0 -replace=ricemath.com/quad=/path/to/ricemath-quad/go
```

- **Go version:** Go 1.24 or newer (the `go` line of [go.mod](https://github.com/ricemath/ricemath-quad/blob/main/go/go.mod)).
- **Platforms:** any platform that Go supports. The package is pure Go. The tests build it for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.
- **Import line:**

```go
import quad "ricemath.com/quad"
```

## Quick start

This program gets a result. It adds up the area under `1/sqrt(x)` from 0 to 1. The curve blows up at 0, so it uses `QAGS`.

```go
package main

import (
	"fmt"
	"math"

	quad "ricemath.com/quad"
)

func main() {
	work := quad.NewWorkspace[float64](quad.DefaultCapacity)
	r, err := quad.QAGS(func(x float64) float64 { return 1 / math.Sqrt(x) },
		0, 1, quad.DefaultOptions[float64](), work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("qags: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
}
```

```text
qags: 2 Converged evaluations 231 steps 6
```

This program shows an error. The function returns NaN (not a number), so `GaussLegendre` gives an error. The program tests the error with `errors.Is` and reads its detail with `errors.As`.

```go
package main

import (
	"errors"
	"fmt"
	"math"

	quad "ricemath.com/quad"
)

func main() {
	_, err := quad.GaussLegendre(func(float64) float64 { return math.NaN() }, 0, 1, 1)
	fmt.Printf("non-finite value: %t\n", errors.Is(err, quad.ErrNonFiniteValue))
	var detail *quad.NonFiniteValueError[float64]
	if errors.As(err, &detail) {
		fmt.Printf("x = %.12g, value = %.12g\n", detail.X, detail.Value)
		fmt.Printf("error: %s\n", detail)
	}
}
```

```text
non-finite value: true
x = 0.5, value = NaN
error: the integrand returned NaN at x = 0.5
```

The examples in the function sections are not whole programs. Put each one inside a function, with the imports `errors`, `fmt`, `math` and `ricemath.com/quad`.

## Functions

| Name | Use |
|---|---|
| [`QAG`](#qag) | Adaptive Gauss-Kronrod integration |
| [`QAGS`](#qags) | Adaptive integration with extrapolation, for endpoint singularities |
| [`QAGI`](#qagi) | Integration on an infinite range |
| [`QAGP`](#qagp) | Adaptive integration with known rough points inside the range |
| [`TanhSinh`](#tanhsinh) | Tanh-sinh rule |
| [`ExpSinh`](#expsinh) | Exp-sinh rule, for one infinite limit |
| [`SinhSinh`](#sinhsinh) | Sinh-sinh rule |
| [`Romberg`](#romberg) | Romberg integration |
| [`AdaptiveSimpson`](#adaptivesimpson) | Adaptive Simpson rule |
| [`GaussLegendre`](#gausslegendre) | Gauss-Legendre rule of a fixed order |
| [`GaussKronrod`](#gausskronrod) | Gauss-Kronrod rule of a pair |
| [`Trapezoid`](#trapezoid), [`TrapezoidX`](#trapezoidx), [`Simpson`](#simpson) | Rules for sampled data |

Helpers: `DefaultOptions` returns the default settings. `NewWorkspace` makes the workspace for `QAG`, `QAGS`, `QAGI` and `QAGP`. `NewEpsilonTable` makes a table that guesses the limit of a series; its `Push` method takes the next term. `Options.Validate` checks settings. `Options.Tolerance` gives `max(Epsabs, Epsrel * abs(v))`.

Words used below. `X` is the unit of the limits. `Y` is the unit of the function value. An integral has the unit X × Y. `T` is `float64` or `float32`. Each section shows `float64`; for `float32` give `float32` values and use `quad.DefaultOptions[float32]()`.

### `QAG`

- **In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

- **Call:** `func QAG[T Float](f func(T) T, a, b T, pair Pair, opts Options[T], work *Workspace[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `pair` | `Pair` | none | The rule size: `PairGk15`, `PairGk21`, `PairGk31`, `PairGk41`, `PairGk51` or `PairGk61`. | A bigger rule uses more points in each step. |
| `opts` | `Options[T]` | X × Y, none, count | `Epsabs`, `Epsrel` and `MaxEvaluations`. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |
| `work` | `*Workspace[T]` | count | Memory that you own. It holds the steps. | Not nil. Made with `NewWorkspace`. |

- **Result:** An `Integral[T]`. `Value` (`T`, X × Y) is the estimate. `Abserr` (`T`, X × Y) is the error estimate, not a bound. `Evaluations` (`uint32`) counts the calls of `f`. `Steps` (`uint32`) counts the steps. `Status` (`Status`) says why it stopped; `StatusConverged` means success.

- **Errors:** `*InvalidInputError` (`errors.Is(err, quad.ErrInvalidInput)`) when an option is not valid, when the workspace is nil, when `pair` is not valid or when a limit is NaN or infinite: correct that argument. `*NonFiniteValueError[T]` (`errors.Is(err, quad.ErrNonFiniteValue)`) when `f` returns NaN or infinity: make `f` finite on the interval. A nil error can come with a `Status` other than `StatusConverged`: check `r.IsConverged()`.

- **Example:**

```go
work := quad.NewWorkspace[float64](quad.DefaultCapacity)
r, err := quad.QAG(func(x float64) float64 { return x * x }, 0, 1,
	quad.PairGk21, quad.DefaultOptions[float64](), work)
if err != nil {
	panic(err)
}
fmt.Printf("qag: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
```

```text
qag: 0.333333333333 Converged evaluations 21 steps 1
```

- **Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).

### `QAGS`

- **In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

- **Call:** `func QAGS[T Float](f func(T) T, a, b T, opts Options[T], work *Workspace[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |
| `work` | `*Workspace[T]` | count | Memory that you own. | Not nil. |

- **Result:** An `Integral[T]`. `Value` (`T`, X × Y) is the estimate. `Abserr` (`T`, X × Y) is the error estimate, not a bound. `Evaluations` (`uint32`) counts the calls of `f`. `Steps` (`uint32`) counts the steps. `Status` says why it stopped.

- **Errors:** `*InvalidInputError` when an option is not valid, the workspace is nil or a limit is NaN or infinite: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity. Check `r.Status` when the error is nil.

- **Example:**

```go
work := quad.NewWorkspace[float64](quad.DefaultCapacity)
r, err := quad.QAGS(func(x float64) float64 { return math.Log(x) }, 0, 1,
	quad.DefaultOptions[float64](), work)
if err != nil {
	panic(err)
}
fmt.Printf("qags: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
qags: -1 Converged evaluations 231
```

- **Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).

### `QAGI`

- **In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

- **Call:** `func QAGI[T Float](f func(T) T, a, b T, opts Options[T], work *Workspace[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values and fall to zero far out. |
| `a`, `b` | `T` | X | The two ends. Use `math.Inf(1)` or `math.Inf(-1)` for an infinite end. | At least one infinite. They must differ. Not NaN. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |
| `work` | `*Workspace[T]` | count | Memory that you own. | Not nil. |

- **Result:** An `Integral[T]`: `Value`, `Abserr` (both X × Y), `Evaluations`, `Steps` and `Status`, as for `QAG`.

- **Errors:** `*InvalidInputError` when an option is not valid, a limit is NaN, the limits are equal, both limits are finite or the workspace is nil: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
work := quad.NewWorkspace[float64](quad.DefaultCapacity)
r, err := quad.QAGI(func(x float64) float64 { return math.Exp(-x) }, 0, math.Inf(1),
	quad.DefaultOptions[float64](), work)
if err != nil {
	panic(err)
}
fmt.Printf("qagi: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
qagi: 1 Converged evaluations 135
```

- **Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).

### `QAGP`

- **In plain words:** Adds up the area under a curve when you know the points inside the interval where the curve is rough, for example a jump or a corner. It starts with one piece for each gap between the points, so each piece can be smooth.

- **Call:** `func QAGP[T Float](f func(T) T, a, b T, points []T, opts Options[T], work *Workspace[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. Reverse order is allowed and changes the sign. |
| `points` | `[]T` | X | The rough points. | Strictly inside the interval, in order from `a` toward `b`, fewer than the workspace capacity. An empty list does the same as `QAGS`. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |
| `work` | `*Workspace[T]` | count | Memory that you own. | Not nil; one slot for each piece. |

- **Result:** An `Integral[T]`. `Value` (`T`, X × Y) is the estimate. `Abserr` (`T`, X × Y) is the error estimate, not a bound. `Evaluations` (`uint32`) counts the calls of `f`; it is a multiple of 21. `Steps` (`uint32`) counts the pieces. `Status` says why it stopped.

- **Errors:** `*InvalidInputError` when an option is not valid, the workspace is nil, a limit is NaN or infinite, or a point is outside the interval or out of order: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity. Check `r.Status` when the error is nil.

- **Example:**

```go
work := quad.NewWorkspace[float64](quad.DefaultCapacity)
r, err := quad.QAGP(func(x float64) float64 { return math.Abs(x - 0.25) },
	0, 1, []float64{0.25}, quad.DefaultOptions[float64](), work)
if err != nil {
	panic(err)
}
fmt.Printf("qagp: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
```

```text
qagp: 0.3125 Converged evaluations 42 steps 2
```

- **Method:** It starts with one piece for each gap between the points, then splits and extrapolates as `QAGS` does (QUADPACK `dqagp`).

### `TanhSinh`

- **In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

- **Call:** `func TanhSinh[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values inside the interval. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |

- **Result:** An `Integral[T]`: `Value`, `Abserr` (both X × Y), `Evaluations`, `Steps` and `Status`.

- **Errors:** `*InvalidInputError` when an option is not valid or a limit is NaN or infinite: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
r, err := quad.TanhSinh(func(x float64) float64 { return math.Log(x) }, 0, 1,
	quad.DefaultOptions[float64]())
if err != nil {
	panic(err)
}
fmt.Printf("tanh_sinh: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
tanh_sinh: -1 Converged evaluations 77
```

- **Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.

### `ExpSinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

- **Call:** `func ExpSinh[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must stay finite far out. |
| `a`, `b` | `T` | X | The two ends. Use `math.Inf(1)` or `math.Inf(-1)` for the infinite end. | Exactly one infinite. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |

- **Result:** An `Integral[T]`: `Value`, `Abserr` (both X × Y), `Evaluations`, `Steps` and `Status`.

- **Errors:** `*InvalidInputError` when an option is not valid, a limit is NaN or not exactly one limit is infinite: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
r, err := quad.ExpSinh(func(x float64) float64 { return 1 / (1 + x*x) }, 0, math.Inf(1),
	quad.DefaultOptions[float64]())
if err != nil {
	panic(err)
}
fmt.Printf("exp_sinh: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
exp_sinh: 1.57079632679 Converged evaluations 37
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `SinhSinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

- **Call:** `func SinhSinh[T Float](f func(T) T, opts Options[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up over all numbers. | Must be finite at every number that is tried, also at zero. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |

- **Result:** An `Integral[T]`: `Value`, `Abserr` (both X × Y), `Evaluations`, `Steps` and `Status`.

- **Errors:** `*InvalidInputError` when an option is not valid: correct the options. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
r, err := quad.SinhSinh(func(x float64) float64 { return math.Exp(-x * x) },
	quad.DefaultOptions[float64]())
if err != nil {
	panic(err)
}
fmt.Printf("sinh_sinh: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
sinh_sinh: 1.77245385091 Converged evaluations 91
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `Romberg`

- **In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

- **Call:** `func Romberg[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Finite at both ends. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |

- **Result:** An `Integral[T]`: `Value`, `Abserr` (both X × Y), `Evaluations`, `Steps` and `Status`. It uses at most 20 levels.

- **Errors:** `*InvalidInputError` when an option is not valid or a limit is NaN or infinite: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
r, err := quad.Romberg(math.Exp, 0, 1, quad.DefaultOptions[float64]())
if err != nil {
	panic(err)
}
fmt.Printf("romberg: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
romberg: 1.71828182846 Converged evaluations 33
```

- **Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.

### `AdaptiveSimpson`

- **In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

- **Call:** `func AdaptiveSimpson[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Finite at both ends. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. |
| `opts` | `Options[T]` | X × Y, none, count | The accuracy you want. | Tolerances finite and at least 0. `MaxEvaluations` at least 1. |

- **Result:** An `Integral[T]`: `Value`, `Abserr` (both X × Y), `Evaluations`, `Steps` and `Status`.

- **Errors:** `*InvalidInputError` when an option is not valid or a limit is NaN or infinite: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
r, err := quad.AdaptiveSimpson(math.Sin, 0, math.Pi, quad.DefaultOptions[float64]())
if err != nil {
	panic(err)
}
fmt.Printf("adaptive_simpson: %.12g %s evaluations %d\n", r.Value, r.Status, r.Evaluations)
```

```text
adaptive_simpson: 1.99999999999 Converged evaluations 113
```

- **Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

### `GaussLegendre`

- **In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

- **Call:** `func GaussLegendre[T Float](f func(T) T, a, b T, n uint32) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. |
| `n` | `uint32` | count | The number of points. | 1 to 20, or 24, 32, 40, 48, 64, 96 or 128. `GaussLegendreOrders()` returns the list. |

- **Result:** A `T` (X × Y): the value of the integral. There is no error estimate.

- **Errors:** `*InvalidInputError` when `n` is not in the list or a limit is not finite: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity; its `X` and `Value` fields name the point.

- **Example:**

```go
value, err := quad.GaussLegendre(func(x float64) float64 { return x * x * x * x * x }, 0, 1, 3)
if err != nil {
	panic(err)
}
fmt.Printf("gauss_legendre: %.12g\n", value)
```

```text
gauss_legendre: 0.166666666667
```

- **Method:** It sums `f` at the Gauss-Legendre points, each times its weight.

### `GaussKronrod`

- **In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

- **Call:** `func GaussKronrod[T Float](f func(T) T, a, b T, pair Pair) (RuleEstimate[T], error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | `func(T) T` | in X, out Y | The function to add up. | Must return finite values. |
| `a`, `b` | `T` | X | The two ends of the interval. | Finite. Equal limits make no calls of `f`. |
| `pair` | `Pair` | none | The rule size: `PairGk15`, `PairGk21`, `PairGk31`, `PairGk41`, `PairGk51` or `PairGk61`. | `AllPairs()` returns the list. |

- **Result:** A `RuleEstimate[T]`. `Result` (`T`, X × Y) is the value. `Abserr` (`T`, X × Y) is the error estimate. `Resabs` (`T`, X × Y) is the integral of the absolute value of `f`. `Resasc` (`T`, X × Y) is the integral of the gap of `|f|` from its mean. `Evaluations` (`uint32`) counts the calls of `f`.

- **Errors:** `*InvalidInputError` when a limit is not finite or `pair` is not valid: correct that argument. `*NonFiniteValueError[T]` when `f` returns NaN or infinity.

- **Example:**

```go
r, err := quad.GaussKronrod(func(x float64) float64 { return x * x }, 0, 1, quad.PairGk21)
if err != nil {
	panic(err)
}
fmt.Printf("gauss_kronrod: %.12g evaluations %d\n", r.Result, r.Evaluations)
```

```text
gauss_kronrod: 0.333333333333 evaluations 21
```

- **Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

### `Trapezoid`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

- **Call:** `func Trapezoid[T Float](y []T, dx T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `[]T` | Y | The measured values. | At least one. Each finite. |
| `dx` | `T` | X | The distance between two values. | Finite. |

- **Result:** A `T` (X × Y): the area.

- **Errors:** `*InvalidInputError` when `y` is empty, a value is not finite or `dx` is not finite: correct the data.

- **Example:**

```go
value, err := quad.Trapezoid([]float64{0, 1, 4, 9, 16}, 1)
if err != nil {
	panic(err)
}
fmt.Printf("trapezoid: %.12g\n", value)
```

```text
trapezoid: 22
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `TrapezoidX`

- **In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

- **Call:** `func TrapezoidX[T Float](x, y []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | X | The position of each value. The order is used as given. | Each finite. |
| `y` | `[]T` | Y | The measured values. | At least one. Each finite. The same length as `x`. |

- **Result:** A `T` (X × Y): the area.

- **Errors:** `*InvalidInputError` when a list is empty, the lists differ in length or a value is not finite: correct the data.

- **Example:**

```go
value, err := quad.TrapezoidX([]float64{0, 1, 3}, []float64{0, 1, 9})
if err != nil {
	panic(err)
}
fmt.Printf("trapezoid_x: %.12g\n", value)
```

```text
trapezoid_x: 10.5
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `Simpson`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

- **Call:** `func Simpson[T Float](y []T, dx T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `[]T` | Y | The measured values. | At least one. Each finite. |
| `dx` | `T` | X | The distance between two values. | Finite. |

- **Result:** A `T` (X × Y): the area. When the number of intervals is even and at least 4, it uses Simpson's rule. For other counts it uses the rule that the package documents.

- **Errors:** `*InvalidInputError` when `y` is empty, a value is not finite or `dx` is not finite: correct the data.

- **Example:**

```go
value, err := quad.Simpson([]float64{0, 1, 4, 9, 16}, 1)
if err != nil {
	panic(err)
}
fmt.Printf("simpson: %.12g\n", value)
```

```text
simpson: 21.3333333333
```

- **Method:** It fits a parabola through each group of three values and adds the areas.

## Errors

Each function returns a result and an `error`. Check the error before you use the result.

- `ErrInvalidInput` and `ErrNonFiniteValue` are sentinel errors (fixed error values). Use `errors.Is(err, quad.ErrInvalidInput)` to classify an error. It also works through wrapping with `%w`.
- `*InvalidInputError` has the field `Reason`. It says which argument or option is not valid. Use `errors.As(err, &e)` with `var e *quad.InvalidInputError` to read it.
- `*NonFiniteValueError[T]` has the fields `X` (the point) and `Value` (the bad value of the function). Use `errors.As` with `var e *quad.NonFiniteValueError[float64]`, or the other float type of your callback.
- The text of the errors is `invalid input: {reason}` and `the integrand returned {value} at x = {x}`. Special values print as `NaN`, `inf` and `-inf`.
- A nil error can come with an unconverged result. The adaptive functions then give the best estimate found. Check `r.IsConverged()` or `r.Status`.

| `Status` value | Meaning |
|---|---|
| `StatusConverged` | The error estimate meets the tolerance. |
| `StatusSubdivisionLimit` | The workspace is full. Use a bigger workspace. |
| `StatusRoundoff` | Roundoff error prevents convergence. |
| `StatusBadIntegrand` | The function behaves badly. |
| `StatusNoConvergence` | Extrapolation does not converge. |
| `StatusDivergent` | The integral is probably divergent. |
| `StatusEvaluationLimit` | The next step would exceed `MaxEvaluations`. |

`Status.String()` gives the name. `Status.Ier()` gives the QUADPACK code (0 to 5; `StatusEvaluationLimit` gives 1).

## Number types

- `Float` is the type set `~float32 | ~float64`. Named types work too.
- A function that you integrate has the type `func(T) T`. Go picks `T` from the function or from the slice. A constructor needs the type: `quad.NewWorkspace[float64](quad.DefaultCapacity)`.
- Single precision: use `float32` for `T`. The package then does all sums in `float32`. `DefaultOptions[float32]()` gives `Epsabs` and `Epsrel` of 3.45e-4. For `float64` they are 1.49e-8. `MaxEvaluations` is 100000 for both.
- `Options[T]` has `Epsabs` (absolute tolerance, X × Y), `Epsrel` (relative tolerance, no unit) and `MaxEvaluations` (`uint32`). The stop test is `max(Epsabs, Epsrel * abs(value))`. If `Epsabs` is 0, `Epsrel` must be at least `max(50 * EPSILON, 0.5e-28)` for the type.
- `Workspace[T]` holds the steps of `QAG`, `QAGS` and `QAGI`. `NewWorkspace[T](capacity)` makes it. `DefaultCapacity` is 50. The routines clear it when they start. Reuse it between calls. Use one workspace for each goroutine.

## Accuracy

The tests compared each function with an independent high-precision reference, for `float32` and `float64`. The largest relative errors that the tests allow are in the headers of the reference files in the repository. The results below are bit-for-bit the same as the Rust crate for the same type and the same function values: `GaussLegendre`, `Trapezoid`, `TrapezoidX`, `Simpson`, `Romberg` and `AdaptiveSimpson`.

The `Abserr` of the Gauss-Kronrod rules can differ in the last bits from Rust, because Go `math.Pow` differs from the Rust `libm`. The steps of `QAG`, `QAGS` and `QAGI` can then differ. The points of `TanhSinh`, `ExpSinh` and `SinhSinh` can differ in the last bits for the same reason. These results agree with the reference inside the stated tolerances.

## Release notes

- **Unreleased:** adds `QAGP`, the integral with known rough points.
- **0.1.2:** the first Go version. It has `GaussLegendre`, `GaussKronrod`, `QAG`, `QAGS`, `QAGI`, `TanhSinh`, `ExpSinh`, `SinhSinh`, `Romberg`, `AdaptiveSimpson`, `Trapezoid`, `TrapezoidX` and `Simpson`. It is on proxy.golang.org, so `go get ricemath.com/quad@v0.1.2` works.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md). The Go changes are in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-quad/blob/main/go/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-quad/issues).

## Technical notes

These notes are for people who work on the package.

- **Version:** a release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no promise of stability.
- **FMA:** products that feed a sum are written `T(x*y) + z`, so that no processor fuses them. This keeps the operation order of the Rust code.
- **Tests:** the tests replay the reference files of the repository for both types. The documentation tests run each example of this page and compare its output with the block after it. The tests need no network.
- **Gate:** `tools/gate.sh` runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck`, `golangci-lint` and `go test -race` on `go/`. It also builds for five other platforms.
- **cgo package:** `ricemath.com/quad/cgo` calls the C library and gives the bits of Rust, `libm` included. It needs cgo and a C compiler. See [docs/go.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/go.md).
- **Documentation:** [pkg.go.dev](https://pkg.go.dev/ricemath.com/quad) shows the package comments.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
