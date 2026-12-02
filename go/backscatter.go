package mie

import "math"

// QBack returns dimensionless radar backscatter efficiency |sum (2n+1)(-1)^n(a_n-b_n)|^2/x^2.
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means a nonfinite result.
func QBack[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	back, _, err := backscatterSums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(back.NormSqr() / (x * x))
}

// LidarRatio returns extinction divided by differential backscatter, in steradians: 8 pi sum (2n+1) Re(a_n+b_n)/|sum (2n+1)(-1)^n(a_n-b_n)|^2.
// InvalidInputError checks dimensionless x, m, then work (at least WorkLen(x)); NoValueError means zero backscatter or a nonfinite result.
func LidarRatio[T Float](x T, m Complex[T], work []Complex[T]) (T, error) {
	back, ext, err := backscatterSums(x, m, work)
	if err != nil {
		return 0, err
	}
	return scalarValue(8 * T(math.Pi) * ext / back.NormSqr())
}

func backscatterSums[T Float](x T, m Complex[T], work []Complex[T]) (Complex[T], T, error) {
	nMax, err := fillWork(x, m, work)
	if err != nil {
		return Complex[T]{}, 0, err
	}
	ext, back := T(0), Complex[T]{}
	for n := 1; n <= nMax; n++ {
		c, sign := T(2*n+1), T(-1)
		a, b := work[n-1], work[nMax+n-1]
		ext += T(c * (a.Re + b.Re))
		if n%2 == 0 {
			sign = 1
		}
		back = back.Add(a.Sub(b).Scale(c * sign))
	}
	return back, ext, nil
}
