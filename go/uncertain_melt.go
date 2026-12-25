package teos10

import "math"

// Uncertain forms of CtFreezingFirstDerivatives, GeostrophicVelocity, MeltingIceIntoSeawater,
// MeltingIceSaCtRatio and MeltingIceEquilibriumSaCtRatio, with the derivatives of
// src/freezing.rs and src/geostrophy.rs.

// ctFreezingFirstGrad gives the gradient [sa, p] of output k of CtFreezingFirstDerivatives.
func ctFreezingFirstGrad(k int) gradFn {
	return func(v []float64, _ []bool) ([]float64, error) {
		sa, p := v[0], v[1]
		if sa <= 0 {
			return nil, &UnavailableError{"sa: the slope of the derivative is infinite at sa = 0"}
		}
		s, pt, err := freezeState(sa, p, true)
		if err != nil {
			return nil, err
		}
		d, dpv := freezeTerms(s)
		cs := &ctState{state: *s, pt: pt}
		a := cs.bigPt()
		thermal := s.g(0, 2, 0)
		dtDs := s.saD().mul(s.g(2, 0, 0)).div(d)
		saline := cs.gSurfaceS().sub(a.mul(s.g(1, 1, 0)))
		var o dual
		if k == 0 {
			o = saline.sub(a.mul(thermal).mul(dtDs)).div(dk(Cp0))
		} else {
			o = a.neg().mul(s.g(0, 1, 1).add(thermal.mul(dpv.neg().div(d)))).div(dk(Cp0))
		}
		return []float64{o.d[0], o.d[2]}, nil
	}
}

func ctFreezingFirstSpecs() []spec {
	out := make([]spec, 2)
	for k := range out {
		out[k] = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: ctFreezingFirstGrad(k)}
	}
	return out
}

// CtFreezingFirstDerivativesU gives the two outputs [CT_SA, CT_p] on the freezing curve with their standard deviations.
func CtFreezingFirstDerivativesU[T Float](sa, p Measured[T]) ([]Uncertain[T], error) {
	plain, err := CtFreezingFirstDerivatives(sa.Value, p.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	sp := ctFreezingFirstSpecs()
	return perOutput(2, func(k int) (Uncertain[T], error) { return uOne(sp[k], plain[k], nil, sa, p) })
}

// CtFreezingFirstDerivativesPropagate gives the two outputs with standard deviation and gradient for [sa, p].
func CtFreezingFirstDerivativesPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	sp := ctFreezingFirstSpecs()
	var plain [2]T
	var err error
	if len(value) == 2 {
		plain, err = CtFreezingFirstDerivatives(value[0], value[1])
	}
	return perOutput(2, func(k int) (Uncertain[T], error) { return propOne(sp[k], plain[k], err, value, stdDev, correlation) })
}

func geostrophicGrad(v []float64, _ []bool) ([]float64, error) {
	a, b, d, lat := v[0], v[1], v[2], v[3]
	f, err := Coriolis(lat)
	if err != nil {
		return nil, &PlainError{err}
	}
	df := 2 * earthOmega * math.Cos(lat*(math.Pi/180)) * (math.Pi / 180)
	if f == 0 {
		return nil, &UnavailableError{"lat: the slope is infinite at the latitude 0"}
	}
	vel := (b - a) / (f * d)
	return []float64{-1.0 / (f * d), 1.0 / (f * d), -vel / d, -vel * df / f}, nil
}

var (
	specGeostrophic = spec{names: []string{"strf_a", "strf_b", "distance", "lat"}, limited: []bool{false, false, true, false}, grad: geostrophicGrad}
	geoUpper        = []float64{nan, nan, nan, 90}
	geoAbs          = []bool{false, false, false, true}
)

// GeostrophicVelocityU gives GeostrophicVelocity with its standard deviation.
func GeostrophicVelocityU[T Float](strfA, strfB, distance, lat Measured[T]) (Uncertain[T], error) {
	x, err := GeostrophicVelocity(strfA.Value, strfB.Value, distance.Value, lat.Value)
	o, err := uOne(specGeostrophic, x, err, strfA, strfB, distance, lat)
	return addUpper(o, err, []T{strfA.Value, strfB.Value, distance.Value, lat.Value},
		[]T{strfA.StdDev, strfB.StdDev, distance.StdDev, lat.StdDev}, geoUpper, geoAbs, specGeostrophic.names)
}

