package mie

import (
	"fmt"
	"math"
)

// Measured is a number with its standard deviation (0 means exact). The value is not
// checked here: the function that receives it checks its range.
type Measured[T Float] struct {
	Value, StdDev T
}

// NewMeasured returns a Measured; StdDevError when stdDev is negative, infinite or NaN.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &StdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact returns a Measured with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningNearLimit is the only warning kind.
const WarningNearLimit = "near_limit"

// Warning names an input whose nominal value plus or minus 2 standard deviations
// leaves its range, or a seam within 2 standard deviations. Kind is WarningNearLimit.
type Warning struct {
	Kind  string
	Input string
}

// String returns "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a value with its standard deviation and an optional warning.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// String formats "value +/- std_dev" and, with a warning, " (warning: ...)".
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += fmt.Sprintf(" (warning: %s)", u.Warning)
	}
	return s
}

// Err says why an output has no correct standard deviation.
type Err struct {
	Reason string
}

func (e *Err) Error() string { return "unavailable: " + e.Reason }

// Field is one output of a function with several outputs. When Err is not nil the
// output is unavailable and Value and StdDev are NaN.
type Field[T Float] struct {
	Uncertain[T]
	Err *Err
}

// Propagated is one output with the full gradient (also of exact inputs).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// StdDevError reports a standard deviation that is negative, infinite or NaN.
type StdDevError struct {
	Input string
}

