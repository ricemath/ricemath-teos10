package teos10

// FrazilRatiosAdiabatic returns dSA/dCT, dSA/dP and dCT/dP for an adiabatic pressure change of seawater with frazil ice.
// Units are (g/kg)/K, (g/kg)/Pa and K/Pa. sa is the liquid Absolute Salinity in g/kg (greater than 0), p is dbar (at least 0) and wIh is the ice mass fraction in [0, 1).
// The liquid stays at freezing, the mixture entropy is constant and (1-wIh)*sa is constant. Air-free seawater.
// InvalidInputError names sa, p or w_ih. Freezing errors pass through. NoValueError means a nonfinite result.
func FrazilRatiosAdiabatic[T Float](sa, p, wIh T) (T, T, T, error) {
	if err := checkPositive("sa", sa); err != nil {
		return 0, 0, 0, err
	}
	if err := checkNonNegative("p", p); err != nil {
		return 0, 0, 0, err
	}
	if isNaN(wIh) || wIh < 0 || wIh >= 1 {
		return 0, 0, 0, &InvalidInputError{"w_ih", "must be at least 0 and below 1"}
	}
	t, err := TFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, err
	}
	tS, err := TFreezingDsa(sa, p)
	if err != nil {
		return 0, 0, 0, err
	}
	tP, err := TFreezingDp(sa, p)
	if err != nil {
		return 0, 0, 0, err
	}
	perSa, perP := frazilMixtureRates(sa, t, p, wIh, tS, tP)
	dsaDp := -perP / perSa
	dCT, err := CtFreezingFirstDerivatives(sa, p)
	if err != nil {
		return 0, 0, 0, err
	}
	dctDp := T(dCT[0]*dsaDp) + dCT[1]
	ratio, err := value(dsaDp / dctDp)
	if err != nil {
		return 0, 0, 0, err
	}
	dsaDp, err = value(dsaDp)
	if err != nil {
		return 0, 0, 0, err
	}
	dctDp, err = value(dctDp)
	if err != nil {
		return 0, 0, 0, err
	}
	return ratio, dsaDp, dctDp, nil
}

// FrazilProperties returns the liquid SA (g/kg), CT (degrees C) and ice mass fraction of a mixture.
// saBulk is salt mass per mass of seawater plus ice (g/kg, greater than 0), hBulk is the mixture enthalpy at p (J/kg, finite) and p is dbar (at least 0).
// When seawater alone is not below freezing there is no ice: the result is (saBulk, CtFromEnthalpy(saBulk, hBulk, p), 0).
// InvalidInputError names sa_bulk, h_bulk or p. NoConvergenceError means the ice fraction did not converge. NoValueError means no state exists.
func FrazilProperties[T Float](saBulk, hBulk, p T) (T, T, T, error) {
	if err := checkPositive("sa_bulk", saBulk); err != nil {
		return 0, 0, 0, err
	}
	if err := checkFinite("h_bulk", hBulk); err != nil {
		return 0, 0, 0, err
	}
	if err := checkNonNegative("p", p); err != nil {
		return 0, 0, 0, err
	}
	ctFreeze, err := CtFreezing(saBulk, p)
	if err != nil {
		return 0, 0, 0, err
	}
	hFreezing, err := Enthalpy(saBulk, ctFreeze, p)
	if err != nil {
		return 0, 0, 0, err
	}
	if hBulk >= hFreezing {
		ct, err := CtFromEnthalpy(saBulk, hBulk, p)
		if err != nil {
			return 0, 0, 0, err
		}
		return saBulk, ct, 0, nil
	}
	return frazilSolved(saBulk, hBulk, p, frazilGuess(hFreezing-hBulk), func(sa T) (T, T, T, T, error) {
		return frazilEnthalpyParts(sa, p)
	})
}

