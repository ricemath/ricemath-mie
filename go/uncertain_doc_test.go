package mie_test

import (
	"fmt"

	"ricemath.com/mie"
)

// ExampleSizeParameterU shows the plain call and the uncertain call side by side.
func ExampleSizeParameterU() {
	plain, _ := mie.SizeParameter(0.5, 0.55, 1.33)
	radius, _ := mie.NewMeasured(0.5, 0.005)
	wavelength, _ := mie.NewMeasured(0.55, 0.001)
	u, _ := mie.SizeParameterU(radius, wavelength, mie.Exact(1.33))
	fmt.Printf("plain = %.6f\nvalue = %.6f\nstd_dev = %.6f\n", plain, u.Value, u.StdDev)
	// Output:
	// plain = 7.596942
	// value = 7.596942
	// std_dev = 0.077215
}
