package mie

// Asymmetry returns the dimensionless mean cosine g = 2 G/s_sca, with s_sca = sum (2n+1)(|a_n|^2+|b_n|^2).
// G sums n(n+2)/(n+1) Re(a_n conj(a_(n+1))+b_n conj(b_(n+1))) and (2n+1)/(n(n+1)) Re(a_n conj(b_n)).
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means zero scattering or a nonfinite result.
func Asymmetry[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	_, sca, g, err := asymmetrySums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(2 * g / sca)
}

// QPr returns dimensionless radiation pressure efficiency 2 (s_ext-2 G)/x^2 = q_ext-g q_sca, with G as in Asymmetry and s_ext = sum (2n+1) Re(a_n+b_n).
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means a nonfinite result.
func QPr[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	ext, _, g, err := asymmetrySums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(2 * (ext - T(2*g)) / (x * x))
}

func asymmetrySums[T Float](x T, m Complex[T], work []Complex[T]) (T, T, T, error) {
	nMax, err := fillWork(x, m, work)
	if err != nil {
		return 0, 0, 0, err
	}
	ext, sca, g := T(0), T(0), T(0)
	for n := 1; n <= nMax; n++ {
		a, b := work[n-1], work[nMax+n-1]
		c := T(2*n + 1)
		ext += T(c * (a.Re + b.Re))
		sca += T(c * (a.NormSqr() + b.NormSqr()))
		if n < nMax {
			na, nb := work[n], work[nMax+n]
			w := T(float64(n*(n+2)) / float64(n+1))
			g += T(w * (T(T(T(a.Re*na.Re)+T(a.Im*na.Im))+T(b.Re*nb.Re)) + T(b.Im*nb.Im)))
		}
		w := T(float64(2*n+1) / float64(n*(n+1)))
		g += T(w * (T(a.Re*b.Re) + T(a.Im*b.Im)))
	}
	return ext, sca, g, nil
}
