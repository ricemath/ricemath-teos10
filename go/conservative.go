package teos10

func h0[T Float](sa, x T) T {
	return gibbsUnchecked(0, 0, 0, sa, x, 0) - T((T(T0)+x)*gibbsUnchecked(0, 1, 0, sa, x, 0))
}

func checkSurface[T Float](sa, x T, name string) error {
	if e := checkNonNegative("sa", sa); e != nil {
		return e
	}
	return checkFinite(name, x)
}

func checkConservative[T Float](sa, x, p T, name string) error {
	if e := checkSurface(sa, x, name); e != nil {
		return e
	}
	return checkNonNegative("p", p)
}

// EntropyFromPt returns -g_t(sa,pt,0), J/(kg K), from sa (g/kg), pt (degrees C).
// Errors: InvalidInputError (sa then pt), NoValueError (nonfinite result).
func EntropyFromPt[T Float](sa, pt T) (T, error) {
	if e := checkSurface(sa, pt, "pt"); e != nil {
		return 0, e
	}
	return value(-gibbsUnchecked(0, 1, 0, sa, pt, 0))
}

// PtFromEntropy solves -g_t(sa,pt,0)=entropy for pt in degrees C.
// Inputs: sa in g/kg, entropy in J/(kg K). Errors: InvalidInputError
// (sa then entropy), NoValueError, NoConvergenceError (Newton iteration).
func PtFromEntropy[T Float](sa, entropy T) (T, error) {
	if e := checkSurface(sa, entropy, "entropy"); e != nil {
		return 0, e
	}
	start := T(T0) * (exp(entropy/T(Cp0)) - T(1))
	root, e := newton(func(x T) (T, T, error) {
		return -gibbsUnchecked(0, 1, 0, sa, x, 0) - entropy, -gibbsUnchecked(0, 2, 0, sa, x, 0), nil
	}, start)
	if e != nil {
		return 0, e
	}
	return value(root)
}

// EntropyFromCt returns -g_t(sa,PtFromCt(sa,ct),0), J/(kg K).
// Inputs: sa in g/kg, ct in degrees C. Errors: InvalidInputError (sa then ct),
// NoValueError (nonfinite value), NoConvergenceError (temperature solve).
func EntropyFromCt[T Float](sa, ct T) (T, error) {
	if e := checkSurface(sa, ct, "ct"); e != nil {
		return 0, e
	}
	pt, e := PtFromCt(sa, ct)
	if e != nil {
		return 0, e
	}
	return EntropyFromPt(sa, pt)
}

// CtFromEntropy returns CtFromPt(sa,PtFromEntropy(sa,entropy)), degrees C.
// Inputs: sa in g/kg, entropy in J/(kg K). Errors: InvalidInputError
// (sa then entropy), NoValueError, NoConvergenceError (temperature solve).
func CtFromEntropy[T Float](sa, entropy T) (T, error) {
	pt, e := PtFromEntropy(sa, entropy)
	if e != nil {
		return 0, e
	}
	return CtFromPt(sa, pt)
}

// PotEnthalpyFromPt returns g-(T0+pt)*g_t at zero pressure in J/kg.
// Inputs: sa in g/kg, pt in degrees C. Errors: InvalidInputError (sa then pt),
// NoValueError (nonfinite result).
func PotEnthalpyFromPt[T Float](sa, pt T) (T, error) {
	if e := checkSurface(sa, pt, "pt"); e != nil {
		return 0, e
	}
	return value(h0(sa, pt))
}

// CtFromPt returns [g-(T0+pt)*g_t]/Cp0 at zero pressure in degrees C.
// Inputs: sa in g/kg, pt in degrees C. Errors: InvalidInputError (sa then pt),
// NoValueError (nonfinite result).
func CtFromPt[T Float](sa, pt T) (T, error) {
	if e := checkSurface(sa, pt, "pt"); e != nil {
		return 0, e
	}
	return value(h0(sa, pt) / T(Cp0))
}

// PtFromCt solves h0(sa,pt)/Cp0=ct for pt in degrees C.
// Inputs: sa in g/kg, ct in degrees C. Errors: InvalidInputError (sa then ct),
// NoValueError (nonfinite result), NoConvergenceError (Newton iteration).
func PtFromCt[T Float](sa, ct T) (T, error) {
	if e := checkSurface(sa, ct, "ct"); e != nil {
		return 0, e
	}
	cp0 := T(Cp0)
	root, e := newton(func(x T) (T, T, error) {
		return h0(sa, x)/cp0 - ct, T(-(T(T0)+x)*gibbsUnchecked(0, 2, 0, sa, x, 0)) / cp0, nil
	}, ct)
	if e != nil {
		return 0, e
	}
	return value(root)
}

// CtFromT returns h0(sa,Pt0FromT(sa,t,p))/Cp0 in degrees C.
// Inputs: sa in g/kg, t in degrees C, p in dbar. Errors: InvalidInputError
// (sa, t, p in order), NoValueError, NoConvergenceError (temperature solve).
func CtFromT[T Float](sa, t, p T) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	pt, e := Pt0FromT(sa, t, p)
	if e != nil {
		return 0, e
	}
	return CtFromPt(sa, pt)
}

