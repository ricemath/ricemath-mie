package mie

import (
	"io"
	"math"
	"os"
	"strings"
	"testing"
)

// callObservable gives both replay formats and error-order checks one dispatch path.
func callObservable[T Float](name string, x T, index Complex[T], mu T, w []Complex[T]) (Complex[T], error) {
	switch name {
	case "amplitude_s1":
		return AmplitudeS1(x, index, mu, w)
	case "amplitude_s2":
		return AmplitudeS2(x, index, mu, w)
	case "forward_amplitude":
		return ForwardAmplitude(x, index, w)
	case "back_amplitude":
		return BackAmplitude(x, index, w)
	default:
		q, err := map[string]func(T, Complex[T], []Complex[T]) (T, error){
			"asymmetry": Asymmetry[T], "q_pr": QPr[T], "q_back": QBack[T],
			"q_ext_optical_theorem": QExtOpticalTheorem[T], "lidar_ratio": LidarRatio[T],
		}[name](x, index, w)
		return re(q), err
	}
}

func TestAmplitudeS1AmplitudeS2AsymmetryQPrQBackReplay(t *testing.T) {
	replayObservables[float64](t, 699, 699)
	replayObservables[float32](t, 693, 687)
}

func replayObservables[T Float](t *testing.T, s1, s2 int) {
	t.Helper()
	for name, count := range map[string]int{"amplitude_s1": s1, "amplitude_s2": s2, "asymmetry": 126, "q_pr": 126, "q_back": 126} {
		r := replay(t, name, func(a []T, _ int, _ string) (Complex[T], error) {
			mu := T(0)
			if len(a) > 3 {
				mu = a[3]
			}
			return callObservable(name, a[0], m(a), mu, work(a[0]))
		})
		errors := 12
		if strings.HasPrefix(name, "amplitude") {
			errors = 15
		}
		checkObservable(t, r.Rows == count && r.ErrorRows == errors, name, r)
	}
}

func TestForwardAmplitudeBackAmplitudeQExtOpticalTheoremLidarRatioReplay(t *testing.T) {
	for _, name := range []string{"edge_amplitudes", "lidar_ratio"} {
		replaySupplement[float64](t, name+".tsv", name == "lidar_ratio")
		replaySupplement[float32](t, name+"_f32.tsv", name == "lidar_ratio")
	}
}

func replaySupplement[T Float](t *testing.T, name string, lidar bool) {
	t.Helper()
	r := report{}
	for _, row := range supplementalRows(t, name) {
		r.Rows++
		x, index := T(num(row[1])), NewComplex(T(num(row[2])), T(num(row[3])))
		w := work(x)
		if strings.TrimPrefix(row[4], "InvalidInput:") == "work" {
			w = nil
		}
		y, err := callObservable(row[0], x, index, 0, w)
		if row[4] != "-" {
			r.ErrorRows++
			r.check(errorMatches(err, row[4]), "%v: error %v", row[:5], err)
			continue
		}
		r.check(err == nil, "%v: error %v", row[:5], err)
		fields := map[string]string{"o_re": row[5], "o_im": row[6], "scale": row[7], "k": row[8], "x_re": "-", "x_im": "-"}
		if lidar {
			fields = map[string]string{"o_re": row[5], "o_im": "-", "scale": row[6], "k": row[7], "x_re": row[8], "x_im": "-"}
		}
		replayValue(func(col string) string { return fields[col] }, y, name, &r)
	}
	count, errors := 369, 24
	if lidar {
		count, errors = 27, 3
	}
	r.check(r.Rows == count && r.ErrorRows == errors, "unexpected report: %+v", r)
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
				checkObservable(t, a.Sub(b.Scale(mu)).Abs() <= 4*eps[float64]()*a.Abs(), x, index, mu, a, b)
			}
			f := must(ForwardAmplitude(x, index, w))
			for _, s := range []Complex[float64]{must(AmplitudeS1(x, index, 1, w)), must(AmplitudeS2(x, index, 1, w))} {
				checkObservable(t, f.Sub(s).Abs() <= 64*eps[float64]()*f.Abs(), x, index, f, s)
			}
			b := must(BackAmplitude(x, index, w))
			s := must(AmplitudeS1(x, index, -1, w))
			checkObservable(t, b.Sub(s).Abs() <= 64*eps[float64]()*math.Max(b.Abs(), 1e-300), x, index, b, s)
			q := must(QBack(x, index, w))
			checkObservable(t, math.Abs(4*b.NormSqr()/(x*x)-q) <= 64*eps[float64]()*math.Max(q, 1e-300), x, index, q)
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
	rows := make([][]string, 0, 369)
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(line, "\t")
		checkObservable(t, len(row) >= 9, name, row)
		rows = append(rows, row)
	}
	return rows
}
