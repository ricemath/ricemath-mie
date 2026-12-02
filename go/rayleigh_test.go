package mie

import (
	"io"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func rayleighFunctions[T Float]() map[string]func(T, Complex[T]) (T, error) {
	return map[string]func(T, Complex[T]) (T, error){
		"rayleigh_q_sca": RayleighQSca[T], "rayleigh_q_abs": RayleighQAbs[T], "rayleigh_q_ext": RayleighQExt[T],
		"rayleigh_q_back": RayleighQBack[T], "rayleigh_q_ext_second_order": RayleighQExtSecondOrder[T],
	}
}

func replayRayleigh[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func([]T) (Complex[T], error){}
	for name, f := range rayleighFunctions[T]() {
		functions[name] = func(a []T) (Complex[T], error) { y, e := f(a[0], NewComplex(a[1], a[2])); return re(y), e }
	}
	for _, name := range []string{"rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext"} {
		f := functions[name]
		r := replay(t, name, func(a []T, _ int, _ string) (Complex[T], error) { return f(a) })
		checkObservable(t, r.Rows == 80 && r.ErrorRows == 10, name, r)
	}
	file := "rayleigh_more.tsv"
	if is32[T]() {
		file = "rayleigh_more_f32.tsv"
	}
	replayMore(t, file, 120, functions, false)
}

func TestRayleighQScaRayleighQAbsRayleighQExtRayleighQBackRayleighQExtSecondOrderReplay(t *testing.T) {
	replayRayleigh[float64](t)
	replayRayleigh[float32](t)
}

func rayleighProperties[T Float](t *testing.T) {
	t.Helper()
	for _, index := range []T{1.33, 1.5, 4, 0.75} {
		checkObservable(t, must(RayleighQAbs(T(0.01), re(index))) == 0, index)
	}
	index := NewComplex(T(1.5), T(0.01))
	x := T(0.001)
	back := must(RayleighQBack(x, index))
	sca := must(RayleighQSca(x, index))
	checkObservable(t, replayClose(back, T(1.5)*sca, 8), back, sca)
	checkObservable(t, must(RayleighQSca(2*x, index)) == 16*sca, "x^4 scattering")
	absorption := must(RayleighQAbs(x, index))
	checkObservable(t, must(RayleighQAbs(2*x, index)) == 2*absorption, "linear absorption")
	checkObservable(t, must(RayleighQExt(x, index)) == sca+absorption, "extinction sum")
	for name, f := range rayleighFunctions[T]() {
		for _, size := range []T{20, 20000, 1e-10, 0.01} {
			checkObservable(t, isFinite(must(f(size, index))), name, size)
		}
		for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(bad, re(T(0)))
			checkObservable(t, errorMatches(err, "InvalidInput:x"), name, bad, err)
		}
		for _, bad := range []Complex[T]{re(T(0)), re(T(-1)), NewComplex(T(1), T(-1)), re(T(1001)), re(T(math.NaN()))} {
			_, err := f(T(1), bad)
			checkObservable(t, errorMatches(err, "InvalidInput:m"), name, bad, err)
		}
		big := fromF64[T](math.MaxFloat64)
		if is32[T]() {
			big = fromF64[T](math.MaxFloat32)
		}
		_, err := f(big, index)
		checkObservable(t, errorMatches(err, "NoValue"), name, err)
	}
}

func TestRayleighQAbsRealIndexRayleighQBackSmallSphereLimitAndInputs(t *testing.T) {
	rayleighProperties[float64](t)
	rayleighProperties[float32](t)
}

func TestRayleighQScaRayleighQExtSmallSphereMatchesMieSeries(t *testing.T) {
	x := 1e-4
	for _, index := range []Complex[float64]{NewComplex(1.5, 0.0), NewComplex(1.5, 0.01), NewComplex(0.2, 3.0)} {
		n := must(Terms(x))
		a, b := make([]Complex[float64], n), make([]Complex[float64], n)
		checkObservable(t, must(Coefficients(x, index, a, b)) == n, n)
		sca, ext := 0.0, 0.0
		for i := range a {
			weight := float64(2*(i+1) + 1)
			sca += weight * (a[i].NormSqr() + b[i].NormSqr())
			ext += weight * a[i].Add(b[i]).Re
		}
		sca *= 2 / (x * x)
		ext *= 2 / (x * x)
		checkObservable(t, math.Abs(must(RayleighQSca(x, index))-sca) <= 1e-6*math.Abs(sca), index, sca)
		if index.Im > 0 {
			checkObservable(t, math.Abs(must(RayleighQExt(x, index))-ext) <= 1e-6*math.Abs(ext), index, ext)
		}
	}
}

