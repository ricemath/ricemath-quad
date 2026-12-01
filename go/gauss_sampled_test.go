package quad

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestGaussPolynomials(t *testing.T) {
	v, err := GaussLegendre(func(x float64) float64 { return x * x * x * x * x }, 0, 1, 3)
	require(t, !(err != nil || math.Abs(v-1.0/6) >= 1e-15), fmt.Sprintf("x^5: %g, %v", v, err))
	orders := GaussLegendreOrders()
	for _, n := range orders {
		for k := uint32(0); k < 2*n; k++ {
			v, err = GaussLegendre(func(x float64) float64 { return math.Pow(x, float64(k)) }, 0, 1, n)
			exact := 1 / float64(k+1)
			require(t, !(err != nil || math.Abs(v-exact) > float64(4*n+2*k+16)*epsilon[float64]()*exact), fmt.Sprintf("n=%d k=%d: %g %v", n, k, v, err))
		}
		calls := uint32(0)
		f := func(x float64) float64 { calls++; return math.Exp(x) }
		v, err = GaussLegendre(f, -1, 2, n)
		r, e := GaussLegendre(math.Exp, 2, -1, n)
		require(t, !(err != nil || e != nil || calls != n || math.Float64bits(r) != math.Float64bits(-v)), fmt.Sprintf("symmetry/count n=%d", n))
	}
	orders[0] = 999
	require(t, !(len(orders) != 27 || GaussLegendreOrders()[0] != 1), "orders must be a copy")
	for n := uint32(1); n <= 10; n++ {
		v, err = GaussLegendre(func(x float64) float64 { return math.Pow(x, float64(2*n)) }, -1, 1, n)
		exact := 2 / float64(2*n+1)
		require(t, !(err != nil || math.Abs(v-exact) <= 1e-7*exact), fmt.Sprintf("degree 2n n=%d", n))
	}
	for _, n := range []uint32{0, 21} {
		_, err = GaussLegendre(func(x float64) float64 { return x }, 0, 1, n)
		require(t, !(!errors.Is(err, ErrInvalidInput)), err)
	}
	v, err = GaussLegendre(func(float64) float64 { t.Fatal("called"); return 0 }, 1, 1, 3)
	require(t, !(err != nil || v != 0), v, err)
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err = GaussLegendre(func(x float64) float64 { return x }, bad, 1, 3)
		require(t, !(!errors.Is(err, ErrInvalidInput)), err)
		_, err = GaussLegendre(func(float64) float64 { return bad }, 0, 1, 3)
		var detail *NonFiniteValueError[float64]
		require(t, !(!errors.As(err, &detail) || detail.X <= 0 || detail.X >= 1), err)
	}
}

func TestSamples(t *testing.T) {
	replaySamples[float64](t, "samples.tsv")
	replaySamples[float32](t, "samples_f32.tsv")
}

func sampleRun[T Float](rule string, x, y []T, dx T) (T, error) {
	switch rule {
	case "trapezoid":
		return Trapezoid(y, dx)
	case "trapezoid_x":
		return TrapezoidX(x, y)
	default:
		return Simpson(y, dx)
	}
}

