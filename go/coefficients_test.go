package mie

import "testing"

func TestCoefficientsReplay(t *testing.T) {
	replayCoefficients[float64](t, 1542)
	replayCoefficients[float32](t, 1275)
}

func replayCoefficients[T Float](t *testing.T, count int) {
	t.Helper()
	for name, call := range map[string]func(T) (int, error){"terms": Terms[T], "work_len": WorkLen[T]} {
		r := replay(t, name, func(a []T, _ int, _ string) (Complex[T], error) { n, e := call(a[0]); return ComplexReal(T(n)), e })
		if r.Rows != 20 || r.ErrorRows != 6 {
			t.Fatalf("%s: %+v", name, r)
		}
	}
	r := replay(t, "coefficients", coefficient[T])
	if r.Rows != count || r.ErrorRows != 12 {
		t.Fatalf("coefficients: %+v", r)
	}
}

func coefficient[T Float](a []T, n int, part string) (Complex[T], error) {
	w := work(a[0])
	size, err := fillWork(a[0], m(a), w)
	p, q := w[:size], w[size:]
	if err != nil {
		return Complex[T]{}, err
	}
	if part == "a" {
		return p[n-1], nil
	}
	return q[n-1], nil
}

func TestInternalCoefficientsReplay(t *testing.T) {
	replayInternal[float64](t, "internal_coefficients.tsv", 217)
	replayInternal[float32](t, "internal_coefficients_f32.tsv", 211)
}
