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

/// Changes Practical Salinity into Reference Salinity `SR = UPS * sp`, in g/kg.
///
/// # Usage
///
/// Use this to convert unitless Practical Salinity `sp` to Reference Salinity.
/// `sp` must be finite and at least 0; the result is in g/kg.
/// Use [`sa_from_sp`] when a caller-supplied Absolute Salinity Anomaly is available.
/// Practical Salinity is not in g/kg; do not pass Absolute Salinity as `sp`.
/// `UPS` is [`crate::constants::UPS`] (`SSO / 35`).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sp"` when `sp` is not finite or is below 0.
/// [`Error::NoValue`] when the product is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{constants::SSO, sr_from_sp};
/// let sr = sr_from_sp(35.0_f64).unwrap();
/// assert!((sr - SSO).abs() <= 2.0 * f64::EPSILON * SSO);
/// ```
///
/// # How it fits
///
/// [`sp_from_sr`] is the inverse. [`sa_from_sp`] adds a local
/// anomaly to get Absolute Salinity. Background:
/// [Salinity](https://en.wikipedia.org/wiki/Salinity).
///
/// # See also
///
/// - [`sp_from_sr`]: the inverse conversion to Practical Salinity.
/// - [`sa_from_sp`]: includes a caller-supplied salinity anomaly.
///
/// # Specification
/// Spec `spec/salinity.yaml` range note (the function group): sp, sr, sa finite and >= 0; `delta_sa` finite (else `InvalidInput`); a negative result is `NoValue`
/// Input units: `sp` dimensionless PSS-78. Result units: g/kg.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sr_from_sp<T: Float>(sp: T) -> Result<T, Error> {
    check_non_negative("sp", sp)?;
    value(T::from_f64(UPS) * sp)
}

/// Changes Reference Salinity into Practical Salinity `SP = sr / UPS`.
///
/// # Usage
///
/// Use this to recover unitless Practical Salinity from Reference Salinity `sr`.
/// `sr` is in g/kg and must be finite and at least 0.
/// Use [`sp_from_sa`] for Absolute Salinity with a known anomaly instead.
/// Do not treat Reference Salinity and Absolute Salinity as interchangeable
/// when the anomaly is nonzero. `UPS` is [`crate::constants::UPS`].
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sr"` when `sr` is not finite or is below 0.
/// [`Error::NoValue`] when the quotient is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{constants::SSO, sp_from_sr};
/// let sp = sp_from_sr(SSO).unwrap();
/// assert!((sp - 35.0).abs() <= 4.0 * f64::EPSILON * 35.0);
/// ```
///
/// # How it fits
///
/// [`sr_from_sp`] is the inverse. [`sp_from_sa`] removes a
/// local anomaly first. Background: [Salinity](https://en.wikipedia.org/wiki/Salinity).
///
/// # See also
///
/// - [`sr_from_sp`]: the inverse conversion to Reference Salinity.
/// - [`sp_from_sa`]: removes an Absolute Salinity Anomaly before conversion.
///
/// # Specification
/// Spec `spec/salinity.yaml` range note (the function group): sp, sr, sa finite and >= 0; `delta_sa` finite (else `InvalidInput`); a negative result is `NoValue`
/// Input units: `sr` g/kg. Result units: dimensionless (PSS-78).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sp_from_sr<T: Float>(sr: T) -> Result<T, Error> {
    check_non_negative("sr", sr)?;
    value(sr / T::from_f64(UPS))
}

/// Changes Practical Salinity into Absolute Salinity `SA = UPS * sp + delta_sa`, in g/kg. Most
/// other functions of this library need Absolute Salinity.
///
/// # Usage
///
/// Use this when Practical Salinity and an Absolute Salinity Anomaly are known.
/// `sp` is unitless, finite and at least 0; `delta_sa` is finite, in g/kg.
/// The result is in g/kg. The caller supplies the anomaly; no atlas is consulted.
/// Use [`sr_from_sp`] for Reference Salinity; `delta_sa = 0` gives the same value.
/// Do not pass g/kg as `sp`. A negative anomaly must not make the result negative.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sp"` when `sp` is not finite or is below 0, or
/// `"delta_sa"` when `delta_sa` is not finite. [`Error::NoValue`] when the Absolute Salinity
/// is below 0, or when it is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{constants::SSO, sa_from_sp};
/// let sa = sa_from_sp(35.0_f64, 0.0).unwrap();
/// assert!((sa - SSO).abs() <= 2.0 * f64::EPSILON * SSO);
/// ```
///
/// # How it fits
///
/// Use the result as `sa` in the other sections. [`sp_from_sa`] is the inverse.
/// [`sr_from_sp`] is the same without an anomaly. Background:
/// [Salinity](https://en.wikipedia.org/wiki/Salinity).
///
/// # See also
///
/// - [`sp_from_sa`]: the inverse with the same caller-supplied anomaly.
/// - [`sr_from_sp`]: Reference Salinity without an anomaly.
///
/// # Specification
/// Spec `spec/salinity.yaml` range note (the function group): sp, sr, sa finite and >= 0; `delta_sa` finite (else `InvalidInput`); a negative result is `NoValue`
/// Input units: `sp` dimensionless PSS-78; `delta_sa` g/kg. Result units: g/kg.
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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

/// Changes Absolute Salinity into Practical Salinity `SP = (sa - delta_sa) / UPS`.
///
/// # Usage
///
/// Use this to recover unitless Practical Salinity from Absolute Salinity `sa`.
/// `sa` is finite and at least 0, in g/kg; `delta_sa` is finite, also in g/kg.
/// Supply the same anomaly used by [`sa_from_sp`]; no atlas is consulted.
/// Use [`sp_from_sr`] if the input is Reference Salinity instead.
/// Do not mix g/kg with unitless Practical Salinity. `delta_sa > sa` has no value.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"sa"` when `sa` is not finite or is below 0, or
/// `"delta_sa"` when `delta_sa` is not finite. [`Error::NoValue`] when `sa - delta_sa` is
/// below 0, or when the quotient is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{constants::SSO, sp_from_sa};
/// let sp = sp_from_sa(SSO, 0.0).unwrap();
/// assert!((sp - 35.0).abs() <= 4.0 * f64::EPSILON * 35.0);
/// ```
///
/// # How it fits
///
/// [`sa_from_sp`] is the inverse. [`sp_from_sr`] is the same
/// without an anomaly. Background: [Salinity](https://en.wikipedia.org/wiki/Salinity).
///
/// # See also
///
/// - [`sa_from_sp`]: the inverse with the same caller-supplied anomaly.
/// - [`sp_from_sr`]: conversion from Reference Salinity without an anomaly.
///
/// # Specification
/// Spec `spec/salinity.yaml` range note (the function group): sp, sr, sa finite and >= 0; `delta_sa` finite (else `InvalidInput`); a negative result is `NoValue`
/// Input units: `sa` g/kg; `delta_sa` g/kg. Result units: dimensionless (PSS-78).
/// Citations: TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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
