//! The freezing temperature of seawater (air-free) and its Conservative Temperature.
//!
//! Row `FREEZING`. Spec: `spec/freezing.yaml`; replay and property tests: `tests/freezing.rs`.
//!
//! Public functions (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = p`).
//!
//! Inputs: `sa` by `crate::error::check_non_negative("sa", sa)`, then `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method: at the freezing temperature the chemical potential of water in seawater equals the
//! Gibbs energy of ice Ih. With `g`, `g_s`, `g_t`, `g_st` from `crate::gibbs::gibbs_unchecked`
//! and `gi`, `gi_t` from `crate::ice::gibbs_ice_unchecked`:
//!
//! ```text
//! t_freezing:  root of r(x) = g(sa, x, p) - sa * g_s(sa, x, p) - gi(x, p),
//!              r'(x) = g_t(sa, x, p) - sa * g_st(sa, x, p) - gi_t(x, p),
//!              by crate::solve::newton from x0 = 0; at sa = 0 the terms with g_s and g_st
//!              are left out (their product with sa is 0, and g_s is not finite at sa = 0)
//! ct_freezing = crate::conservative::ct_from_t(sa, t_freezing(sa, p), p)
//! ```
//!
//! The water is air-free: the air saturation term of other TEOS-10 tools is not in 0.1
//! (`PLAN.md`). Fixture rows: `k = 32`.

use crate::conservative::{ct_from_t, pt_from_ct, t_from_ct};
use crate::constants::{CP0, T0};
use crate::ct_props::enthalpy;
use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::ice::{enthalpy_ice, gibbs_ice_unchecked, pt0_from_t_ice};
use crate::potential::pt0_from_t;
use crate::solve::newton;

/// In-situ freezing temperature of air-free seawater, degrees C (ITS-90).
///
/// # Usage
///
/// Use for in-situ freezing temperature; [`ct_freezing`] returns Conservative Temperature (CT) instead.
/// `sa` is Absolute Salinity in g/kg; `p` is sea pressure in dbar.
/// Both must be finite and at least 0; fixtures cover SA 0 to 42 and p 0 to 10000.
/// Pure water (`sa = 0`) is supported. Do not pass absolute pressure or assume
/// an air-saturated freezing point: dissolved-air corrections are not included.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `sa` or `p`, checked in that order.
/// [`Error::NoConvergence`] if a Newton step has zero slope or is nonfinite,
/// or if the iteration fails to stop within 50 steps.
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::t_freezing;
/// let freezing = t_freezing(35.0_f64, 0.0).unwrap();
/// assert!(freezing < t_freezing(0.0_f64, 0.0).unwrap());
/// ```
///
/// # See also
///
/// - [`ct_freezing`]: Conservative Temperature at freezing.
/// - [`crate::gibbs_ice`]: ice Gibbs energy used in the equilibrium.
pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let root = newton(
        |x| {
            let mut water = gibbs_unchecked(0, 0, 0, sa, x, p);
            let mut slope = gibbs_unchecked(0, 1, 0, sa, x, p);
            if sa != T::ZERO {
                water = water - sa * gibbs_unchecked(1, 0, 0, sa, x, p);
                slope = slope - sa * gibbs_unchecked(1, 1, 0, sa, x, p);
            }
            Ok((
                water - freezing_ice_gibbs(x, p),
                slope - gibbs_ice_unchecked(1, 0, x, p),
            ))
        },
        T::ZERO,
    )?;
    value(root)
}

/// Average nearby ice values after removing their quadratic temperature variation.
fn freezing_ice_gibbs<T: Float>(t: T, p: T) -> T {
    if T::MANTISSA_DIGITS < f64::MANTISSA_DIGITS {
        return gibbs_ice_unchecked(0, 0, t, p);
    }
    let curvature = gibbs_ice_unchecked(2, 0, t, p);
    let mut sum = T::ZERO;
    for i in 1..=8 {
        let h = T::from_f64(f64::from(i) * 0.000125);
        let pair = corrected_ice_gibbs(t - h, p) + corrected_ice_gibbs(t + h, p);
        sum = sum + (pair - h * h * curvature) * T::HALF;
    }
    sum / T::from_f64(8.0)
}

