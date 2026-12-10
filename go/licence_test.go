package teos10

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesExist checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesExist(t *testing.T) {
	for _, name := range licenceNames {
		b, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(b) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceCopiesEqualRoot checks that each copy is equal to the root file. It skips outside a clone.
func TestLicenceCopiesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		got, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, root) {
			t.Errorf("%s: go/ copy differs from the root file", name)
		}
	}
}
