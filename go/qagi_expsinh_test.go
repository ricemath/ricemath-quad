package quad

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
)

func infiniteReplay[T Float](t *testing.T) {
	qagiConv, expConv := 23, 18
	if is32[T]() {
		qagiConv, expConv = 18, 13
	}
	r := replayRoutine(t, "qagi", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return QAGI(f, a, b, o, NewWorkspace[T](DefaultCapacity))
	})
	t.Logf("qagi: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, qagiConv)
	ruleCheck(t, r.rows == 24 && r.convergedRows == qagiConv, "QAGI: %+v", r)
	r = replayRoutine(t, "exp_sinh", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return ExpSinh(f, a, b, o)
	})
	t.Logf("exp_sinh: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, expConv)
	ruleCheck(t, r.rows == 19 && r.convergedRows == expConv, "ExpSinh: %+v", r)
}

func TestQAGIExpSinhReplay(t *testing.T) {
	t.Run("f64", infiniteReplay[float64])
	t.Run("f32", infiniteReplay[float32])
}

func TestQAGIExpSinhInvalidLimits(t *testing.T) {
	inf, nan, o := math.Inf(1), math.NaN(), DefaultOptions[float64]()
	bad := func(float64) float64 { t.Error("evaluated"); return 0 }
	for _, l := range [][2]float64{{0, 1}, {1, 0}, {0, 0}, {nan, inf}, {-inf, nan}, {inf, inf}, {-inf, -inf}} {
		_, err := QAGI(bad, l[0], l[1], o, NewWorkspace[float64](50))
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "qagi %v: %v", l, err)
	}
	for _, l := range [][2]float64{{0, 1}, {-inf, inf}, {inf, inf}, {nan, 0}} {
		_, err := ExpSinh(bad, l[0], l[1], o)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "exp_sinh %v: %v", l, err)
	}
}

func qagiChecks[T Float](t *testing.T) {
	inf, o, work := T(math.Inf(1)), Options[T]{Epsabs: 1e-30}, NewWorkspace[T](50)
	for _, rules := range []uint32{1, 3, 5} {
		calls := uint32(0)
		o.MaxEvaluations = rules * 30
		r, err := QAGI(func(x T) T { calls++; return exp(-x * x) }, -inf, inf, o, work)
		ruleCheck(t, err == nil && r.Evaluations == rules*30 && calls == r.Evaluations && r.Status == StatusEvaluationLimit, "rules %d: %+v calls %d %v", rules, r, calls, err)
	}
	o = DefaultOptions[T]()
	for _, l := range [][2]T{{2, inf}, {-inf, -2}, {-inf, inf}} {
		f, exact := func(x T) T { return exp(-fabs(x)) }, exp(T(-2))
		if l[0] < 0 && l[1] > 0 {
			exact = 2
		}
		fw, err1 := QAGI(f, l[0], l[1], o, work)
		rv, err2 := QAGI(f, l[1], l[0], o, work)
		ruleCheck(t, err1 == nil && err2 == nil && fw.IsConverged() && rv.Value == -fw.Value && rv.Abserr == fw.Abserr && rv.Evaluations == fw.Evaluations, "reverse %v: %+v %+v", l, fw, rv)
		ruleCheck(t, fabs(fw.Value-exact) <= o.Tolerance(exact), "value %v: %g, want %g", l, fw.Value, exact)
	}
	_, err := QAGI(func(T) T { return T(math.NaN()) }, 0, inf, o, work)
	ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "non-finite: %v", err)
	o.MaxEvaluations = 14
	r, err := QAGI(func(T) T { t.Error("budget exceeded"); return 0 }, 0, inf, o, work)
	ruleCheck(t, err == nil && r.Evaluations == 0 && r.Status == StatusEvaluationLimit, "budget: %+v %v", r, err)
}

func TestQAGIChecks(t *testing.T) {
	t.Run("f64", qagiChecks[float64])
	t.Run("f32", qagiChecks[float32])
}

func TestExpSinhChecks(t *testing.T) {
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
	o = Options[float64]{Epsabs: 1e-30}
	for _, budget := range []uint32{1, 13, 30, 60} {
		o.MaxEvaluations = budget
		calls := uint32(0)
		r, err := ExpSinh(func(x float64) float64 { calls++; return math.Exp(-x) }, 0, inf, o)
		ruleCheck(t, err == nil && r.Status == StatusEvaluationLimit && r.Evaluations == calls && calls <= budget && finite(r.Value) && finite(r.Abserr), "budget %d: %+v calls %d", budget, r, calls)
	}
}
