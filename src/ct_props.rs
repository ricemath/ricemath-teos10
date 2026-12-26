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
use crate::constants::{CP0, DBAR_TO_PA, P0, T0};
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#rho` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#specvol` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#alpha` (kind: derived).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#beta` (kind: derived).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sound_speed` (kind: derived).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sigma0` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sigma1` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sigma2` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sigma3` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sigma4` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#enthalpy` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#internal_energy` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#kappa` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#alpha_on_beta` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#specvol_anom_standard` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#dynamic_enthalpy` (kind: definition).
///
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#sa_from_rho` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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
///
/// # References
///
/// Method: `docs/methods/ct_props.md#ct_maxdensity` (kind: algorithm).
///
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
/// Status: the sources are not complete yet (no read source; an iteration or composition whose method was not derived from a read source).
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

// ---- Uncertain forms (part 4): exact derivatives by a private value-with-derivatives type. ----

use crate::conservative::{pt_from_ct_derivs, t_from_ct_gradient};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, propagate_call, u_call};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A value with its three partial derivatives with respect to the base variables of a call.
#[derive(Clone, Copy)]
pub(crate) struct D {
    pub(crate) v: f64,
    pub(crate) d: [f64; 3],
}

impl D {
    /// A constant.
    pub(crate) fn k(v: f64) -> Self {
        Self { v, d: [0.0; 3] }
    }

    /// The square root.
    pub(crate) fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        Self {
            v: r,
            d: self.d.map(|x| x / (2.0 * r)),
        }
    }
}

/// Element-wise `(c[0] * a + c[1] * b) / c[2]` of two derivative triples.
fn lin(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for ((o, x), y) in out.iter_mut().zip(a).zip(b) {
        *o = (c[0] * x + c[1] * y) / c[2];
    }
    out
}

impl Add for D {
    type Output = D;
    fn add(self, o: D) -> D {
        D {
            v: self.v + o.v,
            d: lin(self.d, o.d, [1.0, 1.0, 1.0]),
        }
    }
}

impl Sub for D {
    type Output = D;
    fn sub(self, o: D) -> D {
        D {
            v: self.v - o.v,
            d: lin(self.d, o.d, [1.0, -1.0, 1.0]),
        }
    }
}

impl Mul for D {
    type Output = D;
    fn mul(self, o: D) -> D {
        D {
            v: self.v * o.v,
            d: lin(self.d, o.d, [o.v, self.v, 1.0]),
        }
    }
}

impl Div for D {
    type Output = D;
    fn div(self, o: D) -> D {
        D {
            v: self.v / o.v,
            d: lin(self.d, o.d, [o.v, -self.v, o.v * o.v]),
        }
    }
}

impl Neg for D {
    type Output = D;
    fn neg(self) -> D {
        D {
            v: -self.v,
            d: self.d.map(|x| -x),
        }
    }
}

/// The state of a call: `sa`, `t`, `p` and the derivative of `t` and of the potential
/// temperature `pt` with respect to the three base variables.
pub(crate) struct St {
    pub(crate) sa: f64,
    pub(crate) t: D,
    pub(crate) p: f64,
    pub(crate) pt: D,
    pub(crate) need_sa: bool,
}

impl St {
    /// The Gibbs derivative `(ns, nt, np)` at `(sa, t, p)` with its partial derivatives (the
    /// pressure derivative is per dbar). The `sa` partial is left 0 when it is not needed.
    pub(crate) fn g(&self, ns: u32, nt: u32, np: u32) -> D {
        let (sa, t, p) = (self.sa, self.t.v, self.p);
        let v = gibbs_unchecked(ns, nt, np, sa, t, p);
        let ds = if self.need_sa {
            gibbs_unchecked(ns + 1, nt, np, sa, t, p)
        } else {
            0.0
        };
        let dt = gibbs_unchecked(ns, nt + 1, np, sa, t, p);
        let dp = DBAR_TO_PA * gibbs_unchecked(ns, nt, np + 1, sa, t, p);
        D {
            v,
            d: [
                ds + dt * self.t.d[0],
                dt * self.t.d[1],
                dp + dt * self.t.d[2],
            ],
        }
    }

