package teos10

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

func iceFunctions[T Float]() map[string]func(T, T) (T, error) {
	return map[string]func(T, T) (T, error){
		"rho_ice": RhoIce[T], "entropy_ice": EntropyIce[T], "enthalpy_ice": EnthalpyIce[T],
		"internal_energy_ice": InternalEnergyIce[T], "cp_ice": CpIce[T], "specvol_ice": SpecvolIce[T],
		"alpha_wrt_t_ice": AlphaWrtTIce[T], "kappa_t_ice": KappaTIce[T], "pt0_from_t_ice": Pt0FromTIce[T],
		"kappa_ice": KappaIce[T], "sound_speed_ice": SoundSpeedIce[T], "adiabatic_lapse_rate_ice": AdiabaticLapseRateIce[T],
		"pressure_coefficient_ice": PressureCoefficientIce[T], "helmholtz_energy_ice": HelmholtzEnergyIce[T],
		"chem_potential_water_ice": ChemPotentialWaterIce[T], "t_from_pt0_ice": TFromPt0Ice[T],
	}
}

func iceReplay[T Float](t *testing.T) {
	t.Helper()
	r := replayIce(t, "gibbs_ice", GibbsIce[T])
	if r.rows != 102 || r.errorRows != 6 {
		t.Fatal(r)
	}
	r = replay2(t, "rho_ice", RhoIce[T])
	if r.rows != 20 || r.errorRows != 4 {
		t.Fatal(r)
	}
	iceDataReplay[T](t)
}

func iceDataReplay[T Float](t *testing.T) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	for _, base := range []string{"ice_props", "ice_props2"} {
		table, e := fixture.Read("../tests/data/" + base + suffix)
		if e != nil {
			t.Fatal(e)
		}
		counts := map[string][2]int{}
		report := replayReport{}
		for _, row := range table.Rows {
			n := row[table.Col("function")]
			temp, p := T(number(row[table.Col("a1")])), T(number(row[table.Col("a2")]))
			var v T
			var err error
			if n == "pt_from_t_ice" {
				v, err = PtFromTIce(temp, p, T(number(row[table.Col("a3")])))
			} else {
				v, err = iceFunctions[T]()[n](temp, p)
			}
			c := counts[n]
			if want := row[table.Col("error")]; want != "-" {
				inputError(t, err, strings.TrimPrefix(want, "InvalidInput:"))
				c[1]++
				report.errorRows++
			} else {
				if err != nil {
					t.Fatal(err)
				}
				c[0]++
				for _, failure := range checkReplayValue(table, row, v, n, &report) {
					t.Error(failure)
				}
			}
			report.rows++
			counts[n] = c
		}
		for n, c := range counts {
			want := [2]int{24, 5}
			if n == "pt_from_t_ice" {
				want = [2]int{48, 8}
			}
			if c != want {
				t.Fatalf("%s: %v", n, c)
			}
		}
		wantRows := 232
		if base == "ice_props2" {
			wantRows = 259
		}
		if report.rows != wantRows || len(counts) != 8 {
			t.Fatal(report, counts)
		}
		t.Logf("%s%s: %+v", base, suffix, report)
	}
}
func TestEntropyIceReplay(t *testing.T) { iceReplay[float64](t); iceReplay[float32](t) }

// Route P: analytic derivatives agree with central differences in C and Pa.
func TestEntropyIceDerivativesAgreeWithDifferences(t *testing.T) {
	for _, s := range [][5]uint32{{1, 0, 0, 0, 0}, {0, 1, 0, 0, 1}, {2, 0, 1, 0, 0}, {1, 1, 1, 0, 1}, {1, 1, 0, 1, 0}, {0, 2, 0, 1, 1}} {
		h, unit := 0.01, 1.0
		if s[4] == 1 {
			h, unit = 1, 1e4
		}
		shift := func(delta float64) float64 {
			x := [2]float64{-5, 2000}
			x[s[4]] += delta
			v, e := GibbsIce(s[2], s[3], x[0], x[1])
			return mustValue(t, v, e)
		}
		exact, e := GibbsIce(s[0], s[1], -5.0, 2000.0)
		nearValue(t, (shift(h)-shift(-h))/(2*h*unit), mustValue(t, exact, e), 1e-5*math.Abs(exact))
	}
}

