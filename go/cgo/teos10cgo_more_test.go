//go:build cgo

package teos10cgo

import (
	"math"
	"testing"

	teos10 "github.com/ricemath/ricemath-teos10-rust/go"
)

// more holds one header function that teos10cgo_test.go does not cover, with one input row.
type more struct {
	name      string
	go64, c64 any
	go32, c32 any
	args      []float64
}

func close64(a, b, tol float64) bool {
	return math.Abs(a-b) <= tol*math.Max(1, math.Max(math.Abs(a), math.Abs(b)))
}

// scalarEntries lists each remaining scalar header function with a valid input row.
func scalarEntries(entropy, enthalpy float64) []more {
	sc := []float64{35, 10}
	sp := []float64{35, 100}
	ice := []float64{-10, 100}
	three := []float64{35, 10, 100}
	return []more{
		{"sigma1", teos10.Sigma1[float64], Sigma1, teos10.Sigma1[float32], Sigma1F32, sc},
		{"sigma2", teos10.Sigma2[float64], Sigma2, teos10.Sigma2[float32], Sigma2F32, sc},
		{"sigma3", teos10.Sigma3[float64], Sigma3, teos10.Sigma3[float32], Sigma3F32, sc},
		{"sigma4", teos10.Sigma4[float64], Sigma4, teos10.Sigma4[float32], Sigma4F32, sc},
		{"ct_maxdensity", teos10.CtMaxdensity[float64], CtMaxdensity, teos10.CtMaxdensity[float32], CtMaxdensityF32, sp},
		{"entropy_from_pt", teos10.EntropyFromPt[float64], EntropyFromPt, teos10.EntropyFromPt[float32], EntropyFromPtF32, sc},
		{"pt_from_entropy", teos10.PtFromEntropy[float64], PtFromEntropy, teos10.PtFromEntropy[float32], PtFromEntropyF32, []float64{35, entropy}},
		{"entropy_from_ct", teos10.EntropyFromCt[float64], EntropyFromCt, teos10.EntropyFromCt[float32], EntropyFromCtF32, sc},
		{"ct_from_entropy", teos10.CtFromEntropy[float64], CtFromEntropy, teos10.CtFromEntropy[float32], CtFromEntropyF32, []float64{35, entropy}},
		{"t_freezing_dsa", teos10.TFreezingDsa[float64], TFreezingDsa, teos10.TFreezingDsa[float32], TFreezingDsaF32, sp},
		{"t_freezing_dp", teos10.TFreezingDp[float64], TFreezingDp, teos10.TFreezingDp[float32], TFreezingDpF32, sp},
		{"latentheat_melting", teos10.LatentheatMelting[float64], LatentheatMelting, teos10.LatentheatMelting[float32], LatentheatMeltingF32, sp},
		{"sa_freezing_from_t", teos10.SaFreezingFromT[float64], SaFreezingFromT, teos10.SaFreezingFromT[float32], SaFreezingFromTF32, []float64{-1, 100}},
		{"melting_ice_equilibrium_sa_ct_ratio", teos10.MeltingIceEquilibriumSaCtRatio[float64], MeltingIceEquilibriumSaCtRatio, teos10.MeltingIceEquilibriumSaCtRatio[float32], MeltingIceEquilibriumSaCtRatioF32, sp},
		{"sa_freezing_from_ct", teos10.SaFreezingFromCt[float64], SaFreezingFromCt, teos10.SaFreezingFromCt[float32], SaFreezingFromCtF32, []float64{-1, 100}},
		{"pressure_freezing_ct", teos10.PressureFreezingCt[float64], PressureFreezingCt, teos10.PressureFreezingCt[float32], PressureFreezingCtF32, []float64{35, -3}},
		{"pot_enthalpy_ice_freezing", teos10.PotEnthalpyIceFreezing[float64], PotEnthalpyIceFreezing, teos10.PotEnthalpyIceFreezing[float32], PotEnthalpyIceFreezingF32, sp},
		{"grav", teos10.Grav[float64], Grav, teos10.Grav[float32], GravF32, []float64{45, -100}},
		{"entropy_ice", teos10.EntropyIce[float64], EntropyIce, teos10.EntropyIce[float32], EntropyIceF32, ice},
		{"enthalpy_ice", teos10.EnthalpyIce[float64], EnthalpyIce, teos10.EnthalpyIce[float32], EnthalpyIceF32, ice},
		{"internal_energy_ice", teos10.InternalEnergyIce[float64], InternalEnergyIce, teos10.InternalEnergyIce[float32], InternalEnergyIceF32, ice},
		{"cp_ice", teos10.CpIce[float64], CpIce, teos10.CpIce[float32], CpIceF32, ice},
		{"specvol_ice", teos10.SpecvolIce[float64], SpecvolIce, teos10.SpecvolIce[float32], SpecvolIceF32, ice},
		{"alpha_wrt_t_ice", teos10.AlphaWrtTIce[float64], AlphaWrtTIce, teos10.AlphaWrtTIce[float32], AlphaWrtTIceF32, ice},
		{"kappa_t_ice", teos10.KappaTIce[float64], KappaTIce, teos10.KappaTIce[float32], KappaTIceF32, ice},
		{"pt0_from_t_ice", teos10.Pt0FromTIce[float64], Pt0FromTIce, teos10.Pt0FromTIce[float32], Pt0FromTIceF32, ice},
		{"kappa_ice", teos10.KappaIce[float64], KappaIce, teos10.KappaIce[float32], KappaIceF32, ice},
		{"sound_speed_ice", teos10.SoundSpeedIce[float64], SoundSpeedIce, teos10.SoundSpeedIce[float32], SoundSpeedIceF32, ice},
		{"adiabatic_lapse_rate_ice", teos10.AdiabaticLapseRateIce[float64], AdiabaticLapseRateIce, teos10.AdiabaticLapseRateIce[float32], AdiabaticLapseRateIceF32, ice},
		{"pressure_coefficient_ice", teos10.PressureCoefficientIce[float64], PressureCoefficientIce, teos10.PressureCoefficientIce[float32], PressureCoefficientIceF32, ice},
		{"helmholtz_energy_ice", teos10.HelmholtzEnergyIce[float64], HelmholtzEnergyIce, teos10.HelmholtzEnergyIce[float32], HelmholtzEnergyIceF32, ice},
		{"chem_potential_water_ice", teos10.ChemPotentialWaterIce[float64], ChemPotentialWaterIce, teos10.ChemPotentialWaterIce[float32], ChemPotentialWaterIceF32, ice},
		{"t_from_pt0_ice", teos10.TFromPt0Ice[float64], TFromPt0Ice, teos10.TFromPt0Ice[float32], TFromPt0IceF32, ice},
		{"ct_from_enthalpy", teos10.CtFromEnthalpy[float64], CtFromEnthalpy, teos10.CtFromEnthalpy[float32], CtFromEnthalpyF32, []float64{35, enthalpy, 100}},
		{"alpha_on_beta", teos10.AlphaOnBeta[float64], AlphaOnBeta, teos10.AlphaOnBeta[float32], AlphaOnBetaF32, three},
		{"specvol_anom_standard", teos10.SpecvolAnomStandard[float64], SpecvolAnomStandard, teos10.SpecvolAnomStandard[float32], SpecvolAnomStandardF32, three},
		{"dynamic_enthalpy", teos10.DynamicEnthalpy[float64], DynamicEnthalpy, teos10.DynamicEnthalpy[float32], DynamicEnthalpyF32, three},
		{"sa_from_rho", teos10.SaFromRho[float64], SaFromRho, teos10.SaFromRho[float32], SaFromRhoF32, []float64{1026, 10, 100}},
		{"enthalpy", teos10.Enthalpy[float64], Enthalpy, teos10.Enthalpy[float32], EnthalpyF32, three},
		{"internal_energy", teos10.InternalEnergy[float64], InternalEnergy, teos10.InternalEnergy[float32], InternalEnergyF32, three},
		{"kappa", teos10.Kappa[float64], Kappa, teos10.Kappa[float32], KappaF32, three},
		{"pt_from_t_ice", teos10.PtFromTIce[float64], PtFromTIce, teos10.PtFromTIce[float32], PtFromTIceF32, []float64{-10, 100, 0}},
		{"melting_ice_sa_ct_ratio", teos10.MeltingIceSaCtRatio[float64], MeltingIceSaCtRatio, teos10.MeltingIceSaCtRatio[float32], MeltingIceSaCtRatioF32, []float64{35, 10, 100, -10}},
		{"turner_angle", teos10.TurnerAngle[float64], TurnerAngle, teos10.TurnerAngle[float32], TurnerAngleF32, []float64{35, 10, 100, 35.1, 9, 200}},
		{"stability_ratio", teos10.StabilityRatio[float64], StabilityRatio, teos10.StabilityRatio[float32], StabilityRatioF32, []float64{35, 10, 100, 35.1, 9, 200}},
	}
}