    /// `g_s(sa, pt, 0)` with its partial derivatives.
    pub(crate) fn g_surface_s(&self) -> D {
        let (sa, x) = (self.sa, self.pt.v);
        let ds = if self.need_sa {
            gibbs_unchecked(2, 0, 0, sa, x, 0.0)
        } else {
            0.0
        };
        let dx = gibbs_unchecked(1, 1, 0, sa, x, 0.0);
        D {
            v: gibbs_unchecked(1, 0, 0, sa, x, 0.0),
            d: [ds + dx * self.pt.d[0], dx * self.pt.d[1], dx * self.pt.d[2]],
        }
    }

    /// `T0 + pt` with its partial derivatives.
    pub(crate) fn big_pt(&self) -> D {
        D {
            v: T0 + self.pt.v,
            d: self.pt.d,
        }
    }
}

/// The state of a property of `(sa, ct, p)`; the base variables are `sa`, `ct`, `p`.
pub(crate) fn state_ct(v: [f64; 3], need: [bool; 3]) -> Result<St, UncertainError> {
    let [sa, ct, p] = v;
    let tg = t_from_ct_gradient(v, need)?;
    let (pt, pg) = pt_from_ct_derivs(sa, ct, need[0])?;
    let t = pt_from_t::<f64>(sa, pt, 0.0, p)?;
    Ok(St {
        sa,
        t: D { v: t, d: tg },
        p,
        pt: D {
            v: pt,
            d: [pg[0], pg[1], 0.0],
        },
        need_sa: need[0],
    })
}

/// The state of a property of `(sa, t, p)` (in-situ temperature); the base variables are `sa`,
/// `t`, `p`. The slope with respect to `sa` is infinite at `sa = 0`, so `sa` must be above 0
/// when it has a `std_dev`.
pub(crate) fn state_t(v: [f64; 3], need: [bool; 3]) -> Result<St, UncertainError> {
    let [sa, t, p] = v;
    if need[0] {
        require_sa_slope(sa)?;
    }
    Ok(St {
        sa,
        t: D {
            v: t,
            d: [0.0, 1.0, 0.0],
        },
        p,
        pt: D::k(0.0),
        need_sa: need[0],
    })
}

/// The salinity `sa` as a base variable with its partial derivatives.
pub(crate) fn sa_d(s: &St) -> D {
    D {
        v: s.sa,
        d: [1.0, 0.0, 0.0],
    }
}

/// `T0 + t` with its partial derivatives.
pub(crate) fn big_t_d(s: &St) -> D {
    D {
        v: T0 + s.t.v,
        d: s.t.d,
    }
}

/// `P0 + DBAR_TO_PA * p` (absolute pressure in Pa) with its partial derivatives.
pub(crate) fn abs_pa_d(s: &St) -> D {
    D {
        v: P0 + DBAR_TO_PA * s.p,
        d: [0.0, 0.0, DBAR_TO_PA],
    }
}

pub(crate) fn rho_t_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    Ok((D::k(1.0) / state_t(v, need)?.g(0, 0, 1)).d)
}

pub(crate) fn specvol_t_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    Ok(state_t(v, need)?.g(0, 0, 1).d)
}

pub(crate) fn alpha_wrt_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((s.g(0, 1, 1) / s.g(0, 0, 1)).d)
}

pub(crate) fn beta_const_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((-s.g(1, 0, 1) / s.g(0, 0, 1)).d)
}

pub(crate) fn kappa_t_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    let (thermal, mixed) = (s.g(0, 2, 0), s.g(0, 1, 1));
    Ok(((mixed * mixed - thermal * s.g(0, 0, 2)) / (s.g(0, 0, 1) * thermal)).d)
}

pub(crate) fn kappa_const_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((-s.g(0, 0, 2) / s.g(0, 0, 1)).d)
}

pub(crate) fn sound_speed_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    let (thermal, mixed) = (s.g(0, 2, 0), s.g(0, 1, 1));
    Ok((s.g(0, 0, 1) * (thermal / (mixed * mixed - thermal * s.g(0, 0, 2))).sqrt()).d)
}

pub(crate) fn entropy_t_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    Ok((-state_t(v, need)?.g(0, 1, 0)).d)
}

pub(crate) fn enthalpy_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((s.g(0, 0, 0) - big_t_d(&s) * s.g(0, 1, 0)).d)
}

pub(crate) fn internal_energy_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((s.g(0, 0, 0) - big_t_d(&s) * s.g(0, 1, 0) - abs_pa_d(&s) * s.g(0, 0, 1)).d)
}

