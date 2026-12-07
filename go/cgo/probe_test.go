//go:build cgo

package teos10cgo

import "testing"

func TestProbe(t *testing.T) {
	for _, sa := range []float64{0, 35, 120, 500} {
		for _, ct := range []float64{-100, -3, 30, 80, 500, 1e4} {
			for _, p := range []float64{0, 1e4, 5e4, 1e5} {
				if _, e := TFromCt(sa, ct, p); e != nil && kind(e) == "no_convergence" {
					t.Logf("TFromCt %g %g %g", sa, ct, p)
				}
				if _, e := PtFromCt(sa, ct); e != nil && kind(e) == "no_convergence" {
					t.Logf("PtFromCt %g %g", sa, ct)
				}
				if _, e := CtFromT(sa, ct, p); e != nil && kind(e) == "no_convergence" {
					t.Logf("CtFromT %g %g %g", sa, ct, p)
				}
			}
		}
	}
}
