# Go package quad

## Units, precision and sources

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

The pure Go port in `go/` provides the release 0.1 integration routines of the Rust crate, including `qagp`. It uses the standard library only and supports both `float32` and `float64`.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point types, options, results and errors | done |
| 2 | Gauss-Legendre, Gauss-Kronrod and sampled rules | done |
| 3 | Workspace, QAG and Romberg | done |
| 4 | Epsilon extrapolation table | done |
| 5 | QAGS and SinhSinh | done |
| 6 | QAGI and ExpSinh | done |
| 7 | TanhSinh and AdaptiveSimpson | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

The module path is `ricemath.com/quad`, the package name is `quad`, and Go 1.24 or newer is required. There are no third-party module
dependencies. Install it from the module proxy:

```sh
go get ricemath.com/quad@latest
```

See [go/README.md](../go/README.md) for more.

Import it with:

```go
import quad "ricemath.com/quad"
```

Callbacks have type `func(T) T`. Type inference normally selects `T` from the callback or sample slice; constructors need an explicit type argument. The `Float`
type set is `~float32 | ~float64`, so named types are accepted too.

## API

| Rust function or item | Go name |
|---|---|
| `gauss_legendre` | `GaussLegendre` |
| `gauss_kronrod` | `GaussKronrod` |
| `qag` | `QAG` |
| `qags` | `QAGS` |
| `qagi` | `QAGI` |
| `qagp` | `QAGP` |
| `tanh_sinh` | `TanhSinh` |
| `exp_sinh` | `ExpSinh` |
| `sinh_sinh` | `SinhSinh` |
| `romberg` | `Romberg` |
| `adaptive_simpson` | `AdaptiveSimpson` |
| `sampled::trapezoid` | `Trapezoid` |
| `sampled::trapezoid_x` | `TrapezoidX` |
| `sampled::simpson` | `Simpson` |
| `ooura::ooura_sin` | `OouraSin` |
| `ooura::ooura_cos` | `OouraCos` |
| `filon::filon_sin` | `FilonSin` |
| `filon::filon_cos` | `FilonCos` |
| `principal_value::cauchy_pv` | `CauchyPV` |
| `principal_value::cauchy_pv_infinite` | `CauchyPVInfinite` |
| `Float` | `Float` |
| `Options<T>`, `Options::default` | `Options[T]`, `DefaultOptions` |
| `Options::tolerance`, `Options::validate` | `Tolerance`, `Validate` methods |
| `Integral<T>`, `Integral::is_converged` | `Integral[T]`, `IsConverged` method |
| `RuleEstimate<T>` | `RuleEstimate[T]` |
| `Extrapolation<T>` | `Extrapolation[T]` |
| `Workspace<T, N>` | `Workspace[T]`, `NewWorkspace`, `DefaultCapacity` |
| `Segment<T>` | `Segment[T]` |
| `EpsilonTable<T>`, `EpsilonTable::new` | `EpsilonTable[T]`, `NewEpsilonTable` |
| `EpsilonTable::push`, `EpsilonTable::append` | `Push`, `Append` methods |
| `Pair`, `Pair::ALL` | `Pair`, `AllPairs` |
| `Pair::Gk15`, `Gk21`, `Gk31`, `Gk41`, `Gk51`, `Gk61` | `PairGk15`, `PairGk21`, `PairGk31`, `PairGk41`, `PairGk51`, `PairGk61` |
| `Pair::key`, `gauss_points`, `kronrod_points`, `name` | `Key`, `GaussPoints`, `KronrodPoints`, `Name` methods |
| `GAUSS_LEGENDRE_ORDERS` | `GaussLegendreOrders` (returns a copy) |
| `Status` | `Status` |
| `Status::Converged` | `StatusConverged` |
| `Status::SubdivisionLimit` | `StatusSubdivisionLimit` |
| `Status::Roundoff` | `StatusRoundoff` |
| `Status::BadIntegrand` | `StatusBadIntegrand` |
| `Status::NoConvergence` | `StatusNoConvergence` |
| `Status::Divergent` | `StatusDivergent` |
| `Status::EvaluationLimit` | `StatusEvaluationLimit` |
| `Status::ier` | `Ier` method; `String` gives a readable status name |
| `Error<T>` | `error` return value |
| `Error::InvalidInput { reason }` | `*InvalidInputError` with `Reason`; `ErrInvalidInput` |
| `Error::NonFiniteValue { x, value }` | `*NonFiniteValueError[T]` with `X`, `Value`; `ErrNonFiniteValue` |
| `VERSION` | `Version` |

