package teos10

import (
	"errors"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

func conservativeReplay[T Float](t *testing.T) {
	for n, f := range map[string]func(T, T) (T, error){"pot_enthalpy_from_pt": PotEnthalpyFromPt[T], "ct_from_pt": CtFromPt[T], "pt_from_ct": PtFromCt[T]} {
		r := replay2(t, n, f)
		if r.rows != 29 || r.errorRows != 4 {
			t.Fatal(n, r)
		}
	}
	for n, f := range map[string]func(T, T, T) (T, error){"ct_from_t": CtFromT[T], "t_from_ct": TFromCt[T]} {
		r := replay3(t, n, f)
		if r.rows != 70 || r.errorRows != 6 {
			t.Fatal(n, r)
		}
	}
}

func TestCtFromPtReplay(t *testing.T) { conservativeReplay[float64](t); conservativeReplay[float32](t) }

func conversionRow[T Float](r []string) ([]T, error) {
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
	case "ct_from_enthalpy":
		v, e := CtFromEnthalpy(sa, a, T(number(r[3])))
		return []T{v}, e
	default:
		f := map[string]func(T, T) (T, error){"entropy_from_pt": EntropyFromPt[T], "pt_from_entropy": PtFromEntropy[T], "entropy_from_ct": EntropyFromCt[T], "ct_from_entropy": CtFromEntropy[T]}[r[0]]
		v, e := f(sa, a)
		return []T{v}, e
	}
}

func conversionReplay[T Float](t *testing.T, name string, rows, errorRows int) {
	if is32[T]() {
		name += "_f32"
	}
	table, e := fixture.Read("../tests/data/" + name + ".tsv")
	if e != nil {
		t.Fatal(e)
	}
	report := replayReport{}
	for _, r := range table.Rows {
		got, e := conversionRow[T](r)
		if n, ok := strings.CutPrefix(r[table.Col("error")], "InvalidInput:"); ok {
			var input *InvalidInputError
			if !errors.As(e, &input) || input.Name != n {
				t.Fatalf("%v: want InvalidInput:%s got %v", r, n, e)
			}
			report.errorRows++
			continue
		}
		if r[table.Col("error")] != "-" || e != nil {
			t.Fatalf("%v: %v", r, e)
		}
		component := 0
		if i := table.Col("component"); i >= 0 {
			component = int(number(r[i]))
		}
		for _, failure := range checkReplayValue[T](table, r, got[component], name+" "+strings.Join(r, " "), &report) {
			t.Error(failure)
		}
	}
	report.rows = len(table.Rows)
	if report.rows != rows || report.errorRows != errorRows {
		t.Fatal(name, report)
	}
	t.Logf("%s: %+v", name, report)
}

func TestCtFirstDerivativesCtFromEnthalpyEntropyReplay(t *testing.T) {
	conversionReplay[float64](t, "ct_derivs", 286, 30)
	conversionReplay[float32](t, "ct_derivs", 286, 30)
	conversionReplay[float64](t, "entropy_conv", 104, 24)
	conversionReplay[float32](t, "entropy_conv", 104, 24)
}
