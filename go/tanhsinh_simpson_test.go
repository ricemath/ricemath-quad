package quad

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
)

func TestTanhSinhAdaptiveSimpsonReplay(t *testing.T) {
	t.Run("f64", tanhSimpsonReplay[float64])
	t.Run("f32", tanhSimpsonReplay[float32])
}

func tanhSimpsonReplay[T Float](t *testing.T) {
	note := 34
	if is32[T]() {
		note = 22
	}
	r := replayRoutine(t, "tanh_sinh", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return TanhSinh(f, a, b, o)
	})
	t.Logf("tanh_sinh: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, note)
	ruleCheck(t, r.rows == 58 && r.convergedRows == note, "TanhSinh %+v", r)
	r = replayRoutine(t, "adaptive_simpson", func(_ catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error) {
		return AdaptiveSimpson(f, a, b, o)
	})
	t.Logf("adaptive_simpson: rows %d, converged %d (header note %d)", r.rows, r.convergedRows, 22)
	ruleCheck(t, r.rows == 48 && r.convergedRows == 22, "AdaptiveSimpson %+v", r)
}

func TestTanhSinhInputRules(t *testing.T) {
	o, no := DefaultOptions[float64](), func(float64) float64 { t.Fatal("evaluated"); return 0 }
	for _, bad := range []float64{math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := TanhSinh(no, bad, 1, o)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "a %v", err)
		_, err = TanhSinh(no, 0, bad, o)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "b %v", err)
	}
	r, err := TanhSinh(no, 1, 1, o)
	ruleCheck(t, err == nil && r == (Integral[float64]{}), "zero %+v %v", r, err)
	_, err = TanhSinh(func(float64) float64 { return math.NaN() }, 0, 1, o)
	ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "nan %v", err)
	o.MaxEvaluations = 0
	_, err = TanhSinh(no, 0, 0, o)
	want := o.Validate()
	ruleCheck(t, err != nil && want != nil && err.Error() == want.Error(), "opts %v %v", err, want)
	r, err = TanhSinh(func(x float64) float64 {
		if x <= 0 || x >= 1 {
			t.Fatalf("endpoint %v", x)
		}
		return 1 / math.Sqrt(x)
	}, 0, 1, DefaultOptions[float64]())
	ruleCheck(t, err == nil && r.Status == StatusConverged && math.Abs(r.Value-2) < 1e-7, "sqrt %+v %v", r, err)
}

func TestTanhSinhBudgetKeepsLevels(t *testing.T) {
	o := DefaultOptions[float64]()
	o.MaxEvaluations = 1
	r, err := TanhSinh(func(float64) float64 { t.Fatal("evaluated"); return 0 }, 0, 1, o)
	ruleCheck(t, err == nil && r.Status == StatusEvaluationLimit && r.Evaluations == 0 && r.Steps == 0 && r.Value == 0, "empty %+v %v", r, err)
	full, err := TanhSinh(func(x float64) float64 { return x * x }, 0, 1, DefaultOptions[float64]())
	ruleCheck(t, err == nil && full.IsConverged() && full.Evaluations > 1, "full %+v %v", full, err)
	o.MaxEvaluations = full.Evaluations - 1
	var calls uint32
	r, err = TanhSinh(func(x float64) float64 { calls++; return x * x }, 0, 1, o)
	kept := err == nil && r.Status == StatusEvaluationLimit && r.Evaluations == calls && calls <= o.MaxEvaluations
	ruleCheck(t, kept && r.Steps > 0 && r.Steps < full.Steps, "cut %+v %d %v", r, calls, err)
	o.MaxEvaluations = r.Evaluations
	exact, err := TanhSinh(func(x float64) float64 { return x * x }, 0, 1, o)
	ruleCheck(t, err == nil && exact == r, "same %+v %+v %v", exact, r, err)
}

func TestTanhSinhShiftedSingularities(t *testing.T) {
	o := DefaultOptions[float64]()
	o.Epsabs, o.Epsrel, o.MaxEvaluations = 1e-12, 1e-10, 4096
	for _, ab := range [][2]float64{{1, 2}, {-2, -1}} {
		for _, power := range []float64{-0.25, -0.5} {
			for _, right := range []bool{false, true} {
				var calls uint32
				r, err := TanhSinh(func(x float64) float64 {
					if x <= ab[0] || x >= ab[1] {
						t.Fatalf("outside %v", x)
					}
					calls++
					d := x - ab[0]
					if right {
						d = ab[1] - x
					}
					return math.Pow(d, power)
				}, ab[0], ab[1], o)
				exact := 1 / (power + 1)
				ok := err == nil && r.IsConverged() && r.Evaluations == calls
				ruleCheck(t, ok && math.Abs(r.Value-exact) < 4*float64(o.Tolerance(exact)), "%v %v %v %+v %v", ab, power, right, r, err)
			}
		}
	}
}

func TestAdaptiveSimpsonCubic(t *testing.T) {
	r, err := AdaptiveSimpson(func(x float64) float64 { return x * x * x }, 0, 2, DefaultOptions[float64]())
	ruleCheck(t, err == nil && r.Value == 4 && r.Evaluations == 5 && r.Steps == 1 && r.Status == StatusConverged, "%+v %v", r, err)
}

