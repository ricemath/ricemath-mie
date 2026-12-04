package mie

import "math"

func positiveInputs[T Float](names []string, values ...T) error {
	for i, value := range values {
		if err := checkPositive(names[i], value); err != nil {
			return err
		}
	}
	return nil
}

// SizeParameter returns 2*pi*radius*nMedium/wavelength, dimensionless; lengths share units.
// InvalidInputError checks positive finite radius, wavelength, n_medium in order; NoValueError means overflow.
func SizeParameter[T Float](radius T, wavelength T, nMedium T) (T, error) {
	if err := positiveInputs([]string{"radius", "wavelength", "n_medium"}, radius, wavelength, nMedium); err != nil {
		return 0, err
	}
	return scalarValue(T(2) * T(math.Pi) * radius * nMedium / wavelength)
}

// RelativeIndex returns mParticle/nMedium, dimensionless. InvalidInputError checks m
// (finite nonnegative parts, 0 < modulus <= 1000), then positive finite n_medium; NoValueError means overflow.
func RelativeIndex[T Float](mParticle Complex[T], nMedium T) (Complex[T], error) {
	if err := checkM(mParticle); err != nil {
		return Complex[T]{}, err
	}
	if err := checkPositive("n_medium", nMedium); err != nil {
		return Complex[T]{}, err
	}
	result := NewComplex(mParticle.Re/nMedium, mParticle.Im/nMedium)
	for _, part := range []T{result.Re, result.Im} {
		if _, err := scalarValue(part); err != nil {
			return Complex[T]{}, err
		}
	}
	return result, nil
}

// CrossSection returns q*pi*radius*radius, in radius units squared. InvalidInputError
// checks nonnegative finite q, then positive finite radius; NoValueError means overflow.
func CrossSection[T Float](q T, radius T) (T, error) {
	if err := checkNonNegative("q", q); err != nil {
		return 0, err
	}
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	return scalarValue(q * T(math.Pi) * radius * radius)
}

// RadiusFromSizeParameter returns x*wavelength/(2*pi*nMedium), in wavelength units.
// InvalidInputError checks positive finite x, wavelength, n_medium in order; NoValueError means overflow.
func RadiusFromSizeParameter[T Float](x T, wavelength T, nMedium T) (T, error) {
	if err := positiveInputs([]string{"x", "wavelength", "n_medium"}, x, wavelength, nMedium); err != nil {
		return 0, err
	}
	return scalarValue(x * wavelength / (T(2) * T(math.Pi) * nMedium))
}

// WavelengthFromSizeParameter returns 2*pi*radius*nMedium/x, in radius units.
// InvalidInputError checks positive finite x, radius, n_medium in order; NoValueError means overflow.
func WavelengthFromSizeParameter[T Float](x T, radius T, nMedium T) (T, error) {
	if err := positiveInputs([]string{"x", "radius", "n_medium"}, x, radius, nMedium); err != nil {
		return 0, err
	}
	return scalarValue(T(2) * T(math.Pi) * radius * nMedium / x)
}

// EfficiencyFromCrossSection returns c/(pi*radius*radius), dimensionless for c in radius
// units squared. InvalidInputError checks nonnegative finite c, then positive finite radius; NoValueError means a nonfinite result.
func EfficiencyFromCrossSection[T Float](c T, radius T) (T, error) {
	if err := checkNonNegative("c", c); err != nil {
		return 0, err
	}
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	return scalarValue(c / (T(math.Pi) * radius * radius))
}

// MassExtinctionCoefficient returns 3*qExt/(4*density*radius), in area per mass for consistent units.
// InvalidInputError checks nonnegative finite q_ext, then positive finite radius and density; NoValueError means a nonfinite result.
func MassExtinctionCoefficient[T Float](qExt T, radius T, density T) (T, error) {
	if err := checkNonNegative("q_ext", qExt); err != nil {
		return 0, err
	}
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	if err := checkPositive("density", density); err != nil {
		return 0, err
	}
	return scalarValue(T(3) * qExt / (T(4) * density * radius))
}
