package mie

import "math"

func startIndex(n int, z float64) int {
	return max(n, int(math.Ceil(z))) + int(math.Ceil(8*math.Cbrt(z))) + 16
}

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
