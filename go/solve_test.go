package teos10

import (
	"errors"
	"math"
	"testing"
)

func TestNewtonSquareRootAndCubeRoot(t *testing.T) {
	x, e := newton(func(x float64) (float64, float64, error) { return x*x - 2, 2 * x, nil }, 1.0)
	nearValue(t, mustValue(t, x, e), math.Sqrt(2), 4*epsilon[float64]())
	y, e := newton(func(x float32) (float32, float32, error) { return x*x*x - 27, 3 * x * x, nil }, float32(2))
	nearValue(t, float64(mustValue(t, y, e)), 3, 8*epsilon[float32]())
}

func TestNewtonRootAtZeroAndExactStart(t *testing.T) {
	x, e := newton(func(x float64) (float64, float64, error) { return x + x*x*x, 1 + 3*x*x, nil }, 0.5)
	nearValue(t, mustValue(t, x, e), 0, 4*epsilon[float64]())
	x, e = newton(func(x float64) (float64, float64, error) { return x - 4, 1, nil }, 4.0)
	if mustValue(t, x, e) != 4 {
		t.Fatal(x)
	}
}

func TestNewtonNoisyResidual(t *testing.T) {
	x, e := newton(func(x float64) (float64, float64, error) {
		noise := -1e-12
		if x > 1 {
			noise = 1e-12
		}
		return x - 1 + noise, 1, nil
	}, 3.0)
	nearValue(t, mustValue(t, x, e), 1, 4e-12)
}

func TestNewtonErrors(t *testing.T) {
	for _, f := range []func(float64) (float64, float64, error){
		func(float64) (float64, float64, error) { return 1, 0, nil },
		func(x float64) (float64, float64, error) { return x*x + 1, 2 * x, nil },
		func(float64) (float64, float64, error) { return 1e300, math.SmallestNonzeroFloat64, nil },
	} {
		_, e := newton(f, 0.5)
		if !errors.Is(e, ErrNoConvergence) {
			t.Fatal(e)
		}
	}
	want := &NoValueError{"t"}
	_, e := newton(func(float32) (float32, float32, error) { return 0, 0, want }, float32(1))
	if !errors.Is(e, want) {
		t.Fatal(e)
	}
}

func TestNewtonStepLimitAndZeroResidualBeforeSlope(t *testing.T) {
	calls := 0
	_, e := newton(func(float64) (float64, float64, error) { calls++; return 1, 1, nil }, 1.0)
	if calls != 50 || !errors.Is(e, ErrNoConvergence) {
		t.Fatal(calls, e)
	}
	x, e := newton(func(float64) (float64, float64, error) { return 0, 0, nil }, 0.0)
	if mustValue(t, x, e) != 0 {
		t.Fatal(x)
	}
}