func TestEntropyIceSignsIdentitiesAndRoundTrips(t *testing.T) {
	for _, temp := range []float64{-40, -30, -20, -10, -2, 0} {
		for _, p := range []float64{0, 1000, 5000, 10000} {
			cp, e := CpIce(temp, p)
			if mustValue(t, cp, e) <= 0 {
				t.Fatal(cp)
			}
			kt, e := KappaTIce(temp, p)
			kt = mustValue(t, kt, e)
			k, e := KappaIce(temp, p)
			if mustValue(t, k, e) <= 0 || k >= kt {
				t.Fatal(k, kt)
			}
			rho, e := RhoIce(temp, p)
			rho = mustValue(t, rho, e)
			v, e := SpecvolIce(temp, p)
			nearValue(t, mustValue(t, v, e)*rho, 1, 4*epsilon[float64]())
			c, e := SoundSpeedIce(temp, p)
			c = mustValue(t, c, e)
			c2 := 1 / (rho * k)
			nearValue(t, c*c, c2, 16*epsilon[float64]()*c2)
			same, e := PtFromTIce(temp, p, p)
			if math.Float64bits(mustValue(t, same, e)) != math.Float64bits(temp) {
				t.Fatal(temp, same)
			}
			pt, e := Pt0FromTIce(temp, p)
			pt = mustValue(t, pt, e)
			back, e := TFromPt0Ice(pt, p)
			nearValue(t, mustValue(t, back, e), temp, 2e-12)
			if p == 0 {
				nearValue(t, pt, temp, 1e-12)
			}
			gtt, e := GibbsIce(2, 0, temp, p)
			if mustValue(t, gtt, e) >= 0 {
				t.Fatal(gtt)
			}
			gpp, e := GibbsIce(0, 2, temp, p)
			if mustValue(t, gpp, e) >= 0 {
				t.Fatal(gpp)
			}
		}
	}
	rho, e := RhoIce(0.0, 0.0)
	if mustValue(t, rho, e) < 916 || rho >= 918 {
		t.Fatal(rho)
	}
}

func TestEntropyIceFloat32AgreesWithFloat64(t *testing.T) {
	for _, temp := range []float32{-40, -30, -20, -10, -2, 0} {
		for _, p := range []float32{0, 1000, 5000, 10000} {
			for n, f := range iceFunctions[float32]() {
				a, e := f(temp, p)
				a = mustValue(t, a, e)
				b, e := iceFunctions[float64]()[n](float64(temp), float64(p))
				nearValue(t, float64(a), mustValue(t, b, e), 1e-4*math.Abs(b)+1e-4)
			}
			a, e := PtFromTIce(temp, p, 2000)
			a = mustValue(t, a, e)
			b, e := PtFromTIce(float64(temp), float64(p), 2000)
			nearValue(t, float64(a), mustValue(t, b, e), 1e-4*math.Abs(b)+1e-4)
			for _, o := range [][2]uint32{{0, 0}, {1, 0}, {0, 1}, {2, 0}, {1, 1}, {0, 2}} {
				a, e := GibbsIce(o[0], o[1], temp, p)
				a = mustValue(t, a, e)
				b, e := GibbsIce(o[0], o[1], float64(temp), float64(p))
				nearValue(t, float64(a), mustValue(t, b, e), 1e-4*math.Abs(b))
			}
		}
	}
}

func iceChecks[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, f := range iceFunctions[T]() {
		_, e := f(nan, -1)
		inputError(t, e, "t")
		_, e = f(inf, -1)
		inputError(t, e, "t")
		_, e = f(0, -1)
		inputError(t, e, "p")
	}
	for _, o := range [][2]uint32{{2, 1}, {math.MaxUint32, 1}, {1, math.MaxUint32}} {
		_, e := GibbsIce(o[0], o[1], nan, T(-1))
		inputError(t, e, "order")
	}
	_, e := GibbsIce(0, 0, inf, T(-1))
	inputError(t, e, "t")
	_, e = PtFromTIce(nan, T(-1), T(-1))
	inputError(t, e, "t")
	_, e = PtFromTIce(T(0), T(-1), T(-1))
	inputError(t, e, "p")
	_, e = PtFromTIce(T(0), T(0), T(-1))
	inputError(t, e, "p_ref")
}
func TestEntropyIceChecksComeFirst(t *testing.T) { iceChecks[float32](t); iceChecks[float64](t) }
