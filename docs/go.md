# Go package quad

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

The pure Go port in `go/` provides the release 0.1 integration routines of the Rust crate, except `qagp`. It uses the standard library only and supports both `float32` and `float64`.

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

The module path is `github.com/ricemath/ricemath-quad-rust/go`, the package name is `quad`, and Go 1.24 or newer is required. There are no third-party module
dependencies. The Go module is not published. Use a local clone: in your application's `go.mod`, add the following, replacing `/path/to/clone` with its absolute
path:

```go
require github.com/ricemath/ricemath-quad-rust/go v0.0.0

replace github.com/ricemath/ricemath-quad-rust/go => /path/to/clone/go
```

Import it with:

```go
import quad "github.com/ricemath/ricemath-quad-rust/go"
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
| `tanh_sinh` | `TanhSinh` |
| `exp_sinh` | `ExpSinh` |
| `sinh_sinh` | `SinhSinh` |
| `romberg` | `Romberg` |
| `adaptive_simpson` | `AdaptiveSimpson` |
| `sampled::trapezoid` | `Trapezoid` |
| `sampled::trapezoid_x` | `TrapezoidX` |
| `sampled::simpson` | `Simpson` |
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
imports `fmt`, `math`, `errors`, and `github.com/ricemath/ricemath-quad-rust/go`.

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

Import `github.com/ricemath/ricemath-quad-rust/go/cgo` as `quadcgo`. Build the static library first with `cargo build --release -p ricemath-quad-capi` from the repository root; cgo and a C compiler are required.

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
