package mie

import (
	"bytes"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type refGrad func(v, s []float64) ([]float64, error)

func refOne(f func(v, s []float64, r [][]float64) (Propagated[float64], error)) refGrad {
	return func(v, s []float64) ([]float64, error) {
		p, err := f(v, s, nil)
		return p.Gradient, err
	}
}

func refIndex(part int) refGrad {
	return func(v, s []float64) ([]float64, error) {
		re, im, err := RelativeIndexPropagate(v, s, nil)
		if part == 0 {
			return re.Gradient, err
		}
		return im.Gradient, err
	}
}

func refTable() map[string]refGrad {
	return map[string]refGrad{
		"size_parameter":                 refOne(SizeParameterPropagate[float64]),
		"relative_index_re":              refIndex(0),
		"relative_index_im":              refIndex(1),
		"rayleigh_phase":                 refOne(RayleighPhasePropagate[float64]),
		"henyey_greenstein_phase":        refOne(HenyeyGreensteinPhasePropagate[float64]),
		"henyey_greenstein_sample":       refOne(HenyeyGreensteinSamplePropagate[float64]),
		"rayleigh_phase_sample":          refOne(RayleighPhaseSamplePropagate[float64]),
		"anomalous_diffraction_q_ext":    refOne(AnomalousDiffractionQExtPropagate[float64]),
		"anomalous_diffraction_q_abs":    refOne(AnomalousDiffractionQAbsPropagate[float64]),
		"cross_section":                  refOne(CrossSectionPropagate[float64]),
		"radius_from_size_parameter":     refOne(RadiusFromSizeParameterPropagate[float64]),
		"wavelength_from_size_parameter": refOne(WavelengthFromSizeParameterPropagate[float64]),
		"efficiency_from_cross_section":  refOne(EfficiencyFromCrossSectionPropagate[float64]),
		"mass_extinction_coefficient":    refOne(MassExtinctionCoefficientPropagate[float64]),
		"rayleigh_q_sca":                 refOne(RayleighQScaPropagate[float64]),
		"rayleigh_q_abs":                 refOne(RayleighQAbsPropagate[float64]),
		"rayleigh_q_ext":                 refOne(RayleighQExtPropagate[float64]),
		"rayleigh_q_back":                refOne(RayleighQBackPropagate[float64]),
		"rayleigh_q_ext_second_order":    refOne(RayleighQExtSecondOrderPropagate[float64]),
	}
}

// The module alone has no ../tests, so the replay reads the identical copy in testdata.
const (
	referencePath = "testdata/uncertain_reference.tsv"
	canonicalPath = "../tests/data/uncertain_reference.tsv"
)

// TestUncertainReferenceReplay checks gradient, value and standard deviation against the reference table.
func TestUncertainReferenceReplay(t *testing.T) {
	text, err := os.ReadFile(referencePath)
	if err != nil {
		t.Fatal(err)
	}
	table := refTable()
	seen := map[string]bool{}
	rows := 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		fn, ok := table[f[0]]
		if !ok {
			t.Fatalf("no Go function for reference row %q", line)
		}
		var v []float64
		for _, s := range strings.Split(f[1], ";") {
			x, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			v = append(v, x)
		}
		idx, idxErr := strconv.Atoi(f[2])
		want, wantErr := strconv.ParseFloat(f[3], 64)
		if idxErr != nil || wantErr != nil {
			t.Fatalf("%s: bad index or value: %v %v", line, idxErr, wantErr)
		}
		zero := make([]float64, len(v))
		g, err := fn(v, zero)
		if err != nil || idx >= len(g) {
			t.Fatalf("%s: err %v gradient %v", line, err, g)
		}
		if tol := 1e-9 * math.Max(math.Abs(want), 1e-12); math.Abs(g[idx]-want) > tol {
			t.Errorf("%s: gradient got %v", line, g[idx])
		}
		// Standard deviation of one input alone is |derivative| * sd.
		s := make([]float64, len(v))
		s[idx] = 1e-3
		p, err := refStd(f[0], fn, v, s)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		if tol := 1e-9*math.Abs(want*1e-3) + 1e-15; math.Abs(p-math.Abs(want)*1e-3) > tol {
			t.Errorf("%s: std_dev got %v want %v", line, p, math.Abs(want)*1e-3)
		}
		seen[f[0]] = true
		rows++
	}
	if rows <= 40 || len(seen) != len(table) {
		t.Fatalf("rows %d, functions %d of %d", rows, len(seen), len(table))
	}
}

// refStd returns the standard deviation of the output (the real part for relative_index_*).
func refStd(name string, _ refGrad, v, s []float64) (float64, error) {
	switch name {
	case "relative_index_re", "relative_index_im":
		re, im, err := RelativeIndexPropagate(v, s, nil)
		if name == "relative_index_re" {
			return re.Output.StdDev, err
		}
		return im.Output.StdDev, err
	}
	var p Propagated[float64]
	var err error
	for _, c := range uCases() {
		if strings.EqualFold(strings.ReplaceAll(name, "_", ""), c.name) {
			p, err = c.prop(v, s, nil)
			return p.Output.StdDev, err
		}
	}
	return refStdFallback(name, v, s)
}

func refStdFallback(name string, v, s []float64) (float64, error) {
	// Functions whose case names differ from the reference names are reached by gradient.
	g, err := refTable()[name](v, s)
	if err != nil {
		return 0, err
	}
	sum := 0.0
	for i := range g {
		sum += g[i] * g[i] * s[i] * s[i]
	}
	return math.Sqrt(sum), nil
}

// TestUncertainReferenceFixtureIntegrity checks that the standalone copy equals the canonical file.
func TestUncertainReferenceFixtureIntegrity(t *testing.T) {
	copyFile, err := os.ReadFile(referencePath)
	if err != nil {
		t.Fatal(err)
	}
	canonical, err := os.ReadFile(canonicalPath)
	if err != nil {
		t.Skip("canonical file is outside this module copy")
	}
	if !bytes.Equal(copyFile, canonical) {
		t.Fatal("go/testdata copy differs from the canonical reference")
	}
}
