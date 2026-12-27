package teos10

import "math"

// Uncertain forms of Coriolis, Grav, CtFreezing, LatentheatMelting and CtFreezingAir. The
// derivatives follow src/geostrophy.rs, src/stability.rs, src/freezing.rs and src/freezing_air.rs:
// closed forms, and the implicit derivative along the freezing curve.

// upperNear names the first input whose value (or its absolute value, when abs[i]) plus two
// standard deviations passes its upper limit; NaN means no limit.
func upperNear[T Float](v, u []T, upper []float64, abs []bool, names []string) string {
	for i := range v {
		x := float64(v[i])
		if abs[i] {
			x = math.Abs(x)
		}
		if !math.IsNaN(upper[i]) && x+2*float64(u[i]) > upper[i] {
			return names[i]
		}
	}
	return ""
}

// addUpper adds the near_limit warning for an upper limit when the result has none. The value step is 0.
func addUpper[T Float](o Uncertain[T], err error, v, u []T, upper []float64, abs []bool, names []string) (Uncertain[T], error) {
	if err != nil || o.Err != nil || o.Warning != nil {
		return o, err
	}
	for _, x := range u {
		if x != 0 {
			if n := upperNear(v, u, upper, abs, names); n != "" {
				o.Warning = &Warning{WarningNearLimit, n}
			}
			break
		}
	}
	return o, nil
}

var nan = math.NaN()

func coriolisGrad(v []float64, _ []bool) ([]float64, error) {
	df := 2 * earthOmega * math.Cos(v[0]*(math.Pi/180)) * (math.Pi / 180)
	if math.IsNaN(df) || math.IsInf(df, 0) {
		return nil, &UnavailableError{"lat: the slope is not finite"}
	}
	return []float64{df}, nil
}

var specCoriolis = spec{names: []string{"lat"}, limited: []bool{false}, grad: coriolisGrad}

// CoriolisU gives Coriolis with its standard deviation.
func CoriolisU[T Float](lat Measured[T]) (Uncertain[T], error) {
	x, err := Coriolis(lat.Value)
	o, err := uOne(specCoriolis, x, err, lat)
	return addUpper(o, err, []T{lat.Value}, []T{lat.StdDev}, []float64{90}, []bool{true}, specCoriolis.names)
}

// CoriolisPropagate gives Coriolis with standard deviation and gradient for [lat].
func CoriolisPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 1 {
		return propOne(specCoriolis, T(0), nil, value, stdDev, correlation)
	}
	x, err := Coriolis(value[0])
	o, err := propOne(specCoriolis, x, err, value, stdDev, correlation)
	return addUpper(o, err, value, stdDev, []float64{90}, []bool{true}, specCoriolis.names)
}

func gravGrad(v []float64, _ []bool) ([]float64, error) {
	sn, cs := math.Sin(v[0]*(math.Pi/180)), math.Cos(v[0]*(math.Pi/180))
	if math.IsNaN(sn) || math.IsNaN(cs) || math.IsInf(sn, 0) || math.IsInf(cs, 0) {
		return nil, &UnavailableError{"lat: the slope is not finite"}
	}
	s := sn * sn
	ds := 2.0 * sn * cs * (math.Pi / 180)
	depth := 1.0 - 2.26e-7*v[1]
	bracket := 1.0 + (5.2792e-3+2.32e-5*s)*s
	return []float64{9.780327 * depth * (5.2792e-3 + 2.0*2.32e-5*s) * ds, -9.780327 * bracket * 2.26e-7}, nil
}

var specGrav = spec{names: []string{"lat", "z"}, limited: []bool{false, false}, grad: gravGrad}

var gravUpper, gravAbs = []float64{90, 0}, []bool{true, false}

// GravU gives Grav with its standard deviation.
func GravU[T Float](lat, z Measured[T]) (Uncertain[T], error) {
	x, err := Grav(lat.Value, z.Value)
	o, err := uOne(specGrav, x, err, lat, z)
	return addUpper(o, err, []T{lat.Value, z.Value}, []T{lat.StdDev, z.StdDev}, gravUpper, gravAbs, specGrav.names)
}

