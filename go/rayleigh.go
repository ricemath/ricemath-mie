package mie

// rayleighFactor checks x before m and returns K = (m^2-1)/(m^2+2) and m^2.
func rayleighFactor[T Float](x T, m Complex[T]) (Complex[T], Complex[T], error) {
	if err := checkPositive("x", x); err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	if err := checkM(m); err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	m2 := m.Mul(m)
	k := NewComplex(m2.Re-1, m2.Im).Div(NewComplex(m2.Re+2, m2.Im))
	return k, m2, nil
}

// RayleighQSca returns (8/3)*x^4*|K|^2, K = (m^2-1)/(m^2+2), dimensionless.
// Use when x and |m|*x are small. Errors: InvalidInputError names x (finite and
// positive), then m (finite nonnegative parts, 0 < modulus <= 1000);
// NoValueError means a pole or nonfinite result.
func RayleighQSca[T Float](x T, m Complex[T]) (T, error) {
	k, _, err := rayleighFactor(x, m)
	if err != nil {
		return 0, err
	}
	return scalarValue(fromF64[T](8.0/3.0) * (x * x) * (x * x) * k.NormSqr())
}

// RayleighQAbs returns 4*x*Im(K), K = (m^2-1)/(m^2+2), dimensionless.
// Use when x and |m|*x are small. Errors: InvalidInputError names x (finite and
// positive), then m (finite nonnegative parts, 0 < modulus <= 1000);
// NoValueError means a pole or nonfinite result.
func RayleighQAbs[T Float](x T, m Complex[T]) (T, error) {
	k, _, err := rayleighFactor(x, m)
	if err != nil {
		return 0, err
	}
	return scalarValue(T(4) * x * k.Im)
}

// RayleighQExt returns (8/3)*x^4*|K|^2 + 4*x*Im(K), K = (m^2-1)/(m^2+2),
// dimensionless. Use when x and |m|*x are small. Errors: InvalidInputError names
// x (finite and positive), then m (finite nonnegative parts, 0 < modulus <= 1000);
// NoValueError means a pole or nonfinite result.
func RayleighQExt[T Float](x T, m Complex[T]) (T, error) {
	k, _, err := rayleighFactor(x, m)
	if err != nil {
		return 0, err
	}
	sca := fromF64[T](8.0/3.0) * (x * x) * (x * x) * k.NormSqr()
	absorption := T(4) * x * k.Im
	return scalarValue(T(sca) + T(absorption))
}

// RayleighQBack returns 4*x^4*|K|^2, K = (m^2-1)/(m^2+2), dimensionless.
// Use when x and |m|*x are small. Errors: InvalidInputError names x (finite and
// positive), then m (finite nonnegative parts, 0 < modulus <= 1000);
// NoValueError means a pole or nonfinite result.
func RayleighQBack[T Float](x T, m Complex[T]) (T, error) {
	k, _, err := rayleighFactor(x, m)
	if err != nil {
		return 0, err
	}
	x2 := x * x
	return scalarValue(T(4) * x2 * x2 * k.NormSqr())
}

// RayleighQExtSecondOrder returns 4*x*Im(K*(1+K*(m^4+27*m^2+38)*x^2/
// (15*(2*m^2+3)))) + (8/3)*x^4*Re(K^2), K = (m^2-1)/(m^2+2), dimensionless.
// Use for small x. Errors: InvalidInputError names x (finite and positive), then m
// (finite nonnegative parts, 0 < modulus <= 1000); NoValueError means a pole or nonfinite result.
func RayleighQExtSecondOrder[T Float](x T, m Complex[T]) (T, error) {
	k, m2, err := rayleighFactor(x, m)
	if err != nil {
		return 0, err
	}
	m4 := m2.Mul(m2)
	numerator := k.Mul(m4.Add(m2.Scale(T(27))).Add(ComplexReal(T(38))))
	denominator := NewComplex(T(T(2)*m2.Re)+T(3), T(2)*m2.Im)
	correction := ComplexReal(T(1)).Add(numerator.Div(denominator).Scale((x * x) / T(15)))
	leading := k.Mul(correction).Im * (T(4) * x)
	scattering := k.Mul(k).Re * (fromF64[T](8.0/3.0) * (x * x) * (x * x))
	return scalarValue(T(leading) + T(scattering))
}
