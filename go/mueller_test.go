package mie

import (
	"errors"
	"math"
	"testing"
)

type angularFunction[T Float] func(T, Complex[T], T, []Complex[T]) (T, error)

func TestMuellerS11MuellerS12MuellerS33MuellerS34(t *testing.T) {
	replayAngular[float64](t, false)
	replayAngular[float32](t, false)
	angularErrors[float64](t, false)
	angularErrors[float32](t, false)
}

func angularFunctions[T Float](phase bool) map[string]angularFunction[T] {
	if phase {
		return map[string]angularFunction[T]{"phase_function": PhaseFunction[T], "linear_polarization": LinearPolarization[T]}
	}
	return map[string]angularFunction[T]{"mueller_s11": MuellerS11[T], "mueller_s12": MuellerS12[T], "mueller_s33": MuellerS33[T], "mueller_s34": MuellerS34[T]}
}

func replayAngular[T Float](t *testing.T, phase bool) {
	t.Helper()
	for name, f := range angularFunctions[T](phase) {
		r := replay(t, name, func(a []T, _ int, _ string) (Complex[T], error) {
			y, err := f(a[0], m(a), a[3], work(a[0]))
			return re(y), err
		})
		count := 699
		if is32[T]() {
			count = map[string]int{"mueller_s11": 693, "mueller_s12": 685, "mueller_s33": 685, "mueller_s34": 656, "phase_function": 699, "linear_polarization": 699}[name]
		}
		if r.Rows != count || r.ErrorRows != 15 {
			t.Errorf("%s: rows %d errors %d", name, r.Rows, r.ErrorRows)
		}
	}
}

func angularErrors[T Float](t *testing.T, phase bool) {
	t.Helper()
	for name, f := range angularFunctions[T](phase) {
		for _, c := range []struct {
			x     T
			index Complex[T]
			mu    T
			want  string
		}{
			{0, NewComplex(T(-1), T(0)), 1.5, "x"},
			{1, NewComplex(T(-1), T(0)), 1.5, "m"},
			{1, NewComplex(T(1.5), T(0)), 1.5, "mu"},
			{1, NewComplex(T(1.5), T(0)), 0, "work"},
			{T(math.NaN()), NewComplex(T(-1), T(0)), T(math.NaN()), "x"},
			{0.5, NewComplex(T(-1), T(0)), T(math.NaN()), "m"},
			{0.5, NewComplex(T(1.5), T(0)), T(math.NaN()), "mu"},
		} {
			_, err := f(c.x, c.index, c.mu, nil)
			var input *InvalidInputError
			if !errors.As(err, &input) || input.Name != c.want {
				t.Errorf("%s: want %s got %v", name, c.want, err)
			}
		}
		w := work(T(0.5))
		_, err := f(0.5, NewComplex(T(1.5), T(0)), 0, w[:len(w)-1])
		if !errorMatches(err, "InvalidInput:work") {
			t.Errorf("%s: short work: %v", name, err)
		}
	}
}

func TestMuellerS11PureMatrixIdentityAndPositiveIntensity(t *testing.T) {
	for _, x := range []float64{0.5, 5, 50} {
		for _, index := range []Complex[float64]{NewComplex(1.33, 0.0), NewComplex(1.5, 0.01), NewComplex(0.2, 3.0)} {
			for _, mu := range []float64{1, 0.5, 0, -0.5, -1} {
				w := work(x)
				s11 := must(MuellerS11(x, index, mu, w))
				s12 := must(MuellerS12(x, index, mu, w))
				s33 := must(MuellerS33(x, index, mu, w))
				s34 := must(MuellerS34(x, index, mu, w))
				square, sum := s11*s11, s12*s12+s33*s33+s34*s34
				if s11 <= 0 || math.Abs(square-sum) > 1e-12*square {
					t.Errorf("x %g m %v mu %g: %g %g", x, index, mu, square, sum)
				}
				if math.Abs(mu) == 1 && (math.Abs(s12) > 1e-13*s11 || math.Abs(s34) > 1e-13*s11) {
					t.Errorf("endpoint: %g %g", s12, s34)
				}
			}
		}
	}
}
