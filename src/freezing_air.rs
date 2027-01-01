//! Freezing temperature of air-saturated seawater.
//!
//! ```text
//! pub fn t_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error>
//! pub fn ct_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error>
//! ```
//!
//! Method. The TEOS-10 manual, section 3.33 (printed pages 53 to 54), states that dissolved air
//! saturation lowers the freezing temperature at the surface by about 2.4 mK for pure water and by
//! about 1.9 mK for seawater of Absolute Salinity 35.16504 g/kg (`read: direct`). This module uses
//! only these two stated values. The lowering is a straight line in Absolute Salinity through the
//! two values, times the saturation fraction. It is not a published air-solubility model, it does
//! not depend on pressure, and it is an approximation. The air-free functions [`t_freezing`] and
//! [`ct_freezing`](crate::freezing::ct_freezing) are not changed.

use crate::conservative::ct_from_t;
use crate::error::{Error, check_non_negative, invalid, value};
use crate::float::Float;
use crate::freezing::t_freezing;

/// Lowering of the freezing temperature of air-saturated pure water, K (manual section 3.33).
const LOWERING_PURE: f64 = 2.4e-3;
/// Lowering of the freezing temperature of air-saturated standard seawater, K (manual section 3.33).
const LOWERING_STANDARD: f64 = 1.9e-3;
/// Absolute Salinity of standard seawater, g/kg (manual section 3.33).
const SA_STANDARD: f64 = 35.16504;

fn check_fraction<T: Float>(f: T) -> Result<(), Error> {
    if !f.is_finite() {
        return Err(invalid("saturation_fraction", "must be finite"));
    }
    if f < T::ZERO || f > T::ONE {
        return Err(invalid("saturation_fraction", "must be from 0 to 1"));
    }
    Ok(())
}

/// Gives the in-situ freezing temperature of seawater that holds dissolved air, in degrees C. With
/// `saturation_fraction` = 0 you get [`t_freezing`].
///
/// # Usage
///
/// Plain call: `t_freezing_air(sa, p, 1.0)` is the freezing temperature of air-saturated seawater.
/// Options: `saturation_fraction` from 0 (air-free) to 1 (saturated). With 0 the result equals
/// [`t_freezing`] bit for bit. The air effect is the straight line in `sa` through the two values of
/// the TEOS-10 manual section 3.33 (2.4 mK at `sa` = 0, 1.9 mK at 35.16504 g/kg), times the
/// fraction, subtracted from [`t_freezing`]. It is an approximation and has no pressure term.
/// `sa` is Absolute Salinity in g/kg; `p` is sea pressure in dbar. Both must be finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `sa` or `p`, and for a `saturation_fraction`
/// that is not finite or not in 0 to 1 (checked in that order). Errors of [`t_freezing`] are
/// passed on.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing_air::t_freezing_air;
/// use ricemath_teos10::t_freezing;
/// let air = t_freezing_air(35.16504_f64, 0.0, 1.0).unwrap();
/// let free = t_freezing(35.16504_f64, 0.0).unwrap();
/// assert!((free - air - 1.9e-3).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`t_freezing`] is the air-free value.
/// [`ct_freezing_air`] gives the result as Conservative Temperature.
/// Background: [Freezing-point
/// depression](https://en.wikipedia.org/wiki/Freezing-point_depression).
///
/// # See also
///
/// - [`ct_freezing_air`]: Conservative Temperature form.
/// - [`t_freezing`]: air-free freezing temperature.
///
/// # Specification
/// `sa` and `p` finite and >= 0; `saturation_fraction` finite, 0 to 1
/// f32: each operation uses the caller's float type.
/// Spec `spec/freezing_air.yaml`. Input units: `sa` g/kg; `p` sea dbar; `saturation_fraction` 1.
/// Result units: degrees C (ITS-90).
/// Citations: TEOS-10 manual; locator: section 3.33, printed pages 53 to 54; read: direct.
///
/// # References
/// Method: `docs/methods/freezing_air.md#t_freezing_air` (kind: published).
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "section 3.33, printed pages 53 to 54"; read directly.
pub fn t_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    check_fraction(saturation_fraction)?;
    let free = t_freezing(sa, p)?;
    if saturation_fraction == T::ZERO {
        return Ok(free);
    }
    let pure = T::from_f64(LOWERING_PURE);
    let standard = T::from_f64(LOWERING_STANDARD);
    let lowering = pure + (standard - pure) * (sa / T::from_f64(SA_STANDARD));
    value(free - saturation_fraction * lowering)
}

