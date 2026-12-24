package mie_test

import (
	"fmt"

	"ricemath.com/mie"
)

// ExampleSizeParameterU shows the plain call and the uncertain call side by side.
func ExampleSizeParameterU() {
	plain, err := mie.SizeParameter(0.5, 0.55, 1.33)
	if err != nil {
		panic(err)
	}
	radius, err := mie.NewMeasured(0.5, 0.005)
	if err != nil {
		panic(err)
	}
	wavelength, err := mie.NewMeasured(0.55, 0.001)
	if err != nil {
		panic(err)
	}
	u, err := mie.SizeParameterU(radius, wavelength, mie.Exact(1.33))
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain = %.6f\nvalue = %.6f\nstd_dev = %.6f\n", plain, u.Value, u.StdDev)
	// Output:
	// plain = 7.596942
	// value = 7.596942
	// std_dev = 0.077215
}
