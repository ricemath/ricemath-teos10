package teos10

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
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
