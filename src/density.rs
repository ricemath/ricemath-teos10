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

/// In-situ density `1 / g_p`, in kg/m^3.
///
/// Inputs: Absolute Salinity `sa` in g/kg (finite, at least 0), in-situ temperature
/// `t` in degrees C, ITS-90 (finite), sea pressure `p` in dbar (finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for a
/// nonfinite result. The polynomial is evaluated outside the TEOS-10 accuracy range.
///
/// # Example
///
/// ```
/// let rho = ricemath_teos10::density::rho_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((rho - 1031.0).abs() < 1.0); // kg/m^3
/// ```
pub fn rho_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    value(T::ONE / gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Specific volume `g_p`, in m^3/kg (pressure derivatives are per Pa).
///
/// Inputs: `sa` in g/kg (finite, at least 0), `t` in degrees C, ITS-90 (finite),
/// and `p` in dbar (finite, at least 0). The polynomial is evaluated for every such state.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
///
/// ```
/// let v = ricemath_teos10::density::specvol_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((v - 9.7e-4).abs() < 1e-6); // m^3/kg
/// ```
pub fn specvol_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    value(gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Thermal expansion coefficient `g_tp / g_p`, in 1/K, at constant salinity and pressure.
///
/// Inputs: `sa` in g/kg (finite, at least 0), `t` in degrees C, ITS-90 (finite),
/// and `p` in dbar (finite, at least 0). The polynomial is evaluated for every such state.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
///
/// ```
/// let alpha = ricemath_teos10::density::alpha_wrt_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((alpha - 1.9e-4).abs() < 1e-5); // 1/K
/// ```
pub fn alpha_wrt_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    value(mixed / volume)
}

/// Haline contraction coefficient `-g_sp / g_p`, in kg/g, at constant temperature and pressure.
///
/// Inputs: `sa` in g/kg (finite, greater than 0 for the salinity derivative), `t` in
/// degrees C, ITS-90 (finite), and `p` in dbar (finite, at least 0).
/// The polynomial is evaluated for every such state.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid state input, then `"sa"` if zero;
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// ```
/// let beta = ricemath_teos10::density::beta_const_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((beta - 7.5e-4).abs() < 1e-5); // kg/g
/// ```
pub fn beta_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    check_positive("sa", sa)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let saline = gibbs_unchecked(1, 0, 1, sa, t, p);
    value(-saline / volume)
}

/// Isentropic compressibility `(g_tp * g_tp - g_tt * g_pp) / (g_p * g_tt)`, in 1/Pa.
///
/// Inputs: `sa` in g/kg (finite, at least 0), `t` in degrees C, ITS-90 (finite),
/// and `p` in dbar (finite, at least 0). The polynomial is evaluated for every such state.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
///
/// ```
/// let kappa = ricemath_teos10::density::kappa_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((kappa - 4.3e-10).abs() < 1e-11); // 1/Pa
/// ```
pub fn kappa_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value((mixed * mixed - thermal * pressure) / (volume * thermal))
}

/// Isothermal compressibility `-g_pp / g_p`, in 1/Pa.
///
/// Inputs: `sa` in g/kg (finite, at least 0), `t` in degrees C, ITS-90 (finite),
/// and `p` in dbar (finite, at least 0). The polynomial is evaluated for every such state.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for a
/// nonfinite result.
///
/// # Example
///
/// ```
/// let kappa = ricemath_teos10::density::kappa_const_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((kappa - 4.3e-10).abs() < 1e-11); // 1/Pa
/// ```
pub fn kappa_const_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value(-pressure / volume)
}

/// Sound speed `g_p * sqrt(g_tt / (g_tp * g_tp - g_tt * g_pp))`, in m/s.
///
/// Inputs: `sa` in g/kg (finite, at least 0), `t` in degrees C, ITS-90 (finite),
/// and `p` in dbar (finite, at least 0). The polynomial is evaluated for every such state.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input; [`Error::NoValue`] for a
/// nonfinite result, including a negative square-root argument.
///
/// # Example
///
/// ```
/// let c = ricemath_teos10::density::sound_speed_t(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((c - 1506.0).abs() < 1.0); // m/s
/// ```
pub fn sound_speed_t<T: Float>(sa: T, t: T, p: T) -> Result<T, Error> {
    check_state(sa, t, p)?;
    let volume = gibbs_unchecked(0, 0, 1, sa, t, p);
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let mixed = gibbs_unchecked(0, 1, 1, sa, t, p);
    let pressure = gibbs_unchecked(0, 0, 2, sa, t, p);
    value(volume * (thermal / (mixed * mixed - thermal * pressure)).sqrt())
}
