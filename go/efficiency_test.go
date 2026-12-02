package mie

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func replayEfficiencies[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name string
		f    func(T, Complex[T], []Complex[T]) (T, error)
		rows int
	}{
		{"q_ext", QExt[T], 126}, {"q_sca", QSca[T], 126}, {"q_abs", QAbs[T], 126},
	} {
		if is32[T]() && tc.name == "q_abs" {
			tc.rows = 103
		}
		r := replay(t, tc.name, func(a []T, _ int, _ string) (Complex[T], error) {
			y, err := tc.f(a[0], m(a), work(a[0]))
			return re(y), err
		})
		if r.Rows != tc.rows || r.ErrorRows != 12 {
			t.Fatalf("%s: %+v", tc.name, r)
		}
	}
}

// Given the generated efficiency tables, when each precision replays, then all O/X rows and input errors match.
func TestQExtQScaQAbsReplay(t *testing.T) {
	t.Run("f64", replayEfficiencies[float64])
	t.Run("f32", replayEfficiencies[float32])
}

func efficiencyData[T Float](t *testing.T, family string, count int) {
	t.Helper()
	name := family + ".tsv"
	if is32[T]() {
		name = family + "_f32.tsv"
	}
	table := must(fixture.Read("../tests/data/" + name))
	r := report{}
	for _, row := range append([][]string{table.Columns}, table.Rows...) {
		r.Rows++
		var y T
		var err error
		var oi, xi, si, ki, ei int
		if family == "anomalous_diffraction" {
			x, index := T(num(row[1])), NewComplex(T(num(row[2])), T(num(row[3])))
			if row[0] == "anomalous_diffraction_q_ext" {
				y, err = AnomalousDiffractionQExt(x, index)
			} else {
				y, err = AnomalousDiffractionQAbs(x, index)
			}
			oi, xi, si, ki, ei = 4, 5, 6, 7, 8
		} else {
			xs, ws := efficiencyList[T](row[1]), efficiencyList[T](row[2])
			index := NewComplex(T(num(row[3])), T(num(row[4])))
			buf := make([]Complex[T], int(num(row[5])))
			switch row[0] {
			case "single_scattering_albedo":
				y, err = SingleScatteringAlbedo(xs[0], index, buf)
			case "mean_q_ext":
				y, err = MeanQExt(xs, ws, index, buf)
			case "mean_q_sca":
				y, err = MeanQSca(xs, ws, index, buf)
			case "mean_q_abs":
				y, err = MeanQAbs(xs, ws, index, buf)
			default:
				t.Fatalf("unknown function %s", row[0])
			}
			oi, xi, si, ki, ei = 6, 7, 8, 9, 10
		}
		at := fmt.Sprint(row)
		if row[ei] != "-" {
			r.ErrorRows++
			want := row[ei]
			if want != "NoValue" {
				want = "InvalidInput:" + want
			}
			r.check(errorMatches(err, want), "%s: expected %s got %v", at, want, err)
			continue
		}
		r.check(err == nil, "%s: %v", at, err)
		if err != nil {
			continue
		}
		oracle, scale := num(row[oi]), num(row[si])
		unit := eps[T]() * scale
		r.value(re(float64(y)), re(oracle), unit, num(row[ki])*unit, at)
		if row[xi] != "-" {
			r.XRows++
			cross := num(row[xi])
			if family == "anomalous_diffraction" {
				r.check(math.Abs(float64(y)-cross) <= 0.15*math.Abs(cross), "route X: %s", at)
			} else {
				r.check(math.Abs(cross-oracle) <= 1e-6*scale, "route X: %s", at)
			}
		}
	}
	r.check(r.Rows == count, "rows %d want %d", r.Rows, count)
	finish(t, name, r.failures)
	t.Logf("%s: %+v", name, r)
}

