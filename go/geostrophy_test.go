// Geostrophy and frazil oracle rows and input checks follow tests/geostrophy.rs.
package teos10

import (
	"math"
	"strings"
	"testing"
)

// Given the oracle profile, when height and Montgomery are integrated, then both match mpmath.
func TestGeoStrfProfileMatchesOracle(t *testing.T) {
	rows, pRef := geoTable(t)
	data := rows["geo_strf_dyn_height_trapz"]
	sa, ct, p := geoCol[float64](data, 0), geoCol[float64](data, 1), geoCol[float64](data, 2)
	height, mont := make([]float64, len(sa)), make([]float64, len(sa))
	geoMust(t, GeoStrfDynHeightTrapz(sa, ct, p, pRef, height))
	geoMust(t, GeoStrfMontgomeryTrapz(sa, ct, p, pRef, mont))
	for i, row := range data {
		near(t, height[i], row[3], 1e-9)
		near(t, mont[i], row[4], 1e-9)
	}
	for _, ref := range []int{0, len(p) - 1} {
		out := make([]float64, len(sa))
		geoMust(t, GeoStrfDynHeightTrapz(sa, ct, p, p[ref], out))
		if math.Abs(out[ref]) > 1e-8 {
			t.Fatalf("level %d height %e", ref, out[ref])
		}
	}
	s32, c32, p32 := geoCol[float32](data, 0), geoCol[float32](data, 1), geoCol[float32](data, 2)
	o32 := make([]float32, len(s32))
	geoMust(t, GeoStrfDynHeightTrapz(s32, c32, p32, float32(pRef), o32))
	geoMust(t, GeoStrfMontgomeryTrapz(s32, c32, p32, float32(pRef), o32))
	for _, v := range o32 {
		if !isFinite(v) {
			t.Fatal(v)
		}
	}
}

// Given bad profiles, when integrated, then the named argument is rejected.
func TestGeoStrfRejectsBadInput(t *testing.T) {
	out, ct, p := []float64{0, 0}, []float64{5, 5}, []float64{0, 10}
	inputName(t, GeoStrfDynHeightTrapz([]float64{35}, ct, p, 0, out), "sa")
	inputName(t, GeoStrfDynHeightTrapz([]float64{35, 35}, []float64{5}, p, 0, out), "ct")
	inputName(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, []float64{10, 10}, 10, out), "p")
	inputName(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, p, 11, out), "p_ref")
	inputName(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, p, -1, out), "p_ref")
	inputName(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, p, 0, []float64{0}), "out")
	inputName(t, GeoStrfDynHeightTrapz([]float64{-1, 35}, ct, p, 0, out), "sa")
}

// Given latitudes from the oracle, when f and velocity are computed, then they match mpmath.
func TestCoriolisAndGeostrophicVelocityMatchOracle(t *testing.T) {
	rows, _ := geoTable(t)
	for _, row := range rows["coriolis"] {
		near(t, must(Coriolis[float64](row[0])), row[1], 1e-14)
		near(t, must(GeostrophicVelocity[float64](1, 3, 5e4, row[0])), 2/(row[1]*5e4), 1e-14)
		near(t, float64(must(Coriolis[float32](float32(row[0])))), row[1], 1e-6)
	}
	_, err := Coriolis[float64](91)
	inputName(t, err, "lat")
	_, err = GeostrophicVelocity[float64](0, 1, 1, 0)
	inputName(t, err, "lat")
	_, err = GeostrophicVelocity[float64](0, 1, 0, 10)
	inputName(t, err, "distance")
	_, err = GeostrophicVelocity[float64](math.NaN(), 1, 1, 10)
	inputName(t, err, "strf_a")
}

// Given bulk salt and enthalpy, when the mixture is solved, then the oracle final state returns.
func TestFrazilPropertiesMatchOracle(t *testing.T) {
	table, _ := geoTable(t)
	for name, solve := range map[string]func(a, b, c float64) (float64, float64, float64, error){
		"frazil_properties":           FrazilProperties[float64],
		"frazil_properties_potential": FrazilPropertiesPotential[float64],
	} {
		if len(table[name]) == 0 {
			t.Fatalf("no rows for %s", name)
		}
		for _, row := range table[name] {
			sa, ct, w, err := solve(row[0], row[1], row[2])
			geoMust(t, err)
			near(t, sa, row[3], 1e-9)
			near(t, ct, row[4], 1e-9)
			near(t, w, row[5], 1e-8)
		}
	}
}

// Given a state with ice, when adiabatic rates are computed, then they match the oracle.
func TestFrazilRatiosMatchOracle(t *testing.T) {
	table, _ := geoTable(t)
	if len(table["frazil_ratios_adiabatic"]) == 0 {
		t.Fatal("no ratio rows")
	}
	for _, row := range table["frazil_ratios_adiabatic"] {
		ratio, dsa, dct, err := FrazilRatiosAdiabatic[float64](row[0], row[1], row[2])
		geoMust(t, err)
		near(t, ratio, row[3], 1e-8)
		near(t, dsa, row[4], 1e-8)
		near(t, dct, row[5], 1e-8)
		_, _, _, err = FrazilRatiosAdiabatic[float32](float32(row[0]), float32(row[1]), float32(row[2]))
		geoMust(t, err)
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
	inputName(t, err, "sa_bulk")
	_, _, _, err = FrazilProperties[float64](35, math.NaN(), 0)
	inputName(t, err, "h_bulk")
	_, _, _, err = FrazilPropertiesPotential[float64](35, math.NaN(), 0)
	inputName(t, err, "h_pot_bulk")
	_, _, _, err = FrazilRatiosAdiabatic[float64](35, 0, 1)
	inputName(t, err, "w_ih")
	_, _, _, err = FrazilRatiosAdiabatic[float64](35, 0, math.NaN())
	inputName(t, err, "w_ih")
}

// geoTable reads the oracle rows by name, and the reference pressure.
func geoTable(t *testing.T) (map[string][][]float64, float64) {
	t.Helper()
	rows, pRef := map[string][][]float64{}, math.NaN()
	for line := range strings.SplitSeq(string(repoFile(t, "tests/data/geo_frazil.tsv")), "\n") {
		if _, rest, ok := strings.Cut(line, "p_ref "); ok {
			pRef = number(strings.TrimSpace(rest))
			continue
		}
		name, rest, ok := strings.Cut(line, "\t")
		if !ok {
			continue
		}
		var row []float64
		for field := range strings.SplitSeq(rest, "\t") {
			row = append(row, number(strings.TrimSpace(field)))
		}
		rows[name] = append(rows[name], row)
	}
	if math.IsNaN(pRef) || len(rows["geo_strf_dyn_height_trapz"]) < 2 || len(rows["coriolis"]) == 0 {
		t.Fatal("oracle rows missing")
	}
	return rows, pRef
}

func geoCol[T Float](rows [][]float64, col int) []T {
	out := make([]T, len(rows))
	for i := range rows {
		out[i] = T(rows[i][col])
	}
	return out
}

func geoMust(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}
