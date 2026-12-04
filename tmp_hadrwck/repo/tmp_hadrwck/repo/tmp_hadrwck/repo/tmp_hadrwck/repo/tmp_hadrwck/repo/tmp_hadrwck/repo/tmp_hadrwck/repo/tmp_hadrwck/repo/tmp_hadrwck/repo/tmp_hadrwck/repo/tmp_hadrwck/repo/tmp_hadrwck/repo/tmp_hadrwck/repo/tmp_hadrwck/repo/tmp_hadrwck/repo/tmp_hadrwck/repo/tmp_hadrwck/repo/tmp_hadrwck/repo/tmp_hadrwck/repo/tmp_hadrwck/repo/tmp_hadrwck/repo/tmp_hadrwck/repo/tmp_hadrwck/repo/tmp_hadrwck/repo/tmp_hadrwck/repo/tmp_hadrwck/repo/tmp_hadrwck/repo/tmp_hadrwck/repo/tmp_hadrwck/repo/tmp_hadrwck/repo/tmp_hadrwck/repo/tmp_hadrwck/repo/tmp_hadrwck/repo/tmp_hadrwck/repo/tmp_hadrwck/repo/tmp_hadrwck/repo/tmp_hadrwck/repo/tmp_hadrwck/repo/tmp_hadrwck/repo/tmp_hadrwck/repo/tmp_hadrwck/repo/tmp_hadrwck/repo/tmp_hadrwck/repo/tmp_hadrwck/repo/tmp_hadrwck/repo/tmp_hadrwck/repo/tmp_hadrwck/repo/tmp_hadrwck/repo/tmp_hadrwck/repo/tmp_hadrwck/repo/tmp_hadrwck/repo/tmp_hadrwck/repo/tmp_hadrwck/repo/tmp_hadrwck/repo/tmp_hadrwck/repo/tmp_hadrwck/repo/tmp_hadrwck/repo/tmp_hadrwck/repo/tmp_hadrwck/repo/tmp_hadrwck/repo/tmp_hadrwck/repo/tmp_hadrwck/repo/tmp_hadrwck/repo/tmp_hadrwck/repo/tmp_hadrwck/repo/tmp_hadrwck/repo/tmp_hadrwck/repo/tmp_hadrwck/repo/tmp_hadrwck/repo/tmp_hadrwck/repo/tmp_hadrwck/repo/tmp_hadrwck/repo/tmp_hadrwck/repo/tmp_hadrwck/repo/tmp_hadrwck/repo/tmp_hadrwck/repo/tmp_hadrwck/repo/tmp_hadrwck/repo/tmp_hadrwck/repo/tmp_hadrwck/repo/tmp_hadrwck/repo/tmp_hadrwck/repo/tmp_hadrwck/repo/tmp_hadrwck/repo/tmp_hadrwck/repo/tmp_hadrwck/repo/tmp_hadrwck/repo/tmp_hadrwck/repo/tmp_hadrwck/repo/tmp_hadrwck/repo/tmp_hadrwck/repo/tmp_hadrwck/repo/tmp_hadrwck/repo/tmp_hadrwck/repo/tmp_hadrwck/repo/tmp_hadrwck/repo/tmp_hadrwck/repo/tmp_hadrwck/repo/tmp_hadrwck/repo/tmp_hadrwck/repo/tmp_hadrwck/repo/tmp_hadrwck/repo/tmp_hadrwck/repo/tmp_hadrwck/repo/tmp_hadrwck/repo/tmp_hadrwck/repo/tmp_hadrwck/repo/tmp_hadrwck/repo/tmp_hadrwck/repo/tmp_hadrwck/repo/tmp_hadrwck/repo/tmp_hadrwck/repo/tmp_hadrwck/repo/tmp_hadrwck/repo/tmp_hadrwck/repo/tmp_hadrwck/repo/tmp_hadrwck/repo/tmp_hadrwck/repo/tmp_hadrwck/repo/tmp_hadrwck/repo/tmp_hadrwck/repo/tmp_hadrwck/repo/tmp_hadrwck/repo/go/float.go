package mie

import "math"

const (
	minSizeParameter = 1.0 / 1048576.0
	maxSizeParameter = 1e4
	maxIndexModulus  = 1000.0
)

// Abs, comparisons and flags match Rust exactly for either precision. Float64
// widening is exact; narrowing rounds to the target type. Sqrt is correctly
// rounded, including float32 after conversion, and matches the Rust libm result.
// Cbrt, sin, cos and hypot use Go algorithms rather than Rust libm; float32
// computes in float64 before rounding. Agreement for these operations is within
// fixture tolerances, not bitwise.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func checkX[T Float](x T) error {
	v := float64(x)
	if isFinite(v) && v >= minSizeParameter && v <= maxSizeParameter {
		return nil
	}
	return &InvalidInputError{Name: "x", Reason: "must be finite and between 2^-20 and 1e4"}
}

func checkM[T Float](m Complex[T]) error {
	re, im := float64(m.Re), float64(m.Im)
	modulus := math.Hypot(re, im)
	if isFinite(re) && isFinite(im) && re >= 0 && im >= 0 && modulus > 0 && modulus <= maxIndexModulus {
		return nil
	}
	return &InvalidInputError{Name: "m", Reason: "both parts must be finite and at least 0, the modulus greater than 0 and at most 1000"}
}

func checkMu[T Float](mu T) error {
	if isFinite(mu) && mu >= -1 && mu <= 1 {
		return nil
	}
	return &InvalidInputError{Name: "mu", Reason: "must be finite and between -1 and 1"}
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
}

func checkLen(name string, length, need int) error {
	if length >= need {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "is shorter than the stated rule (see work_len)"}
}
