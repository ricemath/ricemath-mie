package mie

import "math"

func nMax[T Float](x T) int {
	v := float64(x)
	return int(math.Floor(v + float64(8*math.Cbrt(v)) + 3))
}

// Terms returns floor(x + 8 cbrt(x) + 3), evaluated in float64, for the
// dimensionless size parameter x. InvalidInputError names x unless finite
// and in [2^-20, 1e4]. The result is a dimensionless series term count.
func Terms[T Float](x T) (int, error) {
	if err := checkX(x); err != nil {
		return 0, err
	}
	return nMax(x), nil
}

// WorkLen returns 2*Terms(x), a count of complex work elements for dimensionless
// x. InvalidInputError names x when it is nonfinite or outside [2^-20, 1e4].
func WorkLen[T Float](x T) (int, error) {
	n, e := Terms(x)
	return 2 * n, e
}

// Coefficients writes dimensionless a_n and b_n for a sphere with dimensionless
// size x and relative index m. For D=psi′(mx)/psi(mx), xi=psi-i chi, and u=n/x,
// a=((D/m+u)psi-psi_prev)/((D/m+u)xi-xi_prev); b replaces D/m with m D.
// InvalidInputError checks x, m, a, b in that order; each slice needs Terms(x)
// elements. Returns the count and leaves elements after it unchanged.
func Coefficients[T Float](x T, m Complex[T], a, b []Complex[T]) (int, error) {
	n, e := coefficientInputs(x, m, "a", "b", len(a), len(b))
	if e != nil {
		return 0, e
	}
	fill(x, m, a[:n], b[:n])
	return n, nil
}

func coefficientInputs[T Float](x T, m Complex[T], first, second string, a, b int) (int, error) {
	if e := checkX(x); e != nil {
		return 0, e
	}
	if e := checkM(m); e != nil {
		return 0, e
	}
	n := nMax(x)
	if e := checkLen(first, a, n); e != nil {
		return 0, e
	}
	if e := checkLen(second, b, n); e != nil {
		return 0, e
	}
	return n, nil
}

func fillWork[T Float](x T, m Complex[T], work []Complex[T]) (int, error) {
	if e := checkX(x); e != nil {
		return 0, e
	}
	if e := checkM(m); e != nil {
		return 0, e
	}
	n := nMax(x)
	if e := checkLen("work", len(work), 2*n); e != nil {
		return 0, e
	}
	fill(x, m, work[:n], work[n:2*n])
	return n, nil
}

func fill[T Float](x T, m Complex[T], a, b []Complex[T]) {
	logDerivative(m.Scale(x), a)
	up := int(math.Floor(float64(x)))
	if up < len(a) {
		logDerivativeReal(x, up, b)
	}
	s, c := sin(x), cos(x)
	p0, h0 := s, c
	p1, h1 := s/x-c, c/x+s
	for n := 1; n <= len(a); n++ {
		nt := T(n)
		if n >= 2 {
			k := T(2*n-1) / x
			p2 := p1 / (b[n-1].Re + nt/x)
			if n <= up {
				p2 = T(k*p1) - p0
			}
			h0, h1 = h1, T(k*h1)-h0
			p0, p1 = p1, p2
		} else if up < 1 {
			p1 = p0 / (b[0].Re + 1/x)
		}
		xi, prev := NewComplex(p1, -h1), NewComplex(p0, -h0)
		nx, dn := ComplexReal(nt/x), a[n-1]
		da, db := dn.Div(m).Add(nx), m.Mul(dn).Add(nx)
		pc := ComplexReal(p0)
		a[n-1] = da.Scale(p1).Sub(pc).Div(da.Mul(xi).Sub(prev))
		b[n-1] = db.Scale(p1).Sub(pc).Div(db.Mul(xi).Sub(prev))
	}
}

// InternalCoefficients writes dimensionless internal field coefficients for
// dimensionless x and m: c=i m/[psi(mx)(xi′-m D xi)] and
// d=i m/[psi(mx)(m xi′-D xi)], with D=psi′(mx)/psi(mx), xi=psi-i chi.
// InvalidInputError checks x, m, c, d in order; slices need Terms(x) elements.
// NoValueError means an intermediate or result is nonfinite (including sin(mx)
// overflow). Scratch values may remain on that error; extra elements never change.
func InternalCoefficients[T Float](x T, m Complex[T], c, d []Complex[T]) (int, error) {
	nm, e := coefficientInputs(x, m, "c", "d", len(c), len(d))
	if e != nil {
		return 0, e
	}
	z := m.Scale(x)
	up := int(math.Floor(float64(x)))
	pm, e := internalStart(x, z, c[:nm], d[:nm], up)
	if e != nil {
		return 0, e
	}
	s, co := sin(x), cos(x)
	p0, h0 := s, co
	p1, h1 := s/x-co, co/x+s
	im := NewComplex(-m.Im, m.Re)
	for n := 1; n <= nm; n++ {
		nt := T(n)
		if n >= 2 {
			k := T(2*n-1) / x
			p2 := p1 / (d[n-1].Re + nt/x)
			if n <= up {
				p2 = T(k*p1) - p0
			}
			p0, p1 = p1, p2
			h0, h1 = h1, T(k*h1)-h0
		} else if up < 1 {
			p1 = p0 / (d[0].Re + 1/x)
		}
		dn := c[n-1]
		pm = pm.Div(dn.Add(ComplexReal(nt).Div(z)))
		if e = finiteComplex(pm); e != nil {
			return 0, e
		}
		xi := NewComplex(p1, -h1)
		if e = finiteComplex(xi); e != nil {
			return 0, e
		}
		dx := NewComplex(p0, -h0).Sub(xi.Scale(nt / x))
		dc, dd := pm.Mul(dx.Sub(m.Mul(dn).Mul(xi))), pm.Mul(m.Mul(dx).Sub(dn.Mul(xi)))
		if e = finiteComplex(dc); e != nil {
			return 0, e
		}
		if e = finiteComplex(dd); e != nil {
			return 0, e
		}
		c[n-1] = im.Div(dc)
		if e = finiteComplex(c[n-1]); e != nil {
			return 0, e
		}
		d[n-1] = im.Div(dd)
		if e = finiteComplex(d[n-1]); e != nil {
			return 0, e
		}
	}
	return nm, nil
}

func finiteComplex[T Float](v Complex[T]) error {
	if !v.IsFinite() {
		return &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return nil
}

func internalStart[T Float](x T, z Complex[T], c, d []Complex[T], up int) (Complex[T], error) {
	logDerivative(z, c)
	logDerivativeReal(x, up, d)
	pm := NewComplex(sin(z.Re)*T(math.Cosh(float64(z.Im))), cos(z.Re)*T(math.Sinh(float64(z.Im))))
	return pm, finiteComplex(pm)
}
