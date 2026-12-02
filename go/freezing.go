package teos10

func checkFreezing[T Float](sa, p T, positive bool) error {
	if positive {
		if e := checkPositive("sa", sa); e != nil {
			return e
		}
	} else if e := checkNonNegative("sa", sa); e != nil {
		return e
	}
	return checkNonNegative("p", p)
}

// TFreezing solves g-sa*g_s-gi=0 for air-free freezing temperature, degrees C, from sa (g/kg), p (dbar).
// Errors: InvalidInputError (sa then p), NoConvergenceError (Newton), NoValueError (nonfinite result).
func TFreezing[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, false); e != nil {
		return 0, e
	}
	return finiteResult(newton(func(x T) (T, T, error) {
		water := gibbsUnchecked(0, 0, 0, sa, x, p)
		slope := gibbsUnchecked(0, 1, 0, sa, x, p)
		if sa != 0 {
			water -= T(sa * gibbsUnchecked(1, 0, 0, sa, x, p))
			slope -= T(sa * gibbsUnchecked(1, 1, 0, sa, x, p))
		}
		return water - gibbsIceUnchecked(0, 0, x, p), slope - gibbsIceUnchecked(1, 0, x, p), nil
	}, T(0)))
}

// CtFreezing returns CtFromT(sa,TFreezing(sa,p),p), degrees C, from sa (g/kg), p (dbar).
// Errors: InvalidInputError (sa then p), NoConvergenceError, NoValueError.
func CtFreezing[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, false); e != nil {
		return 0, e
	}
	t, e := TFreezing(sa, p)
	if e != nil {
		return 0, e
	}
	return finiteResult(CtFromT(sa, t, p))
}

func freezingTerms[T Float](sa, p T) (T, T, T, error) {
	tf, e := TFreezing(sa, p)
	if e != nil {
		return 0, 0, 0, e
	}
	d := gibbsUnchecked(0, 1, 0, sa, tf, p) - gibbsIceUnchecked(1, 0, tf, p)
	dp := gibbsUnchecked(0, 0, 1, sa, tf, p) - gibbsIceUnchecked(0, 1, tf, p)
	if sa != 0 {
		d -= T(sa * gibbsUnchecked(1, 1, 0, sa, tf, p))
		dp -= T(sa * gibbsUnchecked(1, 0, 1, sa, tf, p))
	}
	return tf, d, dp, nil
}

// TFreezingDsa returns sa*g_ss/D, K/(g/kg), D=g_t-sa*g_st-gi_t at freezing.
// Inputs: positive sa (g/kg), nonnegative p (dbar). Errors: InvalidInputError (sa then p), NoConvergenceError, NoValueError.
func TFreezingDsa[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, true); e != nil {
		return 0, e
	}
	tf, d, _, e := freezingTerms(sa, p)
	if e != nil {
		return 0, e
	}
	return value(T(sa*gibbsUnchecked(2, 0, 0, sa, tf, p)) / d)
}

// TFreezingDp returns -(g_p-sa*g_sp-gi_p)/D at freezing, K/Pa, D=g_t-sa*g_st-gi_t.
// Inputs: sa (g/kg), p (dbar), nonnegative. Errors: InvalidInputError (sa then p), NoConvergenceError, NoValueError.
func TFreezingDp[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, false); e != nil {
		return 0, e
	}
	_, d, dp, e := freezingTerms(sa, p)
	if e != nil {
		return 0, e
	}
	return value(-dp / d)
}

// LatentheatMelting returns -(T0+tf)*(g_t-sa*g_st-gi_t) at freezing, J/kg.
// Inputs: sa (g/kg), p (dbar), nonnegative. Errors: InvalidInputError (sa then p), NoConvergenceError, NoValueError.
func LatentheatMelting[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, false); e != nil {
		return 0, e
	}
	tf, d, _, e := freezingTerms(sa, p)
	if e != nil {
		return 0, e
	}
	return value((T(T0) + tf) * -d)
}

