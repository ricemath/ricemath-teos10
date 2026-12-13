package teos10

import "math"

// NSquared returns grav^2*rho*(beta*dsa-alpha*dct)/((p2-p1)*DbarToPa) in 1/s^2 using midpoint properties.
// Inputs are g/kg, CT degrees C, dbar and gravity m/s^2. InvalidInputError checks bottles in order, then p2>p1, then grav>0.
// Midpoint errors pass through; NoValueError means a nonfinite result.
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

// NSquaredProfile fills n2 (1/s^2) with adjacent NSquared values and pMid (dbar) with (p[i]+p[i+1])/2; inputs use NSquared units.
// InvalidInputError checks lengths sa>=2, ct, p, n2, p_mid in order. Pair errors pass through, retaining earlier writes.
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
	names := []string{"sa1", "ct1", "p1", "sa2", "ct2", "p2"}
	checks := []func(string, T) error{checkPositive[T], checkFinite[T], checkNonNegative[T]}
	for i, v := range []T{sa1, ct1, p1, sa2, ct2, p2} {
		if err := checks[i%3](names[i], v); err != nil {
			return err
		}
	}
	if p2 <= p1 {
		return &InvalidInputError{"p2", "must be greater than p1"}
	}
	return nil
}

func stabilityPairTerms[T Float](sa1, ct1, p1, sa2, ct2, p2 T) (alpha, beta, deltaCt, deltaSa T, err error) {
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

// TurnerAngle returns atan2(alpha*dct+beta*dsa,alpha*dct-beta*dsa) in degrees, using midpoint coefficients and upper-minus-lower differences.
// Inputs are g/kg, CT degrees C, dbar. InvalidInputError checks bottles in order, then p2>p1; Alpha/Beta errors pass through; NoValueError means nonfinite output.
func TurnerAngle[T Float](sa1, ct1, p1, sa2, ct2, p2 T) (T, error) {
	al, be, dct, dsa, err := stabilityPairTerms(sa1, ct1, p1, sa2, ct2, p2)
	if err != nil {
		return 0, err
	}
	radians := atan2(T(al*dct)+T(be*dsa), T(al*dct)-T(be*dsa))
	return value(radians * T(180/math.Pi))
}

// StabilityRatio returns alpha*dct/(beta*dsa), dimensionless, using midpoint coefficients and upper-minus-lower differences.
// Inputs (g/kg, CT degrees C, dbar) and errors follow TurnerAngle; NoValueError also reports zero salinity difference.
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

// TurnerProfile fills tu (degrees), rsubrho (dimensionless), pMid (dbar) with adjacent TurnerAngle, StabilityRatio and (p[i]+p[i+1])/2; inputs use TurnerAngle units.
// InvalidInputError checks lengths sa>=2, ct, p, tu, rsubrho, p_mid in order. Scalar errors pass through, retaining earlier writes.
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

// Grav returns 9.780327*(1+(5.2792e-3+2.32e-5*s)*s)*(1-2.26e-7*z) in m/s^2; s=sin(lat*pi/180)^2 in float64 then rounded to T.
// Latitude is degrees, z meters. InvalidInputError checks finite abs(lat)<=90, then finite z<=0; NoValueError means nonfinite output.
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
