package teos10

// Uncertain forms of the conservative-temperature conversions and of the properties of
// (sa, ct, p). The derivatives are native Go ports of src/conservative.rs and src/ct_props.rs.

func g0(ns, nt uint32, sa, t float64) float64 { return gibbsUnchecked(ns, nt, 0, sa, t, 0.0) }

// hSa and hX are the partial derivatives of the potential enthalpy h0(sa, x).
func hSa(sa, x float64) float64 { return g0(1, 0, sa, x) - (T0+x)*g0(1, 1, sa, x) }
func hX(sa, x float64) float64  { return -(T0 + x) * g0(0, 2, sa, x) }

func requireSaSlope(sa float64) error {
	if sa <= 0 {
		return errSlope
	}
	return nil
}

// ptFromCtDerivs gives the root pt of h0(sa, pt) / cp0 = ct and its gradient [sa, ct].
func ptFromCtDerivs(sa, ct float64, needSA bool) (root float64, grad [2]float64, err error) {
	x, err := PtFromCt(sa, ct)
	if err != nil {
		return 0, [2]float64{}, err
	}
	hx := hX(sa, x)
	ds := 0.0
	if needSA {
		if slopeErr := requireSaSlope(sa); slopeErr != nil {
			return 0, [2]float64{}, slopeErr
		}
		ds = -hSa(sa, x) / hx
	}
	return x, [2]float64{ds, Cp0 / hx}, nil
}

// ptFromEntropyDerivs gives the root pt of -g_t(sa, pt, 0) = entropy and its gradient.
func ptFromEntropyDerivs(sa, entropy float64, needSA bool) (root float64, grad [2]float64, err error) {
	x, err := PtFromEntropy(sa, entropy)
	if err != nil {
		return 0, [2]float64{}, err
	}
	gtt := g0(0, 2, sa, x)
	ds := 0.0
	if needSA {
		if slopeErr := requireSaSlope(sa); slopeErr != nil {
			return 0, [2]float64{}, slopeErr
		}
		ds = -g0(1, 1, sa, x) / gtt
	}
	return x, [2]float64{ds, -1 / gtt}, nil
}

func entropyFromPtGradient(v []float64, need []bool) ([]float64, error) {
	sa, pt := v[0], v[1]
	ds := 0.0
	if need[0] {
		if err := requireSaSlope(sa); err != nil {
			return nil, err
		}
		ds = -g0(1, 1, sa, pt)
	}
	return []float64{ds, -g0(0, 2, sa, pt)}, nil
}

func ptFromEntropyGradient(v []float64, need []bool) ([]float64, error) {
	_, d, err := ptFromEntropyDerivs(v[0], v[1], need[0])
	return d[:], err
}

func entropyFromCtGradient(v []float64, need []bool) ([]float64, error) {
	sa, ct := v[0], v[1]
	pt, d, err := ptFromCtDerivs(sa, ct, need[0])
	if err != nil {
		return nil, err
	}
	gtt := g0(0, 2, sa, pt)
	ds := 0.0
	if need[0] {
		ds = -g0(1, 1, sa, pt) - gtt*d[0]
	}
	return []float64{ds, -gtt * d[1]}, nil
}

func ctFromEntropyGradient(v []float64, need []bool) ([]float64, error) {
	sa, entropy := v[0], v[1]
	pt, d, err := ptFromEntropyDerivs(sa, entropy, need[0])
	if err != nil {
		return nil, err
	}
	ds := 0.0
	if need[0] {
		ds = (hSa(sa, pt) + hX(sa, pt)*d[0]) / Cp0
	}
	return []float64{ds, hX(sa, pt) * d[1] / Cp0}, nil
}

func potEnthalpyGradient(v []float64, need []bool) ([]float64, error) {
	sa, pt := v[0], v[1]
	ds := 0.0
	if need[0] {
		if err := requireSaSlope(sa); err != nil {
			return nil, err
		}
		ds = hSa(sa, pt)
	}
	return []float64{ds, hX(sa, pt)}, nil
}

func ctFromPtGradient(v []float64, need []bool) ([]float64, error) {
	g, err := potEnthalpyGradient(v, need)
	if err != nil {
		return nil, err
	}
	return []float64{g[0] / Cp0, g[1] / Cp0}, nil
}

func ptFromCtGradient(v []float64, need []bool) ([]float64, error) {
	_, d, err := ptFromCtDerivs(v[0], v[1], need[0])
	return d[:], err
}

func ctFromTGradient(v []float64, need []bool) ([]float64, error) {
	sa, t, p := v[0], v[1], v[2]
	d, err := ptGradient(v, need)
	if err != nil {
		return nil, err
	}
	pt, err := Pt0FromT(sa, t, p)
	if err != nil {
		return nil, err
	}
	hx := hX(sa, pt)
	ds := 0.0
	if need[0] {
		ds = (hSa(sa, pt) + hx*d[0]) / Cp0
	}
	return []float64{ds, hx * d[1] / Cp0, hx * d[2] / Cp0}, nil
}

