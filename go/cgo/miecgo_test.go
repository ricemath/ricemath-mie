//go:build cgo

package miecgo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	mie "github.com/ricemath/ricemath-mie-rust/go"
	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

type (
	replayCall[T mie.Float] func([]T, int, string) (mie.Complex[T], error)
	pair[T mie.Float]       struct{ goCall, cCall replayCall[T] }
)

func realValue[T mie.Float](v T, err error) (mie.Complex[T], error) { return mie.ComplexReal(v), err }

func countCall[T mie.Float](f func(T) (int, error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) { n, e := f(a[0]); return realValue(T(n), e) }
}

func twoCall[T mie.Float](f func(T, T) (T, error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) { return realValue(f(a[0], a[1])) }
}

func threeCall[T mie.Float](f func(T, T, T) (T, error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) { return realValue(f(a[0], a[1], a[2])) }
}

func relativeCall[T mie.Float](f func(mie.Complex[T], T) (mie.Complex[T], error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) { return f(mie.NewComplex(a[0], a[1]), a[2]) }
}

func rayleighCall[T mie.Float](f func(T, mie.Complex[T]) (T, error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) {
		return realValue(f(a[0], mie.NewComplex(a[1], a[2])))
	}
}

func scratch[T mie.Float](x T) []mie.Complex[T] {
	n, _ := mie.WorkLen(x)
	return make([]mie.Complex[T], n)
}

func seriesCall[T mie.Float](f func(T, mie.Complex[T], []mie.Complex[T]) (T, error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) {
		return realValue(f(a[0], mie.NewComplex(a[1], a[2]), scratch(a[0])))
	}
}

func angularCall[T mie.Float](f func(T, mie.Complex[T], T, []mie.Complex[T]) (T, error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) {
		return realValue(f(a[0], mie.NewComplex(a[1], a[2]), a[3], scratch(a[0])))
	}
}

func amplitudeCall[T mie.Float](f func(T, mie.Complex[T], T, []mie.Complex[T]) (mie.Complex[T], error)) replayCall[T] {
	return func(a []T, _ int, _ string) (mie.Complex[T], error) {
		return f(a[0], mie.NewComplex(a[1], a[2]), a[3], scratch(a[0]))
	}
}

func coefficientCall[T mie.Float](f func(T, mie.Complex[T], []mie.Complex[T], []mie.Complex[T]) (int, error)) replayCall[T] {
	return func(a []T, n int, part string) (mie.Complex[T], error) {
		count, _ := mie.Terms(a[0])
		p, q := make([]mie.Complex[T], count), make([]mie.Complex[T], count)
		_, err := f(a[0], mie.NewComplex(a[1], a[2]), p, q)
		if err != nil {
			return mie.Complex[T]{}, err
		}
		if part == "b" {
			p = q
		}
		return p[n-1], nil
	}
}

