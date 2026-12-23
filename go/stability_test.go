// Stability oracle replays and properties preserve Rust arithmetic and error order.
package teos10

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"

	"ricemath.com/teos10/internal/fixture"
)

// Given both oracle precisions, when scalar stability functions run, then O/X values and errors agree.
func TestNSquaredTurnerAngleStabilityRatioGravReplay(t *testing.T) {
	stabilityReplay[float64](t)
	stabilityReplay[float32](t)
}

func stabilityReplay[T Float](t *testing.T) {
	r := replay7(t, "n_squared", NSquared[T])
	stabilityAssert(t, r.rows == 32 && r.errorRows == 13, "n_squared: %+v", r)
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table := loadTable(t, "tests/data/turner"+suffix+".tsv")
	reports := map[string]*replayReport{"turner_angle": {}, "stability_ratio": {}, "grav": {}}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		report := reports[name]
		stabilityAssert(t, report != nil, "unknown function %q", name)
		stabilityReplayRow[T](t, table, row, name, report)
	}
	stabilityAssert(t, len(table.Rows) == 309, "got %d rows", len(table.Rows))
	for name, report := range reports {
		stabilityAssert(t, report.rows-report.errorRows >= 21 && report.errorRows >= 7, "%s: %+v", name, report)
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
	sa, ct, p := []T{35, 34.97, 34.9, 35.2}, []T{15, 14.8, 14, 14.5}, []T{0, 10, 100, 300}
	n2, tu, rr, mid := make([]T, 3), make([]T, 3), make([]T, 3), make([]T, 3)
	stabilityAssert(t, NSquaredProfile(sa, ct, p, T(9.81), n2, mid) == nil, "NSquaredProfile failed")
	for i := range n2 {
		v, err := NSquared(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1], T(9.81))
		stabilityAssert(t, err == nil && math.Float64bits(float64(v)) == math.Float64bits(float64(n2[i])) && mid[i] == (p[i]+p[i+1])/2, "%v", []any{i, err})
	}
	stabilityAssert(t, TurnerProfile(sa, ct, p, tu, rr, mid) == nil, "TurnerProfile failed")
	for i := range tu {
		for j, fn := range []func(T, T, T, T, T, T) (T, error){TurnerAngle[T], StabilityRatio[T]} {
			v, err := fn(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
			stabilityAssert(t, err == nil && math.Float64bits(float64(v)) == math.Float64bits(float64([][]T{tu, rr}[j][i])), "%v", []any{i, j, err})
		}
		stabilityAssert(t, mid[i] == (p[i]+p[i+1])/2, "%v", []any{i, mid})
		if !is32[T]() {
			want := -math.Tan((float64(tu[i]) + 45) * math.Pi / 180)
			stabilityAssert(t, math.Abs(float64(rr[i])-want) <= 1e-9*(1+math.Abs(float64(rr[i]))), "%v", []any{rr[i], want})
		}
	}
}

