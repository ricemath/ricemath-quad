# quad

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/quad.svg)](https://pkg.go.dev/ricemath.com/quad)

This package calculates definite integrals of a function of one variable. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/quad@latest
```

Use the Go version of the `go` line of [go.mod](go.mod). The package needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `GaussLegendre` | Gauss-Legendre rule of a fixed order |
| `GaussKronrod` | Gauss-Kronrod rule of a pair |
| `QAG` | Adaptive Gauss-Kronrod integration |
| `QAGS` | Adaptive integration with extrapolation, for endpoint singularities |
| `QAGI` | Integration on an infinite range |
| `TanhSinh` | Tanh-sinh rule |
| `ExpSinh` | Exp-sinh rule, for one infinite limit |
| `SinhSinh` | Sinh-sinh rule |
| `Romberg` | Romberg integration |
| `AdaptiveSimpson` | Adaptive Simpson rule |
| `Trapezoid`, `TrapezoidX`, `Simpson` | Rules for sampled data |
| `Options`, `DefaultOptions` | Tolerances and evaluation budget |
| `Workspace`, `NewWorkspace` | Workspace for `QAG`, `QAGS` and `QAGI` |
| `Float` | Type set `~float32` or `~float64` |

## Errors

Each function returns a result and an `error`. Check the error before you use the result. `ErrInvalidInput` and `ErrNonFiniteValue` are sentinel errors: use `errors.Is` to classify them. Use `errors.As` with `*InvalidInputError` or `*NonFiniteValueError[float64]` to read the detail. A nil error can come with an unconverged result: check `r.IsConverged()` or `r.Status`.

## Accuracy

These results are bit-identical to the Rust crate for the same type and the same callback values: `GaussLegendre`, the sampled rules, `Romberg` and `AdaptiveSimpson`. The `abserr` of the Kronrod pairs and the nodes of `TanhSinh`, `ExpSinh` and `SinhSinh` can differ in the last bits, because Go `math` functions differ from Rust libm. The tests replay the fixtures of the repository and check the tolerances in the fixture headers.

## Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/quad
- https://github.com/ricemath/ricemath-quad/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
