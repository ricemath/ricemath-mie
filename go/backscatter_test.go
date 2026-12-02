package mie

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func TestQBackReplay(t *testing.T) {
	replayBack[float64](t)
	replayBack[float32](t)
}

func replayBack[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "q_back", func(a []T, _ int, _ string) (Complex[T], error) {
		q, err := QBack(a[0], m(a), work(a[0]))
		return re(q), err
	})
	if r.Rows != 126 || r.ErrorRows != 12 {
		t.Fatalf("%+v", r)
	}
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

func TestQBackFixtureAmplitude(t *testing.T) {
	table := must(fixture.Read("../tests/fixtures/values.tsv"))
	checked := 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "amplitude_s1" || opt(row[table.Col("a4")]) != -1 {
			continue
		}
		a := args[float64](table, row)
		x := a[0]
		if x < 0.1 || x > 10 {
			continue
		}
		s := NewComplex(num(row[table.Col("o_re")]), num(row[table.Col("o_im")]))
		want := 4 * s.NormSqr() / (x * x)
		q := must(QBack(x, m(a), work(x)))
		if math.Abs(q-want) > 1e-10*math.Abs(want) {
			t.Fatal(a, q, want)
		}
		checked++
	}
	if checked == 0 {
		t.Fatal("no back amplitude fixtures")
	}
}

func TestLidarRatioReplay(t *testing.T) {
	replayLidar[float64](t, "lidar_ratio.tsv")
	replayLidar[float32](t, "lidar_ratio_f32.tsv")
}

func replayLidar[T Float](t *testing.T, name string) {
	t.Helper()
	r := report{}
	for _, row := range supplementalRows(t, name) {
		r.Rows++
		x, index := T(num(row[1])), NewComplex(T(num(row[2])), T(num(row[3])))
		w := work(x)
		if strings.TrimPrefix(row[4], "InvalidInput:") == "work" {
			w = nil
		}
		y, err := LidarRatio(x, index, w)
		if row[4] != "-" {
			want := strings.TrimPrefix(row[4], "InvalidInput:")
			if want != "NoValue" {
				want = "InvalidInput:" + want
			}
			r.ErrorRows++
			r.check(errorMatches(err, want), "%v: error %v", row[:5], err)
			continue
		}
		r.check(err == nil, "%v: error %v", row[:5], err)
		oracle, cross := num(row[5]), num(row[8])
		unit := eps[T]() * num(row[6])
		bound := num(row[7]) * unit
		r.value(re(float64(y)), re(oracle), unit, bound, name)
		r.XRows++
		r.check(math.Abs(float64(y)-cross) <= bound+math.Abs(cross-oracle), "%v: route X failed", row[:5])
	}
	if r.Rows != 27 {
		t.Fatalf("%s: %d rows", name, r.Rows)
	}
	finish(t, name, r.failures)
	t.Logf("%s: %+v", name, r)
}
