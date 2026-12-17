package teos10

import "math"

// earthOmega is the WGS 84 Earth rotation rate, rad/s.
const earthOmega = 7.292115e-5

// Coriolis returns 2*Omega*sin(lat) in 1/s. lat is degrees north and must lie in [-90, 90].
// InvalidInputError names lat. NoValueError means a nonfinite result.
func Coriolis[T Float](lat T) (T, error) {
	if isNaN(lat) || lat < -90 || lat > 90 {
		return 0, &InvalidInputError{"lat", "must be in [-90, 90]"}
	}
	radians := float64(lat) * (math.Pi / 180)
	return value(fromF64[T](2 * earthOmega * math.Sin(radians)))
}

// GeoStrfDynHeightTrapz writes each level's dynamic height anomaly relative to pRef, in m^2/s^2, by the trapezoidal rule.
// out[i] is minus the integral of the specific-volume anomaly from pRef to p[i], with pressure in Pa. The anomaly is linear in p between levels.
// sa (g/kg, at least 0), ct (degrees C) and p (dbar, at least 0, strictly increasing) have equal length, at least 2. pRef (dbar) lies inside p.
// InvalidInputError names the argument. Errors of SpecvolAnomStandard pass through. NoValueError means a nonfinite result. On error, out is unspecified.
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

// GeoStrfMontgomeryTrapz writes P*delta+D at each level, in m^2/s^2, by the trapezoidal rule.
// P is sea pressure in Pa, delta is the specific-volume anomaly and D is GeoStrfDynHeightTrapz. Arguments and ranges match that function.
// Errors are the errors of GeoStrfDynHeightTrapz. On error, out is unspecified.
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

// GeostrophicVelocity returns (strfB-strfA)/(f*distance) in m/s.
// strfA and strfB are a streamfunction in m^2/s^2, distance is metres and must be greater than 0, and lat is degrees north in [-90, 90] and not 0.
// The velocity is normal to the station line, positive 90 degrees counterclockwise, relative to the reference pressure.
// InvalidInputError names strf_a, strf_b, distance or lat. NoValueError means a nonfinite result.
func GeostrophicVelocity[T Float](strfA, strfB, distance, lat T) (T, error) {
	if err := checkFinite("strf_a", strfA); err != nil {
		return 0, err
	}
	if err := checkFinite("strf_b", strfB); err != nil {
		return 0, err
	}
	if err := checkPositive("distance", distance); err != nil {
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

func checkStrfProfile[T Float](sa, ct, p, out []T, pRef T) error {
	if len(sa) < 2 {
		return &InvalidInputError{"sa", "needs at least two levels"}
	}
	if len(ct) != len(sa) {
		return &InvalidInputError{"ct", "length must equal the length of sa"}
	}
	if len(p) != len(sa) {
		return &InvalidInputError{"p", "length must equal the length of sa"}
	}
	if err := checkNonNegative("p_ref", pRef); err != nil {
		return err
	}
	if len(out) != len(sa) {
		return &InvalidInputError{"out", "length must equal the length of sa"}
	}
	return nil
}

func integrateStrf[T Float](sa, ct, p []T, pRef T, out []T) (T, error) {
	if err := checkStrfProfile(sa, ct, p, out, pRef); err != nil {
		return 0, err
	}
	atRef, found, err := trapzAnomaly(sa, ct, p, pRef, out)
	if err != nil {
		return 0, err
	}
	if !found {
		return 0, &InvalidInputError{"p_ref", "must be inside the pressure range of the profile"}
	}
	return atRef, nil
}

// trapzAnomaly stores the integral from the first level and the integral to pRef.
func trapzAnomaly[T Float](sa, ct, p []T, pRef T, out []T) (T, bool, error) {
	pa := T(DbarToPa)
	var sum, atRef, p0, d0 T
	var hasPrev, found bool
	for i := range sa {
		if err := checkNonNegative("sa", sa[i]); err != nil {
			return 0, false, err
		}
		if err := checkFinite("ct", ct[i]); err != nil {
			return 0, false, err
		}
		if err := checkNonNegative("p", p[i]); err != nil {
			return 0, false, err
		}
		delta, err := SpecvolAnomStandard(sa[i], ct[i], p[i])
		if err != nil {
			return 0, false, err
		}
		if hasPrev {
			if p[i] <= p0 {
				return 0, false, &InvalidInputError{"p", "must be strictly increasing"}
			}
			span := p[i] - p0
			if pRef >= p0 && pRef <= p[i] {
				step := pRef - p0
				dRef := d0 + T((delta-d0)*(step/span))
				atRef = sum - T(T(T(T(0.5)*(d0+dRef))*step)*pa)
				found = true
			}
			sum -= T(T(T(T(0.5)*(d0+delta))*span) * pa)
		}
		out[i] = sum
		p0, d0, hasPrev = p[i], delta, true
	}
	return atRef, found, nil
}
