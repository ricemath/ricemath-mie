package mie

import (
	"math"
	"testing"
)

func TestBesselStartIndexRule(t *testing.T) {
	for _, tc := range []struct {
		n    int
		z    float64
		want int
	}{{10, 0, 26}, {10, 1, 34}, {3, 27, 67}} {
		if got := startIndex(tc.n, tc.z); got != tc.want {
			t.Fatal(got, tc.want)
		}
	}
}

func TestBesselFirstOrderAgainstClosedForm(t *testing.T) {
	for _, x := range []float64{0.5, 2, 7.5} {
		out, realOut := make([]Complex[float64], 3), make([]Complex[float64], 3)
		logDerivative(ComplexReal(x), out)
		logDerivativeReal(x, 0, realOut)
		want := 1/(1/x-math.Cos(x)/math.Sin(x)) - 1/x
		if math.Abs(out[0].Re-want) >= 1e-14 || out[0].Im != 0 || math.Abs(realOut[0].Re-want) >= 1e-14 {
			t.Fatal(x, out, realOut, want)
		}
	}
	out := []Complex[float64]{NewComplex(7.0, 8.0), NewComplex(9.0, 10.0)}
	logDerivativeReal(1.0, 1, out)
	if out[0] != NewComplex(7.0, 8.0) || out[1].Im != 10 {
		t.Fatal("preserve lower orders and imaginary parts", out)
	}
}

func TestBesselLargeImaginaryArgument(t *testing.T) {
	out := make([]Complex[float32], 2)
	logDerivative(NewComplex(float32(1), float32(200)), out)
	if abs(out[0].Re) >= 1e-2 || abs(out[0].Im+1) >= 1e-2 {
		t.Fatal(out)
	}
}
