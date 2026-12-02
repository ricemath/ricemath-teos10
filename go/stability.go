package teos10

import "math"

// NSquared returns grav^2*rho*(beta*dsa-alpha*dct)/((p2-p1)*DbarToPa) in 1/s^2
// using midpoint properties. Inputs: salinity g/kg, CT degrees C, pressure dbar,
// gravity m/s^2. InvalidInputError checks bottles in argument order, then p2>p1,
// then positive grav. Midpoint errors pass through; NoValueError means nonfinite output.
func NSquared[T Float](sa1, ct1, p1, sa2, ct2, p2, grav T) (T, error) {
	if err := checkStabilityPair(sa1, ct1, p1, sa2, ct2, p2); err != nil {
		return 0, err
	}
	if err := checkPositive("grav", grav); err != nil {
		return 0, err
	}
	sa, ct, p := (sa1+sa2)/2, (ct1+ct2)/2, (p1+p2)/2
	density, err := Rho(sa, ct, p)
	if err != nil {
		return 0, err
	}
	expansion, err := Alpha(sa, ct, p)
	if err != nil {
		return 0, err
	}
	contraction, err := Beta(sa, ct, p)
	if err != nil {
		return 0, err
	}
	contrast := T(contraction*(sa2-sa1)) - T(expansion*(ct2-ct1))
	return value(T(T(T(grav*grav)*density)*contrast) / T((p2-p1)*T(DbarToPa)))
}

// NSquaredProfile fills n2 (1/s^2) with NSquared for adjacent bottles and pMid
// (dbar) with (p[i]+p[i+1])/2. Inputs use NSquared units. InvalidInputError checks
// lengths in order sa (at least two), ct, p (equal to sa), n2, p_mid (one fewer).
// Pair errors pass through; evaluation stops at the first error, retaining earlier writes.
func NSquaredProfile[T Float](sa, ct, p []T, grav T, n2, pMid []T) error {
	return stabilityProfile(sa, ct, p, []string{"n2", "p_mid"}, [][]T{n2, pMid},
		func(i int) error {
			v, err := NSquared(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1], grav)
			if err == nil {
				n2[i] = v
			}
			return err
		})
}

func checkStabilityPair[T Float](sa1, ct1, p1, sa2, ct2, p2 T) error {
	checks := []struct {
		name  string
		v     T
		check func(string, T) error
	}{
		{"sa1", sa1, checkPositive[T]},
		{"ct1", ct1, checkFinite[T]},
		{"p1", p1, checkNonNegative[T]},
		{"sa2", sa2, checkPositive[T]},
		{"ct2", ct2, checkFinite[T]},
		{"p2", p2, checkNonNegative[T]},
	}
	for _, c := range checks {
		if err := c.check(c.name, c.v); err != nil {
			return err
		}
	}
	if p2 <= p1 {
		return &InvalidInputError{"p2", "must be greater than p1"}
	}
	return nil
}