// SaFreezingFromT solves g-s*g_s-gi=0 for salinity, g/kg, from t (degrees C), p (dbar).
// Errors: InvalidInputError (t then p), NoValueError (above pure-water freezing, negative or nonfinite root), NoConvergenceError.
func SaFreezingFromT[T Float](t, p T) (T, error) {
	if e := checkFinite("t", t); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p", p); e != nil {
		return 0, e
	}
	limit, e := TFreezing(T(0), p)
	if e != nil {
		return 0, e
	}
	if t > limit {
		return 0, &NoValueError{"t is above the freezing point of pure water"}
	}
	root, e := newton(func(s T) (T, T, error) {
		water := gibbsUnchecked(0, 0, 0, s, t, p) - T(s*gibbsUnchecked(1, 0, 0, s, t, p))
		return water - gibbsIceUnchecked(0, 0, t, p), -s * gibbsUnchecked(2, 0, 0, s, t, p), nil
	}, T(35.16504))
	if e != nil {
		return 0, e
	}
	if root < 0 {
		return 0, &NoValueError{"no salinity at least zero freezes at this temperature"}
	}
	return value(root)
}

func freezingEnthalpyParts[T Float](sa, ct, p T) (T, T, T, error) {
	t, e := TFromCt(sa, ct, p)
	if e != nil {
		return 0, 0, 0, e
	}
	pt, e := PtFromCt(sa, ct)
	if e != nil {
		return 0, 0, 0, e
	}
	ta, pa := T(T0)+t, T(T0)+pt
	h, e := Enthalpy(sa, ct, p)
	if e != nil {
		return 0, 0, 0, e
	}
	hc := T(T(Cp0)*ta) / pa
	hs := gibbsUnchecked(1, 0, 0, sa, t, p) - T(ta*gibbsUnchecked(1, 0, 0, sa, pt, 0))/pa
	return h, hc, hs, nil
}

func checkMelting[T Float](sa, ct, p T) error {
	if e := checkPositive("sa", sa); e != nil {
		return e
	}
	if e := checkFinite("ct", ct); e != nil {
		return e
	}
	return checkNonNegative("p", p)
}

// MeltingIceSaCtRatio returns sa*h_ct/(h-h_ih-sa*h_sa), (g/kg)/K.
// Inputs: positive sa (g/kg), ct (degrees C), nonnegative p (dbar), tIh (degrees C).
// Errors: InvalidInputError (sa, ct, p, t_ih), NoConvergenceError (inversions), NoValueError (nonfinite result).
func MeltingIceSaCtRatio[T Float](sa, ct, p, tIh T) (T, error) {
	if e := checkMelting(sa, ct, p); e != nil {
		return 0, e
	}
	if e := checkFinite("t_ih", tIh); e != nil {
		return 0, e
	}
	h, hc, hs, e := freezingEnthalpyParts(sa, ct, p)
	if e != nil {
		return 0, e
	}
	hi, e := EnthalpyIce(tIh, p)
	if e != nil {
		return 0, e
	}
	return value(T(sa*hc) / (h - hi - T(sa*hs)))
}

// MeltingIceEquilibriumSaCtRatio returns MeltingIceSaCtRatio at freezing, (g/kg)/K, from sa (g/kg), p (dbar).
// Errors: InvalidInputError (positive sa then nonnegative p), NoConvergenceError, NoValueError.
func MeltingIceEquilibriumSaCtRatio[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, true); e != nil {
		return 0, e
	}
	tf, e := TFreezing(sa, p)
	if e != nil {
		return 0, e
	}
	cf, e := CtFromT(sa, tf, p)
	if e != nil {
		return 0, e
	}
	return MeltingIceSaCtRatio(sa, cf, p, tf)
}

