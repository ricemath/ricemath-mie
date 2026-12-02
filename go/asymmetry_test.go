package mie

import (
	"math"
	"strings"
	"testing"
)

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

func TestAmplitudeS1AmplitudeS2AsymmetryQPrQBackLidarRatioForwardAmplitudeBackAmplitudeQExtOpticalTheoremErrorOrder(t *testing.T) {
	observableErrorOrder[float64](t)
	observableErrorOrder[float32](t)
}

func observableErrorOrder[T Float](t *testing.T) {
	t.Helper()
	for _, name := range []string{"amplitude_s1", "amplitude_s2", "asymmetry", "q_pr", "q_back", "lidar_ratio", "forward_amplitude", "back_amplitude", "q_ext_optical_theorem"} {
		for _, c := range []struct {
			x, mr, mu T
			input     string
		}{
			{T(math.NaN()), -1, 1.5, "x"}, {0, -1, 1.5, "x"}, {1, -1, 1.5, "m"}, {1, 1.5, 1.5, "mu"}, {1, 1.5, 0, "work"},
		} {
			if c.input == "mu" && !strings.HasPrefix(name, "amplitude") {
				continue
			}
			for _, w := range [][]Complex[T]{nil, work(T(1))[:must(WorkLen(T(1)))-1]} {
				_, err := callObservable(name, c.x, re(c.mr), c.mu, w)
				if !errorMatches(err, "InvalidInput:"+c.input) {
					t.Fatal(name, c, err)
				}
			}
		}
	}
}
