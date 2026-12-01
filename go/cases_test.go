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
	ps, err := catalog.ReadProblems("../tests/fixtures/problems" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	problems := make(map[string]catalog.Problem, len(ps))
	for _, p := range ps {
		problems[p.ID] = p
	}
	table, err := fixture.Read("../tests/fixtures/cases" + suffix + ".tsv")
	if err != nil {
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
			check(false, "unknown problem")
			continue
		}
		budget, err := strconv.ParseUint(row[5], 10, 32)
		if err != nil {
			t.Fatal(err)
		}
		o := Options[T]{T(ruleNumber(t, row[2])), T(ruleNumber(t, row[3])), uint32(budget)}
		calls := uint32(0)
		f := func(x T) T { calls++; return T(catalog.F(p.Family, p.Params, float64(x))) }
		r, err := run(p, f, T(p.A), T(p.B), o)
		check(calls <= o.MaxEvaluations, "call budget exceeded")
		if row[6] == "any" && errors.Is(err, ErrNonFiniteValue) {
			continue
		}
		check(err == nil, fmt.Sprintf("error: %v", err))
		if err != nil {
			continue
		}
		report.evaluations += uint64(r.Evaluations)
		check(r.Evaluations == calls && r.Evaluations <= o.MaxEvaluations, "evaluation count or budget mismatch")
		check(finite(r.Value) && finite(r.Abserr) && r.Abserr >= 0, "invalid value or error estimate")
		check(row[6] == "converged" || row[6] == "any", "invalid expectation")
		if row[6] != "converged" {
			continue
		}
		report.convergedRows++
		tol, v := ruleNumber(t, row[4]), float64(r.Value)
		check(r.IsConverged(), "status: "+r.Status.String())
		check(math.Abs(v-p.O) <= tol, fmt.Sprintf("O: value %g, want %g, tolerance %g", v, p.O, tol))
		check(r.Abserr <= o.Tolerance(r.Value), "error estimate exceeds tolerance")
		if row[7] != "-" {
			x := ruleNumber(t, row[7])
			check(math.Abs(v-x) <= tol+math.Abs(x-p.O), "X: scipy mismatch")
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows for "+routine)
	}
	if len(failures) != 0 {
		t.Errorf("%s replay failures:\n%s", routine, strings.Join(failures, "\n"))
	}
	return report
}
