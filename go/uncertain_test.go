package mie

import (
	"errors"
	"math"
	"strings"
	"testing"
)

var names3 = []string{"a", "b", "c"}

func TestPropagateCorrelatedAndExact(t *testing.T) {
	g := []float64{2, -3, 0.5}
	sd := []float64{0.1, 0.2, 0.4}
	p, err := Propagate(1.0, g, sd, names3, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(0.04 + 0.36 + 0.04)
	if math.Abs(p.Output.StdDev-want) > 1e-15 {
		t.Fatalf("omitted: %v want %v", p.Output.StdDev, want)
	}
	id := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	q, err := Propagate(1.0, g, sd, names3, id, nil)
	if err != nil || q.Output.StdDev != p.Output.StdDev {
		t.Fatalf("identity: %v %v", q, err)
	}
	r := [][]float64{{1, 0.5, -0.25}, {0.5, 1, 0.1}, {-0.25, 0.1, 1}}
	c, err := Propagate(1.0, g, sd, names3, r, nil)
	if err != nil {
		t.Fatal(err)
	}
	v := 0.0
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * sd[i] * sd[j] * r[i][j]
		}
	}
	if math.Abs(c.Output.StdDev-math.Sqrt(v)) > 1e-14 {
		t.Fatalf("correlated: %v want %v", c.Output.StdDev, math.Sqrt(v))
	}
	e, err := Propagate(1.0, g, []float64{0, 0.2, 0}, names3, r, nil)
	if err != nil || math.Abs(e.Output.StdDev-0.6) > 1e-15 || e.Gradient[0] != 2 {
		t.Fatalf("exact inputs: %v %v", e, err)
	}
	z, err := Propagate(1.0, g, []float64{0, 0, 0}, names3, r, nil)
	if err != nil || z.Output.StdDev != 0 || z.Gradient[1] != -3 {
		t.Fatalf("all exact: %v %v", z, err)
	}
	f32, err := Propagate(float32(1), g, []float32{0.1, 0.2, 0.4}, names3, nil, nil)
	if err != nil || f32.Output.StdDev == 0 {
		t.Fatalf("float32: %v %v", f32, err)
	}
}

func TestCorrelationErrors(t *testing.T) {
	g := []float64{1, 1}
	sd := []float64{1, 1}
	for name, r := range map[string][][]float64{
		"range":    {{1, 2}, {2, 1}},
		"diagonal": {{0.5, 0}, {0, 1}},
		"asym":     {{1, 0.1}, {0.2, 1}},
		"psd":      {{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}},
		"size":     {{1}},
	} {
		_, err := Propagate(1.0, g, sd, []string{"a", "b"}, r, nil)
		var ce *CorrelationError
		if !errors.As(err, &ce) {
			t.Fatalf("%s: %v", name, err)
		}
	}
}

func TestInvalidStdDevs(t *testing.T) {
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, bad)
		var se *StdDevError
		if !errors.As(err, &se) {
			t.Fatalf("NewMeasured %v: %v", bad, err)
		}
		_, err = Propagate(1.0, []float64{1, 1}, []float64{0.1, bad}, []string{"a", "b"}, nil, nil)
		if !errors.As(err, &se) || se.Input != "b" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("Propagate %v: %v", bad, err)
		}
	}
	m, err := NewMeasured(1.0, 0.5)
	if err != nil || m.Value != 1 || m.StdDev != 0.5 || Exact(2.0).StdDev != 0 {
		t.Fatal("measured")
	}
}

// radiusUncertain is a one-input call over the plain SizeParameter check.
func radiusUncertain(r Measured[float64]) (Propagated[float64], error) {
	x, err := SizeParameter(r.Value, 1, 1)
	if err != nil {
		return Propagated[float64]{}, err
	}
	var w *Warning
	if NearLimit(r.Value, r.StdDev, 0, math.Inf(1), true) {
		w = &Warning{Kind: WarningNearLimit, Input: "radius"}
	}
	return Propagate(x, []float64{2 * math.Pi}, []float64{r.StdDev}, []string{"radius"}, nil, w)
}

func TestRangeWarningsAndErrors(t *testing.T) {
	p, err := radiusUncertain(Measured[float64]{Value: 0.1, StdDev: 0.06})
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != "near_limit" || p.Output.Warning.Input != "radius" {
		t.Fatalf("%v %v", p, err)
	}
	if s := p.Output.String(); !strings.Contains(s, "(warning: near_limit: radius)") || !strings.Contains(s, " +/- ") {
		t.Fatal(s)
	}
	q, err := radiusUncertain(Measured[float64]{Value: 1, StdDev: 0.1})
	if err != nil || q.Output.Warning != nil || strings.Contains(q.Output.String(), "warning") {
		t.Fatalf("%v %v", q, err)
	}
	_, err = radiusUncertain(Measured[float64]{Value: -1, StdDev: 0.1})
	var ie *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &ie) || ie.Name != "radius" {
		t.Fatalf("%v", err)
	}
	if NearLimit(1, 0.5, 0, 2, false) || !NearLimit(1, 0.5, 0, 2, true) || !NearLimit(1, 0.6, 0, 2, false) {
		t.Fatal("limit edge")
	}
}

