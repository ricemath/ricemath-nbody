package nbody

import (
	"bytes"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/nbody/internal/fixture"
)

// repoRoot returns the parent folder of go/, found by walking up to go.mod.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
}

// repoMissing fails (RICEMATH_REPO_TESTS=1) or skips the test: rel is not in the clone.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not in a clone of the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// repoDir opens the folder rel, a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(path)
}

// repoTable parses the table rel; a non-empty columns string is checked against the header.
func repoTable(t *testing.T, rel, columns string) *fixture.Table {
	t.Helper()
	tab, err := fixture.Parse(bytes.NewReader(repoFile(t, rel)))
	require(t, err == nil, err)
	if columns != "" {
		require(t, strings.Join(tab.Columns, " ") == columns, tab.Columns)
	}
	return tab
}
