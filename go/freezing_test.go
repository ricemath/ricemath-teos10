// Freezing tests replay independent oracles and port the Rust thermodynamic properties.
package teos10

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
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

// Given all oracle tables, when the thirteen APIs run for both types, then O, X and errors agree.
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
		path := fmt.Sprintf("../tests/data/%s%s.tsv", name, suffix)
		table, e := fixture.Read(path)
		if e != nil {
			t.Fatal(e)
		}
		r := replayReport{}
		derivative := 0
		seen := map[string]int{}
		for _, row := range table.Rows {
			n := row[table.Col("function")]
			var a [5]T
			for j := range a {
				if col := table.Col(fmt.Sprintf("a%d", j+1)); col >= 0 && row[col] != "-" {
					a[j] = T(number(row[col]))
				}
			}
			v, err := freezingCall(n, row, table, a, derivative)
			if n == "ct_freezing_first_derivatives" {
				derivative++
			}
			r.rows++
			at := fmt.Sprintf("%s %s %v", path, n, a)
			freezingReplayRow(t, table, row, v, err, at, &r, seen, n)
		}
		want := [][2]int{{79, 15}, {130, 30}, {94, 20}}[i]
		if r.rows != want[0] || r.errorRows != want[1] {
			t.Errorf("%s: %+v want %v", path, r, want)
		}
		expected := []map[string]int{
			{"t_freezing_dsa": 16, "t_freezing_dp": 16, "latentheat_melting": 16, "sa_freezing_from_t": 16},
			{"ct_freezing_first_derivatives": 40, "pot_enthalpy_ice_freezing": 20, "sa_freezing_from_ct": 20, "pressure_freezing_ct": 20},
			{"melting_ice_sa_ct_ratio": 17, "melting_ice_equilibrium_sa_ct_ratio": 16, "melting_ice_into_seawater": 41},
		}[i]
		for n, count := range expected {
			if seen[n] != count {
				t.Errorf("%s %s: %d successful rows want %d", path, n, seen[n], count)
			}
		}
		t.Logf("%s: %+v", path, r)
	}
}

