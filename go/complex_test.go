package mie

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-mie-rust/go/internal/fixture"
)

func TestComplexArithmetic(t *testing.T) {
	complexArithmetic[float64](t)
	complexArithmetic[float32](t)
}

func complexArithmetic[T Float](t *testing.T) {
	t.Helper()
	p, q := NewComplex(T(1), T(2)), NewComplex(T(3), T(-4))
	for _, tc := range []struct{ got, want Complex[T] }{
		{p.Add(q), NewComplex(T(4), T(-2))},
		{p.Sub(q), NewComplex(T(-2), T(6))},
		{p.Mul(q), NewComplex(T(11), T(2))},
		{p.Neg(), NewComplex(T(-1), T(-2))},
		{p.Conj(), NewComplex(T(1), T(-2))},
		{p.Scale(2), NewComplex(T(2), T(4))},
		{ComplexReal(T(2.5)), NewComplex(T(2.5), T(0))},
	} {
		if tc.got != tc.want {
			t.Fatalf("got %v, want %v", tc.got, tc.want)
		}
	}
	if q.NormSqr() != 25 || q.Abs() != 5 || !p.IsFinite() || NewComplex(fromF64[T](math.NaN()), T(0)).IsFinite() {
		t.Fatal("modulus or finite check")
	}
}

func TestComplexDivisionBothBranchesAndNoOverflow(t *testing.T) {
	p := NewComplex(11.0, 2.0)
	for _, tc := range []struct{ q, want Complex[float64] }{
		{NewComplex(3.0, -4.0), NewComplex(1.0, 2.0)},
		{NewComplex(-4.0, 2.0), NewComplex(-2.0, -1.5)},
		{NewComplex(2.0, -4.0), NewComplex(0.7, 2.4)},
	} {
		if got := p.Div(tc.q); got != tc.want {
			t.Fatalf("got %v, want %v", got, tc.want)
		}
	}
	big := NewComplex(1e200, 1e200)
	if big.Div(big) != ComplexReal(1.0) || ComplexReal(float32(1)).Div(NewComplex(float32(0), float32(2))) != NewComplex(float32(0), float32(-0.5)) {
		t.Fatal("division overflow or imaginary divisor")
	}
}

func TestComplexFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("type precision")
	}
	type named32 float32
	if !is32[named32]() || fromF64[named32](0.1) != named32(0.1) {
		t.Fatal("named float type")
	}
	if sqrt(4.0) != 2 || cbrt(float32(27)) != 3 || sin(0.0) != 0 || cos(float32(0)) != 1 || hypot(3.0, 4.0) != 5 {
		t.Fatal("math wrappers")
	}
	if abs(hypot(float32(3e30), float32(4e30))/5e30-1) >= 1e-6 || math.Signbit(abs(math.Copysign(0, -1))) || abs(float32(-2.5)) != 2.5 {
		t.Fatal("absolute value or scaled hypot")
	}
}

func TestComplexFloatMinMaxAndFlags(t *testing.T) {
	nan, negZero := math.NaN(), math.Copysign(0, -1)
	if fmin(nan, 2.0) != 2 || fmax(nan, 2.0) != 2 || !isNaN(fmin(2.0, nan)) || !isNaN(fmax(2.0, nan)) || !math.Signbit(fmin(0.0, negZero)) || !math.Signbit(fmax(0.0, negZero)) {
		t.Fatal("min/max must return second argument on unordered or equal inputs")
	}
	if fmin(1.0, 2.0) != 1 || fmax(float32(1), float32(2)) != 2 || isFinite(nan) || isFinite(math.Inf(1)) {
		t.Fatal("float flags")
	}
}

func TestComplexChecks(t *testing.T) {
	for _, err := range []error{checkX(minSizeParameter), checkX(float32(maxSizeParameter)), checkM(NewComplex(0.0, 3.0)), checkM(ComplexReal(1000.0)), checkMu(-1.0), checkMu(float32(1)), checkPositive("radius", 1e-9), checkNonNegative("q", math.Copysign(0, -1)), checkLen("work", 4, 4)} {
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, tc := range []struct {
		err          error
		name, reason string
	}{
		{checkX(0.0), "x", "must be finite and between 2^-20 and 1e4"},
		{checkM(ComplexReal(0.0)), "m", "both parts must be finite and at least 0, the modulus greater than 0 and at most 1000"},
		{checkMu(math.NaN()), "mu", "must be finite and between -1 and 1"},
		{checkPositive("radius", float32(0)), "radius", "must be finite and greater than 0"},
		{checkNonNegative("q", -1e-300), "q", "must be finite and at least 0"},
		{checkLen("work", 3, 4), "work", "is shorter than the stated rule (see work_len)"},
	} {
		var input *InvalidInputError
		if !errors.As(tc.err, &input) || input.Name != tc.name || input.Reason != tc.reason {
			t.Fatalf("wrong error: %v", tc.err)
		}
	}
	for _, x := range []float64{-1, 1e-7, 1.0001e4, math.NaN(), math.Inf(1)} {
		if checkX(x) == nil {
			t.Fatalf("accepted x %v", x)
		}
	}
	for _, m := range []Complex[float64]{NewComplex(-0.1, 0.0), NewComplex(1.5, -0.01), NewComplex(1000.0, 1.0), NewComplex(math.NaN(), 0.0), NewComplex(0.0, math.Inf(1))} {
		if checkM(m) == nil {
			t.Fatalf("accepted m %v", m)
		}
	}
	if checkMu(float32(1)+epsilon[float32]()) == nil || checkPositive("r", math.Inf(1)) == nil || checkNonNegative("q", math.NaN()) == nil {
		t.Fatal("accepted invalid input")
	}
}

func TestComplexFixtureReplay(t *testing.T) {
	replayComplex[float64](t, "values.tsv")
	replayComplex[float32](t, "values_f32.tsv")
}

func fixtureNumber(t *testing.T, field string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		t.Fatalf("invalid fixture number %q: %v", field, err)
	}
	return v
}

func replayComplex[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	values, invalid, routeX := 0, 0, 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "relative_index" {
			continue
		}
		number := func(col string) float64 { return fixtureNumber(t, row[table.Col(col)]) }
		m := NewComplex(fromF64[T](number("a1")), fromF64[T](number("a2")))
		medium := fromF64[T](number("a3"))
		err := checkM(m)
		if err == nil {
			err = checkPositive("n_medium", medium)
		}
		expected := row[table.Col("error")]
		if expected != "-" {
			var input *InvalidInputError
			if !errors.As(err, &input) || expected != "InvalidInput:"+input.Name {
				t.Fatalf("%s: expected %s, got %v", name, expected, err)
			}
			invalid++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		got := m.Scale(1 / medium)
		oracle := NewComplex(number("o_re"), number("o_im"))
		bound := number("k") * float64(epsilon[T]()) * number("scale")
		actual := NewComplex(float64(got.Re), float64(got.Im))
		if !got.IsFinite() || actual.Sub(oracle).Abs() > bound {
			t.Fatalf("%s: got %v, oracle %v, bound %g", name, got, oracle, bound)
		}
		if row[table.Col("x_re")] != "-" {
			x := NewComplex(number("x_re"), number("x_im"))
			if actual.Sub(x).Abs() > bound+x.Sub(oracle).Abs() {
				t.Fatalf("%s: route X failed", name)
			}
			routeX++
		}
		values++
	}
	if values == 0 || invalid == 0 || routeX == 0 {
		t.Fatal("empty replay route")
	}
	t.Logf("%s relative_index via Complex.Scale: O=%d X=%d invalid=%d", name, values, routeX, invalid)
}
