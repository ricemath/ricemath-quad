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
	if !errors.Is(err, quad.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Reason != "the limits must be finite" {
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

func values[T quad.Float](t *testing.T, s string) []T {
	v, err := fixture.Floats(s)
	require(t, err == nil, err)
	result := make([]T, len(v))
	for i := range v {
		result[i] = T(v[i])
	}
	return result
}

func extrapolate[T quad.Float](terms []T) (quad.Extrapolation[T], error) {
	tab := quad.NewEpsilonTable[T]()
	var r quad.Extrapolation[T]
	for _, v := range terms {
		r = tab.Push(v)
	}
	return r, nil
}

func closeTo(t *testing.T, a, b, tol float64) {
	t.Helper()
	require(t, math.Abs(a-b) <= tol, a, b, tol)
}

func invoke[T quad.Float](name string, c bool, args []any) (T, quad.Status, bool) {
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
	value, status := out[0], quad.StatusConverged
	if value.Kind() == reflect.Struct {
		if field := value.FieldByName("Status"); field.IsValid() {
			status = quad.Status(field.Int())
		}
		field := value.FieldByName("Value")
		if !field.IsValid() {
			field = value.FieldByName("Result")
		}
		value = field
	}
	return T(value.Float()), status, out[1].IsNil()
}

func TestAgreement(t *testing.T) { t.Run("f64", agreement[float64]); t.Run("f32", agreement[float32]) }

func agreement[T quad.Float](t *testing.T) {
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

func replay[T quad.Float](t *testing.T, kind string, row []string, ps map[string]catalog.Problem) (T, T) {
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
		require(t, sx == quad.StatusConverged && sy == quad.StatusConverged, row, sx, sy)
		factor = 2
	}
	closeTo(t, float64(a), float64(b), factor*tol)
	closeTo(t, float64(a), o, tol)
	closeTo(t, float64(b), o, tol)
	return a, b
}

func arguments[T quad.Float](t *testing.T, kind string, row []string, ps map[string]catalog.Problem) ([]any, []any, float64, float64) {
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
			key = quad.Pair(n / 10)
		}
		args = append(args, key)
		return args, args, number(t, row[2]), number(t, row[8])
	}
	if name == "sinh_sinh" {
		args = args[:1]
	}
	if name == "qag" {
		args = append(args, quad.PairGk21)
	}
	args = append(args, quad.Options[T]{Epsabs: T(number(t, row[2])), Epsrel: T(number(t, row[3])), MaxEvaluations: uint32(number(t, row[5]))})
	cg := append([]any(nil), args...)
	if name == "qag" || name == "qags" || name == "qagi" {
		args = append(args, quad.NewWorkspace[T](50))
		cg = append(cg, uint32(50))
	}
	return args, cg, o, number(t, row[4])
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
