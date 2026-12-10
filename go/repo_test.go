package teos10

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/teos10/internal/fixture"
)

// repoRoot returns the parent folder of go/ (the folder of the go.mod file, one level up).
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
}

// repoMissing fails the test when RICEMATH_REPO_TESTS is 1, and skips it otherwise.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	b, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return b
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	dir := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(dir); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(dir)
}

// loadTable reads a table. A path that starts with "tests/" is in the repository only.
func loadTable(t *testing.T, path string) *fixture.Table {
	t.Helper()
	var table *fixture.Table
	var err error
	if strings.HasPrefix(path, "tests/") {
		table, err = fixture.Parse(repoFile(t, path))
	} else {
		table, err = fixture.Read(path)
	}
	if err != nil {
		t.Fatal(err)
	}
	return table
}
