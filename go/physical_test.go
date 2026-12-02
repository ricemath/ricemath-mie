package mie

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func physicalFunctions[T Float]() map[string]func([]T) (Complex[T], error) {
	return map[string]func([]T) (Complex[T], error){
		"size_parameter":             func(a []T) (Complex[T], error) { y, e := SizeParameter(a[0], a[1], a[2]); return re(y), e },
		"relative_index":             func(a []T) (Complex[T], error) { return RelativeIndex(NewComplex(a[0], a[1]), a[2]) },
		"cross_section":              func(a []T) (Complex[T], error) { y, e := CrossSection(a[0], a[1]); return re(y), e },
		"radius_from_size_parameter": func(a []T) (Complex[T], error) { y, e := RadiusFromSizeParameter(a[0], a[1], a[2]); return re(y), e },
		"wavelength_from_size_parameter": func(a []T) (Complex[T], error) {
			y, e := WavelengthFromSizeParameter(a[0], a[1], a[2])
			return re(y), e
		},
		"efficiency_from_cross_section": func(a []T) (Complex[T], error) { y, e := EfficiencyFromCrossSection(a[0], a[1]); return re(y), e },
		"mass_extinction_coefficient":   func(a []T) (Complex[T], error) { y, e := MassExtinctionCoefficient(a[0], a[1], a[2]); return re(y), e },
	}
}

func replayPhysical[T Float](t *testing.T) {
	t.Helper()
	functions := physicalFunctions[T]()
	for name, counts := range map[string][2]int{"size_parameter": {30, 6}, "relative_index": {14, 5}, "cross_section": {16, 4}} {
		f := functions[name]
		r := replay(t, name, func(a []T, _ int, _ string) (Complex[T], error) { return f(a) })
		checkObservable(t, r.Rows == counts[0] && r.ErrorRows == counts[1], name, r)
	}
	file := "physical_more.tsv"
	if is32[T]() {
		file = "physical_more_f32.tsv"
	}
	replayMore(t, file, 79, functions, true)
}

// replayMore uses the shared fixture reader; headerless physical tables include Columns as data.
func replayMore[T Float](t *testing.T, file string, count int, functions map[string]func([]T) (Complex[T], error), headerless bool) {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + file))
	rows := table.Rows
	if headerless {
		rows = append([][]string{table.Columns}, rows...)
	}
	r := report{}
	for _, row := range rows {
		r.Rows++
		a := []T{T(num(row[1])), T(num(row[2])), T(num(row[3]))}
		f, ok := functions[row[0]]
		if !ok {
			t.Fatalf("unknown fixture function %s", row[0])
		}
		y, err := f(a)
		if want := row[4]; want != "-" {
			r.ErrorRows++
			if want != "NoValue" && !strings.HasPrefix(want, "InvalidInput:") {
				want = "InvalidInput:" + want
			}
			r.check(errorMatches(err, want), "%v: want %s got %v", row, want, err)
			continue
		}
		r.check(err == nil, "%v: unexpected %v", row, err)
		if err == nil {
			unit := eps[T]() * num(row[6])
			r.value(re(float64(y.Re)), re(num(row[5])), unit, num(row[7])*unit, fmt.Sprint(row))
		}
	}
	r.check(r.Rows == count, "rows %d want %d", r.Rows, count)
	finish(t, file, r.failures)
	t.Logf("%s: %+v", file, r)
}

func TestSizeParameterRelativeIndexCrossSectionRadiusFromSizeParameterEfficiencyFromCrossSectionMassExtinctionCoefficientReplay(t *testing.T) {
	replayPhysical[float64](t)
	replayPhysical[float32](t)
}

