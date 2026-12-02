// Freezing oracle replays check both float types, routes O/X, and first input errors.
package teos10

import (
	"errors"
	"fmt"
	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
	"strings"
	"testing"
)

func freezingFunctions[T Float]() map[string]func(T, T) (T, error) {
	return map[string]func(T, T) (T, error){
		"t_freezing": TFreezing[T], "ct_freezing": CtFreezing[T],
		"t_freezing_dsa": TFreezingDsa[T], "t_freezing_dp": TFreezingDp[T],
		"latentheat_melting": LatentheatMelting[T], "sa_freezing_from_t": SaFreezingFromT[T],
		"sa_freezing_from_ct": SaFreezingFromCt[T], "pressure_freezing_ct": PressureFreezingCt[T],
		"pot_enthalpy_ice_freezing":           PotEnthalpyIceFreezing[T],
		"melting_ice_equilibrium_sa_ct_ratio": MeltingIceEquilibriumSaCtRatio[T],
	}
}

// Given oracle tables, when all freezing APIs run, then values and error names agree.
func TestCtFreezingLatentheatMeltingReplay(t *testing.T) {
	freezingReplay[float64](t)
	freezingReplay[float32](t)
}
func freezingReplay[T Float](t *testing.T) {
	t.Helper()
	for n, f := range map[string]func(T, T) (T, error){"t_freezing": TFreezing[T], "ct_freezing": CtFreezing[T]} {
		r := replay2(t, n, f)
		if r.rows != 20 || r.errorRows != 4 {
			t.Fatalf("%s: %+v", n, r)
		}
	}
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	for i, name := range []string{"freezing2", "freezing3", "melting"} {
		table, e := fixture.Read("../tests/data/" + name + suffix + ".tsv")
		if e != nil {
			t.Fatal(e)
		}
		r, derivative := replayReport{}, 0
		for _, row := range table.Rows {
			n := row[table.Col("function")]
			var a [5]T
			for j := range a {
				if c := table.Col(fmt.Sprintf("a%d", j+1)); c >= 0 && row[c] != "-" {
					a[j] = T(number(row[c]))
				}
			}
			v, err := freezingCall(n, row, table, a, derivative)
			if n == "ct_freezing_first_derivatives" {
				derivative++
			}
			r.rows++
			want := row[table.Col("error")]
			if want != "-" {
				r.errorRows++
				var input *InvalidInputError
				ok := want == "NoValue" && errors.Is(err, ErrNoValue)
				if field, found := strings.CutPrefix(want, "InvalidInput:"); found {
					ok = errors.As(err, &input) && input.Name == field
				}
				if !ok {
					t.Errorf("%s %v: want %s got %v", n, a, want, err)
				}
			} else if err != nil {
				t.Error(n, a, err)
			} else {
				for _, failure := range checkReplayValue(table, row, v, n, &r) {
					t.Error(failure)
				}
			}
		}
		want := [][2]int{{79, 15}, {130, 30}, {94, 20}}[i]
		if r.rows != want[0] || r.errorRows != want[1] {
			t.Errorf("%s: %+v want %v", name, r, want)
		}
		t.Logf("%s%s: %+v", name, suffix, r)
	}
}
func freezingCall[T Float](n string, row []string, table *fixture.Table, a [5]T, index int) (T, error) {
	switch n {
	case "ct_freezing_first_derivatives":
		v, e := CtFreezingFirstDerivatives(a[0], a[1])
		return v[index%2], e
	case "melting_ice_sa_ct_ratio":
		return MeltingIceSaCtRatio(a[0], a[1], a[2], a[3])
	case "melting_ice_into_seawater":
		s, c, e := MeltingIceIntoSeawater(a[0], a[1], a[2], a[3], a[4])
		if row[table.Col("variant")] == "sa" {
			return s, e
		}
		return c, e
	default:
		return freezingFunctions[T]()[n](a[0], a[1])
	}
}
