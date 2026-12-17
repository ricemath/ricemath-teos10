package teos10

import "testing"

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
