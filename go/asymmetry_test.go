package mie

import (
	"math"
	"strings"
	"testing"
)

func TestAsymmetryQPrQBackAmplitudeS1AmplitudeS2Properties(t *testing.T) {
	observableProperties[float64](t)
	observableProperties[float32](t)
}

func checkObservable(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func observableProperties[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []float64{1e-3, 0.5, 5, 50, 100, 500} {
		x := T(v)
		for _, index := range []Complex[T]{NewComplex(T(1.33), T(0)), re(T(1.5)), NewComplex(T(1.5), T(0.01)), NewComplex(T(0.2), T(3)), NewComplex(T(10), T(10))} {
			g, q := must(Asymmetry(x, index, work(x))), must(QBack(x, index, work(x)))
			checkObservable(t, g >= -1 && g <= 1 && q >= 0, x, index, g, q)
			n := must(Terms(x))
			a, b := make([]Complex[T], n), make([]Complex[T], n)
			must(Coefficients(x, index, a, b))
			ext, sca := T(0), T(0)
			for i := range a {
				c := T(2*(i+1) + 1)
				ext += T(c * (a[i].Re + b[i].Re))
				sca += T(c * (a[i].NormSqr() + b[i].NormSqr()))
			}
			qe, qs := 2*ext/(x*x), 2*sca/(x*x)
			pressure := must(QPr(x, index, work(x)))
			checkObservable(t, math.Abs(float64(pressure-(qe-T(g*qs)))) <= math.Max(1e-12, 16*eps[T]())*float64(qe), x, index, pressure)
			if v == 100 && index == re(T(1.33)) {
				checkObservable(t, g > 0.5 && g < 1, g)
			}
			if v != 1e-3 || index != re(T(1.5)) {
				continue
			}
			checkObservable(t, abs(g) < 1e-5 && math.Abs(float64(q/qs)-1.5) < 1e-4, g, q, qs)
			dipole := a[0].Scale(1.5)
			for _, mu := range []T{0.5, 0, -0.5} {
				s1, s2 := must(AmplitudeS1(x, index, mu, work(x))), must(AmplitudeS2(x, index, mu, work(x)))
				scale := dipole.Abs()
				if mu != 0 {
					scale = dipole.Scale(mu).Abs()
				}
				checkObservable(t, s1.Sub(dipole).Abs() <= 1e-5*dipole.Abs() && s2.Sub(dipole.Scale(mu)).Abs() <= 1e-5*scale, mu, s1, s2)
			}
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
