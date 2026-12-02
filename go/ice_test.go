package teos10

import (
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
