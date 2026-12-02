package mie

import "math"

// PhaseFunction returns p(mu) = (|S1|²+|S2|²)/(4 pi s_sca), in sr⁻¹,
// where s_sca = sum (2n+1)(|a_n|²+|b_n|²). Its sphere integral is one.
// Errors: InvalidInputError for x, m, mu outside [-1,1], then short work,
// in that order; NoValueError for zero scattering or a nonfinite result.
func PhaseFunction[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error) {
	s1, s2, err := amplitudes(x, m, mu, work)
	if err != nil {
		return 0, err
	}
	i1, i2 := s1.NormSqr(), s2.NormSqr()
	n, err := Terms(x)
	if err != nil {
		return 0, err
	}
	sca := T(0)
	for order := 1; order <= n; order++ {
		a, b := work[order-1], work[n+order-1]
		sca += T(T(2*order+1) * (a.NormSqr() + b.NormSqr()))
	}
	return scalarValue((i1 + i2) / (T(4) * T(math.Pi) * sca))
}

// LinearPolarization returns dimensionless -S12/S11 = (|S1|²-|S2|²)/(|S1|²+|S2|²).
// Positive values mean polarization perpendicular to the scattering plane.
// Errors: InvalidInputError for x, m, mu outside [-1,1], then short work,
// in that order; NoValueError for zero intensity or a nonfinite result.
func LinearPolarization[T Float](x T, m Complex[T], mu T, work []Complex[T]) (T, error) {
	s1, s2, err := amplitudes(x, m, mu, work)
	if err != nil {
		return 0, err
	}
	i1, i2 := s1.NormSqr(), s2.NormSqr()
	return scalarValue((i1 - i2) / (i1 + i2))
}

// HenyeyGreensteinPhase returns (1-g²)/(4 pi (1+g²-2g mu)^(3/2)), in sr⁻¹.
// Errors: InvalidInputError for nonfinite g or |g| >= 1, then nonfinite mu
// or |mu| > 1; NoValueError for a nonfinite result.
func HenyeyGreensteinPhase[T Float](g T, mu T) (T, error) {
	if err := checkG(g); err != nil {
		return 0, err
	}
	if err := checkMu(mu); err != nil {
		return 0, err
	}
	d := T((1-g)*(1-g)) + T(2*g*(1-mu))
	return scalarValue((1 - T(g*g)) / (T(4) * T(math.Pi) * d * sqrt(d)))
}

// HenyeyGreensteinSample returns the dimensionless inverse-CDF cosine
// (1+g²-((1-g²)/(1-g+2gu))²)/(2g), using v+1.5g(1-v²), v=2u-1,
// for |g| < 0.001. Endpoints u=0 and u=1 return -1 and 1.
// Errors: InvalidInputError for nonfinite g or |g| >= 1, then nonfinite u
// or u outside [0,1]; NoValueError for a nonfinite result.
func HenyeyGreensteinSample[T Float](g T, u T) (T, error) {
	if err := checkG(g); err != nil {
		return 0, err
	}
	if err := checkU(u); err != nil {
		return 0, err
	}
	if u == 0 {
		return -1, nil
	}
	if u == 1 {
		return 1, nil
	}
	v := T(2*u) - 1
	g2 := g * g
	if abs(g) < T(0.001) {
		return scalarValue(v + T(T(1.5)*g*(1-T(v*v))))
	}
	denominator := (1 - g) + T(2*g*u)
	ratio := (1 - g2) / denominator
	return scalarValue(((1 + g2) - T(ratio*ratio)) / (2 * g))
}

// RayleighPhase returns 3(1+mu²)/(16 pi), in sr⁻¹, normalized over the sphere.
// Errors: InvalidInputError for nonfinite mu or |mu| > 1;
// NoValueError for a nonfinite result.
func RayleighPhase[T Float](mu T) (T, error) {
	if err := checkMu(mu); err != nil {
		return 0, err
	}
	result := T(3) * (1 + T(mu*mu)) / (T(16) * T(math.Pi))
	return scalarValue(result)
}

// RayleighPhaseSample returns the dimensionless cosine solving mu³+3mu=4(2u-1).
// Errors: InvalidInputError for nonfinite u or u outside [0,1];
// NoValueError for a nonfinite result.
func RayleighPhaseSample[T Float](u T) (T, error) {
	if err := checkU(u); err != nil {
		return 0, err
	}
	q := T(4) * (T(2*u) - 1)
	if q == 0 {
		return 0, nil
	}
	aq := abs(q)
	w := cbrt(sqrt(T(aq*aq*T(0.25))+1) + T(aq*T(0.5)))
	mu := aq / (T(w*w) + 1 + 1/(w*w))
	if q < 0 {
		mu = -mu
	}
	return scalarValue(mu)
}

func checkG[T Float](g T) error {
	if !isFinite(g) || g <= -1 || g >= 1 {
		return &InvalidInputError{Name: "g", Reason: "must be finite and strictly between -1 and 1"}
	}
	return nil
}

func checkU[T Float](u T) error {
	if !isFinite(u) || u < 0 || u > 1 {
		return &InvalidInputError{Name: "u", Reason: "must be finite and between 0 and 1"}
	}
	return nil
}
