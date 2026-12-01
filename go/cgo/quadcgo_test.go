//go:build cgo

package quadcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"

	quad "github.com/ricemath/ricemath-quad-rust/go"
	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestCallbackErrors(t *testing.T) {
	_, err := QAGS(math.Exp, math.NaN(), 1, quad.DefaultOptions[float64](), 50)
	var invalid *quad.InvalidInputError
	if !errors.Is(err, quad.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Reason == "" {
		t.Fatalf("invalid limit: %v", err)
	}
	_, err = GaussLegendre(func(float64) float64 { return math.Inf(1) }, 0, 1, 1)
	var detail *quad.NonFiniteValueError[float64]
	if !errors.Is(err, quad.ErrNonFiniteValue) || !errors.As(err, &detail) || detail.X != 0.5 || !math.IsInf(detail.Value, 1) {
		t.Fatalf("callback detail: %v", err)
	}
	marker := &struct{}{}
	defer func() {
		if recover() != marker {
			t.Error("callback panic did not reach caller")
		}
	}()
	_, _ = QAGS(func(float64) float64 { panic(marker) }, 0, 1, quad.DefaultOptions[float64](), 50)
}

var routines = map[string][]any{
	"gl":               {quad.GaussLegendre[float64], GaussLegendre, quad.GaussLegendre[float32], GaussLegendreF32},
	"gk":               {quad.GaussKronrod[float64], GaussKronrod, quad.GaussKronrod[float32], GaussKronrodF32},
	"qag":              {quad.QAG[float64], QAG, quad.QAG[float32], QAGF32},
	"qags":             {quad.QAGS[float64], QAGS, quad.QAGS[float32], QAGSF32},
	"qagi":             {quad.QAGI[float64], QAGI, quad.QAGI[float32], QAGIF32},
	"tanh_sinh":        {quad.TanhSinh[float64], TanhSinh, quad.TanhSinh[float32], TanhSinhF32},
	"exp_sinh":         {quad.ExpSinh[float64], ExpSinh, quad.ExpSinh[float32], ExpSinhF32},
	"sinh_sinh":        {quad.SinhSinh[float64], SinhSinh, quad.SinhSinh[float32], SinhSinhF32},
	"romberg":          {quad.Romberg[float64], Romberg, quad.Romberg[float32], RombergF32},
	"adaptive_simpson": {quad.AdaptiveSimpson[float64], AdaptiveSimpson, quad.AdaptiveSimpson[float32], AdaptiveSimpsonF32},
	"trapezoid":        {quad.Trapezoid[float64], Trapezoid, quad.Trapezoid[float32], TrapezoidF32},
	"trapezoid_x":      {quad.TrapezoidX[float64], TrapezoidX, quad.TrapezoidX[float32], TrapezoidXF32},
	"simpson":          {quad.Simpson[float64], Simpson, quad.Simpson[float32], SimpsonF32},
}

func invoke[T quad.Float](name string, c bool, args ...any) (any, error) {
	index := 0
	if _, ok := any(T(0)).(float32); ok {
		index = 2
	}
	if c {
		index++
	}
	values := make([]reflect.Value, len(args))
	for i, v := range args {
		values[i] = reflect.ValueOf(v)
	}
	out := reflect.ValueOf(routines[name][index]).Call(values)
	if !out[1].IsNil() {
		return out[0].Interface(), out[1].Interface().(error)
	}
	return out[0].Interface(), nil
}

func number(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func values[T quad.Float](t *testing.T, s string) []T {
	t.Helper()
	vs, err := fixture.Floats(s)
	if err != nil {
		t.Fatal(err)
	}
	result := make([]T, len(vs))
	for i, v := range vs {
		result[i] = T(v)
	}
	return result
}

func closeTo(t *testing.T, a, b, tol float64) {
	t.Helper()
	if !(math.Abs(a-b) <= tol) {
		t.Fatalf("%g != %g (tol %g)", a, b, tol)
	}
}

func TestAgreement(t *testing.T) { t.Run("f64", agreement[float64]); t.Run("f32", agreement[float32]) }

func agreement[T quad.Float](t *testing.T) {
	suffix := ""
	if _, ok := any(T(0)).(float32); ok {
		suffix = "_f32"
	}
	ps, err := catalog.ReadProblems("../../tests/fixtures/problems" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	problems := make(map[string]catalog.Problem, len(ps))
	for _, p := range ps {
		problems[p.ID] = p
	}
	for _, kind := range []string{"cases", "rules", "samples", "sequences"} {
		table, err := fixture.Read("../../tests/fixtures/" + kind + suffix + ".tsv")
		if err != nil {
			t.Fatal(err)
		}
		counts := map[string]int{}
		totals := map[string]int{}
		for _, row := range table.Rows {
			name := row[0]
			totals[name]++
			a, b := replayRow[T](t, kind, row, problems)
			if math.Float64bits(float64(a)) == math.Float64bits(float64(b)) {
				counts[name]++
			}
		}
		for name, total := range totals {
			t.Logf("%s %s equal value bits: %d/%d", kind, name, counts[name], total)
		}
	}
}

func replayRow[T quad.Float](t *testing.T, kind string, row []string, problems map[string]catalog.Problem) (T, T) {
	t.Helper()
	if kind == "samples" || kind == "sequences" {
		return replayData[T](t, kind, row)
	}
	p := problems[row[1]]
	f := func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }
	args := []any{f, T(p.A), T(p.B)}
	name := row[0]
	if kind == "rules" {
		return replayRule[T](t, row, args)
	}
	o := quad.Options[T]{Epsabs: T(number(t, row[2])), Epsrel: T(number(t, row[3])), MaxEvaluations: uint32(number(t, row[5]))}
	if name == "sinh_sinh" {
		args = args[:1]
	}
	if name == "qag" {
		args = append(args, quad.PairGk21)
	}
	args = append(args, o)
	cg := append([]any(nil), args...)
	if name == "qag" || name == "qags" || name == "qagi" {
		args = append(args, quad.NewWorkspace[T](50))
		cg = append(cg, uint32(50))
	}
	a, ea := invoke[T](name, false, args...)
	b, eb := invoke[T](name, true, cg...)
	if (ea == nil) != (eb == nil) {
		t.Fatalf("%s %s: errors %v %v", name, row[1], ea, eb)
	}
	if ea != nil {
		return T(math.NaN()), T(math.NaN())
	}
	x, y := a.(quad.Integral[T]), b.(quad.Integral[T])
	if row[6] == "converged" {
		tol := number(t, row[4])
		closeTo(t, float64(x.Value), p.O, tol)
		closeTo(t, float64(y.Value), p.O, tol)
		closeTo(t, float64(x.Value), float64(y.Value), 2*tol)
		if x.Status != y.Status || !x.IsConverged() {
			t.Fatalf("%s %s: statuses %v %v", name, row[1], x.Status, y.Status)
		}
	}
	return x.Value, y.Value
}

func replayData[T quad.Float](t *testing.T, kind string, row []string) (T, T) {
	t.Helper()
	var a, b T
	var ea, eb error
	var o, tol float64
	if kind == "sequences" {
		terms := values[T](t, row[1])
		tab := quad.NewEpsilonTable[T]()
		var x quad.Extrapolation[T]
		for _, v := range terms {
			x = tab.Push(v)
		}
		y, e := epsilon(terms)
		a, b, eb = x.Value, y.Value, e
		o, tol = number(t, row[2]), number(t, row[5])
	} else {
		args := []any{values[T](t, row[5]), T(0)}
		if row[0] != "trapezoid_x" {
			args[1] = T(number(t, row[3]))
		}
		if row[0] == "trapezoid_x" {
			args = []any{values[T](t, row[4]), values[T](t, row[5])}
		}
		x, e := invoke[T](row[0], false, args...)
		y, f := invoke[T](row[0], true, args...)
		a, b, ea, eb = x.(T), y.(T), e, f
		o, tol = number(t, row[6]), number(t, row[9])
	}
	if ea != nil || eb != nil {
		t.Fatalf("%s: %v %v", row[0], ea, eb)
	}
	closeTo(t, float64(a), o, tol)
	closeTo(t, float64(b), o, tol)
	closeTo(t, float64(a), float64(b), tol)
	return a, b
}
func BenchmarkQAGSGo(b *testing.B)           { benchmark(b, false, true) }
func BenchmarkQAGSCgo(b *testing.B)          { benchmark(b, true, true) }
func BenchmarkGaussLegendreGo(b *testing.B)  { benchmark(b, false, false) }
func BenchmarkGaussLegendreCgo(b *testing.B) { benchmark(b, true, false) }
func benchmark(b *testing.B, c, adaptive bool) {
	f := func(x float64) float64 { return 1 / math.Sqrt(x) }
	work := quad.NewWorkspace[float64](50)
	opts := quad.DefaultOptions[float64]()
	if !adaptive {
		f = math.Exp
	}
	b.ResetTimer()
	for range b.N {
		var err error
		switch {
		case adaptive && c:
			_, err = QAGS(f, 0, 1, opts, 50)
		case adaptive:
			_, err = quad.QAGS(f, 0, 1, opts, work)
		case c:
			_, err = GaussLegendre(f, 0, 1, 20)
		default:
			_, err = quad.GaussLegendre(f, 0, 1, 20)
		}
		if err != nil {
			b.Fatal(err)
		}
	}
}

func replayRule[T quad.Float](t *testing.T, row []string, args []any) (T, T) {
	t.Helper()
	name := row[0]
	n := uint32(number(t, name[2:]))
	if strings.HasPrefix(name, "gl") {
		name = "gl"
		args = append(args, n)
	} else {
		name = "gk"
		args = append(args, quad.Pair(n/10))
	}
	a, ea := invoke[T](name, false, args...)
	b, eb := invoke[T](name, true, args...)
	if ea != nil || eb != nil {
		t.Fatalf("%s %s: %v %v", row[0], row[1], ea, eb)
	}
	if name == "gk" {
		x, y := a.(quad.RuleEstimate[T]), b.(quad.RuleEstimate[T])
		closeTo(t, float64(x.Resabs), float64(y.Resabs), number(t, row[8]))
		closeTo(t, float64(x.Resasc), float64(y.Resasc), number(t, row[8]))
		a, b = x.Result, y.Result
	}
	x, y := a.(T), b.(T)
	closeTo(t, float64(x), float64(y), number(t, row[8]))
	return x, y
}