// TFromCt returns PtFromT(sa,PtFromCt(sa,ct),0,p) in degrees C.
// Inputs: sa in g/kg, ct in degrees C, p in dbar. Errors: InvalidInputError
// (sa, ct, p in order), NoValueError, NoConvergenceError (temperature solve).
func TFromCt[T Float](sa, ct, p T) (T, error) {
	if e := checkConservative(sa, ct, p, "ct"); e != nil {
		return 0, e
	}
	pt, e := PtFromCt(sa, ct)
	if e != nil {
		return 0, e
	}
	return PtFromT(sa, pt, 0, p)
}

// CtFirstDerivatives returns [CT_SA,CT_pt] at zero pressure, K/(g/kg), K/K.
// The components are [g_s-(T0+pt)*g_st, -(T0+pt)*g_tt]/Cp0.
// Inputs: sa in g/kg, pt in degrees C. Errors: InvalidInputError (sa then pt),
// NoValueError, NoConvergenceError (temperature solve).
func CtFirstDerivatives[T Float](sa, pt T) ([2]T, error) {
	if e := checkSurface(sa, pt, "pt"); e != nil {
		return [2]T{}, e
	}
	v, e := CtFirstDerivativesWrtT(sa, pt, 0)
	return [2]T{v[0], v[1]}, e
}

// CtFirstDerivativesWrtT returns [CT_SA,CT_t,CT_p], K/(g/kg), K/K, K/Pa.
// With pt=Pt0FromT, components are [g_s0-(T0+pt)*g_st, -(T0+pt)*g_tt,
// -(T0+pt)*g_tp]/Cp0. SA=0 uses the right limit.
// Inputs: sa in g/kg, t in degrees C, p in dbar. Errors: InvalidInputError
// (sa, t, p in order), NoValueError, NoConvergenceError (temperature solve).
func CtFirstDerivativesWrtT[T Float](sa, t, p T) ([3]T, error) {
	if e := checkState(sa, t, p); e != nil {
		return [3]T{}, e
	}
	pt, e := Pt0FromT(sa, t, p)
	if e != nil {
		return [3]T{}, e
	}
	var salinity T
	if sa == 0 {
		a := T0 + float64(pt)
		salinity = T((gibbsUnchecked(1, 0, 0, 1e-40, float64(pt), 0) - float64(a*gibbsUnchecked(1, 1, 0, 1e-40, float64(t), float64(p)))) / Cp0)
	} else {
		salinity = (gibbsUnchecked(1, 0, 0, sa, pt, 0) - T((T(T0)+pt)*gibbsUnchecked(1, 1, 0, sa, t, p))) / T(Cp0)
	}
	factor := -(T(T0) + pt) / T(Cp0)
	result := [3]T{salinity, factor * gibbsUnchecked(0, 2, 0, sa, t, p), factor * gibbsUnchecked(0, 1, 1, sa, t, p)}
	for _, v := range result {
		if _, e := value(v); e != nil {
			return [3]T{}, e
		}
	}
	return result, nil
}

// PtFirstDerivatives returns [-CT_SA/CT_pt,1/CT_pt], K/(g/kg), K/K.
// Inputs: sa in g/kg, ct in degrees C. Errors: InvalidInputError (sa then ct),
// NoValueError, NoConvergenceError (temperature solve).
func PtFirstDerivatives[T Float](sa, ct T) ([2]T, error) {
	pt, e := PtFromCt(sa, ct)
	if e != nil {
		return [2]T{}, e
	}
	c, e := CtFirstDerivatives(sa, pt)
	if e != nil {
		return [2]T{}, e
	}
	s, e := value(-c[0] / c[1])
	if e != nil {
		return [2]T{}, e
	}
	thermal, e := value(T(1) / c[1])
	return [2]T{s, thermal}, e
}

// CtFromEnthalpy solves EnthalpyT(sa,TFromCt(sa,ct,p),p)=h for ct, degrees C.
// Inputs: sa in g/kg, h in J/kg, p in dbar. Errors: InvalidInputError
// (sa, h, p in order), NoValueError, NoConvergenceError (Newton iteration).
func CtFromEnthalpy[T Float](sa, h, p T) (T, error) {
	if e := checkConservative(sa, h, p, "h"); e != nil {
		return 0, e
	}
	root, e := newton(func(ct T) (T, T, error) {
		t, e := TFromCt(sa, ct, p)
		if e != nil {
			return 0, 0, e
		}
		enthalpy, e := EnthalpyT(sa, t, p)
		if e != nil {
			return 0, 0, e
		}
		residual := enthalpy - h
		pt, e := PtFromCt(sa, ct)
		if e != nil {
			return 0, 0, e
		}
		t, e = TFromCt(sa, ct, p)
		if e != nil {
			return 0, 0, e
		}
		slope := T(T(Cp0)*(T(T0)+t)) / (T(T0) + pt)
		return residual, slope, nil
	}, h/T(Cp0))
	if e != nil {
		return 0, e
	}
	return value(root)
}
