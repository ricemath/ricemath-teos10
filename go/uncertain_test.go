package teos10

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func productModel(v []float64) Model[float64] {
	return Model[float64]{
		Names: []string{"a", "b"},
		Lower: []float64{0, math.NaN()},
		Plain: []float64{v[0] * v[1]},
		Gradient: func(v []float64, _ []int) ([][]float64, error) {
			return [][]float64{{v[1], v[0]}}, nil
		},
	}
}

func TestPropagateIndependentAndCorrelated(t *testing.T) {
	v := []float64{3, 5}
	u := []float64{0.2, 0.1}
	m := productModel(v)
	for _, r := range [][][]float64{nil, {{1, 0}, {0, 1}}} {
		o, err := Propagate(m, v, u, r)
		if err != nil {
			t.Fatal(err)
		}
		want := math.Sqrt(25*0.04 + 9*0.01)
		if math.Abs(o[0].StdDev-want) > 1e-15 || o[0].Gradient[0] != 5 {
			t.Fatalf("got %v want %v", o[0].StdDev, want)
		}
	}
	rho := 0.5
	o, err := Propagate(m, v, u, [][]float64{{1, rho}, {rho, 1}})
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(25*0.04 + 9*0.01 + 2*rho*5*3*0.2*0.1)
	if math.Abs(o[0].StdDev-want) > 1e-15 {
		t.Fatalf("correlated %v want %v", o[0].StdDev, want)
	}
	ex, err := Propagate(m, v, []float64{0, 0}, nil)
	if err != nil || ex[0].StdDev != 0 || ex[0].Warning != nil {
		t.Fatalf("exact: %v %v", ex, err)
	}
	for _, r := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 2}, {2, 1}}} {
		var bc *BadCorrelationError
		if _, perr := Propagate(m, v, u, r); !errors.As(perr, &bc) {
			t.Fatalf("matrix %v: %v", r, perr)
		}
	}
}

func TestPropagateInvalidStdDev(t *testing.T) {
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		var e *BadStdDevError
		if _, err := NewMeasured(1.0, bad); !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("NewMeasured %v: %v", bad, err)
		}
		_, err := Propagate(productModel([]float64{1, 1}), []float64{1, 1}, []float64{0.1, bad}, nil)
		if !errors.As(err, &e) || e.Input != "b" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("Propagate %v: %v", bad, err)
		}
	}
	if m, err := NewMeasured(float32(2), 0.5); err != nil || m.StdDev != 0.5 || Exact(2.0).StdDev != 0 {
		t.Fatal("valid")
	}
}

func TestPropagateRangeBoundaries(t *testing.T) {
	v := []float64{0.1, 2}
	o, err := Propagate(productModel(v), v, []float64{0.2, 0.1}, nil)
	if err != nil || o[0].Warning == nil || o[0].Warning.Input != "a" || o[0].Warning.Kind != WarningNearLimit {
		t.Fatalf("%v %v", o, err)
	}
	if o[0].Warning.String() != "near_limit: a" || !strings.Contains(o[0].String(), "near_limit: a") {
		t.Fatal(o[0].String())
	}
	m := productModel(v)
	m.PlainErr = &InvalidInputError{"a", "out of range"}
	var in *InvalidInputError
	if _, plainErr := Propagate(m, v, []float64{0.2, 0.1}, nil); !errors.As(plainErr, &in) || !errors.Is(plainErr, ErrInvalidInput) {
		t.Fatalf("plain error: %v", plainErr)
	}
	hi := productModel(v)
	hi.Upper = []float64{math.NaN(), 2.1}
	o, err = Propagate(hi, v, []float64{0, 0.1}, nil)
	if err != nil {
		t.Fatalf("upper limit call: %v", err)
	}
	if o[0].Warning == nil || o[0].Warning.Input != "b" {
		t.Fatal("upper limit")
	}
}

