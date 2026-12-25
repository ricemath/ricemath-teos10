package teos10

import "math"

// Uncertain forms of the ice functions of (t, p). The derivatives follow src/ice.rs: exact
// derivatives of the Gibbs function of ice Ih to order 3, and the implicit function theorem for
// the potential-temperature roots.

// idual is a value with its derivative with respect to one input.
type idual struct{ v, d float64 }

func (a idual) sub(b idual) idual { return idual{a.v - b.v, a.d - b.d} }
func (a idual) mul(b idual) idual { return idual{a.v * b.v, float64(a.d*b.v) + float64(a.v*b.d)} }
func (a idual) div(b idual) idual {
	return idual{a.v / b.v, (float64(a.d*b.v) - float64(a.v*b.d)) / float64(b.v*b.v)}
}
func (a idual) neg() idual { return idual{-a.v, -a.d} }
func (a idual) sqrt() idual {
	r := math.Sqrt(a.v)
	return idual{r, a.d / (2 * r)}
}

// iceExpr gives a function of t and p as an expression of the Gibbs derivatives. g(a, b) is the
// derivative of order (a, b), kt is T0 + t and pa the absolute pressure in Pa.
type iceExpr func(g func(a, b uint32) idual, kt, pa idual) idual

func iceTop(g func(a, b uint32) idual) idual {
	return g(1, 1).mul(g(1, 1)).sub(g(2, 0).mul(g(0, 2)))
}

func iceEnthalpyExpr(g func(a, b uint32) idual, kt idual) idual {
	return g(0, 0).sub(kt.mul(g(1, 0)))
}

var iceExprs = map[string]iceExpr{
	"rho":     func(g func(a, b uint32) idual, _, _ idual) idual { return idual{1, 0}.div(g(0, 1)) },
	"entropy": func(g func(a, b uint32) idual, _, _ idual) idual { return g(1, 0).neg() },
	"enthalpy": func(g func(a, b uint32) idual, kt, _ idual) idual {
		return iceEnthalpyExpr(g, kt)
	},
	"internal_energy": func(g func(a, b uint32) idual, kt, pa idual) idual {
		return iceEnthalpyExpr(g, kt).sub(pa.mul(g(0, 1)))
	},
	"cp":      func(g func(a, b uint32) idual, kt, _ idual) idual { return kt.mul(g(2, 0)).neg() },
	"specvol": func(g func(a, b uint32) idual, _, _ idual) idual { return g(0, 1) },
	"alpha":   func(g func(a, b uint32) idual, _, _ idual) idual { return g(1, 1).div(g(0, 1)) },
	"kappa_t": func(g func(a, b uint32) idual, _, _ idual) idual { return g(0, 2).div(g(0, 1)).neg() },
	"kappa": func(g func(a, b uint32) idual, _, _ idual) idual {
		return iceTop(g).div(g(0, 1).mul(g(2, 0)))
	},
	"sound_speed": func(g func(a, b uint32) idual, _, _ idual) idual {
		return g(0, 1).mul(g(2, 0).div(iceTop(g)).sqrt())
	},
	"lapse":      func(g func(a, b uint32) idual, _, _ idual) idual { return g(1, 1).div(g(2, 0)).neg() },
	"press_coef": func(g func(a, b uint32) idual, _, _ idual) idual { return g(1, 1).div(g(0, 2)).neg() },
	"helmholtz": func(g func(a, b uint32) idual, _, pa idual) idual {
		return g(0, 0).sub(pa.mul(g(0, 1)))
	},
	"chem": func(g func(a, b uint32) idual, _, _ idual) idual { return g(0, 0) },
}

// iceDerivative gives the derivative of the expression with respect to input x (0 is t, 1 is
// p in dbar; the plain result is per Pa, so the p derivative has the factor DbarToPa).
func iceDerivative(e iceExpr, x int, t, p float64) float64 {
	g := func(a, b uint32) idual {
		d := 0.0
		if x == 0 {
			d = iceGibbs64(a+1, b, t, p)
		} else {
			d = DbarToPa * iceGibbs64(a, b+1, t, p)
		}
		return idual{iceGibbs64(a, b, t, p), d}
	}
	kt, pa := idual{T0 + t, 0}, idual{P0 + DbarToPa*p, 0}
	if x == 0 {
		kt.d = 1
	} else {
		pa.d = DbarToPa
	}
	return e(g, kt, pa).d
}

func iceSpec(e iceExpr) spec {
	return spec{
		names: []string{"t", "p"}, limited: []bool{false, true},
		grad: func(v []float64, _ []bool) ([]float64, error) {
			return []float64{iceDerivative(e, 0, v[0], v[1]), iceDerivative(e, 1, v[0], v[1])}, nil
		},
	}
}

func iceGibbsSpec(nt, np uint32) spec {
	return spec{
		names: []string{"t", "p"}, limited: []bool{false, true},
		grad: func(v []float64, _ []bool) ([]float64, error) {
			return []float64{iceGibbs64(nt+1, np, v[0], v[1]), DbarToPa * iceGibbs64(nt, np+1, v[0], v[1])}, nil
		},
	}
}

