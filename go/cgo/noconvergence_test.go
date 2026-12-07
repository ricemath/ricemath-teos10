//go:build cgo

package teos10cgo

import (
	"errors"
	"testing"

	teos10 "github.com/ricemath/ricemath-teos10-rust/go"
)

// TestNoConvergenceKindMatches scans extreme inputs of the solver functions; wherever a function
// gives NoConvergence (error kind 3), the cgo and the pure Go function must give the same kind.
func TestNoConvergenceKindMatches(t *testing.T) {
	var found int
	for _, sa := range []float64{0, 35, 120, 500} {
		for _, ct := range []float64{-100, -3, 30, 80, 500, 1e4} {
			for _, p := range []float64{0, 1e4, 5e4, 1e5} {
				_, eg := teos10.TFromCt(sa, ct, p)
				_, ec := TFromCt(sa, ct, p)
				_, eg2 := teos10.CtFromT(sa, ct, p)
				_, ec2 := CtFromT(sa, ct, p)
				_, eg3 := teos10.PtFromCt(sa, ct)
				_, ec3 := PtFromCt(sa, ct)
				for _, pair := range [][2]error{{eg, ec}, {eg2, ec2}, {eg3, ec3}} {
					if kind(pair[0]) != kind(pair[1]) {
						t.Errorf("%g %g %g: go %v, cgo %v", sa, ct, p, pair[0], pair[1])
					}
					if errors.Is(pair[1], teos10.ErrNoConvergence) {
						t.Logf("PROBE %g %g %g %v", sa, ct, p, pair[1])
						found++
					}
				}
			}
		}
	}
	t.Logf("inputs with error kind 3: %d", found)
}
