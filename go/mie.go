// Package mie implements Mie scattering of light by a homogeneous sphere.
// It ports the Rust crate ricemath-mie in this repository.
// The size parameter x = 2 pi r n_medium / wavelength and relative refractive
// index m are dimensionless; radius and vacuum wavelength use the same length
// unit. Efficiencies are dimensionless; cross sections use squared length units.
package mie

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float is the set of supported floating-point types.
type Float interface {
	~float32 | ~float64
}
