package teos10

// EntropyT returns -g_t in J/(kg K).
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func EntropyT[T Float](sa, t, p T) (T, error) {
	return energyValue(sa, t, p, func() T {
		return -gibbsUnchecked(0, 1, 0, sa, t, p)
	})
}

// EnthalpyT returns g-(T0+t)*g_t in J/kg.
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func EnthalpyT[T Float](sa, t, p T) (T, error) {
	return energyValue(sa, t, p, func() T {
		return gibbsUnchecked(0, 0, 0, sa, t, p) - T((T(T0)+t)*gibbsUnchecked(0, 1, 0, sa, t, p))
	})
}

// InternalEnergyT returns g-(T0+t)*g_t-(P0+DbarToPa*p)*g_p in J/kg.
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func InternalEnergyT[T Float](sa, t, p T) (T, error) {
	return energyValue(sa, t, p, func() T {
		pressure := T(P0) + T(T(DbarToPa)*p)
		return gibbsUnchecked(0, 0, 0, sa, t, p) - T((T(T0)+t)*gibbsUnchecked(0, 1, 0, sa, t, p)) - T(pressure*gibbsUnchecked(0, 0, 1, sa, t, p))
	})
}

// CpT returns -(T0+t)*g_tt in J/(kg K).
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func CpT[T Float](sa, t, p T) (T, error) {
	return energyValue(sa, t, p, func() T {
		return -(T(T0) + t) * gibbsUnchecked(0, 2, 0, sa, t, p)
	})
}

func energyValue[T Float](sa, t, p T, f func() T) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	return value(f())
}
