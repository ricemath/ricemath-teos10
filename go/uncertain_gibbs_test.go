package teos10

import (
	"errors"
	"math"
	"testing"
)

func TestUncertainGibbs(t *testing.T) {
	for _, o := range [][3]uint32{{0, 0, 0}, {1, 0, 0}, {0, 1, 0}, {0, 0, 1}} {
		want, err := Gibbs(o[0], o[1], o[2], 35.0, 10.0, 1000.0)
		if err != nil {
			t.Fatal(err)
		}
		r, err := GibbsU(o[0], o[1], o[2], Measured[float64]{35, 0.01}, Measured[float64]{10, 0.01}, Measured[float64]{1000, 1})
		if err != nil || !(r.StdDev > 0) || math.Float64bits(r.Value) != math.Float64bits(want) {
			t.Errorf("%v: %v %v", o, r, err)
		}
		p, err := GibbsPropagate(o[0], o[1], o[2], []float64{35, 10, 1000}, []float64{0.01, 0.01, 1}, nil)
		if err != nil || p.StdDev != r.StdDev {
			t.Errorf("%v propagate: %v %v", o, p, err)
			continue
		}
		// gradient against a central difference of the plain function in t
		up := mustAny(Gibbs(o[0], o[1], o[2], 35.0, 10.001, 1000.0))
		dn := mustAny(Gibbs(o[0], o[1], o[2], 35.0, 9.999, 1000.0))
		if d := (up - dn) / 0.002; math.Abs(p.Gradient[1]-d) > 1e-4*math.Abs(d)+1e-6 {
			t.Errorf("%v dt %v against %v", o, p.Gradient[1], d)
		}
	}
	var un *UnavailableError
	if _, err := GibbsU(0, 0, 2, Measured[float64]{35, 0.01}, Exact(10.0), Exact(1000.0)); !errors.As(err, &un) {
		t.Errorf("order 2 with a std_dev must be unavailable: %v", err)
	}
	if r, err := GibbsU(0, 0, 2, Exact(35.0), Exact(10.0), Exact(1000.0)); err != nil || r.StdDev != 0 {
		t.Errorf("order 2 exact: %v %v", r, err)
	}
}
