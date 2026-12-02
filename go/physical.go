package mie

import "math"

// SizeParameter returns x = 2*pi*radius*nMedium/wavelength (dimensionless).
// Radius and vacuum wavelength share a length unit. Errors: InvalidInputError
// names radius, wavelength, then n_medium for nonpositive or nonfinite inputs;
// NoValueError means the result is nonfinite.
func SizeParameter[T Float](radius T, wavelength T, nMedium T) (T, error) {
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	if err := checkPositive("n_medium", nMedium); err != nil {
		return 0, err
	}
	return scalarValue(T(2) * T(math.Pi) * radius * nMedium / wavelength)
}

// RelativeIndex returns mParticle/nMedium, a dimensionless relative index.
// Errors: InvalidInputError names m first (finite nonnegative parts,
// 0 < modulus <= 1000), then n_medium (finite and positive).
// NoValueError means a result component is nonfinite.
func RelativeIndex[T Float](mParticle Complex[T], nMedium T) (Complex[T], error) {
	if err := checkM(mParticle); err != nil {
		return Complex[T]{}, err
	}
	if err := checkPositive("n_medium", nMedium); err != nil {
		return Complex[T]{}, err
	}
	realPart, err := scalarValue(mParticle.Re / nMedium)
	if err != nil {
		return Complex[T]{}, err
	}
	imaginaryPart, err := scalarValue(mParticle.Im / nMedium)
	if err != nil {
		return Complex[T]{}, err
	}
	return NewComplex(realPart, imaginaryPart), nil
}

// CrossSection returns q*pi*radius*radius in the radius length unit squared.
// Errors: InvalidInputError names q (finite and nonnegative), then radius
// (finite and positive); NoValueError means the result is nonfinite.
func CrossSection[T Float](q T, radius T) (T, error) {
	if err := checkNonNegative("q", q); err != nil {
		return 0, err
	}
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	return scalarValue(q * T(math.Pi) * radius * radius)
}

// RadiusFromSizeParameter returns x*wavelength/(2*pi*nMedium) in wavelength units.
// Errors: InvalidInputError names x, wavelength, then n_medium for nonpositive
// or nonfinite inputs; NoValueError means the result is nonfinite.
func RadiusFromSizeParameter[T Float](x T, wavelength T, nMedium T) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	if err := checkPositive("n_medium", nMedium); err != nil {
		return 0, err
	}
	return scalarValue(x * wavelength / (T(2) * T(math.Pi) * nMedium))
}

// WavelengthFromSizeParameter returns 2*pi*radius*nMedium/x in radius length units.
// Errors: InvalidInputError names x, radius, then n_medium for nonpositive
// or nonfinite inputs; NoValueError means the result is nonfinite.
func WavelengthFromSizeParameter[T Float](x T, radius T, nMedium T) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	if err := checkPositive("n_medium", nMedium); err != nil {
		return 0, err
	}
	return scalarValue(T(2) * T(math.Pi) * radius * nMedium / x)
}

// EfficiencyFromCrossSection returns c/(pi*radius*radius), dimensionless when c
// uses radius units squared. Errors: InvalidInputError names c (finite and
// nonnegative), then radius (finite and positive); NoValueError means a nonfinite result.
func EfficiencyFromCrossSection[T Float](c T, radius T) (T, error) {
	if err := checkNonNegative("c", c); err != nil {
		return 0, err
	}
	if err := checkPositive("radius", radius); err != nil {
		return 0, err
	}
	return scalarValue(c / (T(math.Pi) * radius * radius))
}

// MassExtinctionCoefficient returns 3*qExt/(4*density*radius), in area per mass
// for consistent length and mass-density units. Errors: InvalidInputError names
// q_ext (finite and nonnegative), radius, then density (finite and positive);
// NoValueError means the result is nonfinite.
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