func tFromCtGradient(v []float64, need []bool) ([]float64, error) {
	sa, ct, p := v[0], v[1], v[2]
	pt, d, err := ptFromCtDerivs(sa, ct, need[0])
	if err != nil {
		return nil, err
	}
	a, err := ptGradient([]float64{sa, pt, 0, p}, []bool{need[0], true, false, true})
	if err != nil {
		return nil, err
	}
	ds := 0.0
	if need[0] {
		ds = a[0] + a[1]*d[0]
	}
	return []float64{ds, a[1] * d[1], a[3]}, nil
}

// ctState is the state of a property of (sa, ct, p) with the in-situ and potential temperatures.
type ctState struct {
	state
	pt dual
}

func stateCT(v []float64, need []bool) (*ctState, error) {
	sa, ct, p := v[0], v[1], v[2]
	tg, err := tFromCtGradient(v, need)
	if err != nil {
		return nil, err
	}
	pt, pg, err := ptFromCtDerivs(sa, ct, need[0])
	if err != nil {
		return nil, err
	}
	t, err := PtFromT(sa, pt, 0.0, p)
	if err != nil {
		return nil, err
	}
	return &ctState{
		state: state{sa: sa, t: dual{t, [3]float64{tg[0], tg[1], tg[2]}}, p: p, needSA: need[0]},
		pt:    dual{pt, [3]float64{pg[0], pg[1], 0}},
	}, nil
}

// gSurfaceS gives g_s(sa, pt, 0) with its partial derivatives.
func (s *ctState) gSurfaceS() dual {
	sa, x := s.sa, s.pt.v
	ds := 0.0
	if s.needSA {
		ds = gibbsUnchecked(2, 0, 0, sa, x, 0.0)
	}
	dx := gibbsUnchecked(1, 1, 0, sa, x, 0.0)
	return dual{
		gibbsUnchecked(1, 0, 0, sa, x, 0.0),
		[3]float64{ds + dx*s.pt.d[0], dx * s.pt.d[1], dx * s.pt.d[2]},
	}
}

func (s *ctState) bigPt() dual { return dual{T0 + s.pt.v, s.pt.d} }

func ctGrad(f func(s *ctState) dual) gradFn {
	return func(v []float64, need []bool) ([]float64, error) {
		s, err := stateCT(v, need)
		if err != nil {
			return nil, err
		}
		d := f(s).d
		return d[:], nil
	}
}

func alphaD(s *ctState) dual {
	top := s.g(0, 1, 1).neg().mul(dk(Cp0))
	return top.div(s.g(0, 0, 1).mul(s.bigPt()).mul(s.g(0, 2, 0)))
}

func betaD(s *ctState) dual {
	dtDsa := s.gSurfaceS().div(s.bigPt()).sub(s.g(1, 1, 0)).div(s.g(0, 2, 0))
	return s.g(1, 0, 1).add(s.g(0, 1, 1).mul(dtDsa)).neg().div(s.g(0, 0, 1))
}

func enthalpyD(s *ctState) dual {
	return s.g(0, 0, 0).sub(dk(T0).add(s.t).mul(s.g(0, 1, 0)))
}

func needSaSlope(f gradFn) gradFn {
	return func(v []float64, need []bool) ([]float64, error) {
		if need[0] {
			if err := requireSaSlope(v[0]); err != nil {
				return nil, err
			}
		}
		return f(v, need)
	}
}

var (
	rhoCtGradient     = ctGrad(func(s *ctState) dual { return dk(1).div(s.g(0, 0, 1)) })
	specvolCtGradient = ctGrad(func(s *ctState) dual { return s.g(0, 0, 1) })
	alphaCtGradient   = ctGrad(alphaD)
	betaCtGradient    = ctGrad(betaD)
	soundCtGradient   = ctGrad(func(s *ctState) dual {
		thermal, mixed := s.g(0, 2, 0), s.g(0, 1, 1)
		return s.g(0, 0, 1).mul(thermal.div(mixed.mul(mixed).sub(thermal.mul(s.g(0, 0, 2)))).sqrt())
	})
	enthalpyCtGradient = ctGrad(enthalpyD)
	energyCtGradient   = ctGrad(func(s *ctState) dual {
		return enthalpyD(s).sub(s.absPa().mul(s.g(0, 0, 1)))
	})
	kappaCtGradient = needSaSlope(ctGrad(func(s *ctState) dual {
		volume, thermal := s.g(0, 0, 1), s.g(0, 2, 0)
		mixed, pressure := s.g(0, 1, 1), s.g(0, 0, 2)
		return mixed.mul(mixed).sub(thermal.mul(pressure)).div(volume.mul(thermal))
	}))
	alphaOnBetaGradient = needSaSlope(ctGrad(func(s *ctState) dual { return alphaD(s).div(betaD(s)) }))
)

func sigmaGradient(pRef float64) gradFn {
	return func(v []float64, need []bool) ([]float64, error) {
		g, err := rhoCtGradient([]float64{v[0], v[1], pRef}, []bool{need[0], need[1], false})
		if err != nil {
			return nil, err
		}
		return []float64{g[0], g[1]}, nil
	}
}

