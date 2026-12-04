package mie

// Complex represents Re + i Im. Parts share the caller-chosen unit (indices are
// dimensionless). Arithmetic returns IEEE values, including NaN and infinity;
// it returns no errors and performs no domain checks.
type Complex[T Float] struct {
	// Re is the real part, in the unit of the complex value.
	Re T
	// Im is the imaginary part, in the unit of the complex value.
	Im T
}

// NewComplex returns re + i im, preserving units; it returns no errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// ComplexReal returns re + i 0, preserving units; it returns no errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, T(0)) }

// Conj returns Re - i Im, preserving units; it returns no errors.
func (p Complex[T]) Conj() Complex[T] { return NewComplex(p.Re, -p.Im) }

// NormSqr returns Re^2 + Im^2 in squared input units; overflow is not an error.
func (p Complex[T]) NormSqr() T { return T(p.Re*p.Re) + T(p.Im*p.Im) }

// Abs returns hypot(Re, Im) in input units; overflow is not an error.
func (p Complex[T]) Abs() T { return hypot(p.Re, p.Im) }

// Scale returns (Re*s, Im*s) in input units times s units; it returns no errors.
func (p Complex[T]) Scale(s T) Complex[T] { return NewComplex(p.Re*s, p.Im*s) }

// IsFinite reports whether both parts are finite, independent of units; no errors.
func (p Complex[T]) IsFinite() bool { return isFinite(p.Re) && isFinite(p.Im) }

// Add returns p + q in their shared units; it returns no errors.
func (p Complex[T]) Add(q Complex[T]) Complex[T] { return NewComplex(p.Re+q.Re, p.Im+q.Im) }

// Sub returns p - q in their shared units; it returns no errors.
func (p Complex[T]) Sub(q Complex[T]) Complex[T] { return NewComplex(p.Re-q.Re, p.Im-q.Im) }

// Mul returns p*q in product units; it returns no errors.
func (p Complex[T]) Mul(q Complex[T]) Complex[T] {
	return NewComplex(T(p.Re*q.Re)-T(p.Im*q.Im), T(p.Re*q.Im)+T(p.Im*q.Re))
}

// Div returns p/q in quotient units using Smith division; it returns no errors,
// including for a zero divisor. It avoids forming the squares of divisor parts.
func (p Complex[T]) Div(q Complex[T]) Complex[T] {
	if abs(q.Re) >= abs(q.Im) {
		r := q.Im / q.Re
		d := q.Re + T(q.Im*r)
		return NewComplex((p.Re+T(p.Im*r))/d, (p.Im-T(p.Re*r))/d)
	}
	r := q.Re / q.Im
	d := T(q.Re*r) + q.Im
	return NewComplex((T(p.Re*r)+p.Im)/d, (T(p.Im*r)-p.Re)/d)
}

// Neg returns -p, preserving units; it returns no errors.
func (p Complex[T]) Neg() Complex[T] { return NewComplex(-p.Re, -p.Im) }