// seamModel has two outputs: a corner (slopes 2 and 3) and a jump of size jump.
func seamModel(jump float64, seams int) Model[float64] {
	ss := make([]Seam, seams)
	for i := range ss {
		ss[i] = Seam{
			Name: []string{"x", "y"}[i],
			Margin: func(v []float64) (float64, []float64, error) {
				g := make([]float64, 2)
				g[i] = 1
				return v[i], g, nil
			},
			Step: func(_ []float64, k int) (float64, error) {
				if k == 1 {
					return jump, nil
				}
				return 0, nil
			},
		}
	}
	return Model[float64]{
		Names: []string{"x", "y"},
		Plain: []float64{0, 0},
		Gradient: func(_ []float64, c []int) ([][]float64, error) {
			g := [][]float64{{2, 2}, {1, 1}}
			for i, side := range c {
				if side == 1 {
					g[0][i] = 3 + float64(i)
				}
			}
			return g, nil
		},
		Seams: ss,
	}
}

func TestPropagateCornersAndSimultaneousSeams(t *testing.T) {
	v := []float64{0.05, -0.05}
	u := []float64{0.1, 0.1}
	o, err := Propagate(seamModel(0.0001, 2), v, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	// x is on side 0 (slope 2, other side 3); y is on side 1 (slope 4, other side 2).
	// The maximum over the four combinations is x = 3 and y = 4.
	maxS := math.Sqrt(0.3*0.3 + 0.4*0.4)
	if o[0].Warning == nil || o[0].Warning.Input != "x" {
		t.Fatal("warning")
	}
	if o[0].Gradient[0] != 3 || o[0].Gradient[1] != 4 {
		t.Fatalf("maximizing side lost: %v", o[0].Gradient)
	}
	if math.Abs(o[0].StdDev-maxS) > 1e-15 {
		t.Fatalf("std %v want %v", o[0].StdDev, maxS)
	}
	// the jump output (step 1e-4 <= 0.01 u) has u + s and a scaled gradient
	u1 := math.Sqrt(0.1*0.1 + 0.1*0.1)
	if math.Abs(o[1].StdDev-(u1+0.0001)) > 1e-15 {
		t.Fatalf("u+s: %v", o[1].StdDev)
	}
	if math.Abs(o[1].Gradient[0]-(u1+0.0001)/u1) > 1e-12 {
		t.Fatalf("scaled gradient %v", o[1].Gradient)
	}
	// exact inputs: no division by zero, no warning
	ex, err := Propagate(seamModel(1, 2), v, []float64{0, 0}, nil)
	if err != nil || ex[1].StdDev != 0 || ex[1].Warning != nil || math.IsNaN(ex[1].Gradient[0]) {
		t.Fatalf("exact %v %v", ex, err)
	}
	// one exact input: only y has a standard deviation
	one, err := Propagate(seamModel(0, 2), v, []float64{0, 0.1}, nil)
	if err != nil || math.IsNaN(one[0].StdDev) {
		t.Fatal("one exact")
	}
	// far from the seam: no warning, no unavailable output
	far, err := Propagate(seamModel(1, 1), []float64{5, 5}, u, nil)
	if err != nil {
		t.Fatalf("far from seam call: %v", err)
	}
	if far[1].Err != nil || far[1].Warning != nil {
		t.Fatal("far from seam")
	}
}

func TestPropagateJumpAvailability(t *testing.T) {
	v := []float64{0.05, 5}
	u := []float64{0.1, 0.1}
	o, err := Propagate(seamModel(1, 1), v, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	var un *UnavailableError
	if !errors.As(o[1].Err, &un) || !math.IsNaN(o[1].Value) || !math.IsNaN(o[1].StdDev) {
		t.Fatalf("jump output: %+v", o[1])
	}
	if o[0].Err != nil || o[0].StdDev <= 0 {
		t.Fatal("unaffected output must remain usable")
	}
	// a single output that is unavailable is an error
	m := seamModel(1, 1)
	m.Plain = []float64{0}
	g := m.Gradient
	m.Gradient = func(v []float64, c []int) ([][]float64, error) { r, e := g(v, c); return r[1:], e }
	st := m.Seams[0].Step
	m.Seams[0].Step = func(v []float64, _ int) (float64, error) { return st(v, 1) }
	if _, err := Propagate(m, v, u, nil); !errors.As(err, &un) {
		t.Fatalf("single: %v", err)
	}
	// every output unavailable is an error
	all := seamModel(1, 1)
	all.Seams[0].Step = func([]float64, int) (float64, error) { return 1, nil }
	if _, err := Propagate(all, v, u, nil); !errors.As(err, &un) {
		t.Fatalf("all: %v", err)
	}
}