func specvolAnomGradient(v []float64, need []bool) ([]float64, error) {
	g, err := specvolCtGradient(v, need)
	if err != nil {
		return nil, err
	}
	fixed, err := specvolCtGradient([]float64{Sso, 0, v[2]}, []bool{false, false, true})
	if err != nil {
		return nil, err
	}
	g[2] -= fixed[2]
	return g, nil
}

func dynamicEnthalpyGradient(v []float64, need []bool) ([]float64, error) {
	g, err := enthalpyCtGradient(v, need)
	if err != nil {
		return nil, err
	}
	g[1] -= Cp0
	return g, nil
}

func saFromRhoGradient(v []float64, _ []bool) ([]float64, error) {
	r0, ct, p := v[0], v[1], v[2]
	sa, err := SaFromRho(r0, ct, p)
	if err != nil {
		return nil, err
	}
	if sa == 0 {
		return []float64{0, 0, 0}, nil
	}
	g, err := rhoCtGradient([]float64{sa, ct, p}, []bool{true, true, true})
	if err != nil {
		return nil, err
	}
	return []float64{1 / g[0], -g[1] / g[0], -g[2] / g[0]}, nil
}

func ctMaxdensityGradient(v []float64, need []bool) ([]float64, error) {
	sa, p := v[0], v[1]
	if need[0] {
		if err := requireSaSlope(sa); err != nil {
			return nil, err
		}
	}
	ct, err := CtMaxdensity(sa, p)
	if err != nil {
		return nil, err
	}
	g, err := alphaCtGradient([]float64{sa, ct, p}, []bool{need[0], true, true})
	if err != nil {
		return nil, err
	}
	return []float64{-g[0] / g[1], -g[2] / g[1]}, nil
}

func ctFromEnthalpyGradient(v []float64, need []bool) ([]float64, error) {
	sa, h, p := v[0], v[1], v[2]
	ct, err := CtFromEnthalpy(sa, h, p)
	if err != nil {
		return nil, err
	}
	e, err := enthalpyCtGradient([]float64{sa, ct, p}, []bool{need[0], true, true})
	if err != nil {
		return nil, err
	}
	return []float64{-e[0] / e[1], 1 / e[1], -e[2] / e[1]}, nil
}

func mkSpec(names []string, lim []bool, g gradFn) spec {
	return spec{names: names, limited: lim, grad: g}
}

var (
	nSaX = []string{"sa", "pt"}
	lTF  = []bool{true, false}
	lTFT = []bool{true, false, true}
)

var (
	specEntropyFromPt     = mkSpec(nSaX, lTF, entropyFromPtGradient)
	specPtFromEntropy     = mkSpec([]string{"sa", "entropy"}, lTF, ptFromEntropyGradient)
	specEntropyFromCt     = mkSpec([]string{"sa", "ct"}, lTF, entropyFromCtGradient)
	specCtFromEntropy     = mkSpec([]string{"sa", "entropy"}, lTF, ctFromEntropyGradient)
	specPotEnthalpyFromPt = mkSpec(nSaX, lTF, potEnthalpyGradient)
	specCtFromPt          = mkSpec(nSaX, lTF, ctFromPtGradient)
	specPtFromCt          = mkSpec([]string{"sa", "ct"}, lTF, ptFromCtGradient)
	specCtFromT           = mkSpec([]string{"sa", "t", "p"}, lTFT, ctFromTGradient)
	specTFromCt           = mkSpec([]string{"sa", "ct", "p"}, lTFT, tFromCtGradient)
	specCtFromEnthalpy    = mkSpec([]string{"sa", "h", "p"}, lTFT, ctFromEnthalpyGradient)

	specCt3         = func(g gradFn) spec { return mkSpec([]string{"sa", "ct", "p"}, lTFT, g) }
	specRho         = specCt3(rhoCtGradient)
	specSpecvol     = specCt3(specvolCtGradient)
	specAlpha       = specCt3(alphaCtGradient)
	specBeta        = specCt3(betaCtGradient)
	specSoundSpeed  = specCt3(soundCtGradient)
	specEnthalpy    = specCt3(enthalpyCtGradient)
	specInternalEn  = specCt3(energyCtGradient)
	specKappa       = specCt3(kappaCtGradient)
	specAlphaOnBeta = specCt3(alphaOnBetaGradient)
	specSpecvolAnom = specCt3(specvolAnomGradient)
	specDynEnthalpy = specCt3(dynamicEnthalpyGradient)
	specSaFromRho   = mkSpec([]string{"rho", "ct", "p"}, lTFT, saFromRhoGradient)
	specCtMaxdens   = mkSpec([]string{"sa", "p"}, []bool{true, true}, ctMaxdensityGradient)
	specSigma0      = mkSpec([]string{"sa", "ct"}, lTF, sigmaGradient(0))
	specSigma1      = mkSpec([]string{"sa", "ct"}, lTF, sigmaGradient(1000))
	specSigma2      = mkSpec([]string{"sa", "ct"}, lTF, sigmaGradient(2000))
	specSigma3      = mkSpec([]string{"sa", "ct"}, lTF, sigmaGradient(3000))
	specSigma4      = mkSpec([]string{"sa", "ct"}, lTF, sigmaGradient(4000))
)
