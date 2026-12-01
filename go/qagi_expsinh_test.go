package quad

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
)

func TestQAGIExpSinhReplay(t *testing.T) {
	t.Run("f64", infiniteReplay[float64])
	t.Run("f32", infiniteReplay[float32])
}

func infiniteReplay[T Float](t *testing.T) {
	qagiRows, qagiConv, expRows, expConv := 24, 23, 19, 18
	if is32[T]() {
		qagiConv, expConv = 18, 13
	}
	r := replayRoutine(t, "qagi", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return QAGI(f, a, b, o, NewWorkspace[T](DefaultCapacity))
	})
	t.Logf("qagi: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, qagiConv)
	ruleCheck(t, r.rows == qagiRows && r.convergedRows >= qagiConv, "QAGI: %+v", r)
	r = replayRoutine(t, "exp_sinh", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return ExpSinh(f, a, b, o)
	})
	t.Logf("exp_sinh: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, expConv)
	ruleCheck(t, r.rows == expRows && r.convergedRows >= expConv, "ExpSinh: %+v", r)
}

func TestQAGIInvalidLimits(t *testing.T) {
	inf, nan := math.Inf(1), math.NaN()
	for _, l := range [][2]float64{{0, 1}, {1, 0}, {0, 0}, {nan, inf}, {-inf, nan}, {inf, inf}, {-inf, -inf}} {
		_, err := QAGI(func(float64) float64 { t.Error("evaluated"); return 0 }, l[0], l[1], DefaultOptions[float64](), NewWorkspace[float64](50))
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "limits %v: %v", l, err)
	}
}

func wholeLineCounts[T Float](t *testing.T) {
	o := Options[T]{Epsabs: 1e-30}
	inf := T(math.Inf(1))
	for _, rules := range []uint32{1, 3, 5} {
		calls := uint32(0)
		o.MaxEvaluations = rules * 30
		r, err := QAGI(func(x T) T { calls++; return exp(-x * x) }, -inf, inf, o, NewWorkspace[T](50))
		ruleCheck(t, err == nil && r.Evaluations == rules*30 && calls == r.Evaluations && r.Status == StatusEvaluationLimit, "rules %d: %+v calls %d %v", rules, r, calls, err)
	}
}

func TestQAGIWholeLineUsesThirtyCallsPerRule(t *testing.T) {
	wholeLineCounts[float64](t)
	wholeLineCounts[float32](t)
}

func tailContract[T Float](t *testing.T) {
	o, work, inf := DefaultOptions[T](), NewWorkspace[T](50), T(math.Inf(1))
	for _, l := range [][2]T{{2, inf}, {-inf, -2}, {-inf, inf}} {
		f := func(x T) T { return exp(-fabs(x)) }
		fw, err1 := QAGI(f, l[0], l[1], o, work)
		rv, err2 := QAGI(f, l[1], l[0], o, work)
		exact := exp(T(-2))
		if !finite(l[0]) && !finite(l[1]) && l[0] != l[1] && l[0] < 0 && l[1] > 0 {
			exact = 2
		}
		ruleCheck(t, err1 == nil && err2 == nil && fw.IsConverged() && rv.Value == -fw.Value && rv.Abserr == fw.Abserr && rv.Evaluations == fw.Evaluations, "reverse %v: %+v %+v", l, fw, rv)
		ruleCheck(t, fabs(fw.Value-exact) <= o.Tolerance(exact), "value %v: %g, want %g", l, fw.Value, exact)
	}
	for _, v := range []T{inf, T(math.NaN())} {
		_, err := QAGI(func(T) T { return v }, 0, inf, o, work)
		ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "non-finite %g: %v", v, err)
	}
	bad := o
	bad.Epsabs = -1
	_, err := QAGI(func(T) T { t.Error("evaluated"); return 0 }, 0, inf, bad, work)
	ruleCheck(t, errors.Is(err, ErrInvalidInput), "invalid options: %v", err)
	o.MaxEvaluations = 14
	r, err := QAGI(func(T) T { t.Error("budget exceeded"); return 0 }, 0, inf, o, work)
	ruleCheck(t, err == nil && r.Evaluations == 0 && r.Status == StatusEvaluationLimit, "budget: %+v %v", r, err)
}

func TestQAGIReversedTailsErrorsAndBudget(t *testing.T) {
	tailContract[float64](t)
	tailContract[float32](t)
}

func TestExpSinhInvalidLimits(t *testing.T) {
	inf := math.Inf(1)
	for _, l := range [][2]float64{{0, 1}, {-inf, inf}, {inf, inf}, {math.NaN(), 0}} {
		_, err := ExpSinh(func(float64) float64 { t.Error("evaluated"); return 0 }, l[0], l[1], DefaultOptions[float64]())
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "limits %v: %v", l, err)
	}
}

func TestExpSinhOrientationsAndErrors(t *testing.T) {
	o, inf := DefaultOptions[float64](), math.Inf(1)
	for _, c := range [][3]float64{{2, inf, 1}, {-inf, 2, -1}} {
		f := func(x float64) float64 { return math.Exp(-c[2] * (x - 2)) }
		r, err1 := ExpSinh(f, c[0], c[1], o)
		rv, err2 := ExpSinh(f, c[1], c[0], o)
		ruleCheck(t, err1 == nil && err2 == nil && r.IsConverged() && math.Abs(r.Value-1) <= o.Tolerance(r.Value), "orientation %v: %+v", c, r)
		ruleCheck(t, rv.Value == -r.Value && rv.Abserr == r.Abserr && rv.Evaluations == r.Evaluations, "reverse %v: %+v %+v", c, r, rv)
	}
	var nf *NonFiniteValueError[float64]
	_, err := ExpSinh(func(float64) float64 { return math.NaN() }, 0, inf, o)
	ruleCheck(t, errors.As(err, &nf) && nf.X == 1, "non-finite: %v", err)
	o.MaxEvaluations = 0
	_, err = ExpSinh(func(float64) float64 { t.Error("evaluated"); return 0 }, 0, inf, o)
	ruleCheck(t, errors.Is(err, ErrInvalidInput), "invalid options: %v", err)
}

func TestExpSinhBudgetPreservesCompleteLevels(t *testing.T) {
	o := Options[float64]{Epsabs: 1e-30}
	for _, budget := range []uint32{1, 13, 30, 60} {
		o.MaxEvaluations = budget
		calls := uint32(0)
		r, err := ExpSinh(func(x float64) float64 { calls++; return math.Exp(-x) }, 0, math.Inf(1), o)
		ruleCheck(t, err == nil && r.Status == StatusEvaluationLimit && r.Evaluations == calls && calls <= budget && finite(r.Value) && finite(r.Abserr), "budget %d: %+v calls %d", budget, r, calls)
	}
}
