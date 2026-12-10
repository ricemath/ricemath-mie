package mie

import (
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsRead(path string) string {
	root := must(os.OpenRoot(filepath.Dir(path)))
	defer func() { _ = root.Close() }()
	file := must(root.Open(filepath.Base(path)))
	defer func() { _ = file.Close() }()
	return string(must(io.ReadAll(file)))
}

func docsExampleOutput(t *testing.T, source, document string) {
	t.Helper()
	var output []string
	marked := 0
	examples := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n(.*?)^\}`).FindAllStringSubmatch(source, -1)
	for _, example := range examples {
		name, body := example[1], example[2]
		start, end := strings.Index(body, "// docs:start\n"), strings.Index(body, "// docs:end")
		if start < 0 {
			continue
		}
		marked++
		if end <= start {
			t.Fatalf("%s: missing docs:end", name)
		}
		code := strings.ReplaceAll(strings.Trim(body[start+len("// docs:start\n"):end], "\n\t"), "\n\t", "\n")
		if !strings.Contains(document, "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: missing Go block for %s:\n%s", name, code)
		}
		_, after, ok := strings.Cut(body[end:], "// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output block", name)
		}
		for _, line := range regexp.MustCompile(`(?m)^\t// ?(.*)$`).FindAllStringSubmatch(after, -1) {
			output = append(output, line[1])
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
	document := string(repoFile(t, "docs/go.md"))
	docsExampleOutput(t, docsRead("example_test.go"), document)
	t.Run("changed output names the line", func(t *testing.T) {
		text := "<!-- expected output of go/example_test.go -->\n```text\nwrong\n```"
		err := docsCompareOutput(text, []string{"terms = 3"})
		if err == nil || !strings.Contains(err.Error(), "docs/go.md:3:") {
			t.Fatalf("got %v, want mismatch on line 3", err)
		}
	})
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	source := docsRead("rayleigh_test.go")
	pattern := `(?s)func TestEveryRustFunctionHasAGoFunction\(.*?ports := map\[string\]any\{(.*?)\n\t}`
	match := regexp.MustCompile(pattern).FindStringSubmatch(source)
	if len(match) != 2 {
		t.Fatal("missing TestEveryRustFunctionHasAGoFunction ports map")
	}
	ports := regexp.MustCompile(`"([a-z0-9_]+)":\s*(\w+)\[float64\]`).FindAllStringSubmatch(match[1], -1)
	if len(ports) != 44 {
		t.Fatalf("checked %d functions, want 44", len(ports))
	}
	for _, port := range ports {
		for _, name := range port[1:] {
			if !strings.Contains(document, "`"+name+"`") {
				t.Errorf("docs/go.md: missing API name %s", name)
			}
		}
	}
}
