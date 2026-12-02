// Stability oracle replays and properties preserve Rust arithmetic and error order.
package teos10

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

// Given both oracle precisions, when scalar stability functions run, then O/X values and errors agree.
func TestNSquaredTurnerAngleStabilityRatioGravReplay(t *testing.T) {
	stabilityReplay[float64](t)
	stabilityReplay[float32](t)
}

func stabilityReplay[T Float](t *testing.T) {
	r := replay7(t, "n_squared", NSquared[T])
	stabilityAssert(t, !(r.rows != 32 || r.errorRows != 13), "n_squared: %+v", r)
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table, err := fixture.Read("../tests/data/turner" + suffix + ".tsv")
	stabilityAssert(t, !(err != nil), "%v", err)
	reports := map[string]*replayReport{"turner_angle": {}, "stability_ratio": {}, "grav": {}}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		report := reports[name]
		stabilityAssert(t, !(report == nil), "unknown function %q", name)
		stabilityReplayRow[T](t, table, row, name, report)
	}
	stabilityAssert(t, !(len(table.Rows) != 309), "got %d rows", len(table.Rows))
	for name, report := range reports {
		stabilityAssert(t, !(report.rows-report.errorRows < 21 || report.errorRows < 7), "%s: %+v", name, report)
		t.Logf("turner%s %s: %+v", suffix, name, report)
	}
}

func stabilityReplayRow[T Float](t *testing.T, table *fixture.Table, row []string, name string, report *replayReport) {
	var err error
	var a [6]T
	for i := range a {
		s := row[table.Col(fmt.Sprintf("a%d", i+1))]
		if s != "-" {
			a[i] = T(number(s))
		}
	}
	var v T
	switch name {
	case "turner_angle":
		v, err = TurnerAngle(a[0], a[1], a[2], a[3], a[4], a[5])
	case "stability_ratio":
		v, err = StabilityRatio(a[0], a[1], a[2], a[3], a[4], a[5])
	case "grav":
		v, err = Grav(a[0], a[1])
	}
	report.rows++
	want := row[table.Col("error")]
	switch {
	case want != "-":
		report.errorRows++
		if field, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
			inputName(t, err, field)
		} else if want != "NoValue" || !errors.Is(err, ErrNoValue) {
			t.Errorf("%s %v: want %s got %v", name, a, want, err)
		}
	case err != nil:
		t.Error(name, a, err)
	default:
		for _, failure := range checkReplayValue(table, row, v, fmt.Sprint(name, a), report) {
			t.Error(failure)
		}
	}
}

// Given profiles, when evaluated, then each result equals its scalar pair bit for bit.
func TestNSquaredProfileTurnerProfileMatchesEachPairBitForBit(t *testing.T) {
	stabilityProfiles[float64](t)
	stabilityProfiles[float32](t)
}

