package teos10

type iceComplex struct{ re, im float64 }

func (z iceComplex) add(w iceComplex) iceComplex { return iceComplex{z.re + w.re, z.im + w.im} }
func (z iceComplex) sub(w iceComplex) iceComplex { return iceComplex{z.re - w.re, z.im - w.im} }
func (z iceComplex) mul(w iceComplex) iceComplex {
	return iceComplex{float64(z.re*w.re) - float64(z.im*w.im), float64(z.re*w.im) + float64(z.im*w.re)}
}
func (z iceComplex) scale(f float64) iceComplex { return iceComplex{z.re * f, z.im * f} }
func (z iceComplex) div(w iceComplex) iceComplex {
	norm := float64(w.re*w.re) + float64(w.im*w.im)
	return iceComplex{(float64(z.re*w.re) + float64(z.im*w.im)) / norm, (float64(z.im*w.re) - float64(z.re*w.im)) / norm}
}
func (z iceComplex) log() iceComplex { return iceComplex{ln(hypot(z.re, z.im)), atan2(z.im, z.re)} }
func iceBasis(tk iceComplex, tau float64, nt uint32) iceComplex {
	a, b := tk.sub(iceComplex{tau, 0}), tk.add(iceComplex{tau, 0})
	one := iceComplex{1, 0}
	switch nt {
	case 0:
		return a.mul(a.log()).add(b.mul(b.log())).sub(tk.mul(tk.log()).scale(2)).sub(iceComplex{tau * tau, 0}.div(tk))
	case 1:
		return b.log().sub(a.log()).sub(iceComplex{2 * tau, 0}.div(tk))
	default:
		return one.div(a).add(one.div(b)).sub(one.div(tk).scale(2))
	}
}

func icePressurePolynomial(d float64, np uint32) float64 {
	sum := 0.0
	for k, c := range [...]float64{-632020.233335886, 0.655022213658955, -1.89369929326131e-8, 3.39746123271053e-15, -5.56464869058991e-22} {
		order := uint32(k)
		if order < np {
			continue
		}
		factor := 1.0
		switch np {
		case 1:
			factor = float64(order)
		case 2:
			factor = float64(order * (order - 1))
		}
		sum += float64(float64(c*factor) * powu(d, order-np))
	}
	return sum
}

// gibbsIceUnchecked rounds only the final result for float32 inputs, matching Rust.
func gibbsIceUnchecked[T Float](nt, np uint32, t, p T) T {
	return T(iceGibbs64(nt, np, float64(t), float64(p)))
}

func iceGibbs64(nt, np uint32, t, p float64) float64 {
	tt, pt := 273.16, 611.657
	tau, d := (T0+t)/tt, DbarToPa*p/pt
	r20 := iceComplex{-72.597457432922, -78.100842711287}
	r21 := iceComplex{-5.57107698030123e-5, 4.64578634580806e-5}
	r22 := iceComplex{2.34801409215913e-11, -2.85651142904972e-11}
	var r2 iceComplex
	switch np {
	case 0:
		r2 = r20.add(r21.scale(d)).add(r22.scale(d * d))
	case 1:
		r2 = r21.add(r22.scale(2 * d))
	default:
		r2 = r22.scale(2)
	}
	thermal := r2.mul(iceBasis(iceComplex{0.337315741065416, 0.335449415919309}, tau, nt))
	if np == 0 {
		thermal = iceComplex{44.7050716285388, 65.6876847463481}.mul(iceBasis(iceComplex{0.0368017112855051, 0.0510878114959572}, tau, nt)).add(thermal)
	}
	var result float64
	switch nt {
	case 0:
		result = tt * thermal.re
	case 1:
		result = thermal.re
	default:
		result = thermal.re / tt
	}
	if nt == 0 {
		result = icePressurePolynomial(d, np) + result
	}
	if np == 0 {
		s0 := -3327.33756492168
		switch nt {
		case 0:
			result -= float64(float64(s0*tt) * tau)
		case 1:
			result -= s0
		}
	}
	return result / powu(pt, np)
}

func checkIceInputs[T Float](t, p T) error {
	if e := checkFinite("t", t); e != nil {
		return e
	}
	return checkNonNegative("p", p)
}

func iceEnthalpyUnchecked[T Float](t, p T) T {
	return gibbsIceUnchecked(0, 0, t, p) - T((T(T0)+t)*gibbsIceUnchecked(1, 0, t, p))
}

// GibbsIce returns the (nt,np) derivative of g in J/kg/K^nt/Pa^np.
// InvalidInputError checks order (sum <= 2), finite t, then nonnegative p;
// NoValueError means a nonfinite result. Temperature is degrees C, pressure dbar.
func GibbsIce[T Float](nt, np uint32, t, p T) (T, error) {
	if nt > 2 || np > 2 || nt+np > 2 {
		return 0, &InvalidInputError{"order", "nt + np must be at most 2"}
	}
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(gibbsIceUnchecked(nt, np, t, p))
}

// RhoIce returns 1/g_p in kg/m^3.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func RhoIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(1 / gibbsIceUnchecked(0, 1, t, p))
}

