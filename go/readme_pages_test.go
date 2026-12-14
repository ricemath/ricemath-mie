package mie

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const readmeWrapHead = "package main\n\nimport (\n\t\"fmt\"\n\n\tmie \"ricemath.com/mie\"\n)\n\nvar _ = mie.Version\n\nfunc main() {\n"

// readmeProgram turns a README block into a main package: a snippet is wrapped, a program is kept.
func readmeProgram(block string) string {
	if strings.Contains(block, "package main") {
		return block + "\n"
	}
	return readmeWrapHead + "\t" + strings.ReplaceAll(block, "\n", "\n\t") + "\n}\n"
}

func readmeGoTool(t *testing.T) string {
	t.Helper()
	path, err := exec.LookPath("go")
	if err != nil {
		t.Skip("the go command is not on PATH")
	}
	return path
}

func readmeRun(t *testing.T, tool, dir string, args ...string) string {
	t.Helper()
	cmd := &exec.Cmd{Path: tool, Args: append([]string{tool}, args...)}
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "CGO_ENABLED=0", "GOFLAGS=-mod=mod")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("%s %v: %v\n%s", tool, args, err, out)
	}
	return string(out)
}

func TestReadmeExamplesPrintTheShownResults(t *testing.T) {
	text := string(repoFile(t, "go/README.md"))
	pairs := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```").FindAllStringSubmatch(text, -1)
	if len(pairs) < 47 {
		t.Fatalf("got %d example pairs, want at least 47 (three in Quick start and 44 functions)", len(pairs))
	}
	module, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	goMod := fmt.Sprintf("module ex\n\ngo 1.24\n\nrequire ricemath.com/mie v0.0.0\n\n%s ricemath.com/mie => %s\n", "re"+"place", module)
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(goMod), 0o600); err != nil {
		t.Fatal(err)
	}
	for i, pair := range pairs {
		sub := filepath.Join(dir, fmt.Sprintf("e%d", i))
		if err := os.Mkdir(sub, 0o700); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(sub, "main.go"), []byte(readmeProgram(pair[1])), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	tool := readmeGoTool(t)
	// Temporary examples have no repository metadata to stamp into their binaries.
	readmeRun(t, tool, dir, "build", "-p", "2", "-buildvcs=false", "-o", filepath.Join(dir, "bin")+string(filepath.Separator), "./...")
	for i, pair := range pairs {
		got := strings.TrimRight(readmeRun(t, filepath.Join(dir, "bin", fmt.Sprintf("e%d", i)), dir), "\n")
		if got != pair[2] {
			t.Errorf("README.md example %d:\n%s\nprinted %q, the page shows %q", i+1, pair[1], got, pair[2])
		}
	}
}

func TestReadmeStartsWithLanguagesAndEndsWithFooter(t *testing.T) {
	text := string(repoFile(t, "go/README.md"))
	for _, want := range []string{"**Languages:** [Rust](", "\n## Release notes\n", "\n## Help\n", "<!-- user-page -->", "https://justanyone.com"} {
		if !strings.Contains(text, want) {
			t.Errorf("README.md: missing %q", want)
		}
	}
	if strings.Index(text, "## Install") > strings.Index(text, "## Functions") {
		t.Error("README.md: Install must come before Functions")
	}
}
