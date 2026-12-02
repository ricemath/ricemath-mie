package mie

import "math"

// startIndex starts above max(n, |z|) with the Rust recurrence margin.
func startIndex(n int, z float64) int {
	return max(n, int(math.Ceil(z))) + int(math.Ceil(8*math.Cbrt(z))) + 16
}

// logDerivative writes D_n(z) = psi_n′(z)/psi_n(z) at out[n-1].
func logDerivative[T Float](z Complex[T], out []Complex[T]) {
	d := ComplexReal(T(0))
	for n := startIndex(len(out), float64(z.Abs())); n >= 1; n-- {
		if n <= len(out) {
			out[n-1] = d
		}
		nz := ComplexReal(T(n)).Div(z)
		d = nz.Sub(ComplexReal(T(1)).Div(d.Add(nz)))
	}
}

// logDerivativeReal writes only real parts for orders above low.
func logDerivativeReal[T Float](x T, low int, out []Complex[T]) {
	d := T(0)
	for n := startIndex(len(out), float64(x)); n > low; n-- {
		if n <= len(out) {
			out[n-1].Re = d
		}
		nx := T(n) / x
		d = nx - 1/(d+nx)
	}
}