pub(crate) fn cp_t_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((-big_t_d(&s) * s.g(0, 2, 0)).d)
}

/// `(g - sa g_s) / 1000` of the water chemical potential, in J/g.
pub(crate) fn chem_potential_water_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    if s.sa == 0.0 {
        // As the plain call: the water potential is `g` at `sa = 0` (`sa` is exact here).
        return Ok((s.g(0, 0, 0) / D::k(1000.0)).d);
    }
    Ok(((s.g(0, 0, 0) - sa_d(&s) * s.g(1, 0, 0)) / D::k(1000.0)).d)
}

pub(crate) fn chem_potential_relative_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    Ok(state_t(v, need)?.g(1, 0, 0).d)
}

pub(crate) fn dilution_coefficient_t_gradient(
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let s = state_t(v, need)?;
    Ok((sa_d(&s) * s.g(2, 0, 0)).d)
}

fn rho_d(s: &St) -> D {
    D::k(1.0) / s.g(0, 0, 1)
}

fn rho_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    Ok(rho_d(&state_ct(v, need)?).d)
}

fn specvol_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    Ok(state_ct(v, need)?.g(0, 0, 1).d)
}

fn alpha_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let s = state_ct(v, need)?;
    let top = -s.g(0, 1, 1) * D::k(CP0);
    Ok((top / (s.g(0, 0, 1) * s.big_pt() * s.g(0, 2, 0))).d)
}

fn beta_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let s = state_ct(v, need)?;
    let dt_dsa = (s.g_surface_s() / s.big_pt() - s.g(1, 1, 0)) / s.g(0, 2, 0);
    Ok((-(s.g(1, 0, 1) + s.g(0, 1, 1) * dt_dsa) / s.g(0, 0, 1)).d)
}

fn sound_speed_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let s = state_ct(v, need)?;
    let (thermal, mixed) = (s.g(0, 2, 0), s.g(0, 1, 1));
    Ok((s.g(0, 0, 1) * (thermal / (mixed * mixed - thermal * s.g(0, 0, 2))).sqrt()).d)
}

/// The gradient `[sa, ct]` of the density anomaly at the fixed reference pressure `p_ref`.
fn sigma_gradient(v: [f64; 2], need: [bool; 2], p_ref: f64) -> Result<[f64; 2], UncertainError> {
    let g = rho_gradient([v[0], v[1], p_ref], [need[0], need[1], false])?;
    Ok([g[0], g[1]])
}

pub(crate) fn enthalpy_d(s: &St) -> D {
    s.g(0, 0, 0) - (D::k(T0) + s.t) * s.g(0, 1, 0)
}

pub(crate) fn enthalpy_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    Ok(enthalpy_d(&state_ct(v, need)?).d)
}

fn internal_energy_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let s = state_ct(v, need)?;
    let pa = D {
        v: P0 + DBAR_TO_PA * s.p,
        d: [0.0, 0.0, DBAR_TO_PA],
    };
    Ok((enthalpy_d(&s) - pa * s.g(0, 0, 1)).d)
}

/// Gives [`rho`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`rho`]. The density is in kg/m^3.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rho`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{rho, rho_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = rho_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), rho(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`rho_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`rho`]: the plain call.
///
/// # References
///
/// Same method and sources as `rho` (a u form).
pub fn rho_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = rho(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        rho_gradient,
    )
}

/// Gives [`rho`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::rho_propagate;
/// let r = rho_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`rho_u`]: one measured number for each input.
/// - [`rho`]: the plain call.
///
/// # References
///
/// Same method and sources as `rho` (a propagate form).
pub fn rho_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = rho(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        rho_gradient,
    )
}

/// Gives [`specvol`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`specvol`]. The specific volume is in m^3/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`specvol`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{specvol, specvol_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = specvol_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), specvol(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`specvol_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`specvol`]: the plain call.
///
/// # References
///
/// Same method and sources as `specvol` (a u form).
pub fn specvol_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = specvol(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        specvol_gradient,
    )
}

/// Gives [`specvol`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::specvol_propagate;
/// let r = specvol_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`specvol_u`]: one measured number for each input.
/// - [`specvol`]: the plain call.
///
/// # References
///
/// Same method and sources as `specvol` (a propagate form).
pub fn specvol_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = specvol(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        specvol_gradient,
    )
}

