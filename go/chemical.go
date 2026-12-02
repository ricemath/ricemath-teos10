package teos10

// ChemPotentialWaterT returns (g - sa*g_s)/1000 in J/g (g/1000 at sa=0).
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func ChemPotentialWaterT[T Float](sa, t, p T) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	g := gibbsUnchecked(0, 0, 0, sa, t, p)
	if sa != 0 {
		g = g - T(sa*gibbsUnchecked(1, 0, 0, sa, t, p))
	}
	return value(g / fromF64[T](1000))
}

// ChemPotentialRelativeT returns g_s in J/g. InvalidInputError checks sa, t, p,
// then positive sa; NoValueError means nonfinite output.
func ChemPotentialRelativeT[T Float](sa, t, p T) (T, error) { return chemicalDerivative(sa, t, p, 1) }

// DilutionCoefficientT returns sa*g_ss in J/g. InvalidInputError checks sa, t, p,
// then positive sa; NoValueError means nonfinite output.
func DilutionCoefficientT[T Float](sa, t, p T) (T, error) { return chemicalDerivative(sa, t, p, 2) }

func chemicalDerivative[T Float](sa, t, p T, order uint32) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	if e := checkPositive("sa", sa); e != nil {
		return 0, e
	}
	g := gibbsUnchecked(order, 0, 0, sa, t, p)
	if order == 2 {
		g = sa * g
	}
	return value(g)
}
