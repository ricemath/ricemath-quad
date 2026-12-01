package quad

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/catalog"
	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

type caseReport struct {
	rows, convergedRows int
	evaluations         uint64
}

func replayRoutine[T Float](t *testing.T, routine string, run func(p catalog.Problem, f func(T) T, a, b T, o Options[T]) (Integral[T], error)) caseReport {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	ps, problemErr := catalog.ReadProblems("../tests/fixtures/problems" + suffix + ".tsv")
	problems := make(map[string]catalog.Problem, len(ps))
	for _, p := range ps {
		problems[p.ID] = p
	}
	table, err := fixture.Read("../tests/fixtures/cases" + suffix + ".tsv")
	if err := errors.Join(problemErr, err); err != nil {
		t.Fatal(err)
	}
	report := caseReport{}
	var failures []string
	for _, row := range table.Rows {
		if row[0] != routine {
			continue
		}
		report.rows++
		check := func(ok bool, message string) {
			if !ok {
				failures = append(failures, routine+" "+row[1]+": "+message)
			}
		}
		p, ok := problems[row[1]]
		if !ok {
			t.Fatalf("unknown problem %s", row[1])
		}
		o := Options[T]{T(ruleNumber(t, row[2])), T(ruleNumber(t, row[3])), uint32(ruleNumber(t, row[5]))}
		calls := uint32(0)
		f := func(x T) T { calls++; return T(catalog.F(p.Family, p.Params, float64(x))) }
		r, err := run(p, f, T(p.A), T(p.B), o)
		check(calls <= o.MaxEvaluations, "call budget exceeded")
		if err != nil {
			check(row[6] == "any" && errors.Is(err, ErrNonFiniteValue), err.Error())
			continue
		}
		report.evaluations += uint64(r.Evaluations)
		check(r.Evaluations == calls && r.Evaluations <= o.MaxEvaluations, "evaluation count or budget mismatch")
		check(finite(r.Value) && finite(r.Abserr) && r.Abserr >= 0, "invalid value or error estimate")
		if row[6] != "converged" {
			continue
		}
		report.convergedRows++
		checkCase(check, row, p, r, o, ruleNumber(t, row[4]), t)
	}
	if len(failures) != 0 {
		t.Errorf("%s replay failures:\n%s", routine, strings.Join(failures, "\n"))
	}
	return report
}

func checkCase[T Float](check func(bool, string), row []string, p catalog.Problem, r Integral[T], o Options[T], tol float64, t *testing.T) {
	v := float64(r.Value)
	check(r.IsConverged(), "status: "+r.Status.String())
	check(math.Abs(v-p.O) <= tol, fmt.Sprintf("O: value %g, want %g, tolerance %g", v, p.O, tol))
	check(r.Abserr <= o.Tolerance(r.Value), "error estimate exceeds tolerance")
	if row[7] != "-" {
		x := ruleNumber(t, row[7])
		check(math.Abs(v-x) <= tol+math.Abs(x-p.O), "X: scipy mismatch")
	}
}
