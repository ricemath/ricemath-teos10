package teos10

import "math"

// Uncertain forms of TFreezing, TFreezingDsa, TFreezingDp, TFreezingAir, TurnerAngle and
// StabilityRatio, with the derivatives of src/freezing.rs, src/freezing_air.rs and
// src/stability.rs.

func tFreezingGrad(v []float64, need []bool) ([]float64, error) {
	s, _, err := freezeState(v[0], v[1], need[0])
	if err != nil {
		return nil, err
	}
	return []float64{s.t.d[0], s.t.d[2]}, nil
}

func tFreezingDsaGrad(v []float64, need []bool) ([]float64, error) {
	s, _, err := freezeState(v[0], v[1], need[0])
	if err != nil {
		return nil, err
	}
	d, _ := freezeTerms(s)
	sa := dual{v[0], [3]float64{1, 0, 0}}
	g := sa.mul(s.g(2, 0, 0)).div(d).d
	return []float64{g[0], g[2]}, nil
}

func tFreezingDpGrad(v []float64, need []bool) ([]float64, error) {
	s, _, err := freezeState(v[0], v[1], need[0])
	if err != nil {
		return nil, err
	}
	d, dp := freezeTerms(s)
	g := dp.neg().div(d).d
	return []float64{g[0], g[2]}, nil
}

func tFreezingAirGrad(v []float64, need []bool) ([]float64, error) {
	sa, p, f := v[0], v[1], v[2]
	lowering := airLoweringPure + airLoweringSlope*sa
	s, _, err := freezeState(sa, p, need[0])
	if err != nil {
		return nil, err
	}
	return []float64{s.t.d[0] - f*airLoweringSlope, s.t.d[2], -lowering}, nil
}

var (
	specTFreezing    = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: tFreezingGrad}
	specTFreezingDsa = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: tFreezingDsaGrad}
	specTFreezingDp  = spec{names: []string{"sa", "p"}, limited: []bool{true, true}, grad: tFreezingDpGrad}
	specTFreezingAir = spec{names: []string{"sa", "p", "saturation_fraction"}, limited: []bool{true, true, true}, grad: tFreezingAirGrad}
)

// TFreezingU gives TFreezing with its standard deviation.
func TFreezingU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2plain(specTFreezing, TFreezing[T], sa, p)
}

// TFreezingPropagate gives TFreezing with standard deviation and gradient for [sa, p].
func TFreezingPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specTFreezing, TFreezing[T], value, stdDev, correlation)
}

// TFreezingDsaU gives TFreezingDsa with its standard deviation.
func TFreezingDsaU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2plain(specTFreezingDsa, TFreezingDsa[T], sa, p)
}

// TFreezingDsaPropagate gives TFreezingDsa with standard deviation and gradient for [sa, p].
func TFreezingDsaPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specTFreezingDsa, TFreezingDsa[T], value, stdDev, correlation)
}

// TFreezingDpU gives TFreezingDp with its standard deviation.
func TFreezingDpU[T Float](sa, p Measured[T]) (Uncertain[T], error) {
	return u2plain(specTFreezingDp, TFreezingDp[T], sa, p)
}

// TFreezingDpPropagate gives TFreezingDp with standard deviation and gradient for [sa, p].
func TFreezingDpPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specTFreezingDp, TFreezingDp[T], value, stdDev, correlation)
}

// TFreezingAirU gives TFreezingAir with its standard deviation.
func TFreezingAirU[T Float](sa, p, saturationFraction Measured[T]) (Uncertain[T], error) {
	o, err := u3(specTFreezingAir, TFreezingAir[T], sa, p, saturationFraction)
	return addUpper(o, err, []T{sa.Value, p.Value, saturationFraction.Value},
		[]T{sa.StdDev, p.StdDev, saturationFraction.StdDev}, airUpper, airAbs, specTFreezingAir.names)
}

// TFreezingAirPropagate gives TFreezingAir with standard deviation and gradient for [sa, p, saturation_fraction].
func TFreezingAirPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	o, err := prop3(specTFreezingAir, TFreezingAir[T], value, stdDev, correlation)
	return addUpper(o, err, value, stdDev, airUpper, airAbs, specTFreezingAir.names)
}

