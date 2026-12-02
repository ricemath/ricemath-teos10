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

func ctReplay[T Float](t *testing.T) {
	t.Helper()
	funcs := ctFunctions[T]()
	total := 0
	for _, n := range []string{"rho", "specvol", "alpha", "beta", "sound_speed", "sigma0"} {
		f := funcs[n]
		r := replay(t, n, func(_ string, a []T) (T, error) {
			var p T
			if len(a) > 2 {
				p = a[2]
			}
			return f(a[0], a[1], p)
		})
		want, errs := 70, 6
		if n == "beta" {
			want, errs = 55, 7
		}
		if n == "sigma0" {
			want, errs = 20, 4
		}
		if r.rows != want || r.errorRows != errs {
			t.Fatalf("%s: %+v", n, r)
		}
		total += r.rows
	}
	if total != 355 {
		t.Fatalf("base rows: %d", total)
	}
	ctReplayExtra[T](t, 2, 195)
	ctReplayExtra[T](t, 3, 148)
}

func ctReplayExtra[T Float](t *testing.T, part, want int) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	path := fmt.Sprintf("../tests/data/ct_props%d%s.tsv", part, suffix)
	table, e := fixture.Read(path)
	if e != nil {
		t.Fatal(e)
	}
	reports := map[string]*replayReport{}
	for _, row := range table.Rows {
		n := row[table.Col("function")]
		r := reports[n]
		if r == nil {
			r = &replayReport{}
			reports[n] = r
		}
		ctReplayRow[T](t, table, row, path, r)
	}
	if len(table.Rows) != want {
		t.Errorf("%s rows=%d want %d", path, len(table.Rows), want)
	}
	counts := map[string][2]int{"sigma1": {20, 4}, "sigma2": {20, 4}, "sigma3": {20, 4}, "sigma4": {20, 4}, "enthalpy": {28, 6}, "internal_energy": {28, 6}, "kappa": {28, 6}, "alpha_on_beta": {31, 7}}
	if part == 3 {
		counts = map[string][2]int{"specvol_anom_standard": {44, 8}, "dynamic_enthalpy": {44, 8}, "sa_from_rho": {45, 9}, "ct_maxdensity": {15, 10}}
	}
	for n, expected := range counts {
		r := reports[n]
		if r == nil || r.rows != expected[0] || r.errorRows != expected[1] {
			t.Errorf("%s coverage: %+v want %v", n, r, expected)
		}
	}
	for n, r := range reports {
		t.Logf("%s %s: %+v", path, n, *r)
	}
}

