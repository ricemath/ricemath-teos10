package teos10

import "math"

// newton solves a residual/slope pair using the Rust stop rule and at most 50 steps.
func newton[T Float](f func(T) (T, T, error), x T) (T, error) {
	last := T(math.MaxFloat32)
	if !is32[T]() {
		last = fromF64[T](math.MaxFloat64)
	}
	eps := T(epsilon[T]())
	near := sqrt(eps)
	stuck := &NoConvergenceError{"the Newton iteration did not meet its stop rule"}
	for range 50 {
		r, slope, e := f(x)
		if e != nil {
			return 0, e
		}
		if r == 0 {
			return x, nil
		}
		if slope == 0 {
			return 0, stuck
		}
		dx := r / slope
		if !isFinite(dx) {
			return 0, stuck
		}
		x -= dx
		size, unit := abs(dx), fmax(abs(x), T(1))
		if size <= T(T(2)*eps)*unit || (size <= near*unit && size > last*T(0.5)) {
			return x, nil
		}
		last = size
	}
	return 0, stuck
}
