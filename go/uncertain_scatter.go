package mie

import "math"

type c64 = Complex[float64]

func cMulRe(a, b c64) float64 { return float64(a.Re*b.Re) - float64(a.Im*b.Im) }

var xmNames = []string{"x", "m_re", "m_im"}

// xmNear is the warning rule shared by the Rayleigh and anomalous diffraction forms.
func xmNear(f, u []float64, withModulus bool) *Warning {
	if w := near1("x", f[0], u[0], 0, inf, true); w != nil {
		return w
	}
	if w := near1("m_re", f[1], u[1], 0, inf, false); w != nil {
		return w
	}
	if w := near1("m_im", f[2], u[2], 0, inf, false); w != nil {
		return w
	}
	if withModulus {
		return near1("m", math.Hypot(f[1], f[2]), math.Hypot(u[1], u[2]), math.Inf(-1), maxIndexModulus, false)
	}
	return nil
}

// rayleighGradient returns d/d(x, m_re, m_im) of the Rayleigh output of the given kind
// (0 sca, 1 abs, 2 ext, 3 back, 4 ext second order).
func rayleighGradient(kind int, x, a, b float64) []float64 {
	m := NewComplex(a, b)
	w := m.Mul(m)
	den := NewComplex(w.Re+2, w.Im)
	k := NewComplex(w.Re-1, w.Im).Div(den)
	dkDw := NewComplex(3.0, 0).Div(den.Mul(den))
	wa := m.Scale(2)
	wb := NewComplex(-wa.Im, wa.Re)
	ka := dkDw.Mul(wa)
	kb := dkDw.Mul(wb)
	k2 := k.NormSqr()
	dk2 := func(d c64) float64 { return 2 * (float64(k.Re*d.Re) + float64(k.Im*d.Im)) }
	x2 := float64(x * x)
	x3 := float64(x2 * x)
	x4 := float64(x2 * x2)
	switch kind {
	case 0:
		return []float64{float64(32.0/3.0*x3) * k2, float64(8.0/3.0*x4) * dk2(ka), float64(8.0/3.0*x4) * dk2(kb)}
	case 1:
		return []float64{4 * k.Im, float64(4*x) * ka.Im, float64(4*x) * kb.Im}
	case 2:
		return []float64{
			float64(float64(32.0/3.0*x3)*k2) + 4*k.Im,
			float64(float64(8.0/3.0*x4)*dk2(ka)) + float64(float64(4*x)*ka.Im),
			float64(float64(8.0/3.0*x4)*dk2(kb)) + float64(float64(4*x)*kb.Im),
		}
	case 3:
		return []float64{float64(16*x3) * k2, float64(4*x4) * dk2(ka), float64(4*x4) * dk2(kb)}
	}
	return rayleighGradientSecondOrder(x, w, k, ka, kb, wa, wb)
}

func rayleighGradientSecondOrder(x float64, w, k, ka, kb, wa, wb c64) []float64 {
	x2 := float64(x * x)
	x3 := float64(x2 * x)
	x4 := float64(x2 * x2)
	w2 := w.Mul(w)
	p := w2.Add(w.Scale(27)).Add(ComplexReal(38.0))
	dp := func(dw c64) c64 { return w.Scale(2).Add(ComplexReal(27.0)).Mul(dw) }
	n := k.Mul(p)
	d := NewComplex(float64(2*w.Re)+3, 2*w.Im)
	q := n.Div(d)
	dq := func(dkk, dw c64) c64 {
		dn := dkk.Mul(p).Add(k.Mul(dp(dw)))
		dd := dw.Scale(2)
		return dn.Mul(d).Sub(n.Mul(dd)).Div(d.Mul(d))
	}
	c := ComplexReal(1.0).Add(q.Scale(x2 / 15.0))
	dcX := q.Scale(float64(2*x) / 15.0)
	dcA := dq(ka, wa).Scale(x2 / 15.0)
	dcB := dq(kb, wb).Scale(x2 / 15.0)
	kc := k.Mul(c)
	kSqRe := cMulRe(k, k)
	dsq := func(dkk c64) float64 { return 2 * cMulRe(k, dkk) }
	return []float64{
		float64(4*kc.Im) + float64(float64(4*x)*k.Mul(dcX).Im) + float64(float64(32.0/3.0*x3)*kSqRe),
		float64(float64(4*x)*ka.Mul(c).Add(k.Mul(dcA)).Im) + float64(float64(8.0/3.0*x4)*dsq(ka)),
		float64(float64(4*x)*kb.Mul(c).Add(k.Mul(dcB)).Im) + float64(float64(8.0/3.0*x4)*dsq(kb)),
	}
}

func rayleighSpec[T Float](kind int, plain func(x T, m Complex[T]) (T, error)) scalarSpec[T] {
	return scalarSpec[T]{
		names: xmNames,
		plain: func(v []T) (T, error) { return plain(v[0], NewComplex(v[1], v[2])) },
		grad:  func(f []float64) []float64 { return rayleighGradient(kind, f[0], f[1], f[2]) },
		warn:  func(f, u []float64) *Warning { return xmNear(f, u, true) },
	}
}

// RayleighQScaU is RayleighQSca with one Measured per input (x, m_re, m_im).
func RayleighQScaU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return rayleighSpec(0, RayleighQSca[T]).uncertain(x, mRe, mIm)
}

// RayleighQScaPropagate is RayleighQSca with slices (x, m_re, m_im), a correlation matrix and the gradient.
func RayleighQScaPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return rayleighSpec(0, RayleighQSca[T]).propagate(values, stdDevs, correlation)
}

