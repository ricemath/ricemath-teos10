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

/// In-situ density `1 / g_p` from `(sa, ct, p)`, in kg/m^3.
///
/// `t` is the in-situ temperature `pt_from_t(sa, pt_from_ct(sa, ct), 0, p)`.
/// `sa` is Absolute Salinity (g/kg, finite, at least 0), `ct` is Conservative
/// Temperature (degrees C, finite) and `p` is sea pressure (dbar, finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (`"sa"`, `"ct"` or `"p"`).
/// Errors from the temperature inverses pass through, including [`Error::NoConvergence`].
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// let rho = ricemath_teos10::ct_props::rho(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((rho - 1031.0).abs() < 3.0); // kg/m^3
/// ```
pub fn rho<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    value(T::ONE / gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Specific volume `g_p` from `(sa, ct, p)`, in m^3/kg.
///
/// Pressure derivatives of the Gibbs function are per Pa. Inputs are the same as [`rho`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (`"sa"`, `"ct"` or `"p"`).
/// Errors from the temperature inverses pass through, including [`Error::NoConvergence`].
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// let v = ricemath_teos10::ct_props::specvol(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((v - 9.7e-4).abs() < 2e-5); // m^3/kg
/// ```
pub fn specvol<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    let (_, t) = temperatures(sa, ct, p)?;
    value(gibbs_unchecked(0, 0, 1, sa, t, p))
}

/// Thermal expansion coefficient with respect to Conservative Temperature, in 1/K.
///
/// `alpha = -g_tp * CP0 / (g_p * (T0 + pt) * g_tt)`, at constant salinity and pressure.
/// `pt` is the potential temperature at sea pressure 0. Inputs are the same as [`rho`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (`"sa"`, `"ct"` or `"p"`).
/// Errors from the temperature inverses pass through, including [`Error::NoConvergence`].
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// let alpha = ricemath_teos10::ct_props::alpha(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((alpha - 1.8e-4).abs() < 8e-5); // 1/K
/// ```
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
/// `beta = -(g_sp + g_tp * dt) / g_p`, with
/// `dt = (g_s(sa, pt, 0) / (T0 + pt) - g_st) / g_tt`.
/// `sa` is Absolute Salinity (g/kg, finite and greater than 0), `ct` is Conservative
/// Temperature (degrees C, finite) and `p` is sea pressure (dbar, finite, at least 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input. `"sa"` is also reported when
/// salinity is zero, before `ct` and `p`. Errors from the temperature inverses pass
/// through, including [`Error::NoConvergence`]. [`Error::NoValue`] when the result is
/// not finite.
///
/// # Example
///
/// ```
/// let beta = ricemath_teos10::ct_props::beta(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((beta - 7.5e-4).abs() < 1.5e-4); // kg/g
/// ```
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
/// `g_p * sqrt(g_tt / (g_tp * g_tp - g_tt * g_pp))` at the in-situ temperature of the
/// state. Inputs are the same as [`rho`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input (`"sa"`, `"ct"` or `"p"`).
/// Errors from the temperature inverses pass through, including [`Error::NoConvergence`].
/// [`Error::NoValue`] when the result is not finite, including a negative square-root argument.
///
/// # Example
///
/// ```
/// let c = ricemath_teos10::ct_props::sound_speed(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((c - 1500.0).abs() < 30.0); // m/s
/// ```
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
/// `sa` is Absolute Salinity (g/kg, finite, at least 0) and `ct` is Conservative
/// Temperature (degrees C, finite). Sea pressure is 0.
///
/// # Errors
///
/// The errors of [`rho`] at sea pressure 0: [`Error::InvalidInput`] names `"sa"` or
/// `"ct"`, temperature-inverse errors pass through, and [`Error::NoValue`] when the
/// anomaly is not finite.
///
/// # Example
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma0(35.0_f64, 10.0).unwrap();
/// assert!((s - 27.0).abs() < 3.0); // kg/m^3
/// ```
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
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Example
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma1(35.0_f64, 10.0).unwrap();
/// assert!((s - 31.5).abs() < 3.0); // kg/m^3
/// ```
pub fn sigma1<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 1000.0)
}