// iceRootSpec is the spec of the root x of g_t(x, pRef) = g_t(t, p) with the plain result x.
// With two inputs pRef is 0 (pt0FromTIce).
func iceRootSpec(x float64, n int) spec {
	names, limited := []string{"t", "p", "p_ref"}, []bool{false, true, true}
	return spec{
		names: names[:n], limited: limited[:n],
		grad: func(v []float64, _ []bool) ([]float64, error) {
			p, pRef := v[1], 0.0
			if n == 3 {
				pRef = v[2]
			}
			den := iceGibbs64(2, 0, x, pRef)
			g := []float64{iceGibbs64(2, 0, v[0], p) / den, DbarToPa * iceGibbs64(1, 1, v[0], p) / den}
			if n == 3 {
				g = append(g, -DbarToPa*iceGibbs64(1, 1, x, pRef)/den)
			}
			return g, nil
		},
	}
}

// ptSpec is the spec of the root of TFromPt0Ice: g_tt(x, p) dx = g_tt(pt0, 0) dpt0 - g_tp(x, p) dp.
func tFromPt0Spec(x float64) spec {
	return spec{
		names: []string{"pt0", "p"}, limited: []bool{false, true},
		grad: func(v []float64, _ []bool) ([]float64, error) {
			den := iceGibbs64(2, 0, x, v[1])
			return []float64{iceGibbs64(2, 0, v[0], 0) / den, -DbarToPa * iceGibbs64(1, 1, x, v[1]) / den}, nil
		},
	}
}

func u2[T Float](sp spec, f func(a, b T) (T, error), a, b Measured[T]) (Uncertain[T], error) {
	x, err := f(a.Value, b.Value)
	return uOne(sp, x, err, a, b)
}

func prop2[T Float](sp spec, f func(a, b T) (T, error), v, u []T, r [][]T) (Uncertain[T], error) {
	if len(v) != 2 {
		return propOne(sp, T(0), nil, v, u, r)
	}
	x, err := f(v[0], v[1])
	return propOne(sp, x, err, v, u, r)
}

// GibbsIceU gives GibbsIce of order (nt, np) with its standard deviation.
func GibbsIceU[T Float](nt, np uint32, t, p Measured[T]) (Uncertain[T], error) {
	x, err := GibbsIce(nt, np, t.Value, p.Value)
	return uOne(iceGibbsSpec(nt, np), x, err, t, p)
}

// GibbsIcePropagate gives GibbsIce of order (nt, np) with standard deviation and gradient for [t, p].
func GibbsIcePropagate[T Float](nt, np uint32, value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 2 {
		return propOne(iceGibbsSpec(nt, np), T(0), nil, value, stdDev, correlation)
	}
	x, err := GibbsIce(nt, np, value[0], value[1])
	return propOne(iceGibbsSpec(nt, np), x, err, value, stdDev, correlation)
}

// PtFromTIceU gives PtFromTIce with its standard deviation.
func PtFromTIceU[T Float](t, p, pRef Measured[T]) (Uncertain[T], error) {
	x, err := PtFromTIce(t.Value, p.Value, pRef.Value)
	return uOne(iceRootSpec(float64(x), 3), x, err, t, p, pRef)
}

// PtFromTIcePropagate gives PtFromTIce with standard deviation and gradient for [t, p, pRef].
func PtFromTIcePropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 3 {
		return propOne(iceRootSpec(0, 3), T(0), nil, value, stdDev, correlation)
	}
	x, err := PtFromTIce(value[0], value[1], value[2])
	return propOne(iceRootSpec(float64(x), 3), x, err, value, stdDev, correlation)
}

// Pt0FromTIceU gives Pt0FromTIce with its standard deviation.
func Pt0FromTIceU[T Float](t, p Measured[T]) (Uncertain[T], error) {
	x, err := Pt0FromTIce(t.Value, p.Value)
	return uOne(iceRootSpec(float64(x), 2), x, err, t, p)
}

// Pt0FromTIcePropagate gives Pt0FromTIce with standard deviation and gradient for [t, p].
func Pt0FromTIcePropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 2 {
		return propOne(iceRootSpec(0, 2), T(0), nil, value, stdDev, correlation)
	}
	x, err := Pt0FromTIce(value[0], value[1])
	return propOne(iceRootSpec(float64(x), 2), x, err, value, stdDev, correlation)
}

// TFromPt0IceU gives TFromPt0Ice with its standard deviation.
func TFromPt0IceU[T Float](pt0, p Measured[T]) (Uncertain[T], error) {
	x, err := TFromPt0Ice(pt0.Value, p.Value)
	return uOne(tFromPt0Spec(float64(x)), x, err, pt0, p)
}

// TFromPt0IcePropagate gives TFromPt0Ice with standard deviation and gradient for [pt0, p].
func TFromPt0IcePropagate[T Float](value, stdDev []T, correlation [][]T) (Uncertain[T], error) {
	if len(value) != 2 {
		return propOne(tFromPt0Spec(0), T(0), nil, value, stdDev, correlation)
	}
	x, err := TFromPt0Ice(value[0], value[1])
	return propOne(tFromPt0Spec(float64(x)), x, err, value, stdDev, correlation)
}
