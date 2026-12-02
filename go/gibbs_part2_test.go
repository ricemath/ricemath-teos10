package teos10

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func functions[T Float]() []struct {
	name       string
	f          func(T, T, T) (T, error)
	rows, errs int
} {
	return []struct {
		name       string
		f          func(T, T, T) (T, error)
		rows, errs int
	}{
		{"chem_potential_water_t", ChemPotentialWaterT[T], 130, 6},
		{"chem_potential_relative_t", ChemPotentialRelativeT[T], 107, 7},
		{"dilution_coefficient_t", DilutionCoefficientT[T], 107, 7},
		{"rho_t", RhoT[T], 130, 6},
		{"specvol_t", SpecvolT[T], 130, 6},
		{"alpha_wrt_t", AlphaWrtT[T], 130, 6},
		{"beta_const_t", BetaConstT[T], 107, 7},
		{"kappa_t", KappaT[T], 130, 6},
		{"kappa_const_t", KappaConstT[T], 130, 6},
		{"sound_speed_t", SoundSpeedT[T], 130, 6},
	}
}

func replayAll[T Float](t *testing.T) {
	t.Helper()
	r := replayGibbs(t, "gibbs", Gibbs[T])
	total := r.rows
	if r.rows != 1180 || r.errorRows != 36 {
		t.Fatalf("Gibbs report: %+v", r)
	}
	for _, f := range functions[T]() {
		r = replay3(t, f.name, f.f)
		total += r.rows
		if r.rows != f.rows || r.errorRows != f.errs {
			t.Errorf("%s: %+v", f.name, r)
		}
	}
	if total != 2411 {
		t.Errorf("rows %d", total)
	}
}
func TestReplayF64(t *testing.T) { replayAll[float64](t) }
func TestReplayF32(t *testing.T) { replayAll[float32](t) }
func must[T Float](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}

func near(t *testing.T, a, b, rel float64) {
	t.Helper()
	if !(math.Abs(a-b) <= rel*math.Abs(b)) {
		t.Errorf("got %g want %g tolerance %g", a, b, rel)
	}
}

func TestGibbsDerivativesAgreeWithDifferences(t *testing.T) {
	for _, c := range []struct {
		want, base [3]uint32
		axis       int
		h          float64
	}{
		{[3]uint32{1, 0, 0}, [3]uint32{}, 0, 1e-3},
		{[3]uint32{0, 1, 0}, [3]uint32{}, 1, 1e-3},
		{[3]uint32{0, 0, 1}, [3]uint32{}, 2, 1e-1},
		{[3]uint32{2, 0, 0}, [3]uint32{1, 0, 0}, 0, 1e-3},
		{[3]uint32{0, 2, 0}, [3]uint32{0, 1, 0}, 1, 1e-3},
		{[3]uint32{0, 0, 2}, [3]uint32{0, 0, 1}, 2, 1e-1},
		{[3]uint32{1, 1, 0}, [3]uint32{0, 1, 0}, 0, 1e-3},
		{[3]uint32{0, 1, 1}, [3]uint32{0, 0, 1}, 1, 1e-3},
		{[3]uint32{1, 0, 1}, [3]uint32{0, 0, 1}, 0, 1e-3},
	} {
		shift := func(d float64) float64 {
			a := [3]float64{34, 7, 2500}
			a[c.axis] += d
			return must(Gibbs(c.base[0], c.base[1], c.base[2], a[0], a[1], a[2]))
		}
		diff := (shift(c.h) - shift(-c.h)) / (2 * c.h)
		if c.axis == 2 {
			diff /= 1e4
		}
		near(t, diff, must(Gibbs(c.want[0], c.want[1], c.want[2], 34., 7., 2500.)), 1e-6)
	}
}

func TestGibbsHelpers(t *testing.T) {
	for _, c := range [][2]float64{{dpow(2., 3, 0), 8}, {dpow(2., 3, 2), 12}, {dpow(2., 1, 2), 0}, {dbasis(1, 0., 0., 0), 0}, {dbasis(2, 4., 2., 2), 0}, {dbasis(3, 4., 2., 2), .375}, {dbasis(5, 4., 2., 1), 20}} {
		if c[0] != c[1] {
			t.Errorf("helper %v", c)
		}
	}
	if must(Gibbs(0, 0, 0, 0., 0., 0.)) != pureWater[0].c {
		t.Error("pure water saline part")
	}
	if must(Gibbs(0, 2, 0, 35., 10., 1000.)) != gibbsUnchecked(0, 2, 0, 35., 10., 1000.) {
		t.Error("unchecked differs")
	}
	near(t, float64(must(Gibbs(0, 0, 1, float32(35), 10, 1000))), must(Gibbs(0, 0, 1, 35., 10., 1000.)), 1e-6)
}

