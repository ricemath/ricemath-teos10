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
///
/// # References
/// Method: `docs/methods/geostrophy.md#coriolis` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (D.1), printed page 146"; read directly.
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
/// ([`specvol_anom_standard`]). `delta` is linear in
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
///
/// # References
/// Method: `docs/methods/geostrophy.md#geo_strf_dyn_height_trapz` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.27.1), printed page 48"; read directly.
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
///
/// # References
/// Method: `docs/methods/geostrophy.md#geo_strf_montgomery_trapz` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.28.1), printed page 49"; read directly.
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
///
/// # References
/// Method: `docs/methods/geostrophy.md#geostrophic_velocity` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.27.2), printed page 48"; read directly.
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

// ---- Uncertain forms (part 6): Coriolis parameter and geostrophic velocity. ----

use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, corner_p, corner_u,
    propagate_call, u_call, upper_near,
};

/// The Coriolis parameter and its slope per degree of latitude.
fn coriolis_f(lat: f64) -> Result<(f64, f64), UncertainError> {
    let rad = lat * (core::f64::consts::PI / 180.0);
    let df = 2.0 * OMEGA * libm::cos(rad) * (core::f64::consts::PI / 180.0);
    if !df.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "lat: the slope is not finite",
        }));
    }
    Ok((2.0 * OMEGA * libm::sin(rad), df))
}

/// Gives [`coriolis`] with a standard deviation, from one [`Measured`] for each of `lat`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. The warning names `lat` when `lat` +/- 2 `std_dev` passes 90 degrees.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`coriolis`]. The result is in 1/s.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`coriolis`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::{coriolis, coriolis_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = coriolis_u(Measured::new(45.0_f64, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), coriolis(45.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`coriolis_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`coriolis`]: the plain call.
///
/// # References
/// Same method and sources as `coriolis`.
pub fn coriolis_u<T: Float>(lat: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = coriolis(lat.value())?;
    let vf = [lat.value()].map(Float::to_f64);
    let uf = [lat.std_dev()].map(Float::to_f64);
    let r = u_call(
        plain,
        [lat.value()],
        [lat.std_dev()],
        [false],
        ["lat"],
        |v, _| Ok([coriolis_f(v[0])?.1]),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (upper_near(&[vf[0].abs()], &uf, [Some(90.0)], ["lat"]), 0.0)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`coriolis`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. The warning names `lat` when `lat` +/- 2 `std_dev` passes 90 degrees.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::coriolis_propagate;
/// let r = coriolis_propagate([45.0_f64], [0.1], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`coriolis_u`]: one measured number for each input.
/// - [`coriolis`]: the plain call.
///
/// # References
/// Same method and sources as `coriolis`.
pub fn coriolis_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [lat] = value;
    let plain = coriolis(lat)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [false],
        ["lat"],
        |v, _| Ok([coriolis_f(v[0])?.1]),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (upper_near(&[vf[0].abs()], &uf, [Some(90.0)], ["lat"]), 0.0)
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`geostrophic_velocity`] with a standard deviation, from one [`Measured`] for each of `strf_a`, `strf_b`, `distance`, `lat`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. The warning names `lat` when `lat` +/- 2 `std_dev` passes 90 degrees.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`geostrophic_velocity`]. The result is in m/s.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`geostrophic_velocity`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::{geostrophic_velocity, geostrophic_velocity_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = geostrophic_velocity_u(Measured::exact(10.0_f64), Measured::new(12.0, 0.1).unwrap(), Measured::exact(1000.0), Measured::new(45.0, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), geostrophic_velocity(10.0_f64, 12.0, 1000.0, 45.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`geostrophic_velocity_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`geostrophic_velocity`]: the plain call.
///
/// # References
/// Same method and sources as `geostrophic_velocity`.
pub fn geostrophic_velocity_u<T: Float>(
    strf_a: Measured<T>,
    strf_b: Measured<T>,
    distance: Measured<T>,
    lat: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let r = geostrophic_velocity_propagate(
        [
            strf_a.value(),
            strf_b.value(),
            distance.value(),
            lat.value(),
        ],
        [
            strf_a.std_dev(),
            strf_b.std_dev(),
            distance.std_dev(),
            lat.std_dev(),
        ],
        None,
    )?;
    Ok(r.output)
}

/// Gives [`geostrophic_velocity`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. The warning names `lat` when `lat` +/- 2 `std_dev` passes 90 degrees.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::geostrophy::geostrophic_velocity_propagate;
/// let r = geostrophic_velocity_propagate([10.0_f64, 12.0, 1000.0, 45.0], [0.0, 0.1, 0.0, 0.1], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`geostrophic_velocity_u`]: one measured number for each input.
/// - [`geostrophic_velocity`]: the plain call.
///
/// # References
/// Same method and sources as `geostrophic_velocity`.
pub fn geostrophic_velocity_propagate<T: Float>(
    value: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [strf_a, strf_b, distance, lat] = value;
    let plain = geostrophic_velocity(strf_a, strf_b, distance, lat)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [false, false, true, false],
        ["strf_a", "strf_b", "distance", "lat"],
        |v: [f64; 4], _need| {
            let [a, b, d, lat] = v;
            let (f, df) = coriolis_f(lat)?;
            if f == 0.0 {
                return Err(UncertainError::Unavailable(Unavailable {
                    reason: "lat: the slope is infinite at the latitude 0",
                }));
            }
            let vel = (b - a) / (f * d);
            Ok([-1.0 / (f * d), 1.0 / (f * d), -vel / d, -vel * df / f])
        },
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(
                &[0.0, 0.0, 0.0, vf[3].abs()],
                &uf,
                [None, None, None, Some(90.0)],
                ["strf_a", "strf_b", "distance", "lat"],
            ),
            0.0,
        )
    };
    Ok(corner_p(r, near, step))
}

#[rustfmt::skip]
#[path = "generated/geostrophy.rs"]
mod forms;
pub use forms::*;
