package teos10

// EntropyT returns -g_t in J/(kg K). Errors: InvalidInputError (sa, t, p in order), NoValueError (nonfinite result).
func EntropyT[T Float](sa, t, p T) (T, error) { return energy(sa, t, p, "entropy") }

// EnthalpyT returns g-(T0+t)*g_t in J/kg. Errors: InvalidInputError (sa, t, p in order), NoValueError (nonfinite result).
func EnthalpyT[T Float](sa, t, p T) (T, error) { return energy(sa, t, p, "h") }

// InternalEnergyT returns h-(P0+DbarToPa*p)*g_p in J/kg. Errors: InvalidInputError (sa, t, p in order), NoValueError (nonfinite result).
func InternalEnergyT[T Float](sa, t, p T) (T, error) { return energy(sa, t, p, "u") }

// CpT returns -(T0+t)*g_tt in J/(kg K). Errors: InvalidInputError (sa, t, p in order), NoValueError (nonfinite result).
func CpT[T Float](sa, t, p T) (T, error) { return energy(sa, t, p, "cp") }

func energy[T Float](sa, t, p T, property string) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	switch property {
	case "entropy":
		return value(-gibbsUnchecked(0, 1, 0, sa, t, p))
	case "cp":
		return value(-(T(T0) + t) * gibbsUnchecked(0, 2, 0, sa, t, p))
	}
	h := gibbsUnchecked(0, 0, 0, sa, t, p) - T((T(T0)+t)*gibbsUnchecked(0, 1, 0, sa, t, p))
	if property == "u" {
		h -= T((T(P0) + T(T(DbarToPa)*p)) * gibbsUnchecked(0, 0, 1, sa, t, p))
	}
	return value(h)
}