func replaySamples[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	require(t, !(err != nil), err)
	problems, err := fixture.Read("../tests/fixtures/problems.tsv")
	require(t, !(err != nil), err)
	parse := func(s string) float64 {
		v, _, e := fixture.Float(s)
		require(t, !(e != nil), e)
		return v
	}
	values := func(s string) []T {
		vs, e := fixture.Floats(s)
		require(t, !(e != nil), e)
		result := make([]T, len(vs))
		for i, v := range vs {
			result[i] = T(v)
		}
		return result
	}
	counts := map[string]int{}
	for _, row := range table.Rows {
		get := func(key string) string { return row[table.Col(key)] }
		rule := get("rule")
		counts[rule]++
		x, y, dx := values(get("xs")), values(get("ys")), T(parse(get("dx")))
		got, e := sampleRun(rule, x, y, dx)
		o, ref, tol := parse(get("o")), parse(get("x")), parse(get("tol"))
		require(t, !(e != nil || math.IsNaN(float64(got)) || math.Abs(float64(got)-o) > tol || math.Abs(float64(got)-ref) > tol+math.Abs(ref-o)), fmt.Sprintf("%s %s: %g %v", name, get("id"), got, e))
		if get("exact_poly") == "1" {
			found := false
			for _, p := range problems.Rows {
				if p[problems.Col("id")] == get("id") {
					found = true
					require(t, !(math.Abs(float64(got)-parse(p[problems.Col("o")])) > tol), "exact polynomial", get("id"))
					break
				}
			}
			require(t, !(!found), "missing problem", get("id"))
		}
		if rule != "simpson" || len(y)%2 == 1 {
			slices.Reverse(x)
			slices.Reverse(y)
			rev, e := sampleRun(rule, x, y, -dx)
			require(t, !(e != nil || math.Abs(float64(rev)+o) > tol), "reversed", get("id"), e)
		}
	}
	require(t, !(len(table.Rows) != 168 || counts["trapezoid"] != 64 || counts["trapezoid_x"] != 40 || counts["simpson"] != 64), counts)
}

func TestTrapezoidSimpsonInputs(t *testing.T) { sampledInputs[float64](t); sampledInputs[float32](t) }

func sampledInputs[T Float](t *testing.T) {
	t.Helper()
	invalid := func(v T, err error) {
		require(t, !(!errors.Is(err, ErrInvalidInput)), fmt.Sprintf("%g %v", v, err))
	}
	zero := func(v T, err error) {
		require(t, !(err != nil || v != 0), fmt.Sprintf("%g %v", v, err))
	}
	for _, rule := range []string{"trapezoid", "trapezoid_x", "simpson"} {
		invalid(sampleRun[T](rule, nil, nil, 1))
		zero(sampleRun(rule, []T{0}, []T{1}, T(1)))
		for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			for _, y := range [][]T{{bad}, {bad, 1}, {1, bad}} {
				invalid(sampleRun(rule, []T{0, 1}[:len(y)], y, T(1)))
			}
			if rule == "trapezoid_x" {
				for _, x := range [][]T{{bad}, {0, bad}, {bad, 1}} {
					invalid(TrapezoidX(x, []T{1, 1}[:len(x)]))
				}
			} else {
				invalid(sampleRun(rule, nil, []T{1}, bad))
			}
		}
	}
	invalid(TrapezoidX([]T{0}, []T{1, 1}))
	invalid(TrapezoidX([]T{0, 1}, []T{1}))
	zero(Trapezoid([]T{1, 1}, T(0)))
	zero(Simpson([]T{1, 1}, T(0)))
	zero(TrapezoidX([]T{1, 0, 1}, []T{1, 1, 1}))
	v, err := Simpson([]T{1, 1}, T(-1))
	require(t, !(err != nil || v != -1), v, err)
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func TestGaussFloatHelpers(t *testing.T) {
	nan := math.NaN()
	require(t, fmin(nan, 2) == 2 && fmax(2, nan) == 2 && math.IsNaN(fmin(nan, nan)), "NaN min/max")
	require(t, fmin(3., 2) == 2 && fmax(2., 3) == 3 && math.Signbit(fmin(0., math.Copysign(0, -1))), "min/max")
	require(t, is32[float32]() && !is32[float64]() && epsilon[float32]() == 0x1p-23 && epsilon[float64]() == 0x1p-52, "precision")
	require(t, minPositive[float32]() == 0x1p-126 && minPositive[float64]() == 0x1p-1022 && maxValue[float32]() == math.MaxFloat32 && maxValue[float64]() == math.MaxFloat64, "range")
	for _, v := range []float64{fabs[float64](-2) - 2, floor[float64](-1.5) + 2, ceil[float64](1.5) - 2, copysign[float64](2, -1) + 2, sqrt[float64](4) - 2, exp[float64](0) - 1, expm1[float64](0), ln[float64](1), ln1p[float64](0), powf(2., 3) - 8, sin[float64](0), cos[float64](0) - 1, sinh[float64](0), cosh[float64](0) - 1, tanh[float64](0)} {
		require(t, v == 0, "math helper", v)
	}
}
