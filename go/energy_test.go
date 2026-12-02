package teos10

import (
	"testing"
)

func energyReplay[T Float](t *testing.T) {
	t.Helper()
	for n, f := range map[string]func(T, T, T) (T, error){"entropy_t": EntropyT[T], "enthalpy_t": EnthalpyT[T], "internal_energy_t": InternalEnergyT[T], "cp_t": CpT[T]} {
		r := replay3(t, n, f)
		if r.rows != 130 || r.errorRows != 6 {
			t.Fatalf("%s: %+v", n, r)
		}
	}
}
func TestEntropyIceEnergyReplay(t *testing.T) { energyReplay[float64](t); energyReplay[float32](t) }
