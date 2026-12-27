package teos10

import (
	"errors"
	"math"
	"testing"
)

type ctCase struct {
	name  string
	x     []float64
	plain func(x []float64) (float64, error)
	u     func(m []Measured[float64]) (Uncertain[float64], error)
	prop  func(v, s []float64, r [][]float64) (Uncertain[float64], error)
}

func p2(f func(a, b float64) (float64, error)) func([]float64) (float64, error) {
	return func(x []float64) (float64, error) { return f(x[0], x[1]) }
}

func p3(f func(a, b, c float64) (float64, error)) func([]float64) (float64, error) {
	return func(x []float64) (float64, error) { return f(x[0], x[1], x[2]) }
}

func u2c(f func(a, b Measured[float64]) (Uncertain[float64], error)) func([]Measured[float64]) (Uncertain[float64], error) {
	return func(m []Measured[float64]) (Uncertain[float64], error) { return f(m[0], m[1]) }
}

func u3c(f func(a, b, c Measured[float64]) (Uncertain[float64], error)) func([]Measured[float64]) (Uncertain[float64], error) {
	return func(m []Measured[float64]) (Uncertain[float64], error) { return f(m[0], m[1], m[2]) }
}

func ctCases(t *testing.T) []ctCase {
	t.Helper()
	ent := mustAny(EntropyFromPt(35.0, 10.0))
	h := mustAny(Enthalpy(35.0, 10.0, 1000.0))
	rho := mustAny(Rho(35.0, 10.0, 1000.0))
	sp := []float64{35, 10}
	spp := []float64{35, 10, 1000}
	return []ctCase{
		{"entropy_from_pt", sp, p2(EntropyFromPt[float64]), u2c(EntropyFromPtU[float64]), EntropyFromPtPropagate[float64]},
		{"pt_from_entropy", []float64{35, ent}, p2(PtFromEntropy[float64]), u2c(PtFromEntropyU[float64]), PtFromEntropyPropagate[float64]},
		{"entropy_from_ct", sp, p2(EntropyFromCt[float64]), u2c(EntropyFromCtU[float64]), EntropyFromCtPropagate[float64]},
		{"ct_from_entropy", []float64{35, ent}, p2(CtFromEntropy[float64]), u2c(CtFromEntropyU[float64]), CtFromEntropyPropagate[float64]},
		{"pot_enthalpy_from_pt", sp, p2(PotEnthalpyFromPt[float64]), u2c(PotEnthalpyFromPtU[float64]), PotEnthalpyFromPtPropagate[float64]},
		{"ct_from_pt", sp, p2(CtFromPt[float64]), u2c(CtFromPtU[float64]), CtFromPtPropagate[float64]},
		{"pt_from_ct", sp, p2(PtFromCt[float64]), u2c(PtFromCtU[float64]), PtFromCtPropagate[float64]},
		{"ct_from_t", spp, p3(CtFromT[float64]), u3c(CtFromTU[float64]), CtFromTPropagate[float64]},
		{"t_from_ct", spp, p3(TFromCt[float64]), u3c(TFromCtU[float64]), TFromCtPropagate[float64]},
		{"ct_from_enthalpy", []float64{35, h, 1000}, p3(CtFromEnthalpy[float64]), u3c(CtFromEnthalpyU[float64]), CtFromEnthalpyPropagate[float64]},
		{"rho", spp, p3(Rho[float64]), u3c(RhoU[float64]), RhoPropagate[float64]},
		{"specvol", spp, p3(Specvol[float64]), u3c(SpecvolU[float64]), SpecvolPropagate[float64]},
		{"alpha", spp, p3(Alpha[float64]), u3c(AlphaU[float64]), AlphaPropagate[float64]},
		{"beta", spp, p3(Beta[float64]), u3c(BetaU[float64]), BetaPropagate[float64]},
		{"sound_speed", spp, p3(SoundSpeed[float64]), u3c(SoundSpeedU[float64]), SoundSpeedPropagate[float64]},
		{"enthalpy", spp, p3(Enthalpy[float64]), u3c(EnthalpyU[float64]), EnthalpyPropagate[float64]},
		{"internal_energy", spp, p3(InternalEnergy[float64]), u3c(InternalEnergyU[float64]), InternalEnergyPropagate[float64]},
		{"kappa", spp, p3(Kappa[float64]), u3c(KappaU[float64]), KappaPropagate[float64]},
		{"alpha_on_beta", spp, p3(AlphaOnBeta[float64]), u3c(AlphaOnBetaU[float64]), AlphaOnBetaPropagate[float64]},
		{"specvol_anom_standard", spp, p3(SpecvolAnomStandard[float64]), u3c(SpecvolAnomStandardU[float64]), SpecvolAnomStandardPropagate[float64]},
		{"dynamic_enthalpy", spp, p3(DynamicEnthalpy[float64]), u3c(DynamicEnthalpyU[float64]), DynamicEnthalpyPropagate[float64]},
		{"sa_from_rho", []float64{rho, 10, 1000}, p3(SaFromRho[float64]), u3c(SaFromRhoU[float64]), SaFromRhoPropagate[float64]},
		{"ct_maxdensity", []float64{10, 100}, p2(CtMaxdensity[float64]), u2c(CtMaxdensityU[float64]), CtMaxdensityPropagate[float64]},
		{"sigma0", sp, p2(Sigma0[float64]), u2c(Sigma0U[float64]), Sigma0Propagate[float64]},
		{"sigma1", sp, p2(Sigma1[float64]), u2c(Sigma1U[float64]), Sigma1Propagate[float64]},
		{"sigma2", sp, p2(Sigma2[float64]), u2c(Sigma2U[float64]), Sigma2Propagate[float64]},
		{"sigma3", sp, p2(Sigma3[float64]), u2c(Sigma3U[float64]), Sigma3Propagate[float64]},
		{"sigma4", sp, p2(Sigma4[float64]), u2c(Sigma4U[float64]), Sigma4Propagate[float64]},
	}
}

