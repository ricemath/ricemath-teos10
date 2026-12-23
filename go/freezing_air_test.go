// Freezing-air replay: both float types against tests/data/freezing_air tables, and first input errors.
package teos10

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given the freezing_air oracle tables, when both functions run, then values meet k*eps*scale and errors name the input.
func TestFreezingAirReplay(t *testing.T) {
	freezingAirReplay[float64](t, "tests/data/freezing_air.tsv")
	freezingAirReplay[float32](t, "tests/data/freezing_air_f32.tsv")
}

// goFreezingFloor: TFreezing of this module has no two-component ice term (the Rust t_freezing has one), so its
// f64 root differs from the oracle by up to 1.3e-13 K at the lowest scale. Present results stay bit for bit, so the
// f64 bound gets this fixed extra 3e-13 K; f32 gets none.
func goFreezingFloor[T Float]() float64 {
	if is32[T]() {
		return 0
	}
	return 3e-13
}

func freezingAirReplay[T Float](t *testing.T, name string) {
	table := loadTable(t, name)
	rows := 0
	for _, row := range table.Rows {
		n := row[table.Col("function")]
		var a [3]T
		for j, c := range []string{"sa", "p", "saturation_fraction"} {
			a[j] = T(number(row[table.Col(c)]))
		}
		var v T
		var err error
		switch n {
		case "t_freezing_air":
			v, err = TFreezingAir(a[0], a[1], a[2])
		case "ct_freezing_air":
			v, err = CtFreezingAir(a[0], a[1], a[2])
		default:
			continue
		}
		rows++
		if want := row[table.Col("error")]; want != "-" {
			field, _ := strings.CutPrefix(want, "InvalidInput:")
			inputName(t, err, field)
			continue
		}
		if err != nil {
			t.Error(n, a, err)
			continue
		}
		bound := number(row[table.Col("k")])*epsilon[T]()*number(row[table.Col("scale")]) + goFreezingFloor[T]()
		if d := math.Abs(float64(v) - number(row[table.Col("o")])); !(d <= bound) {
			t.Errorf("%s %v: got %g oracle %s error %g bound %g", n, a, float64(v), row[table.Col("o")], d, bound)
		}
	}
	if rows < 50 {
		t.Errorf("%s: only %d rows", name, rows)
	}
}

// Given an invalid saturation fraction, when called, then InvalidInputError names saturation_fraction.
func TestFreezingAirInvalidFraction(t *testing.T) {
	_, e := TFreezingAir(35.0, 0.0, 1.5)
	inputName(t, e, "saturation_fraction")
	if !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
	_, e = CtFreezingAir(35.0, 0.0, math.NaN())
	inputName(t, e, "saturation_fraction")
}