func f32s(a []float64) []float32 {
	out := make([]float32, len(a))
	for i, v := range a {
		out[i] = float32(v)
	}
	return out
}

// TestRemainingScalarFunctionsMatchGo calls each remaining scalar header function once per float type.
func TestRemainingScalarFunctionsMatchGo(t *testing.T) {
	entropy, err := teos10.EntropyFromPt(35.0, 10.0)
	if err != nil {
		t.Fatal(err)
	}
	enthalpy, err := teos10.Enthalpy(35.0, 10.0, 100.0)
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range scalarEntries(entropy, enthalpy) {
		want, wantErr := lift[float64](e.go64)("", e.args)
		got, gotErr := lift[float64](e.c64)("", e.args)
		if wantErr != nil || gotErr != nil || !close64(got, want, 1e-9) {
			t.Errorf("%s f64: go %v %v, cgo %v %v", e.name, want, wantErr, got, gotErr)
		}
		want32, wantErr32 := lift[float32](e.go32)("", f32s(e.args))
		got32, gotErr32 := lift[float32](e.c32)("", f32s(e.args))
		if wantErr32 != nil || gotErr32 != nil || !close64(float64(got32), float64(want32), 1e-3) {
			t.Errorf("%s f32: go %v %v, cgo %v %v", e.name, want32, wantErr32, got32, gotErr32)
		}
	}
}

