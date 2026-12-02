package teos10

import (
	"errors"
	"math"
)

// ctTemperatures returns surface potential temperature and in-situ temperature.
func ctTemperatures[T Float](sa, ct, p T) (T, T, error) {
	pt, e := PtFromCt(sa, ct)
	if e != nil {
		return 0, 0, e
	}
	t, e := PtFromT(sa, pt, 0, p)
	return pt, t, e
}

// Rho returns 1/g_p in kg/m^3 from sa (g/kg), ct (degrees C), p (dbar).
// Errors: InvalidInputError (sa, ct, p in order), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Rho[T Float](sa, ct, p T) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	_, t, e := ctTemperatures(sa, ct, p)
	if e != nil {
		return 0, e
	}
	return value(T(1) / gibbsUnchecked(0, 0, 1, sa, t, p))
}

// Specvol returns g_p in m^3/kg from sa (g/kg), ct (degrees C), p (dbar).
// Errors: InvalidInputError (sa, ct, p in order), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Specvol[T Float](sa, ct, p T) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	_, t, e := ctTemperatures(sa, ct, p)
	if e != nil {
		return 0, e
	}
	return value(gibbsUnchecked(0, 0, 1, sa, t, p))
}

// Alpha returns -g_tp*Cp0/[g_p*(T0+pt)*g_tt] in 1/K with respect to CT.
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Alpha[T Float](sa, ct, p T) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	pt, t, e := ctTemperatures(sa, ct, p)
	if e != nil {
		return 0, e
	}
	volume := gibbsUnchecked(0, 0, 1, sa, t, p)
	mixed := gibbsUnchecked(0, 1, 1, sa, t, p)
	thermal := gibbsUnchecked(0, 2, 0, sa, t, p)
	bigPt := T(T0) + pt
	return value(T(-mixed*T(Cp0)) / T(T(volume*bigPt)*thermal))
}

// Beta returns -(g_sp+g_tp*dt)/g_p in kg/g at fixed CT, dt=[g_s(sa,pt,0)/(T0+pt)-g_st]/g_tt.
// Inputs: sa (g/kg, positive), ct (degrees C), p (dbar). Errors: InvalidInputError (positive sa before ct and p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Beta[T Float](sa, ct, p T) (T, error) {
	if e := checkNonNegative("sa", sa); e != nil {
		return 0, e
	}
	if e := checkPositive("sa", sa); e != nil {
		return 0, e
	}
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	pt, t, e := ctTemperatures(sa, ct, p)
	if e != nil {
		return 0, e
	}
	volume := gibbsUnchecked(0, 0, 1, sa, t, p)
	mixed := gibbsUnchecked(0, 1, 1, sa, t, p)
	thermal := gibbsUnchecked(0, 2, 0, sa, t, p)
	salinePressure := gibbsUnchecked(1, 0, 1, sa, t, p)
	salineTemp := gibbsUnchecked(1, 1, 0, sa, t, p)
	salineSurface := gibbsUnchecked(1, 0, 0, sa, pt, 0)
	bigPt := T(T0) + pt
	dtDsa := (salineSurface/bigPt - salineTemp) / thermal
	return value(-(salinePressure + T(mixed*dtDsa)) / volume)
}

// SoundSpeed returns g_p*sqrt[g_tt/(g_tp*g_tp-g_tt*g_pp)] in m/s.
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result or square root).
func SoundSpeed[T Float](sa, ct, p T) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	_, t, e := ctTemperatures(sa, ct, p)
	if e != nil {
		return 0, e
	}
	volume := gibbsUnchecked(0, 0, 1, sa, t, p)
	thermal := gibbsUnchecked(0, 2, 0, sa, t, p)
	mixed := gibbsUnchecked(0, 1, 1, sa, t, p)
	pressure := gibbsUnchecked(0, 0, 2, sa, t, p)
	return value(volume * sqrt(thermal/(T(mixed*mixed)-T(thermal*pressure))))
}

func ctSigma[T Float](sa, ct, p T) (T, error) {
	r, e := Rho(sa, ct, p)
	if e != nil {
		return 0, e
	}
	return value(r - T(1000))
}

// Sigma0 returns Rho(sa,ct,0)-1000 in kg/m^3; sa is g/kg and ct is degrees C.
// Errors: InvalidInputError (sa then ct), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Sigma0[T Float](sa, ct T) (T, error) { return ctSigma(sa, ct, 0) }

// Sigma1 returns Rho(sa,ct,1000)-1000 in kg/m^3; sa is g/kg and ct is degrees C.
// Errors: InvalidInputError (sa then ct), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Sigma1[T Float](sa, ct T) (T, error) { return ctSigma(sa, ct, 1000) }

// Sigma2 returns Rho(sa,ct,2000)-1000 in kg/m^3; sa is g/kg and ct is degrees C.
// Errors: InvalidInputError (sa then ct), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Sigma2[T Float](sa, ct T) (T, error) { return ctSigma(sa, ct, 2000) }

// Sigma3 returns Rho(sa,ct,3000)-1000 in kg/m^3; sa is g/kg and ct is degrees C.
// Errors: InvalidInputError (sa then ct), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Sigma3[T Float](sa, ct T) (T, error) { return ctSigma(sa, ct, 3000) }

// Sigma4 returns Rho(sa,ct,4000)-1000 in kg/m^3; sa is g/kg and ct is degrees C.
// Errors: InvalidInputError (sa then ct), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Sigma4[T Float](sa, ct T) (T, error) { return ctSigma(sa, ct, 4000) }

func ctAtTemperature[T Float](sa, ct, p T, f func(T, T, T) (T, error)) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	t, e := TFromCt(sa, ct, p)
	if e != nil {
		return 0, e
	}
	v, e := f(sa, t, p)
	if e != nil {
		return 0, e
	}
	return value(v)
}

