package teos10

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

func conservativeReplay[T Float](t *testing.T) {
	reports := []replayReport{replay2(t, "pot_enthalpy_from_pt", PotEnthalpyFromPt[T]), replay2(t, "ct_from_pt", CtFromPt[T]), replay2(t, "pt_from_ct", PtFromCt[T]), replay3(t, "ct_from_t", CtFromT[T]), replay3(t, "t_from_ct", TFromCt[T])}
	for i, r := range reports {
		want := [][2]int{{29, 4}, {29, 4}, {29, 4}, {70, 6}, {70, 6}}[i]
		if r.rows != want[0] || r.errorRows != want[1] {
			t.Fatal(r, want)
		}
	}
}

func TestCtFromPtReplay(t *testing.T) { conservativeReplay[float64](t); conservativeReplay[float32](t) }

func conversionRow[T Float](r []string, derivative bool) ([]T, error) {
	sa, a := T(number(r[1])), T(number(r[2]))
	switch r[0] {
	case "ct_first_derivatives":
		v, e := CtFirstDerivatives(sa, a)
		return v[:], e
	case "ct_first_derivatives_wrt_t":
		v, e := CtFirstDerivativesWrtT(sa, a, T(number(r[3])))
		return v[:], e
	case "pt_first_derivatives":
		v, e := PtFirstDerivatives(sa, a)
		return v[:], e
	}
	var f func(T, T) (T, error)
	switch r[0] {
	case "entropy_from_pt":
		f = EntropyFromPt[T]
	case "pt_from_entropy":
		f = PtFromEntropy[T]
	case "entropy_from_ct":
		f = EntropyFromCt[T]
	case "ct_from_entropy":
		f = CtFromEntropy[T]
	default:
		if !derivative || r[0] != "ct_from_enthalpy" {
			panic("unknown conversion function")
		}
		v, e := CtFromEnthalpy(sa, a, T(number(r[3])))
		return []T{v}, e
	}
	v, e := f(sa, a)
	return []T{v}, e
}

func conversionReplay[T Float](t *testing.T, name string, derivative bool) {
	if is32[T]() {
		name += "_f32"
	}
	table, e := fixture.Read("../tests/data/" + name + ".tsv")
	if e != nil {
		t.Fatal(e)
	}
	counts := map[string][2]int{}
	for _, r := range table.Rows {
		got, e := conversionRow[T](r, derivative)
		want := r[table.Col("error")]
		c := counts[r[0]]
		if n, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
			rowInput(t, e, n)
			c[1]++
		} else {
			if want != "-" {
				t.Fatal("unknown error", want)
			}
			if e != nil {
				t.Fatalf("%v: %v", r, e)
			}
			component := 0
			if derivative {
				component = int(number(r[table.Col("component")]))
			}
			report := replayReport{}
			failures := checkReplayValue[T](table, r, got[component], name+" "+strings.Join(r, " "), &report)
			for _, failure := range failures {
				t.Error(failure)
			}
			c[0]++
		}
		counts[r[0]] = c
	}
	wants := map[string][2]int{"entropy_from_pt": {20, 6}, "pt_from_entropy": {20, 6}, "entropy_from_ct": {20, 6}, "ct_from_entropy": {20, 6}}
	if derivative {
		wants = map[string][2]int{"ct_first_derivatives": {32, 6}, "ct_first_derivatives_wrt_t": {144, 9}, "pt_first_derivatives": {32, 6}, "ct_from_enthalpy": {48, 9}}
	}
	if len(counts) != len(wants) {
		t.Fatal(counts)
	}
	for n, w := range wants {
		if counts[n] != w {
			t.Fatal(n, counts[n], w)
		}
	}
	t.Logf("%s: %d rows, counts (values, errors) %v", name, len(table.Rows), counts)
}

func TestCtFirstDerivativesCtFromEnthalpyEntropyReplay(t *testing.T) {
	conversionReplay[float64](t, "ct_derivs", true)
	conversionReplay[float32](t, "ct_derivs", true)
	conversionReplay[float64](t, "entropy_conv", false)
	conversionReplay[float32](t, "entropy_conv", false)
}

func TestCtFromPtRoundTripsAndIdentity(t *testing.T) {
	for _, sa := range []float64{0, 20, 35, 42} {
		for _, x := range []float64{-1.5, 5, 20, 35} {
			v, e := PtFromCt(sa, x)
			pt := mustRow(t, v, e)
			v, e = CtFromPt(sa, pt)
			rowNear(t, mustRow(t, v, e), x, 1e-12)
			v, e = PotEnthalpyFromPt(sa, x)
			h := mustRow(t, v, e)
			v, e = CtFromPt(sa, x)
			rowNear(t, h, Cp0*mustRow(t, v, e), 4*epsilon[float64]()*math.Abs(h))
			for _, p := range []float64{0, 3000, 9000} {
				v, e = CtFromT(sa, x, p)
				ct := mustRow(t, v, e)
				v, e = TFromCt(sa, ct, p)
				rowNear(t, mustRow(t, v, e), x, 1e-11)
			}
		}
	}
	last := -math.MaxFloat64
	for _, pt := range []float64{-2, 0, 5, 10, 20, 35} {
		v, e := CtFromPt(35.0, pt)
		ct := mustRow(t, v, e)
		if ct <= last {
			t.Fatal(ct, last)
		}
		last = ct
	}
}

