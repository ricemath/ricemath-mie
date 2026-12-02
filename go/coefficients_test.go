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

func allCoefficients[T Float](t *testing.T, x T, index Complex[T]) ([]Complex[T], []Complex[T]) {
	t.Helper()
	n, e := Terms(x)
	if e != nil {
		t.Fatal(e)
	}
	a, b := make([]Complex[T], n), make([]Complex[T], n)
	got, e := Coefficients(x, index, a, b)
	if got != n || e != nil {
		t.Fatal(got, e)
	}
	return a, b
}

func TestCoefficientsEnergyAndLosslessIdentity(t *testing.T) {
	for _, x := range []float64{1e-3, 0.7, 3, 20, 25, 300} {
		for _, index := range []Complex[float64]{ComplexReal(1.33), ComplexReal(0.75), ComplexReal(4.0), ComplexReal(1.5), NewComplex(1.5, 0.01), NewComplex(0.2, 3.0)} {
			a, b := allCoefficients(t, x, index)
			for _, slice := range [][]Complex[float64]{a, b} {
				for _, c := range slice {
					d := c.Re - c.NormSqr()
					if (index.Im == 0 && math.Abs(d) > 64*epsilon[float64]()) || d < -64*epsilon[float64]() {
						t.Fatalf("x=%g m=%v c=%v", x, index, c)
					}
				}
			}
		}
	}
}

func TestCoefficientsSmallSphereLimitOfA1(t *testing.T) {
	x := 1e-5
	for _, index := range []Complex[float64]{ComplexReal(1.5), NewComplex(1.33, 0.1), NewComplex(0.2, 3.0), NewComplex(10.0, 10.0)} {
		a, b := allCoefficients(t, x, index)
		m2 := index.Mul(index)
		k := m2.Sub(ComplexReal(1.0)).Div(m2.Add(ComplexReal(2.0)))
		want := NewComplex(k.Im, -k.Re).Scale(2.0 / 3 * x * x * x)
		if a[0].Sub(want).Abs()/want.Abs() >= 1e-6 || b[0].Abs() >= 1e-6*a[0].Abs() {
			t.Fatal(index, a[0], want)
		}
	}
}

func TestCoefficientsIndexOneGivesNoScattering(t *testing.T) {
	for _, x := range []float64{0.01, 1, 40} {
		a, b := allCoefficients(t, x, ComplexReal(1.0))
		for _, slice := range [][]Complex[float64]{a, b} {
			for _, c := range slice {
				if c.Abs() >= 1e-13 {
					t.Fatal(x, c)
				}
			}
		}
	}
}

func TestCoefficientsF32AgreesWithF64(t *testing.T) {
	for _, x := range []float32{0.1, 2, 30} {
		index := NewComplex(float32(1.5), float32(0.01))
		a, _ := allCoefficients(t, x, index)
		b, _ := allCoefficients(t, float64(x), NewComplex(float64(index.Re), float64(index.Im)))
		for i, p := range a {
			if NewComplex(float64(p.Re), float64(p.Im)).Sub(b[i]).Abs() > 1e-4*b[i].Abs()+1e-5*b[0].Abs() {
				t.Fatal(x, i, p, b[i])
			}
		}
	}
}

func TestInternalCoefficientsReplay(t *testing.T) {
	replayInternal[float64](t, "internal_coefficients.tsv", 217)
	replayInternal[float32](t, "internal_coefficients_f32.tsv", 211)
}

func TestInternalCoefficientsMatchedMedium(t *testing.T) {
	matchedMedium[float64](t)
	matchedMedium[float32](t)
}

func matchedMedium[T Float](t *testing.T) {
	t.Helper()
	c, d := make([]Complex[T], 150), make([]Complex[T], 150)
	for _, x := range []float64{0.001, 0.1, 1, 10, 100} {
		n, e := InternalCoefficients(T(x), ComplexReal(T(1)), c, d)
		if e != nil {
			t.Fatal(e)
		}
		for _, slice := range [][]Complex[T]{c[:n], d[:n]} {
			for _, y := range slice {
				if float64(y.Sub(ComplexReal(T(1))).Abs()) > 64*float64(epsilon[T]()) {
					t.Fatal(x, y)
				}
			}
		}
	}
}

func TestInternalCoefficientsRayleighAndSurfaceContinuity(t *testing.T) {
	for _, index := range []Complex[float64]{ComplexReal(1.33), NewComplex(1.5, 0.01), NewComplex(0.2, 3.0)} {
		c, d, a, b := make([]Complex[float64], 40), make([]Complex[float64], 40), make([]Complex[float64], 40), make([]Complex[float64], 40)
		if _, e := InternalCoefficients(0.001, index, c, d); e != nil {
			t.Fatal(e)
		}
		if d[0].Sub(ComplexReal(3.0).Div(index.Mul(index).Add(ComplexReal(2.0)))).Abs() >= 1e-4 {
			t.Fatal("Rayleigh limit", index, d[0])
		}
		for _, x := range []float64{1, 3, 10} {
			clear(c)
			clear(d)
			nm, e := InternalCoefficients(x, index, c, d)
			if e != nil {
				t.Fatal(e)
			}
			if _, e = Coefficients(x, index, a, b); e != nil {
				t.Fatal(e)
			}
			z := index.Scale(x)
			pm0 := NewComplex(math.Sin(z.Re)*math.Cosh(z.Im), math.Cos(z.Re)*math.Sinh(z.Im))
			pm := pm0.Div(z).Sub(NewComplex(math.Cos(z.Re)*math.Cosh(z.Im), -math.Sin(z.Re)*math.Sinh(z.Im)))
			p0, p, h0, h := math.Sin(x), math.Sin(x)/x-math.Cos(x), math.Cos(x), math.Cos(x)/x+math.Sin(x)
			for n := 1; n <= 3; n++ {
				nt, i := float64(n), n-1
				xi := NewComplex(p, -h)
				dx := NewComplex(p0, -h0).Sub(xi.Scale(nt / x))
				dp, dpm := p0-float64(nt/x*p), pm0.Sub(pm.Div(z).Scale(nt))
				for _, pair := range [][2]Complex[float64]{
					{c[i].Mul(pm), ComplexReal(p).Sub(b[i].Mul(xi)).Mul(index)},
					{d[i].Mul(pm), ComplexReal(p).Sub(a[i].Mul(xi))},
					{c[i].Mul(dpm), ComplexReal(dp).Sub(b[i].Mul(dx))},
					{d[i].Mul(dpm), ComplexReal(dp).Sub(a[i].Mul(dx)).Mul(index)},
				} {
					if pair[0].Sub(pair[1]).Abs() > 1e3*epsilon[float64]()*max(pair[0].Abs(), pair[1].Abs(), 1) {
						t.Fatal(x, index, n, pair)
					}
				}
				pm0, pm = pm, pm.Div(z).Scale(2*nt+1).Sub(pm0)
				p0, p = p, float64((2*nt+1)/x*p)-p0
				h0, h = h, float64((2*nt+1)/x*h)-h0
			}
			for _, slice := range [][]Complex[float64]{c[nm:], d[nm:]} {
				for _, y := range slice {
					if y != ComplexReal(0.0) {
						t.Fatal("tail", y)
					}
				}
			}
		}
	}
}
