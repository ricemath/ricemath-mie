//go:build cgo

package miecgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	mie "github.com/ricemath/ricemath-mie-rust/go"
	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

// invoke adapts public signatures to fixture arguments without duplicating adapters.
func invoke[T mie.Float](f any, a []T, n int, part string) (mie.Complex[T], error) {
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	count, _ := mie.WorkLen(a[0])
	buffers := make([][]mie.Complex[T], 0, 2)
	pos := 0
	for i := range args {
		switch fn.Type().In(i).Kind() {
		case reflect.Struct:
			args[i] = reflect.ValueOf(mie.NewComplex(a[pos], a[pos+1]))
			pos += 2
		case reflect.Slice:
			buffers = append(buffers, make([]mie.Complex[T], count))
			args[i] = reflect.ValueOf(buffers[len(buffers)-1])
		default:
			args[i] = reflect.ValueOf(a[pos])
			pos++
		}
	}
	out := fn.Call(args)
	if err, ok := out[1].Interface().(error); ok {
		return mie.Complex[T]{}, err
	}
	if len(buffers) == 2 {
		return buffers[map[string]int{"a": 0, "b": 1}[part]][n-1], nil
	}
	if z, ok := out[0].Interface().(mie.Complex[T]); ok {
		return z, nil
	}
	return mie.ComplexReal(out[0].Convert(reflect.TypeFor[T]()).Interface().(T)), nil
}

