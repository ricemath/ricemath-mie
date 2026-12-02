package mie

// ForwardAmplitude returns the dimensionless S(0) = sum (2n+1)(a_n+b_n)/2.
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means a nonfinite result.
func ForwardAmplitude[T Float](x T, m Complex[T], work []Complex[T]) (Complex[T], error) {
	nMax, err := fillWork(x, m, work)
	if err != nil {
		return Complex[T]{}, err
	}
	sum := Complex[T]{}
	for n := nMax; n >= 1; n-- {
		c := T(2*n+1) * T(0.5)
		sum = sum.Add(work[n-1].Add(work[nMax+n-1]).Scale(c))
	}
	return sum, finiteComplex(sum)
}

// BackAmplitude returns dimensionless S1(pi) = sum (2n+1)(-1)^(n+1)(a_n-b_n)/2.
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means a nonfinite result.
func BackAmplitude[T Float](x T, m Complex[T], work []Complex[T]) (Complex[T], error) {
	nMax, err := fillWork(x, m, work)
	if err != nil {
		return Complex[T]{}, err
	}
	sum := Complex[T]{}
	for n := nMax; n >= 1; n-- {
		sign := T(1)
		if n%2 == 0 {
			sign = -1
		}
		c := T(2*n+1) * T(0.5) * sign
		sum = sum.Add(work[n-1].Sub(work[nMax+n-1]).Scale(c))
	}
	return sum, finiteComplex(sum)
}

// QExtOpticalTheorem returns dimensionless extinction efficiency 4 Re(S(0))/x^2.
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means a nonfinite result.
func QExtOpticalTheorem[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	s, err := ForwardAmplitude(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(4 * s.Re / (x * x))
}

// AmplitudeS1 returns dimensionless S1 = sum (2n+1)/(n(n+1)) (a_n pi_n+b_n tau_n).
// InvalidInputError checks dimensionless x, m, mu (cosine in [-1,1]), then work (at least WorkLen(x)); NoValueError means either amplitude is nonfinite.
func AmplitudeS1[T Float](x T, m Complex[T], mu T, work []Complex[T]) (Complex[T], error) {
	s1, _, err := amplitudes(x, m, mu, work)
	return s1, err
}

// AmplitudeS2 returns dimensionless S2 = sum (2n+1)/(n(n+1)) (a_n tau_n+b_n pi_n).
// InvalidInputError checks dimensionless x, m, mu (cosine in [-1,1]), then work (at least WorkLen(x)); NoValueError means either amplitude is nonfinite.
func AmplitudeS2[T Float](x T, m Complex[T], mu T, work []Complex[T]) (Complex[T], error) {
	_, s2, err := amplitudes(x, m, mu, work)
	return s2, err
}

func amplitudes[T Float](x T, m Complex[T], mu T, work []Complex[T]) (Complex[T], Complex[T], error) {
	if err := checkX(x); err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	if err := checkM(m); err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	if err := checkMu(mu); err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	nMax, err := fillWork(x, m, work)
	if err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	p0, p1 := T(0), T(1)
	s1, s2 := Complex[T]{}, Complex[T]{}
	for n := 1; n <= nMax; n++ {
		order := T(n)
		if n >= 2 {
			p0, p1 = p1, (T(T(2*n-1)*mu*p1)-T(order*p0))/T(n-1)
		}
		tau := T(order*mu*p1) - T(T(n+1)*p0)
		c := T(float64(2*n+1) / float64(n*(n+1)))
		a, b := work[n-1], work[nMax+n-1]
		s1 = s1.Add(a.Scale(p1).Add(b.Scale(tau)).Scale(c))
		s2 = s2.Add(a.Scale(tau).Add(b.Scale(p1)).Scale(c))
	}
	if err := finiteComplex(s1); err != nil {
		return Complex[T]{}, Complex[T]{}, err
	}
	return s1, s2, finiteComplex(s2)
}

func scalarValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