`NewWorkspace[float64](DefaultCapacity)` allocates 50 intervals in place of Rust's const generic `N`.
QAG, QAGS and QAGI clear the workspace after validation; reuse it between calls and use separate workspaces concurrently.
`Float` supports both `float32` and `float64`; `DefaultOptions` supplies type-appropriate tolerances.

## Sampled data with uncertainty

Go has all 13 functions of `ricemath_quad::sampled`. They are translations of the Rust code. The first call is the plain one: give the lists, get the result.

`Uncertain[T]` is a struct with `Value` and `Uncertainty`, both in x units times y units. Weight and running-area functions write to the `out` slice that you give; it has the length of `x`. `SimpsonXU` needs a `work` slice of the same length. `IntegralUCov` takes `cov` as an n by n matrix in one slice, row by row.

Inputs: `x` and `uX` are in x units, `y` and `uY` in y units, `cov` in y units squared. `x` has at least two finite values and rises strictly. Uncertainties are finite and not negative. `iStart`, `iEnd` and `nBase` count samples from 0.

Errors: a bad list, a wrong length or a negative uncertainty returns `*InvalidInputError`; `errors.Is(err, ErrInvalidInput)` is true. These functions take no callback, so no callback error or panic can cross a call.

| Rust function | Go name | Call |
|---|---|---|
| `weights_trapezoid_x` | `WeightsTrapezoidX` | `WeightsTrapezoidX(x, out []T) error` |
| `cumulative_trapezoid_x` | `CumulativeTrapezoidX` | `CumulativeTrapezoidX(x, y, out []T) error` |
| `cumulative_trapezoid` | `CumulativeTrapezoid` | `CumulativeTrapezoid(y []T, dx T, out []T) error` |
| `weights_simpson_x` | `WeightsSimpsonX` | `WeightsSimpsonX(x, out []T) error` |
| `simpson_x` | `SimpsonX` | `SimpsonX(x, y []T) (T, error)` |
| `cumulative_simpson_x` | `CumulativeSimpsonX` | `CumulativeSimpsonX(x, y, out []T) error` |
| `weights_between` | `WeightsBetween` | `WeightsBetween(x []T, a, b T, out []T) error` |
| `trapezoid_x_u` | `TrapezoidXU` | `TrapezoidXU(x, y, uY []T) (Uncertain[T], error)` |
| `simpson_x_u` | `SimpsonXU` | `SimpsonXU(x, y, uY, work []T) (Uncertain[T], error)` |
| `integral_u_cov` | `IntegralUCov` | `IntegralUCov(weights, y, cov []T) (Uncertain[T], error)` |
| `integral_u_with_common` | `IntegralUWithCommon` | `IntegralUWithCommon(weights, y, uY []T, uCommon T) (Uncertain[T], error)` |
| `trapezoid_xy_u` | `TrapezoidXYU` | `TrapezoidXYU(x, uX, y, uY []T) (Uncertain[T], error)` |
| `peak_area_with_baseline` | `PeakAreaWithBaseline` | `PeakAreaWithBaseline(x, y, uY []T, iStart, iEnd, nBase int) (Uncertain[T], error)` |

Example of `ExampleTrapezoidXU` in `go/sampled_example_test.go`; `go test` checks the output.

```go
x := []float64{0, 1, 3}
y := []float64{1, 2, 4}
uy := []float64{0.1, 0.1, 0.1}
r, err := quad.TrapezoidXU(x, y, uy)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.6g %.6g\n", r.Value, r.Uncertainty)
_, err = quad.SimpsonX([]float64{0, 1, 1}, []float64{1, 1, 1})
fmt.Println(err)
```

<!-- expected output of go/sampled_example_test.go -->
```text
7.5 0.187083
invalid input: coordinates must rise strictly
```

The test `sampled_uncertainty_test.go` replays `tests/data/sampled_cases.tsv` (read in place) with the tolerance 1e-13 of the Rust test, and tests invalid input.

## Errors

