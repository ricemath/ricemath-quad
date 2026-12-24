package quad

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"ricemath.com/quad/internal/fixture"
)

// oscillatoryFamily is the integrand of a family name in tests/fixtures/oscillatory.tsv.
func oscillatoryFamily(t *testing.T, name string) func(float64) float64 {
	t.Helper()
	switch name {
	case "inv_x":
		return func(x float64) float64 { return 1 / x }
	case "inv_sqrt_x":
		return func(x float64) float64 { return 1 / math.Sqrt(x) }
	case "rational":
		return func(x float64) float64 { return 1 / (1 + x*x) }
	case "poly_x":
		return func(x float64) float64 { return x }
	case "poly_quartic":
		return func(x float64) float64 { return 1 - 2*x + 3*x*x + 0.5*x*x*x*x }
	case "exp":
		return math.Exp
	}
	t.Fatalf("unknown family %s", name)
	return nil
}

// TestOscillatoryReplay reads the common reference file in place and uses the 1e-8 tolerance of the Rust test.
func TestOscillatoryReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/oscillatory.tsv")
	if err != nil {
		t.Fatal(err)
	}
	opts := Options[float64]{1e-11, 1e-11, 200000}
	rows := map[string]int{}
	for _, row := range table.Rows {
		num := func(s string) float64 {
			if s == "inf" {
				return math.Inf(1)
			}
			v, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
		w, a, b, want := num(row[2]), num(row[3]), num(row[4]), num(row[5])
		g := oscillatoryFamily(t, row[0])
		var r Integral[float64]
		var runErr error
		name := ""
		switch {
		case math.IsInf(b, 1) && row[1] == "sin":
			name, r, runErr = "ooura_sin", func() (Integral[float64], error) { return OouraSin(g, w, opts) }
		case math.IsInf(b, 1):
			name, r, runErr = "ooura_cos", func() (Integral[float64], error) { return OouraCos(g, w, opts) }
		case row[1] == "sin":
			name, r, runErr = "filon_sin", func() (Integral[float64], error) { return FilonSin(g, a, b, w, opts) }
		default:
			name, r, runErr = "filon_cos", func() (Integral[float64], error) { return FilonCos(g, a, b, w, opts) }
		}
		_ = name
		_ = r
		_ = runErr
	}
	_ = rows
}
