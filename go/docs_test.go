package quad

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoDocFiles(t *testing.T) (doc, extra string) {
	t.Helper()
	doc = string(repoFile(t, "docs/go.md"))
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	return doc, string(source)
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
	for _, name := range []string{"ExampleQAGS", "Example_errors", "ExampleCauchyPV"} {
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
		"GaussLegendre", "GaussKronrod", "QAG", "QAGS", "QAGI", "QAGP", "TanhSinh",
		"ExpSinh", "SinhSinh", "Romberg", "AdaptiveSimpson", "Trapezoid", "TrapezoidX", "Simpson",
		"OouraSin", "OouraCos", "FilonSin", "FilonCos", "CauchyPV", "CauchyPVInfinite",
		"DefaultOptions", "NewWorkspace", "NewEpsilonTable", "GaussLegendreOrders", "AllPairs",
	} {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md: missing exported function %s", name)
		}
	}
}

func readGoFile(t *testing.T, name string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// Given go/README.md, when it is read, then the sections are in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	text := readGoFile(t, "README.md")
	pos := -1
	for _, h := range []string{
		"# quad, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n",
		"## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n",
	} {
		i := strings.Index(text, h)
		if i < 0 || i <= pos {
			t.Fatalf("README.md: section %q missing or out of order", h)
		}
		pos = i
	}
}

// Given go/README.md, when it is read, then its example and output match the first marked example.
func TestReadmeHoldsTheExample(t *testing.T) {
	_, readme, _ := strings.Cut(readGoFile(t, "README.md"), "## Quick start\n")
	source := readGoFile(t, "example_test.go")
	body := docSection(t, source, "func ExampleQAGS() {\n", "\n}")
	code := docSection(t, body, "// docs:start\n", "// docs:end")
	want := strings.Split(strings.TrimSpace(code), "\n")
	for i := range want {
		want[i] = strings.TrimPrefix(want[i], "\t")
	}
	block := docSection(t, readme, "```go\n", "\n```")
	_, inMain, ok := strings.Cut(block, "func main() {\n")
	if !ok {
		t.Fatal("README.md: no func main")
	}
	inMain = strings.TrimSuffix(inMain, "\n}")
	got := strings.Split(inMain, "\n")
	for i := range got {
		got[i] = strings.TrimPrefix(got[i], "\t")
	}
	if strings.Join(got, "\n") != strings.Join(want, "\n") {
		t.Errorf("README.md: go block differs from example_test.go:\n%s\nwant:\n%s",
			strings.Join(got, "\n"), strings.Join(want, "\n"))
	}
	_, out, _ := strings.Cut(body, "// Output:\n")
	wantOut := strings.Split(strings.TrimSpace(out), "\n")
	for i := range wantOut {
		wantOut[i] = strings.TrimPrefix(strings.TrimSpace(wantOut[i]), "// ")
	}
	gotOut := strings.Split(docSection(t, readme, "```text\n", "\n```"), "\n")
	prefix, _, _ := strings.Cut(readme, "```text\n")
	line := strings.Count(prefix, "\n") + 2
	if len(gotOut) != len(wantOut) {
		t.Fatalf("README.md:%d: output has %d lines, want %d", line, len(gotOut), len(wantOut))
	}
	for i := range wantOut {
		if gotOut[i] != wantOut[i] {
			t.Errorf("README.md:%d: output got %q, want %q", line+i, gotOut[i], wantOut[i])
		}
	}
}

// Given the documents of go/, when links are checked, then each is a local file or https.
func TestDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		var prose []string
		fenced := false
		for _, l := range strings.Split(readGoFile(t, name), "\n") {
			if strings.HasPrefix(l, "```") {
				fenced = !fenced
			} else if !fenced {
				prose = append(prose, l)
			}
		}
		text := regexp.MustCompile("`[^`\n]*`").ReplaceAllString(strings.Join(prose, "\n"), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: bad link %q", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when it is read, then its top version equals Version and names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	text := readGoFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Error("CHANGELOG.md: missing tag go/v" + Version)
	}
}

// Given the files of go/, when they are read, then none names a replace line for this module.
func TestNoReplaceLine(t *testing.T) {
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" {
			return err
		}
		b, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		s := string(b)
		if strings.Contains(s, "replace ricemath.com/quad") || strings.Contains(s, "github.com/ricemath/ricemath-quad-rust/go") {
			t.Errorf("%s: names a replace line or the old module path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