func ctReplayRow[T Float](t *testing.T, table *fixture.Table, row []string, path string, r *replayReport) {
	t.Helper()
	n := row[table.Col("function")]
	f, ok := ctFunctions[T]()[n]
	if !ok {
		t.Fatalf("unknown function %s", n)
	}
	r.rows++
	var a [3]T
	for j := range a {
		s := row[table.Col(fmt.Sprintf("a%d", j+1))]
		if s != "-" {
			a[j] = T(number(s))
		}
	}
	v, err := f(a[0], a[1], a[2])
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

// Given the oracle fixtures, when both types replay all 18 functions, then O, X and errors agree.
func TestAlphaBetaCtMaxdensityEnthalpyReplay(t *testing.T) {
	ctReplay[float64](t)
	ctReplay[float32](t)
}

func ctMust[T Float](t *testing.T, v T, e error) T {
	t.Helper()
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func ctGet[T Float](t *testing.T, f func(T, T, T) (T, error), s, c, p T) T {
	t.Helper()
	v, e := f(s, c, p)
	return ctMust(t, v, e)
}

func ctNear(t *testing.T, got, want, bound float64) {
	t.Helper()
	if !(math.Abs(got-want) <= bound) {
		t.Fatalf("got %.17g want %.17g bound %g", got, want, bound)
	}
}

// Given parcel states, when rho is evaluated, then it equals the reciprocal Gibbs pressure derivative.
func TestRhoMatchesGibbsAtTFromCt(t *testing.T) {
	for _, a := range [][3]float64{{0, 4, 0}, {10, 15, 1000}, {35, 3, 0}, {35, 15, 4000}, {35.16504, 10, 1000}, {42, 30, 10000}} {
		s, c, p := a[0], a[1], a[2]
		temp := ctGet(t, TFromCt[float64], s, c, p)
		gp, e := Gibbs(0, 0, 1, s, temp, p)
		want := 1 / ctMust(t, gp, e)
		ctNear(t, ctGet(t, Rho[float64], s, c, p), want, 8*epsilon[float64]()*math.Abs(want))
	}
}

// Given central density differences, when alpha and beta are evaluated, then derivatives agree.
func TestAlphaBetaMatchCentralDifferences(t *testing.T) {
	const step = 1e-3
	for _, c := range []float64{3, 15} {
		for _, p := range []float64{0, 4000} {
			r := ctGet(t, Rho[float64], 35, c, p)
			da := -(ctGet(t, Rho[float64], 35, c+step, p) - ctGet(t, Rho[float64], 35, c-step, p)) / (2 * step) / r
			db := (ctGet(t, Rho[float64], 35+step, c, p) - ctGet(t, Rho[float64], 35-step, c, p)) / (2 * step) / r
			a := ctGet(t, Alpha[float64], 35, c, p)
			b := ctGet(t, Beta[float64], 35, c, p)
			ctNear(t, a, da, 1e-6*math.Abs(a))
			ctNear(t, b, db, 1e-6*math.Abs(b))
		}
	}
}

func ctSigmaBits[T Float](t *testing.T) {
	t.Helper()
	for _, a := range [][2]float64{{0, 4}, {35, 3}, {35, 15}, {35.16504, 15}, {42, 30}} {
		s, c := T(a[0]), T(a[1])
		for i, f := range []func(T, T) (T, error){Sigma0[T], Sigma1[T], Sigma2[T], Sigma3[T], Sigma4[T]} {
			v, e := f(s, c)
			got := ctMust(t, v, e)
			want := ctGet(t, Rho[T], s, c, T(i*1000)) - T(1000)
			if math.Float64bits(float64(got)) != math.Float64bits(float64(want)) {
				t.Fatalf("sigma%d: %v != %v", i, got, want)
			}
		}
	}
}

// Given reference pressures, when sigma0 to sigma4 run, then their bits equal density minus 1000.
func TestSigmaMatchesDensity(t *testing.T) { ctSigmaBits[float64](t); ctSigmaBits[float32](t) }

// Given grid edges, when kappa and energies run, then kappa is positive and u=h-Pv.
func TestKappaPositiveAndInternalEnergyIdentity(t *testing.T) {
	for _, s := range []float64{0, 1e-6, 35.16504, 120} {
		for _, c := range []float64{-1.5, 10, 30} {
			for _, p := range []float64{0, 1000, 10000} {
				if ctGet(t, Kappa[float64], s, c, p) <= 0 {
					t.Fatal("nonpositive kappa", s, c, p)
				}
				h := ctGet(t, Enthalpy[float64], s, c, p)
				pv := (101325 + float64(1e4*p)) * ctGet(t, Specvol[float64], s, c, p)
				ctNear(t, ctGet(t, InternalEnergy[float64], s, c, p), h-pv, 64*epsilon[float64]()*(math.Abs(h)+math.Abs(pv)+1e5))
			}
		}
	}
}

// Given single precision states, when CT properties run, then values stay near double precision.
func TestAlphaOnBetaF32NearF64(t *testing.T) {
	f32, f64 := ctFunctions[float32](), ctFunctions[float64]()
	for _, s := range []float32{20, 35} {
		for _, c := range []float32{3, 10, 15} {
			for _, p := range []float32{0, 4000} {
				for _, n := range []string{"rho", "specvol", "alpha", "beta", "sound_speed", "sigma0", "sigma1", "sigma2", "sigma3", "sigma4", "enthalpy", "internal_energy", "kappa", "alpha_on_beta"} {
					got := ctGet(t, f32[n], s, c, p)
					want := ctGet(t, f64[n], float64(s), float64(c), float64(p))
					ctNear(t, float64(got), want, 1e-4*math.Abs(want))
				}
			}
		}
	}
}

// Given densities including pure water, when salinity is inverted, then the original salinity returns.
func TestSaFromRhoDensityRoundTrip(t *testing.T) {
	for _, s := range []float64{0, 1e-6, 10, 35.16504, 40} {
		for _, c := range []float64{-1, 5, 20} {
			for _, p := range []float64{0, 1000, 4000} {
				r := ctGet(t, Rho[float64], s, c, p)
				ctNear(t, ctGet(t, SaFromRho[float64], r, c, p), s, 1e-9)
			}
		}
	}
}

func ctReferences[T Float](t *testing.T, bound float64) {
	t.Helper()
	for _, p := range []T{0, 1000, 4000} {
		if ctGet(t, SpecvolAnomStandard[T], T(Sso), 0, p) != 0 {
			t.Fatal("nonzero standard anomaly")
		}
	}
	for _, s := range []T{0, 10, T(Sso), 40} {
		for _, c := range []T{-1, 5, 20} {
			ctNear(t, float64(ctGet(t, DynamicEnthalpy[T], s, c, 0)), 0, bound)
		}
	}
}

// Given reference states, when anomalies run, then standard volume and surface dynamic enthalpy vanish.
func TestDynamicEnthalpyReferenceIdentities(t *testing.T) {
	ctReferences[float64](t, 1e-8)
	ctReferences[float32](t, 0.1)
}

// Given bracketed states, when maximum density is found, then neighboring temperatures have lower density.
func TestCtMaxdensityMaximumAndDomainErrors(t *testing.T) {
	for _, s := range []float64{0, 20, 35} {
		for _, p := range []float64{0, 1000, 4000} {
			c, e := CtMaxdensity(s, p)
			if e != nil {
				if !errors.Is(e, ErrNoValue) {
					t.Fatal(e)
				}
				continue
			}
			peak := ctGet(t, Rho[float64], s, c, p)
			if peak <= ctGet(t, Rho[float64], s, c-0.5, p) || peak <= ctGet(t, Rho[float64], s, c+0.5, p) {
				t.Fatal("not a maximum", s, c, p)
			}
		}
	}
	_, e := CtMaxdensity(120.0, 0.0)
	if !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	_, e = SaFromRho(900.0, 10.0, 0.0)
	if !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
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