// abGradient gives the gradient of TurnerAngle (ratio false) or StabilityRatio (ratio true) for
// [sa1, ct1, p1, sa2, ct2, p2] from a = alpha dct and b = beta dsa at the midpoint. The angle is
// unavailable within 2 std_dev of the point where a and b are both 0.
func abGradient(u []float64, r [][]float64, ratio bool) func([]float64, []bool) ([]float64, error) {
	return func(v []float64, _ []bool) ([]float64, error) {
		mid := []float64{(v[0] + v[3]) / 2, (v[1] + v[4]) / 2, (v[2] + v[5]) / 2}
		s, err := stateCT(mid, allTrue(3))
		if err != nil {
			return nil, err
		}
		al, be := alphaD(s), betaD(s)
		dct, dsa := v[1]-v[4], v[0]-v[3]
		da, db := make([]float64, 6), make([]float64, 6)
		for i := range da {
			m := i % 3
			da[i] = 0.5 * al.d[m] * dct
			db[i] = 0.5 * be.d[m] * dsa
		}
		da[1] += al.v
		da[4] -= al.v
		db[0] += be.v
		db[3] -= be.v
		a, b := al.v*dct, be.v*dsa
		g := make([]float64, 6)
		if ratio {
			for i := range g {
				g[i] = (da[i]*b - a*db[i]) / (b * b)
			}
			return g, nil
		}
		sa, sb := StdFromGradient(da, u, r), StdFromGradient(db, u, r)
		rr := a*a + b*b
		if rr <= 4*(sa*sa+sb*sb) {
			return nil, &UnavailableError{"sa1, ct1, sa2 and ct2: the angle depends on the direction near the point where both density terms are 0"}
		}
		k := 180 / math.Pi / rr
		for i := range g {
			g[i] = k * (a*db[i] - b*da[i])
		}
		return g, nil
	}
}

func abSpec(u []float64, r [][]float64, ratio bool) spec {
	return spec{
		names:   []string{"sa1", "ct1", "p1", "sa2", "ct2", "p2"},
		limited: []bool{true, false, true, true, false, true},
		grad:    abGradient(u, r, ratio),
	}
}

func abU[T Float](f func(a, b, c, d, e, g T) (T, error), ratio bool, in ...Measured[T]) (Uncertain[T], error) {
	x, err := f(in[0].Value, in[1].Value, in[2].Value, in[3].Value, in[4].Value, in[5].Value)
	u := make([]float64, 6)
	for i, m := range in {
		u[i] = float64(m.StdDev)
	}
	return uOne(abSpec(u, nil, ratio), x, err, in...)
}

func abProp[T Float](f func(a, b, c, d, e, g T) (T, error), ratio bool, v, u []T, r [][]T) (Uncertain[T], error) {
	sp := abSpec(f64s(u), f64matrix(r), ratio)
	if len(v) != 6 {
		return propOne(sp, T(0), nil, v, u, r)
	}
	x, err := f(v[0], v[1], v[2], v[3], v[4], v[5])
	return propOne(sp, x, err, v, u, r)
}

// TurnerAngleU gives TurnerAngle with its standard deviation.
func TurnerAngleU[T Float](sa1, ct1, p1, sa2, ct2, p2 Measured[T]) (Uncertain[T], error) {
	return abU(TurnerAngle[T], false, sa1, ct1, p1, sa2, ct2, p2)
}

// TurnerAnglePropagate gives TurnerAngle with standard deviation and gradient for [sa1, ct1, p1, sa2, ct2, p2].
func TurnerAnglePropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return abProp(TurnerAngle[T], false, value, stdDev, correlation)
}

// StabilityRatioU gives StabilityRatio with its standard deviation.
func StabilityRatioU[T Float](sa1, ct1, p1, sa2, ct2, p2 Measured[T]) (Uncertain[T], error) {
	return abU(StabilityRatio[T], true, sa1, ct1, p1, sa2, ct2, p2)
}

// StabilityRatioPropagate gives StabilityRatio with standard deviation and gradient for [sa1, ct1, p1, sa2, ct2, p2].
func StabilityRatioPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return abProp(StabilityRatio[T], true, value, stdDev, correlation)
}
