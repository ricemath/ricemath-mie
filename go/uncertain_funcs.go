package mie

import (
	"math"
	"strconv"
)

// InputCountError reports a values or stdDevs slice of the wrong length for a Propagate call.
type InputCountError struct {
	Want, Got int
}

func (e *InputCountError) Error() string {
	return "wrong number of inputs: want " + strconv.Itoa(e.Want) + ", got " + strconv.Itoa(e.Got)
}

// ComplexUncertain holds the two parts of a complex output, each available or not.
type ComplexUncertain[T Float] struct {
	Re, Im Field[T]
}

// scalarSpec describes one in-scope function for the shared propagation code.
type scalarSpec[T Float] struct {
	names []string
	plain func(v []T) (T, error)
	grad  func(f []float64) []float64
	warn  func(f, u []float64) *Warning
}

func toF64s[T Float](a []T) []float64 {
	o := make([]float64, len(a))
	for i, v := range a {
		o[i] = float64(v)
	}
	return o
}

// prepare checks the lengths, the standard deviations and the correlation, in the order of the Rust code.
func prepare[T Float](names []string, values, stdDevs []T, corr [][]T) error {
	if len(values) != len(names) {
		return &InputCountError{Want: len(names), Got: len(values)}
	}
	if len(stdDevs) != len(names) {
		return &InputCountError{Want: len(names), Got: len(stdDevs)}
	}
	if err := CheckStdDevs(stdDevs, names); err != nil {
		return err
	}
	_, err := ReadCorrelation(corr, len(names))
	return err
}

func (s scalarSpec[T]) propagate(values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := prepare(s.names, values, stdDevs, corr); err != nil {
		return Propagated[T]{}, err
	}
	v, err := s.plain(values)
	if err != nil {
		return Propagated[T]{}, err
	}
	f, u := toF64s(values), toF64s(stdDevs)
	return Propagate(v, s.grad(f), stdDevs, s.names, corr, s.warn(f, u))
}

func (s scalarSpec[T]) uncertain(ms ...Measured[T]) (Uncertain[T], error) {
	v := make([]T, len(ms))
	u := make([]T, len(ms))
	for i, m := range ms {
		v[i], u[i] = m.Value, m.StdDev
	}
	p, err := s.propagate(v, u, nil)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Output, nil
}

var inf = math.Inf(1)

// nearAny returns the warning for the first input that is near its lower limit 0.
func nearAny(names []string, v, u []float64, open []bool) *Warning {
	for i := range names {
		if NearLimit(v[i], u[i], 0, inf, open[i]) {
			return &Warning{Kind: WarningNearLimit, Input: names[i]}
		}
	}
	return nil
}

func near1(name string, v, u, lo, hi float64, open bool) *Warning {
	if NearLimit(v, u, lo, hi, open) {
		return &Warning{Kind: WarningNearLimit, Input: name}
	}
	return nil
}

// ---- physical ----

const pi64 = math.Pi

func physSpec[T Float](names []string, plain func(v []T) (T, error), grad func(f []float64) []float64, open []bool) scalarSpec[T] {
	return scalarSpec[T]{
		names: names, plain: plain, grad: grad,
		warn: func(f, u []float64) *Warning { return nearAny(names, f, u, open) },
	}
}

func sizeParameterSpec[T Float]() scalarSpec[T] {
	return physSpec([]string{"radius", "wavelength", "n_medium"},
		func(v []T) (T, error) { return SizeParameter(v[0], v[1], v[2]) },
		func(f []float64) []float64 {
			xf := float64(float64(2*pi64*f[0])*f[2]) / f[1]
			return []float64{xf / f[0], -xf / f[1], xf / f[2]}
		}, []bool{true, true, true})
}

// SizeParameterU is SizeParameter with one Measured per input (radius, wavelength, nMedium).
func SizeParameterU[T Float](radius, wavelength, nMedium Measured[T]) (Uncertain[T], error) {
	return sizeParameterSpec[T]().uncertain(radius, wavelength, nMedium)
}

// SizeParameterPropagate is SizeParameter with slices of values and standard deviations
// (radius, wavelength, n_medium), an optional correlation matrix and the full gradient.
func SizeParameterPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return sizeParameterSpec[T]().propagate(values, stdDevs, correlation)
}

