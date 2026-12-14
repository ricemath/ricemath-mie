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
	defer func() { must(struct{}{}, root.Close()) }()
	file := must(root.Open(filepath.Base(path)))
	defer func() { must(struct{}{}, file.Close()) }()
	return string(must(io.ReadAll(file)))
}

func docsExampleOutput(t *testing.T, source, document string) {
	t.Helper()
	var output []string
	marked := 0
	examples := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n(.*?\n)\}`).FindAllStringSubmatch(source, -1)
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

func docsFirstExample(t *testing.T) (code string, output []string) {
	t.Helper()
	source := docsRead("example_test.go")
	examples := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n(.*?\n)\}`).FindAllStringSubmatch(source, -1)
	for _, example := range examples {
		body := example[2]
		start, end := strings.Index(body, "// docs:start\n"), strings.Index(body, "// docs:end")
		if start < 0 || end <= start {
			continue
		}
		code = strings.ReplaceAll(strings.Trim(body[start+len("// docs:start\n"):end], "\n\t"), "\n\t", "\n")
		_, after, _ := strings.Cut(body[end:], "// Output:\n")
		for _, line := range regexp.MustCompile(`(?m)^\t// ?(.*)$`).FindAllStringSubmatch(after, -1) {
			output = append(output, line[1])
		}
		return code, output
	}
	t.Fatal("no marked example")
	return "", nil
}

func docsReadmeSections(t *testing.T, text string) {
	t.Helper()
	want := []string{
<<<<<<< HEAD
		"# mie, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
		"## Accuracy", "## Release notes", "## Help", "## Technical notes",
=======
		"# mie", "## Install", "## Example", "## Functions", "## Errors", "## Accuracy",
		"## Versions", "## Documentation", "## License",
>>>>>>> 5b96c494fec3de68578825bb2afb175b36df1ed1
	}
	pos := 0
	for _, heading := range want {
		i := strings.Index(text[pos:], "\n"+heading+"\n")
		if i < 0 && pos == 0 && strings.HasPrefix(text, heading+"\n") {
			i = -1
		} else if i < 0 {
			t.Fatalf("README.md: missing or misplaced section %q", heading)
		}
		pos += i + 1 + len(heading)
	}
	if !strings.Contains(text, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/mie.svg)](https://pkg.go.dev/ricemath.com/mie)") {
		t.Error("README.md: missing Go Reference badge")
	}
}

func docsReadmeExample(text, code string, output []string) error {
	_, after, ok := strings.Cut(text, "```go\n")
	if !ok {
		return fmt.Errorf("README.md: missing go block")
	}
	block, rest, ok := strings.Cut(after, "\n```")
	if !ok {
		return fmt.Errorf("README.md: unclosed go block")
	}
	var kept []string
	for _, line := range strings.Split(block, "\n") {
		if line == "package main" || line == "func main() {" {
			continue
		}
		kept = append(kept, line)
	}
	body := strings.Join(kept, "\n")
	if !strings.Contains(body, code) && !strings.Contains(strings.ReplaceAll(body, "\n\t", "\n"), code) {
		return fmt.Errorf("README.md: go block does not hold the first marked example")
	}
	_, after, ok = strings.Cut(rest, "```text\n")
	if !ok {
		return fmt.Errorf("README.md: missing text block")
	}
	out, _, ok := strings.Cut(after, "\n```")
	if !ok {
		return fmt.Errorf("README.md: unclosed text block")
	}
	textStart := strings.Index(text, "```text\n")
	first := strings.Count(text[:textStart], "\n") + 2
	actual := strings.Split(out, "\n")
	for i := 0; i < max(len(actual), len(output)); i++ {
		got, want := "<missing>", "<missing>"
		if i < len(actual) {
			got = actual[i]
		}
		if i < len(output) {
			want = output[i]
		}
		if got != want {
			return fmt.Errorf("README.md:%d: got %q, want %q", first+i, got, want)
		}
	}
	return nil
}

func TestDocsReadmeSectionsAndExample(t *testing.T) {
	text := docsRead("README.md")
	docsReadmeSections(t, text)
	code, output := docsFirstExample(t)
	if err := docsReadmeExample(text, code, output); err != nil {
		t.Error(err)
	}
	t.Run("changed output names the line", func(t *testing.T) {
		bad := "```go\n" + code + "\n```\n\n```text\nwrong\n```"
		err := docsReadmeExample(bad, code, output)
		if err == nil || !strings.Contains(err.Error(), "README.md:") || !strings.Contains(err.Error(), "wrong") {
			t.Fatalf("got %v, want a mismatch with a line number", err)
		}
	})
}

func TestDocsLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(docsRead(name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			path, _, _ := strings.Cut(target, "#")
			if strings.Contains(path, ":") || filepath.IsAbs(path) || strings.HasPrefix(path, "..") {
				t.Errorf("%s: link %q is not relative to a file in go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(filepath.Join(".", filepath.Clean(path))); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsRead("CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if match == nil {
		t.Fatal("CHANGELOG.md: no version heading")
	}
	if match[1] != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", match[1], Version)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	replace := regexp.MustCompile(`replace\s+ricemath\.com/mie`)
	old := "github.com/ricemath/" + "ricemath-mie-rust/go"
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		name := entry.Name()
		if entry.IsDir() || (!strings.HasSuffix(name, ".md") && !strings.HasSuffix(name, ".go") && name != "go.mod") {
			continue
		}
		text := docsRead(name)
		if replace.MatchString(text) || strings.Contains(text, old) {
			t.Errorf("%s: names a replace line or the old module path", name)
		}
	}
}
