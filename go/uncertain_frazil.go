package teos10

import "math"

// Uncertain forms of FrazilRatiosAdiabatic, FrazilProperties and FrazilPropertiesPotential, with
// the derivatives of src/frazil.rs. The seam between the liquid and the ice regime is kept: near
// it the larger of the two standard deviations is used and the near_limit warning names the
// enthalpy input.

// gradStd gives the standard deviation of a gradient with the inputs' standard deviations u and
// the correlation matrix r (nil means no correlation).
func gradStd(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			v += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

// freezingEnthalpyD gives the enthalpy (or potential enthalpy) on the freezing curve with its
// gradient [sa, p].
func freezingEnthalpyD(sa, p float64, pot bool) (enthalpy float64, grad [2]float64, err error) {
	s, pt, err := freezeState(sa, p, true)
	if err != nil {
		return 0, [2]float64{}, err
	}
	if pot {
		g := ctOfState(s, pt)
		ct, ctErr := CtFreezing(sa, p)
		if ctErr != nil {
			return 0, [2]float64{}, &PlainError{ctErr}
		}
		return Cp0 * ct, [2]float64{Cp0 * g[0], Cp0 * g[2]}, nil
	}
	h := s.g(0, 0, 0).sub(dk(T0).add(s.t).mul(s.g(0, 1, 0)))
	return h.v, [2]float64{h.d[0], h.d[2]}, nil
}

func frazilSeamMargin(v, u []float64, r [][]float64, pot bool) (margin, sd float64, err error) {
	hf, g, err := freezingEnthalpyD(v[0], v[2], pot)
	if err != nil {
		return 0, 0, err
	}
	return v[1] - hf, gradStd([]float64{-g[0], 1, -g[1]}, u, r), nil
}

type frazilRows [3][3]float64

func frazilLiquidRows(v []float64, pot bool) (frazilRows, error) {
	sab, h, p := v[0], v[1], v[2]
	ctRow := [3]float64{0, 1 / Cp0, 0}
	if !pot {
		ct, err := CtFromEnthalpy(sab, h, p)
		if err != nil {
			return frazilRows{}, &PlainError{err}
		}
		g, err := enthalpyCtGradient([]float64{sab, ct, p}, []bool{true, true, true})
		if err != nil {
			return frazilRows{}, err
		}
		ctRow = [3]float64{-g[0] / g[1], 1 / g[1], -g[2] / g[1]}
	}
	return frazilRows{{1, 0, 0}, ctRow, {}}, nil
}

func frazilIceRows(v []float64, sa, w float64, pot bool) (frazilRows, error) {
	p := v[2]
	s, pt, err := freezeState(sa, p, true)
	if err != nil {
		return frazilRows{}, err
	}
	hLiq, g, err := freezingEnthalpyD(sa, p, pot)
	if err != nil {
		return frazilRows{}, err
	}
	hs, hp := g[0], g[1]
	var hIce, his, hip float64
	if pot {
		pt0, err := Pt0FromTIce(s.t.v, p)
		if err != nil {
			return frazilRows{}, &PlainError{err}
		}
		gtt0 := iceGibbs64(2, 0, pt0, 0.0)
		gtt := iceGibbs64(2, 0, s.t.v, p)
		gtp := DbarToPa * iceGibbs64(1, 1, s.t.v, p)
		hiceT := -(T0 + pt0) * gtt0
		his, hip = hiceT*gtt*s.t.d[0]/gtt0, hiceT*(gtt*s.t.d[2]+gtp)/gtt0
		hIce, err = PotEnthalpyIceFreezing(sa, p)
		if err != nil {
			return frazilRows{}, &PlainError{err}
		}
	} else {
		t := s.t.v
		hIce = iceGibbs64(0, 0, t, p) - (T0+t)*iceGibbs64(1, 0, t, p)
		ht := -(T0 + t) * iceGibbs64(2, 0, t, p)
		hpp := DbarToPa * (iceGibbs64(0, 1, t, p) - (T0+t)*iceGibbs64(1, 1, t, p))
		his, hip = ht*s.t.d[0], ht*s.t.d[2]+hpp
	}
	keep := 1 - w
	phiW := -hLiq + hIce + (keep*hs+w*his)*sa/keep
	phiS := (keep*hs + w*his) / keep
	phiP := keep*hp + w*hip
	dw := [3]float64{-phiS / phiW, 1 / phiW, -phiP / phiW}
	var saRow, ctRow [3]float64
	for i, d := range dw {
		saRow[i] = sa / keep * d
	}
	saRow[0] += 1 / keep
	cg := ctOfState(s, pt)
	for i, d := range saRow {
		ctRow[i] = cg[0] * d
	}
	ctRow[2] += cg[2]
	return frazilRows{saRow, ctRow, dw}, nil
}

func frazilIce(v []float64, margin float64, pot bool) (frazilRows, error) {
	sa, w := v[0], 0.0
	if margin < 0 {
		var err error
		if pot {
			sa, _, w, err = FrazilPropertiesPotential(v[0], v[1], v[2])
		} else {
			sa, _, w, err = FrazilProperties(v[0], v[1], v[2])
		}
		if err != nil {
			return frazilRows{}, &PlainError{err}
		}
	}
	return frazilIceRows(v, sa, w, pot)
}

func frazilGradient(v []float64, k int, u []float64, r [][]float64, pot bool) ([]float64, error) {
	margin, sd, err := frazilSeamMargin(v, u, r, pot)
	if err != nil {
		return nil, err
	}
	liquid := func(v []float64) (frazilRows, error) { return frazilLiquidRows(v, pot) }
	ice := func(v []float64) (frazilRows, error) { return frazilIce(v, margin, pot) }
	row := func(rows frazilRows) [3]float64 { return rows[k] }
	if math.Abs(margin) > 2*sd {
		var rows frazilRows
		if margin >= 0 {
			rows, err = liquid(v)
		} else {
			rows, err = ice(v)
		}
		if err != nil {
			return nil, err
		}
		x := row(rows)
		return x[:], nil
	}
	lr, err := liquid(v)
	if err != nil {
		return nil, err
	}
	ir, err := ice(v)
	if err != nil {
		return nil, err
	}
	a, b := row(lr), row(ir)
	if gradStd(a[:], u, r) >= gradStd(b[:], u, r) {
		return a[:], nil
	}
	return b[:], nil
}

// frazilRatiosGradient gives the gradient [sa, p, w_ih] of output k of FrazilRatiosAdiabatic.
func frazilRatiosGradient(k int) gradFn {
	return func(v []float64, _ []bool) ([]float64, error) {
		sa, p, w := v[0], v[1], v[2]
		s, pt, err := freezeState(sa, p, true)
		if err != nil {
			return nil, err
		}
		cs := &ctState{state: *s, pt: pt}
		saD := s.saD()
		d, dp := freezeTerms(s)
		ts := saD.mul(s.g(2, 0, 0)).div(d)
		tp := dp.neg().div(d)
		a := cs.bigPt()
		thermal := s.g(0, 2, 0)
		saline := cs.gSurfaceS().sub(a.mul(s.g(1, 1, 0)))
		ctS := saline.sub(a.mul(thermal).mul(ts)).div(dk(Cp0))
		ctP := a.neg().mul(s.g(0, 1, 1).add(thermal.mul(tp))).div(dk(Cp0))
		eta := s.g(0, 1, 0).neg()
		etaS, etaT, etaP := s.g(1, 1, 0).neg(), s.g(0, 2, 0).neg(), s.g(0, 1, 1).neg()
		ice, iceT, iceP := iceD(s, 1, 0).neg(), iceD(s, 2, 0).neg(), iceD(s, 1, 1).neg()
		keep, wd := dk(1-w), dk(w)
		perSa := ice.sub(eta).mul(keep).div(saD).add(keep.mul(etaS.add(etaT.mul(ts)))).add(wd.mul(iceT).mul(ts))
		perP := keep.mul(etaP.add(etaT.mul(tp))).add(wd.mul(iceP.add(iceT.mul(tp))))
		dsaDp := perP.neg().div(perSa)
		dctDp := ctS.mul(dsaDp).add(ctP)
		ratio := dsaDp.div(dctDp)
		dperSaW := -ice.sub(eta).v/sa - etaS.add(etaT.mul(ts)).v + iceT.mul(ts).v
		dperPW := -etaP.add(etaT.mul(tp)).v + iceP.add(iceT.mul(tp)).v
		ddsaW := -(dperPW*perSa.v - perP.v*dperSaW) / (perSa.v * perSa.v)
		dctW := ctS.v * ddsaW
		dratioW := (ddsaW*dctDp.v - dsaDp.v*dctW) / (dctDp.v * dctDp.v)
		switch k {
		case 0:
			return []float64{ratio.d[0], ratio.d[2], dratioW}, nil
		case 1:
			return []float64{dsaDp.d[0], dsaDp.d[2], ddsaW}, nil
		}
		return []float64{dctDp.d[0], dctDp.d[2], dctW}, nil
	}
}

// addNear adds the near_limit warning for a name when the result has none.
func addNear[T Float](o Uncertain[T], err error, name string) (Uncertain[T], error) {
	if err == nil && name != "" && o.Err == nil && o.Warning == nil {
		o.Warning = &Warning{WarningNearLimit, name}
	}
	return o, err
}

func anyNonzero[T Float](u []T) bool {
	for _, x := range u {
		if x != 0 {
			return true
		}
	}
	return false
}

func frazilRatiosNames() []string { return []string{"sa", "p", "w_ih"} }

func frazilRatiosAll[T Float](plain [3]T, plainErr error, v, u []T, r [][]T, exact bool, in []Measured[T]) ([]Uncertain[T], error) {
	near := ""
	if anyNonzero(u) && len(v) == 3 {
		near = upperNear(v, u, []float64{nan, nan, 1}, []bool{false, false, false}, frazilRatiosNames())
	}
	return perOutput(3, func(k int) (Uncertain[T], error) {
		sp := spec{names: frazilRatiosNames(), limited: []bool{true, true, true}, grad: frazilRatiosGradient(k)}
		var o Uncertain[T]
		var err error
		if exact {
			o, err = uOne(sp, plain[k], plainErr, in...)
		} else {
			o, err = propOne(sp, plain[k], plainErr, v, u, r)
		}
		return addNear(o, err, near)
	})
}

// FrazilRatiosAdiabaticU gives the three outputs [dSA/dCT, dSA/dp, dCT/dp] with their standard deviations.
func FrazilRatiosAdiabaticU[T Float](sa, p, wIh Measured[T]) ([]Uncertain[T], error) {
	a, b, c, err := FrazilRatiosAdiabatic(sa.Value, p.Value, wIh.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	in := []Measured[T]{sa, p, wIh}
	v := []T{sa.Value, p.Value, wIh.Value}
	u := []T{sa.StdDev, p.StdDev, wIh.StdDev}
	return frazilRatiosAll([3]T{a, b, c}, nil, v, u, nil, true, in)
}

// FrazilRatiosAdiabaticPropagate gives the three outputs with standard deviation and gradient for [sa, p, w_ih].
func FrazilRatiosAdiabaticPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	var plain [3]T
	var err error
	if len(value) == 3 {
		plain[0], plain[1], plain[2], err = FrazilRatiosAdiabatic(value[0], value[1], value[2])
	}
	return frazilRatiosAll(plain, err, value, stdDev, correlation, false, nil)
}

func frazilAll[T Float](pot bool, names []string, plain [3]T, plainErr error, v, u []T, r [][]T) ([]Uncertain[T], error) {
	near := ""
	if plainErr == nil && len(v) == 3 && len(u) == 3 && anyNonzero(u) {
		if m, sd, err := frazilSeamMargin(f64s(v), f64s(u), f64matrix(r), pot); err == nil && math.Abs(m) <= 2*sd {
			near = names[1]
		}
	}
	uf, rf := f64s(u), f64matrix(r)
	return perOutput(3, func(k int) (Uncertain[T], error) {
		sp := spec{names: names, limited: []bool{true, false, true}, grad: func(x []float64, _ []bool) ([]float64, error) {
			return frazilGradient(x, k, uf, rf, pot)
		}}
		o, err := propOne(sp, plain[k], plainErr, v, u, r)
		return addNear(o, err, near)
	})
}

// frazilU gives the U form: with all inputs exact the result is the plain value with std_dev 0.
func frazilU[T Float](pot bool, names []string, plain [3]T, in ...Measured[T]) ([]Uncertain[T], error) {
	v := []T{in[0].Value, in[1].Value, in[2].Value}
	u := []T{in[0].StdDev, in[1].StdDev, in[2].StdDev}
	if !anyNonzero(u) {
		out := make([]Uncertain[T], 3)
		for k := range out {
			out[k] = Uncertain[T]{Value: plain[k]}
		}
		return out, nil
	}
	out, err := frazilAll(pot, names, plain, nil, v, u, nil)
	for i := range out {
		out[i].Gradient = nil
	}
	return out, err
}

var (
	frazilNames    = []string{"sa_bulk", "h_bulk", "p"}
	frazilPotNames = []string{"sa_bulk", "h_pot_bulk", "p"}
)

// FrazilPropertiesU gives the three outputs [sa, ct, w] with their standard deviations.
func FrazilPropertiesU[T Float](saBulk, hBulk, p Measured[T]) ([]Uncertain[T], error) {
	a, b, c, err := FrazilProperties(saBulk.Value, hBulk.Value, p.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	return frazilU(false, frazilNames, [3]T{a, b, c}, saBulk, hBulk, p)
}

// FrazilPropertiesPropagate gives the three outputs with standard deviation and gradient for [sa_bulk, h_bulk, p].
func FrazilPropertiesPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	var plain [3]T
	var err error
	if len(value) == 3 {
		plain[0], plain[1], plain[2], err = FrazilProperties(value[0], value[1], value[2])
	}
	return frazilAll(false, frazilNames, plain, err, value, stdDev, correlation)
}

// FrazilPropertiesPotentialU gives the three outputs [sa, ct, w] with their standard deviations.
func FrazilPropertiesPotentialU[T Float](saBulk, hPotBulk, p Measured[T]) ([]Uncertain[T], error) {
	a, b, c, err := FrazilPropertiesPotential(saBulk.Value, hPotBulk.Value, p.Value)
	if err != nil {
		return nil, &PlainError{err}
	}
	return frazilU(true, frazilPotNames, [3]T{a, b, c}, saBulk, hPotBulk, p)
}

// FrazilPropertiesPotentialPropagate gives the three outputs with standard deviation and gradient for [sa_bulk, h_pot_bulk, p].
func FrazilPropertiesPotentialPropagate[T Float](value, stdDev []T, correlation [][]T) ([]Uncertain[T], error) {
	var plain [3]T
	var err error
	if len(value) == 3 {
		plain[0], plain[1], plain[2], err = FrazilPropertiesPotential(value[0], value[1], value[2])
	}
	return frazilAll(true, frazilPotNames, plain, err, value, stdDev, correlation)
}
