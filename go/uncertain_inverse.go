package teos10

import "math"

// Uncertain forms of NSquared, PotEnthalpyIceFreezing, PressureFreezingCt, PtFirstDerivatives,
// SaFreezingFromCt and SaFreezingFromT, with the derivatives of src/stability.rs,
// src/freezing.rs and src/conservative.rs: closed forms and the implicit derivative.

// nSquaredGrad gives the gradient of NSquared for [sa1, ct1, p1, sa2, ct2, p2, grav].
func nSquaredGrad(v []float64, _ []bool) ([]float64, error) {
	sa1, ct1, p1, sa2, ct2, p2, g := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	mid := []float64{(sa1 + sa2) / 2, (ct1 + ct2) / 2, (p1 + p2) / 2}
	s, err := stateCT(mid, allTrue(3))
	if err != nil {
		return nil, err
	}
	r, al, be := dk(1).div(s.g(0, 0, 1)), alphaD(s), betaD(s)
	ds, dc, dp := sa2-sa1, ct2-ct1, p2-p1
	inner := be.v*ds - al.v*dc
	x := r.v * inner
	xm := func(i int) float64 { return r.d[i]*inner + r.v*(be.d[i]*ds-al.d[i]*dc) }
	c := g * g / (dp * DbarToPa)
	return []float64{
		c * (0.5*xm(0) - r.v*be.v),
		c * (0.5*xm(1) + r.v*al.v),
		c * (0.5*xm(2) + x/dp),
		c * (0.5*xm(0) + r.v*be.v),
		c * (0.5*xm(1) - r.v*al.v),
		c * (0.5*xm(2) - x/dp),
		2 * g * x / (dp * DbarToPa),
	}, nil
}

var specNSquared = spec{
	names:   []string{"sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav"},
	limited: []bool{true, false, true, true, false, true, true},
	grad:    nSquaredGrad,
}

// NSquaredU gives NSquared with its standard deviation.
func NSquaredU[T Float](sa1, ct1, p1, sa2, ct2, p2, grav Measured[T]) (Uncertain[T], error) {
	x, err := NSquared(sa1.Value, ct1.Value, p1.Value, sa2.Value, ct2.Value, p2.Value, grav.Value)
	return uOne(specNSquared, x, err, sa1, ct1, p1, sa2, ct2, p2, grav)
}

// NSquaredPropagate gives NSquared with standard deviation and gradient for [sa1, ct1, p1, sa2, ct2, p2, grav].
func NSquaredPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	var x T
	var err error
	if len(value) == 7 {
		x, err = NSquared(value[0], value[1], value[2], value[3], value[4], value[5], value[6])
	}
	return propOne(specNSquared, x, err, value, stdDev, correlation)
}

// potEnthalpyIceFreezingGrad gives the gradient [sa, p] of the potential enthalpy of ice at the freezing point.
func potEnthalpyIceFreezingGrad(v []float64, need []bool) ([]float64, error) {
	s, _, err := freezeState(v[0], v[1], need[0])
	if err != nil {
		return nil, err
	}
	t, p := s.t.v, s.p
	pt0, err := Pt0FromTIce(t, p)
	if err != nil {
		return nil, &PlainError{err}
	}
	gtt0 := iceGibbs64(2, 0, pt0, 0.0)
	gtt := iceGibbs64(2, 0, t, p)
	gtp := DbarToPa * iceGibbs64(1, 1, t, p)
	hiceT := -(T0 + pt0) * gtt0
	return []float64{hiceT * gtt * s.t.d[0] / gtt0, hiceT * (gtt*s.t.d[2] + gtp) / gtt0}, nil
}

var specPotEnthalpyIceFreezing = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: potEnthalpyIceFreezingGrad}

// PotEnthalpyIceFreezingU gives PotEnthalpyIceFreezing with its standard deviation.
func PotEnthalpyIceFreezingU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2(specPotEnthalpyIceFreezing, PotEnthalpyIceFreezing[T], sa, p)
}

// PotEnthalpyIceFreezingPropagate gives PotEnthalpyIceFreezing with standard deviation and gradient for [sa, p].
func PotEnthalpyIceFreezingPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specPotEnthalpyIceFreezing, PotEnthalpyIceFreezing[T], value, stdDev, correlation)
}