func TestAdaptiveSimpsonInputs(t *testing.T) {
	o, no := DefaultOptions[float64](), func(float64) float64 { t.Fatal("evaluated"); return 0 }
	for _, limit := range []float64{math.Inf(1), math.NaN()} {
		_, err := AdaptiveSimpson(no, limit, 1, o)
		ruleCheck(t, errors.Is(err, ErrInvalidInput), "limit %v %v", limit, err)
	}
	r, err := AdaptiveSimpson(no, 2, 2, o)
	ruleCheck(t, err == nil && r.Value == 0 && r.Evaluations == 0 && r.Status == StatusConverged, "zero %+v %v", r, err)
	_, err = AdaptiveSimpson(func(x float64) float64 {
		if x == 0.25 {
			return math.NaN()
		}
		return x
	}, 0, 1, o)
	ruleCheck(t, errors.Is(err, ErrNonFiniteValue), "nan %v", err)
	for _, budget := range []uint32{1, 2, 3, 4, 5, 10, 20} {
		o.MaxEvaluations = budget
		var calls uint32
		r, err = AdaptiveSimpson(func(x float64) float64 { calls++; return x * x * x * x }, 0, 1, o)
		ruleCheck(t, err == nil && r.Evaluations == calls && calls <= budget && r.Status == StatusEvaluationLimit, "budget %d %+v %d %v", budget, r, calls, err)
	}
	o.Epsrel = math.NaN()
	_, err = AdaptiveSimpson(no, 0, 1, o)
	want := o.Validate()
	ruleCheck(t, err != nil && want != nil && err.Error() == want.Error(), "opts %v %v", err, want)
}

func TestAdaptiveSimpsonDepthLimit(t *testing.T) {
	o := DefaultOptions[float64]()
	o.Epsabs, o.Epsrel = 1e-30, 0
	r, err := AdaptiveSimpson(func(x float64) float64 {
		if x < 0.3 {
			return 0
		}
		return 1
	}, 0, 1, o)
	ruleCheck(t, err == nil && r.Status == StatusSubdivisionLimit && r.Evaluations < o.MaxEvaluations, "%+v %v", r, err)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	body, err := os.ReadFile("../src/lib.rs")
	ruleCheck(t, err == nil, "read %v", err)
	got := map[string]bool{}
	for _, line := range strings.Split(string(body), "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "pub use ") {
			continue
		}
		line = strings.TrimSuffix(strings.TrimPrefix(line, "pub use "), ";")
		if i := strings.LastIndex(line, "::"); i >= 0 {
			line = line[i+2:]
		}
		line = strings.Trim(line, "{}")
		for _, part := range strings.Split(line, ",") {
			name := strings.TrimSpace(part)
			if name != "" && name == strings.ToLower(name) {
				got[name] = true
			}
		}
	}
	want := map[string]any{
		"adaptive_simpson": AdaptiveSimpson[float64], "exp_sinh": ExpSinh[float64], "gauss_kronrod": GaussKronrod[float64],
		"gauss_legendre": GaussLegendre[float64], "qag": QAG[float64], "qagi": QAGI[float64], "qags": QAGS[float64],
		"romberg": Romberg[float64], "simpson": Simpson[float64], "sinh_sinh": SinhSinh[float64], "tanh_sinh": TanhSinh[float64],
		"trapezoid": Trapezoid[float64], "trapezoid_x": TrapezoidX[float64],
	}
	ruleCheck(t, len(got) == 13 && len(want) == 13, "counts rust %d go %d %v", len(got), len(want), got)
	for name := range want {
		ruleCheck(t, got[name], "missing %s", name)
	}
	for name := range got {
		_, ok := want[name]
		ruleCheck(t, ok, "extra %s", name)
	}
}

func TestTanhTailAndNode(t *testing.T) {
	model := tail[float64]{radius: 1, value: 1, power: -0.5}
	ruleCheck(t, model.covers(0.5) && !model.covers(1) && !model.covers(2) && !(tail[float64]{}).covers(0), "covers")
	_, _, _, _, ok := tanhNode(0, 2, 1, math.Pi, 1000)
	ruleCheck(t, !ok, "large t")
	minPos := float64(minPositive[float64]())
	_, _, _, _, ok = tanhNode(0, 2, minPos, 0.5, 0)
	ruleCheck(t, !ok, "subnormal weight")
	left, right, weight, distance, ok := tanhNode(0, 2, 4*minPos, 0.5, 0)
	ruleCheck(t, ok && weight == minPos && distance == 4*minPos && left == 4*minPos && right == 2, "node %v %v %v %v", left, right, weight, distance)
	rows := []struct {
		v  [3]float64
		ok bool
	}{
		{[3]float64{1, math.Sqrt(0.5), 0.5}, true},
		{[3]float64{-1, -math.Sqrt(0.5), -0.5}, true},
		{[3]float64{1, 0.5, 0.25}, false},
		{[3]float64{1, 1, 1}, false},
		{[3]float64{1, 2, 4}, false},
		{[3]float64{1, -0.5, 0.25}, false},
		{[3]float64{1, 0, 0}, false},
		{[3]float64{1, 0.75, 0.25}, false},
		{[3]float64{1, 0.75, 0.75}, false},
	}
	eps := math.Nextafter(1, 2) - 1
	for _, row := range rows {
		n := 0
		fitted, err := fitTail(func(float64) float64 { v := row.v[n]; n++; return v }, 1, 2, 4, 0)
		ruleCheck(t, err == nil && n == 3 && (fitted.radius == 1) == row.ok, "fit %v %+v", row.v, fitted)
		if row.ok {
			same := math.Float64bits(fitted.value) == math.Float64bits(row.v[0])
			ruleCheck(t, same && math.Abs(fitted.power+0.5) < eps, "power %+v", fitted)
		}
	}
	ratio := 1 - math.Pow(2, -28)
	y := math.Exp(-math.Log(ratio) * math.Pow(2, 26))
	values := []float64{1, ratio, ratio * ratio}
	fitted, err := fitTail(func(float64) float64 { v := values[0]; values = values[1:]; return v }, 1, y, 2*y, 0)
	ruleCheck(t, err == nil && fitted.radius == 0, "boundary %+v %v", fitted, err)
}