var relativeIndexNames = []string{"m_re", "m_im", "n_medium"}

// RelativeIndexPropagate is RelativeIndex with slices (m_re, m_im, n_medium), an optional
// correlation matrix and the gradient of the real part and of the imaginary part.
func RelativeIndexPropagate[T Float](values, stdDevs []T, correlation [][]T) (re, im Propagated[T], err error) {
	if err = prepare(relativeIndexNames, values, stdDevs, correlation); err != nil {
		return
	}
	m, err := RelativeIndex(NewComplex(values[0], values[1]), values[2])
	if err != nil {
		return
	}
	f, u := toF64s(values), toF64s(stdDevs)
	n := f[2]
	modulus := math.Hypot(f[0], f[1])
	modulusSD := math.Hypot(u[0], u[1])
	var w *Warning
	switch {
	case NearLimit(f[0], u[0], 0, inf, false):
		w = &Warning{Kind: WarningNearLimit, Input: "m_re"}
	case NearLimit(f[1], u[1], 0, inf, false):
		w = &Warning{Kind: WarningNearLimit, Input: "m_im"}
	case NearLimit(modulus, modulusSD, math.Inf(-1), maxIndexModulus, false):
		w = &Warning{Kind: WarningNearLimit, Input: "m_particle"}
	case NearLimit(n, u[2], 0, inf, true):
		w = &Warning{Kind: WarningNearLimit, Input: "n_medium"}
	}
	re, err = Propagate(m.Re, []float64{1 / n, 0, -f[0] / float64(n*n)}, stdDevs, relativeIndexNames, correlation, w)
	if err != nil {
		return
	}
	im, err = Propagate(m.Im, []float64{0, 1 / n, -f[1] / float64(n*n)}, stdDevs, relativeIndexNames, correlation, w)
	return
}

// RelativeIndexU is RelativeIndex with one Measured per input (m_re, m_im, nMedium).
func RelativeIndexU[T Float](mRe, mIm, nMedium Measured[T]) (ComplexUncertain[T], error) {
	re, im, err := RelativeIndexPropagate(
		[]T{mRe.Value, mIm.Value, nMedium.Value},
		[]T{mRe.StdDev, mIm.StdDev, nMedium.StdDev}, nil)
	if err != nil {
		return ComplexUncertain[T]{}, err
	}
	return ComplexUncertain[T]{Re: Field[T]{Uncertain: re.Output}, Im: Field[T]{Uncertain: im.Output}}, nil
}

func crossSectionSpec[T Float]() scalarSpec[T] {
	return physSpec([]string{"q", "radius"},
		func(v []T) (T, error) { return CrossSection(v[0], v[1]) },
		func(f []float64) []float64 {
			return []float64{float64(pi64*f[1]) * f[1], float64(float64(2*f[0])*pi64) * f[1]}
		}, []bool{false, true})
}

// CrossSectionU is CrossSection with one Measured per input (q, radius).
func CrossSectionU[T Float](q, radius Measured[T]) (Uncertain[T], error) {
	return crossSectionSpec[T]().uncertain(q, radius)
}

// CrossSectionPropagate is CrossSection with slices (q, radius), a correlation matrix and the gradient.
func CrossSectionPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return crossSectionSpec[T]().propagate(values, stdDevs, correlation)
}

func radiusFromSizeSpec[T Float]() scalarSpec[T] {
	return physSpec([]string{"x", "wavelength", "n_medium"},
		func(v []T) (T, error) { return RadiusFromSizeParameter(v[0], v[1], v[2]) },
		func(f []float64) []float64 {
			d := float64(2*pi64) * f[2]
			return []float64{f[1] / d, f[0] / d, -float64(f[0]*f[1]) / float64(d*f[2])}
		}, []bool{true, true, true})
}

// RadiusFromSizeParameterU is RadiusFromSizeParameter with one Measured per input (x, wavelength, nMedium).
func RadiusFromSizeParameterU[T Float](x, wavelength, nMedium Measured[T]) (Uncertain[T], error) {
	return radiusFromSizeSpec[T]().uncertain(x, wavelength, nMedium)
}

