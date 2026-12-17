package teos10

import "math"

// earthOmega is the WGS 84 Earth rotation rate, rad/s.
const earthOmega = 7.292115e-5

// Coriolis returns 2*Omega*sin(lat) in 1/s. lat is degrees north in [-90, 90]. InvalidInputError names lat. NoValueError means a nonfinite result.
func Coriolis[T Float](lat T) (T, error) {
	if isNaN(lat) || lat < -90 || lat > 90 {
		return 0, &InvalidInputError{"lat", "must be in [-90, 90]"}
	}
	return value(fromF64[T](2 * earthOmega * math.Sin(float64(lat)*(math.Pi/180))))
}

// GeoStrfDynHeightTrapz writes the dynamic-height anomaly relative to pRef, m^2/s^2, by the trapezoidal rule. sa, ct and p share a length of at least 2; p increases and holds pRef. On error, out is unspecified.
func GeoStrfDynHeightTrapz[T Float](sa, ct, p []T, pRef T, out []T) error {
	atRef, err := integrateStrf(sa, ct, p, pRef, out)
	if err != nil {
		return err
	}
	for i := range out {
		out[i], err = value(out[i] - atRef)
		if err != nil {
			return err
		}
	}
	return nil
}

// GeoStrfMontgomeryTrapz writes P*delta+D, m^2/s^2. Arguments match GeoStrfDynHeightTrapz. On error, out is unspecified.
func GeoStrfMontgomeryTrapz[T Float](sa, ct, p []T, pRef T, out []T) error {
	if err := GeoStrfDynHeightTrapz(sa, ct, p, pRef, out); err != nil {
		return err
	}
	pa := T(DbarToPa)
	for i := range sa {
		delta, err := SpecvolAnomStandard(sa[i], ct[i], p[i])
		if err != nil {
			return err
		}
		out[i], err = value(out[i] + T(T(p[i]*pa)*delta))
		if err != nil {
			return err
		}
	}
	return nil
}

// GeostrophicVelocity returns (strfB-strfA)/(f*distance), m/s. distance is metres above 0. lat is degrees north in [-90, 90], not 0.
func GeostrophicVelocity[T Float](strfA, strfB, distance, lat T) (T, error) {
	err := firstErr(checkFinite("strf_a", strfA), checkFinite("strf_b", strfB), checkPositive("distance", distance))
	if err != nil {
		return 0, err
	}
	f, err := Coriolis(lat)
	if err != nil {
		return 0, err
	}
	if f == 0 {
		return 0, &InvalidInputError{"lat", "must not be 0"}
	}
	return value((strfB - strfA) / T(f*distance))
}

func firstErr(errs ...error) error {
	for _, err := range errs {
		if err != nil {
			return err
		}
	}
	return nil
}

func integrateStrf[T Float](sa, ct, p []T, pRef T, out []T) (T, error) {
	if len(sa) < 2 {
		return 0, &InvalidInputError{"sa", "needs at least two levels"}
	}
	if len(ct) != len(sa) {
		return 0, &InvalidInputError{"ct", "length must equal the length of sa"}
	}
	if len(p) != len(sa) {
		return 0, &InvalidInputError{"p", "length must equal the length of sa"}
	}
	if err := checkNonNegative("p_ref", pRef); err != nil {
		return 0, err
	}
	if len(out) != len(sa) {
		return 0, &InvalidInputError{"out", "length must equal the length of sa"}
	}
	pa := T(DbarToPa)
	var sum, atRef, p0, d0 T
	var prev, found bool
	for i := range sa {
		err := firstErr(checkNonNegative("sa", sa[i]), checkFinite("ct", ct[i]), checkNonNegative("p", p[i]))
		if err != nil {
			return 0, err
		}
		delta, err := SpecvolAnomStandard(sa[i], ct[i], p[i])
		if err != nil {
			return 0, err
		}
		if prev && p[i] <= p0 {
			return 0, &InvalidInputError{"p", "must be strictly increasing"}
		}
		if prev {
			span := p[i] - p0
			if pRef >= p0 && pRef <= p[i] {
				step := pRef - p0
				dRef := d0 + T((delta-d0)*(step/span))
				atRef = sum - T(T(T(T(0.5)*(d0+dRef))*step)*pa)
				found = true
			}
			sum -= T(T(T(T(0.5)*(d0+delta))*span) * pa)
		}
		out[i], p0, d0, prev = sum, p[i], delta, true
	}
	if !found {
		return 0, &InvalidInputError{"p_ref", "must be inside the pressure range of the profile"}
	}
	return atRef, nil
}