// RayleighQAbsU is RayleighQAbs with one Measured per input (x, m_re, m_im).
func RayleighQAbsU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return rayleighSpec(1, RayleighQAbs[T]).uncertain(x, mRe, mIm)
}

// RayleighQAbsPropagate is RayleighQAbs with slices (x, m_re, m_im).
func RayleighQAbsPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return rayleighSpec(1, RayleighQAbs[T]).propagate(values, stdDevs, correlation)
}

// RayleighQExtU is RayleighQExt with one Measured per input (x, m_re, m_im).
func RayleighQExtU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return rayleighSpec(2, RayleighQExt[T]).uncertain(x, mRe, mIm)
}

// RayleighQExtPropagate is RayleighQExt with slices (x, m_re, m_im).
func RayleighQExtPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return rayleighSpec(2, RayleighQExt[T]).propagate(values, stdDevs, correlation)
}

// RayleighQBackU is RayleighQBack with one Measured per input (x, m_re, m_im).
func RayleighQBackU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return rayleighSpec(3, RayleighQBack[T]).uncertain(x, mRe, mIm)
}

// RayleighQBackPropagate is RayleighQBack with slices (x, m_re, m_im).
func RayleighQBackPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return rayleighSpec(3, RayleighQBack[T]).propagate(values, stdDevs, correlation)
}

// RayleighQExtSecondOrderU is RayleighQExtSecondOrder with one Measured per input (x, m_re, m_im).
func RayleighQExtSecondOrderU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return rayleighSpec(4, RayleighQExtSecondOrder[T]).uncertain(x, mRe, mIm)
}

// RayleighQExtSecondOrderPropagate is RayleighQExtSecondOrder with slices (x, m_re, m_im).
func RayleighQExtSecondOrderPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return rayleighSpec(4, RayleighQExtSecondOrder[T]).propagate(values, stdDevs, correlation)
}

// adaKPrime is the derivative of the anomalous diffraction kernel K.
func adaKPrime(w c64) c64 {
	if w.NormSqr() < 0.25 {
		term := NewComplex(1.0/3.0, 0)
		sum := term
		for j := 1; j < 60; j++ {
			f := -float64(j+2) / float64(float64(j)*float64(j+3))
			term = term.Mul(w)
			term = NewComplex(float64(term.Re*f), float64(term.Im*f))
			sum = sum.Add(term)
			if term.NormSqr() <= 1e-34*sum.NormSqr() {
				break
			}
		}
		return sum
	}
	mag := math.Exp(-w.Re)
	e := NewComplex(float64(mag*math.Cos(w.Im)), -float64(mag*math.Sin(w.Im)))
	one := ComplexReal(1.0)
	w2 := w.Mul(w)
	a := e.Div(w)
	b := e.Div(w2)
	c := e.Sub(one).Div(w2.Mul(w))
	return NewComplex(
		-(a.Re + float64(2*b.Re) + float64(2*c.Re)),
		-(a.Im + float64(2*b.Im) + float64(2*c.Im)),
	)
}

func adaExtSpec[T Float]() scalarSpec[T] {
	return scalarSpec[T]{
		names: xmNames,
		plain: func(v []T) (T, error) { return AnomalousDiffractionQExt(v[0], NewComplex(v[1], v[2])) },
		grad: func(f []float64) []float64 {
			x, re, im := f[0], f[1], f[2]
			w := NewComplex(float64(2*x)*im, -(float64(2*x) * (re - 1)))
			k := adaKPrime(w)
			return []float64{
				float64(4*(float64(k.Re*w.Re)-float64(k.Im*w.Im))) / x,
				float64(8*x) * k.Im,
				float64(8*x) * k.Re,
			}
		},
		warn: func(f, u []float64) *Warning { return xmNear(f, u, false) },
	}
}

// AnomalousDiffractionQExtU is AnomalousDiffractionQExt with one Measured per input (x, m_re, m_im).
func AnomalousDiffractionQExtU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return adaExtSpec[T]().uncertain(x, mRe, mIm)
}

// AnomalousDiffractionQExtPropagate is AnomalousDiffractionQExt with slices (x, m_re, m_im).
func AnomalousDiffractionQExtPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return adaExtSpec[T]().propagate(values, stdDevs, correlation)
}

func adaAbsSpec[T Float]() scalarSpec[T] {
	return scalarSpec[T]{
		names: xmNames,
		plain: func(v []T) (T, error) { return AnomalousDiffractionQAbs(v[0], NewComplex(v[1], v[2])) },
		grad: func(f []float64) []float64 {
			x, im := f[0], f[2]
			k := adaKPrime(ComplexReal(float64(4*x) * im))
			return []float64{float64(8*im) * k.Re, 0, float64(8*x) * k.Re}
		},
		warn: func(f, u []float64) *Warning { return xmNear(f, u, false) },
	}
}

// AnomalousDiffractionQAbsU is AnomalousDiffractionQAbs with one Measured per input (x, m_re, m_im).
func AnomalousDiffractionQAbsU[T Float](x, mRe, mIm Measured[T]) (Uncertain[T], error) {
	return adaAbsSpec[T]().uncertain(x, mRe, mIm)
}

// AnomalousDiffractionQAbsPropagate is AnomalousDiffractionQAbs with slices (x, m_re, m_im).
func AnomalousDiffractionQAbsPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return adaAbsSpec[T]().propagate(values, stdDevs, correlation)
}
