package teos10

import (
	"errors"
	"math"
	"testing"
)

// fdGrad gives the central difference of f at x with step h[i] for each input.
func fdGrad(f func(x []float64) float64, x, h []float64) []float64 {
	g := make([]float64, len(x))
	for i := range x {
		a := append([]float64(nil), x...)
		b := append([]float64(nil), x...)
		a[i] += h[i]
		b[i] -= h[i]
		g[i] = (f(a) - f(b)) / (2 * h[i])
	}
	return g
}

func closeTo(t *testing.T, name string, got, want []float64) {
	t.Helper()
	big := 0.0
	for _, w := range want {
		big = math.Max(big, math.Abs(w))
	}
	for i := range want {
		if math.Abs(got[i]-want[i]) > 1e-5*math.Abs(want[i])+1e-7*big {
			t.Errorf("%s gradient[%d] = %v, finite difference %v", name, i, got[i], want[i])
		}
	}
}

type invCase struct {
	name  string
	x     []float64
	h     []float64
	plain func(x []float64) (float64, error)
	u     func(m []Measured[float64]) (Uncertain[float64], error)
	prop  func(v, s []float64, r [][]float64) (Uncertain[float64], error)
}

func invCases() []invCase {
	ct500 := mustAny(CtFreezing(20.0, 500.0))
	return []invCase{
		{
			"n_squared",
			[]float64{34.5, 10, 100, 34.7, 9, 200, 9.81},
			[]float64{1e-3, 1e-3, 1e-2, 1e-3, 1e-3, 1e-2, 1e-3},
			func(x []float64) (float64, error) { return NSquared(x[0], x[1], x[2], x[3], x[4], x[5], x[6]) },
			func(m []Measured[float64]) (Uncertain[float64], error) {
				return NSquaredU(m[0], m[1], m[2], m[3], m[4], m[5], m[6])
			}, NSquaredPropagate[float64],
		},
		{
			"pot_enthalpy_ice_freezing",
			[]float64{35, 500},
			[]float64{1e-3, 1e-1},
			func(x []float64) (float64, error) { return PotEnthalpyIceFreezing(x[0], x[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return PotEnthalpyIceFreezingU(m[0], m[1]) },
			PotEnthalpyIceFreezingPropagate[float64],
		},
		{
			"sa_freezing_from_t",
			[]float64{-2.0, 100},
			[]float64{1e-4, 1e-1},
			func(x []float64) (float64, error) { return SaFreezingFromT(x[0], x[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return SaFreezingFromTU(m[0], m[1]) },
			SaFreezingFromTPropagate[float64],
		},
		{
			"sa_freezing_from_ct",
			[]float64{ct500, 500},
			[]float64{1e-5, 1e-1},
			func(x []float64) (float64, error) { return SaFreezingFromCt(x[0], x[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return SaFreezingFromCtU(m[0], m[1]) },
			SaFreezingFromCtPropagate[float64],
		},
		{
			"pressure_freezing_ct",
			[]float64{35, -2.0},
			[]float64{1e-3, 1e-5},
			func(x []float64) (float64, error) { return PressureFreezingCt(x[0], x[1]) },
			func(m []Measured[float64]) (Uncertain[float64], error) { return PressureFreezingCtU(m[0], m[1]) },
			PressureFreezingCtPropagate[float64],
		},
	}
}

func measuredOf(x, s []float64) []Measured[float64] {
	m := make([]Measured[float64], len(x))
	for i := range x {
		m[i] = Measured[float64]{x[i], s[i]}
	}
	return m
}

func TestUncertainInverseFormsMatchPlainAndFiniteDifference(t *testing.T) {
	for _, c := range invCases() {
		plain, err := c.plain(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		s := make([]float64, len(c.x))
		for i := range s {
			s[i] = 0.01 * (1 + math.Abs(c.x[i])*0.01)
		}
		u, err := c.u(measuredOf(c.x, s))
		if err != nil {
			t.Fatal(c.name, err)
		}
		if math.Float64bits(u.Value) != math.Float64bits(plain) {
			t.Errorf("%s: U value bits differ from the plain call", c.name)
		}
		p, err := c.prop(c.x, s, nil)
		if err != nil {
			t.Fatal(c.name, err)
		}
		if math.Float64bits(p.Value) != math.Float64bits(plain) || len(p.Gradient) != len(c.x) {
			t.Errorf("%s: Propagate value or gradient length wrong", c.name)
		}
		if !(u.StdDev > 0) || math.Abs(u.StdDev-p.StdDev) > 1e-12*p.StdDev {
			t.Errorf("%s: U std %v, Propagate std %v", c.name, u.StdDev, p.StdDev)
		}
		fd := fdGrad(func(x []float64) float64 { return mustAny(c.plain(x)) }, c.x, c.h)
		closeTo(t, c.name, p.Gradient, fd)
		// Exact inputs: same bits, std_dev 0.
		e, err := c.u(measuredOf(c.x, make([]float64, len(c.x))))
		if err != nil || e.StdDev != 0 || math.Float64bits(e.Value) != math.Float64bits(plain) {
			t.Errorf("%s: exact inputs gave %v %v", c.name, e, err)
		}
	}
}

func TestUncertainInverseFormsUseTheCorrelationMatrix(t *testing.T) {
	for _, c := range invCases() {
		n := len(c.x)
		s := make([]float64, n)
		for i := range s {
			s[i] = 0.01 * (1 + math.Abs(c.x[i])*0.01)
		}
		r := make([][]float64, n)
		for i := range r {
			r[i] = make([]float64, n)
			r[i][i] = 1
		}
		r[0][1], r[1][0] = 0.6, 0.6
		ind, err := c.prop(c.x, s, nil)
		if err != nil {
			t.Fatal(c.name, err)
		}
		cor, err := c.prop(c.x, s, r)
		if err != nil {
			t.Fatal(c.name, err)
		}
		want := StdFromGradient(cor.Gradient, s, r)
		if math.Abs(cor.StdDev-want) > 1e-12*want {
			t.Errorf("%s: correlated std %v, full gradient %v", c.name, cor.StdDev, want)
		}
		if cor.StdDev == ind.StdDev {
			t.Errorf("%s: the correlation did not change the std_dev", c.name)
		}
	}
}

func TestUncertainPtFirstDerivatives(t *testing.T) {
	x := []float64{35, 10}
	plain, err := PtFirstDerivatives(x[0], x[1])
	if err != nil {
		t.Fatal(err)
	}
	s := []float64{0.01, 0.02}
	u, err := PtFirstDerivativesU(Measured[float64]{x[0], s[0]}, Measured[float64]{x[1], s[1]})
	if err != nil {
		t.Fatal(err)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	p, err := PtFirstDerivativesPropagate(x, s, r)
	if err != nil {
		t.Fatal(err)
	}
	for k := range plain {
		if math.Float64bits(u[k].Value) != math.Float64bits(plain[k]) || math.Float64bits(p[k].Value) != math.Float64bits(plain[k]) {
			t.Errorf("output %d: value bits differ from the plain call", k)
		}
		fd := fdGrad(func(v []float64) float64 { return mustAny(PtFirstDerivatives(v[0], v[1]))[k] }, x, []float64{1e-3, 1e-3})
		closeTo(t, "pt_first_derivatives", p[k].Gradient, fd)
		want := StdFromGradient(p[k].Gradient, s, r)
		if math.Abs(p[k].StdDev-want) > 1e-12*want {
			t.Errorf("output %d: std %v, full gradient %v", k, p[k].StdDev, want)
		}
	}
	// At sa = 0 the slope with respect to sa is infinite: unavailable.
	z, err := PtFirstDerivativesPropagate([]float64{0, 10}, []float64{0.01, 0}, nil)
	var ue *UnavailableError
	if err == nil && !errors.As(z[0].Err, &ue) {
		t.Errorf("sa = 0 gave %v %v, want unavailable", z, err)
	}
}

func TestUncertainInverseNearLimitSeamAndUnavailable(t *testing.T) {
	// NSquared: sa1 within two standard deviations of 0 gives the near_limit warning.
	n := []float64{0.5, 10, 100, 34.7, 9, 200, 9.81}
	w, err := NSquaredPropagate(n, []float64{0.4, 0, 0, 0.01, 0, 0, 0}, nil)
	if err != nil || w.Warning == nil || w.Warning.Input != "sa1" || w.Warning.Kind != WarningNearLimit {
		t.Errorf("n_squared near limit: %+v %v", w.Warning, err)
	}
	// The clamp of the inverse functions at sa = 0 is a corner: warning on ct and a larger std_dev.
	ct0 := mustAny(CtFreezing(0.0, 500.0))
	base, err := SaFreezingFromCtPropagate([]float64{ct0 - 0.2, 500}, []float64{0.01, 0}, nil)
	if err != nil || base.Warning != nil {
		t.Fatalf("away from the clamp: %+v %v", base, err)
	}
	c, err := SaFreezingFromCtPropagate([]float64{ct0, 500}, []float64{0.01, 0}, nil)
	if err != nil || c.Warning == nil || c.Warning.Input != "ct" {
		t.Fatalf("clamp: %+v %v", c, err)
	}
	if c.StdDev <= math.Abs(c.Gradient[0])*0.01*(1-1e-12) {
		t.Errorf("the corner step is not added: %v", c.StdDev)
	}
	// PressureFreezingCt at p = 0.
	ctp := mustAny(CtFreezing(35.0, 0.0))
	pp, err := PressureFreezingCtPropagate([]float64{35, ctp}, []float64{0, 0.01}, nil)
	if err != nil || pp.Warning == nil || pp.Warning.Input != "ct" {
		t.Errorf("pressure clamp: %+v %v", pp, err)
	}
	// Exact slope at sa = 0 is not given when sa has a std_dev.
	_, err = PotEnthalpyIceFreezingPropagate([]float64{0, 100}, []float64{0.01, 0}, nil)
	var ue *UnavailableError
	if !errors.As(err, &ue) {
		t.Errorf("sa = 0: %v, want unavailable", err)
	}
	// A plain error passes through as PlainError.
	_, err = SaFreezingFromTU(Measured[float64]{5, 0.01}, Measured[float64]{100, 0})
	var pe *PlainError
	if !errors.As(err, &pe) {
		t.Errorf("plain error: %v", err)
	}
}
