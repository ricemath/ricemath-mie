package mie

import "math"

func efficiencySums[T Float](x T, m Complex[T], work []Complex[T]) (T, T, error) {
	n, err := fillWork(x, m, work)
	if err != nil {
		return 0, 0, err
	}
	ext, sca := T(0), T(0)
	for i := 0; i < n; i++ {
		a, b := work[i], work[n+i]
		c := T(2*(i+1) + 1)
		ext += T(c * (a.Re + b.Re))
		sca += T(c * (a.NormSqr() + b.NormSqr()))
	}
	return ext, sca, nil
}

// QExt returns dimensionless extinction efficiency (2/x²) sum (2n+1) Re(a_n+b_n).
// It checks finite x in [2^-20, 1e4], then finite nonnegative parts of m with
// 0 < |m| <= 1000, then WorkLen(x) workspace.
// Errors: InvalidInputError names x, m or work; NoValueError means a nonfinite result.
func QExt[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	ext, _, err := efficiencySums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(2 * ext / (x * x))
}

// QSca returns dimensionless scattering efficiency (2/x²) sum (2n+1)(|a_n|²+|b_n|²).
// Input checks follow QExt. Errors: InvalidInputError names x, m or work;
// NoValueError means a nonfinite result.
func QSca[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	_, sca, err := efficiencySums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(2 * sca / (x * x))
}

// QAbs returns dimensionless absorption efficiency 2(s_ext-s_sca)/x².
// Real indices may give small negative roundoff. Input checks follow QExt.
// Errors: InvalidInputError names x, m or work; NoValueError means a nonfinite result.
func QAbs[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	ext, sca, err := efficiencySums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(2 * (ext - sca) / (x * x))
}

// SingleScatteringAlbedo returns dimensionless QSca/QExt, bounded to [0,1].
// Input checks follow QExt. Errors: InvalidInputError names x, m or work;
// NoValueError means zero extinction, an index equal to one, or a nonfinite ratio.
func SingleScatteringAlbedo[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	ext, sca, err := efficiencySums(x, m, work)
	if err != nil {
		return 0, err
	}
	if m.Re == 1 && m.Im == 0 {
		return 0, &NoValueError{Reason: "the result is not finite"}
	}
	a, err := scalarValue(sca / ext)
	if err != nil {
		return 0, err
	}
	return fmin(fmax(a, 0), 1), nil
}

// MeanQExt returns dimensionless area-weighted sum(w x² QExt)/sum(w x²).
// Checks: nonempty xs, equal weights length, valid xs, finite nonnegative weights,
// m, then WorkLen(max(xs)) workspace. Errors: InvalidInputError names xs, weights,
// x, m or work; NoValueError means all-zero weights or a nonfinite result.
func MeanQExt[T Float](xs, weights []T, m Complex[T], work []Complex[T]) (T, error) {
	return meanEfficiency(xs, weights, m, work, QExt[T])
}

// MeanQSca returns dimensionless sum(w x² QSca)/sum(w x²).
// Checks and errors follow MeanQExt: InvalidInputError for xs, weights, x, m or
// work; NoValueError for all-zero weights or a nonfinite result.
func MeanQSca[T Float](xs, weights []T, m Complex[T], work []Complex[T]) (T, error) {
	return meanEfficiency(xs, weights, m, work, QSca[T])
}

// MeanQAbs returns dimensionless sum(w x² QAbs)/sum(w x²).
// Checks and errors follow MeanQExt: InvalidInputError for xs, weights, x, m or
// work; NoValueError for all-zero weights or a nonfinite result.
func MeanQAbs[T Float](xs, weights []T, m Complex[T], work []Complex[T]) (T, error) {
	return meanEfficiency(xs, weights, m, work, QAbs[T])
}

func meanEfficiency[T Float](xs, weights []T, m Complex[T], work []Complex[T], q func(T, Complex[T], []Complex[T]) (T, error)) (T, error) {
	if err := checkLen("xs", len(xs), 1); err != nil {
		return 0, err
	}
	if len(xs) != len(weights) {
		return 0, &InvalidInputError{Name: "weights", Reason: "must have the same length as xs"}
	}
	maxX := T(0)
	for _, x := range xs {
		if err := checkX(x); err != nil {
			return 0, err
		}
		maxX = fmax(maxX, x)
	}
	maxW := T(0)
	for _, w := range weights {
		if err := checkNonNegative("weights", w); err != nil {
			return 0, err
		}
		maxW = fmax(maxW, w)
	}
	if err := checkM(m); err != nil {
		return 0, err
	}
	need, err := WorkLen(maxX)
	if err != nil {
		return 0, err
	}
	if err := checkLen("work", len(work), need); err != nil {
		return 0, err
	}
	if maxW == 0 {
		return 0, &NoValueError{Reason: "all weights are zero"}
	}
	numerator, denominator := T(0), T(0)
	for i, x := range xs {
		w := weights[i]
		if w == 0 {
			continue
		}
		y, err := q(x, m, work)
		if err != nil {
			return 0, err
		}
		if len(xs) == 1 {
			return scalarValue(y)
		}
		area := T((w/maxW)*x) * x
		numerator += T(area * y)
		denominator += area
	}
	return scalarValue(numerator / denominator)
}

func adaK[T Float](w Complex[T]) Complex[T] {
	if w.NormSqr() < T(0.25) {
		term := NewComplex(w.Re/3, w.Im/3)
		sum := term
		for j := 1; j < 60; j++ {
			f := T(-float64(j+2) / (float64(j+1) * float64(j+3)))
			term = term.Mul(w).Scale(f)
			sum = sum.Add(term)
			if term.NormSqr() <= T(epsilon[T]()*epsilon[T]())*sum.NormSqr() {
				break
			}
		}
		return sum
	}
	mag := T(math.Exp(-float64(w.Re)))
	e := NewComplex(mag*cos(w.Im), -(mag * sin(w.Im)))
	return ComplexReal(T(0.5)).Add(e.Div(w)).Add(e.Sub(ComplexReal(T(1))).Div(w.Mul(w)))
}

// AnomalousDiffractionQExt returns dimensionless 4 Re K(2x(m.im-i(m.re-1))),
// where K(w)=1/2+exp(-w)/w+(exp(-w)-1)/w², for a large soft sphere.
// The approximation regime is not checked. Checks: finite positive x, then m.
// Errors: InvalidInputError names x or m; NoValueError means a nonfinite result.
func AnomalousDiffractionQExt[T Float](x T, m Complex[T]) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	if err := checkM(m); err != nil {
		return 0, err
	}
	s := 2 * x
	w := NewComplex(s*m.Im, -(s * (m.Re - 1)))
	return scalarValue(4 * adaK(w).Re)
}

// AnomalousDiffractionQAbs returns dimensionless 2 K(4 x m.im), for a large soft
// sphere, and zero for real m. K is defined by AnomalousDiffractionQExt.
// The approximation regime is not checked. Checks: finite positive x, then m.
// Errors: InvalidInputError names x or m; NoValueError means a nonfinite result.
func AnomalousDiffractionQAbs[T Float](x T, m Complex[T]) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	if err := checkM(m); err != nil {
		return 0, err
	}
	w := T(4*x) * m.Im
	return scalarValue(2 * adaK(ComplexReal(w)).Re)
}