// saFreezingFromTGrad gives the implicit derivative [t, p] of the salinity at the freezing equilibrium.
func saFreezingFromTGrad(v []float64, _ []bool) ([]float64, error) {
	t, p := v[0], v[1]
	sa, err := SaFreezingFromT(t, p)
	if err != nil {
		return nil, &PlainError{err}
	}
	if sa <= 0 {
		return nil, &UnavailableError{"t: the slope of the salinity is infinite at the salinity 0"}
	}
	gss := gibbsUnchecked(2, 0, 0, sa, t, p)
	d := gibbsUnchecked(0, 1, 0, sa, t, p) - sa*gibbsUnchecked(1, 1, 0, sa, t, p) - iceGibbs64(1, 0, t, p)
	dp := gibbsUnchecked(0, 0, 1, sa, t, p) - sa*gibbsUnchecked(1, 0, 1, sa, t, p) - iceGibbs64(0, 1, t, p)
	return []float64{d / (sa * gss), dp * DbarToPa / (sa * gss)}, nil
}

var specSaFreezingFromT = spec{names: []string{"t", "p"}, limited: []bool{false, true}, grad: saFreezingFromTGrad}

// SaFreezingFromTU gives SaFreezingFromT with its standard deviation.
func SaFreezingFromTU[T Float](t, p Measured[T]) (Uncertain[T], error) {
	return u2(specSaFreezingFromT, SaFreezingFromT[T], t, p)
}

// SaFreezingFromTPropagate gives SaFreezingFromT with standard deviation and gradient for [t, p].
func SaFreezingFromTPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specSaFreezingFromT, SaFreezingFromT[T], value, stdDev, correlation)
}

// inverseGrad gives the gradient of SaFreezingFromCt over [ct, p] or (pressure) of
// PressureFreezingCt over [sa, ct]: the implicit derivative of CtFreezing.
func inverseGrad(pressure bool) gradFn {
	return func(v []float64, _ []bool) ([]float64, error) {
		if pressure {
			sa, ct := v[0], v[1]
			p, err := PressureFreezingCt(sa, ct)
			if err != nil {
				return nil, &PlainError{err}
			}
			c, err := CtFreezingFirstDerivatives(sa, p)
			if err != nil {
				return nil, &PlainError{err}
			}
			cpd := c[1] * DbarToPa
			return []float64{-c[0] / cpd, 1.0 / cpd}, nil
		}
		ct, p := v[0], v[1]
		sa, err := SaFreezingFromCt(ct, p)
		if err != nil {
			return nil, &PlainError{err}
		}
		c, err := CtFreezingFirstDerivatives(sa, p)
		if err != nil {
			return nil, &PlainError{err}
		}
		return []float64{1.0 / c[0], -c[1] * DbarToPa / c[0]}, nil
	}
}

// clampNear decides the corner of the clamp of the inverse freezing functions at sa = 0 (or, with
// pressure, at p = 0): the margin ct - limit against two standard deviations, and the step of the
// value across the 64-epsilon slack.
func clampNear(v, u []float64, r [][]float64, pressure bool) (name string, step float64) {
	sa, p, ct := 0.0, v[1], v[0]
	if pressure {
		sa, p, ct = v[0], 0.0, v[1]
	}
	limit, err := CtFreezing(sa, p)
	if err != nil {
		return "", 0
	}
	c, err := CtFreezingFirstDerivatives(sa, p)
	if err != nil {
		return "", 0
	}
	grad, slope := []float64{1, -c[1] * DbarToPa}, c[0]
	if pressure {
		grad, slope = []float64{-c[0], 1}, c[1]*DbarToPa
	}
	if math.Abs(ct-limit) <= 2*StdFromGradient(grad, u, r) {
		slack := 64 * epsilon64 * (T0 + math.Abs(limit))
		return "ct", slack / math.Abs(slope)
	}
	return "", 0
}

const epsilon64 = 0x1p-52

// cornerApply adds the near_limit warning and the step of a corner to a result. The gradient is
// multiplied by (u + s) / u.
func cornerApply[T Float](o Uncertain[T], err error, name string, step float64) (Uncertain[T], error) {
	if err != nil || o.Err != nil || name == "" {
		return o, err
	}
	if o.Warning == nil {
		o.Warning = &Warning{WarningNearLimit, name}
	}
	before := float64(o.StdDev)
	if before > 0 && step > 0 {
		after := before + step
		o.StdDev = T(after)
		if o.Gradient != nil {
			k := after / before
			g := make([]T, len(o.Gradient))
			for i, x := range o.Gradient {
				g[i] = T(float64(x) * k)
			}
			o.Gradient = g
		}
	}
	return o, nil
}

func inverseSpec(pressure bool) spec {
	if pressure {
		return spec{names: []string{"sa", "ct"}, limited: []bool{true, false}, grad: inverseGrad(true)}
	}
	return spec{names: []string{"ct", "p"}, limited: []bool{false, true}, grad: inverseGrad(false)}
}

