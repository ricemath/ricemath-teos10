package teos10

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var exampleBlock = regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```")

// runGoProgram builds one main package in a new folder, runs it and returns its output.
func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	module, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte("module ex\n\ngo 1.24\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	work := "go 1.24\n\nuse (\n\t.\n\t" + module + "\n)\n"
	if err := os.WriteFile(filepath.Join(dir, "go.work"), []byte(work), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOPROXY=off", "GOWORK="+filepath.Join(dir, "go.work"))
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return strings.TrimRight(string(out), "\n")
}

// Given the examples of go/README.md, when each one runs, then its output equals the block after it.
func TestReadmeExamplesRunAndMatch(t *testing.T) {
	text := readText(t, "README.md")
	text, _, _ = strings.Cut(text, "## Technical notes")
	blocks := exampleBlock.FindAllStringSubmatch(text, -1)
	if len(blocks) < 38 {
		t.Fatalf("README.md has %d example blocks, want at least 38", len(blocks))
	}
	var wants []string
	var body strings.Builder
	body.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\t\"ricemath.com/teos10\"\n)\n\n")
	var calls strings.Builder
	for _, block := range blocks {
		code, want := block[1], block[2]
		if strings.Contains(code, "package main") {
			if got := runGoProgram(t, code+"\n"); got != want {
				t.Errorf("program output differs:\ngot  %q\nwant %q", got, want)
			}
			continue
		}
		n := len(wants)
		wants = append(wants, want)
		fmt.Fprintf(&body, "func ex%d() {\n\t%s\n}\n\n", n, strings.ReplaceAll(code, "\n", "\n\t"))
		fmt.Fprintf(&calls, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", n, n)
	}
	body.WriteString("func main() {\n" + calls.String() + "}\n")
	chunks := regexp.MustCompile(`(?m)^=== \d+\n`).Split(runGoProgram(t, body.String()), -1)[1:]
	if len(chunks) != len(wants) {
		t.Fatalf("got %d outputs, want %d", len(chunks), len(wants))
	}
	for i, want := range wants {
		if got := strings.TrimRight(chunks[i], "\n"); got != want {
			t.Errorf("example %d output differs:\ngot  %q\nwant %q", i, got, want)
		}
	}
}
