package quad

import (
	"errors"
	"math"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestGaussPolynomials(t *testing.T) {
	v, err := GaussLegendre(func(x float64) float64 { return x * x * x * x * x }, 0, 1, 3)
	if err != nil || math.Abs(v-1.0/6) >= 1e-15 {
		t.Fatalf("x^5: %g, %v", v, err)
	}
	orders := GaussLegendreOrders()
	for _, n := range orders {
		for k := uint32(0); k < 2*n; k++ {
			v, err = GaussLegendre(func(x float64) float64 { return math.Pow(x, float64(k)) }, 0, 1, n)
			exact := 1 / float64(k+1)
			if err != nil || math.Abs(v-exact) > float64(4*n+2*k+16)*epsilon[float64]()*exact {
				t.Fatalf("n=%d k=%d: %g %v", n, k, v, err)
			}
		}
		calls := uint32(0)
		f := func(x float64) float64 { calls++; return math.Exp(x) }
		v, err = GaussLegendre(f, -1, 2, n)
		r, e := GaussLegendre(math.Exp, 2, -1, n)
		if err != nil || e != nil || calls != n || math.Float64bits(r) != math.Float64bits(-v) {
			t.Fatalf("symmetry/count n=%d", n)
		}
	}
	orders[0] = 999
	if len(orders) != 27 || GaussLegendreOrders()[0] != 1 {
		t.Fatal("orders must be a copy")
	}
	for n := uint32(1); n <= 10; n++ {
		v, err = GaussLegendre(func(x float64) float64 { return math.Pow(x, float64(2*n)) }, -1, 1, n)
		exact := 2 / float64(2*n+1)
		if err != nil || math.Abs(v-exact) <= 1e-7*exact {
			t.Fatalf("degree 2n n=%d", n)
		}
	}
	for _, n := range []uint32{0, 21} {
		_, err = GaussLegendre(func(x float64) float64 { return x }, 0, 1, n)
		if !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	v, err = GaussLegendre(func(float64) float64 { t.Fatal("called"); return 0 }, 1, 1, 3)
	if err != nil || v != 0 {
		t.Fatal(v, err)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err = GaussLegendre(func(x float64) float64 { return x }, bad, 1, 3)
		if !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
		_, err = GaussLegendre(func(float64) float64 { return bad }, 0, 1, 3)
		var detail *NonFiniteValueError[float64]
		if !errors.As(err, &detail) || detail.X <= 0 || detail.X >= 1 {
			t.Fatal(err)
		}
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
	if err != nil {
		t.Fatal(err)
	}
	problems, err := fixture.Read("../tests/fixtures/problems.tsv")
	if err != nil {
		t.Fatal(err)
	}
	parse := func(s string) float64 {
		v, _, e := fixture.Float(s)
		if e != nil {
			t.Fatal(e)
		}
		return v
	}
	values := func(s string) []T {
		vs, e := fixture.Floats(s)
		if e != nil {
			t.Fatal(e)
		}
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
		if e != nil || math.IsNaN(float64(got)) || math.Abs(float64(got)-o) > tol || math.Abs(float64(got)-ref) > tol+math.Abs(ref-o) {
			t.Fatalf("%s %s: %g %v", name, get("id"), got, e)
		}
		if get("exact_poly") == "1" {
			found := false
			for _, p := range problems.Rows {
				if p[problems.Col("id")] == get("id") {
					found = true
					if math.Abs(float64(got)-parse(p[problems.Col("o")])) > tol {
						t.Fatal("exact polynomial", get("id"))
					}
					break
				}
			}
			if !found {
				t.Fatal("missing problem", get("id"))
			}
		}
		if rule != "simpson" || len(y)%2 == 1 {
			slices.Reverse(x)
			slices.Reverse(y)
			rev, e := sampleRun(rule, x, y, -dx)
			if e != nil || math.Abs(float64(rev)+o) > tol {
				t.Fatal("reversed", get("id"), e)
			}
		}
	}
	if len(table.Rows) != 168 || counts["trapezoid"] != 64 || counts["trapezoid_x"] != 40 || counts["simpson"] != 64 {
		t.Fatal(counts)
	}
}

func TestTrapezoidSimpsonInputs(t *testing.T) { sampledInputs[float64](t); sampledInputs[float32](t) }

func sampledInputs[T Float](t *testing.T) {
	t.Helper()
	invalid := func(v T, err error) {
		if !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("%g %v", v, err)
		}
	}
	zero := func(v T, err error) {
		if err != nil || v != 0 {
			t.Fatalf("%g %v", v, err)
		}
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
	if err != nil || v != -1 {
		t.Fatal(v, err)
	}
}
