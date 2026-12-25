package quad

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/quad/internal/fixture"
)

// TestCubatureReplay reads tests/fixtures/cubature.tsv in place with the tolerances of tests/cubature.rs.
func TestCubatureReplay(t *testing.T) {
	table, err := fixture.Read(repoPath(t, "tests/fixtures/cubature.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	var weights, monos, sums int
	for _, row := range table.Rows {
		n, err := strconv.Atoi(row[1])
		if err != nil {
			t.Fatal(err)
		}
		want, err := strconv.ParseFloat(row[2], 64)
		if err != nil {
			continue
		}
		key := row[0]
		switch {
		case strings.HasPrefix(key, "w7_") || strings.HasPrefix(key, "w5_"):
			checkWeight(t, key, n, want)
			weights++
		case strings.HasPrefix(key, "mono_"):
			checkMono(t, key, n, want)
			monos++
		case key == "exp_sum":
			checkExpSum(t, n, want)
			sums++
		}
	}
	if weights < 60 || monos < 10 || sums < 3 {
		t.Errorf("rows replayed: weights %d monomials %d sums %d", weights, monos, sums)
	}
}

func checkWeight(t *testing.T, key string, n int, want float64) {
	rule, err := NewGenzMalikRule[float64](n)
	if err != nil {
		t.Fatal(err)
	}
	i, err := strconv.Atoi(key[3:])
	if err != nil {
		t.Fatal(err)
	}
	got := rule.W7[:]
	if key[1] == '5' {
		got = rule.W5[:]
	}
	if math.Abs(got[i-1]-want) > 1e-14*math.Max(1, math.Abs(want)) {
		t.Errorf("%s n=%d: %g, want %g", key, n, got[i-1], want)
	}
}

func checkMono(t *testing.T, key string, n int, want float64) {
	e := make([]int, 0, 8)
	for _, s := range strings.Split(key[5:], "_") {
		p, err := strconv.Atoi(s)
		if err != nil {
			t.Fatal(err)
		}
		e = append(e, p)
	}
	r, err := GenzMalikBox(func(x []float64) float64 {
		v := 1.0
		for i, p := range e {
			v *= math.Pow(x[i], float64(p))
		}
		return v
	}, make([]float64, n), ones(n))
	if err != nil || math.Abs(r.Value-want) > 1e-14 {
		t.Errorf("%s: %v err %v, want %g", key, r.Value, err, want)
	}
}

func checkExpSum(t *testing.T, n int, want float64) {
	opts := Options[float64]{0, 1e-8, 4000000}
	r, err := Cubature(func(x []float64) float64 {
		s := 0.0
		for _, v := range x {
			s += v
		}
		return math.Exp(s)
	}, make([]float64, n), ones(n), opts, 20000)
	if err != nil || r.Status != StatusConverged || math.Abs(r.Value-want) > r.Abserr {
		t.Errorf("exp_sum n=%d: %+v err %v, want %g", n, r, err, want)
	}
}

func ones(n int) []float64 {
	v := make([]float64, n)
	for i := range v {
		v[i] = 1
	}
	return v
}

func TestCubatureInfiniteAndReversed(t *testing.T) {
	opts := Options[float64]{0, 1e-8, 4000000}
	g := func(x []float64) float64 { return math.Exp(-x[0] - x[1]) }
	r, err := Cubature(g, []float64{0, 0}, []float64{math.Inf(1), math.Inf(1)}, opts, 5000)
	if err != nil || math.Abs(r.Value-1) > 1e-6 {
		t.Errorf("infinite: %+v %v", r, err)
	}
	r, err = Cubature(g, []float64{1, 0}, []float64{0, 1}, opts, 5000)
	want := -(1 - math.Exp(-1)) * (1 - math.Exp(-1))
	if err != nil || math.Abs(r.Value-want) > 1e-7 {
		t.Errorf("reversed: %+v %v", r, err)
	}
}

func TestCubatureInvalidInput(t *testing.T) {
	g := func(_ []float64) float64 { return 1 }
	opts := DefaultOptions[float64]()
	if _, err := Cubature(g, []float64{0}, []float64{1}, opts, 10); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("one dimension: %v", err)
	}
	if _, err := Cubature(g, []float64{0, 0}, []float64{1, math.NaN()}, opts, 10); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("NaN limit: %v", err)
	}
	if _, err := Cubature(g, []float64{0, 0}, []float64{1, 1}, opts, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("no boxes: %v", err)
	}
	bad := func(_ []float64) float64 { return math.NaN() }
	if _, err := Cubature(bad, []float64{0, 0}, []float64{1, 1}, opts, 10); !errors.Is(err, ErrNonFiniteValue) {
		t.Errorf("NaN value: %v", err)
	}
}
