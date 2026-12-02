package mie

import (
	"math"
	"testing"
)

func TestAsymmetryQPrReplay(t *testing.T) {
	replayAsymmetry[float64](t)
	replayAsymmetry[float32](t)
}

func replayAsymmetry[T Float](t *testing.T) {
	t.Helper()
	for name, call := range map[string]func(T, Complex[T], []Complex[T]) (T, error){"asymmetry": Asymmetry[T], "q_pr": QPr[T]} {
		r := replay(t, name, func(a []T, _ int, _ string) (Complex[T], error) {
			q, err := call(a[0], m(a), work(a[0]))
			return re(q), err
		})
		if r.Rows != 126 || r.ErrorRows != 12 {
			t.Fatalf("%s: %+v", name, r)
		}
	}
}

func TestAsymmetryPhysicalBounds(t *testing.T) {
	physicalBounds[float64](t)
	physicalBounds[float32](t)
}

func physicalBounds[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []float64{1e-3, 0.5, 5, 50, 500} {
		x := T(v)
		for _, index := range []Complex[T]{NewComplex(T(1.33), T(0)), NewComplex(T(1.5), T(0.01)), NewComplex(T(0.2), T(3)), NewComplex(T(10), T(10))} {
			g := must(Asymmetry(x, index, work(x)))
			if g < -1 || g > 1 {
				t.Fatal(x, index, g)
			}
			q := must(QBack(x, index, work(x)))
			if q < 0 {
				t.Fatal(x, index, q)
			}
		}
	}
	if g := must(Asymmetry(T(1e-3), re(T(1.5)), work(T(1e-3)))); abs(g) >= 1e-5 {
		t.Fatal(g)
	}
	if g := must(Asymmetry(T(100), re(T(1.33)), work(T(100)))); g <= 0.5 || g >= 1 {
		t.Fatal(g)
	}
}

func TestAsymmetryRadiationPressureIdentity(t *testing.T) {
	for _, x := range []float64{0.5, 5, 50} {
		index := NewComplex(1.5, 0.01)
		n := must(Terms(x))
		a, b := make([]Complex[float64], n), make([]Complex[float64], n)
		must(Coefficients(x, index, a, b))
		ext, sca := 0.0, 0.0
		for i := range a {
			c := float64(2*(i+1) + 1)
			ext += c * (a[i].Re + b[i].Re)
			sca += c * (a[i].NormSqr() + b[i].NormSqr())
		}
		qe, qs := 2*ext/(x*x), 2*sca/(x*x)
		g := must(Asymmetry(x, index, work(x)))
		q := must(QPr(x, index, work(x)))
		if math.Abs(q-(qe-g*qs)) > 1e-12*qe {
			t.Fatal(x, q, qe-g*qs)
		}
	}
}

func TestAsymmetryQPrQBackLidarRatioForwardAmplitudeBackAmplitudeQExtOpticalTheoremErrorOrder(t *testing.T) {
	scalarErrorOrder[float64](t)
	scalarErrorOrder[float32](t)
}

func scalarErrorOrder[T Float](t *testing.T) {
	t.Helper()
	calls := make([]func(T, Complex[T], []Complex[T]) (T, error), 0, 7)
	calls = append(calls, Asymmetry[T], QPr[T], QBack[T], LidarRatio[T], QExtOpticalTheorem[T])
	for _, f := range []func(T, Complex[T], []Complex[T]) (Complex[T], error){ForwardAmplitude[T], BackAmplitude[T]} {
		calls = append(calls, func(x T, index Complex[T], w []Complex[T]) (T, error) { z, err := f(x, index, w); return z.Re, err })
	}
	short := work(T(1))
	for i, call := range calls {
		for _, c := range []struct {
			x, mr T
			w     []Complex[T]
			name  string
		}{
			{T(math.NaN()), -1, nil, "x"}, {0, -1, nil, "x"}, {1, -1, nil, "m"}, {1, 1.5, nil, "work"}, {1, 1.5, short[:len(short)-1], "work"},
		} {
			_, err := call(c.x, re(c.mr), c.w)
			if !errorMatches(err, "InvalidInput:"+c.name) {
				t.Fatal(i, c.name, err)
			}
		}
	}
}
