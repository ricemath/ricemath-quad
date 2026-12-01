# Go package quad

The pure Go port in `go/` provides every integration routine of the Rust crate.
It uses the standard library only and supports both `float32` and `float64`.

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
| 9 | cgo package | planned |

## Use

The module path is `github.com/ricemath/ricemath-quad-rust/go`, the package name is
`quad`, and Go 1.24 or newer is required. There are no third-party module dependencies.
The Go module is not published. Use a local clone: in your application's `go.mod`,
add the following, replacing `/path/to/clone` with its absolute path:

```go
require github.com/ricemath/ricemath-quad-rust/go v0.0.0

replace github.com/ricemath/ricemath-quad-rust/go => /path/to/clone/go
```

Import it with:

```go
import quad "github.com/ricemath/ricemath-quad-rust/go"
```

Callbacks have type `func(T) T`. Type inference normally selects `T` from the
callback or sample slice; constructors need an explicit type argument.
The `Float` type set is `~float32 | ~float64`, so named types are accepted too.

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

Go fields use exported names: `Options` has `Epsabs`, `Epsrel`, `MaxEvaluations`;
`Integral` has `Value`, `Abserr`, `Evaluations`, `Steps`, `Status`;
`RuleEstimate` has `Result`, `Abserr`, `Resabs`, `Resasc`, `Evaluations`;
`Extrapolation` has `Value`, `Abserr`; `Segment` has `A`, `B`, `Result`, `Abserr`, `Level`.
`Evaluations` counts integrand calls; `Steps` counts subintervals or refinement levels.

`NewWorkspace[float64](DefaultCapacity)` allocates capacity for 50 intervals,
replacing Rust's const generic `N`. Any nonnegative capacity is supported;
nonpositive capacity creates an empty workspace. QAG, QAGS and QAGI require a
nonnil workspace and clear it on entry after validation. Reuse it between calls.
Its methods are `Capacity`, `Len`, `IsEmpty`, `Clear`, `Segments`, `LargestError`,
and `Sums`; `Segments` exposes the current partition. Use separate workspaces for
concurrent calls. The epsilon table also has `Len` and `IsEmpty`; its zero value
is ready to use. `Push` returns an `Extrapolation`; its first two error estimates
are the largest finite value of the type, meaning unknown.

`DefaultOptions[float64]()` sets both tolerances to `1.49e-8`;
`DefaultOptions[float32]()` uses `3.45e-4`. Both set `MaxEvaluations` to 100000.
Adjust the fields before calling. Tolerances must be finite and nonnegative;
if `Epsabs` is zero, `Epsrel` must be at least `max(50 * EPSILON, 0.5e-28)`.
The evaluation budget must be positive. Convergence means
`Abserr <= max(Epsabs, Epsrel * abs(Value))`.

## Errors

Functions return a result and an `error`. Check the error before using the result.
`ErrInvalidInput` and `ErrNonFiniteValue` are sentinel errors: use `errors.Is`
to classify them, including through wrapping with `%w`.
Use `errors.As` with a pointer target to read `*InvalidInputError` or
`*NonFiniteValueError[float64]` (or the callback's other floating-point type).
`InvalidInputError.Reason` explains the invalid argument;
`NonFiniteValueError.X` and `.Value` record the failed callback.

The error texts match Rust's `Display` templates:

```text
invalid input: {reason}
the integrand returned {value} at x = {x}
```

Special values print as `NaN`, `inf`, and `-inf`.
A nil error can accompany an unconverged approximation. Check `r.IsConverged()`
or `r.Status`: subdivision, evaluation, roundoff and convergence limits return
the best approximation found. `Status.Ier()` maps to QUADPACK codes 0 through 5;
`StatusEvaluationLimit` maps to 1, like `StatusSubdivisionLimit`.

Finite-range routines allow reversed limits and return the negative integral;
equal finite limits give zero without callback calls. QAGI needs at least one
infinite limit, ExpSinh exactly one, and SinhSinh integrates the whole real line.
Callbacks returning NaN or infinity produce `NonFiniteValueError`.

## Results and bits

For the same floating-point type and the same callback values, these results are
bit-identical to Rust: `GaussLegendre`, the sampled rules (`Trapezoid`,
`TrapezoidX`, `Simpson`), `Romberg`, `AdaptiveSimpson`, the epsilon table,
and the Kronrod pairs' `result`, `resabs`, `resasc` fields (Go `Result`, `Resabs`,
`Resasc`). These computations use only IEEE operations, `sqrt`, and the same tables.
The callback must itself supply matching values for this comparison to hold.

Kronrod `abserr` (`Abserr`) is **not guaranteed bit-identical**: Rust's libm `pow`
and Go's `math.Pow` may differ in `(200 * abserr / resasc)^1.5`. Consequently the
subdivision choices of `QAG`, `QAGS`, and `QAGI` may differ too.
The nodes and weights of `TanhSinh`, `ExpSinh`, and `SinhSinh` are also not
guaranteed bit-identical: Rust uses libm `exp`, `log`, `sinh`, and `cosh`, while
Go uses the corresponding `math` functions. These results agree within the
fixture tolerances rather than by equal bits.

Products that feed a sum are explicitly rounded as `T(x*y) + z` so that no
architecture fuses them into an FMA. This preserves the port's operation order.

## Tests

The Go tests replay `problems`, `rules`, `cases`, `samples`, and `sequences` from
`tests/fixtures/` for both floating-point types, using the checks and tolerances
in the fixture headers. They check oracle agreement, independent comparison,
counts, reversed limits, additivity, and error estimates as applicable.
The fixtures and node tables come from the oracle generators; tests do not
regenerate them. `TestDocsGoHoldsTheExample` compares the two marked examples
below with `go/example_test.go`, including output; `TestDocsGoNamesEveryFunction`
checks the exported routine names. Go's example runner verifies all seven outputs.

From the repository root, run `nice -n 10 tools/gate.sh`. Its Go steps run the
following commands from `go/` (format checks scan `go/` from the root):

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

The gate checks for no `require` line and no `go.sum`, then cross builds with
`CGO_ENABLED=0 go build ./...` for `linux/arm64`, `darwin/arm64`, `windows/amd64`,
`js/wasm`, and big-endian `linux/s390x`, setting `GOOS` and `GOARCH` for each.
It also runs `go vet ./...` for `linux/s390x`. Missing optional tools are reported
as `SKIPPED`; without a C compiler, the race run is replaced with plain tests.
To run just the examples and document tests from `go/`:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

These snippets are the marked bodies of `ExampleQAGS` and `Example_errors` in
[go/example_test.go](../go/example_test.go). Use them inside a function with the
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
