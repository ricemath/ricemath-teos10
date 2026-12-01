//! Reference Salinity and Absolute Salinity from Practical Salinity, and back.
//!
//! Row: `SALINITY`. Spec: `spec/salinity.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and
//! the `_f32` twin), functions `sr_from_sp`, `sp_from_sr`, `sa_from_sp` and `sp_from_sa`.
//!
//! The Reference Salinity is `SR = UPS * SP` (g/kg) with `UPS = SSO / 35` of
//! `crate::constants`. Practical Salinity `SP` has no unit. The Absolute Salinity is
//! `SA = SR + delta_sa`: the caller gives the Absolute Salinity Anomaly `delta_sa` (g/kg; 0
//! for standard seawater). The global atlas of `delta_sa` is not in release 0.1 (`PLAN.md`).
//!
//! ```text
//! sr_from_sp = UPS * sp                    sp finite and >= 0 (name "sp")
//! sp_from_sr = sr / UPS                    sr finite and >= 0 (name "sr")
//! sa_from_sp = UPS * sp + delta_sa         sp as above; delta_sa finite (name "delta_sa");
//!                                          a result below 0 is Error::NoValue
//! sp_from_sa = (sa - delta_sa) / UPS       sa finite and >= 0 (name "sa"); delta_sa finite;
//!                                          sa - delta_sa below 0 is Error::NoValue
//! ```
//!
//! Input checks run first, in the order of the arguments, through
//! `crate::error::{check_non_negative, check_finite}`. `UPS` is converted with
//! `Float::from_f64`. Each finite result goes through `crate::error::value`. Fixture rows:
//! `k = 16`.

use crate::constants::UPS;
use crate::error::{Error, check_finite, check_non_negative, value};
use crate::float::Float;

/// Reference Salinity `SR = UPS * sp` from Practical Salinity, in g/kg.
///
/// `UPS` is `crate::constants::UPS` (`SSO / 35`, g/kg per Practical Salinity unit). `sp` is
/// the Practical Salinity (no unit). It must be finite and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sp"` when `sp` is not finite or is below 0.
/// [`Error::NoValue`] when the product is not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_teos10::constants::SSO;
/// // Practical Salinity 35 (standard seawater) has Reference Salinity `SSO`.
/// let sr = ricemath_teos10::salinity::sr_from_sp(35.0_f64).unwrap();
/// assert!((sr - SSO).abs() <= 2.0 * f64::EPSILON * SSO);
/// ```
pub fn sr_from_sp<T: Float>(sp: T) -> Result<T, Error> {
    check_non_negative("sp", sp)?;
    value(T::from_f64(UPS) * sp)
}

/// Practical Salinity `SP = sr / UPS` from Reference Salinity.
///
/// `sr` is the Reference Salinity in g/kg. It must be finite and at least 0. `UPS` is
/// `crate::constants::UPS`. The result, Practical Salinity, has no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sr"` when `sr` is not finite or is below 0.
/// [`Error::NoValue`] when the quotient is not a finite value of the type.
///
/// # Example
///
/// ```
/// // The Reference Salinity of standard seawater is Practical Salinity 35.
/// let sp = ricemath_teos10::salinity::sp_from_sr(ricemath_teos10::constants::SSO).unwrap();
/// assert!((sp - 35.0).abs() <= 4.0 * f64::EPSILON * 35.0);
/// ```
pub fn sp_from_sr<T: Float>(sr: T) -> Result<T, Error> {
    check_non_negative("sr", sr)?;
    value(sr / T::from_f64(UPS))
}

/// Absolute Salinity `SA = UPS * sp + delta_sa` from Practical Salinity, in g/kg.
///
/// `sp` is the Practical Salinity (no unit, finite, at least 0). `delta_sa` is the Absolute
/// Salinity Anomaly in g/kg (finite; the caller supplies it, and 0 is standard seawater).
/// `UPS` is `crate::constants::UPS`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sp"` when `sp` is not finite or is below 0, or
/// `"delta_sa"` when `delta_sa` is not finite. [`Error::NoValue`] when the Absolute Salinity
/// is below 0, or when it is not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_teos10::constants::SSO;
/// // No anomaly: Absolute Salinity equals the Reference Salinity `SSO`.
/// let sa = ricemath_teos10::salinity::sa_from_sp(35.0_f64, 0.0).unwrap();
/// assert!((sa - SSO).abs() <= 2.0 * f64::EPSILON * SSO);
/// ```
pub fn sa_from_sp<T: Float>(sp: T, delta_sa: T) -> Result<T, Error> {
    check_non_negative("sp", sp)?;
    check_finite("delta_sa", delta_sa)?;
    let sa = T::from_f64(UPS) * sp + delta_sa;
    if sa < T::ZERO {
        return Err(Error::NoValue {
            reason: "the Absolute Salinity is below 0",
        });
    }
    value(sa)
}

/// Practical Salinity `SP = (sa - delta_sa) / UPS` from Absolute Salinity.
///
/// `sa` is the Absolute Salinity in g/kg (finite, at least 0). `delta_sa` is the Absolute
/// Salinity Anomaly in g/kg (finite). `UPS` is `crate::constants::UPS`. The result has no
/// unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sa"` when `sa` is not finite or is below 0, or
/// `"delta_sa"` when `delta_sa` is not finite. [`Error::NoValue`] when `sa - delta_sa` is
/// below 0, or when the quotient is not a finite value of the type.
///
/// # Example
///
/// ```
/// // Standard seawater with no anomaly has Practical Salinity 35.
/// let sp = ricemath_teos10::salinity::sp_from_sa(ricemath_teos10::constants::SSO, 0.0).unwrap();
/// assert!((sp - 35.0).abs() <= 4.0 * f64::EPSILON * 35.0);
/// ```
pub fn sp_from_sa<T: Float>(sa: T, delta_sa: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("delta_sa", delta_sa)?;
    let sr = sa - delta_sa;
    if sr < T::ZERO {
        return Err(Error::NoValue {
            reason: "sa minus delta_sa is below 0",
        });
    }
    value(sr / T::from_f64(UPS))
}
