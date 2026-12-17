package teos10

import "cmp"

// FrazilRatiosAdiabatic returns dSA/dCT, dSA/dP and dCT/dP for adiabatic frazil ice. sa is g/kg above 0, p is dbar and wIh is the ice fraction in [0, 1).
func FrazilRatiosAdiabatic[T Float](sa, p, wIh T) (T, T, T, error) {
	if err := cmp.Or(checkPositive("sa", sa), checkNonNegative("p", p)); err != nil {
		return 0, 0, 0, err
	}
	if isNaN(wIh) || wIh < 0 || wIh >= 1 {
		return 0, 0, 0, &InvalidInputError{"w_ih", "must be at least 0 and below 1"}
	}
	t, e1 := TFreezing(sa, p)
	tS, e2 := TFreezingDsa(sa, p)
	tP, e3 := TFreezingDp(sa, p)
	dCT, e4 := CtFreezingFirstDerivatives(sa, p)
	if err := cmp.Or(e1, e2, e3, e4); err != nil {
		return 0, 0, 0, err
	}
	keep := T(1) - wIh
	eta, etaS := -gibbsUnchecked(0, 1, 0, sa, t, p), -gibbsUnchecked(1, 1, 0, sa, t, p)
	etaT, etaP := -gibbsUnchecked(0, 2, 0, sa, t, p), -gibbsUnchecked(0, 1, 1, sa, t, p)
	ice, iceT := -gibbsIceUnchecked(1, 0, t, p), -gibbsIceUnchecked(2, 0, t, p)
	iceP := -gibbsIceUnchecked(1, 1, t, p)
	perSa := T(((ice-eta)*keep)/sa) + T(keep*(etaS+T(etaT*tS))) + T(T(wIh*iceT)*tS)
	perP := T(keep*(etaP+T(etaT*tP))) + T(wIh*(iceP+T(iceT*tP)))
	dsaDp := -perP / perSa
	dctDp := T(dCT[0]*dsaDp) + dCT[1]
	ratio, e1 := value(dsaDp / dctDp)
	dsaOut, e2 := value(dsaDp)
	dctOut, e3 := value(dctDp)
	if err := cmp.Or(e1, e2, e3); err != nil {
		return 0, 0, 0, err
	}
	return ratio, dsaOut, dctOut, nil
}

// FrazilProperties returns liquid SA (g/kg), CT (degrees C) and the ice mass fraction.
func FrazilProperties[T Float](saBulk, hBulk, p T) (T, T, T, error) {
	return frazilBulk(saBulk, hBulk, p, "h_bulk", false)
}

// FrazilPropertiesPotential is FrazilProperties with hPotBulk the potential enthalpy at 0 dbar, J/kg.
func FrazilPropertiesPotential[T Float](saBulk, hPotBulk, p T) (T, T, T, error) {
	return frazilBulk(saBulk, hPotBulk, p, "h_pot_bulk", true)
}

func frazilBulk[T Float](saBulk, heat, p T, name string, pot bool) (T, T, T, error) {
	if err := cmp.Or(checkPositive("sa_bulk", saBulk), checkFinite(name, heat), checkNonNegative("p", p)); err != nil {
		return 0, 0, 0, err
	}
	ctFreeze, e1 := CtFreezing(saBulk, p)
	hFreeze, e2 := T(T(Cp0)*ctFreeze), error(nil)
	if !pot {
		hFreeze, e2 = Enthalpy(saBulk, ctFreeze, p)
	}
	if err := cmp.Or(e1, e2); err != nil {
		return 0, 0, 0, err
	}
	if heat >= hFreeze { // no ice
		if pot {
			ct, err := value(heat / T(Cp0))
			return saBulk, ct, 0, err
		}
		ct, err := CtFromEnthalpy(saBulk, heat, p)
		return saBulk, ct, 0, err
	}
	w, err := newton(func(w T) (T, T, error) {
		keep := T(1) - w
		h, hIh, hS, ihS, err := frazilParts(saBulk/keep, p, pot)
		sa := saBulk / keep
		slope := (hIh - h) + T(sa*hS) + T(T((w*sa)/keep)*ihS)
		return T(keep*h) + T(w*hIh) - heat, slope, err
	}, fmax(fmin((hFreeze-heat)/T(3.34e5), T(0.9)), 0))
	if err != nil {
		return 0, 0, 0, err
	}
	if isNaN(w) || w < 0 || w >= 1 {
		return 0, 0, 0, &NoValueError{"no ice mass fraction in [0, 1) has this enthalpy"}
	}
	sa, err := value(saBulk / (T(1) - w))
	if err != nil {
		return 0, 0, 0, err
	}
	ct, err := CtFreezing(sa, p)
	return sa, ct, w, err
}

// frazilParts returns the water and ice enthalpies at freezing and their slopes in SA.
func frazilParts[T Float](sa, p T, pot bool) (h, hIh, hS, ihS T, err error) {
	t, e1 := TFreezing(sa, p)
	tS, e2 := TFreezingDsa(sa, p)
	ct, e3 := CtFreezing(sa, p)
	if err = cmp.Or(e1, e2, e3); err != nil {
		return
	}
	if pot {
		pt0, e1 := Pt0FromTIce(t, p)
		dCT, e2 := CtFreezingFirstDerivatives(sa, p)
		hIh, e3 = PotEnthalpyIceFreezing(sa, p)
		ihS = T(((-(T(T0) + pt0)) * gibbsIceUnchecked(2, 0, t, p)) * tS)
		return T(T(Cp0) * ct), hIh, T(T(Cp0) * dCT[0]), ihS, cmp.Or(e1, e2, e3)
	}
	h, e1 = Enthalpy(sa, ct, p)
	hIh, e2 = EnthalpyIce(t, p)
	tAbs := T(T0) + t
	inner := gibbsUnchecked(1, 1, 0, sa, t, p) + T(gibbsUnchecked(0, 2, 0, sa, t, p)*tS)
	hS = gibbsUnchecked(1, 0, 0, sa, t, p) - T(tAbs*inner)
	ihS = T(((-tAbs) * gibbsIceUnchecked(2, 0, t, p)) * tS)
	return h, hIh, hS, ihS, cmp.Or(e1, e2)
}