// EntropyIce returns -g_t in J/(kg K).
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func EntropyIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(-gibbsIceUnchecked(1, 0, t, p))
}

// EnthalpyIce returns g-(T0+t)*g_t in J/kg.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func EnthalpyIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(iceEnthalpyUnchecked(t, p))
}

// InternalEnergyIce returns h-(P0+DbarToPa*p)*g_p in J/kg.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func InternalEnergyIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(iceEnthalpyUnchecked(t, p) - T((T(P0)+T(T(DbarToPa)*p))*gibbsIceUnchecked(0, 1, t, p)))
}

// CpIce returns -(T0+t)*g_tt in J/(kg K).
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func CpIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(-(T(T0) + t) * gibbsIceUnchecked(2, 0, t, p))
}

// SpecvolIce returns g_p in m^3/kg.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func SpecvolIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(gibbsIceUnchecked(0, 1, t, p))
}

// AlphaWrtTIce returns g_tp/g_p in 1/K.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func AlphaWrtTIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(gibbsIceUnchecked(1, 1, t, p) / gibbsIceUnchecked(0, 1, t, p))
}

// KappaTIce returns -g_pp/g_p in 1/Pa.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func KappaTIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(-gibbsIceUnchecked(0, 2, t, p) / gibbsIceUnchecked(0, 1, t, p))
}

// KappaIce returns (g_tp^2-g_tt*g_pp)/(g_p*g_tt) in 1/Pa.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func KappaIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	gp, gtt := gibbsIceUnchecked(0, 1, t, p), gibbsIceUnchecked(2, 0, t, p)
	gtp, gpp := gibbsIceUnchecked(1, 1, t, p), gibbsIceUnchecked(0, 2, t, p)
	return value((T(gtp*gtp) - T(gtt*gpp)) / (gp * gtt))
}

// SoundSpeedIce returns g_p*sqrt(g_tt/(g_tp^2-g_tt*g_pp)) in m/s.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func SoundSpeedIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	gp, gtt := gibbsIceUnchecked(0, 1, t, p), gibbsIceUnchecked(2, 0, t, p)
	gtp, gpp := gibbsIceUnchecked(1, 1, t, p), gibbsIceUnchecked(0, 2, t, p)
	return value(gp * sqrt(gtt/(T(gtp*gtp)-T(gtt*gpp))))
}

// AdiabaticLapseRateIce returns -g_tp/g_tt in K/Pa.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func AdiabaticLapseRateIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(-gibbsIceUnchecked(1, 1, t, p) / gibbsIceUnchecked(2, 0, t, p))
}

// PressureCoefficientIce returns -g_tp/g_pp in Pa/K.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func PressureCoefficientIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(-gibbsIceUnchecked(1, 1, t, p) / gibbsIceUnchecked(0, 2, t, p))
}

// HelmholtzEnergyIce returns g-(P0+DbarToPa*p)*g_p in J/kg.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func HelmholtzEnergyIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(gibbsIceUnchecked(0, 0, t, p) - T((T(P0)+T(T(DbarToPa)*p))*gibbsIceUnchecked(0, 1, t, p)))
}

// ChemPotentialWaterIce returns g in J/kg.
// InvalidInputError checks finite t then nonnegative p; NoValueError means nonfinite output.
func ChemPotentialWaterIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return value(gibbsIceUnchecked(0, 0, t, p))
}

// Pt0FromTIce solves g_t(x,0)=g_t(t,p) for x in degrees C, starting at t.
// InvalidInputError checks t then p; NoValueError or NoConvergenceError can occur.
func Pt0FromTIce[T Float](t, p T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	return iceTemperatureRoot(t, p, 0)
}

// PtFromTIce solves g_t(x,pRef)=g_t(t,p) for x in degrees C, starting at t.
// InvalidInputError checks t, p, p_ref; NoValueError or NoConvergenceError can occur.
func PtFromTIce[T Float](t, p, pRef T) (T, error) {
	if e := checkIceInputs(t, p); e != nil {
		return 0, e
	}
	if e := checkNonNegative("p_ref", pRef); e != nil {
		return 0, e
	}
	return iceTemperatureRoot(t, p, pRef)
}

func iceTemperatureRoot[T Float](t, p, pRef T) (T, error) {
	target := gibbsIceUnchecked(1, 0, t, p)
	root, e := newton(func(x T) (T, T, error) {
		return gibbsIceUnchecked(1, 0, x, pRef) - target, gibbsIceUnchecked(2, 0, x, pRef), nil
	}, t)
	if e != nil {
		return 0, e
	}
	return value(root)
}

// TFromPt0Ice solves g_t(x,p)=g_t(pt0,0) for x in degrees C, starting at pt0.
// InvalidInputError checks pt0 (named t) then p; NoValueError or NoConvergenceError can occur.
func TFromPt0Ice[T Float](pt0, p T) (T, error) {
	if e := checkIceInputs(pt0, p); e != nil {
		return 0, e
	}
	return PtFromTIce(pt0, 0, p)
}
