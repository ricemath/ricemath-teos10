// CT property tests replay the independent oracles and check thermodynamic identities.
package teos10

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

func ctFunctions[T Float]() map[string]func(T, T, T) (T, error) {
	return map[string]func(T, T, T) (T, error){
		"rho": Rho[T], "specvol": Specvol[T], "alpha": Alpha[T], "beta": Beta[T], "sound_speed": SoundSpeed[T],
		"sigma0":   func(s, c, _ T) (T, error) { return Sigma0(s, c) },
		"sigma1":   func(s, c, _ T) (T, error) { return Sigma1(s, c) },
		"sigma2":   func(s, c, _ T) (T, error) { return Sigma2(s, c) },
		"sigma3":   func(s, c, _ T) (T, error) { return Sigma3(s, c) },
		"sigma4":   func(s, c, _ T) (T, error) { return Sigma4(s, c) },
		"enthalpy": Enthalpy[T], "internal_energy": InternalEnergy[T], "kappa": Kappa[T], "alpha_on_beta": AlphaOnBeta[T],
		"specvol_anom_standard": SpecvolAnomStandard[T], "dynamic_enthalpy": DynamicEnthalpy[T], "sa_from_rho": SaFromRho[T],
		"ct_maxdensity": func(s, p, _ T) (T, error) { return CtMaxdensity(s, p) },
	}
}

// Given oracle tables, when all 18 functions run for both types, then values and errors agree.
func TestAlphaBetaCtMaxdensityEnthalpyReplay(t *testing.T) {
	ctReplay[float64](t)
	ctReplay[float32](t)
}

func ctReplay[T Float](t *testing.T) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	funcs := ctFunctions[T]()
	for part, path := range []string{"../tests/fixtures/values%s.tsv", "../tests/data/ct_props2%s.tsv", "../tests/data/ct_props3%s.tsv"} {
		path = fmt.Sprintf(path, suffix)
		table, e := fixture.Read(path)
		if e != nil {
			t.Fatal(e)
		}
		counts := []map[string][2]int{
			{"rho": {70, 6}, "specvol": {70, 6}, "alpha": {70, 6}, "beta": {55, 7}, "sound_speed": {70, 6}, "sigma0": {20, 4}},
			{"sigma1": {20, 4}, "sigma2": {20, 4}, "sigma3": {20, 4}, "sigma4": {20, 4}, "enthalpy": {28, 6}, "internal_energy": {28, 6}, "kappa": {28, 6}, "alpha_on_beta": {31, 7}},
			{"specvol_anom_standard": {44, 8}, "dynamic_enthalpy": {44, 8}, "sa_from_rho": {45, 9}, "ct_maxdensity": {15, 10}},
		}[part]
		reports := map[string]*replayReport{}
		for _, row := range table.Rows {
			n := row[table.Col("function")]
			if _, ok := counts[n]; !ok {
				continue
			}
			if reports[n] == nil {
				reports[n] = &replayReport{}
			}
			r := reports[n]
			r.rows++
			var a [3]T
			for j := range a {
				if s := row[table.Col(fmt.Sprintf("a%d", j+1))]; s != "-" {
					a[j] = T(number(s))
				}
			}
			v, err := funcs[n](a[0], a[1], a[2])
			at := fmt.Sprintf("%s %s %v", path, n, a)
			if expected := row[table.Col("error")]; expected != "-" {
				r.errorRows++
				var input *InvalidInputError
				good := expected == "NoValue" && errors.Is(err, ErrNoValue)
				if name, found := strings.CutPrefix(expected, "InvalidInput:"); found {
					good = errors.As(err, &input) && input.Name == name
				}
				if !good {
					t.Errorf("%s: expected %s got %v", at, expected, err)
				}
			} else if err != nil {
				t.Errorf("%s: %v", at, err)
			} else {
				for _, failure := range checkReplayValue(table, row, v, at, r) {
					t.Error(failure)
				}
			}
		}
		for n, want := range counts {
			r := reports[n]
			if r == nil || r.rows != want[0] || r.errorRows != want[1] {
				t.Errorf("%s %s coverage: %+v want %v", path, n, r, want)
			}
			t.Logf("%s %s: %+v", path, n, r)
		}
	}
}

// Given parcel densities, when salinity is inverted, then the original salinity returns.
func TestSaFromRhoDensityRoundTrip(t *testing.T) {
	for _, s := range []float64{0, 1e-6, 10, Sso, 40} {
		for _, c := range []float64{-1, 5, 20} {
			for _, p := range []float64{0, 1000, 4000} {
				rho := must(Rho(s, c, p))
				got := must(SaFromRho(rho, c, p))
				if !(math.Abs(got-s) <= 1e-9) {
					t.Fatalf("%v %v %v: got %v", s, c, p, got)
				}
			}
		}
	}
}

// Given invalid arguments, when properties run, then errors.As exposes the first Rust input name.
func TestRhoAlphaOnBetaChecksComeFirst(t *testing.T) {
	nan := math.NaN()
	for _, a := range []struct {
		n       string
		s, c, p float64
		want    string
	}{
		{"beta", 0, 1, 0, "sa"},
		{"rho", 35, nan, 0, "ct"},
		{"sound_speed", 35, 1, -1, "p"},
		{"beta", 0, nan, -1, "sa"},
		{"sigma0", -1, nan, 0, "sa"},
		{"enthalpy", -1, nan, -1, "sa"},
		{"internal_energy", 35, nan, -1, "ct"},
		{"kappa", 35, 1, math.Inf(1), "p"},
		{"sigma4", -1, nan, 0, "sa"},
		{"alpha_on_beta", 0, 10, 0, "sa"},
		{"alpha_on_beta", 0, nan, -1, "ct"},
		{"sa_from_rho", 0, 5, 0, "rho"},
		{"sa_from_rho", -1, nan, -1, "rho"},
		{"ct_maxdensity", -1, nan, 0, "sa"},
	} {
		_, e := ctFunctions[float64]()[a.n](a.s, a.c, a.p)
		var input *InvalidInputError
		if !errors.As(e, &input) || input.Name != a.want {
			t.Fatalf("%s: %v want %s", a.n, e, a.want)
		}
	}
}