Functions return a result and an `error`. Check the error before using the result. `ErrInvalidInput` and `ErrNonFiniteValue` are sentinel errors: use
`errors.Is` to classify them, including through wrapping with `%w`. Use `errors.As` with a pointer target to read `*InvalidInputError` or
`*NonFiniteValueError[float64]` (or the callback's other floating-point type). `InvalidInputError.Reason` explains the invalid argument; `NonFiniteValueError.X`
and `.Value` record the failed callback.

The error texts match Rust's `Display` templates:

```text
invalid input: {reason}
the integrand returned {value} at x = {x}
```

Special values print as `NaN`, `inf`, and `-inf`. A nil error can accompany an unconverged approximation. Check `r.IsConverged()` or `r.Status`: subdivision,
evaluation, roundoff and convergence limits return the best approximation found. `Status.Ier()` maps to QUADPACK codes 0 through 5; `StatusEvaluationLimit` maps
to 1, like `StatusSubdivisionLimit`.

## Oscillating integrals

`OouraSin` and `OouraCos` integrate `f(x)` times `sin(omega * x)` or `cos(omega * x)` from 0 to infinity. `omega` is in radians per unit of `x` and must be
finite and above 0. `FilonSin` and `FilonCos` do the same on a finite range `[a, b]`; `omega` may be 0 or negative, and `a > b` gives the negative.
Each returns an `Integral` with the value, an error estimate, the number of calls of `f` and a `Status`. An invalid `omega`, limit or option gives
`ErrInvalidInput`; a NaN or infinite value of `f` gives `ErrNonFiniteValue`.

```go
r, _ := quad.OouraSin(func(x float64) float64 { return 1 / x }, 1, quad.DefaultOptions[float64]())
fmt.Printf("%.7f\n", r.Value) // 1.5707963, which is pi / 2
f, _ := quad.FilonSin(func(x float64) float64 { return x }, 0, 1, 10, quad.DefaultOptions[float64]())
fmt.Printf("%.10f\n", f.Value) // 0.0784669418
```

The tests of `go/oscillating_test.go` read `tests/fixtures/oscillatory.tsv` in place and use the tolerance of the Rust test, `1e-8 * max(1, |reference|)`.
`oscillatory.tsv` rows are replayed at `epsabs = epsrel = 1e-11`. The Go results agree with Rust to the fixture tolerance, not bit for bit, because
Go's `math` functions differ from libm in the last bits. The Go package has `Cubature`, `GenzMalikBox`, `NewGenzMalikRule`, `Nested2`, `Nested3`, `TriangleSym2`, `TetrahedronSym2`, `TriangleGauss` and `TetrahedronGauss`.

## Cauchy principal value

`CauchyPV(f, a, b, c, opts, work)` finds the Cauchy principal value of the integral of `f(x) / (x - c)` from `a` to `b`. Give `f` without the factor
`1 / (x - c)`. `a` is below `b`, and `c` is a finite pole. If `c` is outside `[a, b]` the integral is an ordinary one. The value and `Abserr` are in units of
`f` times units of `x`. `Evaluations` counts calls of `f`; a difference quotient counts two. `CauchyPVInfinite(f, c, opts, work)` does the same on the whole line.
Both return an `Integral`. An invalid option, a limit that is not finite, `a >= b`, `c == a`, `c == b` or a pole that is not finite gives `ErrInvalidInput`.
A NaN or infinite value of `f` gives `ErrNonFiniteValue`. Both functions are native Go ports of the Rust functions. Go has no `_f32` name: use `CauchyPV[float32]`.

The plain call comes first. The example below is `ExampleCauchyPV` of [go/example_test.go](../go/example_test.go): the principal value of `1 / (x - 0.25)` on `[0, 1]` is `ln(3)`.

```go
work := quad.NewWorkspace[float64](quad.DefaultCapacity)
r, err := quad.CauchyPV(func(float64) float64 { return 1 }, 0, 1, 0.25,
	quad.DefaultOptions[float64](), work)
if err != nil {
	panic(err)
}
fmt.Printf("cauchy_pv: %.9f %s\n", r.Value, r.Status)
```

<!-- expected output of go/example_test.go -->
```text
cauchy_pv: 1.098612289 Converged
```

The tests of `go/principal_value_test.go` read `tests/fixtures/principal_value.tsv` in place and use the tolerance of `tests/principal_value.rs`.

## Results and bits

For the same floating-point type and the same callback values, these results are bit-identical to Rust: `GaussLegendre`, the sampled rules (`Trapezoid`,
`TrapezoidX`, `Simpson`), `Romberg`, `AdaptiveSimpson`, the epsilon table, and the Kronrod pairs' `result`, `resabs`, `resasc` fields (Go `Result`, `Resabs`,
`Resasc`). These computations use only IEEE operations, `sqrt`, and the same tables.

Kronrod `abserr` (`Abserr`) is **not guaranteed bit-identical**: Rust's libm `pow` and Go's `math.Pow` may differ in `(200 * abserr / resasc)^1.5`. Consequently
the subdivision choices of `QAG`, `QAGS`, and `QAGI` may differ too. The nodes and weights of `TanhSinh`, `ExpSinh`, and `SinhSinh` are also not guaranteed
bit-identical: Rust uses libm `exp`, `log`, `sinh`, and `cosh`, while Go uses the corresponding `math` functions. These results agree within the fixture
tolerances rather than by equal bits.

