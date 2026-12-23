package teos10

import (
	"fmt"
	"math"
)

// Measured is a number with its standard deviation (the unit of the value).
type Measured[T Float] struct {
	Value  T
	StdDev T
}

// NewMeasured makes a measured number. The value is not checked here: the
// function that receives it checks the range.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact makes a measured number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind is the kind of a Warning.
type WarningKind int

// WarningNearLimit means that an input interval leaves its range or an output is near a seam.
const WarningNearLimit WarningKind = iota + 1

// Warning names the input that causes it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns the Rust Display text.
func (w Warning) String() string { return "near_limit: " + w.Input }

// Uncertain is one output with its standard deviation, gradient, warning and error.
// An unavailable output has NaN value and standard deviation and a non-nil Err.
type Uncertain[T Float] struct {
	Value    T
	StdDev   T
	Gradient []T
	Warning  *Warning
	Err      error
}

// String returns the Rust Display text.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

// Error returns the Rust Display text.
func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

// Error returns the Rust Display text.
func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

// Error returns the Rust Display text.
func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// PlainError wraps the error of the plain call.
type PlainError struct{ Err error }

// Error returns the text of the plain error.
func (e *PlainError) Error() string { return e.Err.Error() }

// Unwrap returns the plain error, so errors.As and errors.Is see it.
func (e *PlainError) Unwrap() error { return e.Err }

// CheckStdDevs refuses a standard deviation that is negative, infinite or NaN.
func CheckStdDevs[T Float](stdDev []T, names []string) error {
	for i, u := range stdDev {
		if !isFinite(u) || u < 0 {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return &BadStdDevError{Input: name}
		}
	}
	return nil
}

func entry(a [][]float64, i, j int) float64 {
	if i < len(a) && j < len(a[i]) {
		return a[i][j]
	}
	return 0
}

// CheckCorrelation refuses a matrix that is not square, not symmetric, has a
// diagonal other than 1, or is not positive semidefinite (tolerance 1e-10).
func CheckCorrelation[T Float](r [][]T) error {
	n := len(r)
	a := make([][]float64, n)
	for i, row := range r {
		if len(row) != n {
			return &BadCorrelationError{"is not square"}
		}
		a[i] = make([]float64, n)
		for j, v := range row {
			if !isFinite(v) {
				return &BadCorrelationError{"has an entry that is not finite"}
			}
			a[i][j] = float64(v)
		}
	}
	for i := range n {
		if math.Abs(a[i][i]-1) > 1e-12 {
			return &BadCorrelationError{"has a diagonal other than 1"}
		}
		for j := range i {
			if math.Abs(a[i][j]-a[j][i]) > 1e-12 {
				return &BadCorrelationError{"is not symmetric"}
			}
		}
	}
	const tol = 1e-10
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := range n {
		d := a[j][j]
		for k := range j {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return &BadCorrelationError{"is not positive semidefinite"}
		}
		piv := 0.0
		if d > tol {
			piv = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := a[i][j]
			for k := range j {
				s -= l[i][k] * l[j][k]
			}
			if piv == 0 {
				if math.Abs(s) > tol {
					return &BadCorrelationError{"is not positive semidefinite"}
				}
			} else {
				l[i][j] = s / piv
			}
		}
		l[j][j] = piv
	}
	return nil
}

// StdFromGradient returns sqrt(sum_ij g_i g_j u_i u_j r_ij); r nil is the identity.
func StdFromGradient(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			rij := 0.0
			switch {
			case r != nil:
				rij = entry(r, i, j)
			case i == j:
				rij = 1
			}
			v += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

// Seam is a place where the branch of a function changes. Margin gives the
// difference of the branch quantities at the nominal point and its gradient
// with respect to the inputs. Step gives the jump of output k across the seam
// (0 for a corner, where the value is continuous).
type Seam struct {
	Name   string
	Margin func(v []float64) (margin float64, gradient []float64, err error)
	Step   func(v []float64, k int) (float64, error)
}

// Model describes a function for propagation. Plain holds the plain results
// and PlainErr the plain-call error. Gradient gives the full gradient of every
// output (outputs by inputs) on the branch chosen for each seam: choice[i] is 0
// or 1 (the side of seam i). Lower and Upper hold the range of each input; NaN
// or a nil slice means none. A Model with no Seams ignores choice.
type Model[T Float] struct {
	Names    []string
	Lower    []float64
	Upper    []float64
	Plain    []T
	PlainErr error
	Gradient func(v []float64, choice []int) ([][]float64, error)
	Seams    []Seam
}

const jumpRatio = 0.01

func bound(s []float64, i int) float64 {
	if i < len(s) {
		return s[i]
	}
	return math.NaN()
}

func rangeWarning(v, u, lower, upper []float64, names []string) *Warning {
	for i := range v {
		lo, hi := bound(lower, i), bound(upper, i)
		if (!math.IsNaN(lo) && v[i]-2*u[i] < lo) || (!math.IsNaN(hi) && v[i]+2*u[i] > hi) {
			return &Warning{WarningNearLimit, names[i]}
		}
	}
	return nil
}

func unavailable[T Float](reason string) Uncertain[T] {
	nan := T(math.NaN())
	return Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{reason}}
}