// GravPropagate gives Grav with standard deviation and gradient for [lat, z].
func GravPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 2 {
		return propOne(specGrav, T(0), nil, value, stdDev, correlation)
	}
	x, err := Grav(value[0], value[1])
	o, err := propOne(specGrav, x, err, value, stdDev, correlation)
	return addUpper(o, err, value, stdDev, gravUpper, gravAbs, specGrav.names)
}

// freezeState is the state on the freezing curve at (sa, p): the base variables are sa, none, p.
// The freezing temperature has the implicit derivative of F = 0, the potential temperature that of
// the conservation of entropy. At sa = 0 the slope with respect to sa is not given.
func freezeState(sa, p float64, needSA bool) (*state, dual, error) {
	if sa == 0 && needSA {
		return nil, dual{}, errSlope
	}
	tf, err := TFreezing(sa, p)
	if err != nil {
		return nil, dual{}, &PlainError{err}
	}
	s := &state{sa: sa, t: dual{v: tf}, p: p, needSA: sa > 0}
	d, dp := freezeTerms(s)
	dtf := 0.0
	if sa > 0 {
		dtf = sa * gibbsUnchecked(2, 0, 0, sa, tf, p) / d.v
	}
	s.t = dual{tf, [3]float64{dtf, 0, -dp.v / d.v * DbarToPa}}
	pt, err := Pt0FromT(sa, tf, p)
	if err != nil {
		return nil, dual{}, &PlainError{err}
	}
	gt := s.g(0, 1, 0)
	gtt := gibbsUnchecked(0, 2, 0, sa, pt, 0.0)
	gst := 0.0
	if sa > 0 {
		gst = gibbsUnchecked(1, 1, 0, sa, pt, 0.0)
	}
	return s, dual{pt, [3]float64{(gt.d[0] - gst) / gtt, gt.d[1] / gtt, gt.d[2] / gtt}}, nil
}

// iceD gives the ice Gibbs derivative of order (nt, np) with its partials along the state.
func iceD(s *state, nt, np uint32) dual {
	t, p := s.t.v, s.p
	dt := iceGibbs64(nt+1, np, t, p)
	dp := DbarToPa * iceGibbs64(nt, np+1, t, p)
	return dual{iceGibbs64(nt, np, t, p), [3]float64{dt * s.t.d[0], 0, dp + dt*s.t.d[2]}}
}

// freezeTerms gives F_t and F_p of the freezing equation.
func freezeTerms(s *state) (ft, fp dual) {
	d := s.g(0, 1, 0).sub(iceD(s, 1, 0))
	dp := s.g(0, 0, 1).sub(iceD(s, 0, 1))
	if s.sa != 0 {
		d = d.sub(s.saD().mul(s.g(1, 1, 0)))
		dp = dp.sub(s.saD().mul(s.g(1, 0, 1)))
	}
	return d, dp
}

// ctOfState gives the gradient [sa, t, p] of CtFromT along the freezing state.
func ctOfState(s *state, pt dual) [3]float64 {
	a := T0 + pt.v
	gtt := gibbsUnchecked(0, 2, 0, s.sa, pt.v, 0.0)
	gs := 0.0
	if s.sa > 0 {
		gs = gibbsUnchecked(1, 0, 0, s.sa, pt.v, 0.0) - a*gibbsUnchecked(1, 1, 0, s.sa, pt.v, 0.0)
	}
	return [3]float64{(gs - a*gtt*pt.d[0]) / Cp0, -a * gtt * pt.d[1] / Cp0, -a * gtt * pt.d[2] / Cp0}
}

func ctFreezingGrad(v []float64, need []bool) ([]float64, error) {
	s, pt, err := freezeState(v[0], v[1], need[0])
	if err != nil {
		return nil, err
	}
	g := ctOfState(s, pt)
	return []float64{g[0], g[2]}, nil
}

