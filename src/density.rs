//! Density, specific volume, expansion and compression coefficients and the sound speed of
//! seawater from the in-situ temperature.
//!
//! Row `DENSITY-T`. Spec: `spec/density.yaml`. Tests: `tests/density.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rho_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn specvol_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn alpha_wrt_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn beta_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn kappa_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn kappa_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! pub fn sound_speed_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = t`, `a3 = p`).
//!
//! Inputs: `crate::error::check_state(sa, t, p)` first (names `"sa"`, `"t"`, `"p"`);
//! `beta_const_t` then also `crate::error::check_positive("sa", sa)` (it uses an SA
//! derivative). Then the Gibbs derivatives from `crate::gibbs::gibbs_unchecked(ns, nt, np, sa,
//! t, p)` (per Pa for p) and exactly these forms; each result goes through
//! `crate::error::value`:
//!
//! ```text
//! rho_t          = 1 / g_p                                 kg/m^3
//! specvol_t      = g_p                                     m^3/kg
//! alpha_wrt_t    = g_tp / g_p                              1/K    (thermal expansion)
//! beta_const_t   = -g_sp / g_p                             kg/g   (haline contraction, const t)
//! kappa_t        = (g_tp * g_tp - g_tt * g_pp) / (g_p * g_tt)   1/Pa (isentropic compressibility)
//! kappa_const_t  = -g_pp / g_p                             1/Pa   (isothermal compressibility)
//! sound_speed_t  = g_p * sqrt(g_tt / (g_tp * g_tp - g_tt * g_pp))   m/s
//! ```
//!
//! The tolerances of the fixture rows (`k = 16`, scale = |o| + the sensitivity to the rounding of
//! each Gibbs term sum and of each input) are met by these forms with the term sums of
//! `gibbs_unchecked`.

use crate::error::{Error, check_positive, check_state, value};
use crate::float::Float;
use crate::gibbs::gibbs_unchecked;

/// Gives the density of seawater in kg/m^3, from the in-situ temperature. It equals `1 / g_p`.
///
/// # Usage
///
/// Use for density from in-situ temperature; use [`crate::rho`] for Conservative Temperature (CT).
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{rho_t, specvol_t};
/// let density = rho_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(density, 1.0 / specvol_t(35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`specvol_t`] is the inverse. Use [`rho`](crate::rho) when your temperature is
/// a Conservative Temperature. [`sigma0`](crate::sigma0) gives the density anomaly at the surface.
/// Background: [Density](https://en.wikipedia.org/wiki/Density).
///
/// # See also
///
/// - [`specvol_t`]: reciprocal density.
/// - [`crate::rho`]: density from Conservative Temperature.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: kg/m^3.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn rho_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    value(T::ONE / gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Gives the specific volume of seawater in m^3/kg, from the in-situ temperature. It equals `g_p`
/// (pressure derivatives are per Pa).
///
/// # Usage
///
/// Use for volume per unit mass from in-situ temperature; use [`crate::specvol`] for Conservative Temperature (CT).
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{specvol_t, gibbs};
/// let volume = specvol_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(volume, gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`rho_t`] is its inverse. [`specvol`](crate::specvol) takes Conservative
/// Temperature. Background: [Specific volume](https://en.wikipedia.org/wiki/Specific_volume).
///
/// # See also
///
/// - [`rho_t`]: reciprocal specific volume.
/// - [`crate::specvol`]: specific volume from Conservative Temperature.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: m^3/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn specvol_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    value(gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Gives the thermal expansion coefficient `g_tp / g_p` of seawater in 1/K, at constant salinity
/// and pressure. It tells how much the water expands when it warms.
///
/// # Usage
///
/// Use for expansion with respect to in-situ t; [`crate::alpha`] differentiates Conservative Temperature (CT).
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::alpha_wrt_t;
/// let expansion = alpha_wrt_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(expansion > 0.0);
/// ```
///
/// # How it fits
///
/// [`alpha`](crate::alpha) does the same for a change of Conservative Temperature.
/// [`beta_const_t`] is the matching response to salt. Background: [Thermal
/// expansion](https://en.wikipedia.org/wiki/Thermal_expansion).
///
/// # See also
///
/// - [`crate::alpha`]: expansion with respect to Conservative Temperature.
/// - [`beta_const_t`]: contraction with salinity at fixed in-situ temperature.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: 1/K.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn alpha_wrt_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    value(mixed / volume)
}