func seamOut(step float64, g2 []float64) Output[float64] {
	return Output[float64]{
		Value: 1,
		Seam:  "w",
		Branches: []Branch{
			{Value: 1, Gradient: []float64{1, 0}},
			{Value: 1 + step, Gradient: g2},
		},
	}
}

func TestSeamsCompleteGradients(t *testing.T) {
	if !NearSeam(0.5, 0.01, 0.51) || NearSeam(0.5, 0.01, 0.6) {
		t.Fatal("NearSeam")
	}
	// the second side has a gradient in the linked second input: u is the larger of the two
	out := seamOut(0, []float64{1, 3})
	f, g, err := PropagateOutputs([]float64{0.1, 0.1}, []string{"a", "b"}, nil, []Output[float64]{out})
	if err != nil || f[0].Err != nil {
		t.Fatal(err)
	}
	u := math.Hypot(0.1, 0.3)
	if math.Abs(f[0].StdDev-u) > 1e-15 || f[0].Warning == nil || f[0].Warning.Input != "w" {
		t.Fatalf("%v", f[0])
	}
	if math.Abs(g[0][0]-u/0.1) > 1e-12 {
		t.Fatalf("scaled gradient %v", g[0])
	}
}

func TestCornerThresholdAndExact(t *testing.T) {
	sd := []float64{0.1, 0.1}
	u := math.Hypot(0.1, 0.1)
	s := 0.01 * u
	f, g, err := PropagateOutputs(sd, []string{"a", "b"}, nil, []Output[float64]{seamOut(s, []float64{1, 1})})
	if err != nil || f[0].Err != nil {
		t.Fatalf("%v", err)
	}
	if math.Abs(f[0].StdDev-(u+s)) > 1e-15 || f[0].Warning == nil || f[0].Warning.Kind != "near_limit" {
		t.Fatalf("%v", f[0])
	}
	if math.Abs(g[0][0]-(u+s)/u) > 1e-12 {
		t.Fatalf("gradient %v", g[0])
	}
	// exact inputs, zero step: no division by zero
	f, g, err = PropagateOutputs([]float64{0, 0}, []string{"a", "b"}, nil, []Output[float64]{seamOut(0, []float64{1, 1})})
	if err != nil || f[0].StdDev != 0 || g[0][0] != 1 || math.IsNaN(g[0][1]) {
		t.Fatalf("%v %v %v", f, g, err)
	}
	// exact inputs, any step: a jump
	_, _, err = PropagateOutputs([]float64{0, 0}, []string{"a", "b"}, nil, []Output[float64]{seamOut(1e-9, []float64{1, 1})})
	var ue *Err
	if !errors.As(err, &ue) {
		t.Fatalf("%v", err)
	}
}

func TestJumpAvailability(t *testing.T) {
	sd := []float64{0.1, 0.1}
	jump := seamOut(0.5, []float64{1, 1})
	ok := Output[float64]{Value: 2, Gradient: []float64{1, 1}}
	f, g, err := PropagateOutputs(sd, []string{"a", "b"}, nil, []Output[float64]{jump, ok})
	if err != nil || f[0].Err == nil || !math.IsNaN(f[0].Value) || !math.IsNaN(f[0].StdDev) || f[0].Err.Reason == "" {
		t.Fatalf("%v %v", f, err)
	}
	if f[1].Err != nil || g[1] == nil || f[1].Value != 2 {
		t.Fatalf("unaffected output: %v", f[1])
	}
	_, _, err = PropagateOutputs(sd, []string{"a", "b"}, nil, []Output[float64]{jump})
	var ue *Err
	if !errors.As(err, &ue) || !strings.Contains(ue.Error(), "unavailable") {
		t.Fatalf("single: %v", err)
	}
	_, _, err = PropagateOutputs(sd, []string{"a", "b"}, nil, []Output[float64]{jump, jump})
	if !errors.As(err, &ue) {
		t.Fatalf("none left: %v", err)
	}
	bad := Output[float64]{Value: 1, Gradient: []float64{math.Inf(1), 0}}
	if _, err = Propagate(1.0, bad.Gradient, sd, []string{"a", "b"}, nil, nil); !errors.As(err, &ue) {
		t.Fatalf("infinite gradient: %v", err)
	}
}