// GeostrophicVelocityPropagate gives GeostrophicVelocity with standard deviation and gradient for [strf_a, strf_b, distance, lat].
func GeostrophicVelocityPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	var x T
	var err error
	if len(value) == 4 {
		x, err = GeostrophicVelocity(value[0], value[1], value[2], value[3])
	}
	o, err := propOne(specGeostrophic, x, err, value, stdDev, correlation)
	return addUpper(o, err, value, stdDev, geoUpper, geoAbs, specGeostrophic.names)
}

// iceEnthalpyD gives the ice enthalpy with its derivatives by t and by p (per dbar).
func iceEnthalpyD(t, p float64) (h, ht, hp float64, err error) {
	h, err = EnthalpyIce(t, p)
	if err != nil {
		return 0, 0, 0, &PlainError{err}
	}
	ht = -(T0 + t) * iceGibbs64(2, 0, t, p)
	hp = DbarToPa * (iceGibbs64(0, 1, t, p) - (T0+t)*iceGibbs64(1, 1, t, p))
	return h, ht, hp, nil
}

// meltingRatioGrad gives the gradient [sa, ct, p, t_ih] of MeltingIceSaCtRatio.
func meltingRatioGrad(v []float64, _ []bool) ([]float64, error) {
	sa, ct, p, tIh := v[0], v[1], v[2], v[3]
	s, err := stateCT([]float64{sa, ct, p}, []bool{true, true, true})
	if err != nil {
		return nil, err
	}
	saD := dual{sa, [3]float64{1, 0, 0}}
	h := enthalpyD(s)
	hCt := dk(Cp0).mul(dk(T0).add(s.t)).div(s.bigPt())
	hSa := s.g(1, 0, 0).sub(dk(T0).add(s.t).mul(s.gSurfaceS()).div(s.bigPt()))
	hice, hiceT, hiceP, err := iceEnthalpyD(tIh, p)
	if err != nil {
		return nil, err
	}
	hIh := dual{hice, [3]float64{0, 0, hiceP}}
	den := h.sub(hIh).sub(saD.mul(hSa))
	r := saD.mul(hCt).div(den)
	return []float64{r.d[0], r.d[1], r.d[2], r.v * hiceT / den.v}, nil
}

func meltingEquilibriumGrad(v []float64, _ []bool) ([]float64, error) {
	sa, p := v[0], v[1]
	s, pt, err := freezeState(sa, p, true)
	if err != nil {
		return nil, err
	}
	ctF, err := CtFreezing(sa, p)
	if err != nil {
		return nil, &PlainError{err}
	}
	cg := ctOfState(s, pt)
	mg, err := meltingRatioGrad([]float64{sa, ctF, p, s.t.v}, nil)
	if err != nil {
		return nil, err
	}
	return []float64{mg[0] + mg[1]*cg[0] + mg[3]*s.t.d[0], mg[2] + mg[1]*cg[2] + mg[3]*s.t.d[2]}, nil
}

var (
	specMeltingRatio       = spec{names: []string{"sa", "ct", "p", "t_ih"}, limited: []bool{true, false, true, false}, grad: meltingRatioGrad}
	specMeltingEquilibrium = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: meltingEquilibriumGrad}
)

// MeltingIceSaCtRatioU gives MeltingIceSaCtRatio with its standard deviation.
func MeltingIceSaCtRatioU[T Float](sa, ct, p, tIh Measured[T]) (Uncertain[T], error) {
	x, err := MeltingIceSaCtRatio(sa.Value, ct.Value, p.Value, tIh.Value)
	return uOne(specMeltingRatio, x, err, sa, ct, p, tIh)
}