/// Gives the freezing point of seawater that holds dissolved air as a Conservative Temperature, in
/// degrees C. With `saturation_fraction` = 0 you get [`ct_freezing`](crate::ct_freezing).
///
/// # Usage
///
/// Plain call: `ct_freezing_air(sa, p, 1.0)`. It is [`ct_from_t`] of [`t_freezing_air`] at the same
/// state. With `saturation_fraction` 0 the result equals [`ct_freezing`](crate::freezing::ct_freezing) bit for bit.
/// `sa` is Absolute Salinity in g/kg; `p` is sea pressure in dbar, both finite and at least 0;
/// `saturation_fraction` is from 0 to 1.
///
/// # Errors
///
/// As [`t_freezing_air`]; errors of [`ct_from_t`] are passed on.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing_air::ct_freezing_air;
/// use ricemath_teos10::ct_freezing;
/// let air = ct_freezing_air(35.0_f64, 0.0, 1.0).unwrap();
/// assert!(air < ct_freezing(35.0_f64, 0.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`t_freezing_air`] gives the in-situ value.
/// [`ct_freezing`](crate::ct_freezing) is the air-free value. Background: [Freezing-point
/// depression](https://en.wikipedia.org/wiki/Freezing-point_depression).
///
/// # See also
///
/// - [`t_freezing_air`]: in-situ form.
/// - [`ct_freezing`](crate::freezing::ct_freezing): air-free form.
///
/// # Specification
/// `sa` and `p` finite and >= 0; `saturation_fraction` finite, 0 to 1
/// f32: each operation uses the caller's float type.
/// Spec `spec/freezing_air.yaml`. Input units: `sa` g/kg; `p` sea dbar; `saturation_fraction` 1. Result units: degrees C.
/// Citations: TEOS-10 manual; locator: section 3.33, printed pages 53 to 54; read: direct.
///
/// # References
/// Method: `docs/methods/freezing_air.md#ct_freezing_air` (kind: published).
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "section 3.33, printed pages 53 to 54"; read directly.
pub fn ct_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error> {
    if saturation_fraction == T::ZERO && saturation_fraction.is_finite() {
        return crate::freezing::ct_freezing(sa, p);
    }
    let t = t_freezing_air(sa, p, saturation_fraction)?;
    value(ct_from_t(sa, t, p)?)
}

// ---- Uncertain forms (part 6): freezing point with air. ----

use crate::ct_props::D;
use crate::freezing::{ct_of_state, finish_pt, freeze_state};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, corner_p, corner_u, propagate_call, u_call,
    upper_near,
};

/// The slope of the air lowering with respect to `sa`.
const LOWERING_SLOPE: f64 = (LOWERING_STANDARD - LOWERING_PURE) / SA_STANDARD;

/// The gradient `[sa, p, f]` of the freezing temperature with air, or (`ct` true) of
/// `ct_from_t` along the freezing curve with air.
fn air_gradient(v: [f64; 3], need: [bool; 3], ct: bool) -> Result<[f64; 3], UncertainError> {
    let [sa, p, f] = v;
    let lowering = LOWERING_PURE + LOWERING_SLOPE * sa;
    let mut s = freeze_state(sa, p, need[0])?;
    if !ct {
        return Ok([s.t.d[0] - f * LOWERING_SLOPE, s.t.d[2], -lowering]);
    }
    s.t = D {
        v: s.t.v - f * lowering,
        d: [s.t.d[0] - f * LOWERING_SLOPE, -lowering, s.t.d[2]],
    };
    let s = finish_pt(s)?;
    let g = ct_of_state(&s);
    Ok([g[0], g[2], g[1]])
}

