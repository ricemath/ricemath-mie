// Package mie calculates Mie scattering of light by a homogeneous sphere.
//
// The package ports the Rust crate ricemath-mie of this repository.
// It is pure Go and uses only the standard library.
// It needs no cgo and no other module.
//
// The size parameter x = 2 pi r n_medium / wavelength and the relative
// refractive index m are dimensionless. Radius and vacuum wavelength use the
// same length unit. Efficiencies are dimensionless. Cross sections use the
// square of the length unit.
//
// # Functions
//
// The package has 44 numerical functions. They give efficiencies, amplitudes,
// asymmetry, backscattering, Mueller matrix elements, phase functions,
// polarization, sampling, physical helpers and Rayleigh functions.
// Examples: [Terms], [WorkLen], [QExt], [QSca], [QAbs], [ForwardAmplitude],
// [MuellerS11], [PhaseFunction] and [RayleighQExt].
// A series call takes a work slice of [Complex] values. Get its length from [WorkLen].
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. [Complex] is a generic
// complex number with fields Re and Im. [NewComplex] makes one.
//
// # Errors
//
// Each function returns an error as its last result. Check it before you use
// the result. Use [errors.Is] with [ErrInvalidInput] or [ErrNoValue] to find
// the kind. Use [errors.As] with [*InvalidInputError] or [*NoValueError] to
// read the details. The error texts are the same as the Rust Display texts.
//
// # Examples
//
// See the examples in example_test.go and the document docs/go.md in the
// repository https://github.com/ricemath/ricemath-mie.
package mie