/// Potential density anomaly `rho(sa, ct, 2000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 2000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Example
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma2(35.0_f64, 10.0).unwrap();
/// assert!((s - 36.0).abs() < 3.0); // kg/m^3
/// ```
pub fn sigma2<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 2000.0)
}

/// Potential density anomaly `rho(sa, ct, 3000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 3000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Example
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma3(35.0_f64, 10.0).unwrap();
/// assert!((s - 40.3).abs() < 3.0); // kg/m^3
/// ```
pub fn sigma3<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 3000.0)
}

/// Potential density anomaly `rho(sa, ct, 4000) - 1000`, in kg/m^3.
///
/// Inputs are those of [`sigma0`]; the reference sea pressure is 4000 dbar.
///
/// # Errors
///
/// The errors of [`sigma0`].
///
/// # Example
///
/// ```
/// let s = ricemath_teos10::ct_props::sigma4(35.0_f64, 10.0).unwrap();
/// assert!((s - 44.6).abs() < 3.0); // kg/m^3
/// ```
pub fn sigma4<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    sigma_at(sa, ct, 4000.0)
}

/// Specific enthalpy from `(sa, ct, p)`, in J/kg.
///
/// `enthalpy_t` at `t = t_from_ct(sa, ct, p)`. Inputs are the same as [`rho`].
///
/// # Errors
///
/// The errors of [`rho`].
///
/// # Example
///
/// ```
/// let h = ricemath_teos10::ct_props::enthalpy(35.0_f64, 10.0, 0.0).unwrap();
/// assert!((h - 39_900.0).abs() < 500.0); // J/kg
/// ```
pub fn enthalpy<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(enthalpy_t(sa, t_from_ct(sa, ct, p)?, p)?)
}

/// Specific internal energy from `(sa, ct, p)`, in J/kg.
///
/// `internal_energy_t` at `t = t_from_ct(sa, ct, p)`. Inputs are the same as [`rho`].
///
/// # Errors
///
/// The errors of [`rho`].
///
/// # Example
///
/// ```
/// let u = ricemath_teos10::ct_props::internal_energy(35.0_f64, 10.0, 0.0).unwrap();
/// assert!((u - 39_800.0).abs() < 500.0); // J/kg
/// ```
pub fn internal_energy<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(internal_energy_t(sa, t_from_ct(sa, ct, p)?, p)?)
}

/// Isentropic compressibility from `(sa, ct, p)`, in 1/Pa.
///
/// `kappa_t` at `t = t_from_ct(sa, ct, p)`. Inputs are the same as [`rho`].
///
/// # Errors
///
/// The errors of [`rho`].
///
/// # Example
///
/// ```
/// let k = ricemath_teos10::ct_props::kappa(35.0_f64, 10.0, 1000.0).unwrap();
/// assert!((k - 4.3e-10).abs() < 2e-11); // 1/Pa
/// ```
pub fn kappa<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(kappa_t(sa, t_from_ct(sa, ct, p)?, p)?)
}

/// The ratio [`alpha`] / [`beta`] from `(sa, ct, p)`, in (g/kg)/K.
///
/// Inputs are the same as [`beta`]: `sa` is greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"sa"`, `"ct"` or `"p"` (checked as in [`rho`]), then
/// `"sa"` when salinity is zero. The other errors are those of [`alpha`] and [`beta`].
///
/// # Example
///
/// ```
/// let r = ricemath_teos10::ct_props::alpha_on_beta(35.0_f64, 10.0, 0.0).unwrap();
/// assert!((r - 0.22).abs() < 0.05);
/// ```
pub fn alpha_on_beta<T: Float>(sa: T, ct: T, p: T) -> Result<T, Error> {
    check_inputs(sa, ct, p)?;
    value(alpha(sa, ct, p)? / beta(sa, ct, p)?)
}
