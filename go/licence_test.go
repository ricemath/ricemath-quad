package quad

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenseFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesPresent checks that each license file is in the module folder and not empty.
func TestLicenseFilesPresent(t *testing.T) {
	for _, name := range licenseFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenseFilesMatchRepository checks that each copy equals the root file.
func TestLicenseFilesMatchRepository(t *testing.T) {
	for _, name := range licenseFiles {
		want := repoFile(t, name)
		got, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s differs from the root file %s", name, name)
		}
	}
}
