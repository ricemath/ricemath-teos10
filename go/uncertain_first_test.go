package teos10

import (
	"math"
	"testing"
)

// fdCheck compares the gradient of a Propagate form with a central difference of the plain call.
func fdCheck(t *testing.T, name string, plain func(v []float64) (float64, error),
	prop func(v, u []float64, r [][]float64) (Uncertain[float64], error), v []float64, steps []float64,
) {
	t.Helper()
	u := make([]float64, len(v))
	for i := range u {
		u[i] = 1e-3
	}
	o, err := prop(v, u, nil)
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	x := mustAny(plain(v))
	if math.Float64bits(o.Value) != math.Float64bits(x) {
		t.Errorf("%s: value bits differ", name)
	}
	for i := range v {
		a, b := append([]float64(nil), v...), append([]float64(nil), v...)
		a[i] += steps[i]
		b[i] -= steps[i]
		fa := mustAny(plain(a))
		fb := mustAny(plain(b))
		fd := (fa - fb) / (2 * steps[i])
		if math.Abs(fd-o.Gradient[i]) > 2e-4*math.Abs(fd)+1e-9 {
			t.Errorf("%s: d/d%d got %g want %g", name, i, o.Gradient[i], fd)
		}
	}
	// correlated case: full gradient and matrix
	n := len(v)
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		r[i][i] = 1
	}
	if n > 1 {
		r[0][1], r[1][0] = 0.5, 0.5
	}
	c, err := prop(v, u, r)
	if err != nil {
		t.Fatalf("%s: correlated: %v", name, err)
	}
	want := StdFromGradient(o.Gradient, u, r)
	if math.Abs(float64(c.StdDev)-want) > 1e-12*math.Abs(want) {
		t.Errorf("%s: correlated std %g want %g", name, c.StdDev, want)
	}
}

func TestUncertainFirstGradients(t *testing.T) {
	fdCheck(t, "coriolis", func(v []float64) (float64, error) { return Coriolis(v[0]) }, CoriolisPropagate[float64], []float64{45}, []float64{1e-4})
	fdCheck(t, "grav", func(v []float64) (float64, error) { return Grav(v[0], v[1]) }, GravPropagate[float64], []float64{45, -100}, []float64{1e-4, 1e-2})
	fdCheck(t, "ct_freezing", func(v []float64) (float64, error) { return CtFreezing(v[0], v[1]) }, CtFreezingPropagate[float64], []float64{35, 1000}, []float64{1e-4, 1e-2})
	fdCheck(t, "latentheat_melting", func(v []float64) (float64, error) { return LatentheatMelting(v[0], v[1]) }, LatentheatMeltingPropagate[float64], []float64{35, 1000}, []float64{1e-4, 1e-2})
	fdCheck(t, "ct_freezing_air", func(v []float64) (float64, error) { return CtFreezingAir(v[0], v[1], v[2]) }, CtFreezingAirPropagate[float64], []float64{35, 1000, 0.5}, []float64{1e-4, 1e-2, 1e-4})
}

func TestUncertainFirstUForms(t *testing.T) {
	m := func(v, u float64) Measured[float64] { return Measured[float64]{v, u} }
	c, err := CoriolisU(m(45, 0.1))
	p := mustAny(Coriolis(45.0))
	if err != nil || math.Float64bits(c.Value) != math.Float64bits(p) || c.StdDev <= 0 {
		t.Errorf("coriolis U: %v %v", c, err)
	}
	// near-limit: lat + 2 std_dev passes 90
	c = mustAny(CoriolisU(m(89.9, 0.1)))
	if c.Warning == nil || c.Warning.Input != "lat" {
		t.Errorf("coriolis: want near_limit lat, got %v", c.Warning)
	}
	g, err := GravU(m(45, 0.1), m(-100, 1))
	pg := mustAny(Grav(45.0, -100.0))
	if err != nil || math.Float64bits(g.Value) != math.Float64bits(pg) || g.StdDev <= 0 {
		t.Errorf("grav U: %v %v", g, err)
	}
	g = mustAny(GravU(m(45, 0), m(-0.5, 1)))
	if g.Warning == nil || g.Warning.Input != "z" {
		t.Errorf("grav: want near_limit z, got %v", g.Warning)
	}
	a, err := CtFreezingAirU(m(35, 0.01), m(500, 0), m(0.99, 0.1))
	pa := mustAny(CtFreezingAir(35.0, 500.0, 0.99))
	if err != nil || math.Float64bits(a.Value) != math.Float64bits(pa) || a.Warning == nil || a.Warning.Input != "saturation_fraction" {
		t.Errorf("ct_freezing_air U: %v %v", a, err)
	}
	// sa = 0 with a sa std_dev: unavailable, as in the Rust core
	if _, err := CtFreezingU(m(0, 0.01), m(100, 0)); err == nil {
		t.Errorf("ct_freezing at sa=0 with std_dev: want error")
	}
	if e, err := CtFreezingU(m(35, 0), m(100, 0)); err != nil || e.StdDev != 0 {
		t.Errorf("exact inputs: %v %v", e, err)
	}
}

func TestCtFirstDerivativesU(t *testing.T) {
	m := func(v, u float64) Measured[float64] { return Measured[float64]{v, u} }
	r, err := CtFirstDerivativesWrtTU(m(35, 0.01), m(10, 0.01), m(1000, 1))
	plain := mustAny(CtFirstDerivativesWrtT(35.0, 10.0, 1000.0))
	if err != nil || len(r) != 3 {
		t.Fatal(err)
	}
	for k := range r {
		if math.Float64bits(r[k].Value) != math.Float64bits(plain[k]) || r[k].StdDev <= 0 {
			t.Errorf("wrt_t[%d]: %v", k, r[k])
		}
	}
	for k := 0; k < 3; k++ {
		k := k
		fdCheck(t, "ct_first_wrt_t", func(v []float64) (float64, error) {
			x, e := CtFirstDerivativesWrtT(v[0], v[1], v[2])
			return x[k], e
		}, func(v, u []float64, c [][]float64) (Uncertain[float64], error) {
			o, e := CtFirstDerivativesWrtTPropagate(v, u, c)
			if e != nil {
				return Uncertain[float64]{}, e
			}
			return o[k], nil
		}, []float64{35, 10, 1000}, []float64{1e-4, 1e-3, 1e-2})
	}
	// two-input form agrees with the three-input form at p = 0
	a := mustAny(CtFirstDerivativesU(m(35, 0.01), m(10, 0.01)))
	b := mustAny(CtFirstDerivativesWrtTU(m(35, 0.01), m(10, 0.01), m(0, 0)))
	for k := 0; k < 2; k++ {
		if math.Abs(a[k].StdDev-b[k].StdDev) > 1e-12*b[k].StdDev {
			t.Errorf("ct_first[%d] %g vs %g", k, a[k].StdDev, b[k].StdDev)
		}
	}
	// near limit
	n := mustAny(CtFirstDerivativesU(m(0.01, 0.01), m(10, 0)))
	if n[1].Warning == nil || n[1].Warning.Input != "sa" {
		t.Errorf("want near_limit sa, got %v", n[1].Warning)
	}
	// sa = 0: the slope of pt in sa is infinite, so every output is unavailable (as in the Rust core)
	z, err := CtFirstDerivativesPropagate([]float64{0, 10}, []float64{0, 0.01}, nil)
	if err == nil && (z[0].Err == nil || z[1].Err == nil) {
		t.Errorf("sa=0: %v", z)
	}
}
