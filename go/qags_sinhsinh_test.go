package quad

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
)

func TestQAGSSinhSinhReplay(t *testing.T) {
	t.Run("f64", qagsSinhReplay[float64])
	t.Run("f32", qagsSinhReplay[float32])
}

func qagsSinhReplay[T Float](t *testing.T) {
	qagsNote := 57
	if is32[T]() {
		qagsNote = 28
	}
	r := replayRoutine(t, "qags", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return QAGS(f, a, b, o, NewWorkspace[T](DefaultCapacity))
	})
	t.Logf("qags: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, qagsNote)
	ruleCheck(t, r.rows == 58 && r.convergedRows == qagsNote, "QAGS: %+v", r)
	r = replayRoutine(t, "sinh_sinh", func(_ catalog.Problem, f func(T) T, _, _ T, o Options[T]) (Integral[T], error) {
		return SinhSinh(f, o)
	})
	t.Logf("sinh_sinh: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, 5)
	ruleCheck(t, r.rows == 5 && r.convergedRows == 5, "SinhSinh: %+v", r)
}

func TestQAGSInputRules(t *testing.T) {
	o, w := DefaultOptions[float64](), NewWorkspace[float64](50)
	for _, limit := range []float64{math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := QAGS(func(float64) float64 { t.Fatal("evaluated"); return 0 }, limit, 1, o, w)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "a %v: %v", limit, err)
		_, err = QAGS(func(float64) float64 { t.Fatal("evaluated"); return 0 }, 0, limit, o, w)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "b %v: %v", limit, err)
	}
	r, err := QAGS(func(float64) float64 { t.Fatal("evaluated"); return 0 }, 2, 2, o, w)
	ruleCheck(t, err == nil && r.Value == 0 && r.Evaluations == 0 && r.Status == StatusConverged, "equal: %+v %v", r, err)
	_, err = QAGS(func(x float64) float64 {
		if x == 0.5 {
			return math.NaN()
		}
		return x
	}, 0, 1, o, w)
	ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "non-finite: %v", err)
	for _, bad := range []Options[float64]{{-1, o.Epsrel, 100}, {0, TNaN[float64](), 100}, {0, 1e-8, 0}, {0, 0, 100}} {
		_, err = QAGS(func(float64) float64 { t.Fatal("evaluated"); return 0 }, 0, 1, bad, w)
		want := bad.Validate()
		ruleCheck(t, err != nil && want != nil && err.Error() == want.Error(), "options %+v: %v want %v", bad, err, want)
	}
}

func TNaN[T Float]() T { return T(math.NaN()) }

func TestQAGSSquareRoot(t *testing.T) {
	o := DefaultOptions[float64]()
	r, err := QAGS(func(x float64) float64 { return 1 / math.Sqrt(x) }, 0, 1, o, NewWorkspace[float64](DefaultCapacity))
	ruleCheck(t, err == nil && r.Status == StatusConverged && math.Abs(r.Value-2) <= float64(o.Tolerance(2)), "%+v %v", r, err)
}

func TestSinhSinhGaussian(t *testing.T) {
	o := DefaultOptions[float64]()
	r, err := SinhSinh(func(x float64) float64 { return math.Exp(-x * x) }, o)
	ruleCheck(t, err == nil && math.Abs(r.Value-math.Sqrt(math.Pi)) <= float64(o.Tolerance(r.Value)), "%+v %v", r, err)
}

func TestSinhSinhErrorsAndBudget(t *testing.T) {
	o := DefaultOptions[float64]()
	o.MaxEvaluations = 0
	_, err := SinhSinh(func(float64) float64 { t.Fatal("evaluated"); return 0 }, o)
	ruleCheck(t, errors.Is(err, ErrInvalidInput), "invalid: %v", err)
	o.MaxEvaluations = 100
	_, err = SinhSinh(func(float64) float64 { return math.Inf(1) }, o)
	var nf *NonFiniteValueError[float64]
	ruleCheck(t, errors.As(err, &nf) && nf.X == 0, "non-finite: %v", err)
	o.Epsabs, o.Epsrel = 1e-30, 0
	for _, budget := range []uint32{1, 13, 30, 60} {
		o.MaxEvaluations = budget
		nodes := make([]float64, 0, budget)
		r, err := SinhSinh(func(x float64) float64 { nodes = append(nodes, x); return math.Exp(-x * x) }, o)
		same := map[float64]bool{}
		for _, x := range nodes {
			same[x] = true
		}
		ruleCheck(t, err == nil && r.Status == StatusEvaluationLimit && r.Evaluations == uint32(len(nodes)) && r.Evaluations <= budget && finite(r.Value) && finite(r.Abserr) && len(same) == len(nodes), "budget %d: %+v nodes %d %v", budget, r, len(nodes), err)
	}
}

func qagsEstimate(result, abserr, asc float64) RuleEstimate[float64] {
	return RuleEstimate[float64]{result, abserr, math.Abs(result), asc, 1}
}

func qagsOpts(tol float64) Options[float64] {
	o := DefaultOptions[float64]()
	o.Epsabs, o.Epsrel = tol, 0
	return o
}

