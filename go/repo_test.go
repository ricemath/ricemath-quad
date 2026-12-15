package quad

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel from the repository root (the parent folder of go/).
// When the path does not exist, it fails (RICEMATH_REPO_TESTS=1) or skips the test.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads a file of the repository by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir opens a folder of the repository by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

// TestFixtureCopiesMatchRepository checks that go/testdata/fixtures equals tests/fixtures.
func TestFixtureCopiesMatchRepository(t *testing.T) {
	repo := repoDir(t, "tests/fixtures")
	entries, err := os.ReadDir("testdata/fixtures")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		want, err := fs.ReadFile(repo, e.Name())
		if err != nil {
			t.Errorf("%s: %v", e.Name(), err)
			continue
		}
		got, err := os.ReadFile(filepath.Join("testdata", "fixtures", e.Name()))
		if err != nil {
			t.Fatal(err)
		}
		if !bytes.Equal(got, want) {
			t.Errorf("testdata/fixtures/%s differs from tests/fixtures/%s", e.Name(), e.Name())
		}
	}
}
