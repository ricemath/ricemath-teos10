//! Density, specific volume, expansion and contraction coefficients, sound speed and potential
//! density anomaly of seawater from the Conservative Temperature.
//!
//! Row `CT-PROPERTIES`. Spec: `spec/ct_props.yaml`. Tests: `tests/ct_props.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rho<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! pub fn specvol<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! pub fn alpha<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! pub fn beta<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! pub fn sound_speed<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error>
//! pub fn sigma0<T: Float>(sa: T, ct: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments in the order of the signature).
//!
//! Inputs, in the order of the arguments: `sa` by `crate::error::check_non_negative("sa", sa)`
//! (`beta`: then also `check_positive("sa", sa)`), `ct` by `check_finite("ct", ct)`, `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method: `pt = crate::conservative::pt_from_ct(sa, ct)` and
//! `t = crate::potential::pt_from_t(sa, pt, 0, p)` (pass their errors through); then the Gibbs
//! derivatives at `(sa, t, p)` from `crate::gibbs::gibbs_unchecked`, `big_pt = T0 + pt`, `CP0`
//! of `crate::constants`, and exactly these forms:
//!
//! ```text
//! rho          = 1 / g_p                                                  kg/m^3
//! specvol      = g_p                                                      m^3/kg
//! sound_speed  = g_p * sqrt(g_tt / (g_tp * g_tp - g_tt * g_pp))           m/s
//! alpha        = -g_tp * CP0 / (g_p * big_pt * g_tt)                      1/K  (wrt CT)
//! beta         = -(g_sp + g_tp * dt) / g_p,                               kg/g (at const CT)
//!                dt = (g_s0 / big_pt - g_st) / g_tt,   g_s0 = g_s(sa, pt, 0)
//! sigma0       = rho(sa, ct, 0) - 1000                                    kg/m^3
//! ```
//!
//! (`alpha` and `beta` follow from `CT = h0(SA, pt) / CP0`: at fixed SA, `dCT/d entropy =
//! big_pt / CP0`, and at fixed CT, `d entropy / dSA = -g_s0 / big_pt`.) Fixture rows: `k = 32`.

use crate::conservative::pt_from_ct;
use crate::constants::{CP0, T0};
use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;
use crate::potential::pt_from_t;

/// Checks `sa`, `ct` and `p` in argument order.
fn check_inputs<T: Float>(sa: T, ct: T, p: T) -> Result<(), Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)
}

/// Potential temperature at sea pressure 0, and the in-situ temperature at `p`.
fn temperatures<T: Float>(sa: T, ct: T, p: T) -> Result<(T, T), Error> {
    let pt = pt_from_ct(sa, ct)?;
    let t = pt_from_t(sa, pt, T::ZERO, p)?;
    Ok((pt, t))
}

