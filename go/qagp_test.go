package quad

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func qagpIntegrand[T Float](kind string, c, p float64) func(T) T {
	return func(x T) T {
		d := math.Abs(float64(x) - c)
		switch kind {
		case "power":
			return T(math.Pow(d, p))
		case "log":
			return T(math.Log(d))
		case "jump":
			if float64(x) < c {
				return 1
			}
			return 3
		case "nonfinite":
			return T(math.Inf(1))
		}
		return x * x
	}
}

func TestQAGPReplay(t *testing.T) {
	t.Run("f64", qagpReplay[float64])
	t.Run("f32", qagpReplay[float32])
}

// qagpReplay compares QAGP with the rows of tests/data/qagp*.tsv, read in place.
func qagpReplay[T Float](t *testing.T) {
	name := "tests/data/qagp.tsv"
	if is32[T]() {
		name = "tests/data/qagp_f32.tsv"
	}
	data := repoFile(t, name)
	rows, converged := 0, 0
	header := true
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		if header {
			header = false
			continue
		}
		rows++
		if qagpRow[T](t, line) {
			converged++
		}
	}
	t.Logf("qagp: rows %d, converged %d", rows, converged)
	ruleCheck(t, rows > 0 && converged > 0, "no rows replayed")
}

func TestQAGPInputRules(t *testing.T) {
	o, w := DefaultOptions[float64](), NewWorkspace[float64](DefaultCapacity)
	f := func(float64) float64 { t.Fatal("evaluated"); return 0 }
	for _, pts := range [][]float64{{0}, {1}, {0.6, 0.4}, {0.5, 0.5}, {math.NaN()}, {2}} {
		_, err := QAGP(f, 0, 1, pts, o, w)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "points %v: %v", pts, err)
	}
	_, err := QAGP(f, 0, 1, []float64{0.5}, o, nil)
	ruleCheck(t, errors.Is(err, ErrInvalidInput), "nil workspace: %v", err)
	_, err = QAGP(f, 0, 1, make([]float64, 5), o, NewWorkspace[float64](5))
	ruleCheck(t, errors.Is(err, ErrInvalidInput), "too many points: %v", err)
	r, err := QAGP(func(x float64) float64 { return math.Abs(x - 0.25) }, 0, 1, []float64{0.25}, o, w)
	ruleCheck(t, err == nil && r.IsConverged() && math.Abs(r.Value-0.3125) < 1e-12, "doc example %+v %v", r, err)
}

// qagpRow checks one data row and reports whether it was a converged row.
func qagpRow[T Float](t *testing.T, line string) bool {
	col := strings.Split(line, "\t")
	num := func(i int) float64 {
		v, e := strconv.ParseFloat(col[i], 64)
		ruleCheck(t, e == nil, "number %q", col[i])
		return v
	}
	points := make([]T, 0, 8)
	for _, s := range strings.Split(col[4], ",") {
		v, e := strconv.ParseFloat(s, 64)
		ruleCheck(t, e == nil, "point %q", s)
		points = append(points, T(v))
	}
	budget, be := strconv.ParseUint(col[10], 10, 32)
	ruleCheck(t, be == nil, "budget %q", col[10])
	o := Options[T]{T(num(8)), T(num(9)), uint32(budget)}
	calls := uint32(0)
	g := qagpIntegrand[T](col[1], num(2), num(3))
	f := func(x T) T { calls++; return g(x) }
	r, err := QAGP(f, 0, 1, points, o, NewWorkspace[T](DefaultCapacity))
	if col[11] != "converged" {
		if col[11] == "points" {
			ruleCheck(t, errors.Is(err, ErrInvalidInput), "%s: want invalid input, got %v", line, err)
		} else {
			ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "%s: want non-finite, got %v", line, err)
		}
		return false
	}
	tol, want, scipy := num(7), num(5), num(6)
	ruleCheck(t, err == nil && r.IsConverged(), "%s: %v %+v", line, err, r)
	ruleCheck(t, math.Abs(float64(r.Value)-want) <= tol, "%s: value %v", line, r.Value)
	ruleCheck(t, math.Abs(float64(r.Value)-scipy) <= tol+math.Abs(scipy-want), "%s: scipy", line)
	ruleCheck(t, r.Abserr <= o.Tolerance(r.Value), "%s: error estimate", line)
	ruleCheck(t, r.Evaluations == calls && calls%21 == 0 && calls <= o.MaxEvaluations, "%s: calls %d", line, calls)
	rev := make([]T, len(points))
	for i, p := range points {
		rev[len(points)-1-i] = p
	}
	back, err := QAGP(g, 1, 0, rev, o, NewWorkspace[T](DefaultCapacity))
	ruleCheck(t, err == nil && back.IsConverged() && math.Abs(float64(r.Value+back.Value)) <= tol, "%s: reversed %v", line, back)
	return true
}