func efficiencyList[T Float](s string) []T {
	if s == "" {
		return nil
	}
	parts := strings.Split(strings.TrimSuffix(s, ","), ",")
	out := make([]T, 0, len(parts))
	for _, p := range parts {
		out = append(out, T(num(p)))
	}
	return out
}

func TestAnomalousDiffractionQExtQAbsGeneratedRows(t *testing.T) {
	t.Run("f64", func(t *testing.T) { efficiencyData[float64](t, "anomalous_diffraction", 160) })
	t.Run("f32", func(t *testing.T) { efficiencyData[float32](t, "anomalous_diffraction", 160) })
}

func TestMeanQExtQScaQAbsSingleScatteringAlbedoGeneratedRows(t *testing.T) {
	t.Run("f64", func(t *testing.T) { efficiencyData[float64](t, "size_distribution", 138) })
	t.Run("f32", func(t *testing.T) { efficiencyData[float32](t, "size_distribution", 138) })
}

func TestQAbsRealIndexDoesNotAbsorbAndAbsorbingIndexConservesEnergy(t *testing.T) {
	r := report{}
	for _, x := range []float64{1, 10, 100} {
		for _, index := range []Complex[float64]{re(1.33), re(1.5), re(4.0), re(0.75), NewComplex(1.5, 0.01), NewComplex(0.2, 3.0)} {
			buf := work(x)
			ext, sca, a := must(QExt(x, index, buf)), must(QSca(x, index, buf)), must(QAbs(x, index, buf))
			if index.Im == 0 {
				r.check(math.Abs(a) <= 1e-12*ext, "x %g m %v abs %g", x, index, a)
			} else {
				r.check(math.Abs(ext-sca-a) <= 1e-13*ext && a > 0, "x %g m %v: %g %g %g", x, index, ext, sca, a)
			}
		}
	}
	finish(t, t.Name(), r.failures)
}

func TestQExtExtinctionParadox(t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	ext := must(QExt(1e4, re(1.33), work(1e4)))
	r.check(!(math.Abs(ext-2) > 0.01), "%v", ext)
}

func TestQScaSmallSphereScatteringLimit(t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	x, index := 1e-3, re(1.5)
	m2 := index.Mul(index)
	k := m2.Sub(re(1.0)).Div(m2.Add(re(2.0)))
	want := (8.0 / 3.0) * math.Pow(x, 4) * k.NormSqr()
	got := must(QSca(x, index, work(x)))
	r.check(!(math.Abs(got-want) > 1e-5*want), "%g want %g", got, want)
}

func invalidEfficiencies[T Float](t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	t.Helper()
	for _, f := range []func(T, Complex[T], []Complex[T]) (T, error){QExt[T], QSca[T], QAbs[T], SingleScatteringAlbedo[T]} {
		for _, tc := range []struct {
			x    T
			m    Complex[T]
			name string
		}{
			{0, NewComplex(T(-1), T(-1)), "x"},
			{1, NewComplex(T(-1), T(0)), "m"},
			{1, re(T(1.5)), "work"},
		} {
			buf := work(tc.x)
			if len(buf) > 0 {
				buf = buf[:len(buf)-1]
			}
			_, err := f(tc.x, tc.m, buf)
			var input *InvalidInputError
			r.check(!(!errors.As(err, &input) || input.Name != tc.name), "want %s got %v", tc.name, err)
		}
	}
}

// Given invalid x, m and work, when efficiencies run, then errors.As exposes the first invalid input in Rust order.
func TestQExtQScaQAbsInvalidInputsF64AndF32(t *testing.T) {
	invalidEfficiencies[float64](t)
	invalidEfficiencies[float32](t)
}

