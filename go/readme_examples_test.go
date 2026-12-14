package quad

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const exampleHeader = "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\tquad \"ricemath.com/quad\"\n)\n\n" +
	"var (\n\t_ = errors.New\n\t_ = math.Pi\n\t_ = fmt.Sprint\n)\n\nfunc main() {\n"

// Given each Go block of go/README.md that has an output block after it,
// when the block is run, then its output equals the output block.
func TestReadmeExamplesRunAndMatch(t *testing.T) {
	text := readGoFile(t, "README.md")
	pairs := regexp.MustCompile("(?s)```go\n((?:[^`]|`[^`]|``[^`])*?)```\n\n```text\n(.*?)```").FindAllStringSubmatch(text, -1)
	if len(pairs) < 14 {
		t.Fatalf("README.md: %d runnable examples, want at least 14", len(pairs))
	}
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Skip("go tool not on PATH")
	}
	for i, m := range pairs {
		code, want := m[1], m[2]
		t.Run(strings.Fields(want)[0]+"_"+string(rune('a'+i)), func(t *testing.T) {
			t.Parallel()
			if !strings.HasPrefix(code, "package main") {
				code = exampleHeader + code + "}\n"
			}
			dir := t.TempDir()
			mod := "module m\n\ngo 1.24\n\nrequire ricemath.com/quad v0.0.0\n\nreplace ricemath.com/" + "quad => " + root + "\n"
			for name, body := range map[string]string{"go.mod": mod, "main.go": code} {
				if err := os.WriteFile(filepath.Join(dir, name), []byte(body), 0o600); err != nil {
					t.Fatal(err)
				}
			}
			cmd := exec.Command(goTool, "run", ".")
			cmd.Dir = dir
			cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off")
			got, err := cmd.CombinedOutput()
			if err != nil {
				t.Fatalf("run failed: %v\n%s", err, got)
			}
			if string(got) != want {
				t.Errorf("README.md example output got %q, want %q", got, want)
			}
		})
	}
}

// Given go/README.md, when each exported function is looked up, then it has its own section.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	text := readGoFile(t, "README.md")
	for _, name := range []string{
		"GaussLegendre", "GaussKronrod", "QAG", "QAGS", "QAGI", "TanhSinh", "ExpSinh", "SinhSinh",
		"Romberg", "AdaptiveSimpson", "Trapezoid", "TrapezoidX", "Simpson",
	} {
		_, rest, ok := strings.Cut(text, "\n### `"+name+"`\n")
		if !ok {
			t.Errorf("README.md: no section for %s", name)
			continue
		}
		section, _, _ := strings.Cut(rest, "\n### ")
		section, _, _ = strings.Cut(section, "\n## ")
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(section, label) {
				t.Errorf("README.md: section %s lacks %s", name, label)
			}
		}
	}
}
