//! Dynamic height, the Montgomery streamfunction and the geostrophic velocity.
//!
//! The vertical integral uses the trapezoidal rule (`_trapz`). Specification:
//! `spec/geostrophy.yaml`.

use crate::Float;
use crate::constants::DBAR_TO_PA;
use crate::ct_props::specvol_anom_standard;
use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, value};

/// Rotation rate of the Earth, rad/s.
const OMEGA: f64 = 7.292_115e-5;

/// Coriolis parameter `f = 2 Omega sin(lat)`, 1/s.
///
/// `lat` is the latitude in degrees north, in `[-90, 90]`. `Omega = 7.292115e-5` rad/s.
///
/// # Usage
///
/// Use in the geostrophic balance.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"lat"`.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::coriolis;
/// let f = coriolis(30.0_f64).unwrap();
/// assert!((f - 7.292_115e-5).abs() < 1e-18);
/// ```
///
/// # See also
///
/// [`geostrophic_velocity`].
///
/// # Specification
/// Spec `spec/geostrophy.yaml`. Citations: WGS 84 rotation rate (read: none; locator: "missing").
pub fn coriolis<T: Float>(lat: T) -> Result<T, Error> {
    if !(lat >= T::from_f64(-90.0) && lat <= T::from_f64(90.0)) {
        return Err(invalid("lat", "must be in [-90, 90]"));
    }
    let radians = lat.to_f64() * (core::f64::consts::PI / 180.0);
    value(T::from_f64(2.0 * OMEGA * libm::sin(radians)))
}

/// Checks a profile and returns the dynamic height at the first level relative to `p_ref`.
///
/// `out[i]` gets the integral from the first level to level `i`; the returned value is the
/// integral from the first level to `p_ref`.
fn integrate<T: Float>(sa: &[T], ct: &[T], p: &[T], p_ref: T, out: &mut [T]) -> Result<T, Error> {
    if sa.len() < 2 {
        return Err(invalid("sa", "needs at least two levels"));
    }
    if ct.len() != sa.len() {
        return Err(invalid("ct", "length must equal the length of sa"));
    }
    if p.len() != sa.len() {
        return Err(invalid("p", "length must equal the length of sa"));
    }
    check_non_negative("p_ref", p_ref)?;
    if out.len() != sa.len() {
        return Err(invalid("out", "length must equal the length of sa"));
    }
    let pa = T::from_f64(DBAR_TO_PA);
    let mut previous: Option<(T, T)> = None;
    let mut sum = T::ZERO;
    let mut at_ref = None;
    for (((&s, &c), &pi), slot) in sa.iter().zip(ct).zip(p).zip(out.iter_mut()) {
        check_non_negative("sa", s)?;
        check_finite("ct", c)?;
        check_non_negative("p", pi)?;
        let delta = specvol_anom_standard(s, c, pi)?;
        if let Some((p0, d0)) = previous {
            if pi <= p0 {
                return Err(invalid("p", "must be strictly increasing"));
            }
            if p_ref >= p0 && p_ref <= pi {
                let step = p_ref - p0;
                let d_ref = d0 + (delta - d0) * (step / (pi - p0));
                at_ref = Some(sum - T::HALF * (d0 + d_ref) * step * pa);
            }
            sum = sum - T::HALF * (d0 + delta) * (pi - p0) * pa;
        }
        *slot = sum;
        previous = Some((pi, delta));
    }
    at_ref.ok_or_else(|| invalid("p_ref", "must be inside the pressure range of the profile"))
}

