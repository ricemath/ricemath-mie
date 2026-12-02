package mie

import (
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func TestPhaseFunctionLinearPolarization(t *testing.T) {
	replayAngular[float64](t, true)
	replayAngular[float32](t, true)
	angularErrors[float64](t, true)
	angularErrors[float32](t, true)
	for name, f := range angularFunctions[float64](true) {
		_, err := f(0.5, NewComplex(1.0, 0.0), 0, work(0.5))
		if !errorMatches(err, "NoValue") {
			t.Errorf("%s: zero scattering: %v", name, err)
		}
	}
}

func TestPhaseFunctionNormalizesOverSphere(t *testing.T) {
	const intervals = 2000
	const h = 2.0 / intervals
	for _, index := range []Complex[float64]{NewComplex(1.5, 0.0), NewComplex(1.5, 0.01)} {
		w, sum := work(0.5), 0.0
		for j := 0; j <= intervals; j++ {
			weight := 4.0
			if j == 0 || j == intervals {
				weight = 1
			} else if j%2 == 0 {
				weight = 2
			}
			sum += weight * must(PhaseFunction(0.5, index, -1+float64(j)*h, w))
		}
		integral := 2 * math.Pi * h * sum / 3
		if math.Abs(integral-1) >= 1e-6 {
			t.Errorf("m %v: integral %g", index, integral)
		}
	}
}

func TestLinearPolarizationEndpointsBoundsAndRayleighLimit(t *testing.T) {
	for _, x := range []float64{0.5, 5, 50} {
		for _, index := range []Complex[float64]{NewComplex(1.5, 0.0), NewComplex(1.5, 0.01)} {
			w := work(x)
			for _, mu := range []float64{1, -1, 0.5, 0, -0.5} {
				p := must(LinearPolarization(x, index, mu, w))
				if math.Abs(p) > 1 || (math.Abs(mu) == 1 && math.Abs(p) >= 1e-13) {
					t.Errorf("x %g m %v mu %g: %g", x, index, mu, p)
				}
			}
		}
	}
	for _, mu := range []float64{0.5, 0, -0.5} {
		p := must(LinearPolarization(1e-3, NewComplex(1.5, 0.0), mu, work(1e-3)))
		limit := (1 - mu*mu) / (1 + mu*mu)
		if math.Abs(p-limit) >= 1e-5 {
			t.Errorf("mu %g: %g versus %g", mu, p, limit)
		}
	}
}

func sampleFunctions[T Float]() map[string]func(T, T) (T, error) {
	return map[string]func(T, T) (T, error){
		"henyey_greenstein_phase":  HenyeyGreensteinPhase[T],
		"henyey_greenstein_sample": HenyeyGreensteinSample[T],
		"rayleigh_phase":           func(_, b T) (T, error) { return RayleighPhase(b) },
		"rayleigh_phase_sample":    func(_, b T) (T, error) { return RayleighPhaseSample(b) },
	}
}

func TestHenyeyGreensteinPhaseHenyeyGreensteinSampleRayleighPhaseRayleighPhaseSample(t *testing.T) {
	replayPhaseSampling[float64](t, "phase_sampling.tsv")
	replayPhaseSampling[float32](t, "phase_sampling_f32.tsv")
	samplingEndpointsAndErrors[float64](t)
	samplingEndpointsAndErrors[float32](t)
}

func replayPhaseSampling[T Float](t *testing.T, name string) {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + name))
	r := report{}
	functions := sampleFunctions[T]()
	for _, row := range append([][]string{table.Columns}, table.Rows...) {
		r.Rows++
		y, err := functions[row[0]](T(num(row[1])), T(num(row[2])))
		if row[7] != "-" {
			r.ErrorRows++
			r.check(errorMatches(err, "InvalidInput:"+row[7]), "%v: error %v", row, err)
			continue
		}
		r.check(err == nil, "%v: error %v", row, err)
		oracle := num(row[3])
		unit := eps[T]() * math.Max(math.Abs(oracle), 1)
		bound := num(row[6]) * unit
		r.value(re(float64(y)), re(oracle), unit, bound, fmt.Sprint(row))
	}
	r.check(r.Rows == 224 && r.ErrorRows == 4, "rows %d errors %d want 224 and 4", r.Rows, r.ErrorRows)
	finish(t, name, r.failures)
	t.Logf("%s: %+v", name, r)
}

func samplingEndpointsAndErrors[T Float](t *testing.T) {
	t.Helper()
	for _, u := range []T{0, 1} {
		for _, f := range []func(T) (T, error){func(u T) (T, error) { return HenyeyGreensteinSample(T(0), u) }, RayleighPhaseSample[T]} {
			if got := must(f(u)); got != 2*u-1 {
				t.Errorf("endpoint %v: %v", u, got)
			}
		}
	}
	for name, f := range sampleFunctions[T]() {
		for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1.1, 1.1} {
			want := "u"
			if name == "rayleigh_phase" || name == "henyey_greenstein_phase" {
				want = "mu"
			}
			_, err := f(0, bad)
			if !errorMatches(err, "InvalidInput:"+want) {
				t.Errorf("%s %v: %v", name, bad, err)
			}
		}
		if name == "henyey_greenstein_phase" || name == "henyey_greenstein_sample" {
			for _, bad := range []T{-1, 1, T(math.NaN()), T(math.Inf(1))} {
				_, err := f(bad, T(math.NaN()))
				if !errorMatches(err, "InvalidInput:g") {
					t.Errorf("%s: g first: %v", name, err)
				}
			}
		}
	}
}

func TestHenyeyGreensteinSampleRayleighPhaseNormalizedFormsAndMonotoneSamples(t *testing.T) {
	const n = 20000
	const h = 2.0 / n
	integral := 0.0
	for j := 0; j <= n; j++ {
		weight := 1.0
		if j == 0 || j == n {
			weight = 0.5
		}
		integral += weight * must(RayleighPhase(-1+float64(j)*h))
	}
	if math.Abs(integral*h*2*math.Pi-1) >= 1e-8 {
		t.Errorf("integral %g", integral*h*2*math.Pi)
	}
	for _, g := range []float64{-0.8, -0.0001, 0, 0.0001, 0.8} {
		prev := -1.0
		for i := 0; i <= 1000; i++ {
			v := must(HenyeyGreensteinSample(g, float64(i)/1000))
			if v < prev || v < -1 || v > 1 {
				t.Errorf("g %g i %d: %g after %g", g, i, v, prev)
			}
			prev = v
		}
	}
}