/// Gives [`alpha`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`alpha`]. The result is in 1/K.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`alpha`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{alpha, alpha_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = alpha_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), alpha(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`alpha_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`alpha`]: the plain call.
///
/// # References
///
/// Same method and sources as `alpha` (a u form).
pub fn alpha_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = alpha(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        alpha_gradient,
    )
}

/// Gives [`alpha`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::alpha_propagate;
/// let r = alpha_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`alpha_u`]: one measured number for each input.
/// - [`alpha`]: the plain call.
///
/// # References
///
/// Same method and sources as `alpha` (a propagate form).
pub fn alpha_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = alpha(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        alpha_gradient,
    )
}

/// Gives [`beta`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`beta`]. The result is in kg/g; `sa` must be above 0.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`beta`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{beta, beta_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = beta_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), beta(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`beta_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`beta`]: the plain call.
///
/// # References
///
/// Same method and sources as `beta` (a u form).
pub fn beta_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = beta(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        beta_gradient,
    )
}

/// Gives [`beta`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::beta_propagate;
/// let r = beta_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`beta_u`]: one measured number for each input.
/// - [`beta`]: the plain call.
///
/// # References
///
/// Same method and sources as `beta` (a propagate form).
pub fn beta_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = beta(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        beta_gradient,
    )
}

/// Gives [`sound_speed`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sound_speed`]. The result is in m/s.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sound_speed`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sound_speed, sound_speed_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sound_speed_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sound_speed(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sound_speed_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sound_speed`]: the plain call.
///
/// # References
///
/// Same method and sources as `sound_speed` (a u form).
pub fn sound_speed_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sound_speed(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        sound_speed_gradient,
    )
}

/// Gives [`sound_speed`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::sound_speed_propagate;
/// let r = sound_speed_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sound_speed_u`]: one measured number for each input.
/// - [`sound_speed`]: the plain call.
///
/// # References
///
/// Same method and sources as `sound_speed` (a propagate form).
pub fn sound_speed_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = sound_speed(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        sound_speed_gradient,
    )
}

/// Gives [`enthalpy`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`enthalpy`]. The result is in J/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`enthalpy`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{enthalpy, enthalpy_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = enthalpy_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), enthalpy(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`enthalpy_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`enthalpy`]: the plain call.
///
/// # References
///
/// Same method and sources as `enthalpy` (a u form).
pub fn enthalpy_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = enthalpy(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        enthalpy_gradient,
    )
}

/// Gives [`enthalpy`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::enthalpy_propagate;
/// let r = enthalpy_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`enthalpy_u`]: one measured number for each input.
/// - [`enthalpy`]: the plain call.
///
/// # References
///
/// Same method and sources as `enthalpy` (a propagate form).
pub fn enthalpy_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = enthalpy(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        enthalpy_gradient,
    )
}

/// Gives [`internal_energy`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`internal_energy`]. The result is in J/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`internal_energy`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{internal_energy, internal_energy_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = internal_energy_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), internal_energy(35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`internal_energy_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`internal_energy`]: the plain call.
///
/// # References
///
/// Same method and sources as `internal_energy` (a u form).
pub fn internal_energy_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = internal_energy(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        internal_energy_gradient,
    )
}

/// Gives [`internal_energy`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::internal_energy_propagate;
/// let r = internal_energy_propagate([35.0_f64, 10.0, 1000.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`internal_energy_u`]: one measured number for each input.
/// - [`internal_energy`]: the plain call.
///
/// # References
///
/// Same method and sources as `internal_energy` (a propagate form).
pub fn internal_energy_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = internal_energy(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        internal_energy_gradient,
    )
}

/// Gives [`sigma0`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sigma0`]. The result is in kg/m^3 at the reference pressure 0 dbar.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sigma0`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sigma0, sigma0_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sigma0_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sigma0(35.0_f64, 10.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sigma0_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sigma0`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma0` (a u form).
pub fn sigma0_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sigma0(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 0.0),
    )
}

/// Gives [`sigma0`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::sigma0_propagate;
/// let r = sigma0_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sigma0_u`]: one measured number for each input.
/// - [`sigma0`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma0` (a propagate form).
pub fn sigma0_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = sigma0(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 0.0),
    )
}

/// Gives [`sigma1`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sigma1`]. The result is in kg/m^3 at the reference pressure 1000 dbar.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sigma1`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sigma1, sigma1_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sigma1_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sigma1(35.0_f64, 10.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sigma1_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sigma1`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma1` (a u form).
pub fn sigma1_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sigma1(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 1000.0),
    )
}

