//go:build cgo

package quadcgo

import (
	"errors"
	"fmt"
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
	for b.Loop() {
		run()
	}
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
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

func TestAgreement(t *testing.T) { t.Run("f64", agreement[float64]); t.Run("f32", agreement[float32]) }

func agreement[T q.Float](t *testing.T) {
	suffix := map[string]string{"float32": "_f32"}[fmt.Sprintf("%T", T(0))]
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
	num := func(i int) T { return T(values[float64](t, row[i])[0]) }
	f := func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }
	a, b := T(p.A), T(p.B)
	var x, y T
	var ex, ey error
	var tol float64
	switch kind {
	case "cases":
		return replayCase(t, row, p, f, a, b)
	case "rules":
		n := uint32(values[float64](t, name[2:])[0])
		if name[:2] == "gl" {
			x, ex = q.GaussLegendre(f, a, b, n)
			y, ey = scalar(0, f, a, b, n, nil, nil)
		} else {
			gx, ge := q.GaussKronrod(f, a, b, q.Pair(n/10))
			cy, ce := kronrod(f, a, b, q.Pair(n/10))
			x, y, ex, ey = gx.Result, cy.Result, ge, ce
		}
		tol = float64(values[float64](t, row[8])[0])
	case "samples":
		v, coordinates := values[T](t, row[5]), values[T](t, row[4])
		dx, op := T(0), map[string]int{"trapezoid": 10, "trapezoid_x": 11, "simpson": 12}[name]
		if op != 11 {
			dx = num(3)
		}
		x, ex = []func() (T, error){
			func() (T, error) { return q.Trapezoid(v, dx) },
			func() (T, error) { return q.TrapezoidX(coordinates, v) },
			func() (T, error) { return q.Simpson(v, dx) },
		}[op-10]()
		y, ey = scalar(op, nil, dx, T(0), 0, coordinates, v)
		tol = float64(values[float64](t, row[9])[0])
	case "sequences":
		terms, tab := values[T](t, row[1]), q.NewEpsilonTable[T]()
		for _, v := range terms {
			x = tab.Push(v).Value
		}
		cy, ce := epsilon(terms)
		y, ey = cy.Value, ce
		tol = float64(values[float64](t, row[5])[0])
	}
	require(t, ex == nil && ey == nil, kind, row, ex, ey, x, y)
	independentReferences(t, kind, row, y, tol)
	return x, y, tol
}

func replayCase[T q.Float](t *testing.T, row []string, p catalog.Problem, f func(T) T, a, b T) (T, T, float64) {
	name := row[0]
	num := func(i int) T { return T(values[float64](t, row[i])[0]) }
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
	if row[6] != "converged" {
		return gx.Value, cy.Value, -1
	}
	tol := float64(num(4))
	require(t, ge == nil && gx.Status == q.StatusConverged && cy.Status == gx.Status && math.Abs(float64(gx.Value)-p.O) <= tol && math.Abs(float64(cy.Value)-p.O) <= tol, row, ge, ce, gx, cy)
	return gx.Value, cy.Value, 2 * tol
}

// Given fixture O/X references, when cgo replays a row, then it meets the unchanged route bound.
func reference[T q.Float](t *testing.T, route string, row []string, got T, want, tol float64) {
	t.Helper()
	require(t, !math.IsNaN(float64(got)) && math.Abs(float64(got)-want) <= tol, route, row, got, want, tol)
}

// Given typed callbacks, when C reports a fault, then Go retains the reason, coordinate and value.
func TestTypedCallbackPayloads(t *testing.T) {
	t.Run("f64", callbackPayloads[float64])
	t.Run("f32", callbackPayloads[float32])
}

