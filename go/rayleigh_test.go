package mie

import (
	"io"
	"math"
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

func rayleighProperties[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func([]T) (Complex[T], error){}
	for name, f := range rayleighFunctions[T]() {
		functions[name] = func(a []T) (Complex[T], error) { y, e := f(a[0], NewComplex(a[1], a[2])); return re(y), e }
	}
	replayFunctions(t, functions, map[string][2]int{"rayleigh_q_sca": {80, 10}, "rayleigh_q_abs": {80, 10}, "rayleigh_q_ext": {80, 10}}, "rayleigh_more", 120, false)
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
		sca := must(QSca(x, index, work(x)))
		ext := must(QExt(x, index, work(x)))
		checkObservable(t, math.Abs(must(RayleighQSca(x, index))-sca) <= 1e-6*math.Abs(sca), index, sca)
		if index.Im > 0 {
			checkObservable(t, math.Abs(must(RayleighQExt(x, index))-ext) <= 1e-6*math.Abs(ext), index, ext)
		}
	}
}

func TestRayleighQExtSecondOrderImprovesAbsorbingExtinction(t *testing.T) {
	x, index := 0.05, NewComplex(1.5, 0.01)
	ext := must(QExt(x, index, work(x)))
	first, second := must(RayleighQExt(x, index)), must(RayleighQExtSecondOrder(x, index))
	checkObservable(t, math.Abs(second-ext) < math.Abs(first-ext), first, second, ext)
}

// pendingGoNames lists the uncertain forms of Rust that Go does not have yet.
func pendingGoNames() []string {
	return []string{
		"mean_q_ext_u",
		"mean_q_sca_u",
		"mean_q_abs_u",
		"forward_amplitude_u",
		"back_amplitude_u",
		"q_ext_optical_theorem_u",
		"amplitude_s1_u",
		"amplitude_s2_u",
		"asymmetry_u",
		"q_pr_u",
		"q_back_u",
		"lidar_ratio_u",
		"q_ext_u",
		"q_sca_u",
		"q_abs_u",
		"single_scattering_albedo_u",
		"mueller_s11_u",
		"mueller_s12_u",
		"mueller_s33_u",
		"mueller_s34_u",
		"phase_function_u",
		"linear_polarization_u",
		"size_parameter_u", "size_parameter_propagate",
		"relative_index_u", "relative_index_propagate",
		"rayleigh_phase_u", "rayleigh_phase_propagate",
		"henyey_greenstein_phase_u", "henyey_greenstein_phase_propagate",
		"henyey_greenstein_sample_u", "henyey_greenstein_sample_propagate",
		"rayleigh_phase_sample_u", "rayleigh_phase_sample_propagate",
		"anomalous_diffraction_q_ext_u", "anomalous_diffraction_q_ext_propagate",
		"anomalous_diffraction_q_abs_u", "anomalous_diffraction_q_abs_propagate",
		"cross_section_u", "cross_section_propagate",
		"radius_from_size_parameter_u", "radius_from_size_parameter_propagate",
		"wavelength_from_size_parameter_u", "wavelength_from_size_parameter_propagate",
		"efficiency_from_cross_section_u", "efficiency_from_cross_section_propagate",
		"mass_extinction_coefficient_u", "mass_extinction_coefficient_propagate",
		"rayleigh_q_sca_u", "rayleigh_q_sca_propagate",
		"rayleigh_q_abs_u", "rayleigh_q_abs_propagate",
		"rayleigh_q_ext_u", "rayleigh_q_ext_propagate",
		"rayleigh_q_back_u", "rayleigh_q_back_propagate",
		"rayleigh_q_ext_second_order_u", "rayleigh_q_ext_second_order_propagate",
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"forward_amplitude": ForwardAmplitude[float64], "back_amplitude": BackAmplitude[float64], "q_ext_optical_theorem": QExtOpticalTheorem[float64],
		"amplitude_s1": AmplitudeS1[float64], "amplitude_s2": AmplitudeS2[float64], "asymmetry": Asymmetry[float64],
		"q_pr": QPr[float64], "q_back": QBack[float64], "lidar_ratio": LidarRatio[float64],
		"terms": Terms[float64], "work_len": WorkLen[float64], "coefficients": Coefficients[float64],
		"internal_coefficients": InternalCoefficients[float64], "q_ext": QExt[float64], "q_sca": QSca[float64],
		"q_abs": QAbs[float64], "single_scattering_albedo": SingleScatteringAlbedo[float64], "mean_q_ext": MeanQExt[float64],
		"mean_q_sca": MeanQSca[float64], "mean_q_abs": MeanQAbs[float64], "anomalous_diffraction_q_ext": AnomalousDiffractionQExt[float64],
		"anomalous_diffraction_q_abs": AnomalousDiffractionQAbs[float64], "mueller_s11": MuellerS11[float64], "mueller_s12": MuellerS12[float64],
		"mueller_s33": MuellerS33[float64], "mueller_s34": MuellerS34[float64], "phase_function": PhaseFunction[float64],
		"linear_polarization": LinearPolarization[float64], "henyey_greenstein_phase": HenyeyGreensteinPhase[float64], "henyey_greenstein_sample": HenyeyGreensteinSample[float64],
		"rayleigh_phase": RayleighPhase[float64], "rayleigh_phase_sample": RayleighPhaseSample[float64], "size_parameter": SizeParameter[float64],
		"relative_index": RelativeIndex[float64], "cross_section": CrossSection[float64], "radius_from_size_parameter": RadiusFromSizeParameter[float64],
		"wavelength_from_size_parameter": WavelengthFromSizeParameter[float64], "efficiency_from_cross_section": EfficiencyFromCrossSection[float64], "mass_extinction_coefficient": MassExtinctionCoefficient[float64],
		"rayleigh_q_sca": RayleighQSca[float64], "rayleigh_q_abs": RayleighQAbs[float64], "rayleigh_q_ext": RayleighQExt[float64],
		"rayleigh_q_back": RayleighQBack[float64], "rayleigh_q_ext_second_order": RayleighQExtSecondOrder[float64],
	}
	// pendingGo lists the uncertain forms of Rust that Go does not have yet. The Go row for uncertain
	// numbers empties it. The test fails when a Rust function is missing in Go and not in this list, and
	// when a name in this list has a Go function or is no longer in Rust.
	pendingGo := map[string]bool{}
	for _, name := range pendingGoNames() {
		pendingGo[name] = true
	}
	pendingSeen := map[string]bool{}
	root := repoDir(t, "src")
	rust := map[string]bool{}
	declaration := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, file := range []string{"amplitude", "asymmetry", "backscatter", "coefficients", "efficiency", "mueller", "phase", "physical", "rayleigh"} {
		source := must(root.Open(file + ".rs"))
		content := string(must(io.ReadAll(source)))
		checkObservable(t, source.Close() == nil, file)
		content = strings.Split(content, "#[cfg(test)]")[0]
		for _, match := range declaration.FindAllStringSubmatch(content, -1) {
			name := match[1]
			if pendingGo[name] {
				pendingSeen[name] = true
				if _, ok := ports[name]; ok {
					t.Errorf("%s is in pendingGo but has a Go function", name)
				}
				continue
			}
			rust[name] = true
			if f, ok := ports[name]; !ok || f == nil {
				t.Errorf("Rust function %s has no Go function", name)
			}
		}
	}
	for name := range pendingGo {
		if !pendingSeen[name] {
			t.Errorf("%s is in pendingGo but is no longer in Rust", name)
		}
	}
	checkObservable(t, len(rust) == 44 && len(ports) == 44, len(rust), len(ports))
}