/// Gives [`sigma1`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::sigma1_propagate;
/// let r = sigma1_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sigma1_u`]: one measured number for each input.
/// - [`sigma1`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma1` (a propagate form).
pub fn sigma1_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = sigma1(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 1000.0),
    )
}

/// Gives [`sigma2`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sigma2`]. The result is in kg/m^3 at the reference pressure 2000 dbar.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sigma2`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sigma2, sigma2_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sigma2_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sigma2(35.0_f64, 10.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sigma2_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sigma2`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma2` (a u form).
pub fn sigma2_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sigma2(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 2000.0),
    )
}

/// Gives [`sigma2`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::sigma2_propagate;
/// let r = sigma2_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sigma2_u`]: one measured number for each input.
/// - [`sigma2`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma2` (a propagate form).
pub fn sigma2_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = sigma2(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 2000.0),
    )
}

/// Gives [`sigma3`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sigma3`]. The result is in kg/m^3 at the reference pressure 3000 dbar.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sigma3`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sigma3, sigma3_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sigma3_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sigma3(35.0_f64, 10.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sigma3_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sigma3`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma3` (a u form).
pub fn sigma3_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sigma3(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 3000.0),
    )
}

/// Gives [`sigma3`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::sigma3_propagate;
/// let r = sigma3_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sigma3_u`]: one measured number for each input.
/// - [`sigma3`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma3` (a propagate form).
pub fn sigma3_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = sigma3(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 3000.0),
    )
}

/// Gives [`sigma4`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an
/// error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sigma4`]. The result is in kg/m^3 at the reference pressure 4000 dbar.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sigma4`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sigma4, sigma4_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sigma4_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sigma4(35.0_f64, 10.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sigma4_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sigma4`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma4` (a u form).
pub fn sigma4_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sigma4(sa.value(), ct.value())?;
    u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 4000.0),
    )
}

/// Gives [`sigma4`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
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
/// use ricemath_teos10::ct_props::sigma4_propagate;
/// let r = sigma4_propagate([35.0_f64, 10.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sigma4_u`]: one measured number for each input.
/// - [`sigma4`]: the plain call.
///
/// # References
///
/// Same method and sources as `sigma4` (a propagate form).
pub fn sigma4_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = sigma4(sa, ct)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        |v, need| sigma_gradient(v, need, 4000.0),
    )
}

// ---- Uncertain forms (part 5): gradients of the derived properties. ----

use crate::uncertain::require_sa_slope;

fn alpha_d(s: &St) -> D {
    let top = -s.g(0, 1, 1) * D::k(CP0);
    top / (s.g(0, 0, 1) * s.big_pt() * s.g(0, 2, 0))
}

fn beta_d(s: &St) -> D {
    let dt_dsa = (s.g_surface_s() / s.big_pt() - s.g(1, 1, 0)) / s.g(0, 2, 0);
    -(s.g(1, 0, 1) + s.g(0, 1, 1) * dt_dsa) / s.g(0, 0, 1)
}

/// The slope with respect to `sa` is infinite at `sa = 0`.
fn need_sa_slope(v: [f64; 3], need: [bool; 3]) -> Result<(), UncertainError> {
    if need[0] {
        require_sa_slope(v[0])?;
    }
    Ok(())
}

fn kappa_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    need_sa_slope(v, need)?;
    let s = state_ct(v, need)?;
    let (volume, thermal) = (s.g(0, 0, 1), s.g(0, 2, 0));
    let (mixed, pressure) = (s.g(0, 1, 1), s.g(0, 0, 2));
    Ok(((mixed * mixed - thermal * pressure) / (volume * thermal)).d)
}

fn alpha_on_beta_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    need_sa_slope(v, need)?;
    let s = state_ct(v, need)?;
    Ok((alpha_d(&s) / beta_d(&s)).d)
}

fn specvol_anom_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let mut g = specvol_gradient(v, need)?;
    let sso = crate::constants::SSO;
    let fixed = specvol_gradient([sso, 0.0, v[2]], [false, false, true])?;
    g[2] -= fixed[2];
    Ok(g)
}

fn dynamic_enthalpy_gradient(v: [f64; 3], need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let mut g = enthalpy_gradient(v, need)?;
    g[1] -= CP0;
    Ok(g)
}

