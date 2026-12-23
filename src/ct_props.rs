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

use crate::conservative::{pt_from_ct, t_from_ct};
use crate::constants::{CP0, T0};
use crate::density::kappa_t;
use crate::energy::{enthalpy_t, internal_energy_t};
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

/// Gives the density of seawater in kg/m^3, from Conservative Temperature `ct`. It equals `1 /
/// g_p`.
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
/// # How it fits
///
/// [`rho_t`](crate::rho_t) takes in-situ temperature. [`specvol`] is the inverse.
/// [`sigma0`] is the same density at the surface minus 1000. Background:
/// [Density](https://en.wikipedia.org/wiki/Density).
///
/// # See also
///
/// - [`crate::rho_t`]: density from in-situ temperature.
/// - [`specvol`]: reciprocal density.
/// - [`sigma0`]: potential density anomaly at sea pressure zero.
///
/// # Specification
/// Spec `spec/ct_props.yaml` range note (the function group): sa finite and >= 0 (beta: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn rho<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    value(T::ONE / gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Gives the specific volume of seawater in m^3/kg, from Conservative Temperature `ct`. It equals
/// `g_p`.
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
/// # How it fits
///
/// [`rho`] is its inverse. [`specvol_t`](crate::specvol_t) takes in-situ temperature.
/// Background: [Specific volume](https://en.wikipedia.org/wiki/Specific_volume).
///
/// # See also
///
/// - [`rho`]: reciprocal specific volume.
/// - [`crate::specvol_t`]: specific volume from in-situ temperature.
///
/// # Specification
/// Spec `spec/ct_props.yaml` range note (the function group): sa finite and >= 0 (beta: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: m^3/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn specvol<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    value(gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Gives the thermal expansion coefficient of seawater with respect to Conservative Temperature, in
/// 1/K. It tells how much the water expands when its Conservative Temperature rises.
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
/// # How it fits
///
/// [`alpha_wrt_t`](crate::alpha_wrt_t) uses in-situ temperature. [`beta`] is the
/// matching response to salt. [`n_squared`](crate::n_squared) uses both. Background: [Thermal
/// expansion](https://en.wikipedia.org/wiki/Thermal_expansion).
///
/// # See also
///
/// - [`crate::alpha_wrt_t`]: expansion with respect to in-situ temperature.
/// - [`beta`]: salinity response at fixed Conservative Temperature.
/// - [`rho`]: density at the same state.
///
/// # Specification
/// Spec `spec/ct_props.yaml` range note (the function group): sa finite and >= 0 (beta: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: 1/K.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn alpha<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (pt, t) = temperatures(sa, ct, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let big_pt = T::from_f64(T0) + pt;
    value(-mixed * T::from_f64(CP0) / (volume * big_pt * thermal))
}

/// Gives the haline contraction coefficient of seawater at constant Conservative Temperature, in
/// kg/g. It tells how much the water shrinks when you add salt.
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
/// # How it fits
///
/// [`beta_const_t`](crate::beta_const_t) holds the in-situ temperature fixed instead.
/// [`alpha`] is the matching response to heat. [`n_squared`](crate::n_squared) uses
/// both. Background: [Salinity](https://en.wikipedia.org/wiki/Salinity).
///
/// # See also
///
/// - [`crate::beta_const_t`]: contraction at fixed in-situ temperature.
/// - [`alpha`]: temperature response at fixed salinity.
/// - [`rho`]: density at the same state.
///
/// # Specification
/// Spec `spec/ct_props.yaml` range note (the function group): sa finite and >= 0 (beta: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: kg/g.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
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

/// Gives the speed of sound in seawater in m/s, from Conservative Temperature `ct`. Use it for
/// sonar and acoustic work.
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
/// # How it fits
///
/// [`sound_speed_t`](crate::sound_speed_t) takes in-situ temperature.
/// [`t_from_ct`] gives the temperature that the function uses inside. Background:
/// [Speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound).
///
/// # See also
///
/// - [`crate::sound_speed_t`]: sound speed from in-situ temperature.
/// - [`crate::t_from_ct`]: conversion to in-situ temperature.
///
/// # Specification
/// Spec `spec/ct_props.yaml` range note (the function group): sa finite and >= 0 (beta: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: m/s.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sound_speed<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value(volume * (thermal / (mixed * mixed - thermal * pressure)).sqrt())
}

