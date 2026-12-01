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

func extrapolate[T q.Float](terms []T) q.Extrapolation[T] {
	tab := q.NewEpsilonTable[T]()
	var r q.Extrapolation[T]
	for _, v := range terms {
		r = tab.Push(v)
	}
	return r
}

func closeTo(t *testing.T, a, b, tol float64) {
	t.Helper()
	require(t, math.Abs(a-b) <= tol, a, b, tol)
}

func invoke[T q.Float](t *testing.T, fn any, kind string, row []string, p catalog.Problem) (T, q.Status, bool) {
	num := func(i int) T { return T(number(t, row[i])) }
	slices, scalars := [][]T(nil), []T{T(p.A), T(p.B)}
	key, o := uint32(50), q.Options[T]{}
	switch kind {
	case "cases":
		o = q.Options[T]{Epsabs: num(2), Epsrel: num(3), MaxEvaluations: uint32(num(5))}
	case "rules":
		key = uint32(number(t, row[0][2:]))
	case "samples":
		slices, scalars = [][]T{values[T](t, row[5])}, []T{num(3)}
		if row[0] == "trapezoid_x" {
			slices = [][]T{values[T](t, row[4]), slices[0]}
		}
	case "sequences":
		slices = [][]T{values[T](t, row[1])}
	}
	pair := q.PairGk21
	if kind == "rules" {
		pair = q.Pair(key / 10)
	}
	f := func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }
	byType := map[reflect.Type][]any{
		reflect.TypeFor[func(T) T](): {f}, reflect.TypeFor[q.Options[T]](): {o},
		reflect.TypeFor[q.Pair](): {pair}, reflect.TypeFor[uint32](): {key},
		reflect.TypeFor[*q.Workspace[T]](): {q.NewWorkspace[T](50)},
	}
	for _, v := range slices {
		byType[reflect.TypeFor[[]T]()] = append(byType[reflect.TypeFor[[]T]()], v)
	}
	for _, v := range scalars {
		byType[reflect.TypeFor[T]()] = append(byType[reflect.TypeFor[T]()], v)
	}
	fnValue := reflect.ValueOf(fn)
	args := make([]reflect.Value, fnValue.Type().NumIn())
	for i := range args {
		key := fnValue.Type().In(i)
		args[i] = reflect.ValueOf(byType[key][0])
		byType[key] = byType[key][1:]
	}
	out := fnValue.Call(args)
	ok := len(out) == 1 || out[1].IsNil()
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
	p := ps[row[1]]
	o, tol := p.O, 0.0
	index := 0
	if _, ok := any(T(0)).(float32); ok {
		index = 2
	}
	switch kind {
	case "cases":
		tol = number(t, row[4])
	case "rules":
		name, o, tol = name[:2], number(t, row[2]), number(t, row[8])
	case "sequences":
		name, o, tol = "epsilon", number(t, row[2]), number(t, row[5])
	case "samples":
		o, tol = number(t, row[6]), number(t, row[9])
	}
	a, sx, okx := invoke[T](t, routines[name][index], kind, row, p)
	b, sy, oky := invoke[T](t, routines[name][index+1], kind, row, p)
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