func TestGibbsSignsAndDensityIdentities(t *testing.T) {
	for _, sa := range []float64{0, .5, 20, 35.16504, 42} {
		for _, temp := range []float64{-2, 10, 30, 40} {
			for _, p := range []float64{0, 5000, 10000} {
				gp := must(Gibbs(0, 0, 1, sa, temp, p))
				tt := must(Gibbs(0, 2, 0, sa, temp, p))
				pp := must(Gibbs(0, 0, 2, sa, temp, p))
				if !(gp > 0 && tt < 0 && pp < 0) {
					t.Error("Gibbs signs")
				}
				if sa > 0 && !(must(Gibbs(2, 0, 0, sa, temp, p)) > 0) {
					t.Error("mixing sign")
				}
				rho := must(RhoT(sa, temp, p))
				v := must(SpecvolT(sa, temp, p))
				c := must(SoundSpeedT(sa, temp, p))
				k := must(KappaT(sa, temp, p))
				near(t, rho*v, 1, 4*epsilon[float64]())
				near(t, c*c*rho*k, 1, 16*epsilon[float64]())
				if !(k > 0 && must(KappaConstT(sa, temp, p)) > k) {
					t.Error("compressibility")
				}
			}
		}
	}
}

func TestChemPotentialWaterTCentralDifferenceAndDilutionCoefficientT(t *testing.T) {
	for _, s := range [][2]float64{{-2, 0}, {0, 0}, {4, 1000}, {15, 4000}, {30, 10000}, {40, 1000}} {
		near(t, must(ChemPotentialWaterT(0., s[0], s[1])), must(Gibbs(0, 0, 0, 0., s[0], s[1]))/1000, 4*epsilon[float64]())
	}
	for _, sa := range []float64{10, 35, 42} {
		d := (must(ChemPotentialWaterT(sa+1e-3, 10., 1000.)) - must(ChemPotentialWaterT(sa-1e-3, 10., 1000.))) / 2e-3
		near(t, d, -must(DilutionCoefficientT(sa, 10., 1000.))/1000, 1e-6)
	}
	for _, sa := range []float64{1, 20, 42} {
		for _, temp := range []float64{-2, 20, 40} {
			for _, p := range []float64{0, 1000} {
				if !(must(DilutionCoefficientT(sa, temp, p)) > 0) {
					t.Error("dilution sign")
				}
			}
		}
	}
}

func TestGibbsF32AgreesWithF64(t *testing.T) {
	fs := functions[float32]()
	for i, f := range functions[float64]() {
		for _, sa := range []float32{0, 1, 10, 20, 35, 42} {
			for _, temp := range []float32{-2, -1, 10, 15, 20, 30, 40} {
				for _, p := range []float32{0, 1000, 3000, 4000, 5000, 10000} {
					if sa == 0 && f.errs == 7 {
						continue
					}
					near(t, float64(must(fs[i].f(sa, temp, p))), must(f.f(float64(sa), float64(temp), float64(p))), 1e-4)
					near(t, float64(must(Gibbs(0, 0, 1, sa, temp, p))), must(Gibbs(0, 0, 1, float64(sa), float64(temp), float64(p))), 64*epsilon[float32]())
				}
			}
		}
	}
}