/// Dynamic height anomaly of each level relative to `p_ref`, m^2/s^2, trapezoidal rule.
///
/// `out[i] = -integral from p_ref to p[i] of delta dP`, with `P` in Pa and `delta` the
/// specific volume anomaly from `SA = SSO`, `CT = 0`
/// ([`specvol_anom_standard`](crate::ct_props::specvol_anom_standard)). `delta` is linear in
/// `p` between levels, also at `p_ref`. `sa` (g/kg, at least 0), `ct` (degrees C) and `p`
/// (dbar, at least 0, strictly increasing) have the same length, at least 2. `p_ref` (dbar) is
/// inside the range of `p`. On an error the content of `out` is not specified.
///
/// # Usage
///
/// Use for the geostrophic streamfunction on isobaric surfaces. The error of the rule grows
/// with the level spacing.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the argument; the errors of `specvol_anom_standard`;
/// [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::geo_strf_dyn_height_trapz;
/// let mut out = [0.0_f64; 2];
/// geo_strf_dyn_height_trapz(&[35.0, 35.0], &[10.0, 4.0], &[0.0, 1000.0], 1000.0, &mut out)
///     .unwrap();
/// assert!(out[0] > 0.0 && out[1].abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`geo_strf_montgomery_trapz`], [`geostrophic_velocity`].
///
/// # Specification
/// Spec `spec/geostrophy.yaml`. Citations: TEOS-10 manual (read: none; locator: "missing").
pub fn geo_strf_dyn_height_trapz<T: Float>(
    sa: &[T],
    ct: &[T],
    p: &[T],
    p_ref: T,
    out: &mut [T],
) -> Result<(), Error> {
    let at_ref = integrate(sa, ct, p, p_ref, out)?;
    for slot in out.iter_mut() {
        *slot = value(*slot - at_ref)?;
    }
    Ok(())
}

/// Montgomery streamfunction of each level, m^2/s^2, trapezoidal rule.
///
/// `out[i] = P[i] delta[i] + D[i]`, with `P` the sea pressure in Pa, `delta` the specific
/// volume anomaly and `D` the value of [`geo_strf_dyn_height_trapz`]. It is a streamfunction on
/// a surface of constant `delta`. Arguments and their ranges are those of
/// `geo_strf_dyn_height_trapz`.
///
/// # Usage
///
/// Use on specific volume anomaly surfaces.
///
/// # Errors
///
/// The errors of [`geo_strf_dyn_height_trapz`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::geo_strf_montgomery_trapz;
/// let mut out = [0.0_f64; 2];
/// geo_strf_montgomery_trapz(&[35.0, 35.0], &[10.0, 4.0], &[0.0, 1000.0], 0.0, &mut out)
///     .unwrap();
/// assert!(out[0].abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`geo_strf_dyn_height_trapz`].
///
/// # Specification
/// Spec `spec/geostrophy.yaml`. Citations: Montgomery (1937) (read: none; locator: "missing").
pub fn geo_strf_montgomery_trapz<T: Float>(
    sa: &[T],
    ct: &[T],
    p: &[T],
    p_ref: T,
    out: &mut [T],
) -> Result<(), Error> {
    geo_strf_dyn_height_trapz(sa, ct, p, p_ref, out)?;
    let pa = T::from_f64(DBAR_TO_PA);
    for (((&s, &c), &pi), slot) in sa.iter().zip(ct).zip(p).zip(out.iter_mut()) {
        *slot = value(*slot + pi * pa * specvol_anom_standard(s, c, pi)?)?;
    }
    Ok(())
}

/// Geostrophic velocity between two stations, m/s: `(strf_b - strf_a) / (f distance)`.
///
/// `strf_a` and `strf_b` are a streamfunction (m^2/s^2) at stations a and b on the same
/// surface, `distance` is the distance from a to b in m (above 0) and `lat` is the mean
/// latitude in degrees north (in `[-90, 90]`, not 0). The velocity is normal to the line from
/// a to b, positive 90 degrees counterclockwise from that direction, and is relative to the
/// flow at the reference pressure.
///
/// # Usage
///
/// Use with [`geo_strf_dyn_height_trapz`] of two casts.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"strf_a"`, `"strf_b"`, `"distance"` or `"lat"`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::geostrophic_velocity;
/// let v = geostrophic_velocity(0.0_f64, 1.0, 100_000.0, 30.0).unwrap();
/// assert!(v > 0.13 && v < 0.14);
/// ```
///
/// # See also
///
/// [`coriolis`].
///
/// # Specification
/// Spec `spec/geostrophy.yaml`. Citations: geostrophic balance (read: none; locator: "missing").
pub fn geostrophic_velocity<T: Float>(
    strf_a: T,
    strf_b: T,
    distance: T,
    lat: T,
) -> Result<T, Error> {
    check_finite("strf_a", strf_a)?;
    check_finite("strf_b", strf_b)?;
    check_positive("distance", distance)?;
    let f = coriolis(lat)?;
    if f == T::ZERO {
        return Err(invalid("lat", "must not be 0"));
    }
    value((strf_b - strf_a) / (f * distance))
}