func pairs() map[string]pair[float64] {
	return map[string]pair[float64]{
		"terms":               {countCall(mie.Terms[float64]), countCall(Terms)},
		"work_len":            {countCall(mie.WorkLen[float64]), countCall(WorkLen)},
		"coefficients":        {coefficientCall(mie.Coefficients[float64]), coefficientCall(Coefficients)},
		"size_parameter":      {threeCall(mie.SizeParameter[float64]), threeCall(SizeParameter)},
		"relative_index":      {relativeCall(mie.RelativeIndex[float64]), relativeCall(RelativeIndex)},
		"cross_section":       {twoCall(mie.CrossSection[float64]), twoCall(CrossSection)},
		"rayleigh_q_sca":      {rayleighCall(mie.RayleighQSca[float64]), rayleighCall(RayleighQSca)},
		"rayleigh_q_abs":      {rayleighCall(mie.RayleighQAbs[float64]), rayleighCall(RayleighQAbs)},
		"rayleigh_q_ext":      {rayleighCall(mie.RayleighQExt[float64]), rayleighCall(RayleighQExt)},
		"q_ext":               {seriesCall(mie.QExt[float64]), seriesCall(QExt)},
		"q_sca":               {seriesCall(mie.QSca[float64]), seriesCall(QSca)},
		"q_abs":               {seriesCall(mie.QAbs[float64]), seriesCall(QAbs)},
		"asymmetry":           {seriesCall(mie.Asymmetry[float64]), seriesCall(Asymmetry)},
		"q_pr":                {seriesCall(mie.QPr[float64]), seriesCall(QPr)},
		"q_back":              {seriesCall(mie.QBack[float64]), seriesCall(QBack)},
		"amplitude_s1":        {amplitudeCall(mie.AmplitudeS1[float64]), amplitudeCall(AmplitudeS1)},
		"amplitude_s2":        {amplitudeCall(mie.AmplitudeS2[float64]), amplitudeCall(AmplitudeS2)},
		"mueller_s11":         {angularCall(mie.MuellerS11[float64]), angularCall(MuellerS11)},
		"mueller_s12":         {angularCall(mie.MuellerS12[float64]), angularCall(MuellerS12)},
		"mueller_s33":         {angularCall(mie.MuellerS33[float64]), angularCall(MuellerS33)},
		"mueller_s34":         {angularCall(mie.MuellerS34[float64]), angularCall(MuellerS34)},
		"phase_function":      {angularCall(mie.PhaseFunction[float64]), angularCall(PhaseFunction)},
		"linear_polarization": {angularCall(mie.LinearPolarization[float64]), angularCall(LinearPolarization)},
	}
}

func pairsF32() map[string]pair[float32] {
	return map[string]pair[float32]{
		"terms":               {countCall(mie.Terms[float32]), countCall(TermsF32)},
		"work_len":            {countCall(mie.WorkLen[float32]), countCall(WorkLenF32)},
		"coefficients":        {coefficientCall(mie.Coefficients[float32]), coefficientCall(CoefficientsF32)},
		"size_parameter":      {threeCall(mie.SizeParameter[float32]), threeCall(SizeParameterF32)},
		"relative_index":      {relativeCall(mie.RelativeIndex[float32]), relativeCall(RelativeIndexF32)},
		"cross_section":       {twoCall(mie.CrossSection[float32]), twoCall(CrossSectionF32)},
		"rayleigh_q_sca":      {rayleighCall(mie.RayleighQSca[float32]), rayleighCall(RayleighQScaF32)},
		"rayleigh_q_abs":      {rayleighCall(mie.RayleighQAbs[float32]), rayleighCall(RayleighQAbsF32)},
		"rayleigh_q_ext":      {rayleighCall(mie.RayleighQExt[float32]), rayleighCall(RayleighQExtF32)},
		"q_ext":               {seriesCall(mie.QExt[float32]), seriesCall(QExtF32)},
		"q_sca":               {seriesCall(mie.QSca[float32]), seriesCall(QScaF32)},
		"q_abs":               {seriesCall(mie.QAbs[float32]), seriesCall(QAbsF32)},
		"asymmetry":           {seriesCall(mie.Asymmetry[float32]), seriesCall(AsymmetryF32)},
		"q_pr":                {seriesCall(mie.QPr[float32]), seriesCall(QPrF32)},
		"q_back":              {seriesCall(mie.QBack[float32]), seriesCall(QBackF32)},
		"amplitude_s1":        {amplitudeCall(mie.AmplitudeS1[float32]), amplitudeCall(AmplitudeS1F32)},
		"amplitude_s2":        {amplitudeCall(mie.AmplitudeS2[float32]), amplitudeCall(AmplitudeS2F32)},
		"mueller_s11":         {angularCall(mie.MuellerS11[float32]), angularCall(MuellerS11F32)},
		"mueller_s12":         {angularCall(mie.MuellerS12[float32]), angularCall(MuellerS12F32)},
		"mueller_s33":         {angularCall(mie.MuellerS33[float32]), angularCall(MuellerS33F32)},
		"mueller_s34":         {angularCall(mie.MuellerS34[float32]), angularCall(MuellerS34F32)},
		"phase_function":      {angularCall(mie.PhaseFunction[float32]), angularCall(PhaseFunctionF32)},
		"linear_polarization": {angularCall(mie.LinearPolarization[float32]), angularCall(LinearPolarizationF32)},
	}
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

func agreement[T mie.Float](t *testing.T, file string, calls map[string]pair[T], eps float64) {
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
			g, ge := f.goCall(a, int(number(t, field("n"))), field("part"))
			c, ce := f.cCall(a, int(number(t, field("n"))), field("part"))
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
	t.Run("f64", func(t *testing.T) { agreement(t, "values.tsv", pairs(), 0x1p-52) })
	t.Run("f32", func(t *testing.T) { agreement(t, "values_f32.tsv", pairsF32(), 0x1p-23) })
}

func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range 32 {
				x := float64(i + 1)
				if j%2 == 0 {
					x = -x
				}
				g, ge := mie.Terms(x)
				c, ce := Terms(x)
				want := "-"
				if x < 0 {
					want = "InvalidInput:x"
				}
				sameError(t, ge, ce, want)
				if g != c {
					t.Errorf("worker %d: terms %d / %d", i, g, c)
				}
				a := []float64{1, 1, 1}
				slot := i % 3
				a[slot] = -float64(j + 1)
				_, ge = mie.SizeParameter(a[0], a[1], a[2])
				_, ce = SizeParameter(a[0], a[1], a[2])
				sameError(t, ge, ce, "InvalidInput:"+[]string{"radius", "wavelength", "n_medium"}[slot])
				m := mie.NewComplex(1.5, float64(i)/100)
				_, ge = mie.QExt(1, m, scratch(1.0))
				_, ce = QExt(1, m, scratch(1.0))
				sameError(t, ge, ce, "-")
			}
		}()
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

