package teos10

import (
	"errors"
	"math"
	"testing"
)

func TestUncertainSalinityConstants(t *testing.T) {
	r, err := SrFromSpU(Measured[float64]{35, 0.1})
	want := mustAny(SrFromSp(35.0))
	if err != nil || math.Abs(r.StdDev-0.1*Ups) > 1e-15 || math.Float64bits(r.Value) != math.Float64bits(want) {
		t.Errorf("sr_from_sp %v %v", r, err)
	}
	g, err := SaFromSpPropagate([]float64{35, 0.1}, []float64{0.1, 0.2}, nil)
	if err != nil || g.Gradient[0] != Ups || g.Gradient[1] != 1 {
		t.Errorf("sa_from_sp %v %v", g, err)
	}
	// perfectly correlated inputs add linearly
	g, err = SpFromSaPropagate([]float64{35, 0.1}, []float64{0.1, 0.1}, [][]float64{{1, 1}, {1, 1}})
	if err != nil || g.StdDev != 0 && math.Abs(g.StdDev) > 1e-15 {
		t.Errorf("sp_from_sa correlated: %v %v", g, err)
	}
	if _, err = SpFromSrU(Measured[float64]{-1, 0.1}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("negative sr: %v", err)
	}
	if r, err = SpFromSrU(Measured[float64]{0.1, 0.1}); err != nil || r.Warning == nil || r.Warning.Input != "sr" {
		t.Errorf("warning %v %v", r, err)
	}
	if _, err = SaFromSpU(Exact(0.0), Exact(-1.0)); !errors.Is(err, ErrNoValue) {
		t.Errorf("negative sa: %v", err)
	}
}

// The implicit derivative of the potential temperature agrees with a central difference.
func TestUncertainPotentialGradient(t *testing.T) {
	v := []float64{35, 10, 3000, 500}
	r, err := PtFromTPropagate(v, []float64{0, 0, 0, 0}, nil)
	if err != nil {
		t.Fatal(err)
	}
	want := mustAny(PtFromT(v[0], v[1], v[2], v[3]))
	if math.Float64bits(r.Value) != math.Float64bits(want) {
		t.Errorf("value bits")
	}
	for i, h := range []float64{1e-4, 1e-3, 1, 1} {
		a, b := append([]float64(nil), v...), append([]float64(nil), v...)
		a[i] += h
		b[i] -= h
		fa := mustAny(PtFromT(a[0], a[1], a[2], a[3]))
		fb := mustAny(PtFromT(b[0], b[1], b[2], b[3]))
		fd := (fa - fb) / (2 * h)
		if math.Abs(fd-r.Gradient[i]) > 1e-5*math.Max(math.Abs(fd), 1e-6) {
			t.Errorf("d%d %v against %v", i, r.Gradient[i], fd)
		}
	}
	// pt0 equals pt with pRef 0; sa = 0 with an sa std_dev has an infinite slope
	m, err := Pt0FromTU(Measured[float64]{35, 0.01}, Exact(10.0), Exact(3000.0))
	if err != nil || !(m.StdDev > 0) {
		t.Errorf("pt0 %v %v", m, err)
	}
	var un *UnavailableError
	if _, err = Pt0FromTU(Measured[float64]{0, 0.01}, Exact(10.0), Exact(3000.0)); !errors.As(err, &un) {
		t.Errorf("sa = 0: %v", err)
	}
	if _, err = PtFromTU(Exact(-1.0), Exact(10.0), Exact(0.0), Exact(0.0)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("plain error: %v", err)
	}
}