/// In-situ density `1 / g_p` from `(sa, ct, p)`, in kg/m^3.
///
/// # Usage
///
/// Use for density in kg/m^3; use
/// [`crate::rho_t`] when temperature is in-situ.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `ct` is Conservative
/// Temperature in degrees C (finite), and `p` is sea pressure in dbar
/// (finite, at least 0). This uses the Gibbs function through temperature conversion.
/// Do not confuse density with the potential density anomaly [`sigma0`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `ct`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{rho, specvol};
/// let density = rho(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(density, 1.0 / specvol(35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # See also
///
/// - [`crate::rho_t`]: density from in-situ temperature.
/// - [`specvol`]: reciprocal density.
/// - [`sigma0`]: potential density anomaly at sea pressure zero.
pub fn rho<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    value(T::ONE / gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Specific volume `g_p` from `(sa, ct, p)`, in m^3/kg.
///
/// # Usage
///
/// Use for specific volume in m^3/kg; use
/// [`rho`] for its reciprocal, density.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `ct` is Conservative
/// Temperature in degrees C (finite), and `p` is sea pressure in dbar
/// (finite, at least 0). This uses the Gibbs function through temperature conversion.
/// Do not supply in-situ temperature; use [`crate::specvol_t`] for that input.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `ct`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{specvol, specvol_t, t_from_ct};
/// let volume = specvol(35.0_f64, 10.0, 1000.0).unwrap();
/// let t = t_from_ct(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(volume, specvol_t(35.0_f64, t, 1000.0).unwrap());
/// ```
///
/// # See also
///
/// - [`rho`]: reciprocal specific volume.
/// - [`crate::specvol_t`]: specific volume from in-situ temperature.
pub fn specvol<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    value(gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Thermal expansion coefficient with respect to Conservative Temperature, in 1/K.
///
/// # Usage
///
/// Use for thermal expansion in 1/K at fixed salinity and pressure; use
/// [`crate::alpha_wrt_t`] for expansion with respect to in-situ temperature.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `ct` is Conservative
/// Temperature in degrees C (finite), and `p` is sea pressure in dbar
/// (finite, at least 0). This uses the Gibbs function through temperature conversion.
/// The derivative is with respect to Conservative Temperature, not in-situ temperature.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `ct`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::alpha;
/// let expansion = alpha(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(expansion > 0.0); // Warming this parcel at fixed salinity and pressure expands it.
/// ```
///
/// # See also
///
/// - [`crate::alpha_wrt_t`]: expansion with respect to in-situ temperature.
/// - [`beta`]: salinity response at fixed Conservative Temperature.
/// - [`rho`]: density at the same state.
pub fn alpha<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (pt, t) = temperatures(sa, ct, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let big_pt = T::from_f64(T0) + pt;
    value(-mixed * T::from_f64(CP0) / (volume * big_pt * thermal))
}

/// Haline contraction coefficient at constant Conservative Temperature, in kg/g.
///
/// # Usage
///
/// Use for haline contraction in kg/g at fixed Conservative Temperature and pressure; use
/// [`crate::beta_const_t`] for contraction at fixed in-situ temperature.
/// `sa` is Absolute Salinity in g/kg (finite, greater than 0), `ct` is Conservative
/// Temperature in degrees C (finite), and `p` is sea pressure in dbar
/// (finite, at least 0). This uses the Gibbs function through temperature conversion.
/// Zero salinity is excluded because the required salinity derivatives are singular.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `ct`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::beta;
/// let contraction = beta(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(contraction > 0.0); // Adding salt at fixed CT and pressure increases density.
/// ```
///
/// # See also
///
/// - [`crate::beta_const_t`]: contraction at fixed in-situ temperature.
/// - [`alpha`]: temperature response at fixed salinity.
/// - [`rho`]: density at the same state.
pub fn beta<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_positive("sa", sa)?;
    check_inputs(sa, ct, p)?;
    let (pt, t) = temperatures(sa, ct, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let saline_pressure = gibbs_unchecked(1, 0, 1, sa, t, p);
    let saline_temp = gibbs_unchecked(1, 1, 0, sa, t, p);
    let saline_surface = gibbs_unchecked(1, 0, 0, sa, pt, T::ZERO);
    let big_pt = T::from_f64(T0) + pt;
    let dt_dsa = (saline_surface / big_pt - saline_temp) / thermal;
    value(-(saline_pressure + mixed * dt_dsa) / volume)
}

/// Sound speed from `(sa, ct, p)`, in m/s.
///
/// # Usage
///
/// Use for sound speed in m/s; use
/// [`crate::sound_speed_t`] when temperature is in-situ.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `ct` is Conservative
/// Temperature in degrees C (finite), and `p` is sea pressure in dbar
/// (finite, at least 0). This uses the Gibbs function through temperature conversion.
/// Do not supply absolute pressure or substitute in-situ temperature for `ct`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`.
/// Inputs are checked in argument order (`sa`, `ct`, `p`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite. This includes a negative square-root argument.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{sound_speed, sound_speed_t, t_from_ct};
/// let speed = sound_speed(35.0_f64, 10.0, 1000.0).unwrap();
/// let t = t_from_ct(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(speed, sound_speed_t(35.0_f64, t, 1000.0).unwrap());
/// ```
///
/// # See also
///
/// - [`crate::sound_speed_t`]: sound speed from in-situ temperature.
/// - [`crate::t_from_ct`]: conversion to in-situ temperature.
pub fn sound_speed<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value(volume * (thermal / (mixed * mixed - thermal * pressure)).sqrt())
}

/// Potential density anomaly `rho(sa, ct, 0) - 1000`, in kg/m^3.
///
/// # Usage
///
/// Use to compare potential density anomalies referenced to sea pressure zero;
/// use [`rho`] for in-situ density at a specified pressure.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0); `ct` is Conservative
/// Temperature in degrees C (finite). The result is in kg/m^3.
/// The result has 1000 kg/m^3 subtracted; do not treat it as total density.
/// Do not supply in-situ temperature or substitute Practical Salinity for Absolute Salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`.
/// Inputs are checked in argument order (`sa`, `ct`).
/// [`Error::NoConvergence`] if a temperature solve has a zero slope, a nonfinite
/// step, or fails to converge within 50 steps.
/// [`Error::NoValue`] if an intermediate temperature or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{sigma0, rho};
/// let anomaly = sigma0(35.0_f64, 10.0).unwrap();
/// assert_eq!(anomaly, rho(35.0_f64, 10.0, 0.0).unwrap() - 1000.0);
/// ```
///
/// # See also
///
/// - [`rho`]: density including the reference offset.
/// - [`crate::rho_t`]: density from in-situ temperature.
pub fn sigma0<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    value(rho(sa, ct, T::ZERO)? - T::from_f64(1000.0))
}
