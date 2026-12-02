package teos10

// RhoT returns 1/g_p in kg/m^3. InvalidInputError checks sa, t, p in order;
// NoValueError means nonfinite output.
func RhoT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 0) }

// SpecvolT returns g_p in m^3/kg. InvalidInputError checks sa, t, p in order;
// NoValueError means nonfinite output.
func SpecvolT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 1) }

// AlphaWrtT returns g_tp/g_p in 1/K. InvalidInputError checks sa, t, p in order;
// NoValueError means nonfinite output.
func AlphaWrtT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 2) }

// BetaConstT returns -g_sp/g_p in kg/g. InvalidInputError checks sa, t, p, then
// positive sa; NoValueError means nonfinite output.
func BetaConstT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 3) }

// KappaT returns (g_tp*g_tp-g_tt*g_pp)/(g_p*g_tt) in 1/Pa (isentropic).
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func KappaT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 4) }

// KappaConstT returns -g_pp/g_p in 1/Pa (isothermal). InvalidInputError checks
// sa, t, p in order; NoValueError means nonfinite output.
func KappaConstT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 5) }

// SoundSpeedT returns g_p*sqrt(g_tt/(g_tp*g_tp-g_tt*g_pp)) in m/s.
// InvalidInputError checks sa, t, p in order; NoValueError means nonfinite output.
func SoundSpeedT[T Float](sa, t, p T) (T, error) { return density(sa, t, p, 6) }

func density[T Float](sa, t, p T, kind uint32) (T, error) {
	if e := checkState(sa, t, p); e != nil {
		return 0, e
	}
	if kind == 3 {
		if e := checkPositive("sa", sa); e != nil {
			return 0, e
		}
	}
	gp := gibbsUnchecked(0, 0, 1, sa, t, p)
	switch kind {
	case 0:
		return value(1 / gp)
	case 1:
		return value(gp)
	case 2:
		return value(gibbsUnchecked(0, 1, 1, sa, t, p) / gp)
	case 3:
		return value(-gibbsUnchecked(1, 0, 1, sa, t, p) / gp)
	case 5:
		return value(-gibbsUnchecked(0, 0, 2, sa, t, p) / gp)
	}
	tt, tp, pp := gibbsUnchecked(0, 2, 0, sa, t, p), gibbsUnchecked(0, 1, 1, sa, t, p), gibbsUnchecked(0, 0, 2, sa, t, p)
	d := T(tp*tp) - T(tt*pp)
	if kind == 4 {
		return value(d / T(gp*tt))
	}
	return value(gp * sqrt(tt/d))
}
