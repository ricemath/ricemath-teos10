package teos10

const (
	airLoweringPure     = 2.4e-3
	airLoweringStandard = 1.9e-3
	airSaStandard       = 35.16504
)

// TFreezingAir returns the freezing temperature of air-saturated seawater, degrees C, from sa (g/kg), p (dbar) and saturation_fraction (0 to 1). The air lowering is the straight line in sa through 2.4 mK at 0 and 1.9 mK at 35.16504 g/kg (TEOS-10 manual section 3.33), times the fraction; with fraction 0 the result is TFreezing. Errors: InvalidInputError (sa, p, saturation_fraction in that order), NoConvergenceError, NoValueError.
func TFreezingAir[T Float](sa, p, saturationFraction T) (T, error) {
	if e := checkNonNegative("sa", sa); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p", p); e != nil {
		return 0, e
	}
	if !isFinite(saturationFraction) {
		return 0, &InvalidInputError{"saturation_fraction", "must be finite"}
	}
	if saturationFraction < 0 || saturationFraction > 1 {
		return 0, &InvalidInputError{"saturation_fraction", "must be from 0 to 1"}
	}
	free, e := TFreezing(sa, p)
	if e != nil || saturationFraction == 0 {
		return free, e
	}
	pure, standard := T(airLoweringPure), T(airLoweringStandard)
	lowering := pure + T((standard-pure)*T(sa/T(airSaStandard)))
	return value(free - T(saturationFraction*lowering))
}

// CtFreezingAir returns CtFromT(sa, TFreezingAir(sa,p,f), p), degrees C, from sa (g/kg), p (dbar) and saturation_fraction (0 to 1). With fraction 0 the result is CtFreezing. Errors: as TFreezingAir.
func CtFreezingAir[T Float](sa, p, saturationFraction T) (T, error) {
	if saturationFraction == 0 {
		return CtFreezing(sa, p)
	}
	t, e := TFreezingAir(sa, p, saturationFraction)
	if e != nil {
		return 0, e
	}
	return finiteResult(CtFromT(sa, t, p))
}