func TestQAGSRoundoffCounters(t *testing.T) {
	for saturated := range 4 {
		calls := 0
		w := NewWorkspace[float64](16)
		r, err := qagsAdaptive(func(a, b float64) (RuleEstimate[float64], error) {
			calls++
			width, abserr := b-a, 0.0
			if a == 0 {
				abserr = math.Pow(b, 0.001)
			}
			asc := 2 * width
			if calls > 1 && (calls%2 == saturated || saturated == 2) {
				asc = abserr
			}
			return qagsEstimate(width*(1+float64((calls*17)%23)*1e-8), abserr, asc), nil
		}, 0, 1, 1, qagsOpts(1e-30), w)
		status, steps := StatusSubdivisionLimit, uint32(16)
		if saturated == 3 {
			status, steps = StatusRoundoff, 11
		}
		ruleCheck(t, err == nil && r.Status == status && r.Steps == steps && r.Evaluations == 2*steps-1, "saturated %d: %+v %v", saturated, r, err)
	}
}

func TestQAGSPartition(t *testing.T) {
	minPos := float64(minPositive[float64]())
	for _, c := range []struct {
		start, end, right float64
		status            Status
	}{
		{0, 1, 0.125, StatusSubdivisionLimit},
		{0, 1, 0.25, StatusSubdivisionLimit},
		{0, 1, 0.5, StatusSubdivisionLimit},
		{0, minPos, 0.25, StatusBadIntegrand},
		{1, 1 + 1.0/(1<<45), 0.25, StatusBadIntegrand},
	} {
		w := NewWorkspace[float64](2)
		r, err := qagsAdaptive(func(a, b float64) (RuleEstimate[float64], error) {
			abserr := 1.0
			if b-a != c.end-c.start {
				abserr = 0.25
				if a != c.start {
					abserr = c.right
				}
			}
			return qagsEstimate(b-a, abserr, 2), nil
		}, c.start, c.end, 1, qagsOpts(0.375), w)
		segs := w.Segments()
		wantA := c.start
		if c.right > 0.25 {
			wantA = (c.start + c.end) * 0.5
		}
		ruleCheck(t, err == nil && r.Value == c.end-c.start && r.Abserr == 0.25+c.right && r.Evaluations == 3 && r.Steps == 2 && r.Status == c.status, "result %v: %+v %v", c, r, err)
		ruleCheck(t, len(segs) == 2 && segs[0].A == wantA && segs[0].Abserr == math.Max(0.25, c.right) && segs[0].Level == 1 && segs[1].Level == 1, "segments %v: %+v", c, segs)
	}
	w := NewWorkspace[float64](4)
	_, err := qagsAdaptive(func(a, b float64) (RuleEstimate[float64], error) {
		return qagsEstimate(b-a, 1, 1), nil
	}, 0, 1, 1, qagsOpts(1e-30), w)
	segs := w.Segments()
	ruleCheck(t, err == nil && len(segs) == 4 && segs[2].A == 0.25 && segs[3].A == 0.75, "order: %+v %v", segs, err)
}

func TestQAGSExtrapolatedZero(t *testing.T) {
	for _, resabs := range []float64{1, 1000} {
		w := NewWorkspace[float64](50)
		r, err := qagsAdaptive(func(a, b float64) (RuleEstimate[float64], error) {
			value, abserr := 0.0, 0.0
			if a == 0 {
				value, abserr = b*b, b*0.125
			}
			e := qagsEstimate(value, abserr, 2)
			e.Resabs = value
			if b == 1 {
				e.Resabs = resabs
			}
			return e, nil
		}, 0, 1, 1, qagsOpts(1e-30), w)
		want := StatusConverged
		if resabs == 1 {
			want = StatusDivergent
		}
		ruleCheck(t, err == nil && math.Float64bits(r.Value) == math.Float64bits(0) && math.Float64bits(r.Abserr) == math.Float64bits(0) && r.Status == want && r.Evaluations == 2*r.Steps-1 && r.Steps > 3, "resabs %v: %+v %v", resabs, r, err)
	}
}

func TestQAGSIncreasingErrors(t *testing.T) {
	for _, c := range []struct {
		flat  bool
		scale float64
	}{{false, 1}, {true, 1}, {true, 1e-8}} {
		calls := 0
		w := NewWorkspace[float64](40)
		r, err := qagsAdaptive(func(a, b float64) (RuleEstimate[float64], error) {
			calls++
			abserr := 1.0
			if c.flat {
				abserr = b - a
			}
			return qagsEstimate(c.scale*(1+float64((calls*17)%23)/256), abserr, 2), nil
		}, 0, 1, 1, qagsOpts(1e-30), w)
		if c.scale < 1 {
			ruleCheck(t, err == nil && r.Status == StatusDivergent && r.Steps == 40 && r.Evaluations == 79, "scale: %+v %v", r, err)
			continue
		}
		status, abserr, steps, evals := StatusRoundoff, 30.0, uint32(30), uint32(59)
		if c.flat {
			status, abserr, steps, evals = StatusSubdivisionLimit, 1, 40, 79
		}
		sum, _ := w.Sums()
		ruleCheck(t, err == nil && r.Status == status && r.Steps == steps && r.Evaluations == evals && r.Abserr == abserr && r.Value == sum, "flat %v: %+v sum %g %v", c.flat, r, sum, err)
	}
}