func TestQExtOpticalTheoremFromForwardAmplitudeFixtures(t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	table := must(fixture.Read("../tests/fixtures/values.tsv"))
	checked := 0
	for _, row := range table.Rows {
		field := func(col string) string { return row[table.Col(col)] }
		if field("function") != "amplitude_s1" || field("error") != "-" || opt(field("a4")) != 1 {
			continue
		}
		a := args[float64](table, row)
		x := a[0]
		ext := must(QExt(x, m(a), work(x)))
		want := 4 * num(field("o_re")) / (x * x)
		bound := 4 * num(field("k")) * eps[float64]() * num(field("scale")) / (x * x)
		r.check(!(math.Abs(ext-want) > bound), "%v: %g want %g", a, ext, want)
		checked++
	}
	r.check(!(checked == 0), "%v", "no forward amplitude fixtures")
}

func TestAnomalousDiffractionQExtQAbsRealIndexMatchesNonAbsorbingForm(t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	for _, index := range []float64{1.001, 1.05, 1.33, 1.5, 0.8} {
		for _, x := range []float64{1, 10, 77.7, 1e3, 1e4} {
			rho := 2 * x * (index - 1)
			if math.Abs(rho) < 1 {
				continue
			}
			if got := must(AnomalousDiffractionQAbs(x, re(index))); got != 0 {
				t.Fatal(got)
			}
			want := 2 - 4*math.Sin(rho)/rho + 4*(1-math.Cos(rho))/(rho*rho)
			got := must(AnomalousDiffractionQExt(x, re(index)))
			r.check(!(math.Abs(got-want) > 1e-12*math.Abs(want)), "m %g x %g: %g want %g", index, x, got, want)
		}
	}
}

func TestAnomalousDiffractionQExtQAbsLimitsAndBounds(t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	x, im := 1e-3, 0.01
	ratio := must(AnomalousDiffractionQAbs(x, NewComplex(1.5, im))) / (8 * x * im / 3)
	r.check(!(math.Abs(ratio-1) >= 1e-4), "%v", ratio)
	ext := must(AnomalousDiffractionQExt(1e4, NewComplex(1.2, 0.1)))
	r.check(!(math.Abs(ext-2) >= 1e-3), "%v", ext)
	for _, x := range []float64{0.01, 1, 30, 1e4} {
		q := must(AnomalousDiffractionQAbs(x, NewComplex(1.1, 0.05)))
		r.check(!(q < 0 || q > 1), "%v", q)
	}
}

func distributionProperties[T Float](t *testing.T) {
	r := report{}
	defer func() { finish(t, t.Name(), r.failures) }()
	t.Helper()
	xs, ws := []T{0.5, 5, 50}, []T{1, 2, 0.5}
	buf := work(T(50))
	for _, index := range []Complex[T]{NewComplex(T(1.33), T(0)), NewComplex(T(1.5), T(0.01)), NewComplex(T(0.2), T(3))} {
		for _, x := range xs {
			got, want := must(MeanQExt([]T{x}, []T{1}, index, buf)), must(QExt(x, index, buf))
			r.check(!(got != want), "single node %g want %g", got, want)
			a := must(SingleScatteringAlbedo(x, index, buf))
			r.check(!(a < 0 || a > 1 || (index.Im == 0 && abs(a-1) > 16*epsilon[T]())), "%v", a)
		}
		e, s, a := must(MeanQExt(xs, ws, index, buf)), must(MeanQSca(xs, ws, index, buf)), must(MeanQAbs(xs, ws, index, buf))
		r.check(!(abs(e-s-a) > 16*epsilon[T]()*fmax(abs(e), 1)), "conservation: %g %g %g", e, s, a)
		for _, k := range []int{-16, 1, 16} {
			scaled := make([]T, len(ws))
			for i, w := range ws {
				scaled[i] = w * T(math.Ldexp(1, k))
			}
			if got := must(MeanQExt(xs, scaled, index, buf)); got != e {
				t.Fatalf("scaled %g want %g", got, e)
			}
		}
	}
}

func TestMeanQExtQScaQAbsDistributionProperties(t *testing.T) {
	distributionProperties[float64](t)
	distributionProperties[float32](t)
}
