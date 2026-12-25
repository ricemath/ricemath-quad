package quad

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"ricemath.com/quad/internal/fixture"
)

func pvIntegrand(kind string, n int) func(float64) float64 {
	return func(x float64) float64 {
		switch kind {
		case "const":
			return 1
		case "pow":
			return math.Pow(x, float64(n))
		case "exp":
			return math.Exp(x)
		}
		return 1 / (1 + x*x)
	}
}

// TestCauchyPVReplay reads tests/fixtures/principal_value.tsv in place with the tolerance of tests/principal_value.rs.
func TestCauchyPVReplay(t *testing.T) {
	table, err := fixture.Read(repoPath(t, "tests/fixtures/principal_value.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	valid, invalid := 0, 0
	for _, p := range table.Rows {
		n, nerr := strconv.Atoi(p[2])
		if nerr != nil {
			t.Fatal(nerr)
		}
		num := func(i int) float64 {
			v, verr := strconv.ParseFloat(p[i], 64)
			if verr != nil {
				t.Fatal(verr)
			}
			return v
		}
		a, b, c, o := num(3), num(4), num(5), num(6)
		opt := Options[float64]{Epsabs: num(7), Epsrel: num(8), MaxEvaluations: 100000}
		work := NewWorkspace[float64](200)
		f := pvIntegrand(p[1], n)
		var r Integral[float64]
		if p[0] == "cpv" {
			r, err = CauchyPV(f, a, b, c, opt, work)
		} else {
			r, err = CauchyPVInfinite(f, c, opt, work)
		}
		if p[9] == "invalid" {
			if !errors.Is(err, ErrInvalidInput) {
				t.Errorf("%v: want invalid input, got %v", p, err)
			}
			invalid++
			continue
		}
		if err != nil {
			t.Fatalf("%v: %v", p, err)
		}
		e := math.Abs(r.Value - o)
		if r.Status != StatusConverged {
			t.Errorf("%v: status %v", p, r.Status)
		}
		if e > 4*opt.Tolerance(o)+1e-12*math.Max(math.Abs(o), 1) {
			t.Errorf("%v: err %g", p, e)
		}
		if r.Abserr < e || r.Evaluations == 0 {
			t.Errorf("%v: abserr %g err %g evals %d", p, r.Abserr, e, r.Evaluations)
		}
		valid++
	}
	if valid < 30 || invalid != 5 {
		t.Errorf("valid %d invalid %d", valid, invalid)
	}
}

func TestCauchyPVInvalidInput(t *testing.T) {
	one := func(float64) float64 { return 1 }
	opt, w := DefaultOptions[float64](), NewWorkspace[float64](50)
	for _, v := range [][3]float64{{0, 1, 0}, {0, 1, 1}, {1, 0, 0.5}, {0, 1, math.NaN()}, {0, math.Inf(1), 0.5}} {
		if _, err := CauchyPV(one, v[0], v[1], v[2], opt, w); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%v: %v", v, err)
		}
	}
	if _, err := CauchyPVInfinite(one, math.Inf(1), opt, w); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
	if _, err := CauchyPV(func(float64) float64 { return math.NaN() }, 0, 1, 0.5, opt, w); !errors.Is(err, ErrNonFiniteValue) {
		t.Error(err)
	}
	r, err := CauchyPV(func(float64) float64 { return 1 }, 0, 4, 1, opt, w)
	if err != nil || math.Abs(r.Value-math.Log(3)) > 1e-8 {
		t.Errorf("%v %v", r, err)
	}
}
