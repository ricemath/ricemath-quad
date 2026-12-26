package quad

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// The reference file of the Rust tests is read in place.

func sList(s string) []float64 {
	parts := strings.Split(s, ",")
	out := make([]float64, len(parts))
	for i, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			v = math.NaN()
		}
		out[i] = v
	}
	return out
}

func sNum(s string) float64 { return sList(s)[0] }

func sClose(t *testing.T, got, want, scale float64, what string) {
	t.Helper()
	if math.Abs(got-want) > 1e-13*scale {
		t.Errorf("%s: got %g, want %g", what, got, want)
	}
}

func sCloseVec(t *testing.T, got, want []float64, scale float64, what string) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s: length %d, want %d", what, len(got), len(want))
	}
	for i := range got {
		sClose(t, got[i], want[i], scale, what+"["+strconv.Itoa(i)+"]")
	}
}

func sMaxAbs(v []float64) float64 {
	m := 0.0
	for _, a := range v {
		m = math.Max(m, math.Abs(a))
	}
	return m
}

func sMust(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestSampledReplay(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/sampled_cases.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		r := strings.Split(line, "\t")
		switch r[0] {
		case "case":
			replayCase(t, r)
		case "peak":
			x, y, uy := sList(r[2]), sList(r[3]), sList(r[4])
			a, err := strconv.Atoi(r[5])
			sMust(t, err)
			b, err := strconv.Atoi(r[6])
			sMust(t, err)
			nb, err := strconv.Atoi(r[7])
			sMust(t, err)
			u, err := PeakAreaWithBaseline(x, y, uy, a, b, nb)
			sMust(t, err)
			sClose(t, u.Value, sNum(r[8]), sNum(r[9]), r[1])
			sClose(t, u.Uncertainty, sNum(r[10]), sNum(r[10]), r[1])
		case "between":
			x, want := sList(r[2]), sList(r[5])
			w := make([]float64, len(x))
			sMust(t, WeightsBetween(x, sNum(r[3]), sNum(r[4]), w))
			sCloseVec(t, w, want, sMaxAbs(want), r[1])
		}
	}
}

func replayCase(t *testing.T, r []string) {
	name, x, y, uy, ux := r[1], sList(r[2]), sList(r[3]), sList(r[4]), sList(r[5])
	n := len(x)
	wT, cumT, wS, cumS := sList(r[7]), sList(r[8]), sList(r[9]), sList(r[11])
	scale := sNum(r[12])
	w := make([]float64, n)
	sMust(t, WeightsTrapezoidX(x, w))
	sCloseVec(t, w, wT, sMaxAbs(wT), name)
	sMust(t, WeightsSimpsonX(x, w))
	sCloseVec(t, w, wS, sMaxAbs(wS), name)
	s, err := SimpsonX(x, y)
	sMust(t, err)
	sClose(t, s, sNum(r[10]), scale, name)
	out := make([]float64, n)
	sMust(t, CumulativeTrapezoidX(x, y, out))
	sCloseVec(t, out, cumT, scale, name)
	sMust(t, CumulativeSimpsonX(x, y, out))
	sCloseVec(t, out, cumS, scale, name)

	u, err := TrapezoidXU(x, y, uy)
	sMust(t, err)
	sClose(t, u.Uncertainty, sNum(r[13]), sNum(r[13]), name)
	u, err = SimpsonXU(x, y, uy, w)
	sMust(t, err)
	sClose(t, u.Value, sNum(r[10]), scale, name)
	sClose(t, u.Uncertainty, sNum(r[14]), sNum(r[14]), name)
	u, err = TrapezoidXYU(x, ux, y, uy)
	sMust(t, err)
	sClose(t, u.Uncertainty, sNum(r[17]), sNum(r[17]), name)
	sMust(t, WeightsTrapezoidX(x, w))
	u, err = IntegralUWithCommon(w, y, uy, 0.05)
	sMust(t, err)
	sClose(t, u.Uncertainty, sNum(r[16]), sNum(r[16]), name)
	if r[6] != "-" {
		u, err = IntegralUCov(w, y, sList(r[6]))
		sMust(t, err)
		ref := sNum(r[15])
		sClose(t, u.Uncertainty, ref, math.Max(ref, 1e-3), name)
	}
}

func TestCumulativeTrapezoidFixed(t *testing.T) {
	out := make([]float64, 3)
	sMust(t, CumulativeTrapezoidX([]float64{0, 1, 3}, []float64{1, 2, 4}, out))
	if out[0] != 0 || out[1] != 1.5 || out[2] != 7.5 {
		t.Fatalf("got %v", out)
	}
	sMust(t, CumulativeTrapezoid([]float64{1, 2, 4}, 1, out))
	if out[2] != 4.5 {
		t.Fatalf("got %v", out)
	}
}

func TestSampledInvalidInput(t *testing.T) {
	x := []float64{0, 1, 1}
	y := []float64{1, 1, 1}
	if _, err := SimpsonX(x, y); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	if err := WeightsTrapezoidX(x[:2], make([]float64, 3)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	if _, err := TrapezoidXU([]float64{0, 1}, []float64{1, 1}, []float64{-1, 0}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
}

func TestSampledFloat32(t *testing.T) {
	u, err := TrapezoidXU([]float32{0, 1, 3}, []float32{1, 2, 4}, []float32{0.1, 0.1, 0.1})
	sMust(t, err)
	if u.Value != 7.5 {
		t.Fatalf("got %v", u)
	}
}

// Given the Go page, when the sampled example is checked, then the code and output of the page match the test.
func TestDocsGoSampledExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source, err := os.ReadFile("sampled_example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	body := string(source)
	_, rest, _ := strings.Cut(body, "func ExampleTrapezoidXU() {\n")
	code, outputPart, ok := strings.Cut(rest, "\t// Output:\n")
	if !ok {
		t.Fatal("missing Output comment")
	}
	codeLines := strings.Split(strings.TrimSpace(code), "\n")
	lines := make([]string, 0, len(codeLines))
	for _, l := range codeLines {
		lines = append(lines, strings.TrimPrefix(l, "\t"))
	}
	if !strings.Contains(doc, "```go\n"+strings.Join(lines, "\n")+"\n```") {
		t.Fatal("docs/go.md: code of ExampleTrapezoidXU differs")
	}
	outLines := strings.Split(strings.TrimSpace(strings.SplitN(outputPart, "\n}", 2)[0]), "\n")
	want := make([]string, 0, len(outLines))
	for _, l := range outLines {
		want = append(want, strings.TrimPrefix(strings.TrimSpace(l), "// "))
	}
	marker := "<!-- expected output of go/sampled_example_test.go -->\n```text\n"
	if !strings.Contains(doc, marker+strings.Join(want, "\n")+"\n```") {
		t.Fatal("docs/go.md: output of ExampleTrapezoidXU differs")
	}
}
