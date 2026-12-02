package mie

import (
	"errors"
	"math"
	"testing"
)

func TestCoefficientsReplay(t *testing.T) {
	replayCoefficients[float64](t, 1542)
	replayCoefficients[float32](t, 1275)
}

func replayCoefficients[T Float](t *testing.T, count int) {
	t.Helper()
	for _, tc := range []struct {
		name string
		call func(T) (int, error)
	}{{"terms", Terms[T]}, {"work_len", WorkLen[T]}} {
		r := replay(t, tc.name, func(a []T, _ int, _ string) (Complex[T], error) { n, e := tc.call(a[0]); return ComplexReal(T(n)), e })
		if r.Rows != 20 || r.ErrorRows != 6 {
			t.Fatalf("%s: %+v", tc.name, r)
		}
	}
	r := replay(t, "coefficients", coefficient[T])
	if r.Rows != count || r.ErrorRows != 12 {
		t.Fatalf("coefficients: %+v", r)
	}
}

func coefficient[T Float](a []T, n int, part string) (Complex[T], error) {
	size, _ := Terms(a[0])
	p, q := make([]Complex[T], size), make([]Complex[T], size)
	_, err := Coefficients(a[0], m(a), p, q)
	if err != nil {
		return Complex[T]{}, err
	}
	if part == "a" {
		return p[n-1], nil
	}
	return q[n-1], nil
}

func TestTermsAndWorkLenRule(t *testing.T) {
	for _, tc := range []struct {
		x float64
		n int
	}{{1, 12}, {1e-6, 3}, {1e4, 10175}} {
		n, e := Terms(tc.x)
		w, we := WorkLen(tc.x)
		if n != tc.n || w != 2*n || e != nil || we != nil {
			t.Fatalf("x=%g: %d %d %v %v", tc.x, n, w, e, we)
		}
	}
	n, e := WorkLen(float32(1))
	if n != 24 || e != nil {
		t.Fatal(n, e)
	}
	_, e = Terms(0.0)
	wantInput(t, e, "x")
}

func wantInput(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func TestCoefficientsInputRulesAndWorkLayout(t *testing.T) {
	p, q := make([]Complex[float64], 13), make([]Complex[float64], 13)
	p[12], q[12] = NewComplex(7.0, 7.0), NewComplex(7.0, 7.0)
	for _, tc := range []struct {
		x    float64
		m    Complex[float64]
		a, b []Complex[float64]
		name string
	}{
		{math.NaN(), ComplexReal(-1.0), nil, nil, "x"},
		{2e4, ComplexReal(1.5), p, q, "x"},
		{1, ComplexReal(-1.0), nil, nil, "m"},
		{1, NewComplex(1.5, -1e-9), p, q, "m"},
		{1, ComplexReal(1.5), p[:11], nil, "a"},
		{1, ComplexReal(1.5), p, q[:11], "b"},
	} {
		_, e := Coefficients(tc.x, tc.m, tc.a, tc.b)
		wantInput(t, e, tc.name)
	}
	n, e := Coefficients(1.0, ComplexReal(1.5), p, q)
	if n != 12 || e != nil || p[12] != NewComplex(7.0, 7.0) || q[12] != p[12] {
		t.Fatal("tail or count", n, e)
	}
	w := append(work(1.0), Complex[float64]{})
	w[24] = p[12]
	_, e = fillWork(1.0, ComplexReal(1.5), w[:23])
	wantInput(t, e, "work")
	_, e = fillWork(math.NaN(), ComplexReal(-1.0), nil)
	wantInput(t, e, "x")
	_, e = fillWork(1.0, ComplexReal(-1.0), nil)
	wantInput(t, e, "m")
	n, e = fillWork(1.0, ComplexReal(1.5), w)
	if e != nil || n != 12 || w[24] != p[12] {
		t.Fatal(n, e)
	}
	for i := range n {
		if w[i] != p[i] || w[n+i] != q[i] {
			t.Fatal("work layout", i)
		}
	}
}

func TestInternalCoefficientsReplay(t *testing.T) {
	replayInternal[float64](t, "internal_coefficients.tsv", 217)
	replayInternal[float32](t, "internal_coefficients_f32.tsv", 211)
}

