package teos10

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// Given the marked examples, the guide must hold their code and exact output.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readText(t, "example_test.go")
	code, output := docsExampleParts(t, source)
	for i, snippet := range code {
		if !strings.Contains(doc, "```go\n"+snippet+"\n```") {
			t.Errorf("docs/go.md: marked example %d code differs from example_test.go", i+1)
		}
	}
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	_, after, found := strings.Cut(doc, marker)
	if !found {
		t.Fatal("docs/go.md: missing expected output marker and text block")
	}
	got, _, closed := strings.Cut(after, "\n```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(output, "\n")
	if len(gotLines) != len(wantLines) {
		t.Errorf("docs/go.md: output has %d lines, want %d", len(gotLines), len(wantLines))
	}
	for i := 0; i < min(len(gotLines), len(wantLines)); i++ {
		if gotLines[i] != wantLines[i] {
			line := strings.Count(doc[:len(doc)-len(after)], "\n") + i + 1
			t.Errorf("docs/go.md:%d: output line %d: got %q, want %q", line, i+1, gotLines[i], wantLines[i])
		}
	}
}

func docsExampleParts(t *testing.T, source string) ([]string, string) {
	t.Helper()
	set := token.NewFileSet()
	file, err := parser.ParseFile(set, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var code, outputs []string
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := source[set.Position(fn.Pos()).Offset:set.Position(fn.End()).Offset]
		_, marked, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		snippet, _, ended := strings.Cut(marked, "// docs:end")
		if !ended {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		lines := strings.Split(strings.TrimRight(snippet, "\n\t "), "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		code = append(code, strings.Join(lines, "\n"))
		_, output, found := strings.Cut(body, "// Output:\n")
		if !found {
			t.Fatalf("%s: missing Output", fn.Name.Name)
		}
		for _, line := range strings.Split(output, "\n") {
			if text, ok := strings.CutPrefix(strings.TrimSpace(line), "// "); ok {
				outputs = append(outputs, text)
			}
		}
	}
	if len(code) != 2 || len(outputs) == 0 {
		t.Fatalf("marked examples: got %d code blocks and %d output lines", len(code), len(outputs))
	}
	return code, strings.Join(outputs, "\n")
}

// Given the existing Rust-to-Go map, every mapped function must appear in the guide.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "stability_test.go", readText(t, "stability_test.go"), 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			key, keyOK := pair.Key.(*ast.BasicLit)
			value, valueOK := pair.Value.(*ast.IndexExpr)
			if !keyOK || !valueOK {
				return true
			}
			name, err := strconv.Unquote(key.Value)
			if err != nil {
				t.Fatal(err)
			}
			goName := fmt.Sprint(value.X)
			if !strings.Contains(doc, "`"+name+"`") || !strings.Contains(doc, "`"+goName+"`") {
				t.Errorf("docs/go.md: missing mapping %s -> %s", name, goName)
			}
			count++
			return false
		})
	}
	if count != 89 {
		t.Fatalf("coverage map has %d functions, want 89", count)
	}
}

var readmeSections = []string{
	"# teos10", "## Install", "## Example", "## Functions", "## Errors",
	"## Accuracy", "## Versions", "## Documentation", "## Licence",
}

// Given the README, its sections must be in the order of the row.
func TestGoReadmeSectionsInOrder(t *testing.T) {
	text := readText(t, "README.md")
	var found []string
	for _, line := range strings.Split(text, "\n") {
		if strings.HasPrefix(line, "# ") || strings.HasPrefix(line, "## ") {
			found = append(found, line)
		}
	}
	if strings.Join(found, "|") != strings.Join(readmeSections, "|") {
		t.Fatalf("README.md sections: got %q, want %q", found, readmeSections)
	}
	if !strings.Contains(text, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/teos10.svg)](https://pkg.go.dev/ricemath.com/teos10)") {
		t.Error("README.md: missing Go Reference badge")
	}
}

// Given the README, its code and output blocks must equal the first marked example.
func TestGoReadmeHoldsTheExample(t *testing.T) {
	text := readText(t, "README.md")
	code, output := docsExampleParts(t, readText(t, "example_test.go"))
	_, after, ok := strings.Cut(text, "## Example\n\n```go\n")
	if !ok {
		t.Fatal("README.md: missing go block")
	}
	block, rest, _ := strings.Cut(after, "\n```\n")
	_, body, ok := strings.Cut(block, "func main() {\n")
	if !ok {
		t.Fatal("README.md: missing func main")
	}
	body = strings.TrimSuffix(body, "\n}")
	split := strings.Split(body, "\n")
	lines := make([]string, 0, len(split))
	for _, l := range split {
		lines = append(lines, strings.TrimPrefix(l, "\t"))
	}
	if got := strings.Join(lines, "\n"); got != code[0] {
		t.Errorf("README.md: go block differs from example_test.go:\ngot  %q\nwant %q", got, code[0])
	}
	_, after, ok = strings.Cut(rest, "\n```text\n")
	if !ok {
		_, after, ok = strings.Cut(rest, "```text\n")
	}
	if !ok {
		t.Fatal("README.md: missing text block")
	}
	got, _, _ := strings.Cut(after, "\n```")
	first := strings.Split(output, "\n")
	gotLines := strings.Split(got, "\n")
	if len(gotLines) > len(first) {
		t.Fatalf("README.md: output has %d lines, example has %d", len(gotLines), len(first))
	}
	for i, l := range gotLines {
		if l != first[i] {
			t.Errorf("README.md output line %d: got %q, want %q", i+1, l, first[i])
		}
	}
	if len(gotLines) != 1 {
		t.Errorf("README.md: output has %d lines, want the 1 line of the first example", len(gotLines))
	}
}

var linkPattern = regexp.MustCompile(`\]\(([^)\s]+)\)`)

// Given the guides, each link is absolute https or a relative file of go/.
func TestGoGuideLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range linkPattern.FindAllStringSubmatch(readText(t, name), -1) {
			link := m[1]
			if strings.HasPrefix(link, "https://") {
				continue
			}
			file, _, _ := strings.Cut(link, "#")
			if strings.Contains(link, "://") || strings.HasPrefix(file, "/") {
				t.Errorf("%s: link %q is not relative or https", name, link)
				continue
			}
			if _, err := os.Stat(filepath.FromSlash(file)); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

// Given the change log, its top version must equal Version and name the tag form.
func TestGoChangelogTopVersion(t *testing.T) {
	text := readText(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) != 2 || m[1] != Version {
		t.Fatalf("CHANGELOG.md top version %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

// Given the files of go/, none may tell users to replace the module path.
func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	forbidden := regexp.MustCompile(`replace\s+ricemath\.com/teos10`)
	root := os.DirFS(".")
	err := fs.WalkDir(root, ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || strings.HasSuffix(path, "docs_test.go") {
			return err
		}
		b, err := fs.ReadFile(root, path)
		if err != nil {
			return err
		}
		if forbidden.Match(b) || strings.Contains(string(b), "github.com/ricemath/ricemath-teos10-rust/go") {
			t.Errorf("%s: names a replace line or the old repository path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