/// Gives the potential density anomaly in kg/m^3: the density `rho(sa, ct, 0)` that the water has
/// at the surface, minus 1000.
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
/// # How it fits
///
/// [`rho`] gives the full density at any pressure. Feed the function with the result of
/// [`ct_from_t`](crate::ct_from_t) if you have in-situ temperatures. Background: [Potential
/// density](https://en.wikipedia.org/wiki/Potential_density).
///
/// # See also
///
/// - [`rho`]: density including the reference offset.
/// - [`crate::rho_t`]: density from in-situ temperature.
///
/// # Specification
/// Spec `spec/ct_props.yaml` range note (the function group): sa finite and >= 0 (beta: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sigma0<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    value(rho(sa, ct, T::ZERO)? - T::from_f64(1000.0))
}

/// `rho(sa, ct, p_ref) - 1000`.
fn sigma_at<T: Float>(sa: T, ct: T, p_ref: f64) -> Result<T, Error> {
    value(rho(sa, ct, T::from_f64(p_ref))? - T::from_f64(1000.0))
}

/// Potential density anomaly `rho(sa, ct, 1000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 1000 dbar.
///
/// # Usage
///
/// Use to obtain potential density anomaly referenced to 1000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Examples
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma1(35.0_f64, 10.0).unwrap();
/// assert!((s - 31.5).abs() < 3.0); // kg/m^3
/// ```
///
/// # See also
///
/// [`sigma0`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sigma1<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 1000.0)
}

/// Potential density anomaly `rho(sa, ct, 2000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 2000 dbar.
///
/// # Usage
///
/// Use to obtain potential density anomaly referenced to 2000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Examples
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma2(35.0_f64, 10.0).unwrap();
/// assert!((s - 36.0).abs() < 3.0); // kg/m^3
/// ```
///
/// # See also
///
/// [`sigma0`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sigma2<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 2000.0)
}

/// Potential density anomaly `rho(sa, ct, 3000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 3000 dbar.
///
/// # Usage
///
/// Use to obtain potential density anomaly referenced to 3000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Examples
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma3(35.0_f64, 10.0).unwrap();
/// assert!((s - 40.3).abs() < 3.0); // kg/m^3
/// ```
///
/// # See also
///
/// [`sigma0`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sigma3<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 3000.0)
}

/// Potential density anomaly `rho(sa, ct, 4000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 4000 dbar.
///
/// # Usage
///
/// Use to obtain potential density anomaly referenced to 4000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Examples
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma4(35.0_f64, 10.0).unwrap();
/// assert!((s - 44.6).abs() < 3.0); // kg/m^3
/// ```
///
/// # See also
///
/// [`sigma0`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sigma4<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 4000.0)
}

/// Specific enthalpy from `(sa, ct, p)`, in J/kg.
///
/// `enthalpy_t` at `t = t_from_ct(sa, ct, p)`. Inputs are the same as [`rho`].
///
/// # Usage
///
/// Use to obtain specific enthalpy from Conservative Temperature.
///
/// # Errors
///
/// The errors of [`rho`].
///
/// # Examples
///
/// ```
/// let h = ricemath_teos10::ct_props::enthalpy(35.0_f64, 10.0, 0.0).unwrap();
/// assert!((h - 39_900.0).abs() < 500.0); // J/kg
/// ```
///
/// # See also
///
/// [`crate::energy::enthalpy_t`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: temperature conversion and outer arithmetic use f32; delegated enthalpy/internal energy use f64 accumulation followed by one rounding to f32.
pub fn enthalpy<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(enthalpy_t(sa, t_from_ct(sa, ct, p)?, p)?)
}

/// Specific internal energy from `(sa, ct, p)`, in J/kg.
///
/// `internal_energy_t` at `t = t_from_ct(sa, ct, p)`. Inputs are the same as [`rho`].
///
/// # Usage
///
/// Use to obtain internal energy from Conservative Temperature.
///
/// # Errors
///
/// The errors of [`rho`].
///
/// # Examples
///
/// ```
/// let u = ricemath_teos10::ct_props::internal_energy(35.0_f64, 10.0, 0.0).unwrap();
/// assert!((u - 39_800.0).abs() < 500.0); // J/kg
/// ```
///
/// # See also
///
/// [`crate::energy::internal_energy_t`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: temperature conversion and outer arithmetic use f32; delegated enthalpy/internal energy use f64 accumulation followed by one rounding to f32.
pub fn internal_energy<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(internal_energy_t(sa, t_from_ct(sa, ct, p)?, p)?)
}

