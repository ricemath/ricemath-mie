package mie_test

import (
	"errors"
	"fmt"

	mie "github.com/ricemath/ricemath-mie-rust/go"
)

func ExampleTerms() {
	// docs:start
	n, err := mie.Terms(9.999999974752427e-07)
	if err != nil {
		panic(err)
	}
	fmt.Printf("terms = %d\n", n)
	// docs:end

	// Output:
	// terms = 3
}

func ExampleForwardAmplitude() {
	// values.tsv has no forward_amplitude row; use its first amplitude_s1 row at mu=1.
	x, m := 9.999999974752427e-07, mie.NewComplex(1.3300000429153442, 0.0)
	n, err := mie.WorkLen(x)
	if err != nil {
		panic(err)
	}
	value, err := mie.ForwardAmplitude(x, m, make([]mie.Complex[float64], n))
	if err != nil {
		panic(err)
	}
	fmt.Printf("forward_amplitude = %.10g %.10g\n", value.Re, value.Im)
	// Output:
	// forward_amplitude = 2.774721056e-38 -2.040118032e-19
}

func ExampleQExt() {
	x, m := 9.999999974752427e-07, mie.NewComplex(1.3300000429153442, 0.0)
	n, err := mie.WorkLen(x)
	if err != nil {
		panic(err)
	}
	value, err := mie.QExt(x, m, make([]mie.Complex[float64], n))
	if err != nil {
		panic(err)
	}
	fmt.Printf("q_ext = %.10g\n", value)
	// Output:
	// q_ext = 1.109888428e-25
}

func ExampleMuellerS11() {
	x, m := 9.999999974752427e-07, mie.NewComplex(1.3300000429153442, 0.0)
	n, err := mie.WorkLen(x)
	if err != nil {
		panic(err)
	}
	value, err := mie.MuellerS11(x, m, 1.0, make([]mie.Complex[float64], n))
	if err != nil {
		panic(err)
	}
	fmt.Printf("mueller_s11 = %.10g\n", value)
	// Output:
	// mueller_s11 = 4.162081584e-38
}

func Example_errors() {
	// docs:start
	_, err := mie.Terms(0.0)
	fmt.Printf("invalid input = %t\n", errors.Is(err, mie.ErrInvalidInput))
	var detail *mie.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument = %s\nreason = %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error = %v\n", err)
	// docs:end

	// Output:
	// invalid input = true
	// argument = x
	// reason = must be finite and between 2^-20 and 1e4
	// error = invalid input x: must be finite and between 2^-20 and 1e4
}
