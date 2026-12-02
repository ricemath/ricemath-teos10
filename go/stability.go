package teos10

import "math"

// NSquared returns grav^2*rho*(beta*(sa2-sa1)-alpha*(ct2-ct1))/((p2-p1)*DbarToPa)
// in 1/s^2, using midpoint properties. Salinities are g/kg, CT degrees C,
// pressures dbar and gravity m/s^2. InvalidInputError checks positive sa1, finite
// ct1, nonnegative p1, positive sa2, finite ct2, nonnegative p2, p2>p1, then
// positive grav. Midpoint errors pass through, including NoConvergenceError;
// NoValueError reports nonfinite properties or results.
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
	if err := checkStabilityLengths(sa, ct, p); err != nil {
		return err
	}
	if err := checkStabilityOutput("n2", len(n2), len(sa)-1); err != nil {
		return err
	}
	if err := checkStabilityOutput("p_mid", len(pMid), len(sa)-1); err != nil {
		return err
	}
	for i := range n2 {
		v, err := NSquared(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1], grav)
		if err != nil {
			return err
		}
		n2[i] = v
		pMid[i] = (p[i] + p[i+1]) / 2
	}
	return nil
}

func checkStabilityPair[T Float](sa1, ct1, p1, sa2, ct2, p2 T) error {
	if err := checkPositive("sa1", sa1); err != nil {
		return err
	}
	if err := checkFinite("ct1", ct1); err != nil {
		return err
	}
	if err := checkNonNegative("p1", p1); err != nil {
		return err
	}
	if err := checkPositive("sa2", sa2); err != nil {
		return err
	}
	if err := checkFinite("ct2", ct2); err != nil {
		return err
	}
	if err := checkNonNegative("p2", p2); err != nil {
		return err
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
// with midpoint coefficients and upper-minus-lower differences. Inputs are positive
// salinity (g/kg), finite CT (degrees C), nonnegative pressure (dbar), p2>p1.
// InvalidInputError checks bottle arguments in signature order, then pressure order.
// Alpha/Beta errors pass through; NoValueError reports a nonfinite result.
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

// TurnerProfile fills tu (degrees), rsubrho (dimensionless) with TurnerAngle and
// StabilityRatio of neighbours, and pMid (dbar) with (p[i]+p[i+1])/2.
// Inputs use TurnerAngle units. InvalidInputError checks lengths in order sa
// (at least two), ct, p (equal to sa), tu, rsubrho, p_mid (one fewer).
// Scalar errors pass through; writes stop at the first error, retaining earlier writes.
func TurnerProfile[T Float](sa, ct, p, tu, rsubrho, pMid []T) error {
	if err := checkStabilityLengths(sa, ct, p); err != nil {
		return err
	}
	if err := checkStabilityOutput("tu", len(tu), len(sa)-1); err != nil {
		return err
	}
	if err := checkStabilityOutput("rsubrho", len(rsubrho), len(sa)-1); err != nil {
		return err
	}
	if err := checkStabilityOutput("p_mid", len(pMid), len(sa)-1); err != nil {
		return err
	}
	for i := range tu {
		angle, err := TurnerAngle(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
		if err != nil {
			return err
		}
		tu[i] = angle
		ratio, err := StabilityRatio(sa[i], ct[i], p[i], sa[i+1], ct[i+1], p[i+1])
		if err != nil {
			return err
		}
		rsubrho[i] = ratio
		pMid[i] = (p[i] + p[i+1]) / 2
	}
	return nil
}

func checkStabilityLengths[T Float](sa, ct, p []T) error {
	if len(sa) < 2 {
		return &InvalidInputError{"sa", "must contain at least two bottles"}
	}
	if len(ct) != len(sa) {
		return &InvalidInputError{"ct", "length must equal sa length"}
	}
	if len(p) != len(sa) {
		return &InvalidInputError{"p", "length must equal sa length"}
	}
	return nil
}

func checkStabilityOutput(name string, got, want int) error {
	if got != want {
		return &InvalidInputError{name, "length must equal sa length minus one"}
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
