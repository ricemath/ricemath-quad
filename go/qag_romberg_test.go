package quad

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
)

func TestQAGRombergReplay(t *testing.T) {
	t.Run("f64", adaptiveReplay[float64])
	t.Run("f32", adaptiveReplay[float32])
}

func adaptiveReplay[T Float](t *testing.T) {
	for _, name := range []string{"qag", "romberg"} {
		r := replayRoutine(t, name, func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
			if name == "qag" {
				return QAG(f, a, b, PairGk21, o, NewWorkspace[T](DefaultCapacity))
			}
			return Romberg(f, a, b, o)
		})
		rows, converged := 48, 22
		if name == "qag" {
			rows, converged = 58, 33
			if is32[T]() {
				converged = 28
			}
		}
		ruleCheck(t, r.rows == rows && r.convergedRows >= converged && r.evaluations > 0, "%s report: %+v", name, r)
	}
}

func TestWorkspace(t *testing.T) {
	w := NewWorkspace[float64](4)
	_, ok := w.LargestError()
	a, e := w.Sums()
	ruleCheck(t, w.IsEmpty() && !ok && a == 0 && e == 0 && w.Capacity() == 4, "empty: %+v", w)
	w.segments = append(w.segments, Segment[float64]{Abserr: .5, Result: 1}, Segment[float64]{Abserr: 2, Result: 1}, Segment[float64]{Abserr: 2, Result: 1}, Segment[float64]{A: 3, Abserr: 1, Result: 1})
	i, ok := w.LargestError()
	a, e = w.Sums()
	ruleCheck(t, ok && i == 1 && w.Len() == 4 && a == 4 && e == 5.5 && w.Segments()[3].A == 3, "filled: %+v", w)
	w.Clear()
	ruleCheck(t, len(w.Segments()) == 0 && w.Capacity() == 4 && DefaultCapacity == 50, "clear: %+v", w)
}

func TestQAGRombergInputs(t *testing.T) {
	o := DefaultOptions[float64]()
	for _, run := range []func(func(float64) float64, float64, float64, Options[float64]) (Integral[float64], error){Romberg[float64], func(f func(float64) float64, a, b float64, o Options[float64]) (Integral[float64], error) {
		return QAG(f, a, b, PairGk21, o, NewWorkspace[float64](4))
	}} {
		noCall := func(float64) float64 { t.Fatal("unexpected evaluation"); return 0 }
		for _, bad := range []float64{math.Inf(1), math.Inf(-1), math.NaN()} {
			for _, ab := range [][2]float64{{bad, 1}, {0, bad}} {
				_, err := run(noCall, ab[0], ab[1], o)
				ruleCheck(t, errors.Is(err, ErrInvalidInput), "limits: %v", err)
			}
		}
		z, err := run(noCall, 2, 2, o)
		ruleCheck(t, err == nil && z == (Integral[float64]{}), "zero: %+v %v", z, err)
		_, err = run(func(x float64) float64 {
			if x == .5 {
				return math.NaN()
			}
			return x
		}, 0, 1, o)
		ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "nonfinite: %v", err)
		bad := o
		bad.Epsabs = -1
		_, err = run(noCall, 0, 1, bad)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "options: %v", err)
	}
	_, err := QAG(math.Cos, 0, 1, PairGk21, o, nil)
	ruleCheck(t, errors.Is(err, ErrInvalidInput), "nil workspace: %v", err)
	for _, pair := range []Pair{0, 7, -1} {
		_, err = QAG(math.Cos, 0, 1, pair, o, NewWorkspace[float64](4))
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "pair: %v", err)
	}
}

func TestQAGBudgetsAndLimits(t *testing.T) {
	o := DefaultOptions[float64]()
	peak := func(x float64) float64 { return math.Pow(x, -.9) }
	for _, pair := range AllPairs() {
		n := pair.KronrodPoints()
		for _, budget := range []uint32{n - 1, n, 3*n - 1, 3 * n} {
			o.MaxEvaluations = budget
			calls := uint32(0)
			w := NewWorkspace[float64](50)
			r, err := QAG(func(x float64) float64 { calls++; return peak(x) }, 0, 1, pair, o, w)
			expected := uint32(0)
			if budget >= n {
				expected = n
			}
			if budget >= 3*n {
				expected = 3 * n
			}
			ruleCheck(t, err == nil && r.Status == StatusEvaluationLimit && r.Evaluations == expected && calls == expected && int(r.Steps) == w.Len(), "budget %d: %+v %v", budget, r, err)
			if !w.IsEmpty() {
				a, e := w.Sums()
				ruleCheck(t, r.Value == a && r.Abserr == e, "sums: %+v", r)
			}
		}
		r, err := QAG(func(x float64) float64 { return x * x }, 0, 1, pair, DefaultOptions[float64](), NewWorkspace[float64](50))
		ruleCheck(t, err == nil && r.IsConverged() && r.Evaluations == n && math.Abs(r.Value-1.0/3) < 1e-14, "square: %+v %v", r, err)
	}
	o = DefaultOptions[float64]()
	for _, capacity := range []int{0, 1, 4} {
		w := NewWorkspace[float64](capacity)
		r, err := QAG(peak, 0, 1, PairGk21, o, w)
		ruleCheck(t, err == nil && r.Status == StatusSubdivisionLimit && w.Len() == capacity, "capacity %d: %+v %v", capacity, r, err)
	}
	o.Epsabs, o.Epsrel = 1e-30, 0
	r, err := QAG(func(float64) float64 { return 1 }, 0, 1, PairGk21, o, NewWorkspace[float64](50))
	ruleCheck(t, err == nil && r.Status == StatusRoundoff && r.Evaluations == 21, "roundoff: %+v %v", r, err)
}

func TestRombergBudgetsAndLevels(t *testing.T) {
	o := DefaultOptions[float64]()
	for _, budget := range []uint32{1, 2, 3, 32, 33} {
		o.MaxEvaluations = budget
		calls := uint32(0)
		r, err := Romberg(func(x float64) float64 { calls++; return x * x }, 0, 1, o)
		status := StatusEvaluationLimit
		if budget == 33 {
			status = StatusConverged
		}
		ruleCheck(t, err == nil && r.Evaluations == calls && calls <= budget && r.Status == status, "budget %d: %+v %v", budget, r, err)
	}
	o = Options[float64]{1e-30, 0, (1 << 19) + 1}
	r, err := Romberg(func(x float64) float64 {
		if x == 0 {
			return 1
		}
		return 0
	}, 0, 1, o)
	ruleCheck(t, err == nil && r.Status == StatusNoConvergence && r.Steps == 20 && r.Evaluations == o.MaxEvaluations, "levels: %+v %v", r, err)
}
