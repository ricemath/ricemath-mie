package mie

import "testing"

func TestBesselStartIndexRule(t *testing.T) {
	if startIndex(10, 0) != 26 || startIndex(10, 1) != 34 || startIndex(3, 27) != 67 {
		t.Fatal("start index")
	}
}