/// The implicit derivative of the root `sa` of `rho(sa, ct, p) = rho0`, for `[rho0, ct, p]`.
fn sa_from_rho_gradient(v: [f64; 3], _need: [bool; 3]) -> Result<[f64; 3], UncertainError> {
    let [r0, ct, p] = v;
    let sa = sa_from_rho::<f64>(r0, ct, p)?;
    if sa == 0.0 {
        return Ok([0.0; 3]);
    }
    let g = rho_gradient([sa, ct, p], [true; 3])?;
    Ok([1.0 / g[0], -g[1] / g[0], -g[2] / g[0]])
}

/// The implicit derivative of the root `ct` of `alpha(sa, ct, p) = 0`, for `[sa, p]`.
fn ct_maxdensity_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, p] = v;
    if need[0] {
        require_sa_slope(sa)?;
    }
    let ct = ct_maxdensity::<f64>(sa, p)?;
    let g = alpha_gradient([sa, ct, p], [need[0], true, true])?;
    Ok([-g[0] / g[1], -g[2] / g[1]])
}

/// Gives [`kappa`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`kappa`]. The result is in 1/Pa.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`kappa`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{kappa, kappa_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = kappa_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), kappa(35.0_f64, 10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`kappa_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`kappa`]: the plain call.
///
/// # References
///
/// Same method and sources as `kappa` (a u form).
pub fn kappa_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = kappa(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        kappa_gradient,
    )
}

/// Gives [`kappa`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::ct_props::kappa_propagate;
/// let r = kappa_propagate([35.0_f64, 10.0_f64, 1000.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`kappa_u`]: one measured number for each input.
/// - [`kappa`]: the plain call.
///
/// # References
///
/// Same method and sources as `kappa` (a propagate form).
pub fn kappa_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = kappa(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        kappa_gradient,
    )
}

/// Gives [`alpha_on_beta`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`alpha_on_beta`]. The result is in g/kg per K.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`alpha_on_beta`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{alpha_on_beta, alpha_on_beta_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = alpha_on_beta_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), alpha_on_beta(35.0_f64, 10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`alpha_on_beta_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`alpha_on_beta`]: the plain call.
///
/// # References
///
/// Same method and sources as `alpha_on_beta` (a u form).
pub fn alpha_on_beta_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = alpha_on_beta(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        alpha_on_beta_gradient,
    )
}

/// Gives [`alpha_on_beta`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::ct_props::alpha_on_beta_propagate;
/// let r = alpha_on_beta_propagate([35.0_f64, 10.0_f64, 1000.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`alpha_on_beta_u`]: one measured number for each input.
/// - [`alpha_on_beta`]: the plain call.
///
/// # References
///
/// Same method and sources as `alpha_on_beta` (a propagate form).
pub fn alpha_on_beta_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = alpha_on_beta(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        alpha_on_beta_gradient,
    )
}

/// Gives [`specvol_anom_standard`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`specvol_anom_standard`]. The result is in m^3/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`specvol_anom_standard`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{specvol_anom_standard, specvol_anom_standard_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = specvol_anom_standard_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), specvol_anom_standard(35.0_f64, 10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`specvol_anom_standard_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`specvol_anom_standard`]: the plain call.
///
/// # References
///
/// Same method and sources as `specvol_anom_standard` (a u form).
pub fn specvol_anom_standard_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = specvol_anom_standard(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        specvol_anom_gradient,
    )
}

/// Gives [`specvol_anom_standard`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::ct_props::specvol_anom_standard_propagate;
/// let r = specvol_anom_standard_propagate([35.0_f64, 10.0_f64, 1000.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`specvol_anom_standard_u`]: one measured number for each input.
/// - [`specvol_anom_standard`]: the plain call.
///
/// # References
///
/// Same method and sources as `specvol_anom_standard` (a propagate form).
pub fn specvol_anom_standard_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = specvol_anom_standard(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        specvol_anom_gradient,
    )
}

/// Gives [`dynamic_enthalpy`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the slope with respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`dynamic_enthalpy`]. The result is in J/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`dynamic_enthalpy`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{dynamic_enthalpy, dynamic_enthalpy_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = dynamic_enthalpy_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), dynamic_enthalpy(35.0_f64, 10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dynamic_enthalpy_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`dynamic_enthalpy`]: the plain call.
///
/// # References
///
/// Same method and sources as `dynamic_enthalpy` (a u form).
pub fn dynamic_enthalpy_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = dynamic_enthalpy(sa.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["sa", "ct", "p"],
        dynamic_enthalpy_gradient,
    )
}

