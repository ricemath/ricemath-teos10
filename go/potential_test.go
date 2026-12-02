package teos10

import (
	"errors"
	"math"
	"testing"
)

func mustRow[T Float](t *testing.T, v T, e error) T {
	t.Helper()
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func rowNear(t *testing.T, got, want, bound float64) {
	t.Helper()
	if !(math.Abs(got-want) <= bound) {
		t.Fatalf("got %.17g want %.17g bound %g", got, want, bound)
	}
}

func rowInput(t *testing.T, e error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(e, &input) || input.Name != name {
		t.Fatalf("want InvalidInput:%s got %v", name, e)
	}
}

func potentialReplay[T Float](t *testing.T) {
	a := replay4(t, "pt_from_t", PtFromT[T])
	b := replay3(t, "pt0_from_t", Pt0FromT[T])
	if a.rows != 256 || a.errorRows != 8 || b.rows != 130 || b.errorRows != 6 {
		t.Fatal(a, b)
	}
}
func TestPtFromTReplay(t *testing.T) { potentialReplay[float64](t); potentialReplay[float32](t) }
func TestPtFromTRoundTripAndDepth(t *testing.T) {
	for _, sa := range []float64{0, 20, 35, 42} {
		for _, x := range []float64{-1, 5, 25} {
			for _, pp := range [][2]float64{{0, 4000}, {6000, 0}, {1000, 9000}} {
				v, e := PtFromT(sa, x, pp[0], pp[1])
				pt := mustRow(t, v, e)
				v, e = PtFromT(sa, pt, pp[1], pp[0])
				rowNear(t, mustRow(t, v, e), x, 1e-12)
			}
		}
	}
	for _, x := range []float64{4, 10, 20} {
		last := x
		for _, p := range []float64{1000, 3000, 6000, 10000} {
			v, e := Pt0FromT(35.0, x, p)
			pt := mustRow(t, v, e)
			if !(pt < last) {
				t.Fatal(pt, last)
			}
			last = pt
		}
	}
	for _, x := range []float64{-1.5, 0, 12.5, 35} {
		v, e := PtFromT(35.0, x, 2000, 2000)
		rowNear(t, mustRow(t, v, e), x, 4*epsilon[float64]()*math.Max(math.Abs(x), 1))
	}
	v, e := Pt0FromT(35.0, 3, 5000)
	pt := mustRow(t, v, e)
	v, e = PtFromT(35.0, pt, 0, 5000)
	rowNear(t, mustRow(t, v, e), 3, 1e-13)
}

func TestPtFromTFloat32AndChecks(t *testing.T) {
	for _, x := range []float32{-1.5, 2, 18} {
		for _, p := range []float32{0, 2500, 9000} {
			a, e := Pt0FromT(float32(35), x, p)
			av := mustRow(t, a, e)
			b, e := Pt0FromT(35.0, float64(x), float64(p))
			rowNear(t, float64(av), mustRow(t, b, e), 1e-4)
		}
	}
	_, e := Pt0FromT(float32(-1), 1, 1)
	rowInput(t, e, "sa")
	_, e = PtFromT(float32(35), 1, -.5, 0)
	rowInput(t, e, "p")
	n := math.NaN()
	for _, c := range []struct {
		a, b, c, d float64
		name       string
	}{{n, n, 0, 0, "sa"}, {35, 1, -.5, 0, "p"}, {35, math.Inf(1), 0, 0, "t"}, {35, 1, 1, -1, "p_ref"}, {-1, 1, 1, 0, "sa"}} {
		_, e := PtFromT(c.a, c.b, c.c, c.d)
		rowInput(t, e, c.name)
	}
}
