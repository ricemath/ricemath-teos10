package teos10

import (
	"errors"
	"math"
	"testing"
)

func energyFunctions[T Float]() map[string]func(T, T, T) (T, error) {
	return map[string]func(T, T, T) (T, error){"entropy_t": EntropyT[T], "enthalpy_t": EnthalpyT[T], "internal_energy_t": InternalEnergyT[T], "cp_t": CpT[T]}
}

func energyReplay[T Float](t *testing.T) {
	t.Helper()
	for n, f := range energyFunctions[T]() {
		r := replay3(t, n, f)
		if r.rows != 130 || r.errorRows != 6 {
			t.Fatalf("%s: %+v", n, r)
		}
	}
}
func TestEntropyIceEnergyReplay(t *testing.T) { energyReplay[float64](t); energyReplay[float32](t) }
func mustValue[T Float](t *testing.T, v T, e error) T {
	t.Helper()
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func nearValue(t *testing.T, a, b, tol float64) {
	t.Helper()
	if !(math.Abs(a-b) <= tol) {
		t.Fatalf("got %.17g want %.17g tolerance %g", a, b, tol)
	}
}

func inputError(t *testing.T, e error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(e, &invalid) || invalid.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, e)
	}
}

func TestEntropyTHeatCapacityAndPressureWork(t *testing.T) {
	for _, sa := range []float64{0, 35, 42} {
		for _, p := range []float64{0, 6000} {
			previous := math.Inf(-1)
			for step := 0; step <= 7; step++ {
				temp := -2 + float64(step)*6
				cp, e := CpT(sa, temp, p)
				if e != nil || cp <= 0 {
					t.Fatalf("cp=%g %v", cp, e)
				}
				eta, e := EntropyT(sa, temp, p)
				if e != nil || eta <= previous {
					t.Fatalf("entropy=%g %v", eta, e)
				}
				previous = eta
			}
		}
	}
	for _, s := range [][3]float64{{0, 0, 0}, {Sso, 0, 0}, {35, 10, 1000}, {42, 40, 6000}, {10, -2, 2000}, {20, 25, 8000}} {
		h, e := EnthalpyT(s[0], s[1], s[2])
		h = mustValue(t, h, e)
		u, e := InternalEnergyT(s[0], s[1], s[2])
		u = mustValue(t, u, e)
		v, e := SpecvolT(s[0], s[1], s[2])
		v = mustValue(t, v, e)
		work := (P0 + DbarToPa*s[2]) * v
		nearValue(t, h-u, work, 1e-12*math.Abs(work))
	}
	eta, e := EntropyT(Sso, 0, 0)
	nearValue(t, mustValue(t, eta, e), 0, 1e-5)
	h, e := EnthalpyT(Sso, 0, 0)
	nearValue(t, mustValue(t, h, e), 0, 1e-3)
}

func TestEntropyTFloat32AndChecksComeFirst(t *testing.T) {
	for n, f := range energyFunctions[float32]() {
		for _, sa := range []float32{0, 35, 42} {
			for _, temp := range []float32{4, 20, 40} {
				for _, p := range []float32{0, 4000} {
					a, e := f(sa, temp, p)
					a = mustValue(t, a, e)
					b, e := energyFunctions[float64]()[n](float64(sa), float64(temp), float64(p))
					nearValue(t, float64(a), mustValue(t, b, e), 1e-4*math.Abs(b))
				}
			}
		}
	}
	for _, f := range energyFunctions[float64]() {
		for _, s := range []struct {
			a, b, c float64
			name    string
		}{{-1, math.NaN(), -1, "sa"}, {35, math.Inf(1), -1, "t"}, {35, 10, -1, "p"}} {
			_, e := f(s.a, s.b, s.c)
			inputError(t, e, s.name)
		}
	}
}
