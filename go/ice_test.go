package teos10

import (
	"errors"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

func iceReplay[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func(T, T) (T, error){
		"rho_ice": RhoIce[T], "entropy_ice": EntropyIce[T], "enthalpy_ice": EnthalpyIce[T],
		"internal_energy_ice": InternalEnergyIce[T], "cp_ice": CpIce[T], "specvol_ice": SpecvolIce[T],
		"alpha_wrt_t_ice": AlphaWrtTIce[T], "kappa_t_ice": KappaTIce[T], "pt0_from_t_ice": Pt0FromTIce[T],
		"kappa_ice": KappaIce[T], "sound_speed_ice": SoundSpeedIce[T], "adiabatic_lapse_rate_ice": AdiabaticLapseRateIce[T],
		"pressure_coefficient_ice": PressureCoefficientIce[T], "helmholtz_energy_ice": HelmholtzEnergyIce[T],
		"chem_potential_water_ice": ChemPotentialWaterIce[T], "t_from_pt0_ice": TFromPt0Ice[T],
	}
	r := replayIce(t, "gibbs_ice", GibbsIce[T])
	s := replay2(t, "rho_ice", RhoIce[T])
	if r.rows != 102 || r.errorRows != 6 || s.rows != 20 || s.errorRows != 4 {
		t.Fatal(r, s)
	}
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	for base, wantRows := range map[string]int{"ice_props": 232, "ice_props2": 259} {
		table, e := fixture.Read("../tests/data/" + base + suffix)
		if e != nil {
			t.Fatal(e)
		}
		report := replayReport{}
		for _, row := range table.Rows {
			n := row[table.Col("function")]
			temp, p := T(number(row[table.Col("a1")])), T(number(row[table.Col("a2")]))
			var v T
			var err error
			if n == "pt_from_t_ice" {
				v, err = PtFromTIce(temp, p, T(number(row[table.Col("a3")])))
			} else {
				v, err = functions[n](temp, p)
			}
			if want := row[table.Col("error")]; want != "-" {
				var invalid *InvalidInputError
				if !errors.As(err, &invalid) || invalid.Name != strings.TrimPrefix(want, "InvalidInput:") {
					t.Fatalf("want %s, got %v", want, err)
				}
				report.errorRows++
			} else {
				if err != nil {
					t.Fatal(err)
				}
				for _, failure := range checkReplayValue(table, row, v, n, &report) {
					t.Error(failure)
				}
			}
			report.rows++
		}
		if report.rows != wantRows {
			t.Fatal(report)
		}
		t.Logf("%s%s: %+v", base, suffix, report)
	}
}
func TestEntropyIceReplay(t *testing.T) { iceReplay[float64](t); iceReplay[float32](t) }
