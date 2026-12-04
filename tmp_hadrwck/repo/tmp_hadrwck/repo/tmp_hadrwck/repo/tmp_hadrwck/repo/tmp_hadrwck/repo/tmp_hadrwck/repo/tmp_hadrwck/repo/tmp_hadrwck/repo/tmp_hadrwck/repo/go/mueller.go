package mie

// MuellerS11 returns the dimensionless element S11 = (|S1|²+|S2|²)/2.
// Errors: InvalidInputError for x, m, mu outside [-1,1], then short work,
// in that order; NoValueError for a nonfinite amplitude or result.
func MuellerS11[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error) {
	s1, s2, err := amplitudes(x, m, mu, work)
	if err != nil {
		return 0, err
	}
	return scalarValue((s1.NormSqr() + s2.NormSqr()) * T(0.5))
}

// MuellerS12 returns the dimensionless element S12 = (|S2|²-|S1|²)/2.
// Errors: InvalidInputError for x, m, mu outside [-1,1], then short work,
// in that order; NoValueError for a nonfinite amplitude or result.
func MuellerS12[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error) {
	s1, s2, err := amplitudes(x, m, mu, work)
	if err != nil {
		return 0, err
	}
	return scalarValue((s2.NormSqr() - s1.NormSqr()) * T(0.5))
}

// MuellerS33 returns the dimensionless element S33 = Re(S2 conj(S1)).
// Errors: InvalidInputError for x, m, mu outside [-1,1], then short work,
// in that order; NoValueError for a nonfinite amplitude or result.
func MuellerS33[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error) {
	s1, s2, err := amplitudes(x, m, mu, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(T(s2.Re*s1.Re) + T(s2.Im*s1.Im))
}

// MuellerS34 returns the dimensionless element S34 = Im(S2 conj(S1)).
// Errors: InvalidInputError for x, m, mu outside [-1,1], then short work,
// in that order; NoValueError for a nonfinite amplitude or result.
func MuellerS34[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error) {
	s1, s2, err := amplitudes(x, m, mu, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(T(s2.Im*s1.Re) - T(s2.Re*s1.Im))
}
