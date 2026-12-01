//go:build cgo

package quadcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"

	q "github.com/ricemath/ricemath-quad-rust/go"
	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestCallbackErrors(t *testing.T) {
	_, err := QAGS(math.Exp, math.NaN(), 1, q.DefaultOptions[float64](), 50)
	var invalid *q.InvalidInputError
	require(t, errors.Is(err, q.ErrInvalidInput) && errors.As(err, &invalid) && invalid.Reason == "the limits must be finite", err)
	_, err = GaussLegendre(func(float64) float64 { return math.Inf(1) }, 0, 1, 1)
	var detail *q.NonFiniteValueError[float64]
	require(t, errors.Is(err, q.ErrNonFiniteValue) && errors.As(err, &detail) && detail.X == 0.5 && math.IsInf(detail.Value, 1), err)
	marker := &struct{}{}
	defer func() { require(t, recover() == marker, "callback panic did not reach caller") }()
	_, _ = QAGS(func(float64) float64 { panic(marker) }, 0, 1, q.DefaultOptions[float64](), 50)
}

var routines = map[string][]any{
	"gl":               {q.GaussLegendre[float64], GaussLegendre, q.GaussLegendre[float32], GaussLegendreF32},
	"gk":               {q.GaussKronrod[float64], GaussKronrod, q.GaussKronrod[float32], GaussKronrodF32},
	"qag":              {q.QAG[float64], QAG, q.QAG[float32], QAGF32},
	"qags":             {q.QAGS[float64], QAGS, q.QAGS[float32], QAGSF32},
	"qagi":             {q.QAGI[float64], QAGI, q.QAGI[float32], QAGIF32},
	"tanh_sinh":        {q.TanhSinh[float64], TanhSinh, q.TanhSinh[float32], TanhSinhF32},
	"exp_sinh":         {q.ExpSinh[float64], ExpSinh, q.ExpSinh[float32], ExpSinhF32},
	"sinh_sinh":        {q.SinhSinh[float64], SinhSinh, q.SinhSinh[float32], SinhSinhF32},
	"romberg":          {q.Romberg[float64], Romberg, q.Romberg[float32], RombergF32},
	"adaptive_simpson": {q.AdaptiveSimpson[float64], AdaptiveSimpson, q.AdaptiveSimpson[float32], AdaptiveSimpsonF32},
	"trapezoid":        {q.Trapezoid[float64], Trapezoid, q.Trapezoid[float32], TrapezoidF32},
	"trapezoid_x":      {q.TrapezoidX[float64], TrapezoidX, q.TrapezoidX[float32], TrapezoidXF32},
	"simpson":          {q.Simpson[float64], Simpson, q.Simpson[float32], SimpsonF32},
	"epsilon":          {extrapolate[float64], EpsilonLimit, extrapolate[float32], EpsilonLimitF32},
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func number(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	require(t, err == nil && ok, s, err)
	return v
}

func values[T q.Float](t *testing.T, s string) []T {
	v, err := fixture.Floats(s)
	require(t, err == nil, err)
	result := make([]T, len(v))
	for i := range v {
		result[i] = T(v[i])
	}
	return result
}

func extrapolate[T q.Float](terms []T) (q.Extrapolation[T], error) {
	tab := q.NewEpsilonTable[T]()
	var r q.Extrapolation[T]
	for _, v := range terms {
		r = tab.Push(v)
	}
	return r, nil
}

func closeTo(t *testing.T, a, b, tol float64) {
	t.Helper()
	require(t, math.Abs(a-b) <= tol, a, b, tol)
}

func invoke[T q.Float](name string, c bool, args []any) (T, q.Status, bool) {
	index := 0
	if _, ok := any(T(0)).(float32); ok {
		index = 2
	}
	if c {
		index++
	}
	vs := make([]reflect.Value, len(args))
	for i, v := range args {
		vs[i] = reflect.ValueOf(v)
	}
	out := reflect.ValueOf(routines[name][index]).Call(vs)
	ok := out[1].IsNil()
	switch r := out[0].Interface().(type) {
	case q.Integral[T]:
		return r.Value, r.Status, ok
	case q.RuleEstimate[T]:
		return r.Result, q.StatusConverged, ok
	case q.Extrapolation[T]:
		return r.Value, q.StatusConverged, ok
	default:
		return out[0].Interface().(T), q.StatusConverged, ok
	}
}

func TestAgreement(t *testing.T) { t.Run("f64", agreement[float64]); t.Run("f32", agreement[float32]) }

func agreement[T q.Float](t *testing.T) {
	suffix := ""
	if _, ok := any(T(0)).(float32); ok {
		suffix = "_f32"
	}
	ps, err := catalog.ReadProblems("../../tests/fixtures/problems" + suffix + ".tsv")
	require(t, err == nil, err)
	problems := make(map[string]catalog.Problem, len(ps))
	for _, p := range ps {
		problems[p.ID] = p
	}
	for _, kind := range []string{"cases", "rules", "samples", "sequences"} {
		table, err := fixture.Read("../../tests/fixtures/" + kind + suffix + ".tsv")
		require(t, err == nil, err)
		counts, totals := map[string]int{}, map[string]int{}
		for _, row := range table.Rows {
			a, b := replay[T](t, kind, row, problems)
			totals[row[0]]++
			if !math.IsNaN(float64(a)) && math.Float64bits(float64(a)) == math.Float64bits(float64(b)) {
				counts[row[0]]++
			}
		}
		for name, total := range totals {
			t.Logf("%s %s equal value bits: %d/%d", kind, name, counts[name], total)
		}
	}
}

func replay[T q.Float](t *testing.T, kind string, row []string, ps map[string]catalog.Problem) (T, T) {
	t.Helper()
	name := row[0]
	args, cg, o, tol := arguments[T](t, kind, row, ps)
	switch kind {
	case "rules":
		name = name[:2]
	case "sequences":
		name = "epsilon"
	}
	a, sx, okx := invoke[T](name, false, args)
	b, sy, oky := invoke[T](name, true, cg)
	require(t, okx == oky, kind, row, "success mismatch")
	if !okx {
		require(t, kind == "cases" && row[6] != "converged", row)
		return T(math.NaN()), T(math.NaN())
	}
	if kind == "cases" && row[6] != "converged" {
		return a, b
	}
	factor := 1.0
	if kind == "cases" {
		require(t, sx == q.StatusConverged && sy == q.StatusConverged, row, sx, sy)
		factor = 2
	}
	closeTo(t, float64(a), float64(b), factor*tol)
	closeTo(t, float64(a), o, tol)
	closeTo(t, float64(b), o, tol)
	return a, b
}

func arguments[T q.Float](t *testing.T, kind string, row []string, ps map[string]catalog.Problem) ([]any, []any, float64, float64) {
	t.Helper()
	p, name := ps[row[1]], row[0]
	f := func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }
	args := []any{f, T(p.A), T(p.B)}
	o := p.O
	switch kind {
	case "sequences":
		args = []any{values[T](t, row[1])}
		return args, args, number(t, row[2]), number(t, row[5])
	case "samples":
		args = append(make([]any, 0, 3), values[T](t, row[5]), T(0))
		if name == "trapezoid_x" {
			args[0], args[1] = values[T](t, row[4]), values[T](t, row[5])
		} else {
			args[1] = T(number(t, row[3]))
		}
		return args, args, number(t, row[6]), number(t, row[9])
	case "rules":
		n := uint32(number(t, name[2:]))
		var key any = n
		if strings.HasPrefix(name, "gk") {
			key = q.Pair(n / 10)
		}
		args = append(args, key)
		return args, args, number(t, row[2]), number(t, row[8])
	}
	if name == "sinh_sinh" {
		args = args[:1]
	}
	if name == "qag" {
		args = append(args, q.PairGk21)
	}
	args = append(args, q.Options[T]{Epsabs: T(number(t, row[2])), Epsrel: T(number(t, row[3])), MaxEvaluations: uint32(number(t, row[5]))})
	cg := append([]any(nil), args...)
	if name == "qag" || name == "qags" || name == "qagi" {
		args = append(args, q.NewWorkspace[T](50))
		cg = append(cg, uint32(50))
	}
	return args, cg, o, number(t, row[4])
}

func BenchmarkQAGSGo(b *testing.B)           { benchmark(b, 0) }
func BenchmarkQAGSCgo(b *testing.B)          { benchmark(b, 1) }
func BenchmarkGaussLegendreGo(b *testing.B)  { benchmark(b, 2) }
func BenchmarkGaussLegendreCgo(b *testing.B) { benchmark(b, 3) }
func benchmark(b *testing.B, index int) {
	f := func(x float64) float64 { return 1 / math.Sqrt(x) }
	w, o := q.NewWorkspace[float64](50), q.DefaultOptions[float64]()
	run := []func() error{
		func() error { _, e := q.QAGS(f, 0, 1, o, w); return e },
		func() error { _, e := QAGS(f, 0, 1, o, 50); return e },
		func() error { _, e := q.GaussLegendre(math.Exp, 0, 1, 20); return e },
		func() error { _, e := GaussLegendre(math.Exp, 0, 1, 20); return e },
	}[index]
	b.ResetTimer()
	for range b.N {
		if err := run(); err != nil {
			b.Fatal(err)
		}
	}
}
