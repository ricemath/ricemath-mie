package mie

import "testing"

func TestBesselStartIndexRuleAndLargeImaginaryArgument(t *testing.T) {
	if startIndex(10, 0) != 26 || startIndex(10, 1) != 34 || startIndex(3, 27) != 67 {
		t.Fatal("start index")
	}
	out := make([]Complex[float32], 2)
	logDerivative(NewComplex(float32(1), float32(200)), out)
	if abs(out[0].Re) >= 1e-2 || abs(out[0].Im+1) >= 1e-2 {
		t.Fatal(out)
	}
}
