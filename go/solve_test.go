package teos10

import (
	"errors"
	"math"
	"testing"
)

func TestNewtonRootsAndErrors(t *testing.T) {
	for _, c := range []struct {
		f                func(float64) (float64, float64, error)
		start, want, tol float64
	}{
		{func(x float64) (float64, float64, error) { return x*x - 2, 2 * x, nil }, 1, math.Sqrt(2), 4 * epsilon[float64]()},
		{func(x float64) (float64, float64, error) { return x + x*x*x, 1 + 3*x*x, nil }, .5, 0, 4 * epsilon[float64]()},
		{func(x float64) (float64, float64, error) { return x - 4, 1, nil }, 4, 4, 0},
		{func(x float64) (float64, float64, error) { return x - 1 + math.Copysign(1e-12, x-1), 1, nil }, 3, 1, 4e-12},
		{func(float64) (float64, float64, error) { return 0, 0, nil }, 0, 0, 0},
	} {
		x, e := newton(c.f, c.start)
		if e != nil || !(math.Abs(x-c.want) <= c.tol) {
			t.Fatal(x, e, c.want)
		}
	}
	x, e := newton(func(x float32) (float32, float32, error) { return x*x*x - 27, 3 * x * x, nil }, float32(2))
	if e != nil || math.Abs(float64(x)-3) > 8*epsilon[float32]() {
		t.Fatal(x, e)
	}
	for _, f := range []func(float64) (float64, float64, error){
		func(float64) (float64, float64, error) { return 1, 0, nil },
		func(x float64) (float64, float64, error) { return x*x + 1, 2 * x, nil },
		func(float64) (float64, float64, error) { return 1e300, math.SmallestNonzeroFloat64, nil },
		func(float64) (float64, float64, error) { return 1, 1, nil },
	} {
		if _, e := newton(f, .5); !errors.Is(e, ErrNoConvergence) {
			t.Fatal(e)
		}
	}
	want := &NoValueError{"t"}
	if _, e := newton(func(float32) (float32, float32, error) { return 0, 0, want }, float32(1)); !errors.Is(e, want) {
		t.Fatal(e)
	}
}
