package teos10

import (
	"errors"
	"math"
	"testing"
)

func salinityReplay[T Float](t *testing.T) {
	reports := []replayReport{replay1(t, "sr_from_sp", SrFromSp[T]), replay1(t, "sp_from_sr", SpFromSr[T]), replay2(t, "sa_from_sp", SaFromSp[T]), replay2(t, "sp_from_sa", SpFromSa[T])}
	for i, r := range reports {
		want := [][2]int{{7, 2}, {7, 2}, {15, 3}, {12, 3}}[i]
		if r.rows != want[0] || r.errorRows != want[1] {
			t.Fatal(r, want)
		}
	}
}
func TestSalinityReplay(t *testing.T) { salinityReplay[float64](t); salinityReplay[float32](t) }
func TestSalinityProperties(t *testing.T) {
	v, e := SrFromSp(35.0)
	rowNear(t, mustRow(t, v, e), Sso, 2*epsilon[float64]()*Sso)
	for _, sp := range []float64{.5, 10, 35, 42} {
		v, e := SrFromSp(sp)
		sr := mustRow(t, v, e)
		v, e = SpFromSr(sr)
		rowNear(t, mustRow(t, v, e), sp, 4*epsilon[float64]()*sp)
		for _, d := range []float64{0, .01, -.0005} {
			v, e := SaFromSp(sp, d)
			sa := mustRow(t, v, e)
			v, e = SpFromSa(sa, d)
			rowNear(t, mustRow(t, v, e), sp, 4*epsilon[float64]()*sp)
		}
	}
	_, e = SaFromSp(0.0, -.1)
	if !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	_, e = SpFromSa(0.0, .1)
	if !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	n := math.NaN()
	_, e = SrFromSp(-1.0)
	rowInput(t, e, "sp")
	_, e = SaFromSp(35.0, n)
	rowInput(t, e, "delta_sa")
	_, e = SaFromSp(-1.0, n)
	rowInput(t, e, "sp")
	_, e = SpFromSa(n, math.Inf(1))
	rowInput(t, e, "sa")
	_, e = SpFromSr(math.Inf(-1))
	rowInput(t, e, "sr")
	v, e = SrFromSp(math.Copysign(0, -1))
	if !math.Signbit(mustRow(t, v, e)) {
		t.Fatal("lost signed zero")
	}
}

func TestSalinityFloat32(t *testing.T) {
	for _, sp := range []float32{0, .5, 10, 35, 42} {
		for _, f := range []struct {
			a func(float32) (float32, error)
			b func(float64) (float64, error)
		}{{SrFromSp[float32], SrFromSp[float64]}, {SpFromSr[float32], SpFromSr[float64]}} {
			a, e := f.a(sp)
			av := mustRow(t, a, e)
			b, e := f.b(float64(sp))
			bv := mustRow(t, b, e)
			rowNear(t, float64(av), bv, 1e-6*math.Max(math.Abs(float64(av)), math.Abs(bv)))
		}
		for _, d := range []float32{0, .01, -.0005} {
			for _, f := range []struct {
				a func(float32, float32) (float32, error)
				b func(float64, float64) (float64, error)
			}{{SaFromSp[float32], SaFromSp[float64]}, {SpFromSa[float32], SpFromSa[float64]}} {
				a, ae := f.a(sp, d)
				b, be := f.b(float64(sp), float64(d))
				if errors.Is(ae, ErrNoValue) && errors.Is(be, ErrNoValue) {
					continue
				}
				av := mustRow(t, a, ae)
				bv := mustRow(t, b, be)
				rowNear(t, float64(av), bv, 1e-6*math.Max(math.Abs(float64(av)), math.Abs(bv)))
			}
		}
	}
}
