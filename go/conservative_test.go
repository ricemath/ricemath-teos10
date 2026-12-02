package teos10

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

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

