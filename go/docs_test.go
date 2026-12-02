package mie

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	root, err := os.OpenRoot(filepath.Dir(path))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = root.Close() }()
	file, err := root.Open(filepath.Base(path))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = file.Close() }()
	data, err := io.ReadAll(file)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docsFunctions(t *testing.T, source string) []*ast.FuncDecl {
	t.Helper()
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, 0)
	if err != nil {
		t.Fatal(err)
	}
	var functions []*ast.FuncDecl
	for _, declaration := range file.Decls {
		if f, ok := declaration.(*ast.FuncDecl); ok {
			functions = append(functions, f)
		}
	}
	return functions
}

func docsUnindent(text string) string {
	lines := strings.Split(strings.Trim(text, "\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	return strings.Join(lines, "\n")
}

func docsExampleOutput(t *testing.T, source, document string) {
	t.Helper()
	var output []string
	marked := 0
	blocks := regexp.MustCompile("(?s)```go\n(.*?)\n```").FindAllStringSubmatch(document, -1)
	for _, f := range docsFunctions(t, source) {
		body := source[f.Pos()-1 : f.End()-1]
		start, end := strings.Index(body, "// docs:start\n"), strings.Index(body, "// docs:end")
		if start < 0 {
			continue
		}
		marked++
		if end <= start {
			t.Fatalf("%s: missing docs:end", f.Name.Name)
		}
		code := docsUnindent(strings.TrimRight(body[start+len("// docs:start\n"):end], "\t"))
		found := false
		for _, block := range blocks {
			found = found || block[1] == code
		}
		if !found {
			t.Errorf("docs/go.md: missing Go block for %s:\n%s", f.Name.Name, code)
		}
		_, after, ok := strings.Cut(body[end:], "// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output block", f.Name.Name)
		}
		for _, line := range strings.Split(after, "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "//") {
				break
			}
			output = append(output, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
		}
	}
	if marked != 2 {
		t.Fatalf("got %d marked examples, want 2", marked)
	}
	if err := docsCompareOutput(document, output); err != nil {
		t.Error(err)
	}
}

func docsCompareOutput(document string, expected []string) error {
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(document, marker)
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output marker and text block")
	}
	block, _, ok := strings.Cut(after, "\n```")
	if !ok {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	actual := strings.Split(block, "\n")
	first := strings.Count(before+marker, "\n") + 1
	for i := 0; i < max(len(actual), len(expected)); i++ {
		got, want := "<missing>", "<missing>"
		if i < len(actual) {
			got = actual[i]
		}
		if i < len(expected) {
			want = expected[i]
		}
		if got != want {
			return fmt.Errorf("docs/go.md:%d: got %q, want %q", first+i, got, want)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := docsRead(t, "../docs/go.md")
	docsExampleOutput(t, docsRead(t, "example_test.go"), document)
	t.Run("changed output names the line", func(t *testing.T) {
		text := "<!-- expected output of go/example_test.go -->\n```text\nwrong\n```"
		err := docsCompareOutput(text, []string{"terms = 3"})
		if err == nil || !strings.Contains(err.Error(), "docs/go.md:3:") {
			t.Fatalf("got %v, want mismatch on line 3", err)
		}
	})
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := docsRead(t, "../docs/go.md")
	source := docsRead(t, "rayleigh_test.go")
	file, err := parser.ParseFile(token.NewFileSet(), "rayleigh_test.go", source, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	ast.Inspect(file, func(node ast.Node) bool {
		f, ok := node.(*ast.FuncDecl)
		if !ok || f.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			return true
		}
		ast.Inspect(f.Body, func(node ast.Node) bool {
			assignment, ok := node.(*ast.AssignStmt)
			if !ok || len(assignment.Lhs) != 1 {
				return true
			}
			name, ok := assignment.Lhs[0].(*ast.Ident)
			if !ok || name.Name != "ports" {
				return true
			}
			ports, ok := assignment.Rhs[0].(*ast.CompositeLit)
			if !ok {
				t.Fatal("ports must remain a map literal")
			}
			for _, element := range ports.Elts {
				pair := element.(*ast.KeyValueExpr)
				rust := pair.Key.(*ast.BasicLit).Value
				goName := pair.Value.(*ast.IndexExpr).X.(*ast.Ident).Name
				count++
				for _, name := range []string{strings.Trim(rust, "\""), goName} {
					if !strings.Contains(document, "`"+name+"`") {
						t.Errorf("docs/go.md: missing API name %s", name)
					}
				}
			}
			return false
		})
		return false
	})
	if count != 44 {
		t.Errorf("checked %d functions, want 44", count)
	}
}
