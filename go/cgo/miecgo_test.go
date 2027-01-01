//go:build cgo && ricemath_capi

package miecgo

import (
	"errors"
	"math"
	"os"
	"reflect"
	"strings"
	"testing"

	mie "ricemath.com/mie"
	"ricemath.com/mie/internal/fixture"
)

// invoke adapts public signatures to fixture arguments without duplicating adapters.
func invoke[T mie.Float](f any, a []T, n int, part string) (mie.Complex[T], error) {
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	count, _ := mie.WorkLen(a[0])
	buffers := make([][]mie.Complex[T], 0, 2)
	pos := 0
	for i := range args {
		switch {
		case fn.Type().In(i).Kind() == reflect.Struct:
			args[i] = reflect.ValueOf(mie.NewComplex(a[pos], a[pos+1]))
			pos += 2
		case fn.Type().In(i).Kind() == reflect.Slice:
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
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func readTable(t testing.TB, name string) *fixture.Table {
	table, err := fixture.Read("../testdata/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func errorKind(e error) string {
	var invalid *mie.InvalidInputError
	var absent *mie.NoValueError
	switch {
	case errors.As(e, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(e, &absent):
		return "NoValue"
	case e == nil:
		return "-"
	default:
		return e.Error()
	}
}

func sameError(t *testing.T, a, b error, want string) {
	if errorKind(a) != want || errorKind(b) != want {
		t.Fatalf("want %s: %v / %v", want, a, b)
	}
}

func agreement[T mie.Float](t *testing.T, file string, precision int, eps float64) {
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
		a := []T{T(number(t, field("a1"))), T(number(t, field("a2"))), T(number(t, field("a3"))), T(number(t, field("a4")))}
		g, ge := invoke(f[precision], a, int(number(t, field("n"))), field("part"))
		c, ce := invoke(f[precision+1], a, int(number(t, field("n"))), field("part"))
		sameError(t, ge, ce, field("error"))
		if ge != nil {
			continue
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
	}
	if len(seen) != len(calls) {
		t.Fatalf("covered %d functions, want %d", len(seen), len(calls))
	}
	t.Logf("%s: equal bits %d / %d value rows", file, equal, values)
}

func TestFixtureAgreement(t *testing.T) {
	t.Run("f64", func(t *testing.T) { agreement[float64](t, "values.tsv", 0, 0x1p-52) })
	t.Run("f32", func(t *testing.T) { agreement[float32](t, "values_f32.tsv", 2, 0x1p-23) })
}

func TestConcurrentCalls(t *testing.T) {
	for i := range 8 {
		t.Run(string(rune('a'+i)), func(t *testing.T) {
			t.Parallel()
			a := []float64{float64(i + 1), 2, 3}
			a[i%3] *= float64(3 - i)
			g, ge := mie.SizeParameter(a[0], a[1], a[2])
			c, ce := SizeParameter(a[0], a[1], a[2])
			sameError(t, ge, ce, errorKind(ge))
			if g != c {
				t.Errorf("worker %d: %g / %g", i, g, c)
			}
		})
	}
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	table := readTable(b, "values.tsv")
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			return []float64{number(b, row[table.Col("a1")]), number(b, row[table.Col("a2")]), number(b, row[table.Col("a3")])}
		}
	}
	b.Fatal("no good fixture row")
	return nil
}

func benchmark(b *testing.B, name string, f any) {
	a := benchmarkArgs(b, name)
	b.ResetTimer()
	switch f := f.(type) {
	case func(float64) (int, error):
		for range b.N {
			_, _ = f(a[0])
		}
	case func(float64, float64, float64) (float64, error):
		for range b.N {
			_, _ = f(a[0], a[1], a[2])
		}
	}
}

func BenchmarkSizeParameterGo(b *testing.B) {
	benchmark(b, "size_parameter", mie.SizeParameter[float64])
}
func BenchmarkSizeParameterCgo(b *testing.B) { benchmark(b, "size_parameter", SizeParameter) }
func BenchmarkTermsGo(b *testing.B)          { benchmark(b, "terms", mie.Terms[float64]) }
func BenchmarkTermsCgo(b *testing.B)         { benchmark(b, "terms", Terms) }

// TestFreshAgreement checks ten oracle tuples through pure Go and the C ABI.
func TestFreshAgreement(t *testing.T) {
	data, err := os.ReadFile("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "f64\tq_ext\t") {
			continue
		}
		fields := strings.Split(line, "\t")
		x := number(t, fields[2])
		index := mie.NewComplex(number(t, fields[3]), number(t, fields[4]))
		n, err := mie.WorkLen(x)
		if err != nil {
			t.Fatal(err)
		}
		work := make([]mie.Complex[float64], n)
		g, ge := mie.QExt(x, index, work)
		c, ce := QExt(x, index, work)
		if ge != nil || ce != nil {
			t.Fatalf("%v / %v", ge, ce)
		}
		bound := number(t, fields[13]) * 0x1p-52 * number(t, fields[12])
		oracle := number(t, fields[9])
		ulp := math.Nextafter(c, math.Inf(1)) - c
		if math.Abs(g-oracle) > bound || math.Abs(c-oracle) > bound || math.Abs(g-c) > 4*ulp {
			t.Fatalf("Go %g C %g oracle %g bound %g", g, c, oracle, bound)
		}
		count++
		if count == 10 {
			break
		}
	}
	if count != 10 {
		t.Fatalf("got %d tuples", count)
	}
}

// TestUnknownOperation checks the real dispatch default and documented status text.
func TestUnknownOperation(t *testing.T) {
	for _, op := range []int{-1, 999} {
		_, _, err := call(op, 1.0, mie.ComplexReal(1.5), 0.0, nil, nil)
		if err == nil || !strings.Contains(err.Error(), "unknown_error (status 5)") {
			t.Fatalf("op %d: %v", op, err)
		}
	}
}

// TestPureGoExtensionSurface compiles the 21 extensions alongside the 23 replayed APIs.
func TestPureGoExtensionSurface(t *testing.T) {
	extensions := []any{
		mie.InternalCoefficients[float64], mie.ForwardAmplitude[float64],
		mie.BackAmplitude[float64], mie.QExtOpticalTheorem[float64],
		mie.LidarRatio[float64], mie.SingleScatteringAlbedo[float64],
		mie.MeanQExt[float64], mie.MeanQSca[float64], mie.MeanQAbs[float64],
		mie.AnomalousDiffractionQExt[float64], mie.AnomalousDiffractionQAbs[float64],
		mie.RayleighQBack[float64], mie.RayleighQExtSecondOrder[float64],
		mie.HenyeyGreensteinPhase[float64], mie.HenyeyGreensteinSample[float64],
		mie.RayleighPhase[float64], mie.RayleighPhaseSample[float64],
		mie.RadiusFromSizeParameter[float64], mie.WavelengthFromSizeParameter[float64],
		mie.EfficiencyFromCrossSection[float64], mie.MassExtinctionCoefficient[float64],
		mie.InternalCoefficients[float32], mie.ForwardAmplitude[float32],
		mie.BackAmplitude[float32], mie.QExtOpticalTheorem[float32],
		mie.LidarRatio[float32], mie.SingleScatteringAlbedo[float32],
		mie.MeanQExt[float32], mie.MeanQSca[float32], mie.MeanQAbs[float32],
		mie.AnomalousDiffractionQExt[float32], mie.AnomalousDiffractionQAbs[float32],
		mie.RayleighQBack[float32], mie.RayleighQExtSecondOrder[float32],
		mie.HenyeyGreensteinPhase[float32], mie.HenyeyGreensteinSample[float32],
		mie.RayleighPhase[float32], mie.RayleighPhaseSample[float32],
		mie.RadiusFromSizeParameter[float32], mie.WavelengthFromSizeParameter[float32],
		mie.EfficiencyFromCrossSection[float32], mie.MassExtinctionCoefficient[float32],
	}
	if len(calls)+len(extensions)/2 != 44 {
		t.Fatal("incomplete historical surface")
	}
	for _, function := range extensions {
		if reflect.ValueOf(function).Kind() != reflect.Func {
			t.Fatal("expected function")
		}
	}
}