var calls = map[string][4]any{
	"terms":               {mie.Terms[float64], Terms, mie.Terms[float32], TermsF32},
	"work_len":            {mie.WorkLen[float64], WorkLen, mie.WorkLen[float32], WorkLenF32},
	"coefficients":        {mie.Coefficients[float64], Coefficients, mie.Coefficients[float32], CoefficientsF32},
	"size_parameter":      {mie.SizeParameter[float64], SizeParameter, mie.SizeParameter[float32], SizeParameterF32},
	"relative_index":      {mie.RelativeIndex[float64], RelativeIndex, mie.RelativeIndex[float32], RelativeIndexF32},
	"cross_section":       {mie.CrossSection[float64], CrossSection, mie.CrossSection[float32], CrossSectionF32},
	"rayleigh_q_sca":      {mie.RayleighQSca[float64], RayleighQSca, mie.RayleighQSca[float32], RayleighQScaF32},
	"rayleigh_q_abs":      {mie.RayleighQAbs[float64], RayleighQAbs, mie.RayleighQAbs[float32], RayleighQAbsF32},
	"rayleigh_q_ext":      {mie.RayleighQExt[float64], RayleighQExt, mie.RayleighQExt[float32], RayleighQExtF32},
	"q_ext":               {mie.QExt[float64], QExt, mie.QExt[float32], QExtF32},
	"q_sca":               {mie.QSca[float64], QSca, mie.QSca[float32], QScaF32},
	"q_abs":               {mie.QAbs[float64], QAbs, mie.QAbs[float32], QAbsF32},
	"asymmetry":           {mie.Asymmetry[float64], Asymmetry, mie.Asymmetry[float32], AsymmetryF32},
	"q_pr":                {mie.QPr[float64], QPr, mie.QPr[float32], QPrF32},
	"q_back":              {mie.QBack[float64], QBack, mie.QBack[float32], QBackF32},
	"amplitude_s1":        {mie.AmplitudeS1[float64], AmplitudeS1, mie.AmplitudeS1[float32], AmplitudeS1F32},
	"amplitude_s2":        {mie.AmplitudeS2[float64], AmplitudeS2, mie.AmplitudeS2[float32], AmplitudeS2F32},
	"mueller_s11":         {mie.MuellerS11[float64], MuellerS11, mie.MuellerS11[float32], MuellerS11F32},
	"mueller_s12":         {mie.MuellerS12[float64], MuellerS12, mie.MuellerS12[float32], MuellerS12F32},
	"mueller_s33":         {mie.MuellerS33[float64], MuellerS33, mie.MuellerS33[float32], MuellerS33F32},
	"mueller_s34":         {mie.MuellerS34[float64], MuellerS34, mie.MuellerS34[float32], MuellerS34F32},
	"phase_function":      {mie.PhaseFunction[float64], PhaseFunction, mie.PhaseFunction[float32], PhaseFunctionF32},
	"linear_polarization": {mie.LinearPolarization[float64], LinearPolarization, mie.LinearPolarization[float32], LinearPolarizationF32},
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	if s == "-" {
		return 0
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func readTable(t testing.TB, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func sameError(t *testing.T, a, b error, want string) {
	t.Helper()
	if want == "-" {
		if a != nil || b != nil {
			t.Fatalf("unexpected errors: Go %v, cgo %v", a, b)
		}
		return
	}
	if want == "NoValue" {
		var x, y *mie.NoValueError
		if !errors.As(a, &x) || !errors.As(b, &y) {
			t.Fatalf("want NoValue: %v / %v", a, b)
		}
		return
	}
	var x, y *mie.InvalidInputError
	if !errors.As(a, &x) || !errors.As(b, &y) || x.Name != y.Name || x.Name != strings.TrimPrefix(want, "InvalidInput:") || x.Reason != y.Reason {
		t.Fatalf("want %s: %v / %v", want, a, b)
	}
}

func agreement[T mie.Float](t *testing.T, file string, precision int, eps float64) {
	t.Helper()
	table := readTable(t, file)
	seen := make(map[string]int)
	equal, values := 0, 0
	for _, row := range table.Rows {
		field := func(s string) string { return row[table.Col(s)] }
		f, ok := calls[field("function")]
		if !ok {
			continue
		}
		seen[field("function")]++
		t.Run(field("function")+"/"+strconv.Itoa(seen[field("function")]), func(t *testing.T) {
			a := []T{T(number(t, field("a1"))), T(number(t, field("a2"))), T(number(t, field("a3"))), T(number(t, field("a4")))}
			g, ge := invoke(f[precision], a, int(number(t, field("n"))), field("part"))
			c, ce := invoke(f[precision+1], a, int(number(t, field("n"))), field("part"))
			sameError(t, ge, ce, field("error"))
			if ge != nil {
				return
			}
			oracle := mie.NewComplex(number(t, field("o_re")), number(t, field("o_im")))
			gv, cv := mie.NewComplex(float64(g.Re), float64(g.Im)), mie.NewComplex(float64(c.Re), float64(c.Im))
			bound := number(t, field("k")) * eps * number(t, field("scale"))
			if !(gv.Sub(oracle).Abs() <= bound && cv.Sub(oracle).Abs() <= bound && gv.Sub(cv).Abs() <= 2*bound) {
				t.Fatalf("Go %v cgo %v oracle %v bound %g", gv, cv, oracle, bound)
			}
			values++
			if math.Float64bits(gv.Re) == math.Float64bits(cv.Re) && math.Float64bits(gv.Im) == math.Float64bits(cv.Im) {
				equal++
			}
		})
	}
	for name := range calls {
		if seen[name] == 0 {
			t.Errorf("no rows for %s", name)
		}
	}
	t.Logf("%s: equal bits %d / %d value rows", file, equal, values)
}

func TestFixtureAgreement(t *testing.T) {
	t.Run("f64", func(t *testing.T) { agreement[float64](t, "values.tsv", 0, 0x1p-52) })
	t.Run("f32", func(t *testing.T) { agreement[float32](t, "values_f32.tsv", 2, 0x1p-23) })
}

func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Go(func() {
			for j := range 32 {
				a := []float64{float64(i + 1), 2, 3}
				slot := i % 3
				if j%2 == 0 {
					a[slot] = -a[slot]
				}
				g, ge := SizeParameter(a[0], a[1], a[2])
				c, ce := mie.SizeParameter(a[0], a[1], a[2])
				want := "-"
				if j%2 == 0 {
					want = "InvalidInput:" + []string{"radius", "wavelength", "n_medium"}[slot]
				}
				sameError(t, ge, ce, want)
				if g != c {
					t.Errorf("worker %d: %g / %g", i, g, c)
				}
			}
		})
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	table := readTable(b, "values.tsv")
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			return []float64{number(b, row[table.Col("a1")]), number(b, row[table.Col("a2")]), number(b, row[table.Col("a3")])}
		}
	}
	b.Fatal("no good fixture row")
	return nil
}

func bench(b *testing.B, name string, f func([]float64) error) {
	a := benchmarkArgs(b, name)
	b.ResetTimer()
	for range b.N {
		if err := f(a); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkSizeParameterGo(b *testing.B) {
	bench(b, "size_parameter", func(a []float64) error { _, e := mie.SizeParameter(a[0], a[1], a[2]); return e })
}

func BenchmarkSizeParameterCgo(b *testing.B) {
	bench(b, "size_parameter", func(a []float64) error { _, e := SizeParameter(a[0], a[1], a[2]); return e })
}

func BenchmarkTermsGo(b *testing.B) {
	bench(b, "terms", func(a []float64) error { _, e := mie.Terms(a[0]); return e })
}

func BenchmarkTermsCgo(b *testing.B) {
	bench(b, "terms", func(a []float64) error { _, e := Terms(a[0]); return e })
}

func TestBoundaryErrors(t *testing.T) {
	for _, f := range []func() error{
		func() error { _, e := QExt(1, mie.ComplexReal(1.5), nil); return e },
		func() error { _, e := QExtF32(1, mie.ComplexReal(float32(1.5)), nil); return e },
	} {
		var e *mie.InvalidInputError
		if !errors.As(f(), &e) || e.Name != "work" {
			t.Fatal("missing work error")
		}
	}
}