func stabilityPairTerms[T Float](sa1, ct1, p1, sa2, ct2, p2 T) (T, T, T, T, error) {
	if err := checkStabilityPair(sa1, ct1, p1, sa2, ct2, p2); err != nil {
		return 0, 0, 0, 0, err
	}
	sa, ct, p := (sa1+sa2)/2, (ct1+ct2)/2, (p1+p2)/2
	al, err := Alpha(sa, ct, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	be, err := Beta(sa, ct, p)
	if err != nil {
		return 0, 0, 0, 0, err
	}
	return al, be, ct1 - ct2, sa1 - sa2, nil
}

// TurnerAngle returns atan2(alpha*dct+beta*dsa,alpha*dct-beta*dsa) in degrees,
// using midpoint coefficients and upper-minus-lower differences (g/kg, degrees C,
// dbar). InvalidInputError checks bottles in order, then p2>p1; Alpha/Beta errors
// pass through, and NoValueError reports a nonfinite result.
func TurnerAngle[T Float](sa1, ct1, p1, sa2, ct2, p2 T) (T, error) {
	al, be, dct, dsa, err := stabilityPairTerms(sa1, ct1, p1, sa2, ct2, p2)
	if err != nil {
		return 0, err
	}
	radians := atan2(T(al*dct)+T(be*dsa), T(al*dct)-T(be*dsa))
	return value(radians * T(180/math.Pi))
}

// StabilityRatio returns alpha*dct/(beta*dsa), dimensionless, with midpoint
// coefficients and upper-minus-lower differences. Inputs and errors follow
// TurnerAngle (salinity g/kg, CT degrees C, pressure dbar); NoValueError also
// reports a zero salinity difference.
func StabilityRatio[T Float](sa1, ct1, p1, sa2, ct2, p2 T) (T, error) {
	al, be, dct, dsa, err := stabilityPairTerms(sa1, ct1, p1, sa2, ct2, p2)
	if err != nil {
		return 0, err
	}
	if dsa == 0 {
		return 0, &NoValueError{"the salinity difference is zero"}
	}
	return value(T(al*dct) / T(be*dsa))
}

// TurnerProfile fills tu (degrees), rsubrho (dimensionless) and pMid (dbar)
// with adjacent TurnerAngle, StabilityRatio and (p[i]+p[i+1])/2. Inputs use
// TurnerAngle units. InvalidInputError checks lengths sa>=2, ct, p, tu, rsubrho,
// p_mid in order. Scalar errors pass through, retaining earlier writes.
func TurnerProfile[T Float](sa, ct, p, tu, rsubrho, pMid []T) error {
	return stabilityProfile(sa, ct, p, []string{"tu", "rsubrho", "p_mid"}, [][]T{tu, rsubrho, pMid},
		func(i int) error {
			angle, err := TurnerAngle(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
			if err != nil {
				return err
			}
			tu[i] = angle
			ratio, err := StabilityRatio(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
			if err == nil {
				rsubrho[i] = ratio
			}
			return err
		})
}

// Validate all lengths before evaluating pairs; commit midpoints after successful pairs.
func stabilityProfile[T Float](sa, ct, p []T, names []string, outputs [][]T, pair func(int) error) error {
	if len(sa) < 2 {
		return &InvalidInputError{"sa", "must contain at least two bottles"}
	}
	for i, input := range [][]T{ct, p} {
		if len(input) != len(sa) {
			return &InvalidInputError{[]string{"ct", "p"}[i], "length must equal sa length"}
		}
	}
	for i, output := range outputs {
		if len(output) != len(sa)-1 {
			return &InvalidInputError{names[i], "length must equal sa length minus one"}
		}
	}
	for i := range len(sa) - 1 {
		if err := pair(i); err != nil {
			return err
		}
		outputs[len(outputs)-1][i] = (p[i] + p[i+1]) / 2
	}
	return nil
}

// Grav returns 9.780327*(1+(5.2792e-3+2.32e-5*s)*s)*(1-2.26e-7*z)
// in m/s^2, where s=sin(lat*pi/180)^2 is computed in float64 then rounded to T.
// Latitude is degrees and z is height in metres (negative below the surface).
// InvalidInputError checks finite lat with abs(lat)<=90, then finite z<=0;
// NoValueError reports a nonfinite result.
func Grav[T Float](lat, z T) (T, error) {
	if !isFinite(lat) || abs(lat) > 90 {
		return 0, &InvalidInputError{"lat", "must be finite, absolute value at most 90"}
	}
	if !isFinite(z) || z > 0 {
		return 0, &InvalidInputError{"z", "must be finite and at most 0"}
	}
	sine := math.Sin(float64(lat) * (math.Pi / 180))
	s := T(sine * sine)
	latitudeFactor := T(1) + T(T(T(5.2792e-3)+T(T(2.32e-5)*s))*s)
	heightFactor := T(1) - T(T(2.26e-7)*z)
	return value(T(T(9.780327)*latitudeFactor) * heightFactor)
}
