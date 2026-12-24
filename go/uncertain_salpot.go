package teos10

// Uncertain forms of the salinity conversions (constant derivatives) and of the potential
// temperature (implicit derivative), as in src/salinity.rs and src/potential.rs.

func constSpec(names []string, limited []bool, g ...float64) spec {
	return spec{
		names: names, limited: limited,
		grad: func([]float64, []bool) ([]float64, error) { return append([]float64(nil), g...), nil },
	}
}

var (
	specSrFromSp = constSpec([]string{"sp"}, []bool{true}, Ups)
	specSpFromSr = constSpec([]string{"sr"}, []bool{true}, 1/Ups)
	specSaFromSp = constSpec([]string{"sp", "delta_sa"}, []bool{true, false}, Ups, 1)
	specSpFromSa = constSpec([]string{"sa", "delta_sa"}, []bool{true, false}, 1/Ups, -1/Ups)
)

func u1[T Float](sp spec, f func(a T) (T, error), a Measured[T]) (Uncertain[T], error) {
	x, err := f(a.Value)
	return uOne(sp, x, err, a)
}

func prop1[T Float](sp spec, f func(a T) (T, error), v, u []T, r [][]T) (Uncertain[T], error) {
	if len(v) != 1 {
		return propOne(sp, T(0), nil, v, u, r)
	}
	x, err := f(v[0])
	return propOne(sp, x, err, v, u, r)
}

// SrFromSpU gives SrFromSp with its standard deviation.
func SrFromSpU[T Float](sp Measured[T]) (Uncertain[T], error) {
	return u1(specSrFromSp, SrFromSp[T], sp)
}

// SrFromSpPropagate gives SrFromSp with standard deviation and gradient for [sp].
func SrFromSpPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop1(specSrFromSp, SrFromSp[T], value, stdDev, correlation)
}

// SpFromSrU gives SpFromSr with its standard deviation.
func SpFromSrU[T Float](sr Measured[T]) (Uncertain[T], error) {
	return u1(specSpFromSr, SpFromSr[T], sr)
}

// SpFromSrPropagate gives SpFromSr with standard deviation and gradient for [sr].
func SpFromSrPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop1(specSpFromSr, SpFromSr[T], value, stdDev, correlation)
}

// SaFromSpU gives SaFromSp with its standard deviation.
func SaFromSpU[T Float](sp, deltaSa Measured[T]) (Uncertain[T], error) {
	return u2(specSaFromSp, SaFromSp[T], sp, deltaSa)
}

// SaFromSpPropagate gives SaFromSp with standard deviation and gradient for [sp, deltaSa].
func SaFromSpPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specSaFromSp, SaFromSp[T], value, stdDev, correlation)
}

// SpFromSaU gives SpFromSa with its standard deviation.
func SpFromSaU[T Float](sa, deltaSa Measured[T]) (Uncertain[T], error) {
	return u2(specSpFromSa, SpFromSa[T], sa, deltaSa)
}

// SpFromSaPropagate gives SpFromSa with standard deviation and gradient for [sa, deltaSa].
func SpFromSaPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop2(specSpFromSa, SpFromSa[T], value, stdDev, correlation)
}

// ptGradient is the gradient of the root x of g_t(sa, x, pRef) = g_t(sa, t, p), order
// [sa, t, p, pRef], pressures in dbar (implicit function theorem).
func ptGradient(v []float64, need []bool) ([]float64, error) {
	sa, t, p, pRef := v[0], v[1], v[2], 0.0
	if len(v) > 3 {
		pRef = v[3]
	}
	x, err := PtFromT(sa, t, p, pRef)
	if err != nil {
		return nil, err
	}
	gd := func(ns, nt, np uint32, a, b, c float64) float64 { return gibbsUnchecked(ns, nt, np, a, b, c) }
	d := gd(0, 2, 0, sa, x, pRef)
	ds := 0.0
	if need[0] {
		if sa <= 0 {
			return nil, errSlope
		}
		ds = (gd(1, 1, 0, sa, t, p) - gd(1, 1, 0, sa, x, pRef)) / d
	}
	g := []float64{ds, gd(0, 2, 0, sa, t, p) / d, 1e4 * gd(0, 1, 1, sa, t, p) / d}
	if len(v) > 3 {
		g = append(g, -1e4*gd(0, 1, 1, sa, x, pRef)/d)
	}
	return g, nil
}

var (
	specPtFromT = spec{names: []string{"sa", "t", "p", "p_ref"}, limited: []bool{true, false, true, true}, grad: ptGradient}
	specPt0From = spec{names: []string{"sa", "t", "p"}, limited: []bool{true, false, true}, grad: ptGradient}
)

// PtFromTU gives PtFromT with its standard deviation.
func PtFromTU[T Float](sa, t, p, pRef Measured[T]) (Uncertain[T], error) {
	x, err := PtFromT(sa.Value, t.Value, p.Value, pRef.Value)
	return uOne(specPtFromT, x, err, sa, t, p, pRef)
}

// PtFromTPropagate gives PtFromT with standard deviation and gradient for [sa, t, p, pRef].
func PtFromTPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 4 {
		return propOne(specPtFromT, T(0), nil, value, stdDev, correlation)
	}
	x, err := PtFromT(value[0], value[1], value[2], value[3])
	return propOne(specPtFromT, x, err, value, stdDev, correlation)
}

// Pt0FromTU gives Pt0FromT with its standard deviation.
func Pt0FromTU[T Float](sa, t, p Measured[T]) (Uncertain[T], error) {
	return u3(specPt0From, Pt0FromT[T], sa, t, p)
}

// Pt0FromTPropagate gives Pt0FromT with standard deviation and gradient for [sa, t, p].
func Pt0FromTPropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	return prop3(specPt0From, Pt0FromT[T], value, stdDev, correlation)
}