func inverseU[T Float](pressure bool, f func(a, b T) (T, error), a, b Measured[T]) (Uncertain[T], error) {
	o, err := u2(inverseSpec(pressure), f, a, b)
	if err != nil || (a.StdDev == 0 && b.StdDev == 0) {
		return o, err
	}
	name, step := clampNear([]float64{float64(a.Value), float64(b.Value)}, []float64{float64(a.StdDev), float64(b.StdDev)}, nil, pressure)
	return cornerApply(o, nil, name, step)
}

func inverseProp[T Float](pressure bool, f func(a, b T) (T, error), value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	o, err := prop2(inverseSpec(pressure), f, value, stdDev, correlation)
	if err != nil || !anyNonzero(stdDev) {
		return o, err
	}
	name, step := clampNear(f64s(value), f64s(stdDev), f64matrix(correlation), pressure)
	return cornerApply(o, nil, name, step)
}

// SaFreezingFromCtU gives SaFreezingFromCt with its standard deviation. Near the clamp at sa = 0 the result is a corner: the warning names ct and the step is added.
func SaFreezingFromCtU[T Float](ct, p Measured[T]) (Uncertain[T], error) {
	return inverseU(false, SaFreezingFromCt[T], ct, p)
}

// SaFreezingFromCtPropagate gives SaFreezingFromCt with standard deviation and gradient for [ct, p].
func SaFreezingFromCtPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return inverseProp(false, SaFreezingFromCt[T], value, stdDev, correlation)
}

// PressureFreezingCtU gives PressureFreezingCt with its standard deviation. Near the clamp at p = 0 the result is a corner: the warning names ct and the step is added.
func PressureFreezingCtU[T Float](sa, ct Measured[T]) (Uncertain[T], error) {
	return inverseU(true, PressureFreezingCt[T], sa, ct)
}

// PressureFreezingCtPropagate gives PressureFreezingCt with standard deviation and gradient for [sa, ct].
func PressureFreezingCtPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return inverseProp(true, PressureFreezingCt[T], value, stdDev, correlation)
}

// ptFirstGrad gives the gradient [sa, ct] of output k of PtFirstDerivatives: [PT_SA, PT_CT].
func ptFirstGrad(k int) gradFn {
	return func(v []float64, need []bool) ([]float64, error) {
		sa, ct := v[0], v[1]
		pt, pg, err := ptFromCtDerivs(sa, ct, need[0])
		if err != nil {
			return nil, err
		}
		w := []float64{sa, pt, 0}
		wn := []bool{need[0], true, false}
		c, err := CtFirstDerivativesWrtT(sa, pt, 0.0)
		if err != nil {
			return nil, &PlainError{err}
		}
		gb, err := ctFirstWrtTGradient(1)(w, wn)
		if err != nil {
			return nil, err
		}
		b := c[1]
		var d [2]float64
		if k == 0 {
			ga, err := ctFirstWrtTGradient(0)(w, wn)
			if err != nil {
				return nil, err
			}
			for i := range d {
				d[i] = -(ga[i]*b - c[0]*gb[i]) / (b * b)
			}
		} else {
			for i := range d {
				d[i] = -gb[i] / (b * b)
			}
		}
		return []float64{d[0] + d[1]*pg[0], d[1] * pg[1]}, nil
	}
}

func ptFirstSpecs() []spec {
	out := make([]spec, 2)
	for k := range out {
		out[k] = spec{names: []string{"sa", "ct"}, limited: []bool{true, false}, grad: ptFirstGrad(k)}
	}
	return out
}

// PtFirstDerivativesU gives the two outputs [PT_SA, PT_CT] with their standard deviations.
func PtFirstDerivativesU[T Float](sa, ct Measured[T]) ([]Uncertain[T], error) {
	plain, err := PtFirstDerivatives(sa.Value, ct.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	sp := ptFirstSpecs()
	return perOutput(2, func(k int) (Uncertain[T], error) { return uOne(sp[k], plain[k], nil, sa, ct) })
}

// PtFirstDerivativesPropagate gives the two outputs with standard deviation and gradient for [sa, ct].
func PtFirstDerivativesPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	sp := ptFirstSpecs()
	var plain [2]T
	var err error
	if len(value) == 2 {
		plain, err = PtFirstDerivatives(value[0], value[1])
	}
	return perOutput(2, func(k int) (Uncertain[T], error) { return propOne(sp[k], plain[k], err, value, stdDev, correlation) })
}
