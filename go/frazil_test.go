// Frazil oracle rows and the warm-mixture check follow tests/geostrophy.rs.
package teos10

import (
	"math"
	"testing"
)

// Given bulk salt and enthalpy, when the mixture is solved, then the oracle final state returns.
func TestFrazilPropertiesMatchOracle(t *testing.T) {
	_, table := geoOracle(t)
	for _, name := range []string{"frazil_properties", "frazil_properties_potential"} {
		rows := table[name]
		if len(rows) == 0 {
			t.Fatalf("no rows for %s", name)
		}
		for _, row := range rows {
			sa, ct, w, err := frazilSolve(name, row[0], row[1], row[2])
			if err != nil {
				t.Fatal(err)
			}
			geoNear(t, sa, row[3], 1e-9)
			geoNear(t, ct, row[4], 1e-9)
			geoNear(t, w, row[5], 1e-8)
		}
	}
}

// Given a state with ice, when adiabatic rates are computed, then they match the oracle.
func TestFrazilRatiosMatchOracle(t *testing.T) {
	_, table := geoOracle(t)
	rows := table["frazil_ratios_adiabatic"]
	if len(rows) == 0 {
		t.Fatal("no ratio rows")
	}
	for _, row := range rows {
		ratio, dsa, dct, err := FrazilRatiosAdiabatic[float64](row[0], row[1], row[2])
		if err != nil {
			t.Fatal(err)
		}
		geoNear(t, ratio, row[3], 1e-8)
		geoNear(t, dsa, row[4], 1e-8)
		geoNear(t, dct, row[5], 1e-8)
		_, _, _, err = FrazilRatiosAdiabatic[float32](float32(row[0]), float32(row[1]), float32(row[2]))
		if err != nil {
			t.Fatal(err)
		}
	}
}

// Given warm water, when the mixture is solved, then there is no ice and float32 follows float64.
func TestWarmFrazilMixtureHasNoIce(t *testing.T) {
	sa, ct, w, err := FrazilProperties[float64](35, 40_000, 0)
	if err != nil || math.Abs(sa-35) >= 1e-12 || ct <= 9 || math.Abs(w) >= 1e-15 {
		t.Fatalf("warm properties (%v, %v, %v) err %v", sa, ct, w, err)
	}
	_, ct, w, err = FrazilPropertiesPotential[float64](35, 10*Cp0, 0)
	if err != nil || math.Abs(ct-10) >= 1e-6 || math.Abs(w) >= 1e-15 {
		t.Fatalf("warm potential (%v, %v) err %v", ct, w, err)
	}
	_, _, w32, err := FrazilProperties[float32](35, -20_000, 100)
	_, _, w64, err64 := FrazilProperties[float64](35, -20_000, 100)
	if err != nil || err64 != nil || math.Abs(float64(w32)-w64) >= 1e-4 {
		t.Fatalf("f32 %v (%v) f64 %v (%v)", w32, err, w64, err64)
	}
	_, _, _, err = FrazilProperties[float64](0, 0, 0)
	geoInvalid(t, err, "sa_bulk", "")
	_, _, _, err = FrazilProperties[float64](35, math.NaN(), 0)
	geoInvalid(t, err, "h_bulk", "")
	_, _, _, err = FrazilPropertiesPotential[float64](35, math.NaN(), 0)
	geoInvalid(t, err, "h_pot_bulk", "")
	_, _, _, err = FrazilRatiosAdiabatic[float64](35, 0, 1)
	geoInvalid(t, err, "w_ih", "must be at least 0 and below 1")
	_, _, _, err = FrazilRatiosAdiabatic[float64](35, 0, math.NaN())
	geoInvalid(t, err, "w_ih", "")
}

func frazilSolve(name string, sa, h, p float64) (float64, float64, float64, error) {
	if name == "frazil_properties_potential" {
		return FrazilPropertiesPotential[float64](sa, h, p)
	}
	return FrazilProperties[float64](sa, h, p)
}
