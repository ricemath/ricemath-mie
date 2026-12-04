package mie

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "version = \""+Version+"\"") {
		t.Fatal("Version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-mie-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	input := &InvalidInputError{Name: "x", Reason: "must be finite"}
	value := &NoValueError{Reason: "not finite"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{input, ErrInvalidInput, ErrNoValue, "invalid input x: must be finite"},
		{value, ErrNoValue, ErrInvalidInput, "no value: not finite"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) {
			t.Fatalf("wrong error identity: %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("got %q, want %q", tc.err.Error(), tc.text)
		}
	}
	var gotInput *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", input), &gotInput) || *gotInput != *input {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", value), &gotValue) || *gotValue != *value {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function a1 a2 a3 a4 n part error o_re o_im o_dec scale k x_re x_im", " ")
	for name, count := range map[string]int{"values.tsv": 8230, "values_f32.tsv": 7845} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: rows %d, columns %v", name, len(table.Rows), table.Columns)
		}
		for i, column := range columns {
			if table.Col(column) != i {
				t.Fatalf("column %s", column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n", "a\n" + strings.Repeat("x", 2<<20)} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted malformed table")
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# comment\n1\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("comments or empty trailing field: %v, %v", table, err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"1.25", "nan", "inf", "-inf"} {
		got, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatalf("%s: %v", field, err)
		}
		if (field == "nan" && !math.IsNaN(got)) || (field == "inf" && !math.IsInf(got, 1)) ||
			(field == "-inf" && !math.IsInf(got, -1)) || (field == "1.25" && got != 1.25) {
			t.Fatalf("%s: %v", field, got)
		}
	}
	if _, ok, err := fixture.Float("-"); err != nil || ok {
		t.Fatal("missing scalar")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted invalid scalar")
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1;2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ";"); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1;bad", "1;-", ""} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("accepted invalid list %q", field)
		}
	}
}