// sameArray compares the arrays of one function with a tolerance.
func sameArray[T float32 | float64](t *testing.T, name string, want, got []T, wantErr, gotErr error, tol float64) {
	t.Helper()
	if wantErr != nil || gotErr != nil {
		t.Errorf("%s: go %v, cgo %v", name, wantErr, gotErr)
		return
	}
	for i := range want {
		if !close64(float64(got[i]), float64(want[i]), tol) {
			t.Errorf("%s[%d]: go %v, cgo %v", name, i, want[i], got[i])
		}
	}
}

// TestArrayFunctionsMatchGo calls the header functions that write two or three results.
func TestArrayFunctionsMatchGo(t *testing.T) {
	w2, e1 := teos10.CtFirstDerivatives(35.0, 10.0)
	g2, e2 := CtFirstDerivatives(35, 10)
	sameArray(t, "ct_first_derivatives", w2[:], g2[:], e1, e2, 1e-9)
	w2, e1 = teos10.PtFirstDerivatives(35.0, 10.0)
	g2, e2 = PtFirstDerivatives(35, 10)
	sameArray(t, "pt_first_derivatives", w2[:], g2[:], e1, e2, 1e-9)
	w2, e1 = teos10.CtFreezingFirstDerivatives(35.0, 100.0)
	g2, e2 = CtFreezingFirstDerivatives(35, 100)
	sameArray(t, "ct_freezing_first_derivatives", w2[:], g2[:], e1, e2, 1e-9)
	w3, e1 := teos10.CtFirstDerivativesWrtT(35.0, 10.0, 100.0)
	g3, e2 := CtFirstDerivativesWrtT(35, 10, 100)
	sameArray(t, "ct_first_derivatives_wrt_t", w3[:], g3[:], e1, e2, 1e-9)
	v2, e1 := teos10.CtFirstDerivatives(float32(35), float32(10))
	h2, e2 := CtFirstDerivativesF32(35, 10)
	sameArray(t, "ct_first_derivatives_f32", v2[:], h2[:], e1, e2, 1e-3)
	v2, e1 = teos10.PtFirstDerivatives(float32(35), float32(10))
	h2, e2 = PtFirstDerivativesF32(35, 10)
	sameArray(t, "pt_first_derivatives_f32", v2[:], h2[:], e1, e2, 1e-3)
	v2, e1 = teos10.CtFreezingFirstDerivatives(float32(35), float32(100))
	h2, e2 = CtFreezingFirstDerivativesF32(35, 100)
	sameArray(t, "ct_freezing_first_derivatives_f32", v2[:], h2[:], e1, e2, 1e-3)
	v3, e1 := teos10.CtFirstDerivativesWrtT(float32(35), float32(10), float32(100))
	h3, e2 := CtFirstDerivativesWrtTF32(35, 10, 100)
	sameArray(t, "ct_first_derivatives_wrt_t_f32", v3[:], h3[:], e1, e2, 1e-3)
	wsa, wct, e1 := teos10.MeltingIceIntoSeawater(35.0, 10.0, 100.0, 0.01, -10.0)
	gsa, gct, e2 := MeltingIceIntoSeawater(35, 10, 100, 0.01, -10)
	sameArray(t, "melting_ice_into_seawater", []float64{wsa, wct}, []float64{gsa, gct}, e1, e2, 1e-9)
	vsa, vct, e1 := teos10.MeltingIceIntoSeawater(float32(35), float32(10), float32(100), float32(0.01), float32(-10))
	hsa, hct, e2 := MeltingIceIntoSeawaterF32(35, 10, 100, 0.01, -10)
	sameArray(t, "melting_ice_into_seawater_f32", []float32{vsa, vct}, []float32{hsa, hct}, e1, e2, 1e-3)
}

