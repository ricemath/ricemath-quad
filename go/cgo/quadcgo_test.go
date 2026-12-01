//go:build cgo

package quadcgo

import (
	"errors"
	"math"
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

func BenchmarkQAGSGo(b *testing.B)           { benchmark(b, 0) }
func BenchmarkQAGSCgo(b *testing.B)          { benchmark(b, 1) }
func BenchmarkGaussLegendreGo(b *testing.B)  { benchmark(b, 2) }
func BenchmarkGaussLegendreCgo(b *testing.B) { benchmark(b, 3) }
func benchmark(b *testing.B, index int) {
	f := func(x float64) float64 { return 1 / math.Sqrt(x) }
	w, o := q.NewWorkspace[float64](50), q.DefaultOptions[float64]()
	run := []func(){
		func() { _, _ = q.QAGS(f, 0, 1, o, w) },
		func() { _, _ = QAGS(f, 0, 1, o, 50) },
		func() { _, _ = q.GaussLegendre(math.Exp, 0, 1, 20) },
		func() { _, _ = GaussLegendre(math.Exp, 0, 1, 20) },
	}[index]
	b.ResetTimer()
	for range b.N {
		run()
	}
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func number(t *testing.T, s string) float64 { return values[float64](t, s)[0] }

func values[T q.Float](t *testing.T, s string) []T {
	v, err := fixture.Floats(s)
	require(t, err == nil, err)
	result := make([]T, len(v))
	for i := range v {
		result[i] = T(v[i])
	}
	return result
}

func TestAgreement(t *testing.T) { t.Run("f64", agreement[float64]); t.Run("f32", agreement[float32]) }

func agreement[T q.Float](t *testing.T) {
	suffix := ""
	if _, ok := any(T(0)).(float32); ok {
		suffix = "_f32"
	}
	ps, err := catalog.ReadProblems("../../tests/fixtures/problems" + suffix + ".tsv")
	require(t, err == nil, err)
	problems := map[string]catalog.Problem{}
	for _, p := range ps {
		problems[p.ID] = p
	}
	for _, kind := range []string{"cases", "rules", "samples", "sequences"} {
		table, err := fixture.Read("../../tests/fixtures/" + kind + suffix + ".tsv")
		require(t, err == nil, err)
		counts, totals := map[string]int{}, map[string]int{}
		for _, row := range table.Rows {
			a, b, tol := replay[T](t, kind, row, problems[row[1]])
			totals[row[0]]++
			if !math.IsNaN(float64(a)) && math.Float64bits(float64(a)) == math.Float64bits(float64(b)) {
				counts[row[0]]++
			}
			require(t, tol < 0 || math.Abs(float64(a)-float64(b)) <= tol, kind, row, a, b)
		}
		for name, total := range totals {
			t.Logf("%s %s equal value bits: %d/%d", kind, name, counts[name], total)
		}
	}
}

func replay[T q.Float](t *testing.T, kind string, row []string, p catalog.Problem) (T, T, float64) {
	name := row[0]
	num := func(i int) T { return T(number(t, row[i])) }
	f := func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }
	a, b := T(p.A), T(p.B)
	var x, y T
	var ex, ey error
	var tol float64
	switch kind {
	case "cases":
		return replayCase(t, row, p, f, a, b)
	case "rules":
		n := uint32(number(t, name[2:]))
		if name[:2] == "gl" {
			x, ex = q.GaussLegendre(f, a, b, n)
			y, ey = scalar(0, f, a, b, n, nil, nil)
		} else {
			gx, ge := q.GaussKronrod(f, a, b, q.Pair(n/10))
			cy, ce := kronrod(f, a, b, q.Pair(n/10))
			x, y, ex, ey = gx.Result, cy.Result, ge, ce
		}
		tol = float64(num(8))
	case "samples":
		v, op := values[T](t, row[5]), 10
		dx, coordinates := T(0), []T(nil)
		if name == "trapezoid_x" {
			op, coordinates = 11, values[T](t, row[4])
			x, ex = q.TrapezoidX(coordinates, v)
		} else {
			dx = num(3)
			x, ex = q.Trapezoid(v, dx)
			if name == "simpson" {
				op = 12
				x, ex = q.Simpson(v, dx)
			}
		}
		y, ey = scalar(op, nil, dx, T(0), 0, coordinates, v)
		tol = float64(num(9))
	case "sequences":
		terms, tab := values[T](t, row[1]), q.NewEpsilonTable[T]()
		for _, v := range terms {
			x = tab.Push(v).Value
		}
		cy, ce := epsilon(terms)
		y, ey = cy.Value, ce
		tol = float64(num(5))
	}
	require(t, ex == nil && ey == nil, kind, row, ex, ey, x, y)
	return x, y, tol
}

func replayCase[T q.Float](t *testing.T, row []string, p catalog.Problem, f func(T) T, a, b T) (T, T, float64) {
	name := row[0]
	num := func(i int) T { return T(number(t, row[i])) }

	o, w := q.Options[T]{Epsabs: num(2), Epsrel: num(3), MaxEvaluations: uint32(num(5))}, q.NewWorkspace[T](50)
	runs := []func() (q.Integral[T], error){
		func() (q.Integral[T], error) { return q.QAG(f, a, b, q.PairGk21, o, w) },
		func() (q.Integral[T], error) { return q.QAGS(f, a, b, o, w) },
		func() (q.Integral[T], error) { return q.QAGI(f, a, b, o, w) },
		func() (q.Integral[T], error) { return q.TanhSinh(f, a, b, o) },
		func() (q.Integral[T], error) { return q.ExpSinh(f, a, b, o) },
		func() (q.Integral[T], error) { return q.SinhSinh(f, o) },
		func() (q.Integral[T], error) { return q.Romberg(f, a, b, o) },
		func() (q.Integral[T], error) { return q.AdaptiveSimpson(f, a, b, o) },
	}
	i := map[string]int{"qag": 1, "qags": 2, "qagi": 3, "tanh_sinh": 4, "exp_sinh": 5, "sinh_sinh": 6, "romberg": 7, "adaptive_simpson": 8}[name] - 1
	require(t, i >= 0, name)
	gx, ge := runs[i]()
	cy, ce := integral(i+2, f, a, b, q.PairGk21.Key(), 50, o)
	require(t, (ge == nil) == (ce == nil), row, ge, ce)
	if ge != nil {
		return T(math.NaN()), T(math.NaN()), -1
	}
	if row[6] != "converged" {
		return gx.Value, cy.Value, -1
	}
	tol := float64(num(4))
	require(t, ge == nil && gx.Status == q.StatusConverged && cy.Status == gx.Status && math.Abs(float64(gx.Value)-p.O) <= tol && math.Abs(float64(cy.Value)-p.O) <= tol, row, ge, ce, gx, cy)
	return gx.Value, cy.Value, 2 * tol
}
