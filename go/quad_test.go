package quad

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

func TestModuleAndVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	check(t, !(err != nil), err)
	check(t, !(!strings.Contains(string(data), "version = \""+Version+"\"")), "version differs from Rust")
	data, err = os.ReadFile("go.mod")
	check(t, !(err != nil), err)
	check(t, !(string(data) != "module github.com/ricemath/ricemath-quad-rust/go\n\ngo 1.24\n"), "module declaration")
	_, err = os.Stat("go.sum")
	check(t, !(!errors.Is(err, os.ErrNotExist)), "unexpected go.sum", err)
}

func TestOptions(t *testing.T) {
	checkOptions[float64](t, 1.49e-8, math.Nextafter(1, 2)-1)
	checkOptions[float32](t, 3.45e-4, float64(math.Nextafter32(1, 2)-1))
	type named float32
	checkOptions[named](t, 3.45e-4, float64(math.Nextafter32(1, 2)-1))
}

func checkOptions[T Float](t *testing.T, tolerance, epsilon float64) {
	t.Helper()
	o := DefaultOptions[T]()
	check(t, !(o.Epsabs != T(tolerance) || o.Epsrel != T(tolerance) || o.MaxEvaluations != 100000 || o.Validate() != nil), o)
	o.Epsabs, o.Epsrel = T(float64(1e-10)), T(float64(1e-6))
	check(t, !(o.Tolerance(-2) != T(2)*o.Epsrel || o.Tolerance(T(float64(1e-6))) != o.Epsabs), "tolerance")
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1} {
		for _, absolute := range []bool{true, false} {
			o = DefaultOptions[T]()
			field := "epsrel"
			if absolute {
				o.Epsabs = T(v)
				field = "epsabs"
			} else {
				o.Epsrel = T(v)
			}
			err := o.Validate()
			var invalid *InvalidInputError
			check(t, !(!errors.As(err, &invalid) || invalid.Reason != field+" must be finite and at least 0"), err)
		}
	}
	o = DefaultOptions[T]()
	o.Epsabs, o.Epsrel = 0, T(10*epsilon)
	var err error
	err = o.Validate()
	check(t, !(err == nil || err.Error() != "invalid input: epsabs <= 0 needs epsrel >= max(50 * EPSILON, 0.5e-28)"), err)
	o.Epsrel = T(50 * epsilon)
	err = o.Validate()
	check(t, !(err != nil), err)
	o.MaxEvaluations = 0
	err = o.Validate()
	check(t, !(err == nil || err.Error() != "invalid input: max_evaluations must be at least 1"), err)
}

func TestStatusAndErrors(t *testing.T) {
	names := []string{"Converged", "SubdivisionLimit", "Roundoff", "BadIntegrand", "NoConvergence", "Divergent", "EvaluationLimit"}
	for i, code := range []uint32{0, 1, 2, 3, 4, 5, 1} {
		s := Status(i)
		if s.Ier() != code || s.String() != names[i] || (Integral[float64]{Status: s}).IsConverged() != (i == 0) {
			t.Fatal(s)
		}
	}
	invalid := &InvalidInputError{Reason: "x"}
	var target *InvalidInputError
	err := fmt.Errorf("wrapped: %w", invalid)
	check(t, !(!errors.Is(err, ErrInvalidInput) || errors.Is(err, ErrNonFiniteValue) || !errors.As(err, &target) || target.Reason != "x" || invalid.Error() != "invalid input: x"), err)
	nonfinite := &NonFiniteValueError[float64]{X: 0.5, Value: math.Inf(1)}
	var got *NonFiniteValueError[float64]
	err = fmt.Errorf("wrapped: %w", nonfinite)
	check(t, !(!errors.Is(err, ErrNonFiniteValue) || errors.Is(err, ErrInvalidInput) || !errors.As(err, &got) || got.X != 0.5 || !math.IsInf(got.Value, 1) || nonfinite.Error() != "the integrand returned inf at x = 0.5"), err)
	for _, tc := range []struct {
		value float64
		want  string
	}{{math.Inf(-1), "-inf"}, {math.NaN(), "NaN"}, {1e20, "100000000000000000000"}, {math.Copysign(0, -1), "-0"}} {
		if (&NonFiniteValueError[float64]{Value: tc.value}).Error() != "the integrand returned "+tc.want+" at x = 0" {
			t.Fatal(tc)
		}
	}
	if (&NonFiniteValueError[float32]{X: 0.1, Value: 0.2}).Error() != "the integrand returned 0.2 at x = 0.1" {
		t.Fatal("float32 formatting")
	}
}

func TestFixtures(t *testing.T) {
	for name, count := range map[string]int{"problems": 82, "rules": 1914, "cases": 318, "samples": 168, "sequences": 7} {
		for _, suffix := range []string{"", "_f32"} {
			table, err := fixture.Read("../tests/fixtures/" + name + suffix + ".tsv")
			check(t, !(err != nil), err)
			check(t, !(len(table.Rows) != count || table.Col("absent") != -1), name, suffix, len(table.Rows))
			check(t, !(name == "problems" && table.Col("o") != 7), "oracle column")
		}
	}
}

func TestFixtureParsing(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text string
		bad  bool
	}{{"# header\na\tb\n1\t2\n", false}, {"a\tb\n1\n", true}, {"a\n1\t2\n", true}} {
		err := os.WriteFile(path, []byte(tc.text), 0o600)
		check(t, !(err != nil), err)
		_, err := fixture.Read(path)
		check(t, !((err != nil) != tc.bad), tc, err)
	}
	_, err := fixture.Read(filepath.Join(t.TempDir(), "missing"))
	check(t, !(err == nil), "missing file accepted")
	v, ok, err := fixture.Float("-")
	check(t, !(v != 0 || ok || err != nil), v, ok, err)
	v, ok, err := fixture.Float("1.25")
	check(t, !(v != 1.25 || !ok || err != nil), v, ok, err)
	_, _, err := fixture.Float("bad")
	check(t, !(err == nil), "invalid number accepted")
	v, err := fixture.Floats("-")
	check(t, !(len(v) != 0 || err != nil), v, err)
	v, err := fixture.Floats("1,2")
	check(t, !(err != nil || len(v) != 2 || v[1] != 2), v, err)
	_, err := fixture.Floats("1,bad")
	check(t, !(err == nil), "invalid list accepted")
}

func check(t *testing.T, ok bool, details ...any) {
	t.Helper()
	if !ok {
		t.Fatal(details...)
	}
}