func physicalProperties[T Float](t *testing.T) {
	t.Helper()
	radii := []T{0.25, 0.5, 1, 2, 4}
	for _, r := range radii {
		for _, w := range radii {
			for _, n := range []T{0.5, 1, 1.5, 2} {
				once := must(SizeParameter(r, w, n))
				twice := must(SizeParameter(2*r, 2*w, n))
				checkObservable(t, once == twice, r, w, n, once, twice)
			}
		}
	}
	for _, parts := range [][2]T{{1, 0}, {1.5, 0.1}, {0.2, 3}, {0, 1}, {4, 0}, {999, 1}} {
		index := NewComplex(parts[0], parts[1])
		checkObservable(t, must(RelativeIndex(index, T(1))) == index, index)
	}
	for _, r := range []T{1e-6, 1e-3, 0.5, 1, 2.5, 10, 1e3} {
		want := T(2) * T(math.Pi) * r * r
		checkObservable(t, replayClose(must(CrossSection(T(2), r)), want, 4), r)
	}
	checkObservable(t, must(CrossSection(T(0), T(1))) == 0, "zero efficiency")
	for _, r := range []T{0.25, 0.5, 1, 4} {
		w, n := T(0.7), T(1.33)
		x := must(SizeParameter(r, w, n))
		checkObservable(t, replayClose(must(RadiusFromSizeParameter(x, w, n)), r, 4), r)
		checkObservable(t, replayClose(must(WavelengthFromSizeParameter(x, r, n)), w, 4), r)
		c := must(CrossSection(T(2), r))
		checkObservable(t, replayClose(must(EfficiencyFromCrossSection(c, r)), T(2), 4), r)
		m1 := must(MassExtinctionCoefficient(T(2), r, T(1000)))
		m2 := must(MassExtinctionCoefficient(T(2), 2*r, T(1000)))
		checkObservable(t, replayClose(m1, 2*m2, 4), r)
	}
}

func TestSizeParameterRelativeIndexCrossSectionRoundTripsAndMassExtinctionCoefficientScaling(t *testing.T) {
	physicalProperties[float64](t)
	physicalProperties[float32](t)
}

func physicalErrors[T Float](t *testing.T) {
	t.Helper()
	functions := physicalFunctions[T]()
	// Each invalid slot is followed by invalid later slots to prove check order.
	for name, names := range map[string][]string{
		"size_parameter":                 {"radius", "wavelength", "n_medium"},
		"cross_section":                  {"q", "radius"},
		"radius_from_size_parameter":     {"x", "wavelength", "n_medium"},
		"wavelength_from_size_parameter": {"x", "radius", "n_medium"},
		"efficiency_from_cross_section":  {"c", "radius"},
		"mass_extinction_coefficient":    {"q_ext", "radius", "density"},
	} {
		for i, field := range names {
			bads := []T{-1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}
			if field != "q" && field != "c" && field != "q_ext" {
				bads = append(bads, 0)
			}
			for _, bad := range bads {
				a := []T{1, 1, 1}
				for j := i; j < len(names); j++ {
					a[j] = T(math.NaN())
				}
				a[i] = bad
				_, err := functions[name](a)
				checkObservable(t, errorMatches(err, "InvalidInput:"+field), name, a, err)
			}
		}
	}
	for _, parts := range [][2]T{{-1, -1}, {0, 0}, {1, -1}, {1000, 1}, {T(math.NaN()), 0}, {1, T(math.Inf(1))}} {
		_, err := RelativeIndex(NewComplex(parts[0], parts[1]), T(0))
		checkObservable(t, errorMatches(err, "InvalidInput:m"), parts, err)
	}
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		_, err := RelativeIndex(re(T(1)), bad)
		checkObservable(t, errorMatches(err, "InvalidInput:n_medium"), bad, err)
	}
	big, tiny := T(fromF64[T](math.MaxFloat64)), T(fromF64[T](1e-320))
	if is32[T]() {
		big = fromF64[T](math.MaxFloat32)
		tiny = fromF64[T](1e-40)
	}
	for name, a := range map[string][]T{
		"size_parameter": {big, tiny, 1}, "cross_section": {big, 1}, "relative_index": {1, 0, tiny},
		"radius_from_size_parameter": {big, big, 1}, "wavelength_from_size_parameter": {tiny, big, 1},
		"efficiency_from_cross_section": {1, tiny}, "mass_extinction_coefficient": {big, 1, 1},
	} {
		_, err := functions[name](a)
		checkObservable(t, errorMatches(err, "NoValue"), name, err)
	}
}

func TestSizeParameterCrossSectionErrorsFollowArgumentOrderAndOverflow(t *testing.T) {
	physicalErrors[float64](t)
	physicalErrors[float32](t)
}