func TestCtFirstDerivativesInverseProperties(t *testing.T) {
	for _, sa := range []float64{0, 10, 35.16504, 40} {
		for _, x := range []float64{-1, 5, 20, 30} {
			v, e := CtFromPt(sa, x)
			ct := mustRow(t, v, e)
			c, e := CtFirstDerivatives(sa, x)
			if e != nil {
				t.Fatal(e)
			}
			q, e := PtFirstDerivatives(sa, ct)
			if e != nil {
				t.Fatal(e)
			}
			rowNear(t, q[1], 1/c[1], 1e-12)
			rowNear(t, q[0], -c[0]/c[1], 1e-12)
			s, e := CtFirstDerivativesWrtT(sa, x, 0)
			if e != nil {
				t.Fatal(e)
			}
			rowNear(t, s[0], c[0], 1e-12)
			rowNear(t, s[1], c[1], 1e-12)
			for _, p := range []float64{0, 1000, 5000} {
				v, e := TFromCt(sa, ct, p)
				temperature := mustRow(t, v, e)
				v, e = EnthalpyT(sa, temperature, p)
				h := mustRow(t, v, e)
				v, e = CtFromEnthalpy(sa, h, p)
				rowNear(t, mustRow(t, v, e), ct, 1e-9)
			}
		}
	}
}

func TestEntropyFromPtRoundTripsAndIncrease(t *testing.T) {
	for _, sa := range []float32{0, 10, 35.16504, 42} {
		v, e := EntropyFromPt(float64(sa), -5)
		last := mustRow(t, v, e)
		for _, x := range []float32{-2, 0, 10, 25, 40} {
			s, y := float64(sa), float64(x)
			v, e := EntropyFromPt(s, y)
			entropy := mustRow(t, v, e)
			if entropy <= last {
				t.Fatal(entropy, last)
			}
			last = entropy
			v, e = PtFromEntropy(s, entropy)
			rowNear(t, mustRow(t, v, e), y, 1e-12)
			v, e = EntropyFromCt(s, y)
			entropy = mustRow(t, v, e)
			v, e = CtFromEntropy(s, entropy)
			rowNear(t, mustRow(t, v, e), y, 1e-12)
			for _, f := range []struct {
				a    func(float32, float32) (float32, error)
				b    func(float64, float64) (float64, error)
				back func(float32, float32) (float32, error)
			}{{EntropyFromPt[float32], EntropyFromPt[float64], PtFromEntropy[float32]}, {EntropyFromCt[float32], EntropyFromCt[float64], CtFromEntropy[float32]}} {
				a, e := f.a(sa, x)
				av := mustRow(t, a, e)
				b, e := f.b(s, y)
				rowNear(t, float64(av), mustRow(t, b, e), 2e-3)
				a, e = f.back(sa, av)
				rowNear(t, float64(mustRow(t, a, e)), y, 1e-4)
			}
		}
	}
}

func conservativeChecks[T Float](t *testing.T) {
	n, inf := T(math.NaN()), T(math.Inf(1))
	for _, f := range []struct {
		f    func(T, T) (T, error)
		name string
	}{{PotEnthalpyFromPt[T], "pt"}, {CtFromPt[T], "pt"}, {PtFromCt[T], "ct"}, {EntropyFromPt[T], "pt"}, {PtFromEntropy[T], "entropy"}, {EntropyFromCt[T], "ct"}, {CtFromEntropy[T], "entropy"}} {
		for _, bad := range []T{-1, n, inf} {
			_, e := f.f(bad, n)
			rowInput(t, e, "sa")
		}
		for _, bad := range []T{n, inf, -inf} {
			_, e := f.f(35, bad)
			rowInput(t, e, f.name)
		}
	}
	for _, f := range []struct {
		f    func(T, T, T) (T, error)
		name string
	}{{CtFromT[T], "t"}, {TFromCt[T], "ct"}, {CtFromEnthalpy[T], "h"}} {
		for _, bad := range []T{-1, n, inf} {
			_, e := f.f(bad, n, bad)
			rowInput(t, e, "sa")
			_, e = f.f(35, n, bad)
			rowInput(t, e, f.name)
			_, e = f.f(35, 0, bad)
			rowInput(t, e, "p")
		}
	}
}

func TestCtFromTEntropyChecks(t *testing.T) {
	conservativeChecks[float64](t)
	conservativeChecks[float32](t)
}

func TestCtFromPtFloat32(t *testing.T) {
	for _, sa := range []float32{0, 20, 35, 42} {
		for _, x := range []float32{-1.5, 5, 20, 35} {
			for _, f := range []struct {
				a     func(float32, float32) (float32, error)
				b     func(float64, float64) (float64, error)
				scale float64
			}{{PotEnthalpyFromPt[float32], PotEnthalpyFromPt[float64], Cp0}, {CtFromPt[float32], CtFromPt[float64], 1}, {PtFromCt[float32], PtFromCt[float64], 1}} {
				a, e := f.a(sa, x)
				av := mustRow(t, a, e)
				b, e := f.b(float64(sa), float64(x))
				rowNear(t, float64(av), mustRow(t, b, e), 1e-4*f.scale)
			}
			for _, p := range []float32{0, 3000, 9000} {
				for _, f := range []struct {
					a func(float32, float32, float32) (float32, error)
					b func(float64, float64, float64) (float64, error)
				}{{CtFromT[float32], CtFromT[float64]}, {TFromCt[float32], TFromCt[float64]}} {
					a, e := f.a(sa, x, p)
					av := mustRow(t, a, e)
					b, e := f.b(float64(sa), float64(x), float64(p))
					rowNear(t, float64(av), mustRow(t, b, e), 1e-4)
				}
			}
		}
	}
	for _, x := range []float32{-.001, 0, .001} {
		a, e := PotEnthalpyFromPt(float32(0), x)
		av := mustRow(t, a, e)
		b, e := PotEnthalpyFromPt(0.0, float64(x))
		rowNear(t, float64(av), mustRow(t, b, e), 1e-4)
	}
}
