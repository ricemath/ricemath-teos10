//go:build cgo

package teos10cgo

import (
	"errors"
	"testing"

	teos10 "github.com/ricemath/ricemath-teos10-rust/go"
)

// TestNoConvergenceKindMatches requires actual solver failures in both precisions.
func TestNoConvergenceKindMatches(t *testing.T) {
	for _, tc := range []struct {
		name        string
		temperature float64
		go64, c64   func(float64, float64, float64) (float64, error)
		go32, c32   func(float32, float32, float32) (float32, error)
	}{
		{"t_from_ct", -100, teos10.TFromCt[float64], TFromCt, teos10.TFromCt[float32], TFromCtF32},
		{"ct_from_t", 500, teos10.CtFromT[float64], CtFromT, teos10.CtFromT[float32], CtFromTF32},
	} {
		t.Run(tc.name, func(t *testing.T) {
			_, eg64 := tc.go64(0, tc.temperature, 10000)
			_, ec64 := tc.c64(0, tc.temperature, 10000)
			_, eg32 := tc.go32(0, float32(tc.temperature), 10000)
			_, ec32 := tc.c32(0, float32(tc.temperature), 10000)
			for _, err := range []error{eg64, ec64, eg32, ec32} {
				if !errors.Is(err, teos10.ErrNoConvergence) {
					t.Fatalf("expected NoConvergence from actual solver, got %v", err)
				}
				var mapped *teos10.NoConvergenceError
				if !errors.As(err, &mapped) {
					t.Fatalf("expected NoConvergenceError mapping, got %T", err)
				}
			}
		})
	}
}