/// Isentropic compressibility from `(sa, ct, p)`, in 1/Pa.
///
/// `kappa_t` at `t = t_from_ct(sa, ct, p)`. Inputs are the same as [`rho`].
///
/// # Usage
///
/// Use to obtain isentropic compressibility from Conservative Temperature.
///
/// # Errors
///
/// The errors of [`rho`].
///
/// # Examples
///
/// ```
/// let k = ricemath_teos10::ct_props::kappa(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((k - 4.3e-10).abs() < 2e-11); // 1/Pa
/// ```
///
/// # See also
///
/// [`crate::density::kappa_t`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: 1/Pa.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn kappa<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(kappa_t(sa, t_from_ct(sa, ct, p)?, p)?)
}

/// The ratio [`alpha`] / [`beta`] from `(sa, ct, p)`, in (g/kg)/K.
///
/// Inputs are the same as [`beta`]: `sa` is greater than 0.
///
/// # Usage
///
/// Use to compare thermal expansion with haline contraction at positive salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"sa"`, `"ct"` or `"p"` (checked as in [`rho`]), then
/// `"sa"` when salinity is zero. The other errors are those of [`alpha`] and [`beta`].
///
/// # Examples
///
/// ```
/// let r = ricemath_teos10::ct_props::alpha_on_beta(35.0_f64, 10.0, 0.0).unwrap();
/// assert!((r - 0.22).abs() < 0.05);
/// ```
///
/// # See also
///
/// [`beta`].
///
/// # Specification
/// Spec `spec/ct_props2.yaml` range note (the function group): sa finite and >= 0 (`alpha_on_beta`: > 0); ct finite; p finite and >= 0 (else `InvalidInput` with the name)
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: (g/kg)/K.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn alpha_on_beta<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(alpha(sa, ct, p)? / beta(sa, ct, p)?)
}
/// Specific volume relative to Standard Ocean salinity at CT = 0, in m^3/kg.
///
/// # Usage
///
/// Inputs and units are those of [`rho`]. Subtracts the reference at the same pressure.
///
/// # Errors
///
/// The input, temperature convergence and finite-value errors of [`rho`].
///
/// # Examples
///
/// ```
/// let v = ricemath_teos10::ct_props::specvol_anom_standard(35.165_04_f64, 0.0, 1000.0).unwrap();
/// assert_eq!(v, 0.0);
/// ```
///
/// # See also
///
/// [`specvol`].
///
/// # Specification
/// Spec `spec/ct_props3.yaml` range note (the function group): sa finite >= 0; rho finite > 0; ct finite; p finite >= 0; negative salinity root or unbracketed maximum: `NoValue`; failed iteration: `NoConvergence`
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: m^3/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn specvol_anom_standard<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    value(specvol(sa, ct, p)? - specvol(T::from_f64(crate::constants::SSO), T::ZERO, p)?)
}

/// Dynamic enthalpy, `enthalpy - CP0 CT`, in J/kg.
///
/// # Usage
///
/// Inputs and units are those of [`rho`]. The reference pressure is zero dbar.
///
/// # Errors
///
/// The input, temperature convergence and finite-value errors of [`rho`].
///
/// # Examples
///
/// ```
/// let h = ricemath_teos10::ct_props::dynamic_enthalpy(35.0_f64, 10.0, 0.0).unwrap();
/// assert!(h.abs() < 1e-8);
/// ```
///
/// # See also
///
/// [`enthalpy`].
///
/// # Specification
/// Spec `spec/ct_props3.yaml` range note (the function group): sa finite >= 0; rho finite > 0; ct finite; p finite >= 0; negative salinity root or unbracketed maximum: `NoValue`; failed iteration: `NoConvergence`
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: temperature conversion and outer arithmetic use f32; delegated enthalpy/internal energy use f64 accumulation followed by one rounding to f32.
pub fn dynamic_enthalpy<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    value(enthalpy(sa, ct, p)? - T::from_f64(CP0) * ct)
}

