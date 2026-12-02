package teos10

// SrFromSp returns Ups*sp in g/kg from unitless Practical Salinity.
// Errors: InvalidInputError (nonfinite or negative sp), NoValueError (nonfinite result).
func SrFromSp[T Float](sp T) (T, error) {
	if e := checkNonNegative("sp", sp); e != nil {
		return 0, e
	}
	return value(T(Ups) * sp)
}

// SpFromSr returns sr/Ups, unitless, from Reference Salinity in g/kg.
// Errors: InvalidInputError (nonfinite or negative sr), NoValueError (nonfinite result).
func SpFromSr[T Float](sr T) (T, error) {
	if e := checkNonNegative("sr", sr); e != nil {
		return 0, e
	}
	return value(sr / T(Ups))
}

// SaFromSp returns Ups*sp+deltaSa in g/kg; sp is unitless, deltaSa in g/kg.
// Errors: InvalidInputError (sp nonfinite/negative, then delta_sa nonfinite),
// NoValueError (negative or nonfinite result).
func SaFromSp[T Float](sp, deltaSa T) (T, error) {
	if e := checkNonNegative("sp", sp); e != nil {
		return 0, e
	}
	if e := checkFinite("delta_sa", deltaSa); e != nil {
		return 0, e
	}
	sa := T(T(Ups)*sp) + deltaSa
	if sa < 0 {
		return 0, &NoValueError{"the Absolute Salinity is below 0"}
	}
	return value(sa)
}

// SpFromSa returns (sa-deltaSa)/Ups, unitless; sa and deltaSa are in g/kg.
// Errors: InvalidInputError (sa nonfinite/negative, then delta_sa nonfinite),
// NoValueError (sa-deltaSa negative or nonfinite result).
func SpFromSa[T Float](sa, deltaSa T) (T, error) {
	if e := checkNonNegative("sa", sa); e != nil {
		return 0, e
	}
	if e := checkFinite("delta_sa", deltaSa); e != nil {
		return 0, e
	}
	sr := sa - deltaSa
	if sr < 0 {
		return 0, &NoValueError{"sa minus delta_sa is below 0"}
	}
	return value(sr / T(Ups))
}