func TestRayleighQExtSecondOrderImprovesAbsorbingExtinction(t *testing.T) {
	x, index := 0.05, NewComplex(1.5, 0.01)
	n := must(Terms(x))
	a, b := make([]Complex[float64], n), make([]Complex[float64], n)
	checkObservable(t, must(Coefficients(x, index, a, b)) == n, n)
	ext := 0.0
	for i := range a {
		ext += float64(2*(i+1)+1) * a[i].Add(b[i]).Re
	}
	ext *= 2 / (x * x)
	first, second := must(RayleighQExt(x, index)), must(RayleighQExtSecondOrder(x, index))
	checkObservable(t, math.Abs(second-ext) < math.Abs(first-ext), first, second, ext)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"forward_amplitude":              ForwardAmplitude[float64],
		"back_amplitude":                 BackAmplitude[float64],
		"q_ext_optical_theorem":          QExtOpticalTheorem[float64],
		"amplitude_s1":                   AmplitudeS1[float64],
		"amplitude_s2":                   AmplitudeS2[float64],
		"asymmetry":                      Asymmetry[float64],
		"q_pr":                           QPr[float64],
		"q_back":                         QBack[float64],
		"lidar_ratio":                    LidarRatio[float64],
		"terms":                          Terms[float64],
		"work_len":                       WorkLen[float64],
		"coefficients":                   Coefficients[float64],
		"internal_coefficients":          InternalCoefficients[float64],
		"q_ext":                          QExt[float64],
		"q_sca":                          QSca[float64],
		"q_abs":                          QAbs[float64],
		"single_scattering_albedo":       SingleScatteringAlbedo[float64],
		"mean_q_ext":                     MeanQExt[float64],
		"mean_q_sca":                     MeanQSca[float64],
		"mean_q_abs":                     MeanQAbs[float64],
		"anomalous_diffraction_q_ext":    AnomalousDiffractionQExt[float64],
		"anomalous_diffraction_q_abs":    AnomalousDiffractionQAbs[float64],
		"mueller_s11":                    MuellerS11[float64],
		"mueller_s12":                    MuellerS12[float64],
		"mueller_s33":                    MuellerS33[float64],
		"mueller_s34":                    MuellerS34[float64],
		"phase_function":                 PhaseFunction[float64],
		"linear_polarization":            LinearPolarization[float64],
		"henyey_greenstein_phase":        HenyeyGreensteinPhase[float64],
		"henyey_greenstein_sample":       HenyeyGreensteinSample[float64],
		"rayleigh_phase":                 RayleighPhase[float64],
		"rayleigh_phase_sample":          RayleighPhaseSample[float64],
		"size_parameter":                 SizeParameter[float64],
		"relative_index":                 RelativeIndex[float64],
		"cross_section":                  CrossSection[float64],
		"radius_from_size_parameter":     RadiusFromSizeParameter[float64],
		"wavelength_from_size_parameter": WavelengthFromSizeParameter[float64],
		"efficiency_from_cross_section":  EfficiencyFromCrossSection[float64],
		"mass_extinction_coefficient":    MassExtinctionCoefficient[float64],
		"rayleigh_q_sca":                 RayleighQSca[float64],
		"rayleigh_q_abs":                 RayleighQAbs[float64],
		"rayleigh_q_ext":                 RayleighQExt[float64],
		"rayleigh_q_back":                RayleighQBack[float64],
		"rayleigh_q_ext_second_order":    RayleighQExtSecondOrder[float64],
	}
	root := must(os.OpenRoot("../src"))
	defer func() { _ = root.Close() }()
	rust := map[string]bool{}
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, file := range []string{"amplitude", "asymmetry", "backscatter", "coefficients", "efficiency", "mueller", "phase", "physical", "rayleigh"} {
		source := must(root.Open(file + ".rs"))
		content := string(must(io.ReadAll(source)))
		if err := source.Close(); err != nil {
			t.Fatal(err)
		}
		content = strings.Split(content, "#[cfg(test)]")[0]
		for _, match := range declaration.FindAllStringSubmatch(content, -1) {
			name := match[1]
			if rust[name] {
				t.Errorf("duplicate Rust function %s", name)
			}
			rust[name] = true
			if f, ok := ports[name]; !ok || f == nil {
				t.Errorf("Rust function %s has no Go function", name)
			}
		}
	}
	checkObservable(t, len(rust) == 44 && len(ports) == 44, len(rust), len(ports))
	for name := range ports {
		if !rust[name] {
			t.Errorf("Go mapping %s has no Rust function", name)
		}
	}
}
