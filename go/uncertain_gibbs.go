package teos10

// Uncertain forms of Gibbs, as in src/gibbs.rs: exact partial derivatives of order ns+nt+np+1,
// which must not exceed 2.

func gibbsSpec(ns, nt, np uint32) spec {
	return spec{
		names: []string{"sa", "t", "p"}, limited: []bool{true, false, true},
		grad: func(v []float64, need []bool) ([]float64, error) {
			if ns+nt+np+1 > 2 && (need[0] || need[1] || need[2]) {
				return nil, &UnavailableError{"the derivative of order ns + nt + np + 1 > 2 is not available"}
			}
			sa, t, p := v[0], v[1], v[2]
			if need[0] && sa <= 0 {
				return nil, errSlope
			}
			g := make([]float64, 3)
			if need[0] {
				g[0] = gibbsUnchecked(ns+1, nt, np, sa, t, p)
			}
			if need[1] {
				g[1] = gibbsUnchecked(ns, nt+1, np, sa, t, p)
			}
			if need[2] {
				// p is in dbar and the derivative is per Pa: 1 dbar = 10^4 Pa.
				g[2] = 1e4 * gibbsUnchecked(ns, nt, np+1, sa, t, p)
			}
			return g, nil
		},
	}
}

// GibbsU gives Gibbs of order (ns, nt, np) with its standard deviation from one Measured for each of sa, t, p.
func GibbsU[T Float](ns, nt, np uint32, sa, t, p Measured[T]) (Uncertain[T], error) {
	x, err := Gibbs(ns, nt, np, sa.Value, t.Value, p.Value)
	return uOne(gibbsSpec(ns, nt, np), x, err, sa, t, p)
}

// GibbsPropagate gives Gibbs of order (ns, nt, np) with standard deviation and gradient for [sa, t, p].
func GibbsPropagate[T Float](ns, nt, np uint32, value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 3 {
		return propOne(gibbsSpec(ns, nt, np), T(0), nil, value, stdDev, correlation)
	}
	x, err := Gibbs(ns, nt, np, value[0], value[1], value[2])
	return propOne(gibbsSpec(ns, nt, np), x, err, value, stdDev, correlation)
}