// MeltingIceIntoSeawater returns sa_f=(1-wIh)*sa (g/kg), ct_f (degrees C) solving h(sa_f,ct_f,p)=(1-wIh)*h+wIh*h_ih.
// Inputs: positive sa (g/kg), ct (degrees C), nonnegative p (dbar), wIh in [0,1), tIh (degrees C).
// Errors: InvalidInputError (sa, ct, p, w_ih, t_ih), NoConvergenceError, NoValueError (nonfinite result).
func MeltingIceIntoSeawater[T Float](sa, ct, p, wIh, tIh T) (T, T, error) {
	if e := checkMelting(sa, ct, p); e != nil {
		return 0, 0, e
	}
	if isNaN(wIh) || wIh < 0 || wIh >= 1 {
		return 0, 0, &InvalidInputError{"w_ih", "must be at least 0 and below 1"}
	}
	if e := checkFinite("t_ih", tIh); e != nil {
		return 0, 0, e
	}
	keep := T(1) - wIh
	sf := keep * sa
	h, e := Enthalpy(sa, ct, p)
	if e != nil {
		return 0, 0, e
	}
	hi, e := EnthalpyIce(tIh, p)
	if e != nil {
		return 0, 0, e
	}
	hf := T(keep*h) + T(wIh*hi)
	cf, e := newton(func(x T) (T, T, error) {
		h, hc, _, err := freezingEnthalpyParts(sf, x, p)
		if err != nil {
			return 0, 0, err
		}
		return h - hf, hc, nil
	}, ct)
	if e != nil {
		return 0, 0, e
	}
	sf, e = value(sf)
	if e != nil {
		return 0, 0, e
	}
	cf, e = value(cf)
	if e != nil {
		return 0, 0, e
	}
	return sf, cf, nil
}

// freezingPureSaline cancels logarithmic terms analytically at zero salinity.
func freezingPureSaline[T Float](t, pt, p, a, d T) (T, T) {
	var dilution, regular T
	const sfac = .024882667558461472
	for _, c := range saline {
		switch c.i {
		case 1:
			dilution += T(T(T(c.c*sfac*.5)*powu(T(t*T(.025)), c.j)) * powu(T(p*T(1e-4)), c.k))
		case 2:
			surface := T(0)
			if c.k == 0 {
				surface = 1
			}
			regular += T(T(T(c.c*sfac)*powu(T(pt*T(.025)), c.j)) * surface)
			if c.j > 0 {
				regular -= T(T(T(a*T(c.c*sfac*.025*float64(c.j)))*powu(T(t*T(.025)), c.j-1)) * powu(T(p*T(1e-4)), c.k))
			}
		}
	}
	return dilution / d, regular
}

// CtFreezingFirstDerivatives returns [dCT/dSA,dCT/dp], K/(g/kg), K/Pa, by the entropy and enthalpy chain rule.
// With a=T0+pt, derivatives are [(g_s0-a*g_st-a*g_tt*tf_sa)/Cp0, -a*(g_tp+g_tt*tf_p)/Cp0].
// Inputs: nonnegative sa (g/kg), p (dbar); the pure-water salinity limit is analytic.
// Errors: InvalidInputError (sa then p), NoConvergenceError, NoValueError (nonfinite derivatives).
func CtFreezingFirstDerivatives[T Float](sa, p T) ([2]T, error) {
	if e := checkFreezing(sa, p, false); e != nil {
		return [2]T{}, e
	}
	t, d, _, e := freezingTerms(sa, p)
	if e != nil {
		return [2]T{}, e
	}
	pt, e := Pt0FromT(sa, t, p)
	if e != nil {
		return [2]T{}, e
	}
	a := T(T0) + pt
	thermal := gibbsUnchecked(0, 2, 0, sa, t, p)
	var dt, solute T
	if sa == 0 {
		dt, solute = freezingPureSaline(t, pt, p, a, d)
	} else {
		dt, e = TFreezingDsa(sa, p)
		if e != nil {
			return [2]T{}, e
		}
		solute = gibbsUnchecked(1, 0, 0, sa, pt, 0) - T(a*gibbsUnchecked(1, 1, 0, sa, t, p))
	}
	ds := (solute - T(T(a*thermal)*dt)) / T(Cp0)
	pressure, e := TFreezingDp(sa, p)
	if e != nil {
		return [2]T{}, e
	}
	dp := T(-a*(gibbsUnchecked(0, 1, 1, sa, t, p)+T(thermal*pressure))) / T(Cp0)
	ds, e = value(ds)
	if e != nil {
		return [2]T{}, e
	}
	dp, e = value(dp)
	if e != nil {
		return [2]T{}, e
	}
	return [2]T{ds, dp}, nil
}