/// Gives [`dynamic_enthalpy`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::ct_props::dynamic_enthalpy_propagate;
/// let r = dynamic_enthalpy_propagate([35.0_f64, 10.0_f64, 1000.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`dynamic_enthalpy_u`]: one measured number for each input.
/// - [`dynamic_enthalpy`]: the plain call.
///
/// # References
///
/// Same method and sources as `dynamic_enthalpy` (a propagate form).
pub fn dynamic_enthalpy_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [sa, ct, p] = value;
    let plain = dynamic_enthalpy(sa, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["sa", "ct", "p"],
        dynamic_enthalpy_gradient,
    )
}

/// Gives [`sa_from_rho`] with a standard deviation, from one [`Measured`] for each of `rho`, `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. The slope is the implicit derivative of the density equation; at the root `sa = 0` it is 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sa_from_rho`]. The result is in g/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sa_from_rho`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{sa_from_rho, sa_from_rho_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sa_from_rho_u(Measured::new(1027.0_f64, 0.01).unwrap(), Measured::exact(10.0_f64), Measured::exact(0.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), sa_from_rho(1027.0_f64, 10.0_f64, 0.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sa_from_rho_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sa_from_rho`]: the plain call.
///
/// # References
///
/// Same method and sources as `sa_from_rho` (a u form).
/// Status: the sources are not complete yet (same as sa_from_rho, which is incomplete).
pub fn sa_from_rho_u<T: Float>(
    rho: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sa_from_rho(rho.value(), ct.value(), p.value())?;
    u_call(
        plain,
        [rho.value(), ct.value(), p.value()],
        [rho.std_dev(), ct.std_dev(), p.std_dev()],
        [true, false, true],
        ["rho", "ct", "p"],
        sa_from_rho_gradient,
    )
}

/// Gives [`sa_from_rho`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::ct_props::sa_from_rho_propagate;
/// let r = sa_from_rho_propagate([1027.0_f64, 10.0_f64, 0.0_f64], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sa_from_rho_u`]: one measured number for each input.
/// - [`sa_from_rho`]: the plain call.
///
/// # References
///
/// Same method and sources as `sa_from_rho` (a propagate form).
/// Status: the sources are not complete yet (same as sa_from_rho, which is incomplete).
pub fn sa_from_rho_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [rho, ct, p] = value;
    let plain = sa_from_rho(rho, ct, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true],
        ["rho", "ct", "p"],
        sa_from_rho_gradient,
    )
}

/// Gives [`ct_maxdensity`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. The slope is the implicit derivative of `alpha = 0`. At `sa = 0` the slope with respect to `sa` is infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_maxdensity`]. The result is in degrees C.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_maxdensity`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ct_props::{ct_maxdensity, ct_maxdensity_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_maxdensity_u(Measured::new(10.0_f64, 0.01).unwrap(), Measured::exact(0.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), ct_maxdensity(10.0_f64, 0.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_maxdensity_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_maxdensity`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_maxdensity` (a u form).
/// Status: the sources are not complete yet (same as ct_maxdensity, which is incomplete).
pub fn ct_maxdensity_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_maxdensity(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        ct_maxdensity_gradient,
    )
}

/// Gives [`ct_maxdensity`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::ct_props::ct_maxdensity_propagate;
/// let r = ct_maxdensity_propagate([10.0_f64, 0.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_maxdensity_u`]: one measured number for each input.
/// - [`ct_maxdensity`]: the plain call.
///
/// # References
///
/// Same method and sources as `ct_maxdensity` (a propagate form).
/// Status: the sources are not complete yet (same as ct_maxdensity, which is incomplete).
pub fn ct_maxdensity_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = ct_maxdensity(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        ct_maxdensity_gradient,
    )
}

/// The density, `alpha` and `beta` at `(sa, ct, p)` with their partial derivatives.
pub(crate) fn rho_alpha_beta_d(v: [f64; 3]) -> Result<[D; 3], UncertainError> {
    let s = state_ct(v, [true; 3])?;
    Ok([rho_d(&s), alpha_d(&s), beta_d(&s)])
}