// Given competing invalid inputs, when checked, then errors.As names the first Rust argument.
func TestNSquaredTurnerAngleStabilityRatioBottleChecksInArgumentOrder(t *testing.T) {
	nan := math.NaN()
	names := []string{"sa1", "ct1", "p1", "sa2", "ct2", "p2", "p2", "p2", "grav"}
	for i, a := range [][7]float64{
		{0, nan, -1, 0, nan, -1, 0},
		{35, nan, -1, 0, nan, -1, 0},
		{35, 10, -1, 0, nan, -1, 0},
		{35, 10, 0, 0, nan, -1, 0},
		{35, 10, 0, 35, nan, -1, 0},
		{35, 10, 0, 35, 9, -1, 0},
		{35, 10, 100, 35, 9, 100, 9.81},
		{35, 10, 100, 35, 9, 50, 0},
		{35, 10, 0, 35, 9, 100, 0},
	} {
		_, err := NSquared(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
		inputName(t, err, names[i])
		if names[i] == "grav" {
			continue
		}
		for _, fn := range []func(float64, float64, float64, float64, float64, float64) (float64, error){TurnerAngle[float64], StabilityRatio[float64]} {
			_, err = fn(a[0], a[1], a[2], a[3], a[4], a[5])
			inputName(t, err, names[i])
		}
	}
}

func TestNSquaredProfileTurnerProfileLengthChecks(t *testing.T) {
	for _, turner := range []bool{false, true} {
		names := []string{"sa", "ct", "p", "n2", "p_mid"}
		if turner {
			names = []string{"sa", "ct", "p", "tu", "rsubrho", "p_mid"}
		}
		for field, name := range append(names, "sa") {
			slices := [][]float64{{35, 35}, {10, 9}, {0, 100}, {0}, {0}, {0}}
			// Shorten this and every later slice to verify precedence of simultaneous errors.
			for j := field; j < len(names); j++ {
				slices[j] = slices[j][:0]
			}
			if field == len(names) {
				slices[0] = slices[0][:1]
			}
			var err error
			if turner {
				err = TurnerProfile(slices[0], slices[1], slices[2], slices[3], slices[4], slices[5])
			} else {
				err = NSquaredProfile(slices[0], slices[1], slices[2], 9.81, slices[3], slices[4])
			}
			inputName(t, err, name)
		}
	}
}

func TestNSquaredProfileTurnerProfileStopsAtFirstInvalidPair(t *testing.T) {
	nan := math.NaN()
	sa, ct, p := []float64{35, 34.97, 34.9}, []float64{15, 14.8, 14}, []float64{0, 100, 100}
	a, b, mid := []float64{nan, nan}, []float64{nan, nan}, []float64{nan, nan}
	err := NSquaredProfile(sa, ct, p, 9.81, a, mid)
	inputName(t, err, "p2")
	stabilityAssert(t, !(!isFinite(a[0]) || mid[0] != 50 || !math.IsNaN(a[1]) || !math.IsNaN(mid[1])), "%v", []any{a, mid})
	a, mid = []float64{nan, nan}, []float64{nan, nan}
	err = TurnerProfile(sa, ct, p, a, b, mid)
	inputName(t, err, "p2")
	stabilityAssert(t, !(!isFinite(a[0]) || !isFinite(b[0]) || mid[0] != 50 || !math.IsNaN(a[1]) || !math.IsNaN(b[1]) || !math.IsNaN(mid[1])), "%v", []any{a, b, mid})
	// A ratio error occurs after the angle has been written, before ratio and midpoint writes.
	err = TurnerProfile([]float64{35, 35}, []float64{10, 9}, []float64{0, 100}, a[:1], b[1:], mid[1:])
	stabilityAssert(t, !(!errors.Is(err, ErrNoValue) || !isFinite(a[0]) || !math.IsNaN(b[1]) || !math.IsNaN(mid[1])), "%v", []any{a, b, mid, err})
}

// Given the public Rust modules, when their names are compared, then all 89 have Go functions.
// Generated batch and SIMD forms are excluded: Go callers loop over the scalar functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"chem_potential_water_t": ChemPotentialWaterT[float64], "chem_potential_relative_t": ChemPotentialRelativeT[float64], "dilution_coefficient_t": DilutionCoefficientT[float64], "entropy_from_pt": EntropyFromPt[float64],
		"pt_from_entropy": PtFromEntropy[float64], "entropy_from_ct": EntropyFromCt[float64], "ct_from_entropy": CtFromEntropy[float64], "pot_enthalpy_from_pt": PotEnthalpyFromPt[float64],
		"ct_from_pt": CtFromPt[float64], "pt_from_ct": PtFromCt[float64], "ct_from_t": CtFromT[float64], "t_from_ct": TFromCt[float64],
		"ct_first_derivatives": CtFirstDerivatives[float64], "ct_first_derivatives_wrt_t": CtFirstDerivativesWrtT[float64], "pt_first_derivatives": PtFirstDerivatives[float64], "ct_from_enthalpy": CtFromEnthalpy[float64],
		"rho": Rho[float64], "specvol": Specvol[float64], "alpha": Alpha[float64], "beta": Beta[float64],
		"sound_speed": SoundSpeed[float64], "sigma0": Sigma0[float64], "sigma1": Sigma1[float64], "sigma2": Sigma2[float64],
		"sigma3": Sigma3[float64], "sigma4": Sigma4[float64], "enthalpy": Enthalpy[float64], "internal_energy": InternalEnergy[float64],
		"kappa": Kappa[float64], "alpha_on_beta": AlphaOnBeta[float64], "specvol_anom_standard": SpecvolAnomStandard[float64], "dynamic_enthalpy": DynamicEnthalpy[float64],
		"sa_from_rho": SaFromRho[float64], "ct_maxdensity": CtMaxdensity[float64], "rho_t": RhoT[float64], "specvol_t": SpecvolT[float64],
		"alpha_wrt_t": AlphaWrtT[float64], "beta_const_t": BetaConstT[float64], "kappa_t": KappaT[float64], "kappa_const_t": KappaConstT[float64],
		"sound_speed_t": SoundSpeedT[float64], "entropy_t": EntropyT[float64], "enthalpy_t": EnthalpyT[float64], "internal_energy_t": InternalEnergyT[float64],
		"cp_t": CpT[float64], "t_freezing": TFreezing[float64], "ct_freezing": CtFreezing[float64], "t_freezing_dsa": TFreezingDsa[float64],
		"t_freezing_dp": TFreezingDp[float64], "latentheat_melting": LatentheatMelting[float64], "sa_freezing_from_t": SaFreezingFromT[float64], "melting_ice_sa_ct_ratio": MeltingIceSaCtRatio[float64],
		"melting_ice_equilibrium_sa_ct_ratio": MeltingIceEquilibriumSaCtRatio[float64], "melting_ice_into_seawater": MeltingIceIntoSeawater[float64], "ct_freezing_first_derivatives": CtFreezingFirstDerivatives[float64], "sa_freezing_from_ct": SaFreezingFromCt[float64],
		"pressure_freezing_ct": PressureFreezingCt[float64], "pot_enthalpy_ice_freezing": PotEnthalpyIceFreezing[float64], "gibbs": Gibbs[float64], "gibbs_ice": GibbsIce[float64],
		"rho_ice": RhoIce[float64], "entropy_ice": EntropyIce[float64], "enthalpy_ice": EnthalpyIce[float64], "internal_energy_ice": InternalEnergyIce[float64],
		"cp_ice": CpIce[float64], "specvol_ice": SpecvolIce[float64], "alpha_wrt_t_ice": AlphaWrtTIce[float64], "kappa_t_ice": KappaTIce[float64],
		"pt0_from_t_ice": Pt0FromTIce[float64], "kappa_ice": KappaIce[float64], "sound_speed_ice": SoundSpeedIce[float64], "adiabatic_lapse_rate_ice": AdiabaticLapseRateIce[float64],
		"pressure_coefficient_ice": PressureCoefficientIce[float64], "helmholtz_energy_ice": HelmholtzEnergyIce[float64], "chem_potential_water_ice": ChemPotentialWaterIce[float64], "pt_from_t_ice": PtFromTIce[float64],
		"t_from_pt0_ice": TFromPt0Ice[float64], "pt_from_t": PtFromT[float64], "pt0_from_t": Pt0FromT[float64], "sr_from_sp": SrFromSp[float64],
		"sp_from_sr": SpFromSr[float64], "sa_from_sp": SaFromSp[float64], "sp_from_sa": SpFromSa[float64], "n_squared": NSquared[float64],
		"n_squared_profile": NSquaredProfile[float64], "turner_angle": TurnerAngle[float64], "stability_ratio": StabilityRatio[float64], "turner_profile": TurnerProfile[float64],
		"grav": Grav[float64],
	}
	names := make(map[string]bool)
	seen := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"chemical", "conservative", "ct_props", "density", "energy", "freezing", "gibbs", "ice", "potential", "salinity", "stability"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		stabilityAssert(t, err == nil, "%v", err)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if pendingGo[name] {
				seen[name] = true
				continue
			}
			stabilityAssert(t, !names[name], "duplicate Rust function %s", name)
			names[name] = true
			stabilityAssert(t, ports[name] != nil, "Rust function %s has no Go port", name)
		}
	}
	for name := range pendingGo {
		stabilityAssert(t, seen[name], "pendingGo name %s is no longer a Rust function", name)
		stabilityAssert(t, ports[name] == nil, "pendingGo name %s has a Go function: remove it from the list", name)
	}
	for name, fn := range ports {
		stabilityAssert(t, names[name] && fn != nil, "invalid Go mapping %s", name)
	}
	stabilityAssert(t, len(names) == 89 && len(ports) == 89, "Rust=%d Go=%d want 89", len(names), len(ports))
}

