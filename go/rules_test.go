package quad

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func ruleNumber(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	ruleCheck(t, !(err != nil || !ok), "bad number %q: %v", s, err)
	return v
}

func TestRules(t *testing.T) {
	t.Run("f64", replayRules[float64])
	t.Run("f32", replayRules[float32])
}

func replayRules[T Float](t *testing.T) {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	ps, err := catalog.ReadProblems("../tests/fixtures/problems" + suffix + ".tsv")
	ruleCheck(t, !(err != nil), err)
	problems := make(map[string]catalog.Problem, len(ps))
	for _, p := range ps {
		problems[p.ID] = p
	}
	table, err := fixture.Read("../tests/fixtures/rules" + suffix + ".tsv")
	ruleCheck(t, !(err != nil), err)
	ruleCheck(t, !(len(table.Rows) != 1914), "rows: %d", len(table.Rows))
	counts := make(map[string]int)
	for _, row := range table.Rows {
		name, id := row[0], row[1]
		p, ok := problems[id]
		ruleCheck(t, !(!ok), "unknown problem %s", id)
		calls := uint32(0)
		f := func(x T) T { calls++; return T(catalog.F(p.Family, p.Params, float64(x))) }
		n, err := strconv.ParseUint(name[2:], 10, 32)
		ruleCheck(t, !(err != nil), err)
		tol := ruleNumber(t, row[8])
		var r RuleEstimate[T]
		var rev T
		if strings.HasPrefix(name, "gl") {
			r.Result, err = GaussLegendre(f, T(p.A), T(p.B), uint32(n))
			rev, _ = GaussLegendre(func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }, T(p.B), T(p.A), uint32(n))
		} else {
			pair := AllPairs()[0]
			for _, candidate := range AllPairs() {
				if candidate.Name() == name {
					pair = candidate
				}
			}
			r, err = GaussKronrod(f, T(p.A), T(p.B), pair)
			checkKronrodRow(t, row, r, p.O, tol)
			s, e := GaussKronrod(func(x T) T { return T(catalog.F(p.Family, p.Params, float64(x))) }, T(p.B), T(p.A), pair)
			ruleCheck(t, !(e != nil || s.Abserr != r.Abserr || s.Resabs != r.Resabs || s.Resasc != r.Resasc), "%s %s reversed: %+v %v", name, id, s, e)
			rev = s.Result
		}
		ruleCheck(t, !(err != nil || calls != uint32(n) || !(math.Abs(float64(r.Result)-ruleNumber(t, row[2])) <= tol) || math.Float64bits(float64(rev)) != math.Float64bits(float64(-r.Result))), "%s %s: %+v calls=%d reversed=%v error=%v", name, id, r, calls, rev, err)
		counts[name]++
	}
	for name, count := range counts {
		ruleCheck(t, !(count != 58), "%s rows=%d", name, count)
		t.Logf("%s: %d rows", name, count)
	}
	ruleCheck(t, !(len(counts) != 33), "rules=%d", len(counts))
}

func checkKronrodRow[T Float](t *testing.T, row []string, r RuleEstimate[T], exact, tol float64) {
	t.Helper()
	at := row[0] + " " + row[1]
	for i, v := range []T{r.Resabs, r.Resasc} {
		ruleCheck(t, !(!(math.Abs(float64(v)-ruleNumber(t, row[4+i])) <= tol)), "%s field %d: %v", at, 4+i, v)
	}
	lo, hi := ruleNumber(t, row[6]), ruleNumber(t, row[7])
	ruleCheck(t, !(!(lo <= float64(r.Abserr) && float64(r.Abserr) <= hi)), "%s abserr %g outside [%g,%g]", at, r.Abserr, lo, hi)
	ruleCheck(t, !(row[9] == "1" && !(math.Abs(float64(r.Result)-exact) <= float64(r.Abserr)+tol)), "%s dishonest estimate", at)
	n, _ := strconv.ParseUint(row[0][2:], 10, 32)
	ruleCheck(t, !(r.Evaluations != uint32(n)), "%s evaluations=%d", at, r.Evaluations)
}

func TestKronrod(t *testing.T) {
	for i, p := range AllPairs() {
		n := uint32(5 * (i + 1))
		if i == 0 {
			n = 7
		}
		ruleCheck(t, !(p.Key() != uint32(i+1) || p.GaussPoints() != n || p.KronrodPoints() != 2*n+1 || p.Name() != fmt.Sprintf("gk%d", 2*n+1)), "pair %d: %v", i, p)
		for k := uint32(0); k <= 3*n+1+n%2; k++ {
			r, err := GaussKronrod(func(x float64) float64 { return math.Pow(x, float64(k)) }, 0, 1, p)
			exact := 1 / float64(k+1)
			ruleCheck(t, !(err != nil || math.Abs(r.Result-exact) > float64(4*p.KronrodPoints()+2*k+16)*epsilon[float64]()*exact || r.Abserr < 50*epsilon[float64]()*r.Resabs), "%s degree %d: %+v %v", p.Name(), k, r, err)
		}
	}
	r, err := GaussKronrod(math.Cos, 0, 1, PairGk21)
	ruleCheck(t, !(err != nil || math.Abs(r.Result-math.Sin(1)) > r.Abserr || r.Evaluations != 21), "cos: %+v %v", r, err)
	z, err := GaussKronrod(func(float64) float64 { t.Fatal("zero interval called"); return 0 }, 2, 2, PairGk61)
	ruleCheck(t, !(err != nil || z != (RuleEstimate[float64]{})), "zero: %+v %v", z, err)
	for _, p := range []Pair{0, 7, -1} {
		if _, err := GaussKronrod(math.Cos, 0, 0, p); !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("pair %d: %v", p, err)
		}
	}
	if _, err := GaussKronrod(math.Cos, 0, math.Inf(1), PairGk15); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		if _, err := GaussKronrod(func(float64) float64 { return bad }, 0, 1, PairGk15); !errors.Is(err, ErrNonFiniteValue) {
			t.Fatal(err)
		}
	}
}

func ruleCheck(t *testing.T, ok bool, format string, args ...any) {
	t.Helper()
	if !ok {
		t.Errorf(format, args...)
	}
}