/// Gives the haline contraction coefficient `-g_sp / g_p` of seawater in kg/g, at constant
/// temperature and pressure. It tells how much the water shrinks when you add salt.
///
/// # Usage
///
/// Use for salinity contraction at fixed t; [`crate::beta`] holds Conservative Temperature (CT) fixed.
/// `sa` is Absolute Salinity in g/kg (finite, greater than 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
/// Pure water (`sa = 0`) is rejected because this uses a salinity derivative.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`), then for zero `sa`.
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::beta_const_t;
/// let contraction = beta_const_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(contraction > 0.0);
/// ```
///
/// # How it fits
///
/// [`beta`](crate::beta) holds Conservative Temperature fixed instead.
/// [`alpha_wrt_t`] is the matching response to heat. Background:
/// [Salinity](https://en.wikipedia.org/wiki/Salinity).
///
/// # See also
///
/// - [`crate::beta`]: contraction at fixed Conservative Temperature.
/// - [`alpha_wrt_t`]: expansion with temperature.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: kg/g.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn beta_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let saline = gibbs_unchecked(1, 0, 1, sa, t, p);
    value(-saline / volume)
}

/// Gives the isentropic compressibility `(g_tp * g_tp - g_tt * g_pp) / (g_p * g_tt)` of seawater in
/// 1/Pa. It tells how much the water shrinks when you squeeze it fast, with no heat exchange.
///
/// # Usage
///
/// Use for compression at fixed entropy; [`kappa_const_t`] holds temperature fixed.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{kappa_t, kappa_const_t};
/// let isentropic = kappa_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(isentropic > 0.0);
/// assert!(isentropic < kappa_const_t(35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`kappa_const_t`] holds the temperature fixed instead.
/// [`sound_speed_t`] uses this value together with the density. Background:
/// [Compressibility](https://en.wikipedia.org/wiki/Compressibility).
///
/// # See also
///
/// - [`kappa_const_t`]: isothermal compressibility.
/// - [`sound_speed_t`]: sound speed from the same Gibbs derivatives.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: 1/Pa.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn kappa_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value((mixed * mixed - thermal * pressure) / (volume * thermal))
}

/// Gives the isothermal compressibility `-g_pp / g_p` of seawater in 1/Pa. It tells how much the
/// water shrinks when you squeeze it slowly, at constant temperature.
///
/// # Usage
///
/// Use for compression at fixed temperature; [`kappa_t`] holds entropy fixed.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{kappa_const_t, gibbs};
/// let compressibility = kappa_const_t(35.0_f64, 10.0, 1000.0).unwrap();
/// let gp = gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap();
/// let gpp = gibbs(0, 0, 2, 35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(compressibility, -gpp / gp);
/// ```
///
/// # How it fits
///
/// [`kappa_t`] holds the entropy fixed instead. [`specvol_t`] is
/// the volume whose pressure derivative sets the compression. Background:
/// [Compressibility](https://en.wikipedia.org/wiki/Compressibility).
///
/// # See also
///
/// - [`kappa_t`]: isentropic compressibility.
/// - [`specvol_t`]: specific volume whose pressure derivative sets compression.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: 1/Pa.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn kappa_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value(-pressure / volume)
}

/// Gives the speed of sound in seawater in m/s, from the in-situ temperature. Use it for sonar and
/// acoustic work.
///
/// # Usage
///
/// Use for sound speed from in-situ t; use [`crate::sound_speed`] for Conservative Temperature (CT).
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures cover SA 0 to 42, t -5 to 40, p 0 to 10000; surface extensions
/// include (SA, t) = (120, 25) and (50, 70). These are coverage, not input limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, negative `sa`, or negative `p`,
/// checked in argument order (`sa`, `t`, `p`).
/// [`Error::NoValue`] if the computed result is not finite.
/// This includes a negative square-root argument.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::sound_speed_t;
/// let speed = sound_speed_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!(speed > 0.0);
/// ```
///
/// # How it fits
///
/// [`kappa_t`] and [`rho_t`] give the same value through the formula
/// above. [`sound_speed`](crate::sound_speed) takes Conservative Temperature. Background: [Speed of
/// sound](https://en.wikipedia.org/wiki/Speed_of_sound).
///
/// # See also
///
/// - [`crate::sound_speed`]: sound speed from Conservative Temperature.
/// - [`kappa_t`]: isentropic compressibility.
///
/// # Specification
/// Spec `spec/density.yaml` range note (the function group): sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; `beta_const_t`: sa > 0
/// Input units: `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: m/s.
/// Citations: IAPWS-08 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
pub fn sound_speed_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value(volume * (thermal / (mixed * mixed - thermal * pressure)).sqrt())
}
