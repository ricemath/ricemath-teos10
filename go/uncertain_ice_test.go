package teos10

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type propFn = func(v, s []float64, r [][]float64) (Uncertain[float64], error)

var iceCases = map[string]struct {
	plain func(t, p float64) (float64, error)
	u     func(t, p Measured[float64]) (Uncertain[float64], error)
	prop  propFn
}{
	"rho_ice":                  {RhoIce[float64], RhoIceU[float64], RhoIcePropagate[float64]},
	"entropy_ice":              {EntropyIce[float64], EntropyIceU[float64], EntropyIcePropagate[float64]},
	"enthalpy_ice":             {EnthalpyIce[float64], EnthalpyIceU[float64], EnthalpyIcePropagate[float64]},
	"internal_energy_ice":      {InternalEnergyIce[float64], InternalEnergyIceU[float64], InternalEnergyIcePropagate[float64]},
	"cp_ice":                   {CpIce[float64], CpIceU[float64], CpIcePropagate[float64]},
	"specvol_ice":              {SpecvolIce[float64], SpecvolIceU[float64], SpecvolIcePropagate[float64]},
	"alpha_wrt_t_ice":          {AlphaWrtTIce[float64], AlphaWrtTIceU[float64], AlphaWrtTIcePropagate[float64]},
	"kappa_t_ice":              {KappaTIce[float64], KappaTIceU[float64], KappaTIcePropagate[float64]},
	"kappa_ice":                {KappaIce[float64], KappaIceU[float64], KappaIcePropagate[float64]},
	"sound_speed_ice":          {SoundSpeedIce[float64], SoundSpeedIceU[float64], SoundSpeedIcePropagate[float64]},
	"adiabatic_lapse_rate_ice": {AdiabaticLapseRateIce[float64], AdiabaticLapseRateIceU[float64], AdiabaticLapseRateIcePropagate[float64]},
	"pressure_coefficient_ice": {PressureCoefficientIce[float64], PressureCoefficientIceU[float64], PressureCoefficientIcePropagate[float64]},
	"helmholtz_energy_ice":     {HelmholtzEnergyIce[float64], HelmholtzEnergyIceU[float64], HelmholtzEnergyIcePropagate[float64]},
	"chem_potential_water_ice": {ChemPotentialWaterIce[float64], ChemPotentialWaterIceU[float64], ChemPotentialWaterIcePropagate[float64]},
	"pt0_from_t_ice":           {Pt0FromTIce[float64], Pt0FromTIceU[float64], Pt0FromTIcePropagate[float64]},
}

func iceDerivativeOrder(t *testing.T, text string) uint32 {
	t.Helper()
	value, err := strconv.ParseUint(text, 10, 32)
	if err != nil {
		t.Fatal(text, err)
	}
	return uint32(value)
}

// The ice rows of the reference table: gradient within 1e-9 of the largest derivative of the row.
func TestUncertainIceReferenceRows(t *testing.T) {
	count := 0
	for _, f := range referenceRows(t) {
		if strings.HasPrefix(f[0], "sw:") {
			continue
		}
		x := nums(t, f[1:])
		var got, want []float64
		switch {
		case f[0] == "pt_from_t_ice":
			r, err := PtFromTIcePropagate(x[:3], []float64{0, 0, 0}, nil)
			if err != nil {
				t.Fatal(f, err)
			}
			got, want = r.Gradient, x[4:7]
		case strings.HasPrefix(f[0], "gibbs_ice_"):
			parts := strings.Split(f[0], "_")
			nt := iceDerivativeOrder(t, parts[2])
			np := iceDerivativeOrder(t, parts[3])
			r, err := GibbsIcePropagate(nt, np, x[:2], []float64{0, 0}, nil)
			if err != nil {
				t.Fatal(f, err)
			}
			got, want = r.Gradient, x[4:6]
		default:
			c, ok := iceCases[f[0]]
			if !ok {
				t.Fatalf("unknown function %s", f[0])
			}
			r, err := c.prop(x[:2], []float64{0, 0}, nil)
			if err != nil {
				t.Fatal(f, err)
			}
			got, want = r.Gradient, x[4:6]
		}
		scale := 0.0
		for _, w := range want {
			scale = math.Max(scale, math.Abs(w))
		}
		for i, w := range want {
			if math.Abs(got[i]-w) > 1e-9*scale {
				t.Errorf("%v: d%d %v against %v", f, i, got[i], w)
			}
		}
		count++
	}
	if count != 14*5+6*5+5+10 {
		t.Fatalf("rows %d", count)
	}
}

func TestUncertainIceNominalBitsAndDiagnostics(t *testing.T) {
	for name, c := range iceCases {
		want, err := c.plain(-10, 1000)
		if err != nil {
			t.Fatal(name, err)
		}
		m, err := c.u(Measured[float64]{-10, 0.1}, Measured[float64]{1000, 1})
		if err != nil || !(m.StdDev > 0) || math.Float64bits(m.Value) != math.Float64bits(want) {
			t.Errorf("%s: %v %v", name, m, err)
		}
		e, err := c.u(Exact(-10.0), Exact(1000.0))
		if err != nil || e.StdDev != 0 {
			t.Errorf("%s exact: %v %v", name, e, err)
		}
		var bad *InvalidInputError
		if _, err = c.u(Exact(math.NaN()), Exact(0.0)); !errors.As(err, &bad) || bad.Name != "t" {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestUncertainIceWarningAndForms(t *testing.T) {
	r, err := RhoIceU(Exact(-10.0), Measured[float64]{1, 0.6})
	if err != nil || r.Warning == nil || r.Warning.String() != "near_limit: p" {
		t.Errorf("warning %v %v", r, err)
	}
	// the inverse and the three-input forms
	x := mustAny(TFromPt0Ice(-10.0, 1000))
	m, err := TFromPt0IceU(Measured[float64]{-10, 0.1}, Measured[float64]{1000, 1})
	if err != nil || math.Float64bits(m.Value) != math.Float64bits(x) || !(m.StdDev > 0) {
		t.Errorf("t_from_pt0 %v %v", m, err)
	}
	y := mustAny(PtFromTIce(-10.0, 1000, 500))
	m, err = PtFromTIceU(Measured[float64]{-10, 0.1}, Measured[float64]{1000, 1}, Measured[float64]{500, 1})
	if err != nil || math.Float64bits(m.Value) != math.Float64bits(y) || !(m.StdDev > 0) {
		t.Errorf("pt_from_t %v %v", m, err)
	}
	g := mustAny(GibbsIce(1, 1, -10.0, 1000))
	m, err = GibbsIceU(1, 1, Measured[float64]{-10, 0.1}, Measured[float64]{1000, 1})
	if err != nil || math.Float64bits(m.Value) != math.Float64bits(g) {
		t.Errorf("gibbs %v %v", m, err)
	}
	if _, err = GibbsIceU(2, 1, Exact(-10.0), Exact(0.0)); err == nil {
		t.Error("order 3 must be refused by the plain call")
	}
}
