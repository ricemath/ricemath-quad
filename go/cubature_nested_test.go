package quad

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/quad/internal/fixture"
)

func cubRow(t *testing.T, key string, n int) float64 {
	t.Helper()
	table, err := fixture.Read(repoPath(t, "tests/fixtures/cubature.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range table.Rows {
		if r[0] == key && r[1] == strconv.Itoa(n) {
			v, err := strconv.ParseFloat(r[2], 64)
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
	}
	t.Fatalf("no row %s %d", key, n)
	return 0
}

// TestNestedReplay replays the nested rows of tests/fixtures/cubature.tsv with the tolerances of tests/cubature.rs.
func TestNestedReplay(t *testing.T) {
	o := Options[float64]{0, 1e-10, 100000}
	r, err := Nested2(func(x, y float64) float64 { return math.Exp(-x * y) }, 0, 1,
		func(x float64) float64 { return x * x }, func(x float64) float64 { return x }, o,
		NewWorkspace[float64](50), NewWorkspace[float64](50))
	want := cubRow(t, "nested2", 2)
	if err != nil || math.Abs(r.Value-want) > 1e-12+r.Abserr || math.Abs(r.Value-want) > 1e-9 {
		t.Errorf("nested2 %+v %v want %g", r, err, want)
	}
	r, err = Nested3(func(x, y, z float64) float64 { return x + y*z }, 0, 1,
		func(float64) float64 { return 0 }, func(x float64) float64 { return x },
		func(_, _ float64) float64 { return 0 }, func(_, y float64) float64 { return y }, o,
		NewWorkspace[float64](50), NewWorkspace[float64](50), NewWorkspace[float64](50))
	want = cubRow(t, "nested3", 3)
	if err != nil || math.Abs(r.Value-want) > 1e-9 || r.Evaluations == 0 {
		t.Errorf("nested3 %+v %v want %g", r, err, want)
	}
}

func checkTriMono(t *testing.T, key string, e []float64, sum, want float64) {
	unit := [3][2]float64{{0, 0}, {1, 0}, {0, 1}}
	f := func(x, y float64) float64 { return math.Pow(x, e[0]) * math.Pow(y, e[1]) }
	g, err := TriangleGauss(f, unit, 4)
	if err != nil || math.Abs(g-want) > 1e-15 {
		t.Errorf("%s gauss %g %v want %g", key, g, err, want)
	}
	if sum <= 2 {
		s, err := TriangleSym2(f, unit)
		if err != nil || math.Abs(s-want) > 1e-15 {
			t.Errorf("%s sym2 %g %v want %g", key, s, err, want)
		}
	}
}

func checkTetMono(t *testing.T, key string, e []float64, sum, want float64) {
	tet := [4][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	f := func(x, y, z float64) float64 { return math.Pow(x, e[0]) * math.Pow(y, e[1]) * math.Pow(z, e[2]) }
	g, err := TetrahedronGauss(f, tet, 4)
	if err != nil || math.Abs(g-want) > 1e-15 {
		t.Errorf("%s gauss %g %v want %g", key, g, err, want)
	}
	if sum <= 2 {
		s, err := TetrahedronSym2(f, tet)
		if err != nil || math.Abs(s-want) > 1e-15 {
			t.Errorf("%s sym2 %g %v want %g", key, s, err, want)
		}
	}
}

func TestSimplexReplay(t *testing.T) {
	tri := [3][2]float64{{0, 0}, {2, 0}, {1, 3}}
	tet := [4][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	table, err := fixture.Read(repoPath(t, "tests/fixtures/cubature.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	var tris, tets int
	for _, row := range table.Rows {
		pre := ""
		switch {
		case strings.HasPrefix(row[0], "trimono_"):
			pre = "trimono_"
		case strings.HasPrefix(row[0], "tetmono_"):
			pre = "tetmono_"
		default:
			continue
		}
		var e []float64
		sum := 0.0
		for _, s := range strings.Split(row[0][len(pre):], "_") {
			p, perr := strconv.Atoi(s)
			if perr != nil {
				t.Fatal(perr)
			}
			e = append(e, float64(p))
			sum += float64(p)
		}
		want, werr := strconv.ParseFloat(row[2], 64)
		if werr != nil {
			t.Fatal(werr)
		}
		if pre == "trimono_" {
			checkTriMono(t, row[0], e, sum, want)
			tris++
		} else {
			checkTetMono(t, row[0], e, sum, want)
			tets++
		}
	}
	if tris < 3 || tets < 3 {
		t.Errorf("rows replayed: %d %d", tris, tets)
	}
	g, err := TriangleGauss(func(x, y float64) float64 { return math.Exp(0.3*x - 0.2*y) }, tri, 12)
	if w := cubRow(t, "tri_exp", 2); err != nil || math.Abs(g-w) > 1e-13 {
		t.Errorf("tri_exp %g %v", g, err)
	}
	h, err := TetrahedronGauss(func(x, y, z float64) float64 { return math.Exp(x + y + z) }, tet, 12)
	if w := cubRow(t, "tet_exp", 3); err != nil || math.Abs(h-w) > 1e-13 {
		t.Errorf("tet_exp %g %v", h, err)
	}
}

func TestNestedAndSimplexInvalid(t *testing.T) {
	o := DefaultOptions[float64]()
	f := func(x, y float64) float64 { return x + y }
	zero := func(float64) float64 { return 0 }
	id := func(x float64) float64 { return x }
	if _, err := Nested2(f, math.NaN(), 1, zero, id, o, NewWorkspace[float64](50), NewWorkspace[float64](50)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("NaN limit: %v", err)
	}
	inf := func(float64) float64 { return math.Inf(1) }
	if _, err := Nested2(f, 0, 1, zero, inf, o, NewWorkspace[float64](50), NewWorkspace[float64](50)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("infinite inner limit: %v", err)
	}
	nan := func(_, _ float64) float64 { return math.NaN() }
	if _, err := Nested2(nan, 0, 1, zero, id, o, NewWorkspace[float64](50), NewWorkspace[float64](50)); !errors.Is(err, ErrNonFiniteValue) {
		t.Errorf("NaN value: %v", err)
	}
	unit := [3][2]float64{{0, 0}, {1, 0}, {math.NaN(), 1}}
	if _, err := TriangleSym2(f, unit); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("bad vertex: %v", err)
	}
	if _, err := TriangleGauss(f, [3][2]float64{{0, 0}, {1, 0}, {0, 1}}, 1000); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("bad order: %v", err)
	}
	if _, err := TriangleGauss(nan, [3][2]float64{{0, 0}, {1, 0}, {0, 1}}, 4); !errors.Is(err, ErrNonFiniteValue) {
		t.Errorf("NaN triangle value: %v", err)
	}
}
