package teos10

import "errors"

// Uncertain forms of CtFirstDerivatives and CtFirstDerivativesWrtT, with the derivatives of
// src/conservative.rs (wrt_t_state and wrt_t_outputs). Each output has its own standard deviation.

// perOutput runs one propagation for each output. An output with no finite slope is an
// unavailable Uncertain; any other error stops the whole call.
func perOutput[T Float](n int, run func(k int) (Uncertain[T], error)) ([]Uncertain[T], error) {
	out := make([]Uncertain[T], n)
	for k := range out {
		o, err := run(k)
		var ue *UnavailableError
		if errors.As(err, &ue) {
			o, err = unavailable[T](ue.Reason), nil
		}
		if err != nil {
			return nil, err
		}
		out[k] = o
	}
	return out, nil
}

// ctFirstWrtTGradient gives the gradient of output k of [CT_SA, CT_t, CT_p] for [sa, t, p].
func ctFirstWrtTGradient(k int) gradFn {
	return func(v []float64, need []bool) ([]float64, error) {
		sa, t, p := v[0], v[1], v[2]
		pg, err := ptGradient(v, []bool{need[0], true, true})
		if err != nil {
			return nil, err
		}
		pt, err := Pt0FromT(sa, t, p)
		if err != nil {
			return nil, &PlainError{err}
		}
		s := &ctState{
			state: state{sa: sa, t: dual{t, [3]float64{0, 1, 0}}, p: p, needSA: need[0]},
			pt:    dual{pt, [3]float64{pg[0], pg[1], pg[2]}},
		}
		big := s.bigPt()
		var o dual
		switch k {
		case 0:
			if sa <= 0 {
				return nil, &UnavailableError{"sa: the right limit of the output at sa = 0 has no derivative"}
			}
			o = s.gSurfaceS().sub(big.mul(s.g(1, 1, 0))).div(dk(Cp0))
		case 1:
			o = big.neg().div(dk(Cp0)).mul(s.g(0, 2, 0))
		default:
			o = big.neg().div(dk(Cp0)).mul(s.g(0, 1, 1))
		}
		return o.d[:], nil
	}
}

func ctFirstGradient(k int) gradFn {
	g := ctFirstWrtTGradient(k)
	return func(v []float64, need []bool) ([]float64, error) {
		o, err := g([]float64{v[0], v[1], 0}, []bool{need[0], need[1], false})
		if err != nil {
			return nil, err
		}
		return o[:2], nil
	}
}

func ctFirstSpecs(wrtT bool) []spec {
	out := make([]spec, 3)
	for k := range out {
		if wrtT {
			out[k] = spec{names: []string{"sa", "t", "p"}, limited: []bool{true, false, true}, grad: ctFirstWrtTGradient(k)}
		} else {
			out[k] = spec{names: []string{"sa", "pt"}, limited: []bool{true, false}, grad: ctFirstGradient(k)}
		}
	}
	return out
}

// CtFirstDerivativesWrtTU gives the three outputs [CT_SA, CT_t, CT_p] with their standard deviations.
func CtFirstDerivativesWrtTU[T Float](sa, t, p Measured[T]) ([]Uncertain[T], error) {
	plain, err := CtFirstDerivativesWrtT(sa.Value, t.Value, p.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	sp := ctFirstSpecs(true)
	return perOutput(3, func(k int) (Uncertain[T], error) { return uOne(sp[k], plain[k], nil, sa, t, p) })
}

// CtFirstDerivativesWrtTPropagate gives the three outputs with standard deviation and gradient for [sa, t, p].
func CtFirstDerivativesWrtTPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	sp := ctFirstSpecs(true)
	var plain [3]T
	var err error
	if len(value) == 3 {
		plain, err = CtFirstDerivativesWrtT(value[0], value[1], value[2])
	}
	return perOutput(3, func(k int) (Uncertain[T], error) { return propOne(sp[k], plain[k], err, value, stdDev, correlation) })
}

// CtFirstDerivativesU gives the two outputs [CT_SA, CT_pt] with their standard deviations.
func CtFirstDerivativesU[T Float](sa, pt Measured[T]) ([]Uncertain[T], error) {
	plain, err := CtFirstDerivatives(sa.Value, pt.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	sp := ctFirstSpecs(false)
	return perOutput(2, func(k int) (Uncertain[T], error) { return uOne(sp[k], plain[k], nil, sa, pt) })
}

// CtFirstDerivativesPropagate gives the two outputs with standard deviation and gradient for [sa, pt].
func CtFirstDerivativesPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	sp := ctFirstSpecs(false)
	var plain [2]T
	var err error
	if len(value) == 2 {
		plain, err = CtFirstDerivatives(value[0], value[1])
	}
	return perOutput(2, func(k int) (Uncertain[T], error) { return propOne(sp[k], plain[k], err, value, stdDev, correlation) })
}
