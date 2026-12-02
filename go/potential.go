package teos10

// PtFromT solves g_t(sa, pt, pRef)=g_t(sa, t, p) for pt in degrees C.
// Inputs are sa in g/kg, t in degrees C, and p and pRef in dbar.
// Errors: InvalidInputError (sa, t, p, p_ref in order), NoValueError
// (nonfinite result), NoConvergenceError (failed Newton iteration).
func PtFromT[T Float](sa, t, p, pRef T) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p_ref", pRef); e != nil {
		return 0, e
	}
	target := gibbsUnchecked(0, 1, 0, sa, t, p)
	root, e := newton(func(x T) (T, T, error) {
		return gibbsUnchecked(0, 1, 0, sa, x, pRef) - target, gibbsUnchecked(0, 2, 0, sa, x, pRef), nil
	}, t)
	if e != nil {
		return 0, e
	}
	return value(root)
}

// Pt0FromT solves the PtFromT entropy equation at zero reference pressure,
// returning degrees C from sa (g/kg), t (degrees C), and p (dbar).
// Errors: InvalidInputError (sa, t, p in order), NoValueError,
// NoConvergenceError, as in PtFromT.
func Pt0FromT[T Float](sa, t, p T) (T, error) { return PtFromT(sa, t, p, 0) }
