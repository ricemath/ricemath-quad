package quad

import (
	"bytes"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := os.ReadFile(name) //nolint:gosec // The name comes from a fixed list of licence files.
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesMatchRepository checks that each copy equals the root file.
func TestLicenceFilesMatchRepository(t *testing.T) {
	for _, name := range licenceFiles {
		want := repoFile(t, name)
		got, err := os.ReadFile(name) //nolint:gosec // The name comes from a fixed list of licence files.
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s differs from the root file %s", name, name)
		}
	}
}