// Propagate gives each output of the model with its standard deviation and
// full gradient. The correlation matrix may be nil (independent inputs). A
// plain-call error, a bad standard deviation or correlation, a single output
// that is unavailable, or no usable output gives an error. At a seam within two
// standard deviations the gradient with the largest standard deviation over all
// combinations of sides is kept; a jump larger than 0.01 times that deviation
// makes the output unavailable.
func Propagate[T Float](m Model[T], value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	if m.PlainErr != nil {
		return nil, &PlainError{m.PlainErr}
	}
	if err := CheckStdDevs(stdDev, m.Names); err != nil {
		return nil, err
	}
	if correlation != nil {
		if err := CheckCorrelation(correlation); err != nil {
			return nil, err
		}
	}
	v := make([]float64, len(value))
	u := make([]float64, len(stdDev))
	for i := range value {
		v[i] = float64(value[i])
	}
	for i := range stdDev {
		u[i] = float64(stdDev[i])
	}
	var r [][]float64
	if correlation != nil {
		r = make([][]float64, len(correlation))
		for i, row := range correlation {
			r[i] = make([]float64, len(row))
			for j, x := range row {
				r[i][j] = float64(x)
			}
		}
	}
	nSeam := len(m.Seams)
	choice := make([]int, nSeam)
	var active []int
	var seamName string
	anyU := false
	for _, x := range u {
		anyU = anyU || x > 0
	}
	for i, s := range m.Seams {
		margin, mg, err := s.Margin(v)
		if err != nil {
			return nil, &PlainError{err}
		}
		if margin < 0 {
			choice[i] = 1
		}
		if anyU && math.Abs(margin) <= 2*StdFromGradient(mg, u, r) {
			active = append(active, i)
			if seamName == "" {
				seamName = s.Name
			}
		}
	}
	best, err := m.Gradient(v, choice)
	if err != nil {
		return nil, &PlainError{err}
	}
	sd := make([]float64, len(best))
	for k := range best {
		sd[k] = StdFromGradient(best[k], u, r)
	}
	// Every combination of sides of the active seams.
	for mask := 1; mask < 1<<len(active); mask++ {
		c := append([]int(nil), choice...)
		for b, i := range active {
			if mask>>b&1 == 1 {
				c[i] = 1 - c[i]
			}
		}
		g, err := m.Gradient(v, c)
		if err != nil {
			return nil, &PlainError{err}
		}
		for k := range g {
			if s := StdFromGradient(g[k], u, r); s > sd[k] {
				sd[k], best[k] = s, g[k]
			}
		}
	}
	warn := rangeWarning(v, u, m.Lower, m.Upper, m.Names)
	out := make([]Uncertain[T], len(best))
	usable := 0
	for k := range best {
		if !anyU {
			out[k] = Uncertain[T]{Value: m.Plain[k], Gradient: toT[T](best[k])}
			usable++
			continue
		}
		step := 0.0
		for _, i := range active {
			s, err := m.Seams[i].Step(v, k)
			if err != nil {
				return nil, &PlainError{err}
			}
			step = math.Max(step, math.Abs(s))
		}
		if math.IsNaN(sd[k]) || math.IsInf(sd[k], 0) {
			out[k] = unavailable[T]("the standard deviation is not finite")
			continue
		}
		if len(active) > 0 && step > jumpRatio*sd[k] {
			out[k] = unavailable[T]("a jump at `" + seamName + "` has no single standard deviation")
			continue
		}
		g := best[k]
		w := warn
		if len(active) > 0 {
			if w == nil {
				w = &Warning{WarningNearLimit, seamName}
			}
			if sd[k] > 0 && step > 0 {
				f := (sd[k] + step) / sd[k]
				g = append([]float64(nil), g...)
				for i := range g {
					g[i] *= f
				}
				sd[k] += step
			}
		}
		out[k] = Uncertain[T]{Value: m.Plain[k], StdDev: T(sd[k]), Gradient: toT[T](g), Warning: w}
		usable++
	}
	if usable == 0 {
		if len(out) == 1 {
			return nil, out[0].Err
		}
		return nil, &UnavailableError{"no output has a usable standard deviation"}
	}
	return out, nil
}

func toT[T Float](g []float64) []T {
	o := make([]T, len(g))
	for i, x := range g {
		o[i] = T(x)
	}
	return o
}