func stabilityProfiles[T Float](t *testing.T) {
	sa := []T{34.5, 34.6, 34.7, 34.8, 34.9, 35}
	ct := []T{15, 12, 9, 6, 4, 2}
	p := []T{0, 1000, 2000, 3000, 4000, 5000}
	n2, mid := make([]T, 5), make([]T, 5)
	stabilityAssert(t, !(err := NSquaredProfile(sa, ct, p, T(9.81), n2, mid); err != nil), "%v", err)
	for i := range n2 {
		v, err := NSquared(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1], T(9.81))
		stabilityAssert(t, !(err != nil || math.Float64bits(float64(v)) != math.Float64bits(float64(n2[i])) || mid[i] != (p[i]+p[i+1])/2), "pair %d: %v %v", i, v, err)
	}
	sa, ct, p = []T{35, 34.97, 34.9, 35.2}, []T{15, 14.8, 14, 14.5}, []T{0, 10, 100, 300}
	tu, rr, mid := make([]T, 3), make([]T, 3), make([]T, 3)
	stabilityAssert(t, !(err := TurnerProfile(sa, ct, p, tu, rr, mid); err != nil), "%v", err)
	for i := range tu {
		angle, err := TurnerAngle(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
		stabilityAssert(t, !(err != nil), "%v", err)
		ratio, err := StabilityRatio(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
		stabilityAssert(t, !(err != nil || math.Float64bits(float64(angle)) != math.Float64bits(float64(tu[i])) || math.Float64bits(float64(ratio)) != math.Float64bits(float64(rr[i])) || mid[i] != (p[i]+p[i+1])/2), "Turner pair %d: %v", i, err)
		if !is32[T]() {
			want := -math.Tan((float64(angle) + 45) * math.Pi / 180)
			stabilityAssert(t, !(math.Abs(float64(ratio)-want) > 1e-9*(1+math.Abs(float64(ratio)))), "ratio %g want %g", ratio, want)
		}
	}
}

func TestNSquaredColderBelowIsStable(t *testing.T) {
	for _, ct := range [][2]float64{{15, 10}, {10, 5}, {5, 2}} {
		v, err := NSquared(35, ct[0], 0, 35, ct[1], 1000, 9.81)
		stabilityAssert(t, !(err != nil || !(v > 0)), "%v: %g %v", ct, v, err)
	}
}

func TestNSquaredTurnerAngleStabilityRatioGravF32AgreesWithF64(t *testing.T) {
	for _, pair := range [][2]float32{{35, 5}, {35.5, 15}, {34.5, 12}} {
		v, e := NSquared[float32](35, 10, 100, pair[0], pair[1], 1100, 9.81)
		w, f := NSquared(35, 10, 100, float64(pair[0]), float64(pair[1]), 1100, float64(float32(9.81)))
		stabilityAssert(t, !(e != nil || f != nil || math.Abs(float64(v)-w) > 1e-3*math.Abs(w)), "%v: %g %g %v %v", pair, v, w, e, f)
	}
	for _, fn := range []struct {
		small func(float32, float32, float32, float32, float32, float32) (float32, error)
		large func(float64, float64, float64, float64, float64, float64) (float64, error)
	}{
		{TurnerAngle[float32], TurnerAngle[float64]}, {StabilityRatio[float32], StabilityRatio[float64]},
	} {
		v, e := fn.small(35, 15, 0, 34.97, 14.8, 10)
		w, f := fn.large(35, 15, 0, 34.97, 14.8, 10)
		stabilityAssert(t, !(e != nil || f != nil || math.Abs(float64(v)-w) > 1e-3*math.Abs(w)), "%g %g %v %v", v, w, e, f)
	}
	v, e := Grav[float32](30, -1000)
	w, f := Grav[float64](30, -1000)
	stabilityAssert(t, !(e != nil || f != nil || math.Abs(float64(v)-w) > 1e-5*w), "%g %g %v %v", v, w, e, f)
}

// Given competing invalid inputs, when checked, then errors.As names the first Rust argument.
func TestNSquaredTurnerAngleStabilityRatioBottleChecksInArgumentOrder(t *testing.T) {
	nan := math.NaN()
	cases := []struct {
		a    [7]float64
		name string
	}{
		{[7]float64{0, nan, -1, 0, nan, -1, 0}, "sa1"},
		{[7]float64{35, nan, -1, 0, nan, -1, 0}, "ct1"},
		{[7]float64{35, 10, -1, 0, nan, -1, 0}, "p1"},
		{[7]float64{35, 10, 0, 0, nan, -1, 0}, "sa2"},
		{[7]float64{35, 10, 0, 35, nan, -1, 0}, "ct2"},
		{[7]float64{35, 10, 0, 35, 9, -1, 0}, "p2"},
		{[7]float64{35, 10, 100, 35, 9, 100, 9.81}, "p2"},
		{[7]float64{35, 10, 100, 35, 9, 50, 0}, "p2"},
		{[7]float64{35, 10, 0, 35, 9, 100, 0}, "grav"},
	}
	for _, c := range cases {
		a := c.a
		_, err := NSquared(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
		inputName(t, err, c.name)
		if c.name == "grav" {
			continue
		}
		for _, fn := range []func(float64, float64, float64, float64, float64, float64) (float64, error){TurnerAngle[float64], StabilityRatio[float64]} {
			_, err = fn(a[0], a[1], a[2], a[3], a[4], a[5])
			inputName(t, err, c.name)
		}
	}
}

func TestNSquaredProfileTurnerProfileLengthChecks(t *testing.T) {
	for _, turner := range []bool{false, true} {
		names := []string{"sa", "ct", "p", "n2", "p_mid"}
		if turner {
			names = []string{"sa", "ct", "p", "tu", "rsubrho", "p_mid"}
		}
		for field, name := range names {
			slices := [][]float64{{35, 35}, {10, 9}, {0, 100}, {0}, {0}, {0}}
			// Shorten this and every later slice to verify precedence of simultaneous errors.
			for j := field; j < len(names); j++ {
				slices[j] = slices[j][:0]
			}
			var err error
			if turner {
				err = TurnerProfile(slices[0], slices[1], slices[2], slices[3], slices[4], slices[5])
			} else {
				err = NSquaredProfile(slices[0], slices[1], slices[2], 9.81, slices[3], slices[4])
			}
			inputName(t, err, name)
		}
		var err error
		if turner {
			err = TurnerProfile([]float64{35}, nil, nil, nil, nil, nil)
		} else {
			err = NSquaredProfile([]float64{35}, nil, nil, 9.81, nil, nil)
		}
		inputName(t, err, "sa")
	}
}

func TestNSquaredProfileTurnerProfileStopsAtFirstInvalidPair(t *testing.T) {
	nan := math.NaN()
	sa, ct, p := []float64{35, 34.97, 34.9}, []float64{15, 14.8, 14}, []float64{0, 100, 100}
	a, b, mid := []float64{nan, nan}, []float64{nan, nan}, []float64{nan, nan}
	err := NSquaredProfile(sa, ct, p, 9.81, a, mid)
	inputName(t, err, "p2")
	stabilityAssert(t, !(!isFinite(a[0]) || mid[0] != 50 || !math.IsNaN(a[1]) || !math.IsNaN(mid[1])), "%v", a, mid)
	a, mid = []float64{nan, nan}, []float64{nan, nan}
	err = TurnerProfile(sa, ct, p, a, b, mid)
	inputName(t, err, "p2")
	stabilityAssert(t, !(!isFinite(a[0]) || !isFinite(b[0]) || mid[0] != 50 || !math.IsNaN(a[1]) || !math.IsNaN(b[1]) || !math.IsNaN(mid[1])), "%v", a, b, mid)
	// A ratio error occurs after the angle has been written, before ratio and midpoint writes.
	err = TurnerProfile([]float64{35, 35}, []float64{10, 9}, []float64{0, 100}, a[:1], b[1:], mid[1:])
	stabilityAssert(t, !(!errors.Is(err, ErrNoValue) || !isFinite(a[0]) || !math.IsNaN(b[1]) || !math.IsNaN(mid[1])), "%v", a, b, mid, err)
}

func TestGravEquatorAndErrors(t *testing.T) {
	eq, e := Grav[float64](0, 0)
	pole, f := Grav[float64](90, 0)
	deep, g := Grav[float64](45, -5000)
	surface, h := Grav[float64](45, 0)
	stabilityAssert(t, !(e != nil || f != nil || g != nil || h != nil || eq != 9.780327 || pole <= eq || deep <= surface), "%v", eq, pole, deep, surface, e, f, g, h)
	for _, c := range []struct {
		lat, z float64
		name   string
	}{{90.5, 0, "lat"}, {0, 1, "z"}, {math.NaN(), 1, "lat"}, {0, math.Inf(-1), "z"}} {
		_, err := Grav(c.lat, c.z)
		inputName(t, err, c.name)
	}
}

// Given the public Rust modules, when their names are compared, then all 89 have Go functions.
// Generated batch and SIMD forms are excluded: Go callers loop over the scalar functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := stabilityPublicPorts()
	names := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"chemical", "conservative", "ct_props", "density", "energy", "freezing", "gibbs", "ice", "potential", "salinity", "stability"} {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		stabilityAssert(t, !(err != nil), "%v", err)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			stabilityAssert(t, !(names[name]), "duplicate Rust function %s", name)
			names[name] = true
			stabilityAssert(t, !(ports[name] == nil), "Rust function %s has no Go port", name)
		}
	}
	for name, fn := range ports {
		stabilityAssert(t, !(!names[name] || fn == nil), "invalid Go mapping %s", name)
	}
	stabilityAssert(t, !(len(names) != 89 || len(ports) != 89), "Rust=%d Go=%d want 89", len(names), len(ports))
}

