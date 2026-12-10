package mie

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float is the set of supported floating-point types.
type Float interface {
	~float32 | ~float64
}