/// Gives [`t_freezing_air`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`, `saturation_fraction`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. The corner at `saturation_fraction = 0` has a value step of 0 and one slope; the warning also names a fraction whose +/- 2 `std_dev` passes 1.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`t_freezing_air`]. The result is in degrees C.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`t_freezing_air`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing_air::{t_freezing_air, t_freezing_air_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = t_freezing_air_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(500.0), Measured::new(0.5, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), t_freezing_air(35.0_f64, 500.0, 0.5).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`t_freezing_air_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`t_freezing_air`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing_air`.
pub fn t_freezing_air_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
    saturation_fraction: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = t_freezing_air(sa.value(), p.value(), saturation_fraction.value())?;
    let vf = [sa.value(), p.value(), saturation_fraction.value()].map(Float::to_f64);
    let uf = [sa.std_dev(), p.std_dev(), saturation_fraction.std_dev()].map(Float::to_f64);
    let r = u_call(
        plain,
        [sa.value(), p.value(), saturation_fraction.value()],
        [sa.std_dev(), p.std_dev(), saturation_fraction.std_dev()],
        [true, true, true],
        ["sa", "p", "saturation_fraction"],
        |v, need| air_gradient(v, need, false),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(
                &vf,
                &uf,
                [None, None, Some(1.0)],
                ["sa", "p", "saturation_fraction"],
            ),
            0.0,
        )
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`t_freezing_air`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. The corner at `saturation_fraction = 0` has a value step of 0 and one slope; the warning also names a fraction whose +/- 2 `std_dev` passes 1.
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
/// use ricemath_teos10::freezing_air::t_freezing_air_propagate;
/// let r = t_freezing_air_propagate([35.0_f64, 500.0, 0.5], [0.01, 0.0, 0.1], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`t_freezing_air_u`]: one measured number for each input.
/// - [`t_freezing_air`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing_air`.
pub fn t_freezing_air_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, p, saturation_fraction] = value;
    let plain = t_freezing_air(sa, p, saturation_fraction)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true, true],
        ["sa", "p", "saturation_fraction"],
        |v, need| air_gradient(v, need, false),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(
                &vf,
                &uf,
                [None, None, Some(1.0)],
                ["sa", "p", "saturation_fraction"],
            ),
            0.0,
        )
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`ct_freezing_air`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`, `saturation_fraction`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. The corner at `saturation_fraction = 0` has a value step of 0 and one slope.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_freezing_air`]. The result is in degrees C.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_freezing_air`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing_air::{ct_freezing_air, ct_freezing_air_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_freezing_air_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(500.0), Measured::new(0.5, 0.1).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), ct_freezing_air(35.0_f64, 500.0, 0.5).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_freezing_air_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_freezing_air`]: the plain call.
///
/// # References
/// Same method and sources as `ct_freezing_air`.
pub fn ct_freezing_air_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
    saturation_fraction: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_freezing_air(sa.value(), p.value(), saturation_fraction.value())?;
    let vf = [sa.value(), p.value(), saturation_fraction.value()].map(Float::to_f64);
    let uf = [sa.std_dev(), p.std_dev(), saturation_fraction.std_dev()].map(Float::to_f64);
    let r = u_call(
        plain,
        [sa.value(), p.value(), saturation_fraction.value()],
        [sa.std_dev(), p.std_dev(), saturation_fraction.std_dev()],
        [true, true, true],
        ["sa", "p", "saturation_fraction"],
        |v, need| air_gradient(v, need, true),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(
                &vf,
                &uf,
                [None, None, Some(1.0)],
                ["sa", "p", "saturation_fraction"],
            ),
            0.0,
        )
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`ct_freezing_air`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. The corner at `saturation_fraction = 0` has a value step of 0 and one slope.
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
/// use ricemath_teos10::freezing_air::ct_freezing_air_propagate;
/// let r = ct_freezing_air_propagate([35.0_f64, 500.0, 0.5], [0.01, 0.0, 0.1], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_freezing_air_u`]: one measured number for each input.
/// - [`ct_freezing_air`]: the plain call.
///
/// # References
/// Same method and sources as `ct_freezing_air`.
pub fn ct_freezing_air_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, p, saturation_fraction] = value;
    let plain = ct_freezing_air(sa, p, saturation_fraction)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true, true],
        ["sa", "p", "saturation_fraction"],
        |v, need| air_gradient(v, need, true),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        (
            upper_near(
                &vf,
                &uf,
                [None, None, Some(1.0)],
                ["sa", "p", "saturation_fraction"],
            ),
            0.0,
        )
    };
    Ok(corner_p(r, near, step))
}

#[rustfmt::skip]
#[path = "generated/freezing_air.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_limits() {
        assert!(t_freezing_air(35.0_f64, 0.0, -0.1).is_err());
        assert!(t_freezing_air(35.0_f64, 0.0, 1.1).is_err());
        assert!(t_freezing_air(35.0_f64, 0.0, f64::NAN).is_err());
        assert!(ct_freezing_air(35.0_f64, 0.0, f64::NAN).is_err());
    }
}
