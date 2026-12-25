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
	table, err := fixture.Read(repoPath(t, "tests/fixtures/oscillatory.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	opts := Options[float64]{1e-11, 1e-11, 200000}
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
	rows := map[string]int{}
	for _, row := range table.Rows {
		w, a, b, want := num(row[2]), num(row[3]), num(row[4]), num(row[5])
		g := oscillatoryFamily(t, row[0])
		var r Integral[float64]
		var runErr error
		name := "filon_" + row[1]
		switch {
		case math.IsInf(b, 1) && row[1] == "sin":
			name = "ooura_sin"
			r, runErr = OouraSin(g, w, opts)
		case math.IsInf(b, 1):
			name = "ooura_cos"
			r, runErr = OouraCos(g, w, opts)
		case row[1] == "sin":
			r, runErr = FilonSin(g, a, b, w, opts)
		default:
			r, runErr = FilonCos(g, a, b, w, opts)
		}
		rows[name]++
		label := name + " " + row[0] + " w=" + row[2]
		if runErr != nil || !r.IsConverged() {
			t.Errorf("%s: err %v status %v", label, runErr, r.Status)
			continue
		}
		if tol := 1e-8 * math.Max(1, math.Abs(want)); math.Abs(r.Value-want) > tol {
			t.Errorf("%s: value %g, want %g", label, r.Value, want)
		}
	}
	for name, least := range map[string]int{"ooura_sin": 14, "ooura_cos": 7, "filon_sin": 20, "filon_cos": 25} {
		if rows[name] < least {
			t.Errorf("%s: %d rows, want at least %d", name, rows[name], least)
		}
	}
}

// TestOscillatoryInvalidInput checks one invalid input per function and that f is never called.
func TestOscillatoryInvalidInput(t *testing.T) {
	opts := DefaultOptions[float64]()
	called := func(float64) float64 { t.Error("integrand called"); return 0 }
	for _, w := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		if _, err := OouraSin(called, w, opts); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("OouraSin omega %g: %v", w, err)
		}
		if _, err := OouraCos(called, w, opts); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("OouraCos omega %g: %v", w, err)
		}
	}
	if _, err := FilonSin(called, 0, math.Inf(1), 1, opts); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("FilonSin infinite limit: %v", err)
	}
	if _, err := FilonCos(called, 0, 1, math.NaN(), opts); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("FilonCos NaN omega: %v", err)
	}
	if _, err := OouraSin(func(float64) float64 { return math.NaN() }, 1, opts); !errors.Is(err, ErrNonFiniteValue) {
		t.Errorf("NaN integrand: %v", err)
	}
}

// TestFilonEdges checks reversed limits and an empty range.
func TestFilonEdges(t *testing.T) {
	opts := Options[float64]{1e-11, 1e-11, 200000}
	r, err := FilonCos(func(x float64) float64 { return x * x }, 3, 0, 0, opts)
	if err != nil || math.Abs(r.Value+9) > 1e-12 {
		t.Errorf("reversed: %v %v", r, err)
	}
	if r, err = FilonSin(func(x float64) float64 { return x }, 1, 1, 5, opts); err != nil || r.Value != 0 || r.Evaluations != 0 {
		t.Errorf("empty: %v %v", r, err)
	}
}