/// Absolute Salinity from density, Conservative Temperature and pressure, in g/kg.
///
/// # Usage
///
/// `rho` is positive finite density in kg/m^3; `ct` and `p` have the units of [`rho`].
/// Newton iteration in f64 starts at Standard Ocean salinity with slope `rho beta`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonpositive or nonfinite density, nonfinite CT or
/// negative or nonfinite pressure, checked in argument order.
/// [`Error::NoValue`] for a negative salinity root or nonfinite result.
/// [`Error::NoConvergence`] if Newton or a temperature conversion fails to converge.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{rho, sa_from_rho};
/// let sa = sa_from_rho(rho(35.0_f64, 10.0, 1000.0).unwrap(), 10.0, 1000.0).unwrap();
/// assert!((sa - 35.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`rho`], [`beta`].
///
/// # Specification
/// Spec `spec/ct_props3.yaml` range note (the function group): sa finite >= 0; rho finite > 0; ct finite; p finite >= 0; negative salinity root or unbracketed maximum: `NoValue`; failed iteration: `NoConvergence`
/// Input units: `rho` kg/m^3; `ct` degrees C; `p` sea dbar. Result units: g/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: the root search and property evaluations use f64, then the result is rounded once to f32.
pub fn sa_from_rho<T: Float>(rho: T, ct: T, p: T) -> Result<T, Error> {
    check_positive("rho", rho)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    let (rho, ct, p) = (rho.to_f64(), ct.to_f64(), p.to_f64());
    let pure = self::rho(0.0, ct, p)?;
    let negative = || Error::NoValue {
        reason: "the salinity root is negative",
    };
    if rho < pure {
        return Err(negative());
    }
    if rho.to_bits() == pure.to_bits() {
        return Ok(T::ZERO);
    }
    let residual = |sa| {
        if sa < 0.0 {
            return Err(negative());
        }
        let density = self::rho(sa, ct, p)?;
        Ok((density - rho, density * beta(sa, ct, p)?))
    };
    let sso = crate::constants::SSO;
    let attempt = crate::solve::newton(residual, sso);
    // Near pure water, curvature can put the first Newton trial below zero.
    // Restart from the density secant estimate without evaluating negative salinity.
    let sa = match attempt {
        Err(Error::NoValue { .. }) => {
            let start = sso * (rho - pure) / (self::rho(sso, ct, p)? - pure);
            crate::solve::newton(residual, start)?
        }
        result => result?,
    };
    if sa < 0.0 {
        return Err(negative());
    }
    value(T::from_f64(sa))
}

/// Conservative Temperature of maximum density in the interval [-5, 10], in degrees C.
///
/// # Usage
///
/// `sa` is finite nonnegative salinity in g/kg and `p` is finite nonnegative sea
/// pressure in dbar. Bisects the zero of [`alpha`] in f64 for either input type.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `sa` then `p`.
/// [`Error::NoValue`] when the interval has no sign change or a value is nonfinite.
/// [`Error::NoConvergence`] if bisection or a temperature conversion fails.
///
/// # Examples
///
/// ```
/// let ct = ricemath_teos10::ct_props::ct_maxdensity(0.0_f64, 0.0).unwrap();
/// assert!(ct > 3.0 && ct < 5.0);
/// ```
///
/// # See also
///
/// [`rho`], [`alpha`].
///
/// # Specification
/// Spec `spec/ct_props3.yaml` range note (the function group): sa finite >= 0; rho finite > 0; ct finite; p finite >= 0; negative salinity root or unbracketed maximum: `NoValue`; failed iteration: `NoConvergence`
/// Input units: `sa` g/kg; `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: the root search and property evaluations use f64, then the result is rounded once to f32.
pub fn ct_maxdensity<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let (sa, p) = (sa.to_f64(), p.to_f64());
    let (mut lo, mut hi) = (-5.0, 10.0);
    let mut left = alpha(sa, lo, p)?;
    let right = alpha(sa, hi, p)?;
    if left == 0.0 {
        return value(T::from_f64(lo));
    }
    if right == 0.0 {
        return value(T::from_f64(hi));
    }
    if (left > 0.0) == (right > 0.0) {
        return Err(Error::NoValue {
            reason: "maximum density is not bracketed in [-5, 10]",
        });
    }
    for _ in 0..64 {
        let mid = lo + (hi - lo) * 0.5;
        let at_mid = alpha(sa, mid, p)?;
        if at_mid == 0.0 || mid.to_bits() == lo.to_bits() || mid.to_bits() == hi.to_bits() {
            return value(T::from_f64(mid));
        }
        if (at_mid > 0.0) == (left > 0.0) {
            lo = mid;
            left = at_mid;
        } else {
            hi = mid;
        }
    }
    Err(Error::NoConvergence {
        reason: "maximum density bisection did not converge",
    })
}
