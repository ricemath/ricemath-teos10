package teos10

// Uncertain forms of the in-situ seawater functions of (sa, t, p). Each U form takes one
// Measured for each input in plain-call order; each Propagate form takes value and std_dev
// slices and an optional correlation matrix. The derivatives are native Go, exact, and
// follow src/ct_props.rs.

type gradFn = func(v []float64, need []bool) ([]float64, error)

func swSpec(g gradFn) spec {
	return spec{names: []string{"sa", "t", "p"}, limited: []bool{true, false, true}, grad: g}
}

// tState wraps a body that computes one dual from the state.
func tState(f func(s *state) dual) gradFn {
	return func(v []float64, need []bool) ([]float64, error) {
		s, err := stateT(v, need)
		if err != nil {
			return nil, err
		}
		d := f(s).d
		return d[:], nil
	}
}

var (
	specRhoT       = swSpec(tState(func(s *state) dual { return dk(1).div(s.g(0, 0, 1)) }))
	specSpecvolT   = swSpec(tState(func(s *state) dual { return s.g(0, 0, 1) }))
	specAlphaWrtT  = swSpec(tState(func(s *state) dual { return s.g(0, 1, 1).div(s.g(0, 0, 1)) }))
	specBetaConstT = swSpec(tState(func(s *state) dual { return s.g(1, 0, 1).neg().div(s.g(0, 0, 1)) }))
	specKappaT     = swSpec(tState(func(s *state) dual {
		thermal, mixed := s.g(0, 2, 0), s.g(0, 1, 1)
		return mixed.mul(mixed).sub(thermal.mul(s.g(0, 0, 2))).div(s.g(0, 0, 1).mul(thermal))
	}))
	specKappaConstT = swSpec(tState(func(s *state) dual { return s.g(0, 0, 2).neg().div(s.g(0, 0, 1)) }))
	specSoundSpeedT = swSpec(tState(func(s *state) dual {
		thermal, mixed := s.g(0, 2, 0), s.g(0, 1, 1)
		return s.g(0, 0, 1).mul(thermal.div(mixed.mul(mixed).sub(thermal.mul(s.g(0, 0, 2)))).sqrt())
	}))
	specEntropyT        = swSpec(tState(func(s *state) dual { return s.g(0, 1, 0).neg() }))
	specEnthalpyT       = swSpec(tState(func(s *state) dual { return s.g(0, 0, 0).sub(s.bigT().mul(s.g(0, 1, 0))) }))
	specInternalEnergyT = swSpec(tState(func(s *state) dual {
		return s.g(0, 0, 0).sub(s.bigT().mul(s.g(0, 1, 0))).sub(s.absPa().mul(s.g(0, 0, 1)))
	}))
	specCpT                 = swSpec(tState(func(s *state) dual { return s.bigT().neg().mul(s.g(0, 2, 0)) }))
	specChemPotentialWaterT = swSpec(tState(func(s *state) dual {
		if s.sa == 0 {
			return s.g(0, 0, 0).div(dk(1000))
		}
		return s.g(0, 0, 0).sub(s.saD().mul(s.g(1, 0, 0))).div(dk(1000))
	}))
	specChemPotentialRelativeT = swSpec(tState(func(s *state) dual { return s.g(1, 0, 0) }))
	specDilutionCoefficientT   = swSpec(tState(func(s *state) dual { return s.saD().mul(s.g(2, 0, 0)) }))
)

type plain3Fn[T Float] = func(sa, t, p T) (T, error)

func u3[T Float](sp spec, f plain3Fn[T], sa, t, p Measured[T]) (Uncertain[T], error) {
	x, err := f(sa.Value, t.Value, p.Value)
	return uOne(sp, x, err, sa, t, p)
}

func prop3[T Float](sp spec, f plain3Fn[T], v, u []T, r [][]T) (Uncertain[T], error) {
	x, err := plain3(f, v)
	return propOne(sp, x, err, v, u, r)
}
