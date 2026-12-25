package teos10

import "math"

// dual is a value with its partial derivatives for the three base variables.
// The operations follow the order of the Rust private type, so bits agree.
type dual struct {
	v float64
	d [3]float64
}

func dk(v float64) dual { return dual{v: v} }

func lin(a, b, c [3]float64) (o [3]float64) {
	for i := range o {
		o[i] = (c[0]*a[i] + c[1]*b[i]) / c[2]
	}
	return o
}

func (a dual) add(b dual) dual { return dual{a.v + b.v, lin(a.d, b.d, [3]float64{1, 1, 1})} }
func (a dual) sub(b dual) dual { return dual{a.v - b.v, lin(a.d, b.d, [3]float64{1, -1, 1})} }
func (a dual) mul(b dual) dual { return dual{a.v * b.v, lin(a.d, b.d, [3]float64{b.v, a.v, 1})} }
func (a dual) div(b dual) dual {
	return dual{a.v / b.v, lin(a.d, b.d, [3]float64{b.v, -a.v, b.v * b.v})}
}

func (a dual) neg() dual {
	return dual{-a.v, [3]float64{-a.d[0], -a.d[1], -a.d[2]}}
}

func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	return dual{r, [3]float64{a.d[0] / (2 * r), a.d[1] / (2 * r), a.d[2] / (2 * r)}}
}

// state is the point of a seawater property of (sa, t, p).
type state struct {
	sa, p  float64
	t      dual
	needSA bool
}

// g gives the Gibbs derivative of order (ns, nt, np) with its partials.
func (s *state) g(ns, nt, np uint32) dual {
	sa, t, p := s.sa, s.t.v, s.p
	v := gibbsUnchecked(ns, nt, np, sa, t, p)
	ds := 0.0
	if s.needSA {
		ds = gibbsUnchecked(ns+1, nt, np, sa, t, p)
	}
	dt := gibbsUnchecked(ns, nt+1, np, sa, t, p)
	dp := DbarToPa * gibbsUnchecked(ns, nt, np+1, sa, t, p)
	return dual{v, [3]float64{ds + dt*s.t.d[0], dt * s.t.d[1], dp + dt*s.t.d[2]}}
}

func (s *state) saD() dual   { return dual{s.sa, [3]float64{1, 0, 0}} }
func (s *state) bigT() dual  { return dual{T0 + s.t.v, s.t.d} }
func (s *state) absPa() dual { return dual{P0 + DbarToPa*s.p, [3]float64{0, 0, DbarToPa}} }

var errSlope = &UnavailableError{"sa: the slope with respect to sa is infinite at sa = 0"}

// stateT is the state of a property of (sa, t, p) with the in-situ temperature.
func stateT(v []float64, need []bool) (*state, error) {
	if need[0] && v[0] <= 0 {
		return nil, errSlope
	}
	return &state{sa: v[0], t: dual{v[1], [3]float64{0, 1, 0}}, p: v[2], needSA: need[0]}, nil
}
