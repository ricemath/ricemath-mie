package mie

import (
	"errors"
	"math"
	"testing"
)

type uCase struct {
	name   string
	names  []string
	vals   []float64
	plain  func(v []float64) (float64, error)
	u      func(m []Measured[float64]) (Uncertain[float64], error)
	prop   func(v, s []float64, r [][]float64) (Propagated[float64], error)
	bad    []float64 // values that make the plain call fail
	nearAt int       // input index that gets a warning when its sd is large
}

func cx(v []float64) Complex[float64] { return NewComplex(v[1], v[2]) }

func uCases() []uCase {
	out := uCasesScale()
	out = append(out, uCasesPhase()...)
	return append(out, uCasesQ()...)
}

func uCasesScale() []uCase {
	return []uCase{
		{
			"SizeParameter",
			[]string{"radius", "wavelength", "n_medium"},
			[]float64{0.5, 0.6, 1.33},
			func(v []float64) (float64, error) { return SizeParameter(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return SizeParameterU(m[0], m[1], m[2]) },
			SizeParameterPropagate[float64],
			[]float64{-1, 0.6, 1.33},
			0,
		},
		{
			"CrossSection",
			[]string{"q", "radius"},
			[]float64{2.1, 0.5},
			func(v []float64) (float64, error) { return CrossSection(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return CrossSectionU(m[0], m[1]) },
			CrossSectionPropagate[float64],
			[]float64{-1, 0.5},
			1,
		},
		{
			"RadiusFromSizeParameter",
			[]string{"x", "wavelength", "n_medium"},
			[]float64{2.5, 0.6, 1.33},
			func(v []float64) (float64, error) { return RadiusFromSizeParameter(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return RadiusFromSizeParameterU(m[0], m[1], m[2])
			},
			RadiusFromSizeParameterPropagate[float64],
			[]float64{0, 0.6, 1.33},
			0,
		},
		{
			"WavelengthFromSizeParameter",
			[]string{"x", "radius", "n_medium"},
			[]float64{2.5, 0.6, 1.33},
			func(v []float64) (float64, error) { return WavelengthFromSizeParameter(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return WavelengthFromSizeParameterU(m[0], m[1], m[2])
			},
			WavelengthFromSizeParameterPropagate[float64],
			[]float64{2.5, 0.6, 0},
			2,
		},
		{
			"EfficiencyFromCrossSection",
			[]string{"c", "radius"},
			[]float64{2.1, 0.5},
			func(v []float64) (float64, error) { return EfficiencyFromCrossSection(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return EfficiencyFromCrossSectionU(m[0], m[1])
			},
			EfficiencyFromCrossSectionPropagate[float64],
			[]float64{2.1, 0},
			1,
		},
		{
			"MassExtinctionCoefficient",
			[]string{"q_ext", "radius", "density"},
			[]float64{2.1, 0.5, 1.7},
			func(v []float64) (float64, error) { return MassExtinctionCoefficient(v[0], v[1], v[2]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return MassExtinctionCoefficientU(m[0], m[1], m[2])
			},
			MassExtinctionCoefficientPropagate[float64],
			[]float64{2.1, 0.5, -1},
			2,
		},
	}
}

func uCasesPhase() []uCase {
	return []uCase{
		{
			"RayleighPhase",
			[]string{"mu"},
			[]float64{0.3},
			func(v []float64) (float64, error) { return RayleighPhase(v[0]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RayleighPhaseU(m[0]) },
			RayleighPhasePropagate[float64],
			[]float64{2},
			0,
		},
		{
			"HenyeyGreensteinPhase",
			[]string{"g", "mu"},
			[]float64{0.4, -0.3},
			func(v []float64) (float64, error) { return HenyeyGreensteinPhase(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return HenyeyGreensteinPhaseU(m[0], m[1]) },
			HenyeyGreensteinPhasePropagate[float64],
			[]float64{1, 0},
			1,
		},
		{
			"HenyeyGreensteinSample",
			[]string{"g", "u"},
			[]float64{0.4, 0.3},
			func(v []float64) (float64, error) { return HenyeyGreensteinSample(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return HenyeyGreensteinSampleU(m[0], m[1]) },
			HenyeyGreensteinSamplePropagate[float64],
			[]float64{0.4, 2},
			1,
		},
		{
			"HenyeyGreensteinSampleSmallG",
			[]string{"g", "u"},
			[]float64{1e-6, 0.3},
			func(v []float64) (float64, error) { return HenyeyGreensteinSample(v[0], v[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return HenyeyGreensteinSampleU(m[0], m[1]) },
			HenyeyGreensteinSamplePropagate[float64],
			[]float64{0.4, 2},
			1,
		},
		{
			"RayleighPhaseSample",
			[]string{"u"},
			[]float64{0.3},
			func(v []float64) (float64, error) { return RayleighPhaseSample(v[0]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RayleighPhaseSampleU(m[0]) },
			RayleighPhaseSamplePropagate[float64],
			[]float64{2},
			0,
		},
	}
}

func uCasesQ() []uCase {
	xm := []string{"x", "m_re", "m_im"}
	xmv := []float64{0.3, 1.5, 0.2}
	xmBad := []float64{-1, 1.5, 0.2}
	return []uCase{
		{
			"RayleighQSca", xm, xmv,
			func(v []float64) (float64, error) { return RayleighQSca(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RayleighQScaU(m[0], m[1], m[2]) },
			RayleighQScaPropagate[float64], xmBad, 0,
		},
		{
			"RayleighQAbs", xm, xmv,
			func(v []float64) (float64, error) { return RayleighQAbs(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RayleighQAbsU(m[0], m[1], m[2]) },
			RayleighQAbsPropagate[float64], xmBad, 0,
		},
		{
			"RayleighQExt", xm, xmv,
			func(v []float64) (float64, error) { return RayleighQExt(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RayleighQExtU(m[0], m[1], m[2]) },
			RayleighQExtPropagate[float64], xmBad, 0,
		},
		{
			"RayleighQBack", xm, xmv,
			func(v []float64) (float64, error) { return RayleighQBack(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return RayleighQBackU(m[0], m[1], m[2]) },
			RayleighQBackPropagate[float64], xmBad, 0,
		},
		{
			"RayleighQExtSecondOrder", xm, xmv,
			func(v []float64) (float64, error) { return RayleighQExtSecondOrder(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return RayleighQExtSecondOrderU(m[0], m[1], m[2])
			},
			RayleighQExtSecondOrderPropagate[float64], xmBad, 0,
		},
		{
			"AnomalousDiffractionQExt", xm,
			[]float64{12, 1.05, 0.02},
			func(v []float64) (float64, error) { return AnomalousDiffractionQExt(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return AnomalousDiffractionQExtU(m[0], m[1], m[2])
			},
			AnomalousDiffractionQExtPropagate[float64], xmBad, 0,
		},
		{
			"AnomalousDiffractionQAbs", xm,
			[]float64{12, 1.05, 0.02},
			func(v []float64) (float64, error) { return AnomalousDiffractionQAbs(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return AnomalousDiffractionQAbsU(m[0], m[1], m[2])
			},
			AnomalousDiffractionQAbsPropagate[float64], xmBad, 0,
		},
		{
			"AnomalousDiffractionQExtSeries", xm,
			[]float64{0.4, 1.05, 0.02},
			func(v []float64) (float64, error) { return AnomalousDiffractionQExt(v[0], cx(v)) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return AnomalousDiffractionQExtU(m[0], m[1], m[2])
			},
			AnomalousDiffractionQExtPropagate[float64], xmBad, 0,
		},
	}
}

func zeros(n int) []float64 { return make([]float64, n) }

func TestUBitsAndExactZero(t *testing.T) {
	for _, c := range uCases() {
		want, err := c.plain(c.vals)
		if err != nil {
			t.Fatalf("%s: plain %v", c.name, err)
		}
		ms := make([]Measured[float64], len(c.vals))
		for i, v := range c.vals {
			ms[i] = Exact(v)
		}
		u, err := c.u(ms)
		if err != nil || math.Float64bits(u.Value) != math.Float64bits(want) || u.StdDev != 0 {
			t.Errorf("%s U: %v %v want %v", c.name, u, err, want)
		}
		p, err := c.prop(c.vals, zeros(len(c.vals)), nil)
		if err != nil || math.Float64bits(p.Output.Value) != math.Float64bits(want) || p.Output.StdDev != 0 {
			t.Errorf("%s Propagate: %v %v", c.name, p, err)
		}
		if len(p.Gradient) != len(c.vals) {
			t.Errorf("%s gradient length %d", c.name, len(p.Gradient))
		}
	}
}

func TestGradientsMatchCentralDifference(t *testing.T) {
	for _, c := range uCases() {
		p, err := c.prop(c.vals, zeros(len(c.vals)), nil)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		for i := range c.vals {
			h := 1e-6 * math.Max(1e-3, math.Abs(c.vals[i]))
			a := append([]float64(nil), c.vals...)
			b := append([]float64(nil), c.vals...)
			a[i] += h
			b[i] -= h
			fa, errA := c.plain(a)
			fb, errB := c.plain(b)
			if errA != nil || errB != nil {
				t.Fatalf("%s: plain errors %v %v", c.name, errA, errB)
			}
			num := (fa - fb) / (2 * h)
			if math.Abs(num-p.Gradient[i]) > 1e-5*math.Max(1, math.Abs(num)) {
				t.Errorf("%s d/d%s: analytic %v numeric %v", c.name, c.names[i], p.Gradient[i], num)
			}
		}
	}
}

func TestIndependentAndCorrelatedStdDev(t *testing.T) {
	for _, c := range uCases() {
		n := len(c.vals)
		sd := make([]float64, n)
		for i := range sd {
			sd[i] = 1e-4 * (1 + float64(i))
		}
		g, gErr := c.prop(c.vals, zeros(n), nil)
		if gErr != nil {
			t.Fatal(gErr)
		}
		ms := make([]Measured[float64], n)
		for i := range ms {
			ms[i] = Measured[float64]{Value: c.vals[i], StdDev: sd[i]}
		}
		u, err := c.u(ms)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		want := 0.0
		for i := range sd {
			want += g.Gradient[i] * g.Gradient[i] * sd[i] * sd[i]
		}
		want = math.Sqrt(want)
		if math.Abs(u.StdDev-want) > 1e-12*math.Max(1, want) {
			t.Errorf("%s independent: %v want %v", c.name, u.StdDev, want)
		}
		if n < 2 {
			continue
		}
		r := make([][]float64, n)
		for i := range r {
			r[i] = make([]float64, n)
			for j := range r[i] {
				r[i][j] = 1
			}
		}
		p, err := c.prop(c.vals, sd, r)
		if err != nil {
			t.Fatalf("%s correlated: %v", c.name, err)
		}
		lin := 0.0
		for i := range sd {
			lin += g.Gradient[i] * sd[i]
		}
		if math.Abs(p.Output.StdDev-math.Abs(lin)) > 1e-12*math.Max(1, math.Abs(lin)) {
			t.Errorf("%s fully correlated: %v want %v", c.name, p.Output.StdDev, math.Abs(lin))
		}
	}
}

func TestErrorsWarningsAndShape(t *testing.T) {
	for _, c := range uCases() {
		n := len(c.vals)
		if _, err := c.prop(c.bad, zeros(n), nil); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("%s bad input: %v", c.name, err)
		} else {
			var ie *InvalidInputError
			if !errors.As(err, &ie) || ie.Name == "" {
				t.Errorf("%s: errors.As %v", c.name, err)
			}
		}
		bad := zeros(n)
		bad[0] = -1
		var se *StdDevError
		if _, err := c.prop(c.vals, bad, nil); !errors.As(err, &se) || se.Input != c.names[0] {
			t.Errorf("%s std_dev error: %v", c.name, err)
		}
		var ce *CorrelationError
		if n > 1 {
			r := make([][]float64, n)
			for i := range r {
				r[i] = make([]float64, n)
				r[i][i] = 2
			}
			if _, err := c.prop(c.vals, zeros(n), r); !errors.As(err, &ce) {
				t.Errorf("%s correlation error: %v", c.name, err)
			}
		}
		var ne *InputCountError
		if _, err := c.prop(c.vals[:n-1], zeros(n), nil); !errors.As(err, &ne) {
			t.Errorf("%s count error: %v", c.name, err)
		}
		// A huge sd on one input puts it near a limit: result complete, nil error, warning.
		sd := zeros(n)
		sd[c.nearAt] = 1e3
		p, err := c.prop(c.vals, sd, nil)
		if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != WarningNearLimit {
			t.Errorf("%s near limit: %v %v", c.name, p.Output, err)
		} else if p.Output.Warning.Input == "" || !isFinite(p.Output.StdDev) {
			t.Errorf("%s near limit result incomplete: %v", c.name, p.Output)
		}
	}
}

func TestWarningNamesFollowRustOrder(t *testing.T) {
	v := []float64{0.3, 1.5, 0.2}
	cases := []struct {
		sd   []float64
		want string
	}{
		{[]float64{1, 0, 0}, "x"},
		{[]float64{0, 1, 0}, "m_re"},
		{[]float64{0, 0, 1}, "m_im"},
		{[]float64{0, 0, 0}, ""},
	}
	for _, c := range cases {
		p, err := RayleighQExtPropagate(v, c.sd, nil)
		if err != nil {
			t.Fatal(err)
		}
		got := ""
		if p.Output.Warning != nil {
			got = p.Output.Warning.Input
		}
		if got != c.want {
			t.Errorf("sd %v: warning %q want %q", c.sd, got, c.want)
		}
	}
	p, err := RayleighQExtPropagate([]float64{0.3, 900, 1}, []float64{0, 100, 100}, nil)
	if err != nil || p.Output.Warning == nil {
		t.Fatalf("modulus: %v %v", p, err)
	}
	if _, _, err := RelativeIndexPropagate([]float64{1.5, 0.1, 1.33}, []float64{0, 0, 1}, nil); err != nil {
		t.Fatal(err)
	}
}

func TestRelativeIndexU(t *testing.T) {
	m, err := RelativeIndex(NewComplex(1.5, 0.1), 1.33)
	if err != nil {
		t.Fatal(err)
	}
	r, err := RelativeIndexU(Measured[float64]{1.5, 0.01}, Measured[float64]{0.1, 0}, Measured[float64]{1.33, 0.005})
	if err != nil || r.Re.Err != nil || r.Im.Err != nil {
		t.Fatalf("%v %v", r, err)
	}
	if math.Float64bits(r.Re.Value) != math.Float64bits(m.Re) || math.Float64bits(r.Im.Value) != math.Float64bits(m.Im) {
		t.Fatalf("bits: %v vs %v", r, m)
	}
	re, im, err := RelativeIndexPropagate([]float64{1.5, 0.1, 1.33}, zeros(3), nil)
	if err != nil || re.Gradient[0] != 1/1.33 || im.Gradient[0] != 0 || re.Output.StdDev != 0 {
		t.Fatalf("%v %v %v", re, im, err)
	}
	if _, _, negErr := RelativeIndexPropagate([]float64{1.5, 0.1, 1.33}, []float64{-1, 0, 0}, nil); negErr == nil {
		t.Fatal("want std_dev error")
	}
	if _, _, badErr := RelativeIndexPropagate([]float64{-1, 0.1, 1.33}, zeros(3), nil); !errors.Is(badErr, ErrInvalidInput) {
		t.Fatalf("plain error: %v", badErr)
	}
	_, _, err = RelativeIndexPropagate([]float64{1.5, 0.1, 1.33}, []float64{0.5, 0, 0}, nil)
	if err != nil {
		t.Fatal(err)
	}
	p, _, err := RelativeIndexPropagate([]float64{1.5, 0.1, 1.33}, []float64{0, 0, 1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if p.Output.Warning == nil || p.Output.Warning.Input != "n_medium" {
		t.Fatalf("n_medium warning: %v", p.Output)
	}
}

func TestFloat32Forms(t *testing.T) {
	want, err := RayleighQExt(float32(0.3), NewComplex(float32(1.5), float32(0.2)))
	if err != nil {
		t.Fatal(err)
	}
	u, err := RayleighQExtU(Exact(float32(0.3)), Exact(float32(1.5)), Exact(float32(0.2)))
	if err != nil || math.Float32bits(u.Value) != math.Float32bits(want) || u.StdDev != 0 {
		t.Fatalf("%v %v", u, err)
	}
	p, err := HenyeyGreensteinPhasePropagate([]float32{0.4, -0.3}, []float32{0.01, 0.01}, nil)
	if err != nil || !(p.Output.StdDev > 0) {
		t.Fatalf("%v %v", p, err)
	}
}

func TestSamplePropagateUnavailable(t *testing.T) {
	// A non-finite gradient has no standard deviation: the call fails with *Err.
	_, err := Propagate(1.0, []float64{math.Inf(1)}, []float64{1}, []string{"u"}, nil, nil)
	var ue *Err
	if !errors.As(err, &ue) {
		t.Fatalf("want *Err, got %v", err)
	}
}