func (e *StdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// CorrelationError reports a correlation matrix that is not valid.
type CorrelationError struct {
	Reason string
}

func (e *CorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Branch is one formula side at a seam: its output value at the nominal point and its
// complete gradient over all inputs.
type Branch struct {
	Value    float64
	Gradient []float64
}

// Output is one output to propagate. Branches[0] is the side that the plain call
// selects; further entries are the other applicable combinations of sides. With no
// branches, Gradient is the only gradient. Seam names the seam in a warning or reason.
// Plain-call errors pass through the propagation calls unchanged, so errors.Is and
// errors.As work for ErrInvalidInput and *InvalidInputError.
type Output[T Float] struct {
	Value    T
	Gradient []float64
	Branches []Branch
	Seam     string
	Warning  *Warning
}

// CheckStdDevs returns a *StdDevError naming the first bad input.
func CheckStdDevs[T Float](sd []T, names []string) error {
	for i, s := range sd {
		if !isFinite(s) || s < 0 {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return &StdDevError{Input: name}
		}
	}
	return nil
}

// ReadCorrelation checks a correlation matrix (nil means identity): square, entries in
// -1..1, diagonal 1, symmetric, positive semidefinite. It returns it in float64.
func ReadCorrelation[T Float](r [][]T, n int) ([][]float64, error) {
	out := make([][]float64, n)
	for i := range out {
		out[i] = make([]float64, n)
	}
	if r == nil {
		for i := range out {
			out[i][i] = 1
		}
		return out, nil
	}
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	if len(r) != n {
		return nil, bad("has the wrong size")
	}
	for i, row := range r {
		if len(row) != n {
			return nil, bad("has the wrong size")
		}
		for j, v := range row {
			f := float64(v)
			if !isFinite(f) || f < -1 || f > 1 {
				return nil, bad("has an entry outside -1..1")
			}
			out[i][j] = f
		}
	}
	for i := 0; i < n; i++ {
		if out[i][i] != 1 {
			return nil, bad("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if out[i][j] != out[j][i] {
				return nil, bad("is not symmetric")
			}
		}
	}
	if err := checkPSD(out, n); err != nil {
		return nil, err
	}
	return out, nil
}

func checkPSD(out [][]float64, n int) error {
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	// Cholesky with a tolerance: a tiny negative pivot is rounding; a larger one is an error.
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := out[i][j]
			for k := 0; k < j; k++ {
				s -= float64(l[i][k] * l[j][k])
			}
			switch {
			case i == j:
				if s < -1e-12 {
					return bad("is not positive semidefinite")
				}
				if s > 0 {
					l[i][i] = math.Sqrt(s)
				}
			case l[j][j] > 1e-6:
				l[i][j] = s / l[j][j]
			case s < -1e-9 || s > 1e-9:
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// combine returns sqrt(sum g_i g_j u_i u_j r_ij) in float64.
func combine(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			v += float64(float64(g[i]*g[j]) * float64(u[i]*u[j]) * r[i][j])
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

// NearLimit reports whether value plus or minus 2 sd leaves [lo, hi]. With open the
// bounds are excluded. Use -Inf or +Inf for a missing bound.
func NearLimit(value, sd, lo, hi float64, open bool) bool {
	a, b := value-2*sd, value+2*sd
	return a < lo || (open && a <= lo) || b > hi || (open && b >= hi)
}

// NearSeam reports whether the branch-deciding quantity q is within 2 sd of the seam.
func NearSeam(q, sd, seam float64) bool { return math.Abs(q-seam) <= 2*sd }

// cornerFraction is the corner threshold: a step up to this fraction of u is a corner.
const cornerFraction = 0.01

func unavailable[T Float](reason string) Field[T] {
	nan := T(math.NaN())
	return Field[T]{Uncertain: Uncertain[T]{Value: nan, StdDev: nan}, Err: &Err{Reason: reason}}
}

// PropagateOutputs propagates several outputs of one call. stdDevs are the input
// standard deviations (names for error text); correlation is nil for independent inputs.
// At a seam (more than one branch) u is the largest propagated standard deviation over
// all branches and s the largest output step to Branches[0]. With s <= 0.01 u the output
// carries near_limit, reports u+s and scales the selected gradient by (u+s)/u (only when
// u is not 0). With a larger s the output is unavailable (NaN and an Err). An error
// returns when a single output is unavailable (a *Err) or none is left.
func PropagateOutputs[T Float](stdDevs []T, names []string, correlation [][]T, outs []Output[T]) ([]Field[T], [][]T, error) {
	if err := CheckStdDevs(stdDevs, names); err != nil {
		return nil, nil, err
	}
	n := len(stdDevs)
	r, err := ReadCorrelation(correlation, n)
	if err != nil {
		return nil, nil, err
	}
	u := make([]float64, n)
	for i, s := range stdDevs {
		u[i] = float64(s)
	}
	fields := make([]Field[T], len(outs))
	grads := make([][]T, len(outs))
	var first *Err
	left := 0
	for k, o := range outs {
		fields[k], grads[k] = propagateOne(o, u, r, n)
		if fields[k].Err == nil {
			left++
		} else if first == nil {
			first = fields[k].Err
		}
	}
	if left == 0 && first != nil {
		return nil, nil, first
	}
	return fields, grads, nil
}

func propagateOne[T Float](o Output[T], u []float64, r [][]float64, n int) (field Field[T], gradient []T) {
	branches := o.Branches
	if len(branches) == 0 {
		branches = []Branch{{Value: float64(o.Value), Gradient: o.Gradient}}
	}
	sel := branches[0]
	maxU, step := 0.0, 0.0
	for _, b := range branches {
		if len(b.Gradient) != n {
			return unavailable[T]("the gradient has the wrong size"), nil
		}
		for _, g := range b.Gradient {
			if !isFinite(g) {
				return unavailable[T]("the derivative is not finite"), nil
			}
		}
		maxU = math.Max(maxU, combine(b.Gradient, u, r))
		step = math.Max(step, math.Abs(b.Value-sel.Value))
	}
	warning := o.Warning
	scale := 1.0
	std := combine(sel.Gradient, u, r)
	if len(branches) > 1 {
		if step > cornerFraction*maxU {
			return unavailable[T]("the output jumps at " + o.Seam), nil
		}
		std = maxU + step
		if maxU != 0 {
			scale = std / maxU
		}
		if warning == nil {
			warning = &Warning{Kind: WarningNearLimit, Input: o.Seam}
		}
	}
	g := make([]T, n)
	for i, v := range sel.Gradient {
		g[i] = T(v * scale)
	}
	if !isFinite(T(std)) {
		return unavailable[T]("the std_dev is not finite"), nil
	}
	return Field[T]{Uncertain: Uncertain[T]{Value: o.Value, StdDev: T(std), Warning: warning}}, g
}

// Propagate propagates one output with its full gradient (the partial derivatives for
// every input, also exact ones) and an optional correlation matrix.
func Propagate[T Float](value T, gradient []float64, stdDevs []T, names []string, correlation [][]T, warning *Warning) (Propagated[T], error) {
	fields, grads, err := PropagateOutputs(stdDevs, names, correlation, []Output[T]{{Value: value, Gradient: gradient, Warning: warning}})
	if err != nil {
		return Propagated[T]{}, err
	}
	return Propagated[T]{Output: fields[0].Uncertain, Gradient: grads[0]}, nil
}