func benchSize(b *testing.B, f func(float64, float64, float64) (float64, error)) {
	a := benchmarkArgs(b, "size_parameter")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0], a[1], a[2]); err != nil {
			b.Fatal(err)
		}
	}
}

func benchTerms(b *testing.B, f func(float64) (int, error)) {
	a := benchmarkArgs(b, "terms")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0]); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkSizeParameterGo(b *testing.B)  { benchSize(b, mie.SizeParameter[float64]) }
func BenchmarkSizeParameterCgo(b *testing.B) { benchSize(b, SizeParameter) }
func BenchmarkTermsGo(b *testing.B)          { benchTerms(b, mie.Terms[float64]) }
func BenchmarkTermsCgo(b *testing.B)         { benchTerms(b, Terms) }

func TestBoundaryErrors(t *testing.T) {
	m := mie.NewComplex(1.5, 0.0)
	_, g := mie.QExt(1, m, nil)
	_, c := QExt(1, m, nil)
	sameError(t, g, c, "InvalidInput:work")
	_, g = mie.Coefficients(1, m, nil, nil)
	_, c = Coefficients(1, m, nil, nil)
	sameError(t, g, c, "InvalidInput:a")
	m32 := mie.NewComplex(float32(1.5), float32(0))
	_, g = mie.QExt(float32(1), m32, nil)
	_, c = QExtF32(1, m32, nil)
	sameError(t, g, c, "InvalidInput:work")
	_, g = mie.Coefficients(float32(1), m32, nil, nil)
	_, c = CoefficientsF32(1, m32, nil, nil)
	sameError(t, g, c, "InvalidInput:a")
	_, g = mie.SizeParameter(math.MaxFloat64, 1, 1)
	_, c = SizeParameter(math.MaxFloat64, 1, 1)
	sameError(t, g, c, "NoValue")
	_, g = mie.SizeParameter(float32(math.MaxFloat32), float32(1), float32(1))
	_, c = SizeParameterF32(math.MaxFloat32, 1, 1)
	sameError(t, g, c, "NoValue")
}
