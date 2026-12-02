package mie

import (
	"io"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func TestAmplitudeS1AmplitudeS2Replay(t *testing.T) {
	replayAngles[float64](t, 699, 699)
	replayAngles[float32](t, 693, 687)
}

func replayAngles[T Float](t *testing.T, s1, s2 int) {
	t.Helper()
	for _, c := range []struct {
		name  string
		call  func(T, Complex[T], T, []Complex[T]) (Complex[T], error)
		count int
	}{
		{"amplitude_s1", AmplitudeS1[T], s1}, {"amplitude_s2", AmplitudeS2[T], s2},
	} {
		r := replay(t, c.name, func(a []T, _ int, _ string) (Complex[T], error) { return c.call(a[0], m(a), a[3], work(a[0])) })
		if r.Rows != c.count || r.ErrorRows != 15 {
			t.Fatalf("%s: %+v", c.name, r)
		}
	}
}

func TestForwardAmplitudeBackAmplitudeQExtOpticalTheoremReplay(t *testing.T) {
	replayEdges[float64](t, "edge_amplitudes.tsv")
	replayEdges[float32](t, "edge_amplitudes_f32.tsv")
}

func replayEdges[T Float](t *testing.T, name string) {
	t.Helper()
	r := report{}
	for _, row := range supplementalRows(t, name) {
		r.Rows++
		x, index := T(num(row[1])), NewComplex(T(num(row[2])), T(num(row[3])))
		w := work(x)
		if row[4] == "work" {
			w = nil
		}
		var y Complex[T]
		var err error
		switch row[0] {
		case "forward_amplitude":
			y, err = ForwardAmplitude(x, index, w)
		case "back_amplitude":
			y, err = BackAmplitude(x, index, w)
		case "q_ext_optical_theorem":
			var q T
			q, err = QExtOpticalTheorem(x, index, w)
			y = re(q)
		default:
			t.Fatalf("unknown function %s", row[0])
		}
		if row[4] != "-" {
			r.ErrorRows++
			r.check(errorMatches(err, "InvalidInput:"+row[4]), "%v: error %v", row[:5], err)
		} else {
			r.check(err == nil, "%v: error %v", row[:5], err)
			unit := eps[T]() * num(row[7])
			r.value(NewComplex(float64(y.Re), float64(y.Im)), NewComplex(num(row[5]), opt(row[6])), unit, num(row[8])*unit, row[0])
		}
	}
	if r.Rows != 368 {
		t.Fatalf("%s: %d rows", name, r.Rows)
	}
	finish(t, name, r.failures)
	t.Logf("%s: %+v", name, r)
}

func TestForwardAmplitudeBackAmplitudeIdentities(t *testing.T) {
	for _, x := range []float64{0.5, 5, 50} {
		for _, index := range []Complex[float64]{NewComplex(1.33, 0.0), NewComplex(0.2, 3.0)} {
			w := work(x)
			for _, mu := range []float64{-1, 1} {
				a := must(AmplitudeS1(x, index, mu, w))
				b := must(AmplitudeS2(x, index, mu, w))
				if a.Sub(b.Scale(mu)).Abs() > 4*eps[float64]()*a.Abs() {
					t.Fatal(x, index, mu, a, b)
				}
			}
			f := must(ForwardAmplitude(x, index, w))
			for _, s := range []Complex[float64]{must(AmplitudeS1(x, index, 1, w)), must(AmplitudeS2(x, index, 1, w))} {
				if f.Sub(s).Abs() > 64*eps[float64]()*f.Abs() {
					t.Fatal(x, index, f, s)
				}
			}
			b := must(BackAmplitude(x, index, w))
			s := must(AmplitudeS1(x, index, -1, w))
			if b.Sub(s).Abs() > 64*eps[float64]()*math.Max(b.Abs(), 1e-300) {
				t.Fatal(x, index, b, s)
			}
			q := must(QBack(x, index, w))
			if math.Abs(4*b.NormSqr()/(x*x)-q) > 64*eps[float64]()*math.Max(q, 1e-300) {
				t.Fatal(x, index, q)
			}
		}
	}
}

func TestQExtOpticalTheoremExtinctionFixtures(t *testing.T) {
	table := must(fixture.Read("../tests/fixtures/values.tsv"))
	checked := 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "q_ext" || row[table.Col("error")] != "-" {
			continue
		}
		a := args[float64](table, row)
		x := a[0]
		if x < 0.5 || x > 100 {
			continue
		}
		want := num(row[table.Col("o_re")])
		s := must(AmplitudeS1(x, m(a), 1, work(x)))
		q := must(QExtOpticalTheorem(x, m(a), work(x)))
		for _, got := range []float64{4 * s.Re / (x * x), q} {
			if math.Abs(got-want) > 1e-10*math.Abs(want) {
				t.Fatal(a, got, want)
			}
		}
		checked++
	}
	if checked == 0 {
		t.Fatal("no extinction fixtures")
	}
}

func TestAmplitudeS1AmplitudeS2DipoleLimit(t *testing.T) {
	x, index := 1e-3, re(1.5)
	n := must(Terms(x))
	a, b := make([]Complex[float64], n), make([]Complex[float64], n)
	must(Coefficients(x, index, a, b))
	dipole := a[0].Scale(1.5)
	for _, mu := range []float64{0.5, 0, -0.5} {
		s1 := must(AmplitudeS1(x, index, mu, work(x)))
		s2 := must(AmplitudeS2(x, index, mu, work(x)))
		scale := dipole.Abs()
		if mu != 0 {
			scale = dipole.Scale(mu).Abs()
		}
		if s1.Sub(dipole).Abs() > 1e-5*dipole.Abs() || s2.Sub(dipole.Scale(mu)).Abs() > 1e-5*scale {
			t.Fatal(mu, s1, s2)
		}
	}
}

func TestAmplitudeS1AmplitudeS2ErrorOrder(t *testing.T) {
	for _, call := range []func(float64, Complex[float64], float64, []Complex[float64]) (Complex[float64], error){AmplitudeS1[float64], AmplitudeS2[float64]} {
		for _, c := range []struct {
			x, mr, mu float64
			name      string
		}{{0, -1, 1.5, "x"}, {1, -1, 1.5, "m"}, {1, 1.5, 1.5, "mu"}, {1, 1.5, 0, "work"}} {
			_, err := call(c.x, re(c.mr), c.mu, nil)
			if !errorMatches(err, "InvalidInput:"+c.name) {
				t.Fatal(c, err)
			}
		}
	}
}

// supplementalRows accepts trailing error-detail columns, as the Rust replays do.
func supplementalRows(t *testing.T, name string) [][]string {
	t.Helper()
	root := must(os.OpenRoot("../tests/data"))
	defer func() { _ = root.Close() }()
	file := must(root.Open(name))
	defer func() { _ = file.Close() }()
	data := must(io.ReadAll(file))
	rows := make([][]string, 0, 368)
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(line, "\t")
		if len(row) < 9 {
			t.Fatalf("%s: short row %q", name, line)
		}
		rows = append(rows, row)
	}
	return rows
}