// MeltingIceSaCtRatioPropagate gives MeltingIceSaCtRatio with standard deviation and gradient for [sa, ct, p, t_ih].
func MeltingIceSaCtRatioPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	var x T
	var err error
	if len(value) == 4 {
		x, err = MeltingIceSaCtRatio(value[0], value[1], value[2], value[3])
	}
	return propOne(specMeltingRatio, x, err, value, stdDev, correlation)
}

// MeltingIceEquilibriumSaCtRatioU gives MeltingIceEquilibriumSaCtRatio with its standard deviation.
func MeltingIceEquilibriumSaCtRatioU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2plain(specMeltingEquilibrium, MeltingIceEquilibriumSaCtRatio[T], sa, p)
}

// MeltingIceEquilibriumSaCtRatioPropagate gives MeltingIceEquilibriumSaCtRatio with standard deviation and gradient for [sa, p].
func MeltingIceEquilibriumSaCtRatioPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specMeltingEquilibrium, MeltingIceEquilibriumSaCtRatio[T], value, stdDev, correlation)
}

// meltingIntoGrad gives the gradient [sa, ct, p, w_ih, t_ih] of output k of MeltingIceIntoSeawater.
func meltingIntoGrad(k int) gradFn {
	return func(v []float64, _ []bool) ([]float64, error) {
		sa, ct, p, w, tIh := v[0], v[1], v[2], v[3], v[4]
		keep := 1.0 - w
		dsaF := [5]float64{keep, 0, 0, -sa, 0}
		if k == 0 {
			return dsaF[:], nil
		}
		_, ctF, err := MeltingIceIntoSeawater(sa, ct, p, w, tIh)
		if err != nil {
			return nil, &PlainError{err}
		}
		all := []bool{true, true, true}
		hg, err := enthalpyCtGradient([]float64{sa, ct, p}, all)
		if err != nil {
			return nil, err
		}
		fg, err := enthalpyCtGradient([]float64{keep * sa, ctF, p}, all)
		if err != nil {
			return nil, err
		}
		h, err := Enthalpy(sa, ct, p)
		if err != nil {
			return nil, &PlainError{err}
		}
		hice, hiceT, hiceP, err := iceEnthalpyD(tIh, p)
		if err != nil {
			return nil, err
		}
		dhF := [5]float64{keep * hg[0], keep * hg[1], keep*hg[2] + w*hiceP, hice - h, w * hiceT}
		out := make([]float64, 5)
		for i := range out {
			dp := 0.0
			if i == 2 {
				dp = 1
			}
			out[i] = (dhF[i] - fg[0]*dsaF[i] - fg[2]*dp) / fg[1]
		}
		return out, nil
	}
}

func meltingIntoSpecs() []spec {
	out := make([]spec, 2)
	for k := range out {
		out[k] = spec{names: []string{"sa", "ct", "p", "w_ih", "t_ih"}, limited: []bool{true, false, true, true, false}, grad: meltingIntoGrad(k)}
	}
	return out
}

// MeltingIceIntoSeawaterU gives the two outputs [sa_f, ct_f] with their standard deviations.
func MeltingIceIntoSeawaterU[T Float](sa, ct, p, wIh, tIh Measured[T]) ([]Uncertain[T], error) {
	saF, ctF, err := MeltingIceIntoSeawater(sa.Value, ct.Value, p.Value, wIh.Value, tIh.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	plain := [2]T{saF, ctF}
	sp := meltingIntoSpecs()
	return perOutput(2, func(k int) (Uncertain[T], error) { return uOne(sp[k], plain[k], nil, sa, ct, p, wIh, tIh) })
}

// MeltingIceIntoSeawaterPropagate gives the two outputs with standard deviation and gradient for [sa, ct, p, w_ih, t_ih].
func MeltingIceIntoSeawaterPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	var plain [2]T
	var err error
	if len(value) == 5 {
		plain[0], plain[1], err = MeltingIceIntoSeawater(value[0], value[1], value[2], value[3], value[4])
	}
	sp := meltingIntoSpecs()
	return perOutput(2, func(k int) (Uncertain[T], error) { return propOne(sp[k], plain[k], err, value, stdDev, correlation) })
}