func callbackPayloads[T q.Float](t *testing.T) {
	_, err := integral(3, func(x T) T { return x }, T(math.NaN()), T(1), 0, 50, q.DefaultOptions[T]())
	var invalid *q.InvalidInputError
	require(t, errors.Is(err, q.ErrInvalidInput) && errors.As(err, &invalid) && invalid.Reason == "the limits must be finite", err)
	for _, bad := range []T{T(math.Inf(1)), T(math.Inf(-1)), T(math.NaN())} {
		calls, at := 0, T(0)
		_, err = kronrod(func(x T) T {
			calls++
			at = x
			if calls == 3 {
				return bad
			}
			return x
		}, T(0.3125), T(1.6875), q.PairGk21)
		var detail *q.NonFiniteValueError[T]
		require(t, calls == 3 && errors.Is(err, q.ErrNonFiniteValue) && errors.As(err, &detail), calls, err)
		require(t, detail.X == at && (detail.Value == bad || math.IsNaN(float64(detail.Value)) && math.IsNaN(float64(bad))), detail, at, bad)
	}
	marker := &struct{}{}
	func() {
		defer func() { require(t, recover() == marker, "typed callback panic did not reach caller") }()
		_, _ = integral(3, func(T) T { panic(marker) }, T(0), T(1), 0, 50, q.DefaultOptions[T]())
	}()
	v, err := scalar(0, func(x T) T { return x }, T(0), T(1), 1, nil, nil)
	require(t, err == nil && v == T(0.5), "callback recovery", v, err)
}

// Given forced stopping conditions, when C computes an integral, then all result fields survive cgo.
func TestForcedStatuses(t *testing.T) {
	t.Run("f64", forcedStatuses[float64])
	t.Run("f32", forcedStatuses[float32])
}

func forcedStatuses[T q.Float](t *testing.T) {
	eps := math.Nextafter(1, 2) - 1
	if _, ok := any(T(0)).(float32); ok {
		eps = float64(math.Nextafter32(1, 2) - 1)
	}
	tight := q.DefaultOptions[T]()
	tight.Epsabs, tight.Epsrel, tight.MaxEvaluations = T(1e-30), 0, 1_000_000
	limited := tight
	limited.MaxEvaluations = 1
	for _, c := range []struct {
		name string
		op   int
		f    func(T) T
		a, b T
		o    q.Options[T]
		want q.Status
	}{
		{"budget", 2, func(x T) T { return x * x }, 0, 1, limited, q.StatusEvaluationLimit},
		{"roundoff", 2, func(T) T { return 1 }, 0, 1, tight, q.StatusRoundoff},
		{"storage", 2, func(x T) T { return T(math.Sin(10000 * float64(x))) }, 0, 1, tight, q.StatusSubdivisionLimit},
		{"bad_integrand", 3, func(x T) T {
			if x < T(1+32*eps) {
				return 1
			}
			return 3
		}, 1, T(1 + 64*eps), tight, q.StatusBadIntegrand},
		{"levels", 8, func(x T) T {
			if x == 0 {
				return 0
			}
			return T(1 / math.Sqrt(float64(x)))
		}, 0, 1, tight, q.StatusNoConvergence},
		{"divergent", 4, func(T) T { return 1 }, 0, T(math.Inf(1)), q.DefaultOptions[T](), q.StatusDivergent},
	} {
		t.Run(c.name, func(t *testing.T) {
			calls := uint32(0)
			got, err := integral(c.op, func(x T) T { calls++; return c.f(x) }, c.a, c.b, q.PairGk21.Key(), 50, c.o)
			require(t, err == nil && got.Status == c.want, c.name, got, err)
			// Compare every marshalled field against the C bridge, whose values are independent
			// of the Go implementation's transcendental rounding and stopping history.
			raw, err := call(c.op, c.f, c.a, c.b, q.PairGk21.Key(), 50, c.o, nil, nil)
			want := q.Integral[T]{
				Value: T(raw.value), Abserr: T(raw.abserr),
				Evaluations: uint32(raw.evaluations), Steps: uint32(raw.steps), Status: q.Status(raw.status),
			}
			require(t, err == nil && got == want && calls == got.Evaluations, c.name, got, want, calls, err)
			require(t, !math.IsNaN(float64(got.Value)) && got.Abserr >= 0 && got.Evaluations <= c.o.MaxEvaluations, got)
		})
	}
}

func independentReferences[T q.Float](t *testing.T, kind string, row []string, got T, tol float64) {
	t.Helper()
	if kind == "rules" {
		// O is an independent weighted sum at the typed rule nodes, not the integral.
		reference(t, kind+" O", row, got, values[float64](t, row[2])[0], tol)
		return
	}
	oi, xi := 2, 4
	if kind == "samples" {
		oi, xi = 6, 8
	}
	o, upstream := values[float64](t, row[oi])[0], values[float64](t, row[xi])[0]
	reference(t, kind+" O", row, got, o, tol)
	reference(t, kind+" X", row, got, upstream, tol+math.Abs(upstream-o))
}
