package quad

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestEpsilonSequenceReplay(t *testing.T) {
	t.Run("f64", sequenceReplay[float64])
	t.Run("f32", sequenceReplay[float32])
}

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

func epsilonTableChecks[T Float](t *testing.T) {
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
	for range 200 {
		e = c.Push(1)
		ruleCheck(t, e.Value == 1 && !math.IsNaN(float64(e.Abserr)) && c.Len() <= 50, "constant tail: %+v", e)
	}
}

func TestEpsilonTableProperties(t *testing.T) {
	t.Run("f64", epsilonTableChecks[float64])
	t.Run("f32", epsilonTableChecks[float32])
	long, stored := NewEpsilonTable[float64](), NewEpsilonTable[float64]()
	for k := 1; k <= 500; k++ {
		e := long.Push(1 / float64(k))
		ruleCheck(t, finite(e.Value) && e.Abserr >= 0 && long.Len() <= 50, "long sequence at %d: %+v", k, e)
	}
	for k := 1; k <= 100; k++ {
		stored.Append(float64(k))
		ruleCheck(t, stored.Len() <= 50, "stored length %d", stored.Len())
	}
	ruleCheck(t, finite(stored.Push(101).Value), "push after append")
}

func continuedGeometric[T Float](t *testing.T) {
	table, ratio := NewEpsilonTable[T](), T(-0.75)
	limit, term, sum := 1/(1-ratio), T(1), T(0)
	for k := 1; k <= 20; k++ {
		sum += term
		e := table.Push(sum)
		ruleCheck(t, k < 3 || fabs(e.Value-limit) <= T(32)*epsilon[T](), "term %d: %+v", k, e)
		term *= ratio
	}
}

func TestEpsilonGeometricSequenceContinues(t *testing.T) {
	continuedGeometric[float64](t)
	continuedGeometric[float32](t)
}