func stabilityAssert(t *testing.T, ok bool, format string, args ...any) {
	t.Helper()
	if !ok {
		t.Fatalf(format, args...)
	}
}

// pendingGo lists the Rust functions of the uncertain forms (`_u` and `_propagate`) that Go does
// not have yet. The Go row for uncertain numbers empties this list. The test fails when a Rust
// function has no Go port and is not listed, and when a listed name has a Go port or is no
// longer a Rust function.
var pendingGo = map[string]bool{
	"rho_u":                                         true,
	"rho_propagate":                                 true,
	"specvol_u":                                     true,
	"specvol_propagate":                             true,
	"alpha_u":                                       true,
	"alpha_propagate":                               true,
	"beta_u":                                        true,
	"beta_propagate":                                true,
	"sound_speed_u":                                 true,
	"sound_speed_propagate":                         true,
	"sigma0_u":                                      true,
	"sigma0_propagate":                              true,
	"sigma1_u":                                      true,
	"sigma1_propagate":                              true,
	"sigma2_u":                                      true,
	"sigma2_propagate":                              true,
	"sigma3_u":                                      true,
	"sigma3_propagate":                              true,
	"sigma4_u":                                      true,
	"sigma4_propagate":                              true,
	"enthalpy_u":                                    true,
	"enthalpy_propagate":                            true,
	"internal_energy_u":                             true,
	"internal_energy_propagate":                     true,
	"ct_from_enthalpy_u":                            true,
	"ct_from_enthalpy_propagate":                    true,
	"ct_first_derivatives_u":                        true,
	"ct_first_derivatives_propagate":                true,
	"ct_first_derivatives_wrt_t_u":                  true,
	"ct_first_derivatives_wrt_t_propagate":          true,
	"pt_first_derivatives_u":                        true,
	"pt_first_derivatives_propagate":                true,
	"gibbs_u":                                       true,
	"gibbs_propagate":                               true,
	"rho_ice_u":                                     true,
	"rho_ice_propagate":                             true,
	"entropy_ice_u":                                 true,
	"entropy_ice_propagate":                         true,
	"enthalpy_ice_u":                                true,
	"gibbs_ice_u":                                   true,
	"gibbs_ice_propagate":                           true,
	"enthalpy_ice_propagate":                        true,
	"internal_energy_ice_u":                         true,
	"internal_energy_ice_propagate":                 true,
	"cp_ice_u":                                      true,
	"cp_ice_propagate":                              true,
	"specvol_ice_u":                                 true,
	"specvol_ice_propagate":                         true,
	"alpha_wrt_t_ice_u":                             true,
	"alpha_wrt_t_ice_propagate":                     true,
	"kappa_t_ice_u":                                 true,
	"kappa_t_ice_propagate":                         true,
	"pt0_from_t_ice_u":                              true,
	"pt0_from_t_ice_propagate":                      true,
	"kappa_ice_u":                                   true,
	"kappa_ice_propagate":                           true,
	"sound_speed_ice_u":                             true,
	"sound_speed_ice_propagate":                     true,
	"adiabatic_lapse_rate_ice_u":                    true,
	"adiabatic_lapse_rate_ice_propagate":            true,
	"pressure_coefficient_ice_u":                    true,
	"pressure_coefficient_ice_propagate":            true,
	"helmholtz_energy_ice_u":                        true,
	"helmholtz_energy_ice_propagate":                true,
	"chem_potential_water_ice_u":                    true,
	"chem_potential_water_ice_propagate":            true,
	"pt_from_t_ice_u":                               true,
	"pt_from_t_ice_propagate":                       true,
	"t_from_pt0_ice_u":                              true,
	"t_from_pt0_ice_propagate":                      true,
	"pt_from_t_u":                                   true,
	"pt_from_t_propagate":                           true,
	"pt0_from_t_u":                                  true,
	"pt0_from_t_propagate":                          true,
	"sr_from_sp_u":                                  true,
	"sr_from_sp_propagate":                          true,
	"sp_from_sr_u":                                  true,
	"sp_from_sr_propagate":                          true,
	"sa_from_sp_u":                                  true,
	"sa_from_sp_propagate":                          true,
	"sp_from_sa_u":                                  true,
	"sp_from_sa_propagate":                          true,
	"entropy_from_pt_u":                             true,
	"entropy_from_pt_propagate":                     true,
	"pt_from_entropy_u":                             true,
	"pt_from_entropy_propagate":                     true,
	"entropy_from_ct_u":                             true,
	"entropy_from_ct_propagate":                     true,
	"ct_from_entropy_u":                             true,
	"ct_from_entropy_propagate":                     true,
	"pot_enthalpy_from_pt_u":                        true,
	"pot_enthalpy_from_pt_propagate":                true,
	"ct_from_pt_u":                                  true,
	"ct_from_pt_propagate":                          true,
	"pt_from_ct_u":                                  true,
	"pt_from_ct_propagate":                          true,
	"ct_from_t_u":                                   true,
	"ct_from_t_propagate":                           true,
	"t_from_ct_u":                                   true,
	"t_from_ct_propagate":                           true,
	"alpha_on_beta_propagate":                       true,
	"alpha_on_beta_u":                               true,
	"ct_freezing_first_derivatives_propagate":       true,
	"ct_freezing_first_derivatives_u":               true,
	"ct_freezing_propagate":                         true,
	"ct_freezing_u":                                 true,
	"ct_maxdensity_propagate":                       true,
	"ct_maxdensity_u":                               true,
	"dynamic_enthalpy_propagate":                    true,
	"dynamic_enthalpy_u":                            true,
	"kappa_propagate":                               true,
	"kappa_u":                                       true,
	"latentheat_melting_propagate":                  true,
	"latentheat_melting_u":                          true,
	"melting_ice_equilibrium_sa_ct_ratio_propagate": true,
	"melting_ice_equilibrium_sa_ct_ratio_u":         true,
	"melting_ice_into_seawater_propagate":           true,
	"melting_ice_into_seawater_u":                   true,
	"melting_ice_sa_ct_ratio_propagate":             true,
	"melting_ice_sa_ct_ratio_u":                     true,
	"sa_freezing_from_t_propagate":                  true,
	"sa_freezing_from_t_u":                          true,
	"sa_from_rho_propagate":                         true,
	"sa_from_rho_u":                                 true,
	"specvol_anom_standard_propagate":               true,
	"specvol_anom_standard_u":                       true,
	"t_freezing_dp_propagate":                       true,
	"t_freezing_dp_u":                               true,
	"t_freezing_dsa_propagate":                      true,
	"t_freezing_dsa_u":                              true,
	"t_freezing_propagate":                          true,
	"t_freezing_u":                                  true,
	"sa_freezing_from_ct_u":                         true,
	"sa_freezing_from_ct_propagate":                 true,
	"pressure_freezing_ct_u":                        true,
	"pressure_freezing_ct_propagate":                true,
	"pot_enthalpy_ice_freezing_u":                   true,
	"pot_enthalpy_ice_freezing_propagate":           true,
	"n_squared_u":                                   true,
	"n_squared_propagate":                           true,
	"turner_angle_u":                                true,
	"turner_angle_propagate":                        true,
	"stability_ratio_u":                             true,
	"stability_ratio_propagate":                     true,
	"grav_u":                                        true,
	"grav_propagate":                                true,
	"chem_potential_water_t_u":                      true,
	"chem_potential_water_t_propagate":              true,
	"chem_potential_relative_t_u":                   true,
	"chem_potential_relative_t_propagate":           true,
	"dilution_coefficient_t_u":                      true,
	"dilution_coefficient_t_propagate":              true,
	"rho_t_u":                                       true,
	"rho_t_propagate":                               true,
	"specvol_t_u":                                   true,
	"specvol_t_propagate":                           true,
	"alpha_wrt_t_u":                                 true,
	"alpha_wrt_t_propagate":                         true,
	"beta_const_t_u":                                true,
	"beta_const_t_propagate":                        true,
	"kappa_t_u":                                     true,
	"kappa_t_propagate":                             true,
	"kappa_const_t_u":                               true,
	"kappa_const_t_propagate":                       true,
	"sound_speed_t_u":                               true,
	"sound_speed_t_propagate":                       true,
	"entropy_t_u":                                   true,
	"entropy_t_propagate":                           true,
	"enthalpy_t_u":                                  true,
	"enthalpy_t_propagate":                          true,
	"internal_energy_t_u":                           true,
	"internal_energy_t_propagate":                   true,
	"cp_t_u":                                        true,
	"cp_t_propagate":                                true,
}
