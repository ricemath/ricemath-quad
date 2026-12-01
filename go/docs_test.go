package quad

import (
	"os"
	"strings"
	"testing"
)

func readGoDocFiles(t *testing.T) (string, string) {
	t.Helper()
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	return string(doc), string(source)
}

func docSection(t *testing.T, text, start, end string) string {
	t.Helper()
	_, rest, ok := strings.Cut(text, start)
	if !ok {
		t.Fatalf("missing %q", start)
	}
	section, _, ok := strings.Cut(rest, end)
	if !ok {
		t.Fatalf("missing %q after %q", end, start)
	}
	return section
}

// Given the marked examples, when documentation is checked, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, source := readGoDocFiles(t)
	for _, name := range []string{"ExampleQAGS", "Example_errors"} {
		t.Run(name, func(t *testing.T) {
			body := docSection(t, source, "func "+name+"() {\n", "\n}")
			code := strings.TrimSpace(docSection(t, body, "// docs:start\n", "// docs:end"))
			lines := strings.Split(code, "\n")
			for i := range lines {
				lines[i] = strings.TrimPrefix(lines[i], "\t")
			}
			code = strings.Join(lines, "\n")
			if !strings.Contains(doc, "```go\n"+code+"\n```") {
				t.Fatalf("docs/go.md: missing marked code of %s", name)
			}
			_, output, ok := strings.Cut(body, "// Output:\n")
			if !ok {
				t.Fatal("missing Output comment in " + name)
			}
			output = strings.TrimSpace(output)
			want := strings.Split(output, "\n")
			for i := range want {
				want[i] = strings.TrimPrefix(strings.TrimSpace(want[i]), "// ")
			}
			// Each example's output follows its own code block and the common marker.
			_, afterCode, _ := strings.Cut(doc, "```go\n"+code+"\n```")
			marker := "<!-- expected output of go/example_test.go -->\n```text\n"
			got := strings.Split(docSection(t, afterCode, marker, "\n```"), "\n")
			prefix, _, _ := strings.Cut(doc, marker+strings.Join(got, "\n"))
			line := strings.Count(prefix, "\n") + strings.Count(marker, "\n") + 1
			if len(got) != len(want) {
				t.Fatalf("docs/go.md:%d: %s output has %d lines, want %d", line, name, len(got), len(want))
			}
			for i := range want {
				if got[i] != want[i] {
					t.Errorf("docs/go.md:%d: %s output got %q, want %q", line+i, name, got[i], want[i])
				}
			}
		})
	}
}

// Given the public API, when documentation is checked, then every routine is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc, _ := readGoDocFiles(t)
	for _, name := range []string{
		"GaussLegendre", "GaussKronrod", "QAG", "QAGS", "QAGI", "TanhSinh",
		"ExpSinh", "SinhSinh", "Romberg", "AdaptiveSimpson", "Trapezoid", "TrapezoidX", "Simpson",
		"DefaultOptions", "NewWorkspace", "NewEpsilonTable", "GaussLegendreOrders", "AllPairs",
	} {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md: missing exported function %s", name)
		}
	}
}