// RadiusFromSizeParameterPropagate is RadiusFromSizeParameter with slices (x, wavelength, n_medium).
func RadiusFromSizeParameterPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return radiusFromSizeSpec[T]().propagate(values, stdDevs, correlation)
}

func wavelengthFromSizeSpec[T Float]() scalarSpec[T] {
	return physSpec([]string{"x", "radius", "n_medium"},
		func(v []T) (T, error) { return WavelengthFromSizeParameter(v[0], v[1], v[2]) },
		func(f []float64) []float64 {
			return []float64{
				-float64(float64(2*pi64*f[1])*f[2]) / float64(f[0]*f[0]),
				float64(2*pi64*f[2]) / f[0],
				float64(2*pi64*f[1]) / f[0],
			}
		}, []bool{true, true, true})
}

// WavelengthFromSizeParameterU is WavelengthFromSizeParameter with one Measured per input (x, radius, nMedium).
func WavelengthFromSizeParameterU[T Float](x, radius, nMedium Measured[T]) (Uncertain[T], error) {
	return wavelengthFromSizeSpec[T]().uncertain(x, radius, nMedium)
}

// WavelengthFromSizeParameterPropagate is WavelengthFromSizeParameter with slices (x, radius, n_medium).
func WavelengthFromSizeParameterPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return wavelengthFromSizeSpec[T]().propagate(values, stdDevs, correlation)
}

func efficiencyFromCrossSpec[T Float]() scalarSpec[T] {
	return physSpec([]string{"c", "radius"},
		func(v []T) (T, error) { return EfficiencyFromCrossSection(v[0], v[1]) },
		func(f []float64) []float64 {
			r2 := float64(pi64*f[1]) * f[1]
			return []float64{1 / r2, -float64(2*f[0]) / float64(r2*f[1])}
		}, []bool{false, true})
}

// EfficiencyFromCrossSectionU is EfficiencyFromCrossSection with one Measured per input (c, radius).
func EfficiencyFromCrossSectionU[T Float](c, radius Measured[T]) (Uncertain[T], error) {
	return efficiencyFromCrossSpec[T]().uncertain(c, radius)
}

// EfficiencyFromCrossSectionPropagate is EfficiencyFromCrossSection with slices (c, radius).
func EfficiencyFromCrossSectionPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return efficiencyFromCrossSpec[T]().propagate(values, stdDevs, correlation)
}

func massExtinctionSpec[T Float]() scalarSpec[T] {
	return physSpec([]string{"q_ext", "radius", "density"},
		func(v []T) (T, error) { return MassExtinctionCoefficient(v[0], v[1], v[2]) },
		func(f []float64) []float64 {
			q, r, d := f[0], f[1], f[2]
			return []float64{
				3 / float64(float64(4*d)*r),
				-float64(3*q) / float64(float64(float64(4*d)*r)*r),
				-float64(3*q) / float64(float64(float64(4*d)*d)*r),
			}
		}, []bool{false, true, true})
}

// MassExtinctionCoefficientU is MassExtinctionCoefficient with one Measured per input (qExt, radius, density).
func MassExtinctionCoefficientU[T Float](qExt, radius, density Measured[T]) (Uncertain[T], error) {
	return massExtinctionSpec[T]().uncertain(qExt, radius, density)
}

// MassExtinctionCoefficientPropagate is MassExtinctionCoefficient with slices (q_ext, radius, density).
func MassExtinctionCoefficientPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return massExtinctionSpec[T]().propagate(values, stdDevs, correlation)
}

// ---- phase ----

func rayleighPhaseSpec[T Float]() scalarSpec[T] {
	return scalarSpec[T]{
		names: []string{"mu"},
		plain: func(v []T) (T, error) { return RayleighPhase(v[0]) },
		grad:  func(f []float64) []float64 { return []float64{float64(3*f[0]) / float64(8*pi64)} },
		warn:  func(f, u []float64) *Warning { return near1("mu", f[0], u[0], -1, 1, false) },
	}
}

// RayleighPhaseU is RayleighPhase with a Measured mu.
func RayleighPhaseU[T Float](mu Measured[T]) (Uncertain[T], error) {
	return rayleighPhaseSpec[T]().uncertain(mu)
}

// RayleighPhasePropagate is RayleighPhase with slices (mu), a correlation matrix and the gradient.
func RayleighPhasePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return rayleighPhaseSpec[T]().propagate(values, stdDevs, correlation)
}