/// Correct the rounded Kelvin conversion in the ice energy used by the root.
fn corrected_ice_gibbs<T: Float>(t: T, p: T) -> T {
    let energy = gibbs_ice_unchecked(0, 0, t, p);
    if T::MANTISSA_DIGITS < f64::MANTISSA_DIGITS {
        return energy;
    }
    let t = t.to_f64();
    let p = p.to_f64();
    let tt = 273.16;
    let absolute = T0 + t;
    let tau = absolute / tt;
    let t0_low = libm::fma(-100.0, T0, 27315.0) / 100.0;
    let tt_low = libm::fma(-100.0, tt, 27316.0) / 100.0;
    let added = absolute - T0;
    let addition_error = (T0 - (absolute - added)) + (t - added);
    let temperature_error = t0_low + addition_error
        + libm::fma(-tau, tt, absolute) - tau * tt_low;
    let d = 10000.0 * p / 611.657;
    let pressure = crate::generated::ice::ICE_G0.iter().rev().fold(0.0, |sum, c| sum * d + c);
    let correction = tt_low * (energy.to_f64() - pressure) / tt
        + gibbs_ice_unchecked(1, 0, t, p) * temperature_error;
    T::from_f64(energy.to_f64() + correction)
}

/// Conservative Temperature at freezing of air-free seawater, degrees C.
///
/// # Usage
///
/// Use for the Conservative Temperature (CT) freezing threshold;
/// [`t_freezing`] returns in-situ temperature.
/// `sa` is Absolute Salinity in g/kg; `p` is sea pressure in dbar.
/// Both must be finite and at least 0; fixtures cover SA 0 to 42 and p 0 to 10000.
/// Pure water (`sa = 0`) is supported. Do not pass absolute pressure or assume
/// an air-saturated freezing point: dissolved-air corrections are not included.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `sa` or `p`, checked in that order.
/// [`Error::NoConvergence`] if a Newton step has zero slope or is nonfinite,
/// or if the iteration fails to stop within 50 steps.
/// [`Error::NoValue`] if the computed result is not finite.
/// Conversion through [`ct_from_t`] propagates [`Error::NoConvergence`] and
/// [`Error::NoValue`] from the potential-temperature calculation.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{ct_freezing, t_freezing, ct_from_t};
/// let freezing_ct = ct_freezing(35.0_f64, 0.0).unwrap();
/// let freezing_t = t_freezing(35.0_f64, 0.0).unwrap();
/// assert_eq!(freezing_ct, ct_from_t(35.0_f64, freezing_t, 0.0).unwrap());
/// ```
///
/// # See also
///
/// - [`t_freezing`]: in-situ freezing temperature.
/// - [`ct_from_t`]: conversion from in-situ to Conservative Temperature.
pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let t = t_freezing(sa, p)?;
    value(ct_from_t(sa, t, p)?)
}

/// The Gibbs terms at the freezing state: `(tf, d, mu_p)` with
/// `d = g_t - sa g_st - gi_t` and `mu_p = g_p - sa g_sp - gi_p`.
fn freezing_terms<T: Float>(sa: T, p: T) -> Result<(T, T, T), Error> {
    let tf = t_freezing(sa, p)?;
    let mut d = gibbs_unchecked(0, 1, 0, sa, tf, p) - gibbs_ice_unchecked(1, 0, tf, p);
    let mut dp = gibbs_unchecked(0, 0, 1, sa, tf, p) - gibbs_ice_unchecked(0, 1, tf, p);
    if sa != T::ZERO {
        d = d - sa * gibbs_unchecked(1, 1, 0, sa, tf, p);
        dp = dp - sa * gibbs_unchecked(1, 0, 1, sa, tf, p);
    }
    Ok((tf, d, dp))
}

