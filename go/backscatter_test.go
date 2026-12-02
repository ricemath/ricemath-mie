package mie

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func TestQBackSmallSphereRatio(t *testing.T) {
	smallBackRatio[float64](t)
	smallBackRatio[float32](t)
}

func smallBackRatio[T Float](t *testing.T) {
	t.Helper()
	x := T(1e-3)
	n := must(Terms(x))
	a, b := make([]Complex[T], n), make([]Complex[T], n)
	must(Coefficients(x, re(T(1.5)), a, b))
	sum := T(0)
	for i := range a {
		sum += T(T(2*(i+1)+1) * (a[i].NormSqr() + b[i].NormSqr()))
	}
	sca := (2 / (x * x)) * sum
	q := must(QBack(x, re(T(1.5)), work(x)))
	if math.Abs(float64(q/sca)-1.5) >= 1e-4 {
		t.Fatal(q, sca)
	}
}

func TestQBackFixtureAmplitudeQExtOpticalTheoremExtinctionFixtures(t *testing.T) {
	table := must(fixture.Read("../tests/fixtures/values.tsv"))
	counts := map[string]int{"q_ext": 0, "amplitude_s1": 0}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		if _, ok := counts[name]; !ok || row[table.Col("error")] != "-" {
			continue
		}
		a := args[float64](table, row)
		x, index := a[0], m(a)
		if x < 0.5 || x > 10 {
			continue
		}
		want := num(row[table.Col("o_re")])
		got := []float64{}
		if name == "q_ext" {
			s := must(AmplitudeS1(x, index, 1, work(x)))
			got = []float64{4 * s.Re / (x * x), must(QExtOpticalTheorem(x, index, work(x)))}
		} else {
			if a[3] != -1 {
				continue
			}
			s := NewComplex(want, num(row[table.Col("o_im")]))
			want, got = 4*s.NormSqr()/(x*x), []float64{must(QBack(x, index, work(x)))}
		}
		for _, q := range got {
			if math.Abs(q-want) > 1e-10*math.Abs(want) {
				t.Fatal(a, q, want)
			}
		}
		counts[name]++
	}
	for name, n := range counts {
		if n == 0 {
			t.Fatal("no fixtures", name)
		}
	}
}
