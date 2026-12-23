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
pub fn ct_freezing_air<T: Float>(sa: T, p: T, saturation_fraction: T) -> Result<T, Error> {
    if saturation_fraction == T::ZERO && saturation_fraction.is_finite() {
        return crate::freezing::ct_freezing(sa, p);
    }
    let t = t_freezing_air(sa, p, saturation_fraction)?;
    value(ct_from_t(sa, t, p)?)
}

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