// TestTurnerProfileMatchesGo calls rm_teos10_turner_profile and checks lengths and values.
func TestTurnerProfileMatchesGo(t *testing.T) {
	sa, ct, p := []float64{35, 35.1, 35.2}, []float64{10, 9, 8}, []float64{0, 100, 200}
	wtu, wrs, wmid := make([]float64, 2), make([]float64, 2), make([]float64, 2)
	gtu, grs, gmid := make([]float64, 2), make([]float64, 2), make([]float64, 2)
	e1 := teos10.TurnerProfile(sa, ct, p, wtu, wrs, wmid)
	e2 := TurnerProfile(sa, ct, p, gtu, grs, gmid)
	sameArray(t, "turner_profile tu", wtu, gtu, e1, e2, 1e-9)
	sameArray(t, "turner_profile rsubrho", wrs, grs, e1, e2, 1e-9)
	sameArray(t, "turner_profile p_mid", wmid, gmid, e1, e2, 1e-9)
	sa32, ct32, p32 := f32s(sa), f32s(ct), f32s(p)
	vtu, vrs, vmid := make([]float32, 2), make([]float32, 2), make([]float32, 2)
	htu, hrs, hmid := make([]float32, 2), make([]float32, 2), make([]float32, 2)
	e1 = teos10.TurnerProfile(sa32, ct32, p32, vtu, vrs, vmid)
	e2 = TurnerProfileF32(sa32, ct32, p32, htu, hrs, hmid)
	sameArray(t, "turner_profile_f32 tu", vtu, htu, e1, e2, 1e-3)
	sameArray(t, "turner_profile_f32 rsubrho", vrs, hrs, e1, e2, 1e-3)
	if kind(TurnerProfile(sa[:1], ct, p, gtu, grs, gmid)) != "invalid:sa" {
		t.Error("a profile with one bottle must name sa")
	}
	if kind(TurnerProfile(sa, ct, p, gtu[:1], grs, gmid)) != "invalid:tu" {
		t.Error("a short output must name tu")
	}
}