func TestGibbsChecksAndOrders(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		o    [3]uint32
		a    [3]float64
		name string
	}{
		{[3]uint32{2, 1, 0}, [3]float64{nan, 0, 0}, "order"}, {[3]uint32{1, 1, 1}, [3]float64{35, 1, 1}, "order"}, {[3]uint32{math.MaxUint32, 1, 0}, [3]float64{35, 1, 1}, "order"}, {[3]uint32{3, 0, 0}, [3]float64{35, 1, 1}, "order"}, {[3]uint32{1, 0, 0}, [3]float64{0, 1, 1}, "sa"}, {[3]uint32{}, [3]float64{-1, 1, 1}, "sa"}, {[3]uint32{}, [3]float64{1, nan, 1}, "t"}, {[3]uint32{}, [3]float64{1, math.Inf(1), -1}, "t"}, {[3]uint32{}, [3]float64{1, 1, -1}, "p"},
	} {
		_, e := Gibbs(c.o[0], c.o[1], c.o[2], c.a[0], c.a[1], c.a[2])
		inputName(t, e, c.name)
	}
	for _, f := range functions[float64]() {
		for _, c := range []struct {
			sa, temp, p float64
			name        string
		}{{nan, math.Inf(1), -1, "sa"}, {-1, nan, -1, "sa"}, {0, nan, -1, "t"}, {0, 10, -1, "p"}} {
			_, e := f.f(c.sa, c.temp, c.p)
			inputName(t, e, c.name)
		}
		if f.errs == 7 {
			_, e := f.f(0, 10, 0)
			inputName(t, e, "sa")
		}
	}
}

func inputName(t *testing.T, e error, name string) {
	t.Helper()
	var v *InvalidInputError
	if !errors.As(e, &v) || v.Name != name {
		t.Errorf("want invalid %s got %v", name, e)
	}
}

type replayRecorder struct{ messages []string }

func (r *replayRecorder) Helper()             {}
func (r *replayRecorder) Logf(string, ...any) {}
func (r *replayRecorder) Errorf(f string, a ...any) {
	r.messages = append(r.messages, fmt.Sprintf(f, a...))
}

func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40)} {
		r := &replayRecorder{}
		replayGibbs(r, "gibbs", func(s, nt, p uint32, a, b, c float64) (float64, error) {
			v, e := Gibbs(s, nt, p, a, b, c)
			return v * factor, e
		})
		if len(r.messages) != 1 || !strings.HasPrefix(r.messages[0], "failed rows") {
			t.Errorf("corruption not rejected: %v", r.messages)
		}
	}
	r := &replayRecorder{}
	replay3(r, "missing", RhoT[float64])
	if len(r.messages) != 1 {
		t.Error("missing rows accepted")
	}
}

func TestGibbsFloatHelpers(t *testing.T) {
	type named32 float32
	if !is32[named32]() || is32[float64]() {
		t.Error("type width")
	}
	nan := math.NaN()
	negativeZero := math.Copysign(0, -1)
	for _, c := range [][2]float64{{abs(-2.5), 2.5}, {sqrt(9.), 3}, {exp(0.), 1}, {ln(1.), 0}, {ln_1p(0.), 0}, {atan2(0., 1.), 0}, {hypot(3., 4.), 5}, {float64(fromF64[float32](.1)), float64(float32(.1))}, {fmin(nan, 2.), 2}, {fmax(nan, 2.), 2}} {
		if c[0] != c[1] {
			t.Errorf("float helper %v", c)
		}
	}
	if math.Signbit(abs(negativeZero)) || !isNaN(fmin(1., nan)) || !isNaN(fmax(1., nan)) || !math.Signbit(fmin(0., negativeZero)) || !math.Signbit(fmax(0., negativeZero)) {
		t.Error("NaN/signed zero semantics")
	}
	if isFinite(math.Inf(1)) || isFinite(nan) || !isFinite(math.MaxFloat64) {
		t.Error("finite")
	}
	_, e := value(math.Inf(1))
	if !errors.Is(e, ErrNoValue) {
		t.Error("nonfinite result")
	}
}

func TestReplayShapeAdapters(t *testing.T) {
	r := &replayRecorder{}
	reports := []replayReport{
		replay1(r, "rho_t", func(a float64) (float64, error) { return a, nil }),
		replay2(r, "rho_t", func(a, b float64) (float64, error) { return a + 2*b, nil }),
		replay4(r, "pt_from_t", func(a, b, c, d float64) (float64, error) { return a + 2*b + 3*c + 4*d, nil }),
		replay7(r, "n_squared", func(a, b, c, d, e, f, g float64) (float64, error) { return a + 2*b + 3*c + 4*d + 5*e + 6*f + 7*g, nil }),
		replayIce(r, "gibbs_ice", func(nt, np uint32, a, b float64) (float64, error) {
			return float64(nt) + 2*float64(np) + 3*a + 4*b, nil
		}),
	}
	if len(r.messages) != len(reports) {
		t.Errorf("adapter errors: %v", r.messages)
	}
	for _, report := range reports {
		if report.rows == 0 {
			t.Error("adapter did not call a function")
		}
	}
}