func stabilityPublicPorts() map[string]any {
	return map[string]any{
		"chem_potential_water_t": ChemPotentialWaterT[float64], "chem_potential_relative_t": ChemPotentialRelativeT[float64],
		"dilution_coefficient_t": DilutionCoefficientT[float64], "entropy_from_pt": EntropyFromPt[float64],
		"pt_from_entropy": PtFromEntropy[float64], "entropy_from_ct": EntropyFromCt[float64],
		"ct_from_entropy": CtFromEntropy[float64], "pot_enthalpy_from_pt": PotEnthalpyFromPt[float64],
		"ct_from_pt": CtFromPt[float64], "pt_from_ct": PtFromCt[float64],
		"ct_from_t": CtFromT[float64], "t_from_ct": TFromCt[float64],
		"ct_first_derivatives": CtFirstDerivatives[float64], "ct_first_derivatives_wrt_t": CtFirstDerivativesWrtT[float64],
		"pt_first_derivatives": PtFirstDerivatives[float64], "ct_from_enthalpy": CtFromEnthalpy[float64],
		"rho": Rho[float64], "specvol": Specvol[float64],
		"alpha": Alpha[float64], "beta": Beta[float64],
		"sound_speed": SoundSpeed[float64], "sigma0": Sigma0[float64],
		"sigma1": Sigma1[float64], "sigma2": Sigma2[float64],
		"sigma3": Sigma3[float64], "sigma4": Sigma4[float64],
		"enthalpy": Enthalpy[float64], "internal_energy": InternalEnergy[float64],
		"kappa": Kappa[float64], "alpha_on_beta": AlphaOnBeta[float64],
		"specvol_anom_standard": SpecvolAnomStandard[float64], "dynamic_enthalpy": DynamicEnthalpy[float64],
		"sa_from_rho": SaFromRho[float64], "ct_maxdensity": CtMaxdensity[float64],
		"rho_t": RhoT[float64], "specvol_t": SpecvolT[float64],
		"alpha_wrt_t": AlphaWrtT[float64], "beta_const_t": BetaConstT[float64],
		"kappa_t": KappaT[float64], "kappa_const_t": KappaConstT[float64],
		"sound_speed_t": SoundSpeedT[float64], "entropy_t": EntropyT[float64],
		"enthalpy_t": EnthalpyT[float64], "internal_energy_t": InternalEnergyT[float64],
		"cp_t": CpT[float64], "t_freezing": TFreezing[float64],
		"ct_freezing": CtFreezing[float64], "t_freezing_dsa": TFreezingDsa[float64],
		"t_freezing_dp": TFreezingDp[float64], "latentheat_melting": LatentheatMelting[float64],
		"sa_freezing_from_t": SaFreezingFromT[float64], "melting_ice_sa_ct_ratio": MeltingIceSaCtRatio[float64],
		"melting_ice_equilibrium_sa_ct_ratio": MeltingIceEquilibriumSaCtRatio[float64], "melting_ice_into_seawater": MeltingIceIntoSeawater[float64],
		"ct_freezing_first_derivatives": CtFreezingFirstDerivatives[float64], "sa_freezing_from_ct": SaFreezingFromCt[float64],
		"pressure_freezing_ct": PressureFreezingCt[float64], "pot_enthalpy_ice_freezing": PotEnthalpyIceFreezing[float64],
		"gibbs": Gibbs[float64], "gibbs_ice": GibbsIce[float64],
		"rho_ice": RhoIce[float64], "entropy_ice": EntropyIce[float64],
		"enthalpy_ice": EnthalpyIce[float64], "internal_energy_ice": InternalEnergyIce[float64],
		"cp_ice": CpIce[float64], "specvol_ice": SpecvolIce[float64],
		"alpha_wrt_t_ice": AlphaWrtTIce[float64], "kappa_t_ice": KappaTIce[float64],
		"pt0_from_t_ice": Pt0FromTIce[float64], "kappa_ice": KappaIce[float64],
		"sound_speed_ice": SoundSpeedIce[float64], "adiabatic_lapse_rate_ice": AdiabaticLapseRateIce[float64],
		"pressure_coefficient_ice": PressureCoefficientIce[float64], "helmholtz_energy_ice": HelmholtzEnergyIce[float64],
		"chem_potential_water_ice": ChemPotentialWaterIce[float64], "pt_from_t_ice": PtFromTIce[float64],
		"t_from_pt0_ice": TFromPt0Ice[float64], "pt_from_t": PtFromT[float64],
		"pt0_from_t": Pt0FromT[float64], "sr_from_sp": SrFromSp[float64],
		"sp_from_sr": SpFromSr[float64], "sa_from_sp": SaFromSp[float64],
		"sp_from_sa": SpFromSa[float64], "n_squared": NSquared[float64],
		"n_squared_profile": NSquaredProfile[float64], "turner_angle": TurnerAngle[float64],
		"stability_ratio": StabilityRatio[float64], "turner_profile": TurnerProfile[float64],
		"grav": Grav[float64],
	}
}

func stabilityAssert(t *testing.T, ok bool, format string, args ...any) {
	t.Helper()
	if !ok {
		t.Fatalf(format, args...)
	}
}