func hgPhaseSpec[T Float]() scalarSpec[T] {
	return scalarSpec[T]{
		names: []string{"g", "mu"},
		plain: func(v []T) (T, error) { return HenyeyGreensteinPhase(v[0], v[1]) },
		grad: func(f []float64) []float64 {
			g, mu := f[0], f[1]
			gg := float64(g * g)
			d := float64(1+gg) - float64(float64(2*g)*mu)
			c := float64(float64(float64(4*pi64)*d)*d) * math.Sqrt(d)
			return []float64{
				(-float64(float64(2*g)*d) - float64(float64(3*(1-gg))*(g-mu))) / c,
				float64(float64(3*g)*(1-gg)) / c,
			}
		},
		warn: func(f, u []float64) *Warning {
			if w := near1("g", f[0], u[0], -1, 1, true); w != nil {
				return w
			}
			return near1("mu", f[1], u[1], -1, 1, false)
		},
	}
}

// HenyeyGreensteinPhaseU is HenyeyGreensteinPhase with one Measured per input (g, mu).
func HenyeyGreensteinPhaseU[T Float](g, mu Measured[T]) (Uncertain[T], error) {
	return hgPhaseSpec[T]().uncertain(g, mu)
}

// HenyeyGreensteinPhasePropagate is HenyeyGreensteinPhase with slices (g, mu).
func HenyeyGreensteinPhasePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return hgPhaseSpec[T]().propagate(values, stdDevs, correlation)
}

func hgSampleSpec[T Float]() scalarSpec[T] {
	return scalarSpec[T]{
		names: []string{"g", "u"},
		plain: func(v []T) (T, error) { return HenyeyGreensteinSample(v[0], v[1]) },
		grad: func(f []float64) []float64 {
			g, u := f[0], f[1]
			gg := float64(g * g)
			if math.Abs(g) < 1e-5 {
				v := float64(2*u) - 1
				return []float64{float64(1.5 * (1 - float64(v*v))), 2 - float64(float64(6*g)*v)}
			}
			d := float64(1-g) + float64(float64(2*g)*u)
			q := (1 - gg) / d
			n := float64(1+gg) - float64(q*q)
			dq := (-float64(float64(2*g)*d) - float64((1-gg)*(float64(2*u)-1))) / float64(d*d)
			dnum := float64(2*g) - float64(float64(2*q)*dq)
			return []float64{
				dnum/float64(2*g) - n/float64(float64(2*g)*g),
				float64(float64(2*q)*q) / d,
			}
		},
		warn: func(f, u []float64) *Warning {
			if w := near1("g", f[0], u[0], -1, 1, true); w != nil {
				return w
			}
			return near1("u", f[1], u[1], 0, 1, false)
		},
	}
}

// HenyeyGreensteinSampleU is HenyeyGreensteinSample with one Measured per input (g, u).
func HenyeyGreensteinSampleU[T Float](g, u Measured[T]) (Uncertain[T], error) {
	return hgSampleSpec[T]().uncertain(g, u)
}

// HenyeyGreensteinSamplePropagate is HenyeyGreensteinSample with slices (g, u).
func HenyeyGreensteinSamplePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return hgSampleSpec[T]().propagate(values, stdDevs, correlation)
}

// RayleighPhaseSamplePropagate is RayleighPhaseSample with slices (u), a correlation matrix and the gradient.
func RayleighPhaseSamplePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	names := []string{"u"}
	if err := prepare(names, values, stdDevs, correlation); err != nil {
		return Propagated[T]{}, err
	}
	p, err := RayleighPhaseSample(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	mu := float64(p)
	g := []float64{8 / float64(3*(1+float64(mu*mu)))}
	return Propagate(p, g, stdDevs, names, correlation, near1("u", float64(values[0]), float64(stdDevs[0]), 0, 1, false))
}

// RayleighPhaseSampleU is RayleighPhaseSample with a Measured u.
func RayleighPhaseSampleU[T Float](u Measured[T]) (Uncertain[T], error) {
	p, err := RayleighPhaseSamplePropagate([]T{u.Value}, []T{u.StdDev}, nil)
	return p.Output, err
}
