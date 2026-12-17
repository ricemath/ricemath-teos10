package teos10

// FrazilRatiosAdiabatic returns dSA/dCT, dSA/dP and dCT/dP for adiabatic frazil ice. sa is g/kg above 0, p is dbar and wIh is the ice fraction in [0, 1).
func FrazilRatiosAdiabatic[T Float](sa, p, wIh T) (T, T, T, error) {
	if err := firstErr(checkPositive("sa", sa), checkNonNegative("p", p)); err != nil {
		return 0, 0, 0, err
	}
	if isNaN(wIh) || wIh < 0 || wIh >= 1 {
		return 0, 0, 0, &InvalidInputError{"w_ih", "must be at least 0 and below 1"}
	}
	t, e1 := TFreezing(sa, p)
	tS, e2 := TFreezingDsa(sa, p)
	tP, e3 := TFreezingDp(sa, p)
	if err := firstErr(e1, e2, e3); err != nil {
		return 0, 0, 0, err
	}
	perSa, perP := frazilMixtureRates(sa, t, p, wIh, tS, tP)
	dsaDp := -perP / perSa
	dCT, err := CtFreezingFirstDerivatives(sa, p)
	if err != nil {
		return 0, 0, 0, err
	}
	dctDp := T(dCT[0]*dsaDp) + dCT[1]
	ratio, e1 := value(dsaDp / dctDp)
	dsaOut, e2 := value(dsaDp)
	dctOut, e3 := value(dctDp)
	if err = firstErr(e1, e2, e3); err != nil {
		return 0, 0, 0, err
	}
	return ratio, dsaOut, dctOut, nil
}

// FrazilProperties returns liquid SA (g/kg), CT (degrees C) and the ice mass fraction. saBulk is g/kg above 0, hBulk is J/kg and p is dbar.
func FrazilProperties[T Float](saBulk, hBulk, p T) (T, T, T, error) {
	return frazilBulk(saBulk, hBulk, p, "h_bulk", false)
}

// FrazilPropertiesPotential is FrazilProperties with hPotBulk the potential enthalpy at 0 dbar, J/kg.
func FrazilPropertiesPotential[T Float](saBulk, hPotBulk, p T) (T, T, T, error) {
	return frazilBulk(saBulk, hPotBulk, p, "h_pot_bulk", true)
}

func frazilBulk[T Float](saBulk, heat, p T, name string, pot bool) (T, T, T, error) {
	err := firstErr(checkPositive("sa_bulk", saBulk), checkFinite(name, heat), checkNonNegative("p", p))
	if err != nil {
		return 0, 0, 0, err
	}
	ctFreeze, err := CtFreezing(saBulk, p)
	if err != nil {
		return 0, 0, 0, err
	}
	hFreeze, err := frazilFreezeHeat(saBulk, ctFreeze, p, pot)
	if err != nil {
		return 0, 0, 0, err
	}
	if heat >= hFreeze {
		return frazilWarm(saBulk, heat, p, pot)
	}
	guess := frazilGuess(hFreeze - heat)
	return frazilSolved(saBulk, heat, p, guess, func(sa T) (T, T, T, T, error) {
		return frazilParts(sa, p, pot)
	})
}

func frazilFreezeHeat[T Float](sa, ct, p T, pot bool) (T, error) {
	if pot {
		return T(T(Cp0) * ct), nil
	}
	return Enthalpy(sa, ct, p)
}

func frazilWarm[T Float](sa, heat, p T, pot bool) (T, T, T, error) {
	var ct T
	var err error
	if pot {
		ct, err = value(heat / T(Cp0))
	} else {
		ct, err = CtFromEnthalpy(sa, heat, p)
	}
	if err != nil {
		return 0, 0, 0, err
	}
	return sa, ct, 0, nil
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

func frazilParts[T Float](sa, p T, pot bool) (T, T, T, T, error) {
	t, e1 := TFreezing(sa, p)
	tS, e2 := TFreezingDsa(sa, p)
	ct, e3 := CtFreezing(sa, p)
	if err := firstErr(e1, e2, e3); err != nil {
		return 0, 0, 0, 0, err
	}
	if pot {
		return frazilPotentialNumbers(sa, t, tS, ct, p)
	}
	h, e1 := Enthalpy(sa, ct, p)
	hIh, e2 := EnthalpyIce(t, p)
	if err := firstErr(e1, e2); err != nil {
		return 0, 0, 0, 0, err
	}
	tAbs := T(T0) + t
	inner := gibbsUnchecked(1, 1, 0, sa, t, p) + T(gibbsUnchecked(0, 2, 0, sa, t, p)*tS)
	hS := gibbsUnchecked(1, 0, 0, sa, t, p) - T(tAbs*inner)
	ihS := T(((-tAbs) * gibbsIceUnchecked(2, 0, t, p)) * tS)
	return h, hIh, hS, ihS, nil
}

func frazilPotentialNumbers[T Float](sa, t, tS, ct, p T) (T, T, T, T, error) {
	pt0, e1 := Pt0FromTIce(t, p)
	dCT, e2 := CtFreezingFirstDerivatives(sa, p)
	hIh, e3 := PotEnthalpyIceFreezing(sa, p)
	if err := firstErr(e1, e2, e3); err != nil {
		return 0, 0, 0, 0, err
	}
	absT := T(T0) + pt0
	ihS := T(((-absT) * gibbsIceUnchecked(2, 0, t, p)) * tS)
	return T(T(Cp0) * ct), hIh, T(T(Cp0) * dCT[0]), ihS, nil
}