// SaFreezingFromCt solves CtFreezing(s,p)=ct for s, g/kg, from ct (degrees C), p (dbar).
// CT within 64*epsilon*(T0+abs(limit)) of pure-water freezing returns zero.
// Errors: InvalidInputError (ct then p), NoValueError (above limit, negative or nonfinite root), NoConvergenceError.
func SaFreezingFromCt[T Float](ct, p T) (T, error) {
	if e := checkFinite("ct", ct); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p", p); e != nil {
		return 0, e
	}
	limit, e := CtFreezing(T(0), p)
	if e != nil {
		return 0, e
	}
	slack := T(T(64)*T(epsilon[T]())) * (T(T0) + abs(limit))
	if ct > limit+slack {
		return 0, &NoValueError{"ct is above pure-water freezing"}
	}
	if ct >= limit-slack {
		return 0, nil
	}
	root, e := newton(func(s T) (T, T, error) {
		q := fmax(s, T(0))
		derivative, err := CtFreezingFirstDerivatives(q, p)
		if err != nil {
			return 0, 0, err
		}
		slope := derivative[0]
		c, err := CtFreezing(q, p)
		if err != nil {
			return 0, 0, err
		}
		return c - ct + T((s-q)*slope), slope, nil
	}, T(35.16504))
	if e != nil {
		return 0, e
	}
	if root < 0 {
		return 0, &NoValueError{"negative freezing salinity"}
	}
	return value(root)
}

// PressureFreezingCt solves CtFreezing(sa,p)=ct for p, dbar, from sa (g/kg), ct (degrees C), with Newton in p/1e4.
// CT within 64*epsilon*(T0+abs(limit)) of surface freezing returns zero.
// Errors: InvalidInputError (sa then ct), NoValueError (above limit, negative or nonfinite root), NoConvergenceError.
func PressureFreezingCt[T Float](sa, ct T) (T, error) {
	if e := checkSurface(sa, ct, "ct"); e != nil {
		return 0, e
	}
	limit, e := CtFreezing(sa, T(0))
	if e != nil {
		return 0, e
	}
	slack := T(T(64)*T(epsilon[T]())) * (T(T0) + abs(limit))
	if ct > limit+slack {
		return 0, &NoValueError{"ct is above surface freezing"}
	}
	if ct >= limit-slack {
		return 0, nil
	}
	scale := T(1e4)
	root, e := newton(func(u T) (T, T, error) {
		q := fmax(u, T(0))
		derivative, err := CtFreezingFirstDerivatives(sa, q*scale)
		if err != nil {
			return 0, 0, err
		}
		slope := T(derivative[1]*scale) * scale
		c, err := CtFreezing(sa, q*scale)
		if err != nil {
			return 0, 0, err
		}
		return c - ct + T((u-q)*slope), slope, nil
	}, T(0))
	if e != nil {
		return 0, e
	}
	root *= scale
	if root < T(-1e-6) {
		return 0, &NoValueError{"negative freezing pressure"}
	}
	return value(fmax(root, T(0)))
}

// PotEnthalpyIceFreezing returns EnthalpyIce(Pt0FromTIce(TFreezing(sa,p),p),0), J/kg.
// Inputs: nonnegative sa (g/kg), p (dbar). Errors: InvalidInputError (sa then p), NoConvergenceError, NoValueError.
func PotEnthalpyIceFreezing[T Float](sa, p T) (T, error) {
	if e := checkFreezing(sa, p, false); e != nil {
		return 0, e
	}
	t, e := TFreezing(sa, p)
	if e != nil {
		return 0, e
	}
	pt, e := Pt0FromTIce(t, p)
	if e != nil {
		return 0, e
	}
	return EnthalpyIce(pt, 0)
}
