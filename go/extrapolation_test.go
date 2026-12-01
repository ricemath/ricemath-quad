package quad

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func sequenceReplay[T Float](t *testing.T) {
	name := "../tests/fixtures/sequences.tsv"
	if is32[T]() {
		name = "../tests/fixtures/sequences_f32.tsv"
	}
	table, err := fixture.Read(name)
	if err != nil {
		t.Fatal(err)
	}
	ruleCheck(t, len(table.Rows) == 7, "rows: %d", len(table.Rows))
	for _, row := range table.Rows {
		e, tab := Extrapolation[T]{}, NewEpsilonTable[T]()
		for _, s := range strings.Split(row[1], ",") {
			e = tab.Push(T(ruleNumber(t, s)))
		}
		o, tol := ruleNumber(t, row[2]), ruleNumber(t, row[5])
		ruleCheck(t, math.Abs(float64(e.Value)-o) <= tol && e.Abserr >= 0, "%s: value %g, want %g, tol %g", row[0], e.Value, o, tol)
	}
}

func epsilonChecks[T Float](t *testing.T) {
	var z EpsilonTable[T]
	ruleCheck(t, z.IsEmpty() && z.Push(1).Abserr == maxValue[T]() && z.Push(0.5).Abserr == maxValue[T]() && z.Len() == 2, "first two errors are unknown")
	a, b := NewEpsilonTable[T](), NewEpsilonTable[T]()
	a.Append(1)
	a.Push(0.5)
	b.Push(1)
	b.Push(0.5)
	ruleCheck(t, a.Len() == b.Len(), "append then push: %d, %d", a.Len(), b.Len())
	g := NewEpsilonTable[T]()
	g.Push(1.5)
	g.Push(1.25)
	e := g.Push(1.125)
	ruleCheck(t, fabs(e.Value-1) <= epsilon[T]() && e.Abserr == maxValue[T](), "geometric: %+v", e)
	c := NewEpsilonTable[T]()
	c.Push(1)
	c.Push(1)
	e = c.Push(1)
	ruleCheck(t, e.Value == 1 && e.Abserr == T(5)*epsilon[T](), "constant: %+v", e)
	for k := 1; k <= 300; k++ {
		e = c.Push(T(1) / T(k))
		ruleCheck(t, finite(e.Value) && e.Abserr >= 0 && c.Len() <= 50, "long sequence at %d: %+v", k, e)
	}
	table, limit, term, sum := NewEpsilonTable[T](), T(1)/T(1.75), T(1), T(0)
	for k := 1; k <= 20; k++ {
		sum += term
		e = table.Push(sum)
		ruleCheck(t, k < 3 || fabs(e.Value-limit) <= T(32)*epsilon[T](), "term %d: %+v", k, e)
		term *= -0.75
	}
}

func TestEpsilonTable(t *testing.T) {
	t.Run("sequence f64", sequenceReplay[float64])
	t.Run("sequence f32", sequenceReplay[float32])
	t.Run("checks f64", epsilonChecks[float64])
	t.Run("checks f32", epsilonChecks[float32])
}