func latentheatMeltingGrad(v []float64, need []bool) ([]float64, error) {
	s, _, err := freezeState(v[0], v[1], need[0])
	if err != nil {
		return nil, err
	}
	d, _ := freezeTerms(s)
	g := dual{T0 + s.t.v, s.t.d}.mul(d.neg()).d
	return []float64{g[0], g[2]}, nil
}

var (
	specCtFreezing        = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: ctFreezingGrad}
	specLatentheatMelting = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: latentheatMeltingGrad}
)

func u2plain[T Float](sp spec, f func(a, b T) (T, error), a, b Measured[T]) (Uncertain[T], error) {
	return u2(sp, f, a, b)
}

// CtFreezingU gives CtFreezing with its standard deviation.
func CtFreezingU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2plain(specCtFreezing, CtFreezing[T], sa, p)
}

// CtFreezingPropagate gives CtFreezing with standard deviation and gradient for [sa, p].
func CtFreezingPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specCtFreezing, CtFreezing[T], value, stdDev, correlation)
}

// LatentheatMeltingU gives LatentheatMelting with its standard deviation.
func LatentheatMeltingU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2plain(specLatentheatMelting, LatentheatMelting[T], sa, p)
}

// LatentheatMeltingPropagate gives LatentheatMelting with standard deviation and gradient for [sa, p].
func LatentheatMeltingPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specLatentheatMelting, LatentheatMelting[T], value, stdDev, correlation)
}

const airLoweringSlope = (airLoweringStandard - airLoweringPure) / airSaStandard

func ctFreezingAirGrad(v []float64, need []bool) ([]float64, error) {
	sa, p, f := v[0], v[1], v[2]
	lowering := airLoweringPure + airLoweringSlope*sa
	s, _, err := freezeState(sa, p, need[0])
	if err != nil {
		return nil, err
	}
	s.t = dual{s.t.v - f*lowering, [3]float64{s.t.d[0] - f*airLoweringSlope, -lowering, s.t.d[2]}}
	// the potential temperature follows the shifted temperature
	pt, err := Pt0FromT(sa, s.t.v, p)
	if err != nil {
		return nil, &PlainError{err}
	}
	gt := s.g(0, 1, 0)
	gtt := gibbsUnchecked(0, 2, 0, sa, pt, 0.0)
	gst := 0.0
	if sa > 0 {
		gst = gibbsUnchecked(1, 1, 0, sa, pt, 0.0)
	}
	g := ctOfState(s, dual{pt, [3]float64{(gt.d[0] - gst) / gtt, gt.d[1] / gtt, gt.d[2] / gtt}})
	return []float64{g[0], g[2], g[1]}, nil
}

var specCtFreezingAir = spec{names: []string{"sa", "p", "saturation_fraction"}, limited: []bool{true, true, true}, grad: ctFreezingAirGrad}

var airUpper, airAbs = []float64{nan, nan, 1}, []bool{false, false, false}

// CtFreezingAirU gives CtFreezingAir with its standard deviation.
func CtFreezingAirU[T Float](sa, p, saturationFraction Measured[T]) (Uncertain[T], error) {
	o, err := u3(specCtFreezingAir, CtFreezingAir[T], sa, p, saturationFraction)
	return addUpper(o, err, []T{sa.Value, p.Value, saturationFraction.Value},
		[]T{sa.StdDev, p.StdDev, saturationFraction.StdDev}, airUpper, airAbs, specCtFreezingAir.names)
}

// CtFreezingAirPropagate gives CtFreezingAir with standard deviation and gradient for [sa, p, saturation_fraction].
func CtFreezingAirPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	o, err := prop3(specCtFreezingAir, CtFreezingAir[T], value, stdDev, correlation)
	return addUpper(o, err, value, stdDev, airUpper, airAbs, specCtFreezingAir.names)
}
