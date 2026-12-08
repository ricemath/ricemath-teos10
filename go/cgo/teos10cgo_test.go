//go:build cgo

package teos10cgo

import (
	"errors"
	"fmt"
	"math"
	"sync"
	"testing"

	teos10 "github.com/ricemath/ricemath-teos10-rust/go"
	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

type result[T teos10.Float] func(variant string, a []T) (T, error)

// lift turns a function of one of the signature shapes into a function of a row.
func lift[T teos10.Float](f any) result[T] {
	switch g := f.(type) {
	case func(T) (T, error):
		return func(_ string, a []T) (T, error) { return g(a[0]) }
	case func(T, T) (T, error):
		return func(_ string, a []T) (T, error) { return g(a[0], a[1]) }
	case func(T, T, T) (T, error):
		return func(_ string, a []T) (T, error) { return g(a[0], a[1], a[2]) }
	case func(T, T, T, T) (T, error):
		return func(_ string, a []T) (T, error) { return g(a[0], a[1], a[2], a[3]) }
	case func(T, T, T, T, T, T) (T, error):
		return func(_ string, a []T) (T, error) { return g(a[0], a[1], a[2], a[3], a[4], a[5]) }
	case func(T, T, T, T, T, T, T) (T, error):
		return func(_ string, a []T) (T, error) { return g(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) }
	case func(uint32, uint32, uint32, T, T, T) (T, error):
		return func(v string, a []T) (T, error) { s, t, p := orders3(v); return g(s, t, p, a[0], a[1], a[2]) }
	case func(uint32, uint32, T, T) (T, error):
		return func(v string, a []T) (T, error) { _, t, p := orders3("0," + v); return g(t, p, a[0], a[1]) }
	}
	panic(fmt.Sprintf("unsupported shape %T", f))
}

func orders3(v string) (s, t, p uint32) {
	if _, err := fmt.Sscanf(v, "%d,%d,%d", &s, &t, &p); err != nil {
		panic(err)
	}
	return s, t, p
}

// entry holds the four functions of one fixture name.
type entry struct {
	name      string
	go64      any
	c64       any
	go32, c32 any
}

var entries = []entry{
	{"sr_from_sp", teos10.SrFromSp[float64], SrFromSp, teos10.SrFromSp[float32], SrFromSpF32},
	{"sp_from_sr", teos10.SpFromSr[float64], SpFromSr, teos10.SpFromSr[float32], SpFromSrF32},
	{"sa_from_sp", teos10.SaFromSp[float64], SaFromSp, teos10.SaFromSp[float32], SaFromSpF32},
	{"sp_from_sa", teos10.SpFromSa[float64], SpFromSa, teos10.SpFromSa[float32], SpFromSaF32},
	{"pt_from_t", teos10.PtFromT[float64], PtFromT, teos10.PtFromT[float32], PtFromTF32},
	{"pt0_from_t", teos10.Pt0FromT[float64], Pt0FromT, teos10.Pt0FromT[float32], Pt0FromTF32},
	{"rho_t", teos10.RhoT[float64], RhoT, teos10.RhoT[float32], RhoTF32},
	{"specvol_t", teos10.SpecvolT[float64], SpecvolT, teos10.SpecvolT[float32], SpecvolTF32},
	{"alpha_wrt_t", teos10.AlphaWrtT[float64], AlphaWrtT, teos10.AlphaWrtT[float32], AlphaWrtTF32},
	{"beta_const_t", teos10.BetaConstT[float64], BetaConstT, teos10.BetaConstT[float32], BetaConstTF32},
	{"kappa_t", teos10.KappaT[float64], KappaT, teos10.KappaT[float32], KappaTF32},
	{"kappa_const_t", teos10.KappaConstT[float64], KappaConstT, teos10.KappaConstT[float32], KappaConstTF32},
	{"sound_speed_t", teos10.SoundSpeedT[float64], SoundSpeedT, teos10.SoundSpeedT[float32], SoundSpeedTF32},
	{"gibbs", teos10.Gibbs[float64], Gibbs, teos10.Gibbs[float32], GibbsF32},
	{"pot_enthalpy_from_pt", teos10.PotEnthalpyFromPt[float64], PotEnthalpyFromPt, teos10.PotEnthalpyFromPt[float32], PotEnthalpyFromPtF32},
	{"ct_from_pt", teos10.CtFromPt[float64], CtFromPt, teos10.CtFromPt[float32], CtFromPtF32},
	{"pt_from_ct", teos10.PtFromCt[float64], PtFromCt, teos10.PtFromCt[float32], PtFromCtF32},
	{"ct_from_t", teos10.CtFromT[float64], CtFromT, teos10.CtFromT[float32], CtFromTF32},
	{"t_from_ct", teos10.TFromCt[float64], TFromCt, teos10.TFromCt[float32], TFromCtF32},
	{"rho", teos10.Rho[float64], Rho, teos10.Rho[float32], RhoF32},
	{"specvol", teos10.Specvol[float64], Specvol, teos10.Specvol[float32], SpecvolF32},
	{"alpha", teos10.Alpha[float64], Alpha, teos10.Alpha[float32], AlphaF32},
	{"beta", teos10.Beta[float64], Beta, teos10.Beta[float32], BetaF32},
	{"sound_speed", teos10.SoundSpeed[float64], SoundSpeed, teos10.SoundSpeed[float32], SoundSpeedF32},
	{"sigma0", teos10.Sigma0[float64], Sigma0, teos10.Sigma0[float32], Sigma0F32},
	{"entropy_t", teos10.EntropyT[float64], EntropyT, teos10.EntropyT[float32], EntropyTF32},
	{"enthalpy_t", teos10.EnthalpyT[float64], EnthalpyT, teos10.EnthalpyT[float32], EnthalpyTF32},
	{"internal_energy_t", teos10.InternalEnergyT[float64], InternalEnergyT, teos10.InternalEnergyT[float32], InternalEnergyTF32},
	{"cp_t", teos10.CpT[float64], CpT, teos10.CpT[float32], CpTF32},
	{"chem_potential_water_t", teos10.ChemPotentialWaterT[float64], ChemPotentialWaterT, teos10.ChemPotentialWaterT[float32], ChemPotentialWaterTF32},
	{"chem_potential_relative_t", teos10.ChemPotentialRelativeT[float64], ChemPotentialRelativeT, teos10.ChemPotentialRelativeT[float32], ChemPotentialRelativeTF32},
	{"dilution_coefficient_t", teos10.DilutionCoefficientT[float64], DilutionCoefficientT, teos10.DilutionCoefficientT[float32], DilutionCoefficientTF32},
	{"t_freezing", teos10.TFreezing[float64], TFreezing, teos10.TFreezing[float32], TFreezingF32},
	{"ct_freezing", teos10.CtFreezing[float64], CtFreezing, teos10.CtFreezing[float32], CtFreezingF32},
	{"rho_ice", teos10.RhoIce[float64], RhoIce, teos10.RhoIce[float32], RhoIceF32},
	{"n_squared", teos10.NSquared[float64], NSquared, teos10.NSquared[float32], NSquaredF32},
	{"gibbs_ice", teos10.GibbsIce[float64], GibbsIce, teos10.GibbsIce[float32], GibbsIceF32},
}

func number(s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v
}

// kind names the error kind and, for an invalid input, the input name.
func kind(err error) string {
	var in *teos10.InvalidInputError
	switch {
	case err == nil:
		return "none"
	case errors.As(err, &in):
		return "invalid:" + in.Name
	case errors.Is(err, teos10.ErrNoValue):
		return "no_value"
	case errors.Is(err, teos10.ErrNoConvergence):
		return "no_convergence"
	}
	return "other:" + err.Error()
}

type counts struct{ rows, equal int }

// agree checks every row of one fixture for one function and float type.
func agree[T teos10.Float](t *testing.T, file string, e entry, goF, cF any, eps float64) counts {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	gf, cf := lift[T](goF), lift[T](cF)
	var c counts
	for _, row := range table.Rows {
		if row[table.Col("function")] != e.name {
			continue
		}
		var a []T
		for i := 1; i <= 7; i++ {
			if s := row[table.Col(fmt.Sprintf("a%d", i))]; s != "-" {
				a = append(a, T(number(s)))
			}
		}
		variant := row[table.Col("variant")]
		yg, eg := gf(variant, a)
		yc, ec := cf(variant, a)
		at := fmt.Sprintf("%s %s %s %v", file, e.name, variant, a)
		c.rows++
		if kind(eg) != kind(ec) {
			t.Errorf("%s: go error %v, cgo error %v", at, eg, ec)
			continue
		}
		if eg != nil {
			continue
		}
		unit := eps * number(row[table.Col("scale")])
		bound, o := number(row[table.Col("k")])*unit, number(row[table.Col("o")])
		if !(math.Abs(float64(yc)-o) <= bound) || !(math.Abs(float64(yg)-o) <= bound) || !(math.Abs(float64(yg)-float64(yc)) <= 2*bound) {
			t.Errorf("%s: go %g cgo %g oracle %g bound %g", at, yg, yc, o, bound)
		}
		if yg == yc {
			c.equal++
		}
	}
	if c.rows == 0 {
		t.Errorf("no rows for %s in %s", e.name, file)
	}
	return c
}

func TestCgoAgreesWithPureGo(t *testing.T) {
	var total, equal int
	for _, e := range entries {
		c64 := agree[float64](t, "values.tsv", e, e.go64, e.c64, 0x1p-52)
		total, equal = total+c64.rows, equal+c64.equal
		c32 := agree[float32](t, "values_f32.tsv", e, e.go32, e.c32, 0x1p-23)
		total, equal = total+c32.rows, equal+c32.equal
	}
	t.Logf("rows %d, rows with equal bits %d", total, equal)
}

func TestInvalidInputNamesMatch(t *testing.T) {
	cases := []struct {
		name string
		fn   func(float64) (float64, error)
		gofn func(float64) (float64, error)
	}{
		{"sa", func(x float64) (float64, error) { return RhoT(x, 10, 0) }, func(x float64) (float64, error) { return teos10.RhoT(x, 10, 0) }},
		{"t", func(x float64) (float64, error) { return RhoT(35, x, 0) }, func(x float64) (float64, error) { return teos10.RhoT(35, x, 0) }},
		{"p", func(x float64) (float64, error) { return CtFromT(35, 10, x) }, func(x float64) (float64, error) { return teos10.CtFromT(35, 10, x) }},
	}
	for _, c := range cases {
		_, ec := c.fn(math.NaN())
		_, eg := c.gofn(math.NaN())
		var ic, ig *teos10.InvalidInputError
		if !errors.As(ec, &ic) || !errors.As(eg, &ig) || ic.Name != ig.Name || ic.Name != c.name {
			t.Errorf("%s: cgo %v, go %v", c.name, ec, eg)
		}
		if !errors.Is(ec, teos10.ErrInvalidInput) {
			t.Errorf("%s: cgo error does not match ErrInvalidInput", c.name)
		}
	}
	if _, err := Gibbs(2, 1, 0, 35, 10, 0); kind(err) != "invalid:order" {
		t.Errorf("gibbs order: %v", err)
	}
}

func TestNSquaredProfileAgrees(t *testing.T) {
	sa, ct, p := []float64{35, 35.1, 35.2}, []float64{10, 9, 8}, []float64{0, 100, 200}
	n2, mid := make([]float64, 2), make([]float64, 2)
	n2g, midg := make([]float64, 2), make([]float64, 2)
	if err := NSquaredProfile(sa, ct, p, 9.81, n2, mid); err != nil {
		t.Fatal(err)
	}
	if err := teos10.NSquaredProfile(sa, ct, p, 9.81, n2g, midg); err != nil {
		t.Fatal(err)
	}
	for i := range n2 {
		if math.Abs(n2[i]-n2g[i]) > 1e-12*math.Abs(n2g[i]) || mid[i] != midg[i] {
			t.Errorf("pair %d: cgo %g %g go %g %g", i, n2[i], mid[i], n2g[i], midg[i])
		}
	}
	if err := NSquaredProfile(sa[:1], ct, p, 9.81, n2, mid); kind(err) != "invalid:sa" {
		t.Errorf("short profile: %v", err)
	}
	f32 := func(v []float64) []float32 { return []float32{float32(v[0]), float32(v[1]), float32(v[2])} }
	n2f, midf := make([]float32, 2), make([]float32, 2)
	if err := NSquaredProfileF32(f32(sa), f32(ct), f32(p), 9.81, n2f, midf); err != nil || midf[0] != 50 {
		t.Errorf("f32 profile: %v %v", err, midf)
	}
}

// TestConcurrentCalls: 8 goroutines call with different valid and invalid inputs; each gets its own result.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	errs := make(chan string, 8)
	for g := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range 500 {
				args := []float64{30 + float64(g), 5 + float64(i%10), float64(100 * (i % 7))}
				want := "none"
				if g%2 == 1 {
					args[g%3] = math.NaN()
					want = [3]string{"invalid:sa", "invalid:t", "invalid:p"}[g%3]
				}
				y, err := RhoT(args[0], args[1], args[2])
				ref, refErr := teos10.RhoT(args[0], args[1], args[2])
				if kind(err) != want || kind(refErr) != want || (err == nil && math.Abs(y-ref) > 1e-9*ref) {
					errs <- fmt.Sprintf("goroutine %d call %d: %g %v want %s", g, i, y, err, want)
					return
				}
			}
		}()
	}
	wg.Wait()
	close(errs)
	for msg := range errs {
		t.Error(msg)
	}
}

// firstGood returns the arguments of the first row of a function without an error.
func firstGood(b *testing.B, name string) (string, []float64) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		var a []float64
		for i := 1; i <= 7; i++ {
			if s := row[table.Col(fmt.Sprintf("a%d", i))]; s != "-" {
				a = append(a, number(s))
			}
		}
		return row[table.Col("variant")], a
	}
	b.Fatalf("no good row for %s", name)
	return "", nil
}

func bench(b *testing.B, name string, f any) {
	v, a := firstGood(b, name)
	g := lift[float64](f)
	b.ResetTimer()
	for range b.N {
		if _, err := g(v, a); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkGibbsGo(b *testing.B)     { bench(b, "gibbs", teos10.Gibbs[float64]) }
func BenchmarkGibbsCgo(b *testing.B)    { bench(b, "gibbs", Gibbs) }
func BenchmarkNSquaredGo(b *testing.B)  { bench(b, "n_squared", teos10.NSquared[float64]) }
func BenchmarkNSquaredCgo(b *testing.B) { bench(b, "n_squared", NSquared) }