// FrazilPropertiesPotential is FrazilProperties with hPotBulk the potential enthalpy of the mixture at 0 dbar, J/kg.
// The mixture potential enthalpy is (1-wIh)*Cp0*CT + wIh*hPotIce. Without ice the result is (saBulk, hPotBulk/Cp0, 0).
// InvalidInputError names sa_bulk, h_pot_bulk or p. NoConvergenceError and NoValueError match FrazilProperties.
func FrazilPropertiesPotential[T Float](saBulk, hPotBulk, p T) (T, T, T, error) {
	if err := checkPositive("sa_bulk", saBulk); err != nil {
		return 0, 0, 0, err
	}
	if err := checkFinite("h_pot_bulk", hPotBulk); err != nil {
		return 0, 0, 0, err
	}
	if err := checkNonNegative("p", p); err != nil {
		return 0, 0, 0, err
	}
	cp0 := T(Cp0)
	ctFreeze, err := CtFreezing(saBulk, p)
	if err != nil {
		return 0, 0, 0, err
	}
	hFreezing := T(cp0 * ctFreeze)
	if hPotBulk >= hFreezing {
		ct, err := value(hPotBulk / cp0)
		if err != nil {
			return 0, 0, 0, err
		}
		return saBulk, ct, 0, nil
	}
	return frazilSolved(saBulk, hPotBulk, p, frazilGuess(hFreezing-hPotBulk), func(sa T) (T, T, T, T, error) {
		return frazilPotentialParts(sa, p, cp0)
	})
}

func frazilSolved[T Float](saBulk, target, p, guess T, parts func(T) (T, T, T, T, error)) (T, T, T, error) {
	sa, w, err := frazilIceFraction(saBulk, target, guess, parts)
	if err != nil {
		return 0, 0, 0, err
	}
	ct, err := CtFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, err
	}
	return sa, ct, w, nil
}

func frazilIceFraction[T Float](saBulk, target, w0 T, parts func(T) (T, T, T, T, error)) (T, T, error) {
	w, err := newton(func(w T) (T, T, error) {
		keep := T(1) - w
		sa := saBulk / keep
		h, hIh, hS, ihS, err := parts(sa)
		if err != nil {
			return 0, 0, err
		}
		slope := (hIh - h) + T(sa*hS) + T(T((w*sa)/keep)*ihS)
		return T(keep*h) + T(w*hIh) - target, slope, nil
	}, w0)
	if err != nil {
		return 0, 0, err
	}
	if isNaN(w) || w < 0 || w >= 1 {
		return 0, 0, &NoValueError{"no ice mass fraction in [0, 1) has this enthalpy"}
	}
	sa, err := value(saBulk / (T(1) - w))
	return sa, w, err
}

// frazilGuess is the first ice fraction from the enthalpy deficit, capped at 0.9.
func frazilGuess[T Float](deficit T) T {
	return fmax(fmin(deficit/T(3.34e5), T(0.9)), 0)
}

func frazilMixtureRates[T Float](sa, t, p, wIh, tS, tP T) (T, T) {
	keep := T(1) - wIh
	eta := -gibbsUnchecked(0, 1, 0, sa, t, p)
	etaS := -gibbsUnchecked(1, 1, 0, sa, t, p)
	etaT := -gibbsUnchecked(0, 2, 0, sa, t, p)
	etaP := -gibbsUnchecked(0, 1, 1, sa, t, p)
	ice := -gibbsIceUnchecked(1, 0, t, p)
	iceT := -gibbsIceUnchecked(2, 0, t, p)
	iceP := -gibbsIceUnchecked(1, 1, t, p)
	perSa := T(((ice-eta)*keep)/sa) + T(keep*(etaS+T(etaT*tS))) + T(T(wIh*iceT)*tS)
	perP := T(keep*(etaP+T(etaT*tP))) + T(wIh*(iceP+T(iceT*tP)))
	return perSa, perP
}

func frazilEnthalpyParts[T Float](sa, p T) (T, T, T, T, error) {
	t, err := TFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	tS, err := TFreezingDsa(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	ct, err := CtFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	h, err := Enthalpy(sa, ct, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	hIh, err := EnthalpyIce(t, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	tAbs := T(T0) + t
	g02 := gibbsUnchecked(0, 2, 0, sa, t, p)
	inner := gibbsUnchecked(1, 1, 0, sa, t, p) + T(g02*tS)
	hS := gibbsUnchecked(1, 0, 0, sa, t, p) - T(tAbs*inner)
	ihS := T(((-tAbs) * gibbsIceUnchecked(2, 0, t, p)) * tS)
	return h, hIh, hS, ihS, nil
}

func frazilPotentialParts[T Float](sa, p, cp0 T) (T, T, T, T, error) {
	t, err := TFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	tS, err := TFreezingDsa(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	pt0, err := Pt0FromTIce(t, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	dCT, err := CtFreezingFirstDerivatives(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	ct, err := CtFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	hIh, err := PotEnthalpyIceFreezing(sa, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	absT := T(T0) + pt0
	ihS := T(((-absT) * gibbsIceUnchecked(2, 0, t, p)) * tS)
	return T(cp0 * ct), hIh, T(cp0 * dCT[0]), ihS, nil
}
