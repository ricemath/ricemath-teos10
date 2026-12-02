// Package teos10 float helpers use Go math: abs is exact; sqrt is correctly rounded for
// float64 (float32 rounds the float64 result). Other transcendentals use
// algorithms that may differ from Rust libm, with float32 computed in float64;
// agreement is checked within the unchanged fixture tolerances.
package teos10

import "math"

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }
func epsilon[T Float]() float64 {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func abs[T Float](v T) T           { return T(math.Abs(float64(v))) }
func sqrt[T Float](v T) T          { return T(math.Sqrt(float64(v))) }
func exp[T Float](v T) T           { return T(math.Exp(float64(v))) }
func ln[T Float](v T) T            { return T(math.Log(float64(v))) }
//revive:disable-next-line var-naming // Match the helper name explicitly required by this row.
func ln_1p[T Float](v T) T         { return T(math.Log1p(float64(v))) }
func atan2[T Float](v, w T) T      { return T(math.Atan2(float64(v), float64(w))) }
func hypot[T Float](v, w T) T      { return T(math.Hypot(float64(v), float64(w))) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func isFinite[T Float](v T) bool   { return !isNaN(v) && !math.IsInf(float64(v), 0) }
func fmin[T Float](v, w T) T {
	if v < w {
		return v
	}
	return w
}
func fmax[T Float](v, w T) T {
	if v > w {
		return v
	}
	return w
}
func powu[T Float](v T, n uint32) T {
	r := T(1)
	for range n {
		r *= v
	}
	return r
}
func fromU32[T Float](v uint32) T { return fromF64[T](float64(v)) }
func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{name, "must be finite"}
}

func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{name, "must be finite and at least 0"}
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{name, "must be finite and greater than 0"}
}

func checkState[T Float](sa, t, p T) error {
	if e := checkNonNegative("sa", sa); e != nil {
		return e
	}
	if e := checkFinite("t", t); e != nil {
		return e
	}
	return checkNonNegative("p", p)
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{"the result is not a finite value of the type"}
}