Products that feed a sum are explicitly rounded as `T(x*y) + z` so that no architecture fuses them into an FMA. This preserves the port's operation order.

## Tests

The Go tests replay `problems`, `rules`, `cases`, `samples`, and `sequences` from `tests/fixtures/` for both floating-point types, using the checks and
tolerances in the fixture headers. `TestDocsGoHoldsTheExample` compares the two marked examples below
with `go/example_test.go`, including output; `TestDocsGoNamesEveryFunction` checks the exported routine names. Go's example runner verifies all seven outputs.

From the repository root, run `nice -n 10 tools/gate.sh`. Its Go steps run the following commands from `go/` (format checks scan `go/` from the root):

```sh
go build ./...
go vet ./...
gofumpt -l go                    # from repository root; must print nothing
goimports -l go                  # from repository root; must print nothing
staticcheck ./...
golangci-lint run ./...           # reads go/.golangci.yml
go test -race -count=1 ./...
go test -run '^$' -bench . -benchtime 1x ./...
```

The gate checks for no `require` line and no `go.sum`, then cross builds with `CGO_ENABLED=0 go build ./...` for `linux/arm64`, `darwin/arm64`, `windows/amd64`,
`js/wasm`, and big-endian `linux/s390x`, setting `GOOS` and `GOARCH` for each. It also runs `go vet ./...` for `linux/s390x`. Missing optional tools are
reported as `SKIPPED`; without a C compiler, the race run is replaced with plain tests. To run just the examples and document tests from `go/`:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

These snippets are the marked bodies of `ExampleQAGS` and `Example_errors` in [go/example_test.go](../go/example_test.go). Use them inside a function with the
imports `fmt`, `math`, `errors`, and `ricemath.com/quad`.

QAGS integrates the endpoint singularity `1/sqrt(x)` on `[0, 1]`:

```go
work := quad.NewWorkspace[float64](quad.DefaultCapacity)
r, err := quad.QAGS(func(x float64) float64 { return 1 / math.Sqrt(x) },
	0, 1, quad.DefaultOptions[float64](), work)
if err != nil {
	panic(err)
}
fmt.Printf("qags: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
```

<!-- expected output of go/example_test.go -->
```text
qags: 2 Converged evaluations 231 steps 6
```

Classify a non-finite callback value and read its detail:

```go
_, err := quad.GaussLegendre(func(float64) float64 { return math.NaN() }, 0, 1, 1)
fmt.Printf("non-finite value: %t\n", errors.Is(err, quad.ErrNonFiniteValue))
var detail *quad.NonFiniteValueError[float64]
if errors.As(err, &detail) {
	fmt.Printf("x = %.12g, value = %.12g\n", detail.X, detail.Value)
	fmt.Printf("error: %s\n", detail)
}
```

<!-- expected output of go/example_test.go -->
```text
non-finite value: true
x = 0.5, value = NaN
error: the integrand returned NaN at x = 0.5
```

## cgo package

Import `ricemath.com/quad/cgo` as `quadcgo`. Build the static library first with `cargo build --release -p ricemath-quad-capi` from the repository root; cgo and a C compiler are required.

Functions use `quad` types; float32 names end in `F32`. QAG, QAGS and QAGI take a final `limit uint32` of 50, 200 or 1000 instead of a workspace. `EpsilonLimit` returns the extrapolation after the last term. Callback panics reach the caller after C returns; errors retain the Rust detail.

The integration arithmetic gives the bits of Rust, including libm. Every integrand evaluation crosses from C to Go; the callback's own math can differ from Rust. With `CGO_ENABLED=0`, only the package documentation builds.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/` on CPU model Intel(R) Xeon(R) CPU @ 2.80GHz gave:

| Benchmark | Integrand on [0, 1] | ns/op |
|---|---|---:|
| BenchmarkQAGSGo | 1/sqrt(x) | 42761 |
| BenchmarkQAGSCgo | 1/sqrt(x) | 111513 |
| BenchmarkGaussLegendreGo | exp(x), order 20 | 3729 |
| BenchmarkGaussLegendreCgo | exp(x), order 20 | 24363 |

These single-iteration timings include startup effects. Choose `quad` by default for portability and lower callback overhead. Choose `quadcgo` when Rust arithmetic and error estimates must match bit for bit with the same callback samples.