// Enthalpy returns g-(T0+t)*g_t in J/kg at t=TFromCt(sa,ct,p).
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Enthalpy[T Float](sa, ct, p T) (T, error) { return ctAtTemperature(sa, ct, p, EnthalpyT[T]) }

// InternalEnergy returns g-(T0+t)*g_t-(P0+DbarToPa*p)*g_p in J/kg at t=TFromCt(sa,ct,p).
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func InternalEnergy[T Float](sa, ct, p T) (T, error) {
	return ctAtTemperature(sa, ct, p, InternalEnergyT[T])
}

// Kappa returns (g_tp*g_tp-g_tt*g_pp)/(g_p*g_tt) in 1/Pa at t=TFromCt(sa,ct,p).
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func Kappa[T Float](sa, ct, p T) (T, error) { return ctAtTemperature(sa, ct, p, KappaT[T]) }

// AlphaOnBeta returns Alpha/Beta in g/(kg K) from sa (g/kg), ct (degrees C), p (dbar).
// Errors: InvalidInputError (sa, ct, p before positive sa), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func AlphaOnBeta[T Float](sa, ct, p T) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	a, e := Alpha(sa, ct, p)
	if e != nil {
		return 0, e
	}
	b, e := Beta(sa, ct, p)
	if e != nil {
		return 0, e
	}
	return value(a / b)
}

// SpecvolAnomStandard returns Specvol(sa,ct,p)-Specvol(Sso,0,p) in m^3/kg.
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func SpecvolAnomStandard[T Float](sa, ct, p T) (T, error) {
	v, e := Specvol(sa, ct, p)
	if e != nil {
		return 0, e
	}
	reference, e := Specvol(T(Sso), 0, p)
	if e != nil {
		return 0, e
	}
	return value(v - reference)
}

// DynamicEnthalpy returns Enthalpy(sa,ct,p)-Cp0*ct in J/kg.
// Inputs: sa (g/kg), ct (degrees C), p (dbar). Errors: InvalidInputError (sa, ct, p), NoConvergenceError (temperature solve), NoValueError (nonfinite result).
func DynamicEnthalpy[T Float](sa, ct, p T) (T, error) {
	h, e := Enthalpy(sa, ct, p)
	if e != nil {
		return 0, e
	}
	return value(h - T(T(Cp0)*ct))
}

// SaFromRho solves Rho(sa,ct,p)=rho for sa in g/kg, using a float64 Newton solve.
// Inputs: rho (kg/m^3, positive), ct (degrees C), p (dbar). Errors: InvalidInputError (rho, ct, p), NoValueError (negative root or nonfinite value), NoConvergenceError (solve).
func SaFromRho[T Float](rho, ct, p T) (T, error) {
	if e := checkPositive("rho", rho); e != nil {
		return 0, e
	}
	if e := checkFinite("ct", ct); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p", p); e != nil {
		return 0, e
	}
	r, c, pressure := float64(rho), float64(ct), float64(p)
	pure, e := Rho(0.0, c, pressure)
	if e != nil {
		return 0, e
	}
	negative := &NoValueError{"the salinity root is negative"}
	if r < pure {
		return 0, negative
	}
	if math.Float64bits(r) == math.Float64bits(pure) {
		return 0, nil
	}
	residual := func(sa float64) (float64, float64, error) {
		if sa < 0 {
			return 0, 0, negative
		}
		density, e := Rho(sa, c, pressure)
		if e != nil {
			return 0, 0, e
		}
		b, e := Beta(sa, c, pressure)
		if e != nil {
			return 0, 0, e
		}
		return density - r, density * b, nil
	}
	sa, e := newton(residual, Sso)
	if errors.Is(e, ErrNoValue) {
		reference, err := Rho(Sso, c, pressure)
		if err != nil {
			return 0, err
		}
		start := float64(Sso*(r-pure)) / (reference - pure)
		sa, e = newton(residual, start)
	}
	if e != nil {
		return 0, e
	}
	if sa < 0 {
		return 0, negative
	}
	return value(T(sa))
}

// CtMaxdensity solves Alpha(sa,ct,p)=0 in [-5,10] by float64 bisection, returning ct in degrees C.
// Inputs: sa (g/kg), p (dbar). Errors: InvalidInputError (sa then p), NoValueError (missing bracket or nonfinite value), NoConvergenceError (temperature solve or 64 bisection steps).
func CtMaxdensity[T Float](sa, p T) (T, error) {
	if e := checkNonNegative("sa", sa); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p", p); e != nil {
		return 0, e
	}
	s, pressure := float64(sa), float64(p)
	lo, hi := -5.0, 10.0
	left, e := Alpha(s, lo, pressure)
	if e != nil {
		return 0, e
	}
	right, e := Alpha(s, hi, pressure)
	if e != nil {
		return 0, e
	}
	if left == 0 {
		return value(T(lo))
	}
	if right == 0 {
		return value(T(hi))
	}
	if (left > 0) == (right > 0) {
		return 0, &NoValueError{"maximum density is not bracketed in [-5, 10]"}
	}
	for range 64 {
		mid := lo + float64((hi-lo)*0.5)
		atMid, e := Alpha(s, mid, pressure)
		if e != nil {
			return 0, e
		}
		if atMid == 0 || math.Float64bits(mid) == math.Float64bits(lo) || math.Float64bits(mid) == math.Float64bits(hi) {
			return value(T(mid))
		}
		if (atMid > 0) == (left > 0) {
			lo = mid
			left = atMid
		} else {
			hi = mid
		}
	}
	return 0, &NoConvergenceError{"maximum density bisection did not converge"}
}
