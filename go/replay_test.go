package mie

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

type report struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayLog interface {
	Helper()
	Errorf(string, ...any)
	Logf(string, ...any)
}

// num and opt accept round-trip numbers, NaN and infinities; dash is absent.
func num(field string) float64 {
	v, ok, e := fixture.Float(field)
	if e != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", field, e))
	}
	return v
}

func opt(field string) float64 {
	if field == "-" {
		return 0
	}
	return num(field)
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }
func re[T Float](v T) Complex[T]     { return ComplexReal(v) }
func m[T Float](a []T) Complex[T]    { return NewComplex(a[1], a[2]) }
func work[T Float](x T) []Complex[T] { n, _ := WorkLen(x); return make([]Complex[T], n) }
func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 4)
	for _, col := range []string{"a1", "a2", "a3", "a4"} {
		if f := row[table.Col(col)]; f != "-" {
			a = append(a, T(num(f)))
		}
	}
	return a
}

func replayClose[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func finish(t replayLog, file string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

// replay supports every fixture argument shape through (args, order, part).
// Route O: |y-o| <= k eps scale; route X: |y-x| <= k eps scale + |x-o|.
// Real rows ignore imaginary results. All failures are reported together;
// InvalidInput rows must match both kind and argument name. No rows is an error.
func replay[T Float](t replayLog, function string, f func([]T, int, string) (Complex[T], error)) report {
	t.Helper()
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + name)
	if e != nil {
		panic(e)
	}
	r := report{}
	var failures []string
	for _, row := range table.Rows {
		field := func(col string) string { return row[table.Col(col)] }
		if field("function") != function {
			continue
		}
		r.Rows++
		a := args[T](table, row)
		n := int(opt(field("n")))
		part := field("part")
		at := fmt.Sprintf("%s %s args=%v n=%d part=%s", name, function, a, n, part)
		y, err := f(a, n, part)
		if want := field("error"); want != "-" {
			r.ErrorRows++
			var input *InvalidInputError
			if !errors.As(err, &input) || "InvalidInput:"+input.Name != want {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, want, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected %v", at, err))
			continue
		}
		failures = append(failures, replayValue(field, y, at, &r)...)
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	finish(t, name, failures)
	t.Logf("%s %s: %+v", name, function, r)
	return r
}

// Internal tables have no column line: the reader returns their first data row
// as Columns. Restore that row so every fixture is checked.
func replayInternal[T Float](t *testing.T, name string, count int) {
	t.Helper()
	table, e := fixture.Read("../tests/data/" + name)
	if e != nil {
		t.Fatal(e)
	}
	rows := append([][]string{table.Columns}, table.Rows...)
	r := report{}
	var failures []string
	for _, row := range rows {
		r.Rows++
		x := T(num(row[1]))
		index := NewComplex(T(num(row[2])), T(num(row[3])))
		c, d := make([]Complex[T], 150), make([]Complex[T], 150)
		if row[5] == "c" {
			c = nil
		}
		if row[5] == "d" {
			d = nil
		}
		n, err := InternalCoefficients(x, index, c, d)
		if row[5] != "-" {
			r.ErrorRows++
			var input *InvalidInputError
			good := errors.As(err, &input) && input.Name == row[5]
			if row[5] == "NoValue" {
				good = errors.Is(err, ErrNoValue)
			}
			if !good {
				failures = append(failures, fmt.Sprintf("%v: error %v", row[:6], err))
			}
			continue
		}
		want, _ := Terms(x)
		if err != nil || n != want {
			failures = append(failures, fmt.Sprintf("%v: count %d error %v", row[:6], n, err))
			continue
		}
		failures = append(failures, internalValues(row, c, d, &r)...)
	}
	if r.Rows != count {
		failures = append(failures, fmt.Sprintf("row count %d want %d", r.Rows, count))
	}
	finish(t, name, failures)
	t.Logf("%s: %+v", name, r)
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper()             {}
func (*replayCapture) Logf(string, ...any) {}
func (c *replayCapture) Errorf(s string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(s, a...))
}

func TestReplayRejectsMutationsAndMissingRows(t *testing.T) {
	for _, name := range []string{"terms", "not_a_function"} {
		capture := &replayCapture{}
		replay(capture, name, func(a []float64, _ int, _ string) (Complex[float64], error) {
			n, e := Terms(a[0])
			return re(float64(n) * (1 + 1e-6)), e
		})
		if len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") {
			t.Fatal(capture.messages)
		}
	}
	if within(math.NaN(), 1) || replayClose(1.0, 2.0, 1) || !replayClose(float32(1), float32(1), 0) {
		t.Fatal("bound semantics")
	}
}

func replayValue[T Float](field func(string) string, y Complex[T], at string, r *report) []string {
	var failures []string
	got := NewComplex(float64(y.Re), float64(y.Im))
	if field("o_im") == "-" {
		got.Im = 0
	}
	oracle := NewComplex(num(field("o_re")), opt(field("o_im")))
	unit := eps[T]() * num(field("scale"))
	bound := num(field("k")) * unit
	diff := got.Sub(oracle).Abs()
	if unit > 0 {
		r.Worst = math.Max(r.Worst, diff/unit)
	}
	if !within(diff, bound) {
		failures = append(failures, fmt.Sprintf("%s: route O got %v oracle %v error %g bound %g", at, got, oracle, diff, bound))
	}
	if field("x_re") != "-" {
		r.XRows++
		cross := NewComplex(num(field("x_re")), opt(field("x_im")))
		if !within(got.Sub(cross).Abs(), bound+cross.Sub(oracle).Abs()) {
			failures = append(failures, at+": route X failed")
		}
	}
	return failures
}

func internalValues[T Float](row []string, c, d []Complex[T], r *report) []string {
	var failures []string
	order := int(num(row[4])) - 1
	for j, y := range []Complex[T]{c[order], d[order]} {
		i := 6 + 2*j
		oracle := NewComplex(num(row[i]), num(row[i+1]))
		cross := NewComplex(num(row[i+4]), num(row[i+5]))
		got := NewComplex(float64(y.Re), float64(y.Im))
		unit := eps[T]() * num(row[15])
		diff := got.Sub(oracle).Abs()
		if unit > 0 {
			r.Worst = math.Max(r.Worst, diff/unit)
		}
		if !within(diff, num(row[14])*unit) || !within(cross.Sub(oracle).Abs(), 1e-6*num(row[15])) {
			failures = append(failures, fmt.Sprintf("%v: got %v oracle %v", row[:6], got, oracle))
		}
		r.XRows++
	}
	return failures
}