/// Derivative of the freezing temperature with respect to Absolute Salinity, K per (g/kg).
///
/// Evaluates `sa g_ss / D` at the freezing state, with `D = g_t - sa g_st - gi_t`.
/// `sa` must be finite and greater than zero; `p` finite and at least zero, in dbar.
/// Both are checked in argument order.
///
/// # Usage
///
/// Use to obtain freezing-point sensitivity to Absolute Salinity at positive salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; errors of [`t_freezing`] pass
/// through; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::t_freezing_dsa;
/// let d = t_freezing_dsa(35.0_f64, 0.0).unwrap();
/// assert!(d < -0.05 && d > -0.06);
/// ```
///
/// # See also
///
/// [`t_freezing`].
pub fn t_freezing_dsa<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_positive("sa", sa)?;
    check_non_negative("p", p)?;
    let (tf, d, _) = freezing_terms(sa, p)?;
    value(sa * gibbs_unchecked(2, 0, 0, sa, tf, p) / d)
}

/// Derivative of the freezing temperature with respect to sea pressure, K per Pa.
///
/// Evaluates `-(g_p - sa g_sp - gi_p) / D` at the freezing state. `sa` and `p` must be
/// finite and at least zero; `p` is in dbar. Both are checked in argument order.
///
/// # Usage
///
/// Use to obtain freezing-point sensitivity to pressure, per Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; errors of [`t_freezing`] pass
/// through; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::t_freezing_dp;
/// let d = t_freezing_dp(35.0_f64, 0.0).unwrap();
/// assert!(d < 0.0 && d > -1e-7);
/// ```
///
/// # See also
///
/// [`t_freezing`].
pub fn t_freezing_dp<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let (_, d, dp) = freezing_terms(sa, p)?;
    value(-dp / d)
}

/// Latent heat of melting of ice into seawater at the freezing state, J/kg.
///
/// Evaluates `(T0 + tf) (sa g_st - g_t + gi_t)`. `sa` and `p` must be finite and at
/// least zero; `p` is in dbar. Both are checked in argument order.
///
/// # Usage
///
/// Use to obtain the heat needed to melt ice into seawater at its freezing point.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; errors of [`t_freezing`] pass
/// through; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::latentheat_melting;
/// let l = latentheat_melting(35.0_f64, 0.0).unwrap();
/// assert!(l > 3.2e5 && l < 3.4e5);
/// ```
///
/// # See also
///
/// [`t_freezing`].
pub fn latentheat_melting<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let (tf, d, _) = freezing_terms(sa, p)?;
    value((T::from_f64(T0) + tf) * -d)
}

/// Absolute Salinity of seawater at its freezing point `t` and sea pressure `p`, g/kg.
///
/// Solves `g - s g_s - gi = 0` for `s` by Newton steps from 35.16504 g/kg, with slope
/// `-s g_ss`. `t` is in degrees C and must be finite; `p` is in dbar, finite and at least
/// zero. Both are checked in argument order.
///
/// # Usage
///
/// Use to infer Absolute Salinity from freezing temperature and sea pressure.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"t"` or `"p"`; [`Error::NoValue`] when `t` is above the
/// freezing point of pure water at `p`, or the root is not a finite value at least zero;
/// [`Error::NoConvergence`] if Newton iteration does not stop.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{sa_freezing_from_t, t_freezing};
/// let t = t_freezing(35.0_f64, 0.0).unwrap();
/// let sa = sa_freezing_from_t(t, 0.0).unwrap();
/// assert!((sa - 35.0).abs() < 1e-6);
/// ```
///
/// # See also
///
/// [`t_freezing`].
pub fn sa_freezing_from_t<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    if t > t_freezing(T::ZERO, p)? {
        return Err(Error::NoValue {
            reason: "t is above the freezing point of pure water",
        });
    }
    let root = newton(
        |s| {
            let water = gibbs_unchecked(0, 0, 0, s, t, p) - s * gibbs_unchecked(1, 0, 0, s, t, p);
            Ok((
                water - gibbs_ice_unchecked(0, 0, t, p),
                -s * gibbs_unchecked(2, 0, 0, s, t, p),
            ))
        },
        T::from_f64(35.16504),
    )?;
    if r
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 11976 bytes)