func freezingReplayRow[T Float](t *testing.T, table *fixture.Table, row []string, v T, err error, at string, r *replayReport, seen map[string]int, n string) {
	t.Helper()
	if want := row[table.Col("error")]; want != "-" {
		r.errorRows++
		var input *InvalidInputError
		ok := want == "NoValue" && errors.Is(err, ErrNoValue)
		if field, found := strings.CutPrefix(want, "InvalidInput:"); found {
			ok = errors.As(err, &input) && input.Name == field
		}
		if !ok {
			t.Errorf("%s: want %s got %v", at, want, err)
		}
	} else if err != nil {
		t.Errorf("%s: %v", at, err)
	} else {
		seen[n]++
		for _, failure := range checkReplayValue(table, row, v, at, r) {
			t.Error(failure)
		}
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

// Given seawater states, when freezing is solved, then temperature falls and chemical potentials agree.
func TestTFreezingEquilibrium(t *testing.T) {
	last := must(TFreezing(0., 0.))
	for _, s := range []float64{10, 20, 35, 42} {
		v := must(TFreezing(s, 0))
		if v >= last {
			t.Fatal(s, v, last)
		}
		last = v
	}
	last = must(TFreezing(35., 0.))
	for _, p := range []float64{2000, 6000, 10000} {
		v := must(TFreezing(35, p))
		if v >= last {
			t.Fatal(p, v, last)
		}
		last = v
	}
	for _, s := range []float64{0, 1e-6, 10, 35, 42} {
		for _, p := range []float64{0, 2000, 6000, 10000} {
			v := must(TFreezing(s, p))
			water := must(Gibbs(0, 0, 0, s, v, p))
			if s > 0 {
				water -= s * must(Gibbs(1, 0, 0, s, v, p))
			}
			ice := must(GibbsIce(0, 0, v, p))
			if !(math.Abs(water-ice) < 1e-9*math.Abs(ice)+1) {
				t.Fatal(s, p, water, ice)
			}
		}
	}
	v := must(TFreezing(0., 0.))
	if !(v > 0.002 && v < 0.003) {
		t.Fatal(v)
	}
}

// Given freezing states, when CT is composed, then results are bit-identical and float32 agrees with float64.
func TestCtFreezingComposition(t *testing.T) {
	for _, s := range []float32{0, 10, 20, 35, 42} {
		for _, p := range []float32{0, 2000, 6000, 10000} {
			v := must(TFreezing(s, p))
			c := must(CtFreezing(s, p))
			if math.Float32bits(c) != math.Float32bits(must(CtFromT(s, v, p))) {
				t.Fatal(s, p)
			}
			v64 := must(TFreezing(float64(s), float64(p)))
			c64 := must(CtFreezing(float64(s), float64(p)))
			if math.Float64bits(c64) != math.Float64bits(must(CtFromT(float64(s), v64, float64(p)))) {
				t.Fatal(s, p)
			}
			if math.Abs(float64(v)-v64) > 1e-4 || math.Abs(float64(c)-c64) > 1e-4 {
				t.Fatal(s, p, v, v64, c, c64)
			}
		}
	}
}

// Given positive salinities, when derivatives and inverse run, then differences and original salinity agree.
func TestTFreezingDerivativesAndInverse(t *testing.T) {
	for _, s := range []float64{1, 10, Sso, 42} {
		for _, p := range []float64{0, 1000, 5000, 10000} {
			ds, dp := must(TFreezingDsa(s, p)), must(TFreezingDp(s, p))
			h := 1e-4 * s
			fd := (must(TFreezing(s+h, p)) - must(TFreezing(s-h, p))) / (2 * h)
			if !(ds < 0 && dp < 0 && math.Abs(ds-fd) <= 1e-6*math.Abs(ds)) {
				t.Fatal(s, p, ds, fd)
			}
			h = 10
			fd = (must(TFreezing(s, p+h)) - must(TFreezing(s, math.Max(p-h, 0)))) / (2 * h)
			if p == 0 {
				fd = (-3*must(TFreezing(s, 0)) + 4*must(TFreezing(s, h)) - must(TFreezing(s, 2*h))) / (2 * h)
			}
			if math.Abs(dp-fd/1e4) > 1e-5*math.Abs(dp) {
				t.Fatal(s, p, dp, fd)
			}
			back := must(SaFreezingFromT(must(TFreezing(s, p)), p))
			if math.Abs(back-s) > 1e-9*s {
				t.Fatal(s, p, back)
			}
		}
	}
	heat := must(LatentheatMelting(Sso, 0.))
	if !(heat > 3.2e5 && heat < 3.4e5) {
		t.Fatal(heat)
	}
}

// Given freezing CT, when inverted and differentiated, then salinity, pressure and finite differences agree.
func TestCtFreezingFirstDerivativesPressureFreezingCtRoundTrips(t *testing.T) {
	for _, s := range []float64{0, 5, 20, Sso, 40} {
		for _, p := range []float64{0, 500, 2000, 5000} {
			c := must(CtFreezing(s, p))
			back := must(SaFreezingFromCt(c, p))
			if math.Abs(back-s) > 1e-8*math.Max(s, 1) {
				t.Fatal(s, p, back)
			}
			back = must(PressureFreezingCt(s, c))
			if math.Abs(back-p) > 1e-8*math.Max(p, 1) {
				t.Fatal(s, p, back)
			}
			d, e := CtFreezingFirstDerivatives(s, p)
			if e != nil {
				t.Fatal(e)
			}
			h := 1e-3
			fd := (must(CtFreezing(s+h, p)) - must(CtFreezing(math.Max(s-h, 0), p))) / (2 * h)
			if s == 0 {
				h = 1e-5
				fd = (must(CtFreezing(h, p)) - c) / h
			}
			if !(d[0] < 0 && d[1] < 0 && math.Abs(d[0]-fd) < 1e-3*math.Abs(d[0])) {
				t.Fatal(s, p, d, fd)
			}
			fd = (must(CtFreezing(s, p+1)) - must(CtFreezing(s, math.Max(p-1, 0)))) / 2e4
			if p == 0 {
				fd = (must(CtFreezing(s, 1)) - c) / 1e4
			}
			if math.Abs(d[1]-fd) >= 1e-4*math.Abs(d[1]) {
				t.Fatal(s, p, d, fd)
			}
		}
	}
	freezingBoundaries[float64](t)
	freezingBoundaries[float32](t)
}

func freezingBoundaries[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []T{0, 5, 20, T(Sso), 40} {
		cases := []struct {
			limit   T
			inverse func(T) (T, error)
		}{
			{must(CtFreezing(T(0), v)), func(c T) (T, error) { return SaFreezingFromCt(c, v) }},
			{must(CtFreezing(v, T(0))), func(c T) (T, error) { return PressureFreezingCt(v, c) }},
		}
		for _, tc := range cases {
			rounding := T(epsilon[T]()) * fmax(abs(tc.limit), T(1))
			for _, c := range []T{tc.limit - rounding, tc.limit, tc.limit + rounding} {
				if back := must(tc.inverse(c)); back != 0 {
					t.Fatal(v, c, back)
				}
			}
			if _, e := tc.inverse(tc.limit + T(.1)); !errors.Is(e, ErrNoValue) {
				t.Fatal(e)
			}
		}
	}
}

// Given ice mass fractions, when mixed, then zero ice preserves state and enthalpy is conserved.
func TestMeltingIceIntoSeawaterConservation(t *testing.T) {
	for _, a := range [][5]float64{{35, 5, 0, 0, -10}, {10, -1, 2000, 0, -10}, {40, 20, 4000, 0, -10}, {35, 5, 0, .05, -10}, {20, 12, 3000, .1, -3}} {
		s, c, e := MeltingIceIntoSeawater(a[0], a[1], a[2], a[3], a[4])
		if e != nil {
			t.Fatal(e)
		}
		if math.Abs(s-(1-a[3])*a[0]) > 1e-13*a[0] {
			t.Fatal(a, s)
		}
		if a[3] == 0 {
			if math.Abs(c-a[1]) > 1e-9 {
				t.Fatal(a, c)
			}
		} else {
			want := (1-a[3])*must(Enthalpy(a[0], a[1], a[2])) + a[3]*must(EnthalpyIce(a[4], a[2]))
			if math.Abs(must(Enthalpy(s, c, a[2]))-want) > 1e-6 || c >= a[1] {
				t.Fatal(a, c, want)
			}
		}
	}
}

// Given a small melt, when its ratio is computed, then differential and equilibrium forms agree.
func TestMeltingIceSaCtRatioEquilibrium(t *testing.T) {
	s, c, e := MeltingIceIntoSeawater(35., 3., 500., 1e-6, -8.)
	if e != nil {
		t.Fatal(e)
	}
	r := must(MeltingIceSaCtRatio(35., 3., 500., -8.))
	if !(r > 0 && math.Abs((s-35)/(c-3)-r) <= 1e-4*r) {
		t.Fatal(r, s, c)
	}
	eq := must(MeltingIceEquilibriumSaCtRatio(35., 500.))
	direct := must(MeltingIceSaCtRatio(35., must(CtFreezing(35., 500.)), 500., must(TFreezing(35., 500.))))
	if eq != direct {
		t.Fatal(eq, direct)
	}
	s, c, e = MeltingIceIntoSeawater(35., 5., 1000., .05, -10.)
	if e != nil {
		t.Fatal(e)
	}
	s32, c32, e := MeltingIceIntoSeawater(float32(35), 5, 1000, .05, -10)
	if e != nil {
		t.Fatal(e)
	}
	if math.Abs(float64(s32)-s) >= 1e-4 || math.Abs(float64(c32)-c) >= 1e-3 {
		t.Fatal(s, c, s32, c32)
	}
	r64 := must(MeltingIceEquilibriumSaCtRatio(35., 1000.))
	r32 := must(MeltingIceEquilibriumSaCtRatio(float32(35), 1000))
	if math.Abs(float64(r32)-r64) >= 1e-3*r64 {
		t.Fatal(r32, r64)
	}
}

// Given invalid arguments, when checked, then errors.As reports the first Rust argument name.
func TestTFreezingChecksComeFirst(t *testing.T) {
	freezingChecks[float64](t)
	freezingChecks[float32](t)
}

func freezingChecks[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	for _, f := range []func(T, T) (T, error){TFreezing[T], CtFreezing[T], TFreezingDp[T], LatentheatMelting[T], PotEnthalpyIceFreezing[T]} {
		for _, bad := range []T{-1, nan, T(math.Inf(1))} {
			for _, tc := range []struct {
				a, b T
				name string
			}{{bad, nan, "sa"}, {35, bad, "p"}} {
				_, e := f(tc.a, tc.b)
				freezingInput(t, e, tc.name)
			}
		}
	}
	_, e := TFreezingDsa(T(0), nan)
	freezingInput(t, e, "sa")
	_, e = SaFreezingFromT(nan, T(-1))
	freezingInput(t, e, "t")
	_, e = SaFreezingFromT(T(1), T(0))
	if !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
}

func freezingInput(t *testing.T, e error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(e, &input) || input.Name != name {
		t.Fatalf("got %v want InvalidInput:%s", e, name)
	}
}