// Nominal bits equal the plain result, exact inputs give 0, and the gradient agrees with a
// central difference of the plain function (an independent check of the native derivatives).
func TestUncertainCtFunctions(t *testing.T) {
	for _, c := range ctCases(t) {
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatal(c.name, err)
		}
		ex := make([]Measured[float64], len(c.x))
		ms := make([]Measured[float64], len(c.x))
		for i, v := range c.x {
			ex[i] = Exact(v)
			ms[i] = Measured[float64]{v, 1e-3 * (1 + math.Abs(v)*1e-3)}
		}
		r, err := c.u(ex)
		if err != nil || r.StdDev != 0 || math.Float64bits(r.Value) != math.Float64bits(want) {
			t.Errorf("%s exact: %v %v", c.name, r, err)
		}
		m, err := c.u(ms)
		if err != nil || !(m.StdDev > 0) || math.Float64bits(m.Value) != math.Float64bits(want) {
			t.Errorf("%s measured: %v %v", c.name, m, err)
		}
		s := make([]float64, len(c.x))
		for i := range s {
			s[i] = ms[i].StdDev
		}
		p, err := c.prop(c.x, s, nil)
		if err != nil || p.StdDev != m.StdDev || len(p.Gradient) != len(c.x) {
			t.Errorf("%s propagate: %v %v", c.name, p, err)
			continue
		}
		for i := range c.x {
			h := 1e-4 * math.Max(1, math.Abs(c.x[i]))
			up, dn := append([]float64(nil), c.x...), append([]float64(nil), c.x...)
			up[i] += h
			dn[i] -= h
			fu, e1 := c.plain(up)
			fd, e2 := c.plain(dn)
			if e1 != nil || e2 != nil {
				t.Fatal(c.name, e1, e2)
			}
			fdiff := (fu - fd) / (2 * h)
			if math.Abs(p.Gradient[i]-fdiff) > 1e-4*math.Abs(fdiff)+1e-7*math.Abs(want)/h*1e-3 {
				t.Errorf("%s d%d: %v against difference %v", c.name, i, p.Gradient[i], fdiff)
			}
		}
	}
}

func TestUncertainCtSeamsAndErrors(t *testing.T) {
	var un *UnavailableError
	if _, err := RhoU(Measured[float64]{0, 0.1}, Exact(10.0), Exact(0.0)); !errors.As(err, &un) {
		t.Errorf("sa = 0 with a std_dev must be unavailable: %v", err)
	}
	if _, err := RhoU(Exact(0.0), Exact(10.0), Measured[float64]{100, 1}); err != nil {
		t.Error(err)
	}
	var bad *PlainError
	if _, err := Sigma0U(Measured[float64]{-1, 0.1}, Exact(10.0)); !errors.As(err, &bad) {
		t.Errorf("plain error not visible: %v", err)
	}
	r, err := Sigma0U(Measured[float64]{1, 0.6}, Exact(10.0))
	if err != nil || r.Warning == nil || r.Warning.String() != "near_limit: sa" {
		t.Errorf("warning: %v %v", r, err)
	}
}
