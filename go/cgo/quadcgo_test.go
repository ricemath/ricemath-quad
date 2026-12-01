//go:build cgo

package quadcgo

import (
 "errors"
 "math"
 "testing"

 quad "github.com/ricemath/ricemath-quad-rust/go"
)

func TestCallbackErrors(t *testing.T) {
 _, err := QAGS(math.Exp, math.NaN(), 1, quad.DefaultOptions[float64](), 50)
 var invalid *quad.InvalidInputError
 if !errors.Is(err, quad.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Reason == "" { t.Fatalf("invalid limit: %v", err) }
 _, err = GaussLegendre(func(float64) float64 { return math.Inf(1) }, 0, 1, 1)
 var detail *quad.NonFiniteValueError[float64]
 if !errors.Is(err, quad.ErrNonFiniteValue) || !errors.As(err, &detail) || detail.X != 0.5 || !math.IsInf(detail.Value, 1) { t.Fatalf("callback detail: %v", err) }
 marker := &struct{}{}
 defer func() { if recover() != marker { t.Error("callback panic did not reach caller") } }()
 _, _ = QAGS(func(float64) float64 { panic(marker) }, 0, 1, quad.DefaultOptions[float64](), 50)
}
